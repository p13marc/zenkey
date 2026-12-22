//! `spec/scenarios/budget.md` (spec §2.7): what a window can establish
//! about the deliveries it heard (§1–§3, 0.25; #740), and the owner keeping
//! its bound and its rate (§4–§7, #741).
//!
//! §1–§3 are the measurements 0.25's "lost no delivery" rests on, run as
//! the spike ran its own (`docs/zk2/spike-report.md`): in-process routers,
//! a link between them that can be cut or stalled, and each number printed
//! for the record. Appendix B of the core cites them.

mod common;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::{client, eventually, link_to, router, router_via_with, router_with};
use zenkey::model::contract::{Contract, load_str};
use zenkey::model::grammar::IfaceId;
use zenkey::model::template::Bindings;
use zenkey::{Implementation, ServiceBuilder, ServiceConfig};
use zenoh::qos::{CongestionControl, Reliability};
use zenoh::sample::SampleKind;

/// `budget.v1`: one templated resource of each kind §2.7 bounds, and an
/// event with a rate. The stream is reliable and `block`, so that a window
/// of it can be lossless (§2.7, 0.25); the event's retention is short
/// enough for a member to stop being live within a test.
const BUDGET: &str = r#"
[interface]
name = "budget"
major = 1

[resources."items/{item}"]
kind = "state"
type = { raw = "text/plain" }
params = { item = "string" }
cardinality = 3

[resources."load/{cpu}"]
kind = "stream"
type = { raw = "text/plain" }
params = { cpu = "string" }
cardinality = 3
reliability = "reliable"
congestion = "block"

[resources."alarms/{src}"]
kind = "event"
type = { raw = "text/plain" }
params = { src = "string" }
cardinality = 2
rate = "burst(3/h)"
retention = "2s"
"#;

/// One test of this file at a time. The sessions of one process share
/// zenoh's receive threads (two by default), and §1's stuck reader holds
/// one for seconds: beside it, §2's timings would measure this process.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn budget() -> Contract {
    let l = load_str(
        BUDGET,
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
        None,
    );
    l.contract
        .unwrap_or_else(|| panic!("budget.v1 does not load:\n{}", l.report))
}

fn iface() -> IfaceId {
    "budget.v1".parse().unwrap()
}

fn one(param: &str, value: &str) -> Bindings {
    [(param.to_owned(), vec![value.to_owned()])].into()
}

/// The sequence numbers a subscriber heard, in arrival order.
type Heard = Arc<Mutex<Vec<u32>>>;

fn seq(payload: &[u8]) -> u32 {
    u32::from_le_bytes(payload[..4].try_into().expect("a sequence number"))
}

/// How many of `0..sent` never arrived, and whether what arrived came in
/// order.
fn losses(heard: &[u32], sent: u32) -> (u32, bool) {
    let set: std::collections::BTreeSet<u32> = heard.iter().copied().collect();
    let lost = (0..sent).filter(|n| !set.contains(n)).count() as u32;
    (lost, heard.windows(2).all(|w| w[0] < w[1]))
}

/// A router in a process of its own, as a deployment's routers are: this
/// test binary run again as [`router_process`]. A router shares zenoh's
/// receive threads (two by default) with every session of its process, so
/// routers and a slow reader in one process measure that process, not a
/// path (`spec/scenarios/budget.md` §1). Killed when dropped.
struct RouterProcess {
    child: std::process::Child,
    endpoint: String,
}

impl Drop for RouterProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn spawn_router(connect: Option<&str>) -> RouterProcess {
    use std::io::BufRead;
    let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
    cmd.args(["router_process", "--exact", "--ignored", "--nocapture"])
        .env("ZK2_ROUTER_PROCESS", "1")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    if let Some(up) = connect {
        cmd.env("ZK2_ROUTER_CONNECT", up);
    }
    let mut child = cmd.spawn().expect("a router process");
    let out = child.stdout.take().unwrap();
    let mut lines = std::io::BufReader::new(out).lines();
    let endpoint = loop {
        let line = lines
            .next()
            .expect("the router process says where it listens")
            .unwrap();
        if let Some(ep) = line.strip_prefix("ZK2-LISTENING ") {
            break ep.to_owned();
        }
    };
    // Its standard output stays open; it writes nothing more.
    std::mem::forget(lines);
    RouterProcess { child, endpoint }
}

/// The `wait_before_close` §1's routers state
/// (`transport/link/tx/queue/congestion_control/block/wait_before_close`):
/// 5 s, zenoh 1.10.1's default. Stated rather than defaulted, since a
/// binding may default to another (zm-1.10.2-r1's is 10 s, its lease), and
/// §1's stuck and stopped readers must outlast it while staying inside the
/// lease, so that what gives up on them is the router's push.
const ROUTER_WAIT_BEFORE_CLOSE: Duration = Duration::from_secs(5);

/// The router of [`spawn_router`]: not a test, so it runs only when spawned.
#[test]
#[ignore = "a router process, spawned by the tests of this file"]
fn router_process() {
    if std::env::var("ZK2_ROUTER_PROCESS").is_err() {
        return;
    }
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let connect = std::env::var("ZK2_ROUTER_CONNECT").ok();
        let wait = ROUTER_WAIT_BEFORE_CLOSE.as_micros().to_string();
        let (_r, ep) = router_with(
            connect.as_deref(),
            &[(
                "transport/link/tx/queue/congestion_control/block/wait_before_close",
                &wait,
            )],
        )
        .await;
        println!("\nZK2-LISTENING {ep}");
        // Until the parent closes its end, or kills it.
        let _ = tokio::task::spawn_blocking(|| {
            let mut s = String::new();
            while std::io::stdin().read_line(&mut s).is_ok_and(|n| n > 0) {
                s.clear();
            }
        })
        .await;
    });
}

/// A monotonic ticker on a thread of its own (core §2.7, 0.27): the
/// greatest gap between two of its ticks, the one still open included, is
/// how long this process was stalled at most. It sees a process that does
/// not run (stopped, starved, swapped out), and not zenoh's receive threads
/// blocked while the rest of the process runs (`spec/scenarios/budget.md`
/// §1). Stops when dropped.
struct Ticker {
    worst: Arc<Mutex<Duration>>,
    last: Arc<Mutex<Instant>>,
    stop: Arc<std::sync::atomic::AtomicBool>,
}

impl Ticker {
    const PERIOD: Duration = Duration::from_millis(50);

    fn start() -> Ticker {
        let worst: Arc<Mutex<Duration>> = Arc::default();
        let last = Arc::new(Mutex::new(Instant::now()));
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (w, l, s) = (Arc::clone(&worst), Arc::clone(&last), Arc::clone(&stop));
        std::thread::spawn(move || {
            while !s.load(Ordering::SeqCst) {
                std::thread::sleep(Self::PERIOD);
                let now = Instant::now();
                let mut last = l.lock().unwrap();
                let mut worst = w.lock().unwrap();
                *worst = (*worst).max(now - *last);
                *last = now;
            }
        });
        Ticker { worst, last, stop }
    }

    fn worst(&self) -> Duration {
        let open = self.last.lock().unwrap().elapsed();
        (*self.worst.lock().unwrap()).max(open)
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

/// What one run of §1 saw. Beside the samples: whether the consumer had
/// received the owner's instance token when it stalled, the withdrawals of
/// it the consumer saw, the transports of the consumer's own session that
/// closed (zenoh's transport events, unstable in 1.10.1), and the worst gap
/// its ticker saw.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
struct SlowRun {
    heard: Vec<u32>,
    token_before_stall: bool,
    withdrawals: usize,
    transports_closed: usize,
    worst_gap_ms: u64,
    took_ms: u64,
}

/// The consumer of §1, on a session of its own: its subscription takes
/// 2 ms over each sample, and `stuck` over the 100th, with zenoh's receive
/// thread held; beside it, the owner's instance tokens, the session's
/// transport events and a ticker. `on_100` runs when the 100th sample
/// arrives, before the stall.
struct Reader {
    heard: Heard,
    token_before_stall: Arc<std::sync::atomic::AtomicBool>,
    withdrawals: Arc<AtomicU64>,
    closed: Arc<AtomicU64>,
    ticker: Ticker,
    started: Instant,
    _sub: zenoh::pubsub::Subscriber<()>,
    _tokens: zenoh::pubsub::Subscriber<()>,
    _events: zenoh::session::TransportEventsListener<()>,
}

impl Reader {
    async fn new(
        session: &zenoh::Session,
        stuck: Duration,
        on_100: impl Fn() + Send + Sync + 'static,
    ) -> Reader {
        let heard: Heard = Arc::default();
        let token_seen = Arc::new(AtomicU64::new(0));
        let token_before_stall = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (h, seen, before) = (
            Arc::clone(&heard),
            Arc::clone(&token_seen),
            Arc::clone(&token_before_stall),
        );
        let sub = session
            .declare_subscriber("zk2/lab/budget/budget.v1/stream/load/c0")
            .callback(move |s| {
                // A slow reader: zenoh's receive task waits on it.
                let n = seq(&s.payload().to_bytes());
                let wait = if n == 100 {
                    before.store(seen.load(Ordering::SeqCst) > 0, Ordering::SeqCst);
                    on_100();
                    stuck
                } else {
                    Duration::from_millis(2)
                };
                std::thread::sleep(wait);
                h.lock().unwrap().push(n);
            })
            .await
            .unwrap();
        let withdrawals = Arc::new(AtomicU64::new(0));
        let (w, seen) = (Arc::clone(&withdrawals), Arc::clone(&token_seen));
        let tokens = session
            .liveliness()
            .declare_subscriber("zk2/lab/budget/@zk/instance/*")
            .callback(move |s| match s.kind() {
                SampleKind::Put => {
                    seen.fetch_add(1, Ordering::SeqCst);
                }
                SampleKind::Delete => {
                    w.fetch_add(1, Ordering::SeqCst);
                }
            })
            .await
            .unwrap();
        let closed = Arc::new(AtomicU64::new(0));
        let c = Arc::clone(&closed);
        let events = session
            .info()
            .transport_events_listener()
            .callback(move |e| {
                if e.kind() == SampleKind::Delete {
                    c.fetch_add(1, Ordering::SeqCst);
                }
            })
            .await
            .unwrap();
        Reader {
            heard,
            token_before_stall,
            withdrawals,
            closed,
            ticker: Ticker::start(),
            started: Instant::now(),
            _sub: sub,
            _tokens: tokens,
            _events: events,
        }
    }

    /// Waits out a stall of `stuck`, then until a second passes with
    /// nothing new heard, then two more for a withdrawal or a close still
    /// on its way; what it saw.
    async fn settle(&self, stuck: Duration) -> SlowRun {
        tokio::time::sleep(stuck).await;
        let mut last = usize::MAX;
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let now = self.heard.lock().unwrap().len();
            if now == last {
                break;
            }
            last = now;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
        SlowRun {
            heard: self.heard.lock().unwrap().clone(),
            token_before_stall: self.token_before_stall.load(Ordering::SeqCst),
            withdrawals: self.withdrawals.load(Ordering::SeqCst) as usize,
            transports_closed: self.closed.load(Ordering::SeqCst) as usize,
            worst_gap_ms: self.ticker.worst().as_millis() as u64,
            took_ms: self.started.elapsed().as_millis() as u64,
        }
    }
}

/// The owner of §1 on `owner`: its publisher, with the QoS given, once it
/// matches the consumer; `sent` samples of 16 KiB put on it as fast as it
/// lets them, each numbered.
async fn slow_owner(
    owner: &zenoh::Session,
    reliability: Reliability,
    congestion: CongestionControl,
    sent: u32,
) -> zenoh::pubsub::Publisher<'static> {
    let publisher = owner
        .declare_publisher("zk2/lab/budget/budget.v1/stream/load/c0")
        .reliability(reliability)
        .congestion_control(congestion)
        .await
        .unwrap();
    eventually("the owner's publisher matches the consumer", || async {
        publisher.matching_status().await.unwrap().matching()
    })
    .await;
    let mut payload = vec![0u8; 16 * 1024];
    for n in 0..sent {
        payload[..4].copy_from_slice(&n.to_le_bytes());
        publisher.put(payload.clone()).await.unwrap();
    }
    publisher
}

async fn instance_token(owner: &zenoh::Session) -> zenoh::liveliness::LivelinessToken {
    owner
        .liveliness()
        .declare_token("zk2/lab/budget/@zk/instance/1")
        .await
        .unwrap()
}

/// One run of §1, steps 1–3: R2 → R1 each in a process of its own; an
/// owner, a client of R2 holding an instance token, and a consumer, a
/// client of R1 in this process, which takes 2 ms over each sample and
/// `stuck` over the 100th. It runs until a second passes with nothing new
/// heard.
async fn slow_reader(
    reliability: Reliability,
    congestion: CongestionControl,
    sent: u32,
    stuck: Duration,
) -> SlowRun {
    let r1 = spawn_router(None);
    let r2 = spawn_router(Some(&r1.endpoint));
    let owner = client(&r2.endpoint).await;
    let consumer = client(&r1.endpoint).await;
    let reader = Reader::new(&consumer, stuck, || {}).await;
    let _token = instance_token(&owner).await;
    let _publisher = slow_owner(&owner, reliability, congestion, sent).await;
    reader.settle(stuck).await
}

/// The consumer of §1 step 4, in a process of its own: a [`Reader`] with
/// no stall of its own, saying when the 100th sample arrives so that the
/// test stops the process there; what it saw, as one line of JSON.
#[test]
#[ignore = "a consumer process, spawned by the tests of this file"]
fn consumer_process() {
    use std::io::Write;
    let Ok(endpoint) = std::env::var("ZK2_CONSUMER_CONNECT") else {
        return;
    };
    let stop: u64 = std::env::var("ZK2_CONSUMER_STOP_S")
        .expect("the stop")
        .parse()
        .expect("seconds");
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let consumer = client(&endpoint).await;
        let reader = Reader::new(&consumer, Duration::from_millis(2), || {
            println!("ZK2-HEARD-100");
            std::io::stdout().flush().unwrap();
        })
        .await;
        println!("\nZK2-READY");
        std::io::stdout().flush().unwrap();
        // The stop happens while this waits.
        tokio::time::sleep(Duration::from_secs(stop)).await;
        let run = reader.settle(Duration::ZERO).await;
        println!("ZK2-RUN {}", serde_json::to_string(&run).unwrap());
        std::io::stdout().flush().unwrap();
    });
}

/// The first line of `rx` that starts with `want`.
fn line_of(rx: &std::sync::mpsc::Receiver<String>, want: &str) -> String {
    rx.iter()
        .find(|l| l.starts_with(want))
        .unwrap_or_else(|| panic!("the consumer process never said {want}"))
}

/// Sends `signal` to the process `pid`.
#[cfg(unix)]
fn signal(signal: &str, pid: &str) {
    let sent = std::process::Command::new("kill")
        .args([signal, pid])
        .status()
        .is_ok_and(|s| s.success());
    assert!(sent, "kill {signal} {pid}");
}

/// §1 step 4: the consumer in a process of its own, stopped (SIGSTOP) for
/// `stopped` when the 100th sample arrives, then continued. The owner's
/// token reaches it before the samples start.
#[cfg(unix)]
async fn stopped_reader(sent: u32, stopped: Duration) -> SlowRun {
    use std::io::BufRead;
    let r1 = spawn_router(None);
    let r2 = spawn_router(Some(&r1.endpoint));
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["consumer_process", "--exact", "--ignored", "--nocapture"])
        .env("ZK2_CONSUMER_CONNECT", &r1.endpoint)
        .env("ZK2_CONSUMER_STOP_S", (stopped.as_secs() + 2).to_string())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("a consumer process");
    let pid = child.id().to_string();
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let out = child.stdout.take().unwrap();
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(out).lines() {
            let Ok(line) = line else { break };
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let rx = tokio::task::spawn_blocking(move || {
        line_of(&rx, "ZK2-READY");
        rx
    })
    .await
    .unwrap();
    let owner = client(&r2.endpoint).await;
    let _token = instance_token(&owner).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let puts = {
        let owner = owner.clone();
        tokio::spawn(async move {
            slow_owner(
                &owner,
                Reliability::Reliable,
                CongestionControl::Block,
                sent,
            )
            .await
        })
    };
    let line = tokio::task::spawn_blocking(move || {
        line_of(&rx, "ZK2-HEARD-100");
        signal("-STOP", &pid);
        std::thread::sleep(stopped);
        signal("-CONT", &pid);
        line_of(&rx, "ZK2-RUN ")
    })
    .await
    .unwrap();
    let _publisher = puts.await.unwrap();
    let _ = child.wait();
    serde_json::from_str(line.strip_prefix("ZK2-RUN ").unwrap()).expect("the run, as JSON")
}

/// What a §1 run saw, for the record.
fn report(what: &str, run: &SlowRun, sent: u32) -> (u32, bool) {
    let (lost, ordered) = losses(&run.heard, sent);
    eprintln!(
        "§1 {what}: {} of {sent} heard, {lost} lost, in order: {ordered}; the owner's token held \
         when the reader stalled: {}, withdrawn {} time(s); the reader's transports closed: {}; \
         its ticker's worst gap {} ms; in {} ms",
        run.heard.len(),
        run.token_before_stall,
        run.withdrawals,
        run.transports_closed,
        run.worst_gap_ms,
        run.took_ms
    );
    (lost, ordered)
}

/// §1: a reliable, `block` path loses nothing to a slow reader: the queue
/// that fills waits rather than drops, back to the owner's put, and every
/// sample arrives in order. The same path at best effort and `drop` loses
/// samples, and nothing the consumer receives says so.
///
/// A reader stalled longer than the queue's `wait_before_close` (5 s, which
/// the routers state: [`ROUTER_WAIT_BEFORE_CLOSE`]) is the one way the
/// reliable path loses one: its router closes the transport. Both stalls
/// last 7 s, past it and inside zenoh's 10 s lease, on zenoh 1.10.1 and on
/// a binding whose default is longer alike (#1011). What the reader then
/// sees is reported, and only the loss is asserted (0.27, #753). It saw
/// the owner's token withdrawn only when the token had reached it before
/// it stalled, which it had not in 4 of 27 recorded runs. What core §2.7's
/// "its reader lost none" reads instead is the reader's own: its session's
/// transport closing, and, when its whole process stopped, its ticker's
/// gap, which step 4 asserts (Appendix B).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s1_a_reliable_blocking_path_loses_nothing_to_a_slow_reader() {
    let _serial = SERIAL.lock().await;
    const SENT: u32 = 1000;
    let slow = Duration::from_millis(2);
    // Steps 3 and 4: past the routers' wait_before_close, inside the lease.
    let stall = Duration::from_secs(7);
    assert!(stall > ROUTER_WAIT_BEFORE_CLOSE);
    for (what, rel, cc, stuck) in [
        (
            "reliable+block",
            Reliability::Reliable,
            CongestionControl::Block,
            slow,
        ),
        (
            "best_effort+drop",
            Reliability::BestEffort,
            CongestionControl::Drop,
            slow,
        ),
        (
            "reliable+block, the reader stuck 7 s",
            Reliability::Reliable,
            CongestionControl::Block,
            stall,
        ),
    ] {
        let run = slow_reader(rel, cc, SENT, stuck).await;
        let (lost, ordered) = report(what, &run, SENT);
        assert!(ordered, "{what}: in order");
        match (rel, stuck > slow) {
            (Reliability::Reliable, false) => {
                assert_eq!(lost, 0, "{what}: a reliable, blocking path drops nothing");
                assert_eq!(run.heard.len() as u32, SENT, "{what}: nor duplicates");
                assert_eq!(run.withdrawals, 0, "{what}: and nothing failed");
            }
            (Reliability::Reliable, true) => {
                assert!(lost > 0, "{what}: the stuck reader's router gave up on it");
            }
            (Reliability::BestEffort, _) => {
                assert!(lost > 0, "{what}: a full queue drops a droppable sample");
                assert_eq!(run.withdrawals, 0, "{what}: and nothing says so");
            }
        }
    }
    // Step 4: the consumer's whole process stopped for 7 s. Its ticker sees
    // the stop on its first tick after it.
    #[cfg(unix)]
    {
        let stopped = stall;
        let what = "reliable+block, the reader's process stopped 7 s";
        let run = stopped_reader(SENT, stopped).await;
        let (lost, ordered) = report(what, &run, SENT);
        assert!(ordered, "{what}: in order");
        assert!(
            lost > 0,
            "{what}: the stopped reader's router gave up on it"
        );
        // Less a tick: the ticker's thread can take its last tick after the
        // STOP is sent and before it takes effect (6,997 ms seen on CI).
        assert!(
            run.worst_gap_ms >= (stopped - Ticker::PERIOD).as_millis() as u64,
            "{what}: its ticker saw the stop"
        );
    }
}

/// The owner of §2: `budget.v1` at `lab/budget` on `session`, publishing a
/// counter on `stream/load/c0` every 10 ms; returns the service, how many
/// it put so far, and the task.
async fn counting_owner(
    session: &zenoh::Session,
) -> (zenkey::Service, Arc<AtomicU64>, tokio::task::JoinHandle<()>) {
    let mut b = ServiceBuilder::new(session, ServiceConfig::new("lab/budget".parse().unwrap()));
    b.implement(Implementation::new(budget())).unwrap();
    let w = b
        .declare_writer(&iface(), "stream/load/{cpu}", &one("cpu", "c0"))
        .await
        .unwrap();
    for r in ["state/items/{item}", "events/alarms/{src}"] {
        b.expose(&iface(), r).unwrap();
    }
    let svc = b.start().await.unwrap();
    let put = Arc::new(AtomicU64::new(0));
    let p = Arc::clone(&put);
    let task = tokio::spawn(async move {
        loop {
            let n = p.load(Ordering::SeqCst) as u32;
            if w.put(n.to_le_bytes().to_vec()).await.is_ok() {
                p.fetch_add(1, Ordering::SeqCst);
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    (svc, put, task)
}

/// What the consumer of §2 watches: the owner's instance tokens, each
/// delete stamped with when it arrived, and the counter's values.
struct Watcher {
    deletes: Arc<Mutex<Vec<Instant>>>,
    heard: Heard,
    _tokens: zenoh::pubsub::Subscriber<()>,
    _data: zenoh::pubsub::Subscriber<()>,
}

async fn watcher(consumer: &zenoh::Session) -> Watcher {
    let deletes: Arc<Mutex<Vec<Instant>>> = Arc::default();
    let d = Arc::clone(&deletes);
    let tokens = consumer
        .liveliness()
        .declare_subscriber("zk2/lab/budget/@zk/instance/*")
        .callback(move |s| {
            if s.kind() == SampleKind::Delete {
                d.lock().unwrap().push(Instant::now());
            }
        })
        .await
        .unwrap();
    let heard: Heard = Arc::default();
    let h = Arc::clone(&heard);
    let data = consumer
        .declare_subscriber("zk2/lab/budget/budget.v1/stream/load/*")
        .callback(move |s| h.lock().unwrap().push(seq(&common::record(&s))))
        .await
        .unwrap();
    Watcher {
        deletes,
        heard,
        _tokens: tokens,
        _data: data,
    }
}

/// §2: a failed path withdraws the owner's instance token at a reader on
/// the far side — at once when the link between R2 and R1 closes, and one
/// lease after it when the link goes silent — and the samples the owner put
/// meanwhile never arrive. The routers run a 1 s lease, so the silent case
/// takes a second, not zenoh's default ten (the spike measured those:
/// 9,961–10,047 ms, S10; 10.0 s, S2).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s2_a_failed_path_withdraws_the_owners_token() {
    let _serial = SERIAL.lock().await;
    const LEASE: Duration = Duration::from_secs(1);
    let lease = [("transport/link/tx/lease", "1000")];
    let (_r1, ep1) = router_with(None, &lease).await;
    let between = link_to(&ep1).await;
    let (_r2, ep2) = router_via_with(&between, &lease).await;
    let own = link_to(&ep1).await;
    let owner = client(&ep2).await;
    let consumer = client_via(&own, &lease).await;
    let w = watcher(&consumer).await;
    let (_svc, put, task) = counting_owner(&owner).await;
    eventually("the consumer hears the owner", || async {
        w.heard.lock().unwrap().len() > 20
    })
    .await;

    for (how, link, silent) in [
        ("R2-R1 closed", &between, false),
        ("R2-R1 silent", &between, true),
        ("the consumer's own link closed", &own, false),
        ("the consumer's own link silent", &own, true),
    ] {
        let before = w.deletes.lock().unwrap().len();
        let at = Instant::now();
        let from = put.load(Ordering::SeqCst) as u32;
        if silent {
            link.stall();
        } else {
            link.cut();
        }
        let deadline = Instant::now() + LEASE * 5;
        while w.deletes.lock().unwrap().len() == before && Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let seen = w
            .deletes
            .lock()
            .unwrap()
            .get(before)
            .map(|d| d.duration_since(at));
        let to = put.load(Ordering::SeqCst) as u32;
        link.cut();
        link.heal();
        eventually("the consumer hears the owner again", || async {
            w.heard.lock().unwrap().last().is_some_and(|n| *n > to + 5)
        })
        .await;
        let heard = w.heard.lock().unwrap().clone();
        let lost = (from..to).filter(|n| !heard.contains(n)).count();
        eprintln!(
            "§2 {how}: the token's delete arrived {seen:?} after the link failed; {lost} of \
             the {} sample(s) put meanwhile never arrived",
            to - from
        );
        let seen = seen.unwrap_or_else(|| panic!("{how}: the owner's token was not withdrawn"));
        if silent {
            assert!(
                seen >= LEASE / 2 && seen <= LEASE + Duration::from_secs(2),
                "{how}: a silent link is seen failing at its lease: {seen:?}"
            );
            assert!(
                lost > 0,
                "{how}: a silent link loses what was put meanwhile"
            );
        } else {
            assert!(
                seen < LEASE,
                "{how}: a closed link is seen at once: {seen:?}"
            );
        }
    }
    task.abort();
}

/// A client of the router behind `link`, with more configuration inserted.
async fn client_via(link: &common::Link, extra: &[(&str, &str)]) -> zenoh::Session {
    let mut c = zenoh::Config::default();
    c.insert_json5("scouting/multicast/enabled", "false")
        .unwrap();
    c.insert_json5("scouting/gossip/enabled", "false").unwrap();
    c.insert_json5("mode", "\"client\"").unwrap();
    c.insert_json5("connect/endpoints", &format!("[\"{}\"]", link.endpoint()))
        .unwrap();
    c.insert_json5(
        "connect/retry",
        "{ period_init_ms: 100, period_max_ms: 500, period_increase_factor: 1.5 }",
    )
    .unwrap();
    for (k, v) in extra {
        c.insert_json5(k, v).unwrap();
    }
    zenoh::open(c).await.expect("client")
}

/// §3: zenoh-ext's sample-miss detection reports a gap between two samples
/// of one publisher it heard, and never the samples before the first it
/// heard: an unknown publisher's first sample is taken as its start
/// (`advanced_subscriber.rs`, `handle_sample`). So a member none of whose
/// samples arrived leaves no trace there either.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s3_miss_detection_cannot_see_a_publisher_it_never_heard() {
    let _serial = SERIAL.lock().await;
    use zenoh_ext::{
        AdvancedPublisherBuilderExt, AdvancedSubscriberBuilderExt, MissDetectionConfig,
    };
    let (_r1, ep1) = router(None).await;
    let link = link_to(&ep1).await;
    let (_r2, ep2) = router_via_with(&link, &[]).await;
    let owner = client(&ep2).await;
    let consumer = client(&ep1).await;
    let key = "zk2/lab/budget/budget.v1/stream/load/c0";
    let publisher = owner
        .declare_publisher(key)
        .reliability(Reliability::Reliable)
        .congestion_control(CongestionControl::Block)
        .advanced()
        .sample_miss_detection(MissDetectionConfig::default())
        .await
        .unwrap();
    let mut n: u32 = 0;
    // Five samples no subscriber hears, gone before one is declared.
    for _ in 0..5 {
        publisher.put(n.to_le_bytes().to_vec()).await.unwrap();
        n += 1;
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    let heard: Heard = Arc::default();
    let h = Arc::clone(&heard);
    let sub = consumer
        .declare_subscriber(key)
        .advanced()
        .callback(move |s| h.lock().unwrap().push(seq(&s.payload().to_bytes())))
        .await
        .unwrap();
    let missed = Arc::new(AtomicU64::new(0));
    let m = Arc::clone(&missed);
    let _misses = sub
        .sample_miss_listener()
        .callback(move |miss| {
            m.fetch_add(miss.nb() as u64, Ordering::SeqCst);
        })
        .await
        .unwrap();
    let put_until_heard = async |n: &mut u32| {
        let before = heard.lock().unwrap().len();
        let deadline = Instant::now() + common::SETTLE;
        while heard.lock().unwrap().len() == before {
            assert!(Instant::now() < deadline, "never heard");
            publisher.put(n.to_le_bytes().to_vec()).await.unwrap();
            *n += 1;
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    put_until_heard(&mut n).await;
    let first = heard.lock().unwrap()[0];
    let before = missed.load(Ordering::SeqCst);
    eprintln!("§3 the first sample heard is #{first}; misses reported: {before}");
    assert!(first >= 5, "the first five were never heard");
    assert_eq!(before, 0, "and no miss is reported for them");

    // A gap between two samples heard is reported.
    link.cut();
    tokio::time::sleep(Duration::from_millis(300)).await;
    for _ in 0..3 {
        publisher.put(n.to_le_bytes().to_vec()).await.unwrap();
        n += 1;
    }
    link.heal();
    put_until_heard(&mut n).await;
    let after = missed.load(Ordering::SeqCst);
    eprintln!("§3 after a cut: misses reported: {after}");
    assert!(
        after >= 3,
        "a gap after a sample heard is reported: {after}"
    );
}

// ── §4–§7: the owner keeps its bound and its rate (#741) ──────────────────

/// An owner of `budget.v1` at `lab/budget`, every resource exposed and no
/// member written, its descriptor lowering `state/items/{item}` to
/// `lowered` when given; with a consumer beside it recording every key put
/// on the interface.
struct Owner {
    svc: zenkey::Service,
    keys: Arc<Mutex<Vec<String>>>,
    /// The consumer's session.
    reader: zenoh::Session,
    _r: zenoh::Session,
    _sub: zenoh::pubsub::Subscriber<()>,
    _owner: zenoh::Session,
}

async fn owner(lowered: Option<u64>) -> Owner {
    let (r, ep) = router(None).await;
    let s = client(&ep).await;
    let consumer = client(&ep).await;
    let keys: Arc<Mutex<Vec<String>>> = Arc::default();
    let k = Arc::clone(&keys);
    let sub = consumer
        .declare_subscriber("zk2/lab/budget/budget.v1/**")
        .callback(move |s| {
            if s.kind() == SampleKind::Put {
                k.lock().unwrap().push(s.key_expr().as_str().to_owned());
            }
        })
        .await
        .unwrap();
    let mut b = ServiceBuilder::new(&s, ServiceConfig::new("lab/budget".parse().unwrap()));
    b.implement(Implementation::new(budget())).unwrap();
    for r in [
        "state/items/{item}",
        "stream/load/{cpu}",
        "events/alarms/{src}",
    ] {
        b.expose(&iface(), r).unwrap();
    }
    b.serve_state(&iface()).unwrap();
    if let Some(n) = lowered {
        b.cardinality(&iface(), "state/items/{item}", n).unwrap();
    }
    let svc = b.start().await.unwrap();
    // A put is dropped at its source until the owner's session holds the
    // consumer's subscription (`CLAUDE.md`'s telemetry TG note), and a test
    // puts at once: wait for it, through a publisher that puts nothing, on
    // a key no test reads. Main's CI after PR #940 lost §7's `b`
    // occurrence so, never heard in 20 s.
    let probe = s
        .declare_publisher("zk2/lab/budget/budget.v1/events/probe")
        .await
        .unwrap();
    eventually(
        "the owner's session holds the consumer's subscription",
        || async { probe.matching_status().await.unwrap().matching() },
    )
    .await;
    drop(probe);
    Owner {
        svc,
        keys,
        reader: consumer,
        _r: r,
        _sub: sub,
        _owner: s,
    }
}

impl Owner {
    /// Waits until the consumer heard a put on a key ending in `tail`.
    async fn heard(&self, tail: &str) {
        eventually(&format!("a put on …{tail} is heard"), || async {
            self.keys.lock().unwrap().iter().any(|k| k.ends_with(tail))
        })
        .await;
    }

    /// Waits until the consumer heard an event occurrence under `part`
    /// (`/alarms/<src>/`, its occurrence chunk after it).
    async fn heard_event(&self, part: &str) {
        eventually(&format!("an occurrence under …{part} is heard"), || async {
            self.ever(part)
        })
        .await;
    }

    /// Whether the consumer heard anything on a key containing `part`.
    fn ever(&self, part: &str) -> bool {
        self.keys.lock().unwrap().iter().any(|k| k.contains(part))
    }
}

/// The breach of a refused write, which must be §2.7's.
#[track_caller]
fn breach(e: zenkey::Error) -> (zenkey::budget::Breach, String) {
    match e {
        zenkey::Error::Budget(r) => (r.breach.clone(), r.to_string()),
        other => panic!("a §2.7 refusal, not {other}"),
    }
}

/// §4 steps 1, 3, 4: three live members at the bound of 3; a put to a live
/// key adds none; a delete frees one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s4_a_state_at_its_bound() {
    let _serial = SERIAL.lock().await;
    let mut o = owner(None).await;
    let mut w = Vec::new();
    for item in ["a", "b", "c"] {
        let sw = o
            .svc
            .state_writer(&iface(), "state/items/{item}", &one("item", item))
            .await
            .unwrap();
        sw.put("ok").await.unwrap();
        w.push(sw);
    }
    o.heard("/items/c").await;
    let live = |o: &Owner| {
        o.svc
            .budget(&iface(), "state/items/{item}")
            .unwrap()
            .unwrap()
    };
    let (n, bound, source) = live(&o);
    assert_eq!((n, bound), (3, zenkey::model::budget::Bound::Of(3)));
    assert_eq!(source, zenkey::budget::Source::Contract);
    w[0].put("again")
        .await
        .expect("a put to a live key adds no member");
    w[1].delete().await.unwrap();
    assert_eq!(live(&o).0, 2, "a delete frees a member");
    let d = o
        .svc
        .state_writer(&iface(), "state/items/{item}", &one("item", "d"))
        .await
        .unwrap();
    d.put("ok").await.expect("the freed member is d's");
    o.heard("/items/d").await;
    assert_eq!(live(&o).0, 3);
}

/// §4 steps 2 and 5: a fourth key at the bound of 3 is refused, naming the
/// resource, the bound and the contract's; nothing is published, nor
/// answered on a GET. Lowered by the descriptor to 2, the third is refused
/// naming the descriptor's; and a lowering below the live members is
/// refused, the bound unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s4_a_state_past_its_bound() {
    let _serial = SERIAL.lock().await;
    let mut o = owner(None).await;
    let mut w = Vec::new();
    for item in ["a", "b", "c", "d"] {
        w.push(
            o.svc
                .state_writer(&iface(), "state/items/{item}", &one("item", item))
                .await
                .unwrap(),
        );
    }
    for sw in &w[..3] {
        sw.put("ok").await.unwrap();
    }
    let (b, said) = breach(w[3].put("ok").await.unwrap_err());
    assert_eq!(
        b,
        zenkey::budget::Breach::Bound {
            bound: 3,
            source: zenkey::budget::Source::Contract,
            live: 3
        }
    );
    assert!(
        said.contains("budget.v1 \"state/items/{item}\"")
            && said.contains("at its bound of 3 (the contract's)")
            && said.contains("nothing published"),
        "{said}"
    );
    w[0].put("marker").await.unwrap();
    o.heard("/items/a").await;
    o.heard("/items/c").await;
    assert!(!o.ever("/items/d"), "the refused put was never published");
    let consumer = zenkey::consumer::Consumer::for_tool(
        &o.reader,
        Arc::new(budget()),
        &["lab/budget"],
        &Default::default(),
    )
    .unwrap();
    let got = consumer
        .get("state/items/{item}", None, common::T)
        .await
        .unwrap();
    let zenkey::state::StateGet::Answered(rows) = got else {
        panic!("the owner answers its GET")
    };
    assert_eq!(rows.len(), 3, "nor answered on a GET: {rows:?}");

    let mut o = owner(Some(2)).await;
    let mut w = Vec::new();
    for item in ["a", "b", "c"] {
        w.push(
            o.svc
                .state_writer(&iface(), "state/items/{item}", &one("item", item))
                .await
                .unwrap(),
        );
    }
    w[0].put("ok").await.unwrap();
    w[1].put("ok").await.unwrap();
    let (b, said) = breach(w[2].put("ok").await.unwrap_err());
    assert_eq!(
        b,
        zenkey::budget::Breach::Bound {
            bound: 2,
            source: zenkey::budget::Source::Descriptor,
            live: 2
        }
    );
    assert!(
        said.contains("at its bound of 2 (the descriptor's)"),
        "{said}"
    );

    // A lowering below the members already live, on the builder.
    let (_r, ep) = router(None).await;
    let s = client(&ep).await;
    let mut b = ServiceBuilder::new(&s, ServiceConfig::new("lab/budget".parse().unwrap()));
    b.implement(Implementation::new(budget())).unwrap();
    for item in ["a", "b"] {
        b.declare_state_writer(&iface(), "state/items/{item}", &one("item", item))
            .await
            .unwrap()
            .put("ok")
            .await
            .unwrap();
    }
    let (b_, said) = breach(
        b.cardinality(&iface(), "state/items/{item}", 1)
            .map(|_| ())
            .unwrap_err(),
    );
    assert!(
        matches!(b_, zenkey::budget::Breach::Bound { live: 2, .. }),
        "{said}"
    );
}

/// Stream writers on `stream/load/{cpu}`, one per `cpu`.
async fn streams(o: &Owner, cpus: &[&str]) -> Vec<zenkey::writer::Writer> {
    let mut w = Vec::new();
    for cpu in cpus {
        w.push(
            o.svc
                .writer(&iface(), "stream/load/{cpu}", &one("cpu", cpu))
                .await
                .unwrap(),
        );
    }
    w
}

/// §5 steps 1 and 3: three members published within the hour, at the
/// bound of 3; a publication on a live one adds none.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s5_a_stream_at_its_bound() {
    let _serial = SERIAL.lock().await;
    let o = owner(None).await;
    let w = streams(&o, &["c0", "c1", "c2"]).await;
    for sw in &w {
        sw.put("ok").await.unwrap();
    }
    o.heard("/load/c2").await;
    w[0].put("again").await.expect("c0 is live");
    assert_eq!(
        o.svc
            .budget(&iface(), "stream/load/{cpu}")
            .unwrap()
            .unwrap()
            .0,
        3
    );
}

/// §5 step 2: a fourth member within the hour is refused, nothing
/// published.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s5_a_stream_past_its_bound() {
    let _serial = SERIAL.lock().await;
    let o = owner(None).await;
    let w = streams(&o, &["c0", "c1", "c2", "c3"]).await;
    for sw in &w[..3] {
        sw.put("ok").await.unwrap();
    }
    let (b, said) = breach(w[3].put("ok").await.unwrap_err());
    assert_eq!(
        b,
        zenkey::budget::Breach::Bound {
            bound: 3,
            source: zenkey::budget::Source::Contract,
            live: 3
        },
        "{said}"
    );
    assert!(said.contains("budget.v1 \"stream/load/{cpu}\""), "{said}");
    w[0].put("marker").await.unwrap();
    o.heard("/load/c2").await;
    o.heard("/load/c0").await;
    assert!(!o.ever("/load/c3"), "the refused publication never left");
}

/// An event writer on `events/alarms/{src}` for `src`.
fn alarm(o: &Owner, src: &str) -> zenkey::writer::EventWriter {
    o.svc
        .event_writer(&iface(), "events/alarms/{src}", &one("src", src))
        .unwrap()
}

/// §6 steps 1 and 3: two sources within the 2 s retention, at the bound of
/// 2; once the retention passes, a third source is a member.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s6_an_event_at_its_bound() {
    let _serial = SERIAL.lock().await;
    let o = owner(None).await;
    alarm(&o, "a").put("ok").await.unwrap();
    alarm(&o, "b").put("ok").await.unwrap();
    o.heard_event("/alarms/b/").await;
    tokio::time::sleep(Duration::from_millis(2100)).await;
    alarm(&o, "c")
        .put("ok")
        .await
        .expect("a and b are past their retention");
    o.heard_event("/alarms/c/").await;
}

/// §6 step 2: a third source while two have occurrences within the
/// retention is refused, nothing published.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s6_an_event_past_its_bound() {
    let _serial = SERIAL.lock().await;
    let o = owner(None).await;
    let a = alarm(&o, "a");
    a.put("ok").await.unwrap();
    alarm(&o, "b").put("ok").await.unwrap();
    let (b, said) = breach(alarm(&o, "c").put("ok").await.unwrap_err());
    assert_eq!(
        b,
        zenkey::budget::Breach::Bound {
            bound: 2,
            source: zenkey::budget::Source::Contract,
            live: 2
        },
        "{said}"
    );
    assert!(
        said.contains("zk2/lab/budget/budget.v1/events/alarms/c would be a new live member"),
        "{said}"
    );
    a.put("marker").await.unwrap();
    o.heard_event("/alarms/b/").await;
    eventually("a's second occurrence is heard", || async {
        o.keys
            .lock()
            .unwrap()
            .iter()
            .filter(|k| k.contains("/alarms/a/"))
            .count()
            == 2
    })
    .await;
    assert!(!o.ever("/alarms/c/"), "the refused occurrence never left");
}

/// §7: `burst(3/h)` — three occurrences of one source, then a fourth within
/// the hour refused, naming the rate; another source's is its own.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s7_an_owner_keeps_its_rate() {
    let _serial = SERIAL.lock().await;
    let o = owner(None).await;
    let a = alarm(&o, "a");
    for _ in 0..3 {
        a.put("ok").await.unwrap();
    }
    let (b, said) = breach(a.put("ok").await.unwrap_err());
    assert!(
        matches!(b, zenkey::budget::Breach::Rate { allowed: 3, .. }),
        "{said}"
    );
    assert!(
        said.contains("beyond its rate burst(3/h), which allows 3 within an hour"),
        "{said}"
    );
    let wait = a.next_allowed();
    assert!(
        wait > Duration::from_secs(3500) && wait <= Duration::from_secs(3600),
        "the rest of the first one's hour: {wait:?}"
    );
    alarm(&o, "b")
        .put("ok")
        .await
        .expect("the rate bounds each member");
    o.heard_event("/alarms/b/").await;
    // Each occurrence is a fresh key, so b's can be heard before a's third:
    // wait for a's three, never count them at b's receipt.
    let heard_a = || {
        o.keys
            .lock()
            .unwrap()
            .iter()
            .filter(|k| k.contains("/alarms/a/"))
            .count()
    };
    eventually("a's three occurrences are heard", || async {
        heard_a() >= 3
    })
    .await;
    assert_eq!(heard_a(), 3, "the fourth never left");
}

/// A newcomer's contract (#937): one templated stream, its `cardinality`
/// written as a number, then as `"unbounded"`, and nothing else.
const SENSORS: &str = r#"
[interface]
name = "sensors"
major = 1
minor = 0

[resources."temperature/{sensor}"]
kind = "stream"
type = { raw = "text/plain" }
params = { sensor = "string" }
cardinality = CARDINALITY
"#;

/// #937: a service with one templated resource needs nothing beyond its
/// contract and a configuration naming its address. The contract declares
/// the `cardinality`; the application declares no member token (the
/// template has no `epoch`, core §8.1), configures no tokenless set (the
/// deployment's, §8.1), and states no bound (§3.3): it declares a writer,
/// starts, and puts. The runtime holds the interface token and keeps the
/// contract's bound (§2.7): a third member past `cardinality = 2` is
/// refused, and under `"unbounded"` (§2.2, 0.57) none is.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_templated_service_needs_nothing_beyond_its_contract() {
    use zenkey::model::budget::Bound;
    let _serial = SERIAL.lock().await;
    let sensors: IfaceId = "sensors.v1".parse().unwrap();
    let resource = "stream/temperature/{sensor}";
    for (written, bound) in [("2", Bound::Of(2)), ("\"unbounded\"", Bound::NoCeiling)] {
        let l = load_str(
            &SENSORS.replace("CARDINALITY", written),
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
            None,
        );
        assert!(l.report.0.is_empty(), "no finding at all:\n{}", l.report);
        let contract = l.contract.expect("sensors.v1 loads");
        let (_r, ep) = router(None).await;
        let s = client(&ep).await;
        let reader = client(&ep).await;
        let keys: Arc<Mutex<Vec<String>>> = Arc::default();
        let k = Arc::clone(&keys);
        let _sub = reader
            .declare_subscriber("zk2/lab/sensors/sensors.v1/**")
            .callback(move |s| k.lock().unwrap().push(s.key_expr().as_str().to_owned()))
            .await
            .unwrap();
        let heard = |tail: &str| keys.lock().unwrap().iter().any(|k| k.ends_with(tail));

        // The whole of the owner's setup: the contract, its address, a writer.
        let mut b = ServiceBuilder::new(&s, ServiceConfig::new("lab/sensors".parse().unwrap()));
        b.implement(Implementation::new(contract)).unwrap();
        let a = b
            .declare_writer(&sensors, resource, &one("sensor", "a"))
            .await
            .unwrap();
        let svc = b.start().await.unwrap();

        assert_eq!(
            svc.tokens_held(),
            vec![sensors.clone()],
            "its interface token"
        );
        assert!(
            !svc.holds_member(&sensors, "a"),
            "no member token without `epoch`"
        );
        let d: serde_json::Value = serde_json::from_slice(&svc.descriptor_bytes()).unwrap();
        let entry = &d["interfaces"][0];
        assert_eq!(entry["iface"], "sensors.v1");
        assert_eq!(entry["token"], true, "no tokenless set: {d}");
        // The descriptor leaves an empty map out (core §3.3's empty
        // members): absent is no lower bound stated.
        assert!(entry.get("cardinality").is_none(), "no bound stated: {d}");

        // A stream put before the reader's subscription reaches the owner
        // is dropped at its source: put again until one is heard. Putting
        // on a live member adds none (§2.7).
        eventually("a member is heard", || async {
            a.put("21.5").await.unwrap();
            heard("/temperature/a")
        })
        .await;
        let b2 = svc
            .writer(&sensors, resource, &one("sensor", "b"))
            .await
            .unwrap();
        b2.put("19.0").await.unwrap();
        let c = svc
            .writer(&sensors, resource, &one("sensor", "c"))
            .await
            .unwrap();
        let third = c.put("18.5").await;
        let (live, got, source) = svc.budget(&sensors, resource).unwrap().unwrap();
        assert_eq!(got, bound, "the contract's bound, from {written}");
        assert_eq!(source, zenkey::budget::Source::Contract);
        match bound {
            Bound::Of(n) => {
                let (breach, said) = breach(third.unwrap_err());
                assert_eq!(
                    breach,
                    zenkey::budget::Breach::Bound {
                        bound: n,
                        source: zenkey::budget::Source::Contract,
                        live: 2
                    },
                    "{said}"
                );
                assert_eq!(live, 2);
            }
            _ => {
                third.expect("no ceiling refuses no member");
                assert_eq!(live, 0, "no ceiling tracks nothing");
            }
        }
        svc.close().await.unwrap();
    }
}
