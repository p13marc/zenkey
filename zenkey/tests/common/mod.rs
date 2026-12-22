//! Shared fixtures for the scenario suites (`spec/scenarios/`): in-process
//! routers and clients on ephemeral ports, and the test contracts.
//!
//! The scenarios' convention (`spec/scenarios/README.md`): R1 and R2 are
//! routers, linked R2 → R1; owners, consumers and callers are client
//! sessions. Nothing here names a port: a router listens on port 0 and the
//! suite reads back what it bound.

// Each suite includes the whole module and uses the part it needs.
#![allow(dead_code)]

use std::path::Path;
use std::time::Duration;

use zenkey::model::contract::{Contract, load_path};
use zenkey::model::grammar::Addr;
use zenkey::{Implementation, ServiceConfig};

pub mod compact_owner;
pub mod forms_owner;
pub mod panic_watchdog;
pub mod snapshot_owner;

/// The scenarios' reply timeout (`spec/scenarios/README.md`: 1 s unless
/// stated).
pub const T: Duration = Duration::from_secs(1);

/// How long a suite waits before calling a hang a hang. A net, not an
/// assertion: every use returns the moment its event arrives, and these
/// suites run beside every other test binary.
pub const SETTLE: Duration = Duration::from_secs(20);

fn base_config() -> zenoh::Config {
    panic_watchdog::install();
    let mut c = zenoh::Config::default();
    c.insert_json5("scouting/multicast/enabled", "false")
        .unwrap();
    c.insert_json5("scouting/gossip/enabled", "false").unwrap();
    c
}

async fn bound(s: &zenoh::Session) -> String {
    s.info()
        .locators()
        .await
        .into_iter()
        .map(|l| l.to_string())
        .find(|l| l.starts_with("tcp/127."))
        .expect("a loopback tcp listener")
}

/// A router listening on an ephemeral port, connected to `upstream` if
/// given. Returns the router and the endpoint it listens on.
pub async fn router(upstream: Option<&str>) -> (zenoh::Session, String) {
    let mut c = base_config();
    c.insert_json5("mode", "\"router\"").unwrap();
    c.insert_json5("listen/endpoints", "[\"tcp/127.0.0.1:0\"]")
        .unwrap();
    if let Some(up) = upstream {
        c.insert_json5("connect/endpoints", &format!("[\"{up}\"]"))
            .unwrap();
    }
    let r = zenoh::open(c).await.expect("router");
    let ep = bound(&r).await;
    (r, ep)
}

/// A client of the router at `endpoint`, in `namespace` if given.
pub async fn client_ns(endpoint: &str, namespace: Option<&str>) -> zenoh::Session {
    let mut c = base_config();
    c.insert_json5("mode", "\"client\"").unwrap();
    c.insert_json5("connect/endpoints", &format!("[\"{endpoint}\"]"))
        .unwrap();
    if let Some(ns) = namespace {
        c.insert_json5("namespace", &format!("\"{ns}\"")).unwrap();
    }
    zenoh::open(c).await.expect("client")
}

pub async fn client(endpoint: &str) -> zenoh::Session {
    client_ns(endpoint, None).await
}

/// A client like [`client`], with more configuration inserted, each a
/// (key, JSON5 value) pair, as [`router_with`]: a session's
/// `routing/interests/timeout`, for one.
pub async fn client_with(endpoint: &str, extra: &[(&str, &str)]) -> zenoh::Session {
    let mut c = base_config();
    c.insert_json5("mode", "\"client\"").unwrap();
    c.insert_json5("connect/endpoints", &format!("[\"{endpoint}\"]"))
        .unwrap();
    for (k, v) in extra {
        c.insert_json5(k, v).unwrap();
    }
    zenoh::open(c).await.expect("client")
}

/// A test contract from `tests/contracts/`.
pub fn contract(name: &str) -> Contract {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/contracts")
        .join(format!("{name}.toml"));
    let l = load_path(&path);
    l.contract
        .unwrap_or_else(|| panic!("{name} does not load:\n{}", l.report))
}

/// A contract from `examples/zk2/`, by its path without `.toml`.
pub fn example(path: &str) -> Contract {
    let full = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../examples/zk2")
        .join(format!("{path}.toml"));
    let l = load_path(&full);
    l.contract
        .unwrap_or_else(|| panic!("{path} does not load:\n{}", l.report))
}

pub fn imp(name: &str) -> Implementation {
    Implementation::new(contract(name))
}

/// A test's copy of a standard contract, `spec/profiles/<path>`, its every
/// `"freshness.ttl_s" = <standard>` set to `ttl_s`: made in memory, never
/// published, never in `spec/`. The short-horizon copy the profiles'
/// scenario conventions allow a runner (#1151's third part).
pub fn short_horizon(path: &str, standard: u64, ttl_s: u64) -> Implementation {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../spec/profiles")
        .join(path);
    let text = std::fs::read_to_string(&path).unwrap();
    let copy = text.replace(
        &format!("\"freshness.ttl_s\" = {standard}"),
        &format!("\"freshness.ttl_s\" = {ttl_s}"),
    );
    assert_ne!(
        copy,
        text,
        "{} holds no horizon of {standard} s",
        path.display()
    );
    let l = zenkey::model::contract::load_str(&copy, path.parent().unwrap(), None);
    Implementation::new(l.contract.unwrap_or_else(|| panic!("{}", l.report)))
}

pub fn addr(s: &str) -> Addr {
    s.parse().expect("an address")
}

pub fn config(address: &str) -> ServiceConfig {
    ServiceConfig::new(addr(address))
}

/// Polls `f` until it holds, failing after [`SETTLE`].
pub async fn eventually<F, Fut>(what: &str, mut f: F)
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    let deadline = tokio::time::Instant::now() + SETTLE;
    while !f().await {
        assert!(tokio::time::Instant::now() < deadline, "never: {what}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// [`eventually`] for a value: polls `f` until it returns `Some`, within
/// [`SETTLE`], and returns what that poll found. A bus read is never made
/// twice: a second read can miss what the first saw (a liveliness read
/// under load comes back without a token the poll before it found), so
/// the value is the one the poll found.
pub async fn eventually_some<T, F, Fut>(what: &str, mut f: F) -> T
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Option<T>>,
{
    let deadline = tokio::time::Instant::now() + SETTLE;
    loop {
        if let Some(v) = f().await {
            return v;
        }
        assert!(tokio::time::Instant::now() < deadline, "never: {what}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// A link between two routers that a test can cut, stall and heal: a TCP
/// proxy on an ephemeral port.
/// - **Cutting** closes every forwarded connection and refuses new ones
///   until healed, so zenoh sees the link drop at once.
/// - **Stalling** stops forwarding both ways and closes nothing: the link
///   goes silent, as a pulled cable or a radio out of range does, and only
///   zenoh's lease can tell (`spec/scenarios/budget.md` §2).
/// - **Counting**: every byte it forwards toward the side that connected
///   is counted, so a test reads what crossed toward a far session
///   (`spec/scenarios/constrained.md` §7); and, on [`link_to`]'s, what the
///   connecting side sends can be copied, so a test reads what a first-hop
///   device declared toward its router (`constrained.md` §10).
/// - **Losing** ([`lossy_link_to`]): on request, the next batch the
///   connecting side sends, or the next that holds a given text, is
///   dropped, once, and the link stays up: a frame a medium with no ARQ
///   lost below zenoh (`constrained.md` §9). It reads the stream link's
///   framing, each batch after its 2-byte length, and never drops a
///   keep-alive.
pub struct Link {
    endpoint: String,
    cut: std::sync::Arc<std::sync::atomic::AtomicBool>,
    stalled: std::sync::Arc<std::sync::atomic::AtomicBool>,
    down: std::sync::Arc<std::sync::atomic::AtomicU64>,
    capture: Capture,
    capture_up: Capture,
    loss: Loss,
    conns: std::sync::Arc<std::sync::Mutex<Vec<tokio::task::AbortHandle>>>,
    _accept: tokio::task::JoinHandle<()>,
}

impl Link {
    /// The endpoint the downstream router connects to.
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    pub fn cut(&self) {
        self.cut.store(true, std::sync::atomic::Ordering::SeqCst);
        self.stalled
            .store(false, std::sync::atomic::Ordering::SeqCst);
        for c in self.conns.lock().unwrap().drain(..) {
            c.abort();
        }
    }

    /// Stops forwarding without closing anything (see [`Link`]).
    pub fn stall(&self) {
        self.stalled
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn heal(&self) {
        self.cut.store(false, std::sync::atomic::Ordering::SeqCst);
        self.stalled
            .store(false, std::sync::atomic::Ordering::SeqCst);
    }

    /// The bytes forwarded so far from the upstream end toward the side
    /// that connected: what crossed toward it, TCP's own framing apart.
    pub fn sent_down(&self) -> u64 {
        self.down.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Starts keeping a copy of the bytes forwarded toward the side that
    /// connected, from now on, dropping what was kept.
    pub fn capture_down(&self) {
        *self.capture.lock().unwrap() = Some(Vec::new());
    }

    /// The bytes kept since [`Link::capture_down`], which stops keeping
    /// them.
    pub fn captured_down(&self) -> Vec<u8> {
        self.capture.lock().unwrap().take().unwrap_or_default()
    }

    /// Starts keeping a copy of the bytes the connecting side sends, from
    /// now on, dropping what was kept. A [`lossy_link_to`] keeps none.
    pub fn capture_up(&self) {
        *self.capture_up.lock().unwrap() = Some(Vec::new());
    }

    /// The bytes kept since [`Link::capture_up`], which stops keeping them.
    pub fn captured_up(&self) -> Vec<u8> {
        self.capture_up.lock().unwrap().take().unwrap_or_default()
    }

    /// Drops the next batch the connecting side sends that holds `text`,
    /// once (see [`Link`]).
    pub fn lose_up(&self, text: &str) {
        *self.loss.armed.lock().unwrap() = Some(Arm::Text(text.as_bytes().to_vec()));
    }

    /// Drops the next batch the connecting side sends but a keep-alive,
    /// once (see [`Link`]).
    pub fn lose_next_up(&self) {
        *self.loss.armed.lock().unwrap() = Some(Arm::Next);
    }

    /// Drops every batch the connecting side sends but a keep-alive for
    /// `window`, the transport left up: a radio's short outage, as
    /// `redeclare.sh`'s cut (see [`Link`]).
    pub fn lose_up_for(&self, window: Duration) {
        *self.loss.armed.lock().unwrap() = Some(Arm::Until(std::time::Instant::now() + window));
    }

    /// How many batches [`Link::lose_up`] dropped.
    pub fn lost_up(&self) -> u64 {
        self.loss.lost.load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// What a [`Link`] drops of what the connecting side sends.
#[derive(Clone, Default)]
struct Loss {
    armed: std::sync::Arc<std::sync::Mutex<Option<Arm>>>,
    lost: std::sync::Arc<std::sync::atomic::AtomicU64>,
}

/// Which batch a [`Loss`] drops next.
enum Arm {
    /// The next one holding these bytes.
    Text(Vec<u8>),
    /// The next one but a keep-alive.
    Next,
    /// Every one but a keep-alive until then.
    Until(std::time::Instant),
}

/// zenoh 1.10.1's `KeepAlive`, a transport message with no field: a batch
/// of one byte after the stream link's length.
const KEEP_ALIVE: u8 = 0x04;

/// [`pump`] for the connecting side's direction: it forwards whole
/// batches, read by the stream link's 2-byte little-endian length, and
/// drops the one [`Loss`] is armed for.
async fn pump_framed(
    mut from: tokio::net::tcp::OwnedReadHalf,
    mut to: tokio::net::tcp::OwnedWriteHalf,
    stalled: std::sync::Arc<std::sync::atomic::AtomicBool>,
    loss: Loss,
) {
    use std::sync::atomic::Ordering;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut buf = vec![0u8; 64 * 1024];
    let mut pending: Vec<u8> = Vec::new();
    loop {
        while stalled.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let n = match from.read(&mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        while stalled.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        pending.extend_from_slice(&buf[..n]);
        let mut out: Vec<u8> = Vec::new();
        while pending.len() >= 2 {
            let len = usize::from(u16::from_le_bytes([pending[0], pending[1]]));
            if pending.len() < 2 + len {
                break;
            }
            let batch: Vec<u8> = pending.drain(..2 + len).collect();
            let mut armed = loss.armed.lock().unwrap();
            let keep_alive = batch.len() == 3 && batch[2] == KEEP_ALIVE;
            if matches!(armed.as_ref(), Some(Arm::Until(t)) if std::time::Instant::now() >= *t) {
                *armed = None;
            }
            let hit = !keep_alive
                && match armed.as_ref() {
                    Some(Arm::Text(t)) => batch.windows(t.len()).any(|w| w == t.as_slice()),
                    Some(Arm::Next | Arm::Until(_)) => true,
                    None => false,
                };
            if hit {
                if !matches!(armed.as_ref(), Some(Arm::Until(_))) {
                    *armed = None;
                }
                loss.lost.fetch_add(1, Ordering::SeqCst);
            } else {
                out.extend_from_slice(&batch);
            }
        }
        if !out.is_empty() && to.write_all(&out).await.is_err() {
            break;
        }
    }
    let _ = to.shutdown().await;
}

/// A [`Link`]'s copy of what it forwarded toward the side that connected,
/// while a test keeps one.
type Capture = std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>>;

/// What a pump counts and copies of what it forwards.
#[derive(Clone)]
struct Tally {
    count: std::sync::Arc<std::sync::atomic::AtomicU64>,
    capture: Capture,
}

/// Forwards `from` to `to` until either side closes, holding still while
/// `stalled` is set: nothing read, nothing written. Each chunk is counted,
/// and copied while a capture is kept, by `tally` when given, before it is
/// written.
async fn pump(
    mut from: tokio::net::tcp::OwnedReadHalf,
    mut to: tokio::net::tcp::OwnedWriteHalf,
    stalled: std::sync::Arc<std::sync::atomic::AtomicBool>,
    tally: Option<Tally>,
) {
    use std::sync::atomic::Ordering;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let hold = async || {
        while stalled.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        hold().await;
        let n = match from.read(&mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        hold().await;
        if let Some(t) = &tally {
            if let Some(kept) = t.capture.lock().unwrap().as_mut() {
                kept.extend_from_slice(&buf[..n]);
            }
            t.count.fetch_add(n as u64, Ordering::SeqCst);
        }
        if to.write_all(&buf[..n]).await.is_err() {
            break;
        }
    }
    let _ = to.shutdown().await;
}

/// [`pump`], each chunk written `delay` after it was read, in the order
/// read ([`delayed_link_to`]). Reading goes on while chunks wait, so the
/// delay is a latency and no limit on the rate.
async fn pump_delayed(
    mut from: tokio::net::tcp::OwnedReadHalf,
    mut to: tokio::net::tcp::OwnedWriteHalf,
    stalled: std::sync::Arc<std::sync::atomic::AtomicBool>,
    tally: Option<Tally>,
    delay: Duration,
) {
    use std::sync::atomic::Ordering;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(tokio::time::Instant, Vec<u8>)>();
    let read = async move {
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            while stalled.load(Ordering::SeqCst) {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            let n = match from.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            if let Some(t) = &tally {
                if let Some(kept) = t.capture.lock().unwrap().as_mut() {
                    kept.extend_from_slice(&buf[..n]);
                }
                t.count.fetch_add(n as u64, Ordering::SeqCst);
            }
            if tx
                .send((tokio::time::Instant::now() + delay, buf[..n].to_vec()))
                .is_err()
            {
                break;
            }
        }
    };
    let write = async move {
        while let Some((due, chunk)) = rx.recv().await {
            tokio::time::sleep_until(due).await;
            if to.write_all(&chunk).await.is_err() {
                break;
            }
        }
        let _ = to.shutdown().await;
    };
    tokio::join!(read, write);
}

/// A client of `endpoint` that retries fast after losing it (100 ms, at
/// most 500 ms between attempts): a tool behind a [`Link`] a test cuts and
/// heals.
pub async fn retrying_client(endpoint: &str) -> zenoh::Session {
    let mut c = base_config();
    c.insert_json5("mode", "\"client\"").unwrap();
    c.insert_json5("connect/endpoints", &format!("[\"{endpoint}\"]"))
        .unwrap();
    c.insert_json5(
        "connect/retry",
        "{ period_init_ms: 100, period_max_ms: 500, period_increase_factor: 1.5 }",
    )
    .unwrap();
    zenoh::open(c).await.expect("client")
}

/// A [`Link`] forwarding to `upstream` (`tcp/127.0.0.1:<port>`).
pub async fn link_to(upstream: &str) -> Link {
    link_with(upstream, false, Duration::ZERO).await
}

/// [`link_to`], able to lose a batch ([`Link::lose_up`]): it reads the
/// connecting side's stream as zenoh frames it.
pub async fn lossy_link_to(upstream: &str) -> Link {
    link_with(upstream, true, Duration::ZERO).await
}

/// [`link_to`], forwarding each chunk toward the side that connected
/// `delay` after it read it, in order: a slow medium's one-way time, so a
/// reply asked from that side comes back at least `delay` after it was
/// asked. What that side sends crosses at once.
pub async fn delayed_link_to(upstream: &str, delay: Duration) -> Link {
    link_with(upstream, false, delay).await
}

async fn link_with(upstream: &str, framed: bool, delay: Duration) -> Link {
    use std::sync::atomic::Ordering;
    let target = upstream.trim_start_matches("tcp/").to_owned();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("tcp/{}", listener.local_addr().unwrap());
    let cut = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stalled = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let conns: std::sync::Arc<std::sync::Mutex<Vec<tokio::task::AbortHandle>>> = Default::default();
    let down = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let capture = Capture::default();
    let capture_up = Capture::default();
    let loss = Loss::default();
    let lossy = loss.clone();
    let tally = Tally {
        count: std::sync::Arc::clone(&down),
        capture: std::sync::Arc::clone(&capture),
    };
    let tally_up = Tally {
        count: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)),
        capture: std::sync::Arc::clone(&capture_up),
    };
    let (c, st, cs) = (
        std::sync::Arc::clone(&cut),
        std::sync::Arc::clone(&stalled),
        std::sync::Arc::clone(&conns),
    );
    let accept = tokio::spawn(async move {
        while let Ok((down, _)) = listener.accept().await {
            if c.load(Ordering::SeqCst) {
                continue;
            }
            let Ok(up) = tokio::net::TcpStream::connect(&target).await else {
                continue;
            };
            let (down_rd, down_wr) = down.into_split();
            let (up_rd, up_wr) = up.into_split();
            let (a, b) = (std::sync::Arc::clone(&st), std::sync::Arc::clone(&st));
            let counted = Some(tally.clone());
            let counted_up = Some(tally_up.clone());
            let lossy = lossy.clone();
            let h = tokio::spawn(async move {
                let up = async {
                    if framed {
                        pump_framed(down_rd, up_wr, a, lossy).await;
                    } else {
                        pump(down_rd, up_wr, a, counted_up).await;
                    }
                };
                let down = async {
                    if delay.is_zero() {
                        pump(up_rd, down_wr, b, counted).await;
                    } else {
                        pump_delayed(up_rd, down_wr, b, counted, delay).await;
                    }
                };
                tokio::join!(up, down);
            });
            cs.lock().unwrap().push(h.abort_handle());
        }
    });
    Link {
        endpoint,
        cut,
        stalled,
        down,
        capture,
        capture_up,
        loss,
        conns,
        _accept: accept,
    }
}

/// A router connected to `upstream` through `link`, retrying fast after a
/// cut (100 ms, at most 500 ms between attempts).
pub async fn router_via(link: &Link) -> (zenoh::Session, String) {
    router_via_with(link, &[]).await
}

/// [`router_via`], with more configuration inserted, as [`router_with`].
pub async fn router_via_with(link: &Link, extra: &[(&str, &str)]) -> (zenoh::Session, String) {
    let mut c = base_config();
    c.insert_json5("mode", "\"router\"").unwrap();
    c.insert_json5("listen/endpoints", "[\"tcp/127.0.0.1:0\"]")
        .unwrap();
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
    let r = zenoh::open(c).await.expect("router");
    let ep = bound(&r).await;
    (r, ep)
}

/// A router like [`router`], with more configuration inserted, each a
/// (key, JSON5 value) pair: access control, for one.
pub async fn router_with(
    upstream: Option<&str>,
    extra: &[(&str, &str)],
) -> (zenoh::Session, String) {
    let mut c = base_config();
    c.insert_json5("mode", "\"router\"").unwrap();
    c.insert_json5("listen/endpoints", "[\"tcp/127.0.0.1:0\"]")
        .unwrap();
    if let Some(up) = upstream {
        c.insert_json5("connect/endpoints", &format!("[\"{up}\"]"))
            .unwrap();
    }
    for (k, v) in extra {
        c.insert_json5(k, v).unwrap();
    }
    let r = zenoh::open(c).await.expect("router");
    let ep = bound(&r).await;
    (r, ep)
}

/// A peer whose only endpoint is `endpoint`, retrying fast after losing it
/// (100 ms, at most 500 ms between attempts: `redundancy.v1`'s scenarios
/// §5, text 0.2, F-205). With `listen`, it listens on an ephemeral port of
/// `endpoint`'s own loopback address too; with `gossip`, it takes part in
/// zenoh's gossip scouting, its default, by which peers that listen learn of
/// each other through a router. `endpoint` is `tcp/<address>:<port>`, as
/// [`router`] gives it.
pub async fn peer(endpoint: &str, listen: bool, gossip: bool) -> zenoh::Session {
    zenoh::open(peer_config(endpoint, listen, gossip))
        .await
        .expect("peer")
}

/// [`peer`], its session stamping every write: a `redundancy.v1`
/// candidate's (§2.10), which the runtime refuses otherwise (F-467).
pub async fn stamping_peer(endpoint: &str, listen: bool, gossip: bool) -> zenoh::Session {
    let mut c = peer_config(endpoint, listen, gossip);
    c.insert_json5("timestamping/enabled", "true").unwrap();
    zenoh::open(c).await.expect("a candidate's peer")
}

fn peer_config(endpoint: &str, listen: bool, gossip: bool) -> zenoh::Config {
    let mut c = base_config();
    c.insert_json5("mode", "\"peer\"").unwrap();
    c.insert_json5("connect/endpoints", &format!("[\"{endpoint}\"]"))
        .unwrap();
    c.insert_json5(
        "connect/retry",
        "{ period_init_ms: 100, period_max_ms: 500, period_increase_factor: 1.5 }",
    )
    .unwrap();
    let host = (endpoint.strip_prefix("tcp/"))
        .and_then(|e| e.rsplit_once(':'))
        .map_or("127.0.0.1", |(host, _)| host);
    let listen = if listen {
        format!("[\"tcp/{host}:0\"]")
    } else {
        "[]".to_owned()
    };
    c.insert_json5("listen/endpoints", &listen).unwrap();
    c.insert_json5(
        "scouting/gossip/enabled",
        if gossip { "true" } else { "false" },
    )
    .unwrap();
    c
}

/// A GET's reply as the per-key replies it stands for (core §4.2, "What a
/// profile reads"; #977's E3): a snapshot's page its entries, each on its
/// member's key; every other reply as it came.
pub fn replies(s: zenoh::sample::Sample) -> Vec<zenoh::sample::Sample> {
    match zenkey::inband::read(s.clone()) {
        zenkey::inband::Read::Snapshot { page: Ok(p), .. } => zenkey::inband::replies(&s, &p),
        _ => vec![s],
    }
}

/// [`replies`], each live entry stamped with its confirmation as the
/// runtime's consumer stamps it (`zenkey::inband::replies_confirmed`,
/// `freshness.v2` §2.6), its time from the deployment epoch 0.
pub fn replies_aged(s: zenoh::sample::Sample) -> Vec<zenoh::sample::Sample> {
    match zenkey::inband::read(s.clone()) {
        zenkey::inband::Read::Snapshot { page: Ok(p), .. } => {
            zenkey::inband::replies_confirmed(&s, &p, 0)
        }
        _ => vec![s],
    }
}

/// A member read's page as the reply its one entry stands for, on the
/// page's own key (core §4.2: its id empty); every other sample as it came.
fn entry(s: zenoh::sample::Sample) -> zenoh::sample::Sample {
    let mut r = replies(s.clone());
    if r.len() == 1 && r[0].key_expr() == s.key_expr() {
        r.remove(0)
    } else {
        s
    }
}

/// A sample read as a reader reads it (core §4.3, §7.5): a put that
/// carries the zk2c envelope with its record as its payload, a member
/// read's page as its entry's, every other sample unchanged.
pub fn strip(s: zenoh::sample::Sample) -> zenoh::sample::Sample {
    zenkey::inband::read(entry(s)).into_sample()
}

/// A sample's payload as its record: [`strip`]'s.
pub fn record(s: &zenoh::sample::Sample) -> Vec<u8> {
    strip(s.clone()).payload().to_bytes().into_owned()
}

/// The instant an event's time names (core §2.6, §7.5's form 4) under the
/// deployment epoch `epoch`, in seconds: `None` for an unknown time.
pub fn instant(t: zenkey::model::collection::Time, epoch: i64) -> Option<std::time::SystemTime> {
    let ms = u64::try_from(t.unix_ms(epoch)?).ok()?;
    Some(std::time::UNIX_EPOCH + std::time::Duration::from_millis(ms))
}

/// When a put on an event key says its occurrence happened, under the
/// deployment epoch `epoch`: `None` for no event, or an unknown time.
pub fn occurred(s: &zenoh::sample::Sample, epoch: i64) -> Option<std::time::SystemTime> {
    instant(zenkey::inband::event_time(s)?, epoch)
}

/// A sample's in-band stamp, when it carries the envelope; a member read's
/// page's, its entry's.
pub fn inband(s: &zenoh::sample::Sample) -> Option<zenkey::model::wire::Stamp> {
    zenkey::inband::stamp(&entry(s.clone()))
}

/// One heartbeat as a raw subscriber reads it (`freshness.v2` §2.4, core
/// §7.5's form 6): its arrival, its CH tag, its key's run and seq, and its
/// body read with the covered revision's collections.
#[derive(Debug, Clone)]
pub struct Beat {
    pub at: std::time::Instant,
    pub tag: zenkey::model::wire::Tag,
    pub stamp: zenkey::model::wire::Stamp,
    pub hb: zenkey::model::heartbeat::Heartbeat,
    /// The put's payload's length in bytes, its envelope included.
    pub len: usize,
}

/// The heartbeats a [`heartbeats`] subscriber heard, in arrival order.
pub type Beats = std::sync::Arc<std::sync::Mutex<Vec<Beat>>>;

/// A raw subscriber on the heartbeat key `key`, each heartbeat read with
/// `layout` (#978's F4: health.v1, alarms.v1 and config.v1 are confirmed so).
pub async fn heartbeats(
    s: &zenoh::Session,
    key: &str,
    layout: zenkey::model::heartbeat::Layout,
) -> (zenoh::pubsub::Subscriber<()>, Beats) {
    use zenkey::model::wire::{Envelope, Form};
    let beats: Beats = std::sync::Arc::default();
    let w = std::sync::Arc::clone(&beats);
    let sub = s
        .declare_subscriber(key.to_owned())
        .callback(move |sample| {
            let at = std::time::Instant::now();
            let bytes = sample.payload().to_bytes();
            let e = Envelope::parse(&bytes).expect("an envelope");
            assert_eq!(e.form, Form::Heartbeat, "core §7.5's form 6");
            let hb = zenkey::model::heartbeat::Heartbeat::parse(e.record, &layout)
                .expect("a body of the covered revision's");
            w.lock().unwrap().push(Beat {
                at,
                tag: e.tag,
                stamp: e.stamp,
                hb,
                len: bytes.len(),
            });
        })
        .await
        .unwrap();
    (sub, beats)
}

/// Asserts that `beats` came at most `period` plus `jitter` apart, from
/// `from` to `to`, their seqs consecutive within one run, each with `tag`;
/// returns those in that span.
pub fn assert_cadence(
    beats: &Beats,
    from: std::time::Instant,
    to: std::time::Instant,
    period: Duration,
    jitter: Duration,
    tag: zenkey::model::wire::Tag,
) -> Vec<Beat> {
    let all: Vec<Beat> = beats
        .lock()
        .unwrap()
        .iter()
        .filter(|b| b.at >= from && b.at <= to)
        .cloned()
        .collect();
    assert!(!all.is_empty(), "no heartbeat between the two instants");
    let mut at = from;
    for b in &all {
        assert!(
            b.at - at <= period + jitter,
            "heartbeats more than {period:?} apart: {:?}",
            b.at - at
        );
        assert_eq!(b.tag, tag, "the covered revision's tag");
        at = b.at;
    }
    assert!(to - at <= period + jitter, "no heartbeat near the end");
    for w in all.windows(2) {
        if w[0].stamp.run == w[1].stamp.run {
            assert_eq!(
                w[1].stamp.seq.get(),
                w[0].stamp.seq.get().wrapping_add(1) & zenkey::model::wire::Seq::MAX.get(),
                "consecutive seqs"
            );
        }
    }
    all
}
