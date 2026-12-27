//! The interop owner example (`examples/owner.rs`, #610) as a client of a
//! separate router (#660): what `state.md §1` and `presence.md §1` ask of an
//! owner a black-box scenario watches through R1.
//!
//! The example is compiled into this suite and run in process, through the
//! same `run` (and `run_with`, for its commands) its `main` calls, so the
//! suite needs no built binary. Its `health.v1` (#721) is here too: the
//! knobs and commands a black-box runner drives.

mod common;

#[allow(dead_code)]
#[path = "../examples/owner.rs"]
mod owner;

#[allow(dead_code)]
#[path = "../examples/consume.rs"]
mod consume;

use std::path::Path;
use std::time::Duration;

use common::{SETTLE, T, client, eventually, router};
use zenkey::model::envelope;
use zenkey::model::grammar::{ZkKey, parse};
use zenkey::presence;
use zenoh::query::{ConsolidationMode, QueryTarget, Reply};
use zenoh::sample::{Sample, SampleKind};

async fn line(lines: &flume::Receiver<String>) -> String {
    tokio::time::timeout(SETTLE, lines.recv_async())
        .await
        .expect("a line from the owner")
        .expect("the owner is running")
}

async fn get(
    s: &zenoh::Session,
    key: &str,
    payload: &[u8],
    target: QueryTarget,
    c: ConsolidationMode,
) -> Vec<Reply> {
    let rx = s
        .get(key)
        .payload(payload.to_vec())
        .target(target)
        .consolidation(c)
        .timeout(T)
        .with(flume::unbounded::<Reply>())
        .await
        .unwrap();
    let mut out = Vec::new();
    while let Ok(r) = rx.recv_async().await {
        out.push(r);
    }
    out
}

/// A call of an operation key, raw: `record` in the request form, CH
/// `0x40` (tag 0) under `zenoh/bytes` (core §5.1).
async fn call_raw(
    s: &zenoh::Session,
    key: &str,
    record: &[u8],
    target: QueryTarget,
    c: ConsolidationMode,
) -> Vec<Reply> {
    let mut request = vec![0x40];
    request.extend_from_slice(record);
    get(s, key, &request, target, c).await
}

/// A value reply's record, after its value form's CH and as-of mark.
fn record_of(sample: &zenoh::sample::Sample) -> Vec<u8> {
    let bytes = sample.payload().to_bytes();
    zenkey::model::wire::read_reply(&bytes)
        .expect("a value form")
        .record
        .to_vec()
}

/// An error reply read as the error form: its code and its detail.
fn error_of(e: &zenoh::query::ReplyError) -> (String, Option<Vec<u8>>) {
    assert_eq!(e.encoding().to_string(), "zenoh/bytes");
    let bytes = e.payload().to_bytes();
    let f = envelope::ErrorForm::read("zenoh/bytes", &bytes).expect("an error form");
    (f.code.as_str().to_owned(), f.detail.map(<[u8]>::to_vec))
}

/// `--connect <R1>`: the owner is a client of R1, with the two output lines
/// (`connected`, `ready`). Its state value was put before its tokens, so a
/// GET made the moment the interface token appears finds it (presence.md
/// §1, F-68), under the owner's in-band stamp of the run its descriptor
/// states, with no Zenoh timestamp: a reply carries none, where an
/// unstamped put through R1 carries R1's (state.md §1, core 0.73). Its
/// operations echo, or refuse `app` without a detail (F-65), templated
/// ones included (#670).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_as_a_client_of_a_separate_router() {
    let (r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let tokens = tool
        .liveliness()
        .declare_subscriber("zk2/ex/owner/@zk/**")
        .history(true)
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();

    let contract = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contracts/interop.v1.toml");
    let args: Vec<String> = vec![
        "--connect".into(),
        ep.clone(),
        "ex/owner".into(),
        contract.display().to_string(),
    ];
    let opts = owner::Options::parse(&args).unwrap();
    assert!(owner::Options::parse(&["--listen".into()]).is_err());
    let (say, lines) = flume::unbounded::<String>();
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let running = tokio::spawn(async move {
        owner::run(
            opts,
            move |l| {
                let _ = say.send(l);
            },
            async {
                let _ = stopped.await;
            },
        )
        .await
        .map_err(|e| e.to_string())
    });
    assert_eq!(line(&lines).await, format!("connected {ep}"));

    // The moment the interface token appears: the state, with All + None (S4).
    let state_key = "zk2/ex/owner/interop.v1/state/status";
    let (instance, stamp) = loop {
        let s = tokio::time::timeout(SETTLE, tokens.recv_async())
            .await
            .expect("a token")
            .unwrap();
        if s.kind() != SampleKind::Put {
            continue;
        }
        if let ZkKey::Alive { instance, .. } = parse(s.key_expr().as_str()).unwrap() {
            let replies = get(
                &tool,
                state_key,
                b"",
                QueryTarget::All,
                ConsolidationMode::None,
            )
            .await;
            let values: Vec<_> = replies.iter().filter_map(|r| r.result().ok()).collect();
            assert_eq!(values.len(), 1, "the value it started with is there");
            assert_eq!(common::record(values[0]), b"ok");
            assert_eq!(values[0].timestamp(), None, "no Zenoh timestamp (S2)");
            break (
                instance,
                common::inband(values[0]).expect("an in-band stamp (S2)"),
            );
        }
    };
    let ready = line(&lines).await;
    assert_eq!(ready, format!("ready zk2/ex/owner/@zk/instance/{instance}"));

    // S1: the stamp is the owner's, in band, under the run its descriptor
    // states (core §3.3, §4.3).
    let d = presence::descriptor(&tool, &"ex/owner".parse().unwrap(), &instance, T)
        .await
        .unwrap()
        .into_descriptor()
        .unwrap();
    let owner_zid = d.meta["zid"].as_str().unwrap().to_owned();
    assert_eq!(d.stated_run(), Some(stamp.run), "the descriptor's run");
    assert_ne!(
        owner_zid,
        r1.zid().to_string(),
        "a client, not its own router"
    );
    // The control: an unstamped put through R1 carries R1's zid.
    let third = client(&ep).await;
    let control = tool
        .declare_subscriber("ex/control")
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();
    let got = loop {
        third.put("ex/control", "x").await.unwrap();
        if let Ok(Ok(s)) =
            tokio::time::timeout(Duration::from_millis(100), control.recv_async()).await
        {
            break s;
        }
    };
    assert_eq!(
        got.timestamp().expect("R1 stamps it").get_id().to_string(),
        r1.zid().to_string()
    );

    // The operations: an echo, and `app` without a detail.
    let echo = call_raw(
        &tool,
        "zk2/ex/owner/interop.v1/@op/echo",
        b"ping",
        QueryTarget::BestMatching,
        ConsolidationMode::None,
    )
    .await;
    let value = echo.iter().find_map(|r| r.result().ok()).expect("a value");
    assert_eq!(record_of(value), b"ping");
    let typed = call_raw(
        &tool,
        "zk2/ex/owner/interop.v1/@op/typed",
        br#"{"up": true}"#,
        QueryTarget::BestMatching,
        ConsolidationMode::None,
    )
    .await;
    let err = typed
        .iter()
        .find_map(|r| r.result().err())
        .expect("a refusal");
    assert_eq!(error_of(err), ("app".to_owned(), None));

    // A templated operation is served too (#670, §8.2 "Exposed"): a call
    // whose key binds the parameter is echoed on that member's key; a
    // fan-out that leaves it unbound names no member, so it is refused
    // `internal`, never silent (§5.1).
    let member = "zk2/ex/owner/interop.v1/@op/ports/p1/echo";
    let one = call_raw(
        &tool,
        member,
        b"pong",
        QueryTarget::BestMatching,
        ConsolidationMode::None,
    )
    .await;
    let value = one.iter().find_map(|r| r.result().ok()).expect("a value");
    assert_eq!(value.key_expr().as_str(), member);
    assert_eq!(record_of(value), b"pong");
    let fan = call_raw(
        &tool,
        "zk2/ex/owner/interop.v1/@op/ports/*/echo",
        b"pong",
        QueryTarget::All,
        ConsolidationMode::None,
    )
    .await;
    let err = fan.iter().find_map(|r| r.result().err()).expect("answered");
    assert_eq!(error_of(err).0, "internal");

    // The consume example against it, in process: a raw value prints its
    // record alone, never its form's CH and mark (core §5.1; zk2py round
    // 101's F-479), and a refusal its code and message.
    for (op, want) in [
        ("@op/echo", "call value ping"),
        ("@op/typed", "call refused app "),
    ] {
        let args: Vec<String> = vec![
            ep.clone(),
            "ex/owner".into(),
            contract.display().to_string(),
            "state/status".into(),
            op.into(),
        ];
        let mut said = Vec::new();
        consume::run(&args, |l| said.push(l)).await.unwrap();
        assert_eq!(said.len(), 3, "{op}: {said:?}");
        assert_eq!(said[0], "present ex/owner", "{op}");
        assert_eq!(said[1], format!("state {state_key} - ok"), "{op}");
        assert!(said[2].starts_with(want), "{op}: {said:?}");
        if op == "@op/echo" {
            assert_eq!(said[2], want, "the record alone");
        }
    }

    stop.send(()).unwrap();
    running.await.unwrap().unwrap();
}

/// `@hostid.v1/<service>` (#719): the system is minted under
/// `--hostid-root` before the session opens (hostid.v1 §2.7), and a root
/// without an id stops the owner before it says anything (§2.6).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_with_a_minted_system() {
    let (_r1, ep) = router(None).await;
    let contract = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contracts/interop.v1.toml");
    let root = tempfile::tempdir().unwrap();
    let args = |root: &Path| -> Vec<String> {
        vec![
            "--connect".into(),
            ep.clone(),
            "--hostid-root".into(),
            root.display().to_string(),
            "@hostid.v1/owner".into(),
            contract.display().to_string(),
        ]
    };

    // No id under the root, and a shared file that holds none: refused.
    std::fs::create_dir_all(root.path().join("var/lib/zk2")).unwrap();
    std::fs::write(root.path().join("var/lib/zk2/hostid"), "garbage\n").unwrap();
    let (say, lines) = flume::unbounded::<String>();
    let e = owner::run(
        owner::Options::parse(&args(root.path())).unwrap(),
        move |l| {
            let _ = say.send(l);
        },
        async {},
    )
    .await
    .unwrap_err()
    .to_string();
    assert!(e.contains("/var/lib/zk2/hostid: refused"), "{e}");
    assert!(lines.try_recv().is_err(), "nothing said: no session opened");

    // M1 under the root: the owner comes up at its minted system.
    std::fs::create_dir_all(root.path().join("etc")).unwrap();
    std::fs::write(
        root.path().join("etc/machine-id"),
        "b642b4217b34b1e8d3bd915fc65c4452\n",
    )
    .unwrap();
    let (say, lines) = flume::unbounded::<String>();
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let opts = owner::Options::parse(&args(root.path())).unwrap();
    let running = tokio::spawn(async move {
        owner::run(
            opts,
            move |l| {
                let _ = say.send(l);
            },
            async {
                let _ = stopped.await;
            },
        )
        .await
        .map_err(|e| e.to_string())
    });
    assert_eq!(line(&lines).await, format!("connected {ep}"));
    let ready = line(&lines).await;
    assert!(
        ready.starts_with("ready zk2/h-bbd1aa1db10b/owner/@zk/instance/"),
        "{ready}"
    );
    stop.send(()).unwrap();
    running.await.unwrap().unwrap();
}

/// A running owner example: its output lines, its command sender, its
/// stop, and its task.
struct Running {
    lines: flume::Receiver<String>,
    send: flume::Sender<String>,
    stop: tokio::sync::oneshot::Sender<()>,
    task: tokio::task::JoinHandle<Result<(), String>>,
}

/// Starts the owner example with `args`, through `run_with`.
fn spawn_owner(args: &[&str]) -> Running {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let opts = owner::Options::parse(&args).unwrap();
    let (say, lines) = flume::unbounded::<String>();
    let (send, commands) = flume::unbounded::<String>();
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let task = tokio::spawn(async move {
        owner::run_with(
            opts,
            move |l| {
                let _ = say.send(l);
            },
            commands,
            async {
                let _ = stopped.await;
            },
        )
        .await
        .map_err(|e| e.to_string())
    });
    Running {
        lines,
        send,
        stop,
        task,
    }
}

impl Running {
    /// The owner's answer to one command line.
    async fn ask(&self, cmd: &str) -> String {
        self.send.send(cmd.to_owned()).unwrap();
        line(&self.lines).await
    }

    async fn stop(self) {
        self.stop.send(()).unwrap();
        self.task.await.unwrap().unwrap();
    }
}

/// The payloads of a state GET (All + None, S4).
async fn state(tool: &zenoh::Session, key: &str) -> Vec<Vec<u8>> {
    get(tool, key, b"", QueryTarget::All, ConsolidationMode::None)
        .await
        .into_iter()
        .filter_map(|r| r.into_result().ok())
        // A snapshot's page is its entries (core §4.2; #977's E3).
        .flat_map(common::replies)
        .filter(|s| s.kind() == zenoh::sample::SampleKind::Put)
        .map(|s| common::record(&s))
        .collect()
}

/// `health.v1` in the owner example (#721): the standard contract among
/// the files is the runtime's to implement, the status and checks given on
/// the command line are put before the tokens, and the commands move them,
/// each answered with what is published.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_implements_health() {
    use zenkey::health::v1;
    use zenkey::prost::Message as _;

    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let faults = tool
        .declare_subscriber("zk2/ex/healthy/health.v1/stream/faults")
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();
    let standard =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/profiles/health/health.v1.toml");
    let standard = standard.display().to_string();
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--health-status",
        "OK:serving",
        "--health-check",
        "disk=OK:70% used",
        "--tokenless",
        "health.v1",
        "ex/healthy",
        &standard,
    ]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let ready = line(&o.lines).await;
    let instance = ready.rsplit('/').next().unwrap().parse().unwrap();
    // `ready` comes before the declarations reach R1: wait for the
    // descriptor, which follows the state queryables (§8.2).
    let addr = "ex/healthy".parse().unwrap();
    let d = loop {
        match presence::descriptor(&tool, &addr, &instance, T)
            .await
            .unwrap()
        {
            presence::Found::Nothing => continue,
            found => break found.into_descriptor().unwrap(),
        }
    };
    let e = d
        .interfaces
        .iter()
        .find(|e| e.iface == "health.v1")
        .unwrap();
    assert_eq!(
        e.contract,
        format!("sha256:{}", zenkey::health::FINGERPRINT)
    );
    assert!(!e.token, "in the tokenless set");
    let status = state(&tool, "zk2/ex/healthy/health.v1/state/status").await;
    let s = v1::Status::decode(status[0].as_slice()).unwrap();
    assert_eq!((s.level, s.reason.as_str()), (1, "serving"));

    assert_eq!(
        o.ask("check disk FAILED full").await,
        "health status=FAILED declared=OK raised_by=disk"
    );
    let check = state(&tool, "zk2/ex/healthy/health.v1/state/checks/disk").await;
    assert_eq!(v1::Check::decode(check[0].as_slice()).unwrap().level, 3);
    assert_eq!(
        o.ask("fault ex_restart DEGRADED the poller restarted")
            .await,
        "health status=FAILED declared=OK raised_by=disk"
    );
    let f = tokio::time::timeout(SETTLE, faults.recv_async())
        .await
        .unwrap()
        .unwrap();
    let f = v1::Fault::decode(common::record(&f).as_slice()).unwrap();
    assert_eq!(
        (f.code.as_str(), f.level, f.detail.as_str()),
        ("ex_restart", 2, "the poller restarted")
    );
    let refused = o.ask("fault clock_ahead FAILED x").await;
    assert!(
        refused.starts_with("refused fault clock_ahead FAILED x: clock_ahead is a code of"),
        "{refused}"
    );
    let refused = o.ask("fault Bad FAILED x").await;
    assert!(
        refused.starts_with("refused fault Bad FAILED x: fault code \"Bad\""),
        "{refused}"
    );
    assert!(o.ask("status UNSPECIFIED").await.starts_with("refused"));
    assert_eq!(
        o.ask("retire disk").await,
        "health status=OK declared=OK raised_by=-"
    );
    assert_eq!(
        o.ask("check probe UNSPECIFIED cannot reach it").await,
        "health status=OK declared=OK raised_by=-"
    );
    assert_eq!(
        o.ask("confirm off").await,
        "health status=OK declared=OK raised_by=-"
    );
    assert!(o.ask("nonsense").await.starts_with("refused nonsense"));
    o.stop().await;
}

/// `--clock-reference` and `--clock-offset-ms` (health.v1 §2.5): an owner
/// 2 s ahead publishes `clock_ahead` once its guard holds, and R1 re-stamps
/// it, the session's HLC being left off under a simulated offset; the
/// `clock-offset` command sets the clock right.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_reports_a_clock_ahead() {
    use zenkey::health::v1;
    use zenkey::prost::Message as _;

    let (r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let faults = tool
        .declare_subscriber("zk2/ex/ahead/health.v1/stream/faults")
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--health-v1",
        "--clock-reference",
        "clock/heartbeat",
        "--clock-offset-ms",
        "2000",
        "ex/ahead",
    ]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let ready = line(&o.lines).await;
    assert!(
        ready.starts_with("ready zk2/ex/ahead/@zk/instance/"),
        "{ready}"
    );
    let fault = loop {
        tool.put("clock/heartbeat", "tick").await.unwrap();
        if let Ok(Ok(s)) =
            tokio::time::timeout(Duration::from_millis(100), faults.recv_async()).await
        {
            break s;
        }
    };
    let f = v1::Fault::decode(common::record(&fault).as_slice()).unwrap();
    assert_eq!((f.code.as_str(), f.level), ("clock_ahead", 3));
    assert_eq!(
        fault.timestamp().unwrap().get_id().to_string(),
        r1.zid().to_string(),
        "re-stamped by R1"
    );
    assert_eq!(o.ask("clock-offset 0").await, "clock-offset 0");
    o.stop().await;
}

/// `health.v2` in the owner example (#986's Q2, #1335): `--health` implements
/// it in place of `health.v1`, a status and a check given on the command
/// line are put as packed records before the tokens, their words written
/// by the profile's tables and by the tables a contract file given
/// declares; the commands move them, each answered with what is published
/// and the number its reason was written as; a fault carries its argument;
/// and with a clock reference, the guard's hold publishes one `clock_ahead`
/// fault, which `clock-guard` reports.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_implements_health_v2() {
    use zenkey::health::v2::{self, Packed as _};

    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let faults = tool
        .declare_subscriber("zk2/ex/packed/health.v2/stream/faults")
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();
    let fault = || async {
        let s = tokio::time::timeout(SETTLE, faults.recv_async())
            .await
            .expect("a fault")
            .unwrap();
        let stamped_by_owner = s.timestamp().map(|t| t.get_id().to_string());
        let f = v2::Fault::read(v2::Fault::tag(), &common::record(&s), 0).unwrap();
        (f, stamped_by_owner)
    };
    let tc = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contracts/health/tc.v1.toml");
    let tc = tc.display().to_string();
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--health",
        "--health-status",
        "DEGRADED:tc_netns_gone",
        "--health-check",
        "disk=OK:ok",
        "--clock-reference",
        "clock/heartbeat",
        "ex/packed",
        &tc,
    ]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let ready = line(&o.lines).await;
    let instance = ready.rsplit('/').next().unwrap().parse().unwrap();
    let addr = "ex/packed".parse().unwrap();
    let d = loop {
        match presence::descriptor(&tool, &addr, &instance, T)
            .await
            .unwrap()
        {
            presence::Found::Nothing => continue,
            found => break found.into_descriptor().unwrap(),
        }
    };
    let e = d
        .interfaces
        .iter()
        .find(|e| e.iface == "health.v2")
        .expect("health.v2 listed");
    assert_eq!(e.contract, format!("sha256:{}", v2::FINGERPRINT));
    assert!(
        !d.interfaces.iter().any(|e| e.iface == "health.v1"),
        "one major per instance (§2.3)"
    );
    let status = state(&tool, "zk2/ex/packed/health.v2/state/status").await;
    assert_eq!(status[0].len(), 6, "a record of 6 bytes");
    let s = v2::Status::read(v2::Status::tag(), &status[0], 0).unwrap();
    assert_eq!(
        (s.level, s.reason.code()),
        (Some(zenkey::health::Level::Degraded), 32),
        "the service's own reason, by the table its contract file declares"
    );

    assert_eq!(
        o.ask("check disk FAILED timeout").await,
        "health status=FAILED declared=DEGRADED raised_by=disk word=4"
    );
    let check = state(&tool, "zk2/ex/packed/health.v2/state/checks/disk").await;
    let c = v2::Check::read(v2::Check::tag(), &check[0], 0).unwrap();
    assert_eq!(
        (c.level, c.detail.code()),
        (Some(zenkey::health::Level::Failed), 3)
    );
    assert_eq!(
        o.ask("fault tc_netns_restarted DEGRADED 3").await,
        "health status=FAILED declared=DEGRADED raised_by=disk word=4"
    );
    let (f, _) = fault().await;
    assert_eq!(
        (f.code.code(), f.level, f.argument),
        (
            32,
            Some(zenkey::health::Level::Degraded),
            v2::Argument::Number(3)
        )
    );
    assert_eq!(
        o.ask("fault ex_unlisted OK").await,
        "health status=FAILED declared=DEGRADED raised_by=disk word=4"
    );
    let (f, _) = fault().await;
    assert_eq!(
        (f.code, f.argument),
        (v2::Word::OUT_OF_RANGE, v2::Argument::NotAvailable),
        "a code no table names, and no argument"
    );
    let refused = o.ask("fault clock_ahead FAILED 2").await;
    assert!(
        refused.starts_with("refused fault clock_ahead FAILED 2: clock_ahead is a code of"),
        "{refused}"
    );
    assert!(
        o.ask("fault tc_netns_restarted OK 65535")
            .await
            .starts_with("refused")
    );
    assert!(o.ask("status UNSPECIFIED").await.starts_with("refused"));
    assert_eq!(
        o.ask("retire disk").await,
        "health status=DEGRADED declared=DEGRADED raised_by=- word=32"
    );
    assert_eq!(
        o.ask("status OK kernel too old for this qdisc").await,
        "health status=OK declared=OK raised_by=- word=63"
    );
    assert_eq!(
        o.ask("status OK").await,
        "health status=OK declared=OK raised_by=- word=0"
    );
    assert_eq!(
        o.ask("check probe UNSPECIFIED cannot_run").await,
        "health status=OK declared=OK raised_by=- word=0"
    );

    // The clock guard: released, then held once the offset clock meets a
    // router-stamped reference; one clock_ahead fault, with no Zenoh
    // timestamp of the owner's.
    assert_eq!(o.ask("clock-guard").await, "clock-guard released");
    assert_eq!(o.ask("clock-offset 2000").await, "clock-offset 2000");
    loop {
        tool.put("clock/heartbeat", "tick").await.unwrap();
        if o.ask("clock-guard").await == "clock-guard held" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let (f, stamp) = fault().await;
    assert!(f.is_clock_ahead());
    assert_eq!(f.level, Some(zenkey::health::Level::Failed));
    assert!(
        matches!(f.argument, v2::Argument::Number(2 | 3)),
        "{:?}",
        f.argument
    );
    let owner_zid = d
        .meta
        .get("zid")
        .and_then(|z| z.as_str())
        .map(str::to_owned);
    assert!(owner_zid.is_some(), "the descriptor states the owner's zid");
    assert_ne!(stamp, owner_zid, "no Zenoh timestamp of the owner's");
    assert_eq!(o.ask("clock-offset 0").await, "clock-offset 0");
    for piece in [
        "[--health] [--health-v1] [--health-v2]",
        "health.v2 (spec/profiles/health/v2.md)",
        "--health                        implement health.v2; needs nothing more",
        "--health-v1                     implement health.v1 in its place",
        "fault <code> <LEVEL> [<argument>]",
        "clock-guard held",
        "health status=<LEVEL> declared=<LEVEL> raised_by=<name> word=<n>",
        "health.reasons, health.details, health.codes",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
    o.stop().await;
}

/// The knobs that reach each bound (core §2.7, #741; `budget.md` §4–§7):
/// `--cardinality` lowers a state's bound in the descriptor, and `fill`,
/// `put` and `delete` drive the runtime's refusals, each answered with the
/// key written or the refusal naming the bound and whose it is.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_reaches_each_bound() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("budget.v1.toml");
    std::fs::write(
        &file,
        "[interface]\nname = \"budget\"\nmajor = 1\n\
         [resources.\"items/{item}\"]\nkind = \"state\"\ntype = { raw = \"text/plain\" }\n\
         params = { item = \"string\" }\ncardinality = 3\n\
         [resources.\"load/{cpu}\"]\nkind = \"stream\"\ntype = { raw = \"text/plain\" }\n\
         params = { cpu = \"string\" }\ncardinality = 3\nreliability = \"reliable\"\n\
         congestion = \"block\"\n\
         [resources.\"alarms/{src}\"]\nkind = \"event\"\ntype = { raw = \"text/plain\" }\n\
         params = { src = \"string\" }\ncardinality = 2\nrate = \"burst(3/h)\"\n\
         retention = \"2s\"\n",
    )
    .unwrap();
    let file = file.display().to_string();
    let (_r1, ep) = router(None).await;
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--cardinality",
        "budget.v1:state/items/{item}=2",
        "ex/budget",
        &file,
    ]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    assert!(line(&o.lines).await.starts_with("ready "));
    const KEY: &str = "zk2/ex/budget/budget.v1";
    // §4, the descriptor's bound of 2.
    let refused = o.ask("fill budget.v1 state/items/{item} 3").await;
    assert!(
        refused.starts_with("refused fill budget.v1 state/items/{item} 3: 2 put, then: ")
            && refused.contains("at its bound of 2 (the descriptor's)"),
        "{refused}"
    );
    assert_eq!(
        o.ask("put budget.v1 state/items/{item} m0").await,
        format!("put {KEY}/state/items/m0"),
        "a live key adds no member"
    );
    assert_eq!(
        o.ask("delete budget.v1 state/items/{item} m1").await,
        format!("deleted {KEY}/state/items/m1")
    );
    assert_eq!(
        o.ask("put budget.v1 state/items/{item} m2").await,
        format!("put {KEY}/state/items/m2"),
        "a delete frees one"
    );
    // §5, the contract's bound of 3.
    assert_eq!(
        o.ask("fill budget.v1 stream/load/{cpu} 3").await,
        "filled 3"
    );
    let refused = o.ask("put budget.v1 stream/load/{cpu} c9").await;
    assert!(
        refused.contains("at its bound of 3 (the contract's)"),
        "{refused}"
    );
    assert!(
        o.ask("delete budget.v1 stream/load/{cpu} m0")
            .await
            .contains("only a state is deleted")
    );
    // §6 and §7: burst(3/h) per source, two sources live at once.
    for _ in 0..3 {
        let put = o.ask("put budget.v1 events/alarms/{src} a").await;
        assert!(
            put.starts_with(&format!("put {KEY}/events/alarms/a/")),
            "{put}"
        );
    }
    let refused = o.ask("put budget.v1 events/alarms/{src} a").await;
    assert!(refused.contains("beyond its rate burst(3/h)"), "{refused}");
    assert!(
        o.ask("put budget.v1 events/alarms/{src} b")
            .await
            .starts_with("put ")
    );
    let refused = o.ask("put budget.v1 events/alarms/{src} c").await;
    assert!(
        refused.contains("at its bound of 2 (the contract's)"),
        "{refused}"
    );
    assert!(
        o.ask("put budget.v1 events/alarms/{src}")
            .await
            .contains("takes 1 value(s)")
    );
    o.stop().await;
}

/// `config.v1` in the owner example (#768, CB): the standard contract
/// among the files is the runtime's to implement, on `rf` and a contract
/// group; the commands a black-box runner drives make the device refuse,
/// restart the owner as a new instance, and give it a desired document.
/// `--config-no-persist` lists `persist` unavailable, cause `config`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_implements_config() {
    use zenkey::config_v1::{self, ConfigView};
    use zenkey::{CallMetadata, Client, Outcome};

    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let standard =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/profiles/config/config.v1.toml");
    let standard = standard.display().to_string();
    let o = spawn_owner(&["--connect", &ep, "--config-floor", "5", "ex/rf", &standard]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let ready = line(&o.lines).await;
    let first: zenkey::model::grammar::InstanceId =
        ready.rsplit('/').next().unwrap().parse().unwrap();
    let addr: zenkey::model::grammar::Addr = "ex/rf".parse().unwrap();
    let descriptor = |instance: zenkey::model::grammar::InstanceId, addr| {
        let tool = tool.clone();
        async move {
            loop {
                match presence::descriptor(&tool, &addr, &instance, T)
                    .await
                    .unwrap()
                {
                    presence::Found::Nothing => continue,
                    found => break found.into_descriptor().unwrap(),
                }
            }
        }
    };
    let d = descriptor(first.clone(), addr.clone()).await;
    let e = d
        .interfaces
        .iter()
        .find(|e| e.iface == "config.v1")
        .unwrap();
    assert_eq!(e.contract, format!("sha256:{}", config_v1::FINGERPRINT));
    assert!(e.unavailable.is_empty(), "persist is served");
    // S4's GET of the view, asked again while the owner is silent: during
    // a restart the old instance's queryable is gone before the new one's
    // is routed, and silence is no answer.
    let view = || async {
        let deadline = tokio::time::Instant::now() + SETTLE;
        loop {
            let v = state(&tool, "zk2/ex/rf/config.v1/state/view").await;
            if let Some(v) = v.first() {
                break serde_json::from_slice::<ConfigView>(v).unwrap();
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "the view never answered"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let v = view().await;
    let groups: Vec<(&str, &str)> = v
        .groups
        .iter()
        .map(|g| (g.name.as_str(), g.class.as_str()))
        .collect();
    assert_eq!(
        groups,
        [
            ("duty", "hot"),
            ("radio", "reach"),
            ("link", "reach"),
            ("sim", "hot"),
            ("queue", "hot"),
            ("modulation", "contract")
        ]
    );
    assert_eq!(v.confirm_floor_s, 5);

    let c = Client::new(
        &tool,
        config_v1::implementation().shared_contract(),
        &["ex/rf"],
    )
    .unwrap()
    .with_timeout(Duration::from_secs(2))
    .with_metadata(CallMetadata::new("ops", "r1"));
    let set = |group: &str, body: serde_json::Value| {
        let c = c.clone();
        let addr = addr.clone();
        let values: zenkey::model::template::Bindings =
            [("group".to_owned(), vec![group.to_owned()])].into();
        async move {
            c.call_value(&addr, config_v1::SET, &values, &body)
                .await
                .unwrap()
        }
    };
    let refusal = |o: &Outcome| o.refusal().cloned().expect("a refusal");

    // The contract group: restart-required.
    let r = set(
        "modulation",
        serde_json::json!({"values": {"spreading_factor": 10}}),
    )
    .await;
    let e = refusal(&r);
    assert_eq!(e.code, "app");
    assert_eq!(
        e.detail_as::<zenkey::codec::Json<serde_json::Value>>(None),
        Some(Ok(serde_json::json!({"code": "restart-required"})))
    );

    // The device told to refuse its next apply, in its words.
    let held = o.ask("config fail-apply no carrier").await;
    assert!(
        held.starts_with("config device held=") && held.ends_with("next=fail-apply"),
        "{held}"
    );
    let r = set(
        "duty",
        serde_json::json!({"values": {"fraction_ppm": 20000}}),
    )
    .await;
    let e = refusal(&r);
    assert_eq!(
        e.detail_as::<zenkey::codec::Json<serde_json::Value>>(None),
        Some(Ok(
            serde_json::json!({"code": "device-refused", "detail": "no carrier"})
        ))
    );
    let r = set(
        "duty",
        serde_json::json!({"values": {"fraction_ppm": 20000}}),
    )
    .await;
    assert!(r.answer().is_some(), "{r:?}");
    let device = o.ask("config device").await;
    assert!(
        device.contains(r#""fraction_ppm":20000"#) && device.contains("applies=1"),
        "{device}"
    );

    // A restart: a new instance, from the startup values.
    let restarted = o.ask("config restart").await;
    let next: zenkey::model::grammar::InstanceId = restarted
        .strip_prefix("config restarted zk2/ex/rf/@zk/instance/")
        .unwrap_or_else(|| panic!("{restarted}"))
        .parse()
        .unwrap();
    assert_ne!(next, first);
    descriptor(next.clone(), addr.clone()).await;
    let v = view().await;
    assert_eq!((v.instance, v.revision), (next.to_string(), 0));
    let duty = &v.groups[0].parameters[0];
    assert_eq!(
        (duty.value.clone(), duty.source),
        (
            Some(zenkey::config_v1::Value::Integer(10000)),
            Some(zenkey::config_v1::Source::File)
        )
    );

    // A desired document, converged; the clock shifted.
    assert_eq!(
        o.ask(r#"config desired {"revision": 1, "values": {"duty": {"fraction_ppm": 30000}}}"#)
            .await,
        "config desired 1"
    );
    eventually("the document converged", || async {
        view().await.desired.is_some_and(|d| {
            d.observed_revision == 1
                && d.outcome == zenkey::model::config::DesiredOutcome::Converged
        })
    })
    .await;
    // F-114 (text 0.3): the binding outlives a restart, and the new
    // instance converges the same revision again: its converged value was
    // a runtime change the restart rolled back.
    let restarted = o.ask("config restart").await;
    let third: zenkey::model::grammar::InstanceId = restarted
        .strip_prefix("config restarted zk2/ex/rf/@zk/instance/")
        .unwrap_or_else(|| panic!("{restarted}"))
        .parse()
        .unwrap();
    eventually("the bound document converged again", || async {
        let v = view().await;
        v.instance == third.to_string()
            && v.revision == 1
            && v.groups[0].parameters[0].value == Some(zenkey::config_v1::Value::Integer(30000))
            && v.desired.is_some_and(|d| {
                d.observed_revision == 1
                    && d.outcome == zenkey::model::config::DesiredOutcome::Converged
            })
    })
    .await;
    assert_eq!(o.ask("config offset 1000").await, "config offset 1000");
    assert!(
        o.ask("config nope")
            .await
            .starts_with("refused config nope: usage")
    );
    o.stop().await;

    // Without a persisted layer: persist unavailable, cause config.
    let o = spawn_owner(&["--connect", &ep, "--config-no-persist", "ex/rf2"]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let ready = line(&o.lines).await;
    let instance = ready.rsplit('/').next().unwrap().parse().unwrap();
    let d = descriptor(instance, "ex/rf2".parse().unwrap()).await;
    let e = d
        .interfaces
        .iter()
        .find(|e| e.iface == "config.v1")
        .unwrap();
    let listed: Vec<&str> = e.unavailable.iter().map(|u| u.resource.as_str()).collect();
    assert_eq!(listed, ["@op/persist"]);
    o.stop().await;
}

/// `alarms.v1` in the owner example (#800, AB): the standard contract
/// among the files is the runtime's to implement; the commands a black-box
/// runner drives raise, escalate, refresh, resolve and stop confirming, a
/// raise past the lowered bound is refused, and a restart on the same
/// `--alarms-record` takes the alarms over, resolving a rule it no longer
/// evaluates and deleting a phantom.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_implements_alarms() {
    use zenkey::model::alarms as am;

    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let standard =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/profiles/alarms/alarms.v1.toml");
    let standard = standard.display().to_string();
    let dir = tempfile::tempdir().unwrap();
    let record = dir.path().join("alarms.json");
    let record_arg = record.display().to_string();
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--alarms-record",
        &record_arg,
        "--cardinality",
        "alarms.v1:state/alarms/{alert_key}=2",
        "ex/alarmed",
        &standard,
    ]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let ready = line(&o.lines).await;
    let instance = ready.rsplit('/').next().unwrap().parse().unwrap();
    let addr = "ex/alarmed".parse().unwrap();
    let d = loop {
        match presence::descriptor(&tool, &addr, &instance, T)
            .await
            .unwrap()
        {
            presence::Found::Nothing => continue,
            found => break found.into_descriptor().unwrap(),
        }
    };
    let e = d
        .interfaces
        .iter()
        .find(|e| e.iface == "alarms.v1")
        .unwrap();
    assert_eq!(
        e.contract,
        format!("sha256:{}", zenkey::alarms::FINGERPRINT)
    );
    assert_eq!(e.cardinality.get(zenkey::alarms::ALARMS), Some(&2));
    assert_eq!(
        o.ask("alarm adoption").await,
        "alarm adoption source=nothing adopted=- retired=- resolved=- over_bound=-"
    );

    let a = r#"{"rule": "link_down", "severity": "warning", "summary": "down", "labels": {"peer": "r2", "port": "eth0"}}"#;
    let raised = o.ask(&format!("alarm raise {a}")).await;
    assert!(
        raised.starts_with("alarm raised a659f813308ad1da {"),
        "{raised}"
    );
    let key = "zk2/ex/alarmed/alarms.v1/state/alarms/a659f813308ad1da";
    let got = state(&tool, key).await;
    let doc = am::decode(&got[0]).unwrap();
    assert_eq!(
        (doc.state, doc.severity),
        (am::State::Firing, am::Severity::Warning)
    );
    let critical = a.replace("warning", "critical");
    assert!(
        o.ask(&format!("alarm raise {critical}"))
            .await
            .starts_with("alarm escalated a659f813308ad1da ")
    );
    let refreshed = critical.replace("\"down\"", "\"down, 3 retries\"");
    let r = o.ask(&format!("alarm raise {refreshed}")).await;
    assert!(r.starts_with("alarm refreshed a659f813308ad1da "), "{r}");
    let doc: am::Alarm = serde_json::from_str(r.splitn(4, ' ').nth(3).unwrap()).unwrap();
    assert!(doc.observed_at_ms.is_some_and(|o| o >= doc.timestamp));
    assert!(
        o.ask(&format!("alarm raise {refreshed}"))
            .await
            .starts_with("alarm unchanged a659f813308ad1da ")
    );
    // The JSON is the rest of the line as written: two spaces stay two.
    let spaced = critical.replace("\"down\"", "\"down  twice\"");
    let r = o.ask(&format!("alarm  raise   {spaced}")).await;
    assert!(r.starts_with("alarm refreshed a659f813308ad1da "), "{r}");
    let doc: am::Alarm = serde_json::from_str(r.splitn(4, ' ').nth(3).unwrap()).unwrap();
    assert_eq!(doc.summary, "down  twice");
    let got = am::decode(&state(&tool, key).await[0]).unwrap();
    assert_eq!(got.summary, "down  twice", "as put");
    let b = r#"{"rule": "disk_full", "severity": "warning", "summary": "full", "labels": {"mount": "/var"}}"#;
    let raised_b = o.ask(&format!("alarm raise {b}")).await;
    let b_key = raised_b.split(' ').nth(2).unwrap().to_owned();
    assert!(raised_b.starts_with("alarm raised "), "{raised_b}");
    let c = r#"{"rule": "link_down", "severity": "warning", "summary": "down", "labels": {"peer": "r3", "port": "eth1"}}"#;
    let refused = o.ask(&format!("alarm raise {c}")).await;
    assert!(
        refused.starts_with("refused alarm raise")
            && refused.contains("at its bound of 2 (the descriptor's)"),
        "{refused}"
    );
    assert_eq!(
        o.ask("alarm confirm a659f813308ad1da off").await,
        "alarm confirm a659f813308ad1da off"
    );
    assert_eq!(
        o.ask("alarm confirm 0000000000000000 off").await,
        "refused alarm confirm 0000000000000000 off: no alarm is held on 0000000000000000"
    );
    assert_eq!(o.ask("alarm confirm all on").await, "alarm confirm all on");
    let held = o.ask("alarm list").await;
    let held: serde_json::Value =
        serde_json::from_str(held.strip_prefix("alarm held ").unwrap()).unwrap();
    assert_eq!(held.as_object().unwrap().len(), 2);
    let resolved = o.ask(&format!("alarm resolve {b_key}")).await;
    assert!(
        resolved.starts_with(&format!("alarm resolved {b_key} {{"))
            && resolved.contains("\"resolved\""),
        "{resolved}"
    );
    assert_eq!(
        o.ask(&format!("alarm resolve {b_key}")).await,
        format!("alarm none {b_key}")
    );
    assert!(
        o.ask("alarm raise nope")
            .await
            .starts_with("refused alarm raise nope: not a condition")
    );
    assert!(
        o.ask("alarm nope")
            .await
            .starts_with("refused alarm nope: usage")
    );
    o.stop().await;

    // The clean close left A; a phantom written into the record; a restart
    // that evaluates only disk_full.
    let mut file: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
    assert_eq!(
        file["alarms"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        ["a659f813308ad1da"]
    );
    file["alarms"]["0000000000000001"] = file["alarms"]["a659f813308ad1da"].clone();
    std::fs::write(&record, serde_json::to_vec(&file).unwrap()).unwrap();
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--alarms-record",
        &record_arg,
        "--alarms-rules",
        "disk_full",
        "ex/alarmed",
        &standard,
    ]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    line(&o.lines).await;
    assert_eq!(
        o.ask("alarm adoption").await,
        "alarm adoption source=record adopted=- retired=0000000000000001:phantom \
         resolved=a659f813308ad1da over_bound=-"
    );
    assert_eq!(o.ask("alarm list").await, "alarm held {}");
    o.stop().await;

    // Without --alarms, an alarm command is refused.
    let o = spawn_owner(&["--connect", &ep, "ex/plain"]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    line(&o.lines).await;
    assert!(
        o.ask("alarm list")
            .await
            .starts_with("refused alarm list: alarms.v1 is not implemented here")
    );
    o.stop().await;
}

/// `alarms.v2` in the owner example (#984's S2, #1335): `--alarms` implements
/// it beside a contract that holds the table; the commands raise by the
/// table and by words, refuse at the lowered bound, retake a resolved
/// slot, refresh and defer, and a restart on the same `--alarms-record`
/// takes the slots over, resolving a rule it no longer evaluates.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_implements_alarms_v2() {
    use zenkey::model::alarms::v2 as m2;

    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let tc = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contracts/alarms/tc.v1.toml");
    let tc = tc.display().to_string();
    let dir = tempfile::tempdir().unwrap();
    let record = dir.path().join("alarms.json");
    let record_arg = record.display().to_string();
    let runs = dir.path().join("svc.run").display().to_string();
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--alarms",
        "--run-file",
        &runs,
        "--alarms-record",
        &record_arg,
        "--cardinality",
        "alarms.v2:state/alarms/{slot}=2",
        "ex/alarmed",
        &tc,
    ]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let ready = line(&o.lines).await;
    let instance = ready.rsplit('/').next().unwrap().parse().unwrap();
    let addr = "ex/alarmed".parse().unwrap();
    let d = loop {
        match presence::descriptor(&tool, &addr, &instance, T)
            .await
            .unwrap()
        {
            presence::Found::Nothing => continue,
            found => break found.into_descriptor().unwrap(),
        }
    };
    let e = d
        .interfaces
        .iter()
        .find(|e| e.iface == "alarms.v2")
        .unwrap();
    assert_eq!(e.contract, format!("sha256:{}", m2::FINGERPRINT));
    assert_eq!(e.cardinality.get(zenkey::alarms::v2::ALARMS), Some(&2));
    assert!(d.interfaces.iter().all(|e| e.iface != "alarms.v1"));
    assert_eq!(
        o.ask("alarm adoption").await,
        "alarm adoption source=nothing adopted=- resolved=- free=- left=- failed=-"
    );
    let body = |answer: &str, n: usize| -> serde_json::Value {
        serde_json::from_str(answer.splitn(n + 1, ' ').nth(n).unwrap()).unwrap()
    };

    // A by the table, on slot 0; D by words, on slot 1.
    let a = r#"{"rule": "link_down", "severity": "warning", "summary": "down", "labels": {"peer": "r2", "port": "eth0"}}"#;
    let raised = o.ask(&format!("alarm raise {a}")).await;
    assert!(
        raised.starts_with("alarm raised a659f813308ad1da 0 {"),
        "{raised}"
    );
    let j = body(&raised, 4);
    assert_eq!(
        (j["record"]["rule"].clone(), j["record"]["labels"].clone()),
        (1.into(), 2.into())
    );
    assert_eq!(j["words"], serde_json::Value::Null);
    let got = state(&tool, "zk2/ex/alarmed/alarms.v2/state/alarms/0").await;
    let rec = m2::Record::read(m2::TAG, &got[0], 0).unwrap();
    assert_eq!(rec.rule, m2::RuleIndex::Table(1));
    let d_ = r#"{"rule": "disk_full", "severity": "warning", "summary": "full", "labels": {"mount": "/var"}}"#;
    let raised = o.ask(&format!("alarm raise {d_}")).await;
    assert!(
        raised.starts_with("alarm raised 719d159937e54eb8 1 {"),
        "{raised}"
    );
    let j = body(&raised, 4);
    assert_eq!(j["record"]["rule"], "not_available");
    assert_eq!(j["words"]["summary"], "full");
    // At the bound: refused.
    let h = r#"{"rule": "hot", "severity": "warning", "summary": "hot", "reading": 85.5}"#;
    let refused = o.ask(&format!("alarm raise {h}")).await;
    assert!(
        refused.starts_with("refused alarm raise") && refused.contains("bound of 2"),
        "{refused}"
    );
    assert_eq!(
        o.ask("alarm confirm a659f813308ad1da off").await,
        "alarm confirm a659f813308ad1da off"
    );
    assert_eq!(o.ask("alarm confirm all on").await, "alarm confirm all on");
    let held = o.ask("alarm list").await;
    let held: serde_json::Value =
        serde_json::from_str(held.strip_prefix("alarm held ").unwrap()).unwrap();
    assert_eq!(
        held.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["0", "1"]
    );
    assert_eq!(held["1"]["alert_key"], "719d159937e54eb8");

    // D resolved, then H on its slot, refreshed, then deferred.
    let resolved = o.ask("alarm resolve 719d159937e54eb8").await;
    assert!(
        resolved.starts_with("alarm resolved 719d159937e54eb8 1 {"),
        "{resolved}"
    );
    assert_eq!(body(&resolved, 4)["record"]["state"], "resolved");
    assert_eq!(
        o.ask("alarm resolve 719d159937e54eb8").await,
        "alarm none 719d159937e54eb8"
    );
    assert_eq!(
        o.ask("alarm confirm 719d159937e54eb8 off").await,
        "refused alarm confirm 719d159937e54eb8 off: the alarm 719d159937e54eb8 is resolved on \
         slot 1, and a resolved record is never confirmed (alarms.v2 §2.7)"
    );
    let raised = o.ask(&format!("alarm raise {h}")).await;
    assert!(
        raised.starts_with("alarm raised 335f24192ff5d0d4 1 {"),
        "{raised}"
    );
    assert_eq!(body(&raised, 4)["record"]["argument"], 1255);
    let r = o
        .ask(&format!("alarm raise {}", h.replace("85.5", "\"86.0\"")))
        .await;
    assert!(r.starts_with("alarm refreshed 335f24192ff5d0d4 1 "), "{r}");
    assert_eq!(body(&r, 4)["record"]["argument"], 1260);
    let r = o
        .ask(&format!("alarm raise {}", h.replace("85.5", "86.5")))
        .await;
    assert!(r.starts_with("alarm deferred 335f24192ff5d0d4 1 "), "{r}");
    assert!(
        o.ask("alarm raise nope")
            .await
            .starts_with("refused alarm raise nope: not a condition")
    );
    o.stop().await;

    // The clean close left A firing, D resolved then H on slot 1; a
    // restart that evaluates only hot puts A resolved on its slot.
    let file: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
    assert_eq!(file["profile"], "alarms.v2");
    assert_eq!(
        file["slots"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        ["0", "1"]
    );
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--alarms-v2",
        "--run-file",
        &runs,
        "--alarms-record",
        &record_arg,
        "--alarms-rules",
        "hot",
        "ex/alarmed",
        &tc,
    ]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    line(&o.lines).await;
    assert_eq!(
        o.ask("alarm adoption").await,
        "alarm adoption source=record adopted=1 resolved=0 free=- left=- failed=-"
    );
    let held = o.ask("alarm list").await;
    let held: serde_json::Value =
        serde_json::from_str(held.strip_prefix("alarm held ").unwrap()).unwrap();
    assert_eq!(held["0"]["record"]["state"], "resolved");
    assert_eq!(held["1"]["record"]["state"], "firing");
    assert_eq!(held["1"]["reading"], "86.5", "the latest reading kept");
    o.stop().await;

    // --alarms-archive is refused under alarms.v2, before anything is
    // alive.
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--alarms-v2",
        "--alarms-archive",
        "lab/archive",
        "ex/archived",
    ]);
    let why = o.task.await.unwrap().unwrap_err();
    assert!(
        why.contains("--alarms-archive: no archive is read under alarms.v2"),
        "{why}"
    );
}

/// `owner --help` documents `alarms.v2`'s surface beside `alarms.v1`'s: the
/// flag, the record file by slot, the condition's `reading`, and every
/// answer line.
#[test]
fn the_help_documents_the_alarms_v2_surface() {
    for piece in [
        "--alarms                        implement alarms.v2; needs nothing more",
        "--alarms-v2                     the same",
        "alarms.v2 (spec/profiles/alarms/v2.md)",
        "{\"profile\": \"alarms.v2\", \"slots\": {\"<slot>\":",
        "\"reading\"?: <decimal>",
        "alarm raised|escalated|refreshed|deferred|unchanged <alert_key> <slot> <json>",
        "alarm resolved <alert_key> <slot> <json>, or alarm none <alert_key>",
        "alarm adoption source=<record|record_v1|nothing> adopted=<slots> resolved=<slots>",
        "--cardinality alarms.v2:state/alarms/{slot}=<n>",
        "(--alarms-archive is refused: it is --alarms-v1's)",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
}

/// `owner --help` (#800, AC; zk2py's F-133) documents the interface a live
/// runner drives: the command word `alarm` and each of its commands, the
/// condition's JSON, every answer line, the record file's format, and that
/// a short-horizon copy of the standard contract is accepted.
#[test]
fn the_help_documents_the_alarms_surface() {
    for piece in [
        "--alarms-v1                     implement alarms.v1",
        "alarm raise <json>",
        "alarm resolve <alert_key>",
        "alarm confirm <alert_key>|all on|off",
        "alarm list",
        "alarm adoption",
        "\"rule\": <string>",
        "\"severity\": \"info\"|\"warning\"|\"critical\"",
        "\"labels\"?",
        "\"category\"?",
        "alarm raised|escalated|refreshed|unchanged <alert_key> <document>",
        "alarm resolved <alert_key> <document>, or alarm none <alert_key>",
        "alarm held <json>",
        "alarm adoption source=<record|archive|nothing>",
        "refused <line>: <why>",
        "{\"profile\": \"alarms.v1\", \"alarms\": {\"<alert key>\": <document>, ...}}",
        "short\n  horizon is accepted",
        "--alarms-record <file>",
        "--alarms-archive",
        "--alarms-rules",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
}

/// `telemetry.v1` in the owner example (#819, TB): `--telemetry` implements
/// the scenarios' `meter.v1`, embedded, its fingerprint the test file's; a
/// put goes through the member's checked writer, which writes the epoch
/// and answers a refusal with its reason, nothing published; `raw` puts
/// what the writer refuses, as written; `new-epoch` moves the epoch.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_implements_telemetry() {
    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let data = tool
        .declare_subscriber("zk2/ex/meter/meter.v1/stream/*")
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();
    let next = || async {
        let s = tokio::time::timeout(SETTLE, data.recv_async())
            .await
            .expect("a sample")
            .unwrap();
        let attachment = s.attachment().map(|a| a.to_bytes().into_owned());
        (
            s.key_expr().as_str().to_owned(),
            common::record(&s),
            attachment,
        )
    };
    let o = spawn_owner(&["--connect", &ep, "--telemetry", "ex/meter"]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let ready = line(&o.lines).await;
    let i1 = ready.rsplit('/').next().unwrap().to_owned();
    assert_eq!(
        o.ask("telemetry instance").await,
        format!("telemetry instance {i1}")
    );
    // The embedded meter.v1 is the test file's, fingerprint and all.
    // `ready` comes before the declarations reach R1: wait for the
    // descriptor, which follows the state queryables (§8.2).
    let (addr, instance) = ("ex/meter".parse().unwrap(), i1.parse().unwrap());
    let d = loop {
        match presence::descriptor(&tool, &addr, &instance, T)
            .await
            .unwrap()
        {
            presence::Found::Nothing => continue,
            found => break found.into_descriptor().unwrap(),
        }
    };
    let file = zenkey::Implementation::new(common::contract("meter.v1"));
    let e = d.interfaces.iter().find(|e| e.iface == "meter.v1").unwrap();
    assert_eq!(e.contract, format!("sha256:{}", file.fingerprint().hex()));
    tokio::time::sleep(Duration::from_millis(500)).await;

    let frames = "zk2/ex/meter/meter.v1/stream/frames";
    let counter = |ts: u64, n: u64| {
        format!(r#"{{"timestamp": {ts}, "value": {{"type": "counter", "value": {n}}}}}"#)
    };
    assert_eq!(
        o.ask(&format!("telemetry put frames {}", counter(1, 10)))
            .await,
        format!("telemetry put {frames} epoch={i1}")
    );
    let (key, payload, _) = next().await;
    assert_eq!(key, frames);
    let p: serde_json::Value = serde_json::from_slice(&payload).unwrap();
    assert_eq!(p["epoch"], serde_json::json!(i1), "the writer wrote it");

    // Refusals: a decrease, a tag that disagrees; nothing published.
    let down = o
        .ask(&format!("telemetry put stream/frames {}", counter(2, 7)))
        .await;
    assert!(
        down.starts_with(&format!(
            "refused telemetry put stream/frames {}: telemetry.v1 decreased epoch={i1}: ",
            counter(2, 7)
        )),
        "{down}"
    );
    let gauge = r#"{"timestamp": 3, "value": {"type": "gauge", "value": 3.5}}"#;
    let tag = o
        .ask(&format!("telemetry put meter.v1:frames {gauge}"))
        .await;
    assert!(
        tag.contains(": telemetry.v1 does_not tag_disagrees: "),
        "{tag}"
    );
    // Raw: the bytes as written, from the session.
    let raw = format!(
        r#"{{"timestamp": 2, "value": {{"type": "counter", "value": 7}}, "epoch": "{i1}"}}"#
    );
    assert_eq!(
        o.ask(&format!("telemetry raw frames {raw}")).await,
        format!("telemetry raw {frames}")
    );
    let (_, payload, _) = next().await;
    assert_eq!(
        payload,
        raw.as_bytes(),
        "the refused ones published nothing"
    );

    // A bare counter's epoch rides its attachment; an empty one is refused.
    let bytes = "zk2/ex/meter/meter.v1/stream/bytes";
    assert_eq!(
        o.ask("telemetry put bytes 100").await,
        format!("telemetry put {bytes} epoch={i1}")
    );
    let (_, payload, attachment) = next().await;
    assert_eq!(
        (payload, attachment),
        (b"100".to_vec(), Some(format!("\"{i1}\"").into_bytes()))
    );
    let empty = o.ask(r#"telemetry put bytes 60 """#).await;
    assert!(
        empty.contains(": telemetry.v1 does_not epoch_invalid: "),
        "{empty}"
    );
    let other = o.ask(r#"telemetry put bytes 60 "i9""#).await;
    assert!(
        other.contains(&format!(": telemetry.v1 epoch given=\"i9\" current={i1}: ")),
        "{other}"
    );
    assert_eq!(
        o.ask(r#"telemetry raw bytes 60 """#).await,
        format!("telemetry raw {bytes}")
    );
    let (_, payload, attachment) = next().await;
    assert_eq!(
        (payload, attachment),
        (b"60".to_vec(), Some(b"\"\"".to_vec()))
    );

    // A new epoch: the next Point carries it, and starts again.
    let moved = o.ask("telemetry new-epoch").await;
    let i2 = moved
        .strip_prefix("telemetry new-epoch ")
        .unwrap()
        .to_owned();
    assert_ne!(i1, i2);
    assert_eq!(
        o.ask("telemetry instance").await,
        format!("telemetry instance {i2}")
    );
    assert_eq!(
        o.ask(&format!("telemetry put frames {}", counter(5, 0)))
            .await,
        format!("telemetry put {frames} epoch={i2}")
    );
    let (_, payload, _) = next().await;
    let p: serde_json::Value = serde_json::from_slice(&payload).unwrap();
    assert_eq!(p["epoch"], serde_json::json!(i2));

    // The state counter (§9, text 0.2) puts through its state writer.
    assert_eq!(
        o.ask("telemetry put total 3").await,
        format!("telemetry put zk2/ex/meter/meter.v1/state/total epoch={i2}")
    );

    // What is refused here, before any writer.
    for (cmd, why) in [
        (
            "telemetry put nope 1",
            "no resource \"nope\" is implemented here",
        ),
        ("telemetry put frames {", "the payload is not JSON"),
        (
            "telemetry put frames 1 2 3",
            "the attachment is not one JSON text",
        ),
        ("telemetry nope", "usage: telemetry put"),
    ] {
        let a = o.ask(cmd).await;
        assert!(a.starts_with(&format!("refused {cmd}: {why}")), "{a}");
    }
    o.stop().await;

    // Without --telemetry, a resource that is no metric is named so.
    let contract = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contracts/interop.v1.toml");
    let o = spawn_owner(&["ex/interop", &contract.display().to_string()]);
    line(&o.lines).await;
    line(&o.lines).await;
    let a = o.ask("telemetry put state/status 1").await;
    assert!(
        a.contains(
            "is not a metric resource (telemetry.v1 §2.1): its declaration is not_this_profiles"
        ),
        "{a}"
    );
    o.stop().await;
}

/// `owner --help` documents the `telemetry` surface (#819, TB).
#[test]
fn the_help_documents_the_telemetry_surface() {
    for piece in [
        "--telemetry",
        "telemetry put <resource> <json> [<attachment json>]",
        "telemetry raw <resource> <json> [<attachment json>]",
        "telemetry new-epoch",
        "telemetry instance",
        "telemetry put <key> epoch=<id>",
        "telemetry raw <key>",
        "telemetry new-epoch <id>",
        "telemetry instance <id>",
        "refused <line>: telemetry.v1 <why>: <words>",
        "does_not <problem>[,<problem>...]",
        "epoch given=<json> current=<id>, decreased epoch=<id>",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
}

/// `desired.v2` in the owner example (#986's J3): `--desired-v2` on
/// `scenarios-v2.md`'s contracts, "tasking.v2, watched" with `--desired-ttl
/// 4`. A version is `<run>/<seq>`, the author's record holds no stamp,
/// `desired gets` lists each read's held stamp and its answer, the target's
/// report is the packed `Report`'s reading, and `desired watch` says what
/// its watch holds.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_implements_desired_v2() {
    use zenkey::model::desired::v2::parse_version;

    let (_r1, ep) = router(None).await;
    let dir = tempfile::tempdir().unwrap();
    let record = dir.path().join("author.json").display().to_string();
    let runs = dir.path().join("author.run").display().to_string();
    let a = spawn_owner(&[
        "--connect",
        &ep,
        "--run-file",
        &runs,
        "--desired-record",
        &record,
        "--desired-ttl",
        "4",
        "lab/author",
    ]);
    assert_eq!(line(&a.lines).await, format!("connected {ep}"));
    line(&a.lines).await;
    let d = "zk2/lab/author/tasking.v2/state/tasks/lab/worker";
    let put = a
        .ask(r#"desired put lab/worker {"revision": 1, "mode": "run", "rate_hz": 10}"#)
        .await;
    let s1 = put
        .strip_prefix(&format!("desired put {d} "))
        .expect(&put)
        .to_owned();
    assert!(parse_version(&s1).is_some(), "a version, <run>/<seq>: {s1}");
    assert_eq!(s1.find('/'), Some(4), "a 16-bit run from --run-file: {s1}");
    let kept: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
    assert_eq!(kept["profile"], "desired.v2");
    assert!(kept["documents"]["lab/worker"].get("stamp").is_none());

    let t = spawn_owner(&[
        "--connect",
        &ep,
        "--desired-target",
        "lab/author",
        "--desired-ttl",
        "4",
        "lab/worker",
    ]);
    assert_eq!(line(&t.lines).await, format!("connected {ep}"));
    line(&t.lines).await;
    let report = |answer: String| -> serde_json::Value {
        serde_json::from_str(answer.strip_prefix("desired report ").expect(&answer)).unwrap()
    };
    let until = |what: &'static str, f: &'static (dyn Fn(&serde_json::Value) -> bool + Sync)| {
        let t = &t;
        async move {
            let deadline = std::time::Instant::now() + Duration::from_secs(20);
            loop {
                let r = report(t.ask("desired report").await);
                if f(&r) {
                    return r;
                }
                assert!(std::time::Instant::now() < deadline, "never: {what}: {r}");
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
    };
    let r = until("converged on v1", &|r| r["outcome"] == "converged").await;
    assert_eq!(
        r,
        serde_json::json!({
            "source": "desired", "outcome": "converged", "last_known": false,
            "observed": {"version": s1, "revision": 1},
            "in_force": {"version": s1, "revision": 1},
        })
    );

    // The seed carried no held stamp and was answered whole; the watch's
    // first read carried s1 and was answered with it alone.
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        let gets = a.ask("desired gets lab/worker").await;
        let reads = gets
            .strip_prefix(&format!("desired gets {d} "))
            .expect(&gets)
            .to_owned();
        if reads.ends_with(&format!(" -=whole {s1}=unchanged")) {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "never the watch's read: {gets}"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    // The author has answered the read; the target counts it when its GET
    // is sent, and expects a section once it has judged the answer (§2.5,
    // "The answer"), which is later: it is asked until it has (#1028).
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    let watch = loop {
        let watch = t.ask("desired watch").await;
        if !watch.contains("expects=none") {
            break watch;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "never the answer judged: {watch}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert!(
        watch.starts_with("desired watch watches=true expects=")
            && !watch.contains("expects=none")
            && watch.contains(" silent=false ")
            && watch.ends_with(" reads=2"),
        "{watch}"
    );

    // §2.4's bound: refused whole, at /revision (4) with its line (2).
    a.ask(r#"desired put lab/worker {"revision": 4294967296, "mode": "run", "rate_hz": 10}"#)
        .await;
    let r = until("refused", &|r| r["outcome"] == "refused").await;
    assert_eq!(
        r["refusal"],
        serde_json::json!({"code": "invalid", "pointer": 4, "detail": 2})
    );
    assert!(r["observed"].get("revision").is_none(), "{r}");

    // A delete, and one where no document is held.
    let del = a.ask("desired delete lab/worker").await;
    let deleted = del
        .strip_prefix(&format!("desired deleted {d} "))
        .expect(&del);
    assert!(parse_version(deleted).is_some(), "{del}");
    until("reverted", &|r| r["outcome"] == "reverted").await;
    assert_eq!(
        a.ask("desired delete lab/worker").await,
        format!("desired none {d}")
    );
    let again = a.ask("desired delete-unheld lab/worker").await;
    assert!(
        again.starts_with(&format!("desired deleted {d} ")),
        "{again}"
    );
    t.stop().await;
    a.stop().await;
}

#[test]
fn the_help_documents_the_desired_v2_surface() {
    for piece in [
        "desired.v2 (spec/profiles/desired/v2.md)",
        "--desired-v2 ",
        "--desired-ttl <s>",
        "--desired-timeout-ms <ms>",
        "desired delete-unheld <target>",
        "desired gets <target>",
        "<held>=<unchanged|whole>",
        "desired watch watches=<bool>",
    ] {
        assert!(owner::HELP.contains(piece), "the help lacks {piece:?}");
    }
}

/// `desired.v1` in the owner example (#840, DC): `--desired-author` and
/// `--desired-target`, two owners of one router, the scenarios' contracts
/// embedded. The author puts a document only on a change, the target acts
/// on its drive and reports; the drive refuses, fails and holds on the
/// runner's word; a restart is the process's, from the author's record;
/// `--desired-unbound` is the kill switch.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_implements_desired() {
    use zenkey::model::desired::{Outcome, Report, Source};

    let (_r1, ep) = router(None).await;
    let dir = tempfile::tempdir().unwrap();
    let record = dir.path().join("author.json");
    let record_arg = record.display().to_string();
    let author_args = [
        "--connect",
        &ep,
        "--desired-record",
        &record_arg,
        "--desired-window",
        "10",
        "lab/author",
    ];
    let a = spawn_owner(&author_args);
    assert_eq!(line(&a.lines).await, format!("connected {ep}"));
    line(&a.lines).await;
    assert_eq!(
        a.ask("desired adoption").await,
        "desired adoption found=nothing reput=- redeleted=- expired=- failed=-"
    );
    let t = spawn_owner(&[
        "--connect",
        &ep,
        "--desired-target",
        "lab/author",
        "--desired-watch",
        "lab/worker",
    ]);
    assert_eq!(line(&t.lines).await, format!("connected {ep}"));
    line(&t.lines).await;
    let d = "zk2/lab/author/tasking.v1/state/tasks/lab/worker";
    let report = |answer: String| -> Report {
        serde_json::from_str(answer.strip_prefix("desired report ").expect(&answer)).unwrap()
    };
    assert_eq!(
        report(t.ask("desired report").await),
        Report::baseline(Some(d.to_owned()))
    );
    loop {
        let acts = t.ask("desired acts").await;
        if !acts.contains("seeds=0") {
            assert!(acts.starts_with("desired acts 0 "), "{acts}");
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    tokio::time::sleep(Duration::from_millis(200)).await;

    // A put: converged on it, its stamp the report's.
    let v1 = r#"{"revision": 1, "mode": "run", "rate_hz": 10}"#;
    let put = a.ask(&format!("desired put lab/worker {v1}")).await;
    let stamp = put
        .strip_prefix(&format!("desired put {d} "))
        .unwrap_or_else(|| panic!("{put}"))
        .to_owned();
    let until = async |what: &str, f: &dyn Fn(&Report) -> bool| -> Report {
        let deadline = tokio::time::Instant::now() + SETTLE;
        loop {
            let r = report(t.ask("desired report").await);
            if f(&r) {
                return r;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "never: {what}: {r:?}"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };
    let r = until("converged", &|r| r.outcome == Some(Outcome::Converged)).await;
    assert_eq!(r.observed.unwrap().stamp.to_string(), stamp);
    assert_eq!(r.in_force, r.observed);
    assert_eq!(
        t.ask("desired running").await,
        r#"desired running {"mode":"run","rate_hz":10,"revision":1}"#
    );
    assert_eq!(
        a.ask(&format!("desired put lab/worker {v1}")).await,
        format!("desired unchanged {d}"),
        "the same content: nothing put (§2.11)"
    );

    // The drive refuses its next act, then fails one partway.
    assert_eq!(
        t.ask("desired refuse-next invalid /mode").await,
        "desired refuse-next invalid"
    );
    a.ask(r#"desired put lab/worker {"revision": 2, "mode": "halt", "rate_hz": 10}"#)
        .await;
    let r = until("refused", &|r| r.outcome == Some(Outcome::Refused)).await;
    let refusal = r.refusal.unwrap();
    assert_eq!(
        (refusal.code.as_str(), refusal.pointer.as_deref()),
        ("invalid", Some("/mode"))
    );
    assert_eq!(t.ask("desired fail-next").await, "desired fail-next");
    a.ask(r#"desired put lab/worker {"revision": 3, "mode": "halt", "rate_hz": 20}"#)
        .await;
    let r = until("failed", &|r| r.outcome == Some(Outcome::Failed)).await;
    assert_eq!(r.refusal.unwrap().code, "apply");
    assert_eq!(
        t.ask("desired running").await,
        r#"desired running {"mode":"run","rate_hz":20,"revision":1}"#
    );
    // The scenarios' own refusals: an endpoint is reach.
    a.ask(r#"desired put lab/worker {"revision": 4, "mode": "run", "rate_hz": 10, "endpoint": "tcp/10.0.0.9:7447"}"#)
        .await;
    let r = until("refused reach", &|r| {
        r.refusal.as_ref().is_some_and(|f| f.code == "reach")
    })
    .await;
    assert_eq!(r.source, Source::Desired);

    // A held act, released.
    assert_eq!(t.ask("desired hold").await, "desired hold");
    a.ask(r#"desired put lab/worker {"revision": 5, "mode": "run", "rate_hz": 30}"#)
        .await;
    loop {
        if t.ask("desired acts").await.ends_with("held=true") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(t.ask("desired release").await, "desired release");
    until("converged on v5", &|r| {
        r.outcome == Some(Outcome::Converged) && r.observed.is_some_and(|o| o.revision == Some(5))
    })
    .await;
    assert_eq!(t.ask("desired reread 2000").await, "desired reread 2000");
    assert_eq!(t.ask("desired reread off").await, "desired reread off");

    // The line put byte for byte (text 0.4, F-194): a number past a
    // double's precision keeps its exact value, and the target acts on it.
    let tool = client(&ep).await;
    let v6 = r#"{"revision": 6, "mode": "run", "rate_hz": 10, "nonce": 9007199254740993}"#;
    let put = a.ask(&format!("desired put lab/worker {v6}")).await;
    assert!(put.starts_with(&format!("desired put {d} ")), "{put}");
    assert_eq!(state(&tool, d).await, [v6.as_bytes().to_vec()]);
    until("converged on v6", &|r| {
        r.outcome == Some(Outcome::Converged) && r.observed.is_some_and(|o| o.revision == Some(6))
    })
    .await;
    assert!(
        a.ask(r#"desired put lab/worker {"revision": 7, "revision": 8}"#)
            .await
            .contains("not strict JSON"),
        "a duplicate member is not strict JSON, and nothing is put"
    );
    assert_eq!(state(&tool, d).await, [v6.as_bytes().to_vec()]);

    // What the last seed found, and the GETs that reached the slice (text
    // 0.4, F-197).
    let seeds = t.ask("desired seeds").await;
    assert!(
        seeds.starts_with("desired seeds ")
            && seeds.contains(" answered=")
            && seeds.contains(" author=")
            && seeds.contains(" archive=-")
            && seeds.contains(" revision=given"),
        "{seeds}"
    );
    let gets = a.ask("desired gets lab/worker").await;
    let n: u64 = gets
        .strip_prefix(&format!("desired gets {d} "))
        .unwrap_or_else(|| panic!("{gets}"))
        .parse()
        .unwrap();
    assert!(
        n >= 2,
        "the target's seeds and the tool's GETs reach D: {gets}"
    );
    assert_eq!(
        a.ask("desired gets lab/nobody").await,
        "desired gets zk2/lab/author/tasking.v1/state/tasks/lab/nobody 0"
    );

    // The delete: reverted.
    let del = a.ask("desired delete lab/worker").await;
    assert!(del.starts_with(&format!("desired deleted {d} ")), "{del}");
    until("reverted", &|r| r.outcome == Some(Outcome::Reverted)).await;
    assert_eq!(
        t.ask("desired running").await,
        r#"desired running {"mode":"idle","rate_hz":1,"revision":0}"#
    );
    assert_eq!(
        a.ask("desired delete lab/worker").await,
        format!("desired none {d}")
    );
    assert_eq!(a.ask("desired documents").await, "desired documents {}");
    a.ask(r#"desired put lab/spare {"revision": 1, "mode": "run", "rate_hz": 10}"#)
        .await;
    assert_eq!(
        a.ask("desired documents").await,
        r#"desired documents {"lab/spare":{"mode":"run","rate_hz":10,"revision":1}}"#
    );
    let e = a.ask("desired new-epoch").await;
    assert!(
        e.starts_with("desired new-epoch zk2/lab/author/@zk/instance/"),
        "{e}"
    );

    // Refusals.
    assert!(
        a.ask("desired report")
            .await
            .starts_with("refused desired report: this owner is no desired.v1 target")
    );
    assert!(
        t.ask("desired put lab/x {}")
            .await
            .starts_with("refused desired put lab/x {}: this owner authors no desired.v1 document")
    );
    assert!(
        a.ask("desired nope")
            .await
            .starts_with("refused desired nope: usage")
    );
    assert!(
        a.ask("desired put worker {}")
            .await
            .starts_with("refused desired put worker {}: \"worker\" names no target")
    );

    // A restart from the record: the documents put again, the delete
    // within its window made again.
    a.stop().await;
    let a = spawn_owner(&author_args);
    line(&a.lines).await;
    line(&a.lines).await;
    assert_eq!(
        a.ask("desired adoption").await,
        "desired adoption found=record reput=lab/spare redeleted=lab/worker expired=- failed=-"
    );
    a.stop().await;
    t.stop().await;

    // The kill switch.
    let u = spawn_owner(&["--connect", &ep, "--desired-unbound", "lab/other"]);
    line(&u.lines).await;
    line(&u.lines).await;
    assert_eq!(
        u.ask("desired report").await,
        r#"desired report {"source":"baseline"}"#
    );
    assert_eq!(
        u.ask("desired acts").await,
        "desired acts 0 seeds=0 held=false"
    );
    assert_eq!(u.ask("desired seeds").await, "desired seeds 0 none");
    u.stop().await;

    // Without --desired-*, a desired command is refused.
    let o = spawn_owner(&["--connect", &ep, "ex/plain"]);
    line(&o.lines).await;
    line(&o.lines).await;
    assert!(
        o.ask("desired report")
            .await
            .starts_with("refused desired report: desired.v1 is not implemented here")
    );
    o.stop().await;
    assert!(owner::Options::parse(&["--desired-hold".into(), "ex/x".into()]).is_err());
}

/// `owner --help` documents the `desired.v1` surface a live runner drives
/// (#840, DC): every option, command and answer.
#[test]
fn the_help_documents_the_desired_surface() {
    for piece in [
        "--desired-author",
        "--desired-record <file>",
        "--desired-window <s>",
        "--desired-target <sys>/<svc>",
        "--desired-unbound",
        "--desired-archive <sys>/<svc>",
        "--desired-watch",
        "--desired-reread-ms <ms>",
        "--desired-hold",
        "desired put <target> <json>",
        "desired delete <target>",
        "desired documents",
        "desired adoption",
        "desired new-epoch",
        "desired report",
        "desired running",
        "desired fail-next",
        "desired refuse-next <code> [<pointer>]",
        "desired hold",
        "desired release",
        "desired reread <ms>|off",
        "desired acts",
        "desired seeds",
        "desired gets <target>",
        "put byte for byte once it reads as",
        "desired put <key> <stamp>",
        "desired unchanged <key>",
        "desired deleted <key> <stamp>, or desired none <key>",
        "desired adoption found=<record|archive|nothing>",
        "desired acts <n> seeds=<n> held=<true|false>",
        "desired gets <key> <n>",
        "desired seeds <n> answered=<n> author=<present|absent|incomplete|not-read|not-made>",
        "archive=<-|answered|nothing> revision=<given|another:<fp>|stopped:<major>:<fp>|",
        "word|unread|not-read> [because <why>]",
        "--desired-word-alone",
        "desired seeds says revision=stopped:<major>:<fingerprint>",
        "desired seeds 0 none before the first",
        "{\"revision\": 0, \"mode\": \"idle\", \"rate_hz\": 1}",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
}

/// One JSON answer of a `redundancy` command.
async fn ask_json(o: &Running, cmd: &str) -> serde_json::Value {
    let answer = o.ask(cmd).await;
    serde_json::from_str(&answer).unwrap_or_else(|e| panic!("{cmd}: not JSON ({e}): {answer}"))
}

/// The paths of the scenarios' governed contracts.
fn governed(name: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/contracts")
        .join(format!("{name}.toml"))
        .display()
        .to_string()
}

/// `redundancy.v1` in the owner example (#841, RB): `--standby` claims, and
/// serves only once elected; a second owner stands by on the first, its id
/// lower or not; each instance answers `append` with its `--name`, counted,
/// and puts its name as `balance` when it takes over; killed (here its task
/// dropped, as a kernel closes the links), the standby takes over; a re-mint
/// keeps it serving under its new id (F-209).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_stands_by_and_takes_over() {
    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let ledger = governed("ledger.v1");
    let start = |name: &'static str, id: &'static str| {
        spawn_owner(&[
            "--connect",
            &ep,
            "--standby",
            "--election",
            "claim",
            "--instance-id",
            id,
            "--name",
            name,
            "lab/ledger",
            &ledger,
        ])
    };
    let a = start("A", "000000000000000a");
    assert_eq!(line(&a.lines).await, format!("connected {ep}"));
    assert_eq!(
        line(&a.lines).await,
        "ready zk2/lab/ledger/@zk/instance/000000000000000a"
    );
    let waited = ask_json(&a, "redundancy wait ledger.v1 serving 10000").await;
    assert_eq!(waited["reached"], true, "{waited}");
    let b = start("B", "0000000000000009");
    line(&b.lines).await;
    line(&b.lines).await;
    // B's id is the lower: a live incumbent wins whatever its id (§2.5).
    let mut role = serde_json::Value::Null;
    for _ in 0..200 {
        role = ask_json(&b, "redundancy role").await;
        if role["interfaces"]["ledger.v1"]["why"] == "incumbent" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(
        role,
        serde_json::json!({
            "redundancy": "role",
            "instance": "0000000000000009",
            "interfaces": {"ledger.v1": {
                "role": "standby", "why": "incumbent", "instance": "000000000000000a"
            }},
        })
    );
    // A call finds no standby.
    let call = |s: &zenoh::Session| {
        let s = s.clone();
        async move {
            call_raw(
                &s,
                "zk2/lab/ledger/ledger.v1/@op/append",
                b"x",
                QueryTarget::BestMatching,
                ConsolidationMode::None,
            )
            .await
            .into_iter()
            .filter_map(|r| r.into_result().ok())
            .map(|s| String::from_utf8_lossy(&record_of(&s)).into_owned())
            .collect::<Vec<_>>()
        }
    };
    assert_eq!(call(&tool).await, ["A"]);
    assert_eq!(ask_json(&a, "redundancy calls").await["calls"], 1);
    assert_eq!(ask_json(&b, "redundancy calls").await["calls"], 0);
    assert_eq!(
        state(&tool, "zk2/lab/ledger/ledger.v1/state/balance").await,
        [b"A".to_vec()],
        "A's name, put at its takeover"
    );
    let reads = ask_json(&b, "redundancy reads").await;
    assert!(
        reads["interfaces"]["ledger.v1"]["made"].as_u64().unwrap() >= 1,
        "{reads}"
    );
    assert_eq!(reads["interfaces"]["ledger.v1"]["polls"], 0);
    assert!(reads["sessions"]["reader"]["reads"].as_u64().unwrap() >= 1);
    assert_eq!(
        reads["sessions"]["watch"]["reads"], 0,
        "the watch makes no read"
    );
    assert!(
        a.ask("redundancy lock hold").await.starts_with("refused"),
        "no lock under claim"
    );

    // A crashes: B takes over, and answers.
    a.task.abort();
    let waited = ask_json(&b, "redundancy wait ledger.v1 serving 10000").await;
    assert_eq!(waited["reached"], true, "{waited}");
    // B's operation queryable reaches the tool through the router a little
    // after B serves, so the call is asked until B answers.
    eventually("B answers the call", || async {
        call(&tool).await == ["B"]
    })
    .await;
    eventually("B's name, put at its takeover", || async {
        state(&tool, "zk2/lab/ledger/ledger.v1/state/balance").await == [b"B".to_vec()]
    })
    .await;

    // A re-mint in this session: still serving, under its new id.
    let minted = ask_json(&b, "redundancy new-epoch").await;
    let next = minted["instance"].as_str().unwrap().to_owned();
    assert_ne!(next, "0000000000000009");
    tokio::time::sleep(Duration::from_secs(3)).await;
    let role = ask_json(&b, "redundancy role").await;
    assert_eq!(role["instance"], next.as_str());
    assert_eq!(role["interfaces"]["ledger.v1"]["role"], "serving", "{role}");
    let held = presence::liveliness_read(&tool, "zk2/lab/ledger/@zk/alive/**", T)
        .await
        .unwrap();
    assert_eq!(held.keys.len(), 1, "{held:?}");
    assert!(held.keys[0].contains(&next), "the token under the new id");
    b.stop().await;
}

/// `redundancy.v2` in the owner example (#987's N2): a candidate of
/// `ledger-run.v1` runs without timestamping, its first run chosen
/// (`--first-run`, scenarios-v2.md §14) and a new one taken on demand
/// (`redundancy new-run`), its state answered by snapshot (v2 §2.6); a
/// standby whose takeover puts nothing (`--takeover-puts-nothing`, §13 step
/// 3) takes over holding none, and the runtime's follower drops what the
/// last incumbent held by the omission rule (v2 §2.10).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_runs_a_redundancy_v2_candidate() {
    use zenkey::follow::FollowEvent;
    for piece in [
        "--first-run <hex>",
        "--takeover-puts-nothing",
        "redundancy run",
        "redundancy new-run",
        "{\"redundancy\": \"new-run\", \"run\": <hex>}",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
    for piece in [
        "--follow",
        "--descriptor-delay-ms <ms>",
        "\"seed_discarded\"",
    ] {
        assert!(
            consume::HELP.contains(piece),
            "consume --help names {piece:?}"
        );
    }
    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let ledger = governed("ledger-run.v1");
    let balance = "zk2/lab/ledger/ledger.v1/state/balance";
    let a = spawn_owner(&[
        "--connect",
        &ep,
        "--standby",
        "--instance-id",
        "000000000000000a",
        "--name",
        "A",
        "--first-run",
        "0a0b0c0d",
        "lab/ledger",
        &ledger,
    ]);
    line(&a.lines).await;
    line(&a.lines).await;
    let waited = ask_json(&a, "redundancy wait ledger.v1 serving 10000").await;
    assert_eq!(waited["reached"], true, "{waited}");
    assert_eq!(
        ask_json(&a, "redundancy run").await,
        serde_json::json!({"redundancy": "run", "run": "0a0b0c0d"})
    );
    // Its takeover's put, under its run, answered by one snapshot. The
    // candidate says it serves before the router has told this session of
    // its queryable, so the read waits for an answer (#1028).
    let replies: Vec<Sample> = common::eventually_some("A answers for its state", || async {
        let replies: Vec<Sample> = get(
            &tool,
            balance,
            b"",
            QueryTarget::All,
            ConsolidationMode::None,
        )
        .await
        .into_iter()
        .filter_map(|r| r.into_result().ok())
        .collect();
        (!replies.is_empty()).then_some(replies)
    })
    .await;
    assert_eq!(replies.len(), 1);
    assert!(zenkey::inband::is_snapshot(&replies[0]), "a snapshot");
    let entries = common::replies(replies[0].clone());
    assert_eq!(entries.len(), 1);
    assert_eq!(common::record(&entries[0]), b"A");
    assert_eq!(
        common::inband(&entries[0]).map(|s| s.run.hex()),
        Some("0a0b0c0d".to_owned())
    );
    // A new run on demand.
    let next = ask_json(&a, "redundancy new-run").await;
    let run = next["run"].as_str().unwrap().to_owned();
    assert_ne!(run, "0a0b0c0d");
    assert_eq!(ask_json(&a, "redundancy run").await["run"], run.as_str());

    // K, the runtime's follower, holds A's value.
    let session = client(&ep).await;
    let watch = client(&ep).await;
    let told = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let t = std::sync::Arc::clone(&told);
    let k = zenkey::consumer::Consumer::for_tool(
        &session,
        std::sync::Arc::new(common::contract("ledger-run.v1")),
        &["lab/ledger"],
        &std::collections::BTreeMap::new(),
    )
    .unwrap()
    .with_watch(watch.clone())
    .follow("state/balance", move |e| t.lock().unwrap().push(e))
    .await
    .unwrap();
    eventually("K holds A's value", || async {
        k.value(balance)
            .is_some_and(|d| d.sample.payload().to_bytes().as_ref() == b"A")
    })
    .await;

    // B stands by, then takes over at A's crash, putting nothing.
    let b = spawn_owner(&[
        "--connect",
        &ep,
        "--standby",
        "--instance-id",
        "000000000000000b",
        "--takeover-puts-nothing",
        "lab/ledger",
        &ledger,
    ]);
    line(&b.lines).await;
    line(&b.lines).await;
    let waited = ask_json(&b, "redundancy wait ledger.v1 standby 10000").await;
    assert_eq!(waited["reached"], true, "{waited}");
    a.task.abort();
    let waited = ask_json(&b, "redundancy wait ledger.v1 serving 10000").await;
    assert_eq!(waited["reached"], true, "{waited}");
    eventually("K dropped A's value by the omission rule", || async {
        k.value(balance).is_none()
            && told.lock().unwrap().iter().any(|e| {
                matches!(e,
                FollowEvent::Omitted { key, .. } if key == balance)
            })
    })
    .await;
    assert!(state(&tool, balance).await.is_empty(), "B holds no value");
    drop(k);
    b.stop().await;
}

/// `--election external` with the commands' lock (#841, RB): an owner
/// without the lock stands by, marked, whatever its id; `redundancy lock
/// hold` takes over, `lose` steps down; `--refuse-without-lock` refuses
/// to start; a governed contract without `--standby`, and `--standby`
/// without one, refuse too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_under_external() {
    let (_r1, ep) = router(None).await;
    let valve = governed("valve.v1");
    let start = |id: &'static str, extra: &[&str]| {
        let mut args = vec![
            "--connect",
            &ep,
            "--election",
            "external",
            "--instance-id",
            id,
        ];
        args.extend_from_slice(extra);
        args.extend_from_slice(&["lab/valve", &valve]);
        spawn_owner(&args)
    };
    let v1 = start("0000000000000002", &[]);
    line(&v1.lines).await;
    line(&v1.lines).await;
    let v2 = start("0000000000000001", &[]);
    line(&v2.lines).await;
    line(&v2.lines).await;
    for o in [&v1, &v2] {
        let w = ask_json(o, "redundancy wait valve.v1 standby 5000").await;
        assert_eq!(w["standing"]["why"], "no_lock", "{w}");
    }
    assert_eq!(ask_json(&v1, "redundancy lock hold").await["held"], true);
    let w = ask_json(&v1, "redundancy wait valve.v1 serving 10000").await;
    assert_eq!(w["reached"], true, "{w}");
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(
        ask_json(&v2, "redundancy role").await["interfaces"]["valve.v1"]["role"],
        "standby",
        "no election by ids moves V2"
    );
    assert_eq!(ask_json(&v1, "redundancy lock lose").await["held"], false);
    let w = ask_json(&v1, "redundancy wait valve.v1 standby 10000").await;
    assert_eq!(w["reached"], true, "the lock lost: a step-down");
    assert_eq!(ask_json(&v2, "redundancy lock hold").await["held"], true);
    let w = ask_json(&v2, "redundancy wait valve.v1 serving 10000").await;
    assert_eq!(w["reached"], true, "{w}");

    // Refusals at the start.
    let refuse = |args: &[&str]| {
        let o = spawn_owner(args);
        async move { o.task.await.unwrap().unwrap_err() }
    };
    let why = refuse(&[
        "--connect",
        &ep,
        "--refuse-without-lock",
        "lab/valve",
        &valve,
    ])
    .await;
    assert!(why.contains("§2.11"), "{why}");
    let why = refuse(&["--connect", &ep, "lab/valve", &valve]).await;
    assert!(why.contains("ServiceBuilder::redundancy"), "{why}");
    let plain = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/contracts/interop.v1.toml")
        .display()
        .to_string();
    let why = refuse(&["--connect", &ep, "--standby", "ex/plain", &plain]).await;
    assert!(why.contains("no interface"), "{why}");
    let why = refuse(&["--connect", &ep, "--election", "claim", "lab/valve", &valve]).await;
    assert!(why.contains("declares external"), "{why}");
    v1.stop().await;
    v2.stop().await;
}

/// `owner --help` documents the `redundancy.v1` surface a live runner
/// drives (#841, RB): every option, command and answer.
#[test]
fn the_help_documents_the_redundancy_surface() {
    for piece in [
        "--standby",
        "--election claim|external",
        "--instance-id <id>",
        "--name <word>",
        "--retry-ms <ms>",
        "--grace-ms <ms>",
        "--poll-ms <ms>",
        "--lease-ms <ms>",
        "--lock-file <path>",
        "--refuse-without-lock",
        "--hold-heal",
        "--peer",
        "redundancy role",
        "redundancy reads",
        "redundancy lock hold|lose",
        "redundancy calls",
        "redundancy hold-heal on|off",
        "redundancy wait <iface> serving|standby <ms>",
        "redundancy new-epoch",
        "redundancy zid",
        "--wait-go",
        "\"poll_log\"",
        "{\"redundancy\": \"role\", \"instance\": <id>, \"interfaces\": {<iface>: <standing>}}",
        "{\"redundancy\": \"lock\", \"held\": <bool>}",
        "own_claim_missing, descriptor_unread, lower_candidate,",
        "\"fault\"?: <words>",
        "refused <line>: <why>",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
}

/// desired.v1 §2.1, text 0.7, F-224 (`scenarios.md` §11): given copies of
/// `tasking.v1` with two desired resources and of `worker.v1` whose
/// requirement names both, `--desired-target` refuses to start with the
/// runtime's refusal, `not started: role "task": its binding is invalid
/// (two_documents) (desired.v1 §2.3)`, before any token.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_refuses_a_role_on_two_documents() {
    let (_r1, ep) = router(None).await;
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contracts");
    let dir = tempfile::tempdir().unwrap();
    std::fs::copy(src.join("tasking.json"), dir.path().join("tasking.json")).unwrap();
    std::fs::copy(
        src.join("../../../spec/profiles/desired/desired.v1.json"),
        dir.path().join("desired.v1.json"),
    )
    .unwrap();
    let tasking = std::fs::read_to_string(src.join("tasking.v1.toml")).unwrap()
        + "\n[resources.\"plans/{system}/{service}\"]\nkind        = \"state\"\n\
           type        = \"json:Task\"\n\
           params      = { system = \"string\", service = \"string\" }\n\
           cardinality = 16\n\
           annotations = { \"desired.target_param\" = [\"system\", \"service\"], \
           \"freshness.ttl_s\" = 0 }\n";
    let worker = std::fs::read_to_string(src.join("worker.v1.toml"))
        .unwrap()
        .replace(
            "\"../../../spec/profiles/desired/desired.v1.json\"",
            "\"desired.v1.json\"",
        )
        .replace(
            "resources = [\"tasks/{system}/{service}\"]",
            "resources = [\"tasks/{system}/{service}\", \"plans/{system}/{service}\"]",
        );
    let (t, w) = (
        dir.path().join("tasking.v1.toml"),
        dir.path().join("worker.v1.toml"),
    );
    std::fs::write(&t, tasking).unwrap();
    std::fs::write(&w, worker).unwrap();
    let (t, w) = (t.display().to_string(), w.display().to_string());
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--desired-target",
        "lab/author",
        "lab/worker",
        &t,
        &w,
    ]);
    let why = o.task.await.unwrap().unwrap_err();
    assert_eq!(
        why,
        "not started: role \"task\": its binding is invalid (two_documents) (desired.v1 §2.3)"
    );
    let g = client(&ep).await;
    let read = presence::liveliness_read(&g, "zk2/lab/worker/@zk/**", T)
        .await
        .unwrap();
    assert!(
        read.complete && read.keys.is_empty(),
        "no token of lab/worker: {read:?}"
    );
}

/// F-214 (#841, RC): a contract listing `redundancy.v1` is written only
/// once the start has checked its declaration, so a copy of `ledger.v1`
/// whose election is `"vote"` stops the owner with the start's refusal,
/// `not started: … invalid: value`, as `scenarios.md` §11 step 2 expects,
/// and never with a standby's refused write.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_refuses_an_invalid_declaration_before_writing() {
    let (_r1, ep) = router(None).await;
    let dir = tempfile::tempdir().unwrap();
    let text = std::fs::read_to_string(governed("ledger.v1"))
        .unwrap()
        .replace(
            "\"redundancy.election\" = \"claim\"",
            "\"redundancy.election\" = \"vote\"",
        );
    let path = dir.path().join("ledger.v1.toml");
    std::fs::write(&path, text).unwrap();
    let path = path.display().to_string();
    for extra in [&["--standby"][..], &[][..]] {
        let mut args = vec!["--connect", &ep];
        args.extend_from_slice(extra);
        args.extend_from_slice(&["lab/ledger", &path]);
        let o = spawn_owner(&args);
        let why = o.task.await.unwrap().unwrap_err();
        assert!(why.starts_with("not started:"), "{why}");
        assert!(why.contains("invalid: value"), "{why}");
        assert!(
            !why.contains("stands by"),
            "never a standby's refused write: {why}"
        );
    }
}

/// One major of `health` and one of `alarms` an instance (#1335): two
/// flags that name different majors are refused before a session opens,
/// and so is a flag beside the other major's standard contract file. The
/// plain flag beside either is not.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_implements_one_major_of_a_profile() {
    let parse = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        owner::Options::parse(&args).map(|_| ())
    };
    let interop = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/contracts/interop.v1.toml")
        .display()
        .to_string();
    for profile in ["health", "alarms"] {
        let (plain, v1, v2) = (
            format!("--{profile}"),
            format!("--{profile}-v1"),
            format!("--{profile}-v2"),
        );
        for (a, b) in [(&v1, &v2), (&v2, &v1)] {
            let why = parse(&[a, b, "lab/svc", &interop]).unwrap_err();
            assert!(why.starts_with(&format!("{b}: ")), "{why}");
            assert!(why.contains("an instance implements one major"), "{why}");
            assert_eq!(parse(&[&plain, a, "lab/svc", &interop]), Ok(()));
        }
    }

    let (_r1, ep) = router(None).await;
    let spec = Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/profiles");
    for (flag, file) in [
        ("--health-v1", "health/health.v2.toml"),
        ("--health-v2", "health/health.v1.toml"),
        ("--alarms-v1", "alarms/alarms.v2.toml"),
        ("--alarms-v2", "alarms/alarms.v1.toml"),
    ] {
        let file = spec.join(file).display().to_string();
        let o = spawn_owner(&["--connect", &ep, flag, "lab/svc", &file]);
        let why = o.task.await.unwrap().unwrap_err();
        assert!(why.starts_with(&format!("{file}: ")), "{why}");
        assert!(why.contains("an instance implements one major"), "{why}");
    }
}

/// F-216 and the round's stdin gaps (#841, RC): `--wait-go` opens every
/// session and starts at `go`; `redundancy zid` names the claim's, the
/// reader's and the watch's zids; without a watch session `redundancy
/// reads` lists what each poll read.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_waits_for_go_and_says_its_polls() {
    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let ledger = governed("ledger.v1");
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--wait-go",
        "--poll-ms",
        "200",
        "--instance-id",
        "000000000000000a",
        "lab/ledger",
        &ledger,
    ]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    assert_eq!(line(&o.lines).await, "waiting go");
    assert!(
        o.ask("redundancy role")
            .await
            .starts_with("refused redundancy role:")
    );
    let none = presence::liveliness_read(&tool, "zk2/lab/ledger/@zk/**", T)
        .await
        .unwrap();
    assert!(
        none.complete && none.keys.is_empty(),
        "nothing before go: {none:?}"
    );
    o.send.send("go".to_owned()).unwrap();
    assert_eq!(
        line(&o.lines).await,
        "ready zk2/lab/ledger/@zk/instance/000000000000000a"
    );
    let w = ask_json(&o, "redundancy wait ledger.v1 serving 10000").await;
    assert_eq!(w["reached"], true, "{w}");
    let zid = ask_json(&o, "redundancy zid").await;
    assert!(zid["zid"].is_string() && zid["reader"].is_string(), "{zid}");
    assert!(zid.get("watch").is_none(), "it polls: no watch session");
    assert_ne!(zid["zid"], zid["reader"]);
    tokio::time::sleep(Duration::from_millis(600)).await;
    let reads = ask_json(&o, "redundancy reads").await;
    let log = reads["interfaces"]["ledger.v1"]["poll_log"]
        .as_array()
        .unwrap();
    assert!(log.len() >= 2, "{reads}");
    let last = log.last().unwrap();
    assert_eq!(last["made"], true);
    assert_eq!(
        last["holders"],
        serde_json::json!(["000000000000000a"]),
        "{last}"
    );
    o.stop().await;
}

/// A candidate's session stamps every write whatever its clock (core §8.2's
/// exception, redundancy.v1 §2.10; F-467): the owner example run
/// `--standby --election claim` on `beacon-governed.v2`, its clock 2 s
/// ahead, as zk2py ran it for `freshness.v2` scenarios-v2.md §2 step 6.
/// Every put a subscriber hears carries the candidate's own stamp, never
/// R1's; once its guard reads the clock ahead, a put of `status` is refused
/// (core §4.3, "A candidate's"); set right, it puts again under its own
/// stamp. The same candidate given `--no-hlc` is refused before it claims.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_as_a_candidate_stamps_every_put() {
    const STATUS: &str = "zk2/lab/candidate/beacon.v2/state/status";
    let (r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let heard = tool
        .declare_subscriber(STATUS)
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();
    let contract = governed("beacon-governed.v2");
    let args = |extra: &'static [&'static str]| {
        let mut a = vec![
            "--connect",
            ep.as_str(),
            "--standby",
            "--election",
            "claim",
            "--clock-reference",
            "clock/heartbeat",
            "--clock-offset-ms",
            "2000",
        ];
        a.extend_from_slice(extra);
        a.extend(["lab/candidate", contract.as_str()]);
        a.into_iter().map(str::to_owned).collect::<Vec<_>>()
    };
    let spawn = |a: Vec<String>| spawn_owner(&a.iter().map(String::as_str).collect::<Vec<_>>());

    let o = spawn(args(&[]));
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let ready = line(&o.lines).await;
    assert!(
        ready.starts_with("ready zk2/lab/candidate/@zk/instance/"),
        "{ready}"
    );
    let w = ask_json(&o, "redundancy wait beacon.v2 serving 10000").await;
    assert_eq!(w["reached"], true, "{w}");
    let zid = ask_json(&o, "redundancy zid").await["zid"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_ne!(zid, r1.zid().to_string());
    // Every put heard carries the candidate's stamp: what it put at its
    // takeover, if anything, and this one, before its guard reads R1.
    assert_eq!(
        o.ask("put beacon.v2 state/status").await,
        format!("put {STATUS}")
    );
    let own = |s: &Sample| {
        let id = s.timestamp().map(|t| t.get_id().to_string());
        assert_eq!(
            id.as_deref(),
            Some(zid.as_str()),
            "the candidate's own stamp, not R1's ({})",
            r1.zid()
        );
    };
    own(&tokio::time::timeout(SETTLE, heard.recv_async())
        .await
        .expect("the put reaches the subscriber")
        .unwrap());
    // Its guard holds once it reads R1's stamps 2 s behind its clock: a
    // put of `status` would carry a Zenoh timestamp, and is refused.
    let refused = tokio::time::timeout(SETTLE * 4, async {
        loop {
            tool.put("clock/heartbeat", "tick").await.unwrap();
            let a = o.ask("put beacon.v2 state/status").await;
            if a.starts_with("refused") {
                break a;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("its guard holds");
    assert!(refused.contains("clock is ahead"), "{refused}");
    // Set right, the guard releases, and its put carries its own stamp.
    assert_eq!(o.ask("clock-offset 0").await, "clock-offset 0");
    let put = tokio::time::timeout(SETTLE * 4, async {
        loop {
            tool.put("clock/heartbeat", "tick").await.unwrap();
            let a = o.ask("put beacon.v2 state/status").await;
            if a.starts_with("put ") {
                break a;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("its guard releases");
    assert_eq!(put, format!("put {STATUS}"));
    tokio::time::sleep(Duration::from_millis(300)).await;
    let rest: Vec<Sample> = heard.drain().collect();
    assert!(!rest.is_empty(), "the put after the release is heard");
    rest.iter().for_each(own);
    o.stop().await;

    // `--no-hlc`: the runtime refuses a candidate whose session does not
    // stamp, before its claim (redundancy.v1 §2.10).
    let o = spawn(args(&["--no-hlc"]));
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let why = tokio::time::timeout(SETTLE, o.task)
        .await
        .expect("the owner stops")
        .unwrap()
        .expect_err("refused");
    assert!(
        why.contains("redundancy.v1 §2.10") && why.contains("timestamping"),
        "{why}"
    );
}

/// F-220 (#841, RD): `--wait-go` through the commands `main` reads, a pipe
/// standing in for standard input. A line sent before `go` is refused,
/// `go` starts the service, its instance token reaches the router, and the
/// pipe's close stops it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_starts_at_go_on_its_standard_input() {
    use std::io::Write;
    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let ledger = governed("ledger.v1");
    let args: Vec<String> = [
        "--connect",
        ep.as_str(),
        "--standby",
        "--wait-go",
        "--instance-id",
        "000000000000000a",
        "lab/ledger",
        ledger.as_str(),
    ]
    .iter()
    .map(|a| (*a).to_owned())
    .collect();
    let opts = owner::Options::parse(&args).unwrap();
    let (stdin, mut input) = std::io::pipe().unwrap();
    let (commands, closed) = owner::command_lines(move || std::io::BufReader::new(stdin));
    let (say, lines) = flume::unbounded::<String>();
    let task = tokio::spawn(async move {
        owner::run_with(
            opts,
            move |l| {
                let _ = say.send(l);
            },
            commands,
            closed,
        )
        .await
        .map_err(|e| e.to_string())
    });
    assert_eq!(line(&lines).await, format!("connected {ep}"));
    assert_eq!(line(&lines).await, "waiting go");
    writeln!(input, "redundancy role").unwrap();
    assert!(
        line(&lines)
            .await
            .starts_with("refused redundancy role: this owner starts at go"),
    );
    writeln!(input, "go").unwrap();
    assert_eq!(
        line(&lines).await,
        "ready zk2/lab/ledger/@zk/instance/000000000000000a"
    );
    eventually("its instance token at the router", || async {
        presence::liveliness_read(&tool, "zk2/lab/ledger/@zk/instance/*", T)
            .await
            .is_ok_and(|r| {
                r.keys
                    .iter()
                    .any(|k| k == "zk2/lab/ledger/@zk/instance/000000000000000a")
            })
    })
    .await;
    // Standard input's close ends the run.
    drop(input);
    tokio::time::timeout(SETTLE, task)
        .await
        .expect("the owner stops at its input's close")
        .unwrap()
        .unwrap();
}

/// `timing.v1` in the owner example (#908, MB): `--timing` implements the
/// scenarios' `pace.v1`, embedded, `cmd` paused until resumed; each sample
/// stamped by its writer with the session's zid (§2.6); an axis's member
/// token declared before its first sample and withdrawn after its last;
/// `timing stamp none` puts raw, with no stamp, under `--no-hlc`; every
/// answer one JSON line.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_drives_timing() {
    let (_r1, ep) = router_with_timestamping_off().await;
    let tool = client(&ep).await;
    let data = tool
        .declare_subscriber("zk2/ex/pace/pace.v1/stream/**")
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();
    let members = tool
        .liveliness()
        .declare_subscriber("zk2/ex/pace/@zk/member/pace.v1/**")
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();
    let o = spawn_owner(&["--connect", &ep, "--no-hlc", "--timing", "ex/pace"]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let _ready = line(&o.lines).await;
    let zid = ask_json(&o, "timing zid").await["zid"]
        .as_str()
        .unwrap()
        .to_owned();
    // cmd starts paused: nothing published.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(data.try_recv().is_err(), "cmd starts paused");
    let r = ask_json(&o, "timing resume cmd").await;
    assert_eq!(r["on"], true);
    let s = tokio::time::timeout(SETTLE, data.recv_async())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(s.key_expr().as_str(), "zk2/ex/pace/pace.v1/stream/cmd");
    let t = s.timestamp().expect("§2.6: a lifespan's sample is stamped");
    assert_eq!(t.get_id().to_string(), zid, "the owner's own stamp");
    assert_eq!(ask_json(&o, "timing writers").await["stamped"]["cmd"], true);
    // timing stamp none: raw, unstamped through a router that stamps nothing.
    ask_json(&o, "timing stamp none").await;
    let unstamped = loop {
        let s = tokio::time::timeout(SETTLE, data.recv_async())
            .await
            .unwrap()
            .unwrap();
        if s.timestamp().is_none() {
            break s;
        }
    };
    // Still under core §7.5's envelope: no stamp is not no wire (F-422).
    let bytes = unstamped.payload().to_bytes();
    let env = zenkey::model::wire::Envelope::parse(&bytes).expect("an envelope");
    let ns: u128 = String::from_utf8_lossy(env.record).parse().unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    assert!(now - ns >= 9_000_000_000, "a payload time 10 s old");
    ask_json(&o, "timing stamp own").await;
    // `timing every cmd 250` (§6 step 3): slower than its period.
    let r = ask_json(&o, "timing every cmd 250").await;
    assert_eq!(r["ms"], 250);
    let before = ask_json(&o, "timing published").await["members"]["cmd"]
        .as_u64()
        .unwrap();
    tokio::time::sleep(Duration::from_millis(1000)).await;
    let after = ask_json(&o, "timing published").await["members"]["cmd"]
        .as_u64()
        .unwrap();
    assert!(
        (3..=5).contains(&(after - before)),
        "about four in a second at 250 ms: {before} → {after}"
    );
    assert!(
        o.ask("timing every cmd 0")
            .await
            .starts_with("refused timing every cmd 0")
    );
    ask_json(&o, "timing every cmd 100").await;
    ask_json(&o, "timing pause cmd").await;
    // An axis: its member token, then its samples; removed, the token goes.
    let r = ask_json(&o, "timing add x").await;
    assert_eq!(r["member"], "axis/x");
    let tok = tokio::time::timeout(SETTLE, members.recv_async())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(tok.kind(), SampleKind::Put);
    assert!(tok.key_expr().as_str().contains("/@zk/member/pace.v1/x/"));
    loop {
        let s = tokio::time::timeout(SETTLE, data.recv_async())
            .await
            .unwrap()
            .unwrap();
        if s.key_expr().as_str().ends_with("/axis/x") {
            break;
        }
    }
    ask_json(&o, "timing remove x").await;
    let gone = tokio::time::timeout(SETTLE, members.recv_async())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(gone.kind(), SampleKind::Delete);
    // `timing declare y` (text 0.3, F-276, scenarios §3 step 5): the member
    // token alone, nothing published on it; `timing add y` then publishes,
    // the token kept and never declared again.
    while data.try_recv().is_ok() {}
    let r = ask_json(&o, "timing declare y").await;
    assert_eq!(r["member"], "axis/y");
    assert!(r["epoch"].is_string(), "{r}");
    let tok = tokio::time::timeout(SETTLE, members.recv_async())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(tok.kind(), SampleKind::Put);
    assert!(tok.key_expr().as_str().contains("/@zk/member/pace.v1/y/"));
    tokio::time::sleep(Duration::from_millis(400)).await;
    while let Ok(s) = data.try_recv() {
        assert!(
            !s.key_expr().as_str().ends_with("/axis/y"),
            "a declared member publishes nothing"
        );
    }
    assert!(
        o.ask("timing declare y")
            .await
            .starts_with("refused timing declare y")
    );
    let r = ask_json(&o, "timing add y").await;
    assert_eq!(r["epoch"], serde_json::Value::Null, "the token kept: {r}");
    loop {
        let s = tokio::time::timeout(SETTLE, data.recv_async())
            .await
            .unwrap()
            .unwrap();
        if s.key_expr().as_str().ends_with("/axis/y") {
            break;
        }
    }
    assert!(members.try_recv().is_err(), "no second token of y");
    ask_json(&o, "timing remove y").await;
    let gone = tokio::time::timeout(SETTLE, members.recv_async())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(gone.kind(), SampleKind::Delete);
    let published = ask_json(&o, "timing published").await;
    assert!(
        published["members"]["cmd"].as_u64().unwrap() >= 2,
        "{published}"
    );
    assert!(
        o.ask("timing offset x")
            .await
            .starts_with("refused timing offset x")
    );
    assert_eq!(ask_json(&o, "timing offset -700").await["ms"], -700);
    o.stop().await;
}

/// A router whose timestamping is off: an unstamped put stays so.
async fn router_with_timestamping_off() -> (zenoh::Session, String) {
    common::router_with(None, &[("timestamping/enabled", "false")]).await
}

#[test]
fn the_help_documents_the_timing_surface() {
    for piece in [
        "--timing",
        "--no-hlc",
        "timing pause|resume <member>",
        "timing every <member> <ms>",
        "timing declare <axis>",
        "timing add <axis>",
        "timing remove <axis>",
        "timing offset <ms>",
        "timing stamp own|none",
        "timing published",
        "timing zid",
        "consume --timing",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
}

/// `consume --timing`'s expired arrival (text 0.3, F-276): its `wall_ns`
/// is the wall clock the engine read at the arrival, its age's, as its
/// `--help` promises, never null.
#[test]
fn an_expired_arrival_prints_its_wall_clock() {
    use std::time::{Instant, SystemTime, UNIX_EPOCH};
    use zenkey::model::freshness::StampAge;
    use zenkey::timing::TimingEvent;
    let origin = Instant::now();
    let wall = SystemTime::now();
    let stamped = wall - Duration::from_millis(700);
    let stamp = zenoh::time::Timestamp::new(
        zenoh::time::NTP64::from(stamped.duration_since(UNIX_EPOCH).unwrap()),
        zenoh::time::TimestampId::try_from([7u8; 16]).unwrap(),
    );
    let ev = TimingEvent::Expired {
        provider: "lab/pace".parse().unwrap(),
        key: "zk2/lab/pace/pace.v1/stream/cmd".to_owned(),
        arrival: origin + Duration::from_millis(5),
        wall,
        stamp,
        age: StampAge::between(stamped, wall),
    };
    let line = consume::timing::event_line(origin, &ev);
    let ns = wall
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos()
        .to_string();
    assert_eq!(line["wall_ns"], serde_json::Value::String(ns), "{line}");
    assert_eq!(line["delivered"], false);
    assert_eq!(line["lifespan"]["verdict"], "expired");
    let age = line["stamp"]["age_ms"].as_f64().unwrap();
    assert!((age - 700.0).abs() < 0.01, "{age}");
    assert!(
        consume::HELP.contains("for an expired arrival too"),
        "--help says when wall_ns is read"
    );
}

/// The next switch line of an actuator, as JSON.
async fn switch_line(o: &Running) -> serde_json::Value {
    loop {
        let l = line(&o.lines).await;
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&l)
            && v.get("switch").is_some()
        {
            return v;
        }
    }
}

/// `arbitration.v1` in the owner example (#909, BB): `--commander` puts
/// `steer.v1`'s `cmd` at its period, `<service> <n>`, from its lead after
/// its tokens, held and resumed from stdin; `--arbitrate` is an actuator
/// on `rudder.v1`, printing each switch as the scenarios' conventions
/// write it, its first `start`'s to the dead-man, and its counts on
/// `arbitrate counts`, `deleted` among them (text 0.2, F-271); an invalid
/// declaration refuses its start, nothing declared.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_arbitrates() {
    let (_r1, ep) = router(None).await;
    let a = spawn_owner(&[
        "--connect",
        &ep,
        "--arbitrate",
        "lab/safety,lab/teleop",
        "lab/rudder-l",
    ]);
    assert_eq!(line(&a.lines).await, format!("connected {ep}"));
    assert!(line(&a.lines).await.starts_with("ready "));
    let start = switch_line(&a).await;
    assert_eq!(
        start["switch"],
        serde_json::json!({"from": null, "to": null, "cause": "start"})
    );
    assert_eq!(start["last_ms"], serde_json::Value::Null);
    let t = spawn_owner(&["--connect", &ep, "--commander", "lab/teleop"]);
    assert_eq!(line(&t.lines).await, format!("connected {ep}"));
    let _ready = line(&t.lines).await;
    let to_teleop = switch_line(&a).await;
    assert_eq!(
        to_teleop["switch"],
        serde_json::json!({"from": null, "to": "lab/teleop", "cause": "sample"})
    );
    assert!(to_teleop["at_ms"].as_f64().unwrap() > 0.0);
    let s = spawn_owner(&["--connect", &ep, "--commander", "lab/safety"]);
    assert_eq!(line(&s.lines).await, format!("connected {ep}"));
    let _ready = line(&s.lines).await;
    let to_safety = switch_line(&a).await;
    assert_eq!(
        to_safety["switch"],
        serde_json::json!({"from": "lab/teleop", "to": "lab/safety", "cause": "sample"})
    );
    assert_eq!(ask_json(&s, "commander hold").await["on"], false);
    let back = switch_line(&a).await;
    assert_eq!(
        back["switch"],
        serde_json::json!({"from": "lab/safety", "to": "lab/teleop", "cause": "deadline"})
    );
    let gap = back["at_ms"].as_f64().unwrap() - back["last_ms"].as_f64().unwrap();
    assert!(gap > 300.0 && gap <= 356.0, "{gap}");
    let counts = ask_json(&a, "arbitrate counts").await;
    let safety = &counts["counts"]["providers"]["lab/safety"];
    for k in [
        "delivered",
        "not_active",
        "deleted",
        "expired",
        "not_incumbent",
    ] {
        assert!(safety[k].is_u64(), "{k} in {counts}");
    }
    assert!(safety["delivered"].as_u64().unwrap() > 0);
    assert_eq!(counts["counts"]["unbound"], 0);
    let state = ask_json(&a, "arbitrate state").await;
    assert_eq!(state["active"], "lab/teleop");
    assert_eq!(state["watching"], true);
    assert_eq!(state["deadline_ms"], 300);
    assert!(
        ask_json(&a, "arbitrate reads").await["round_trips"]
            .as_u64()
            .unwrap()
            >= 1
    );
    assert!(
        ask_json(&s, "commander sent").await["sent"]
            .as_u64()
            .unwrap()
            > 0
    );
    // Raw, round the writer, resumed: `standby <n>`, scenarios §11 step
    // 1's payload (text 0.3, F-276).
    let tool = client(&ep).await;
    let (raw_tx, raw_rx) = flume::unbounded::<String>();
    let _raw = tool
        .declare_subscriber("zk2/lab/safety/steer.v1/stream/cmd")
        .callback(move |x: Sample| {
            // Each put's record, under core §7.5's envelope (F-422): a put
            // that is not one is named, so a bare put fails the test.
            let bytes = x.payload().to_bytes();
            let _ = raw_tx.send(match zenkey::model::wire::Envelope::parse(&bytes) {
                Ok(env) => String::from_utf8_lossy(env.record).into_owned(),
                Err(r) => format!("<not an envelope: {}>", r.reason()),
            });
        })
        .await
        .unwrap();
    assert_eq!(ask_json(&s, "commander raw on").await["raw"], true);
    assert_eq!(ask_json(&s, "commander resume").await["on"], true);
    tokio::time::timeout(SETTLE, async {
        while let Ok(p) = raw_rx.recv_async().await {
            assert!(!p.starts_with("<not an envelope"), "{p}");
            if p.starts_with("standby ") {
                return;
            }
        }
    })
    .await
    .expect("a raw put's payload is `standby <n>`");
    s.stop().await;
    t.stop().await;
    a.stop().await;

    // A reserved policy: refused at start, exit 1 from main, and nothing of
    // the instance put or declared (§2.2; scenarios §8; text 0.3, F-274):
    // a subscriber and a liveliness subscriber on `zk2/lab/**`, opened
    // before it starts, hear nothing of `lab/rudder-l`.
    let heard: std::sync::Arc<std::sync::Mutex<Vec<String>>> = std::sync::Arc::default();
    let (h1, h2) = (std::sync::Arc::clone(&heard), std::sync::Arc::clone(&heard));
    let _puts = tool
        .declare_subscriber("zk2/lab/**")
        .callback(move |x: Sample| h1.lock().unwrap().push(x.key_expr().as_str().to_owned()))
        .await
        .unwrap();
    let watch = client(&ep).await;
    let _tokens = presence::declare_subscriber(&watch, "zk2/lab/**")
        .callback(move |x: Sample| h2.lock().unwrap().push(x.key_expr().as_str().to_owned()))
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(500)).await;
    heard.lock().unwrap().clear();
    let dir = tempfile::tempdir().unwrap();
    let freshest = dir.path().join("rudder.v1.toml");
    std::fs::write(
        &freshest,
        owner::arbitrate::RUDDER_TOML.replace("\"priority\"", "\"freshest\""),
    )
    .unwrap();
    let args: Vec<String> = [
        "--connect",
        ep.as_str(),
        "--arbitrate",
        "lab/safety",
        "lab/rudder-l",
        freshest.to_str().unwrap(),
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let opts = owner::Options::parse(&args).unwrap();
    let e = owner::run(opts, |_| {}, async {}).await.unwrap_err();
    let e = e.to_string();
    assert!(
        e.starts_with("not started: lab/rudder-l: role \"cmd\" (steer.v1): arbitration.v1 invalid: policy_unsupported"),
        "{e}"
    );
    tokio::time::sleep(Duration::from_secs(3)).await;
    let rudder: Vec<String> = heard
        .lock()
        .unwrap()
        .iter()
        .filter(|k| k.starts_with("zk2/lab/rudder-l/"))
        .cloned()
        .collect();
    assert!(rudder.is_empty(), "no put and no token: {rudder:?}");
}

#[test]
fn the_help_documents_the_arbitration_surface() {
    for piece in [
        "--arbitrate <entry>",
        "--arbitrate-no-watch",
        "--watch-connect <endpoint>",
        "--clock-bound-ms <ms>",
        "--commander",
        "--commander-lead-ms <ms>",
        "arbitrate counts",
        "arbitrate state",
        "arbitrate reads",
        "\"deleted\"",
        "commander hold|resume",
        "commander raw on|off",
        "commander sent",
        "commander new-epoch",
        "\"switch\"",
        "not started: <system>/<service>",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
}

/// Core §4.3 (#976): `--run-file` takes each start's run from a
/// `FileRunStore`, the record's next counter, and `seq <n>` sets the next
/// seq, so the owner takes a new run before its seq would pass 2^24 − 1
/// (`state.md` §7 steps 1 and 3).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_takes_its_runs_from_a_run_file() {
    let (_r1, ep) = router(None).await;
    let dir = tempfile::tempdir().unwrap();
    let record = dir.path().join("owner.run");
    let record = record.to_str().unwrap();
    for n in ["0000", "0001"] {
        let o = spawn_owner(&["--connect", &ep, "--run-file", record, "ex/plain"]);
        assert_eq!(line(&o.lines).await, format!("connected {ep}"));
        line(&o.lines).await;
        assert_eq!(o.ask("seq 16777215").await, format!("seq 16777215 run {n}"));
        o.stop().await;
    }
    assert_eq!(std::fs::read(dir.path().join("owner.run")).unwrap(), [0, 1]);
    // Without a record, a random 32-bit run.
    let o = spawn_owner(&["--connect", &ep, "ex/plain"]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    line(&o.lines).await;
    let first = o.ask("seq 0").await;
    let run = first.strip_prefix("seq 0 run ").unwrap().to_owned();
    assert_eq!(run.len(), 8, "no record: a 32-bit run, {run}");
    o.stop().await;
}

/// `freshness.v2` in the owner example (#978's F3): `beacon.v2` brings the
/// profile's standard contract, the owner sends a heartbeat covering it,
/// its raw `status` put before the tokens and vouched for, and `vouch …
/// off` clears its bit, so later heartbeats vouch for nothing there.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_sends_freshness_v2_heartbeats() {
    use zenkey::model::heartbeat::{Heartbeat, Layout, Members};
    use zenkey::model::wire::Envelope;

    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let beats = tool
        .declare_subscriber("zk2/ex/beacon/freshness.v2/stream/heartbeat/beacon.v2")
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contracts/beacon.v2.toml");
    let file = file.display().to_string();
    let o = spawn_owner(&["--connect", &ep, "ex/beacon", &file]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    line(&o.lines).await;
    let layout = Layout::of(&common::contract("beacon.v2"));
    let next = || async {
        let s = tokio::time::timeout(SETTLE, beats.recv_async())
            .await
            .expect("a heartbeat")
            .unwrap();
        let bytes = s.payload().to_bytes();
        let e = Envelope::parse(&bytes).unwrap();
        assert_eq!(e.tag, layout.tag);
        Heartbeat::parse(e.record, &layout).unwrap()
    };
    let status = |hb: &Heartbeat| hb.sections[2].as_ref().unwrap().members.clone();
    let hb = next().await;
    assert_eq!(
        status(&hb),
        Members::One { vouched: true },
        "status vouched for"
    );
    assert_eq!(
        o.ask("vouch beacon.v2 state/status off").await,
        "vouch zk2/ex/beacon/beacon.v2/state/status off"
    );
    let mut cleared = false;
    for _ in 0..4 {
        if status(&next().await) == (Members::One { vouched: false }) {
            cleared = true;
            break;
        }
    }
    assert!(cleared, "a heartbeat vouches for nothing of status");
    assert_eq!(
        o.ask("vouch beacon.v2 state/status on").await,
        "vouch zk2/ex/beacon/beacon.v2/state/status on"
    );
    assert!(
        o.ask("vouch beacon.v2 state/intent maybe")
            .await
            .starts_with("refused vouch beacon.v2 state/intent maybe: usage")
    );
    assert!(
        o.ask("vouch beacon.v2 state/peer/{peer} x on")
            .await
            .contains("is no state member written here")
    );
    o.stop().await;
}

/// Core §3.3, §8.6 (#980 C1c): an owner given the deployment catalog
/// (`--catalog`, here zenoh-modem's) states its id in its descriptor, and
/// one given none leaves the member out.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_states_its_catalog() {
    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let contract = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contracts/interop.v1.toml");
    let file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/zk2/zenoh-modem/catalog.json");
    let catalog =
        zenkey::model::catalog::Catalog::parse_bytes(&std::fs::read(&file).unwrap()).unwrap();
    let (contract, file) = (contract.display().to_string(), file.display().to_string());
    for (given, stated) in [(true, Some(catalog.id())), (false, None)] {
        let mut args = vec!["--connect", ep.as_str()];
        if given {
            args.extend(["--catalog", file.as_str()]);
        }
        args.extend(["ex/owner", contract.as_str()]);
        let running = spawn_owner(&args);
        assert_eq!(line(&running.lines).await, format!("connected {ep}"));
        let ready = line(&running.lines).await;
        let instance = ready
            .rsplit('/')
            .next()
            .unwrap()
            .parse()
            .unwrap_or_else(|e| panic!("{ready}: {e}"));
        // The descriptor queryable may reach the tool's router a moment
        // after the ready line.
        let addr: zenkey::model::grammar::Addr = "ex/owner".parse().unwrap();
        let d = common::eventually_some("the descriptor", || async {
            presence::descriptor(&tool, &addr, &instance, T)
                .await
                .ok()?
                .into_descriptor()
                .ok()
        })
        .await;
        assert_eq!(d.stated_catalog(), stated, "given a catalog: {given}");
        assert_eq!(
            d.catalog.is_some(),
            given,
            "the member left out without one"
        );
        running.stop().await;
    }

    // A catalog that does not read stops the owner, naming the refusal.
    let bad = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(bad.path(), br#"{"format":"zk2-catalog/1"}"#).unwrap();
    let bad = bad.path().display().to_string();
    let running = spawn_owner(&["--connect", &ep, "--catalog", &bad, "ex/owner", &contract]);
    assert_eq!(line(&running.lines).await, format!("connected {ep}"));
    let e = running.task.await.unwrap().unwrap_err();
    assert!(e.contains("refused [member]"), "{e}");
}

/// `--owner-heartbeat` (#1110's H3; `freshness.v2` §2.4): under
/// `--catalog`, the owner confirms the three interfaces of
/// `scenarios-v2.md` §8 by one owner heartbeat per class, three groups on
/// the `host` key and one on the `link` key, and puts on no
/// `heartbeat/<iface>` key. Its descriptor exposes `heartbeats/{class}`.
/// Without `--catalog` the option is refused, naming it, and `--help` says
/// so.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_sends_owner_heartbeats() {
    use zenkey::model::canonical::Fingerprint;
    use zenkey::model::catalog::Catalog;
    use zenkey::model::heartbeat::OwnerHeartbeat;
    use zenkey::model::wire::Envelope;

    for piece in [
        "[--owner-heartbeat]",
        "--owner-heartbeat: the owner confirms its interfaces by owner heartbeats",
        "It needs\n--catalog <path>",
        "Off unless given",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }

    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let beats = tool
        .declare_subscriber("zk2/ex/w2/freshness.v2/stream/**")
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();
    let names = ["beacon.v2", "dial.v1", "pulse.v1"];
    let mut catalog = Catalog::new(0).unwrap();
    for name in names {
        let k = common::contract(name);
        catalog.push(k.iface.clone(), Fingerprint::of(&k)).unwrap();
    }
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("catalog.json");
    std::fs::write(&file, catalog.to_jcs()).unwrap();
    let file = file.display().to_string();
    let contracts: Vec<String> = names
        .iter()
        .map(|n| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("tests/contracts/{n}.toml"))
                .display()
                .to_string()
        })
        .collect();
    let mut args = vec![
        "--connect",
        ep.as_str(),
        "--catalog",
        file.as_str(),
        "--owner-heartbeat",
        "ex/w2",
    ];
    args.extend(contracts.iter().map(String::as_str));
    let o = spawn_owner(&args);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let ready = line(&o.lines).await;
    let instance = ready
        .rsplit('/')
        .next()
        .unwrap()
        .parse()
        .unwrap_or_else(|e| panic!("{ready}: {e}"));

    // Two owner heartbeats on each class's key, and nothing else under
    // freshness.v2's stream.
    let (mut host, mut link) = (Vec::new(), Vec::new());
    while host.len() < 2 || link.len() < 2 {
        let s = tokio::time::timeout(SETTLE, beats.recv_async())
            .await
            .expect("an owner heartbeat")
            .unwrap();
        let bytes = s.payload().to_bytes();
        let e = Envelope::parse(&bytes).expect("an envelope");
        let hb = OwnerHeartbeat::of(&e).expect("an owner heartbeat");
        let indices: Vec<u16> = hb.groups.iter().map(|g| g.index).collect();
        match s.key_expr().as_str() {
            "zk2/ex/w2/freshness.v2/stream/heartbeats/host" => host.push(indices),
            "zk2/ex/w2/freshness.v2/stream/heartbeats/link" => link.push(indices),
            other => panic!("{other}: a covered interface sends no heartbeat of its own"),
        }
    }
    assert!(host.iter().all(|i| i == &[0, 1, 2]), "{host:?}");
    assert!(link.iter().all(|i| i == &[0]), "{link:?}");

    // The descriptor states the catalog and serves the resource.
    let addr: zenkey::model::grammar::Addr = "ex/w2".parse().unwrap();
    let d = common::eventually_some("the descriptor", || async {
        presence::descriptor(&tool, &addr, &instance, T)
            .await
            .ok()?
            .into_descriptor()
            .ok()
    })
    .await;
    assert_eq!(d.stated_catalog(), Some(catalog.id()));
    let fv2 = d
        .interfaces
        .iter()
        .find(|e| e.iface == "freshness.v2")
        .expect("the descriptor lists freshness.v2");
    assert!(
        fv2.unavailable.is_empty(),
        "it serves heartbeats/{{class}}: {:?}",
        fv2.unavailable
    );
    o.stop().await;

    // Without --catalog the option is refused before anything is opened.
    let mut args: Vec<String> = ["--connect", ep.as_str(), "--owner-heartbeat", "ex/w2"]
        .iter()
        .map(|a| (*a).to_owned())
        .collect();
    args.extend(contracts.iter().cloned());
    let Err(e) = owner::Options::parse(&args) else {
        panic!("--owner-heartbeat without --catalog was accepted")
    };
    assert!(
        e.contains("--owner-heartbeat") && e.contains("--catalog"),
        "{e}"
    );
}

/// `--frames` (#981 K3, core §7.7): `linkframes.v1` implemented and its
/// frame resources written through the runtime's frame writer from
/// standard input, a frame's seqs one per record, a lost frame taking its
/// seqs, the open frame put by `frame flush`, and a mutation refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_writes_frames() {
    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let data = tool
        .declare_subscriber("zk2/ex/modem/linkframes.v1/stream/frames/*")
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();
    let o = spawn_owner(&["--connect", &ep, "--frames", "ex/modem"]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    line(&o.lines).await;
    let record =
        r#"{"dropped": 7, "queue_depth": 12, "duty_available": 1, "duty_wait_ms": "1500"}"#;
    // The first put that reaches the tool's subscriber, at seq 0 or later.
    let first = loop {
        let a = ask_json(&o, &format!("frame record frames/link {record}")).await;
        assert_eq!(a["put"]["records"], 1, "{a}");
        if let Ok(s) = tokio::time::timeout(Duration::from_millis(300), data.recv_async()).await {
            break s.unwrap();
        }
    };
    let e = zenkey::model::wire::Envelope::parse(&first.payload().to_bytes())
        .unwrap()
        .stamp;
    let lost = ask_json(&o, "frame lose frames/link").await;
    assert_eq!(lost["frame"], "lose");
    let a = ask_json(&o, &format!("frame record frames/link {record}")).await;
    assert_eq!(
        a["put"]["seq"],
        e.seq.get() + 1,
        "the lost frame took its seq"
    );
    let b = ask_json(&o, &format!("frame record frames/link {record}")).await;
    assert_eq!(b["put"]["seq"], e.seq.get() + 2);
    let s = tokio::time::timeout(SETTLE, data.recv_async())
        .await
        .unwrap()
        .unwrap();
    let bytes = s.payload().to_bytes();
    let got = zenkey::model::wire::Envelope::parse(&bytes).unwrap();
    assert!(got.is_frame());
    assert_eq!(got.stamp.seq.get(), e.seq.get() + 2);

    // Three records 10 s apart on the drive's clock: one frame of three.
    let sample = r#"{"temperature": "21.5", "rssi": -80, "link_up": true, "mode": "rx"}"#;
    for (at, open) in [(0, 1), (10_000, 2)] {
        let a = ask_json(&o, &format!("frame record frames/sample {sample} at={at}")).await;
        assert_eq!(
            (a["put"].clone(), a["open"].clone()),
            (serde_json::Value::Null, open.into()),
            "{a}"
        );
    }
    let a = ask_json(&o, &format!("frame record frames/sample {sample} at=20000")).await;
    assert_eq!(
        (a["put"]["seq"].clone(), a["put"]["records"].clone()),
        (0.into(), 3.into()),
        "{a}"
    );
    let a = ask_json(&o, &format!("frame record frames/sample {sample} at=30000")).await;
    assert_eq!(a["open"], 1);
    let f = ask_json(&o, "frame flush frames/sample").await;
    assert_eq!(
        (f["put"]["seq"].clone(), f["put"]["records"].clone()),
        (3.into(), 1.into()),
        "{f}"
    );
    let m = ask_json(&o, "frame mutation frames/link").await;
    assert!(
        m["refused"].as_str().unwrap().contains("frame resource"),
        "{m}"
    );
    let refused = o
        .ask("frame record frames/link {\"queue_depth\": 2000}")
        .await;
    assert!(refused.starts_with("refused frame record"), "{refused}");
    o.stop().await;
}

#[test]
fn the_help_documents_the_frames_surface() {
    for piece in [
        "--frames",
        "frame record <resource> <json> [at=<ms>]",
        "frame flush <resource>",
        "frame lose <resource>",
        "frame mutation <resource>",
        "frame new-epoch",
        "frame new-run",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
}

/// `--telemetry-v2` (#983 T3): `meterframe.v1` implemented, its frame
/// resources written through the metered frame writers from `telemetry
/// frame` lines, as `scenarios-v2.md`'s owner steps need: a 64-bit counter
/// below its last refused within the run and put raw, a 24-bit one written
/// modulo its width, the open frame flushed, a new run's restarted count
/// written, and the bare counter a `telemetry put` resource.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_meters_telemetry_frames() {
    use zenkey::model::frame::{Frame, Layout, Slot};
    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let data = tool
        .declare_subscriber("zk2/ex/meterframe/meterframe.v1/stream/frames/*")
        .with(flume::unbounded::<Sample>())
        .await
        .unwrap();
    let o = spawn_owner(&["--connect", &ep, "--telemetry-v2", "ex/meterframe"]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    line(&o.lines).await;
    let c = owner::frames_drive::meterframe().unwrap();
    let layout = |template: &str| {
        let r = c
            .resources
            .iter()
            .find(|r| r.template.as_str() == template)
            .unwrap();
        Layout::of_resource(&c, r).unwrap().unwrap()
    };
    let heard = || async {
        let s = tokio::time::timeout(SETTLE, data.recv_async())
            .await
            .expect("a frame")
            .unwrap();
        let bytes = s.payload().to_bytes().into_owned();
        let e = zenkey::model::wire::Envelope::parse(&bytes).unwrap();
        assert!(e.is_frame());
        let template = s
            .key_expr()
            .as_str()
            .rsplit_once("/stream/")
            .unwrap()
            .1
            .to_owned();
        let frame = Frame::parse(e.tag, e.record, &layout(&template)).unwrap();
        (template, e.stamp, frame)
    };
    let totals = |n: u64| format!(r#"{{"frames_total": {n}, "temperature": "21.5"}}"#);

    // 500, until a put reaches the tool's subscriber; the last one put.
    let first = loop {
        let a = ask_json(
            &o,
            &format!("telemetry frame record frames/totals {}", totals(500)),
        )
        .await;
        assert_eq!(a["put"]["records"], 1, "{a}");
        if tokio::time::timeout(Duration::from_millis(300), data.recv_async())
            .await
            .is_ok()
        {
            break a["put"].clone();
        }
    };
    tokio::time::sleep(Duration::from_millis(200)).await;
    while data.try_recv().is_ok() {}
    let (run, seq) = (first["run"].clone(), first["seq"].as_u64().unwrap());
    // 480: refused within the run, then put raw at the next seq.
    let refused = o
        .ask(&format!(
            "telemetry frame record frames/totals {}",
            totals(480)
        ))
        .await;
    assert!(
        refused.starts_with(&format!(
            "refused telemetry frame record frames/totals {}: telemetry.v2 decreased \
             field=frames_total before=500 after=480: telemetry.v2: ",
            totals(480)
        )),
        "{refused}"
    );
    let raw = ask_json(
        &o,
        &format!("telemetry frame raw frames/totals {}", totals(480)),
    )
    .await;
    assert_eq!(raw["frame"], "raw");
    assert_eq!(
        (&raw["put"]["run"], raw["put"]["seq"].as_u64()),
        (&run, Some(seq + 1))
    );
    let (template, stamp, frame) = heard().await;
    assert_eq!(
        (template.as_str(), u64::from(stamp.seq.get())),
        ("frames/totals", seq + 1)
    );
    assert_eq!(frame.records[0].slots[0], Slot::Code(480));

    // A 24-bit counter, its counts unwrapped: one frame of three records.
    for (at, rx) in [(0, 16_777_000), (1000, 16_777_316)] {
        let a = ask_json(
            &o,
            &format!("telemetry frame record frames/bytes {{\"rx\": {rx}}} at={at}"),
        )
        .await;
        assert_eq!(a["put"], serde_json::Value::Null, "{a}");
    }
    let a = ask_json(
        &o,
        "telemetry frame record frames/bytes {\"rx\": 25777316} at=2000",
    )
    .await;
    assert_eq!(a["put"]["records"], 3, "{a}");
    let (template, _, frame) = heard().await;
    assert_eq!(template, "frames/bytes");
    let codes: Vec<Slot> = frame.records.iter().map(|r| r.slots[0]).collect();
    assert_eq!(
        codes,
        [
            Slot::Code(16_777_000),
            Slot::Code(100),
            Slot::Code(9_000_100)
        ]
    );
    // The open frame flushed, then a new run: the restarted count written.
    let a = ask_json(
        &o,
        "telemetry frame record frames/bytes {\"rx\": 25777400} at=3000",
    )
    .await;
    assert_eq!(a["open"], 1);
    let f = ask_json(&o, "telemetry frame flush frames/bytes").await;
    assert_eq!(f["put"]["records"], 1, "{f}");
    heard().await;
    let n = ask_json(&o, "telemetry frame new-epoch").await;
    assert_eq!(n["frame"], "new-epoch");
    assert_ne!(n["run"], run);
    let a = ask_json(
        &o,
        &format!("telemetry frame record frames/totals {}", totals(3)),
    )
    .await;
    assert_eq!(a["put"]["run"], n["run"], "{a}");
    // A new run in the same instance, no restart (core §4.3): the next
    // count written under it.
    let r = ask_json(&o, "telemetry frame new-run").await;
    assert_eq!(
        (&r["frame"], &r["instance"]),
        (&serde_json::json!("new-run"), &n["instance"])
    );
    assert_ne!(r["run"], n["run"]);
    let a = ask_json(
        &o,
        &format!("telemetry frame record frames/totals {}", totals(4)),
    )
    .await;
    assert_eq!(a["put"]["run"], r["run"], "{a}");
    // The bare counter, a telemetry.v1 resource of the same contract.
    let put = o.ask("telemetry put sdu/dropped_total 7").await;
    assert!(
        put.starts_with("telemetry put zk2/ex/meterframe/meterframe.v1/stream/sdu/dropped_total"),
        "{put}"
    );
    // A line of no verb, and a frame resource that is not one.
    let usage = o.ask("telemetry frame").await;
    assert!(
        usage.starts_with("refused telemetry frame: telemetry frame record|"),
        "{usage}"
    );
    let nothing = o.ask("telemetry frame flush frames/nope").await;
    assert!(
        nothing.contains("no frame resource \"frames/nope\""),
        "{nothing}"
    );
    o.stop().await;
}

#[test]
fn the_help_documents_the_telemetry_v2_surface() {
    for piece in [
        "--telemetry-v2",
        "telemetry frame record <resource> <json> [at=<ms>]",
        "telemetry frame flush <resource>",
        "telemetry frame lose <resource>",
        "telemetry frame mutation <resource>",
        "telemetry frame new-epoch",
        "telemetry frame new-run",
        "telemetry frame raw <resource> <json>",
        "refused <line>: telemetry.v2 <why>: <words>",
        "decreased field=<f> before=<n> after=<n>",
        "code field=<f> code=<n>",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
}

/// `config.v2` in the owner example (#985 G2): `--config-v2` implements
/// `rfcfg.v1`, the scenarios' contract, embedded, through the runtime; a
/// black-box runner reads the record, calls in the forms, makes the device
/// refuse, restarts the owner as a new instance number, and starts a run's
/// token counter where it says. `--config` beside it is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_implements_config_v2() {
    use zenkey::config_v2;
    use zenkey::model::config::v2::Interface;
    use zenkey::{CallMetadata, Client, Outcome};

    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    assert!(
        owner::Options::parse(&["--config".into(), "--config-v2".into(), "ex/rf".into()]).is_err(),
        "one configuration per service (config.v2 §1)"
    );
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--config-v2",
        "--config-floor",
        "5",
        "ex/rf",
    ]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let ready = line(&o.lines).await;
    let first: zenkey::model::grammar::InstanceId =
        ready.rsplit('/').next().unwrap().parse().unwrap();
    let addr: zenkey::model::grammar::Addr = "ex/rf".parse().unwrap();
    let d = loop {
        match presence::descriptor(&tool, &addr, &first, T).await.unwrap() {
            presence::Found::Nothing => continue,
            found => break found.into_descriptor().unwrap(),
        }
    };
    assert!(
        d.profiles.iter().any(|p| p == "config.v2"),
        "{:?}",
        d.profiles
    );
    let contract = std::sync::Arc::new(owner::config::rfcfg().unwrap());
    let iface = Interface::of(&contract).unwrap();
    let e = d.interfaces.iter().find(|e| e.iface == "rfcfg.v1").unwrap();
    assert!(e.unavailable.is_empty(), "persist is served");

    // The record, read by S4's GET, asked again while the owner is silent.
    let read = || async {
        let deadline = tokio::time::Instant::now() + SETTLE;
        loop {
            let rx = tool
                .get("zk2/ex/rf/rfcfg.v1/state/config")
                .target(QueryTarget::All)
                .consolidation(ConsolidationMode::None)
                .timeout(T)
                .with(flume::unbounded::<Reply>())
                .await
                .unwrap();
            let mut got = None;
            while let Ok(r) = rx.recv_async().await {
                // A snapshot's page is its entries (core §4.2; #977's E3).
                for s in r.into_result().into_iter().flat_map(common::replies) {
                    let bytes = s.payload().to_bytes();
                    let e = zenkey::model::wire::Envelope::parse(&bytes).unwrap();
                    got = Some(iface.read_record(e.tag.get(), e.record, 0).unwrap());
                }
            }
            if let Some(r) = got {
                break r;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "the record never answered"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let r = read().await;
    assert_eq!((r.revision, r.floor_s), (0, 5));
    let record_line = o.ask("config record").await;
    let json = record_line
        .strip_prefix("config record ")
        .expect(&record_line);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(json).unwrap(),
        iface.fields(&r),
        "config record is the record's JSON reading"
    );

    let c = Client::new(&tool, std::sync::Arc::clone(&contract), &["ex/rf"])
        .unwrap()
        .with_timeout(Duration::from_secs(2))
        .with_metadata(CallMetadata::new("ops", "r1"));
    let set = |group: &str, fields: serde_json::Value| {
        let c = c.clone();
        let addr = addr.clone();
        let mut f = fields;
        f["dry_run"] = serde_json::json!(false);
        let record = iface
            .derived
            .set(group)
            .unwrap()
            .1
            .write(&f, None)
            .unwrap()
            .bytes;
        let resource = config_v2::set(group);
        async move {
            c.call(
                &addr,
                &resource,
                &zenkey::model::template::Bindings::new(),
                record,
            )
            .await
            .unwrap()
        }
    };

    // The device told to refuse its next apply: app, device_refused, its
    // words the message.
    let held = o.ask("config fail-apply no carrier").await;
    assert!(held.ends_with("next=fail-apply"), "{held}");
    let r = set("duty", serde_json::json!({"fraction_ppm": 20000})).await;
    let Outcome::Refused(e) = &r else {
        panic!("a refusal, not {r:?}")
    };
    assert_eq!((e.code.as_str(), e.message.as_str()), ("app", "no carrier"));
    let r = set("duty", serde_json::json!({"fraction_ppm": 20000})).await;
    let Outcome::Value(a) = &r else {
        panic!("the record, not {r:?}")
    };
    let applied = iface
        .read_record(a.tag().unwrap().get(), &a.record().unwrap(), 0)
        .unwrap();
    assert_eq!(applied.revision, 1);
    let device = o.ask("config device").await;
    assert!(
        device.contains(r#""fraction_ppm":20000"#) && device.contains("applies=1"),
        "{device}"
    );

    // The counter started at 65,535: the next token's, then a new run.
    let counter = o.ask("config counter 65535").await;
    assert!(
        counter.starts_with("config counter 65535 run "),
        "{counter}"
    );
    let mut runs = Vec::new();
    for v in [30000, 40000] {
        let r = set("duty", serde_json::json!({"fraction_ppm": v})).await;
        let Outcome::Value(a) = &r else {
            panic!("the record, not {r:?}")
        };
        let rec = iface
            .read_record(a.tag().unwrap().get(), &a.record().unwrap(), 0)
            .unwrap();
        let token = rec.last.unwrap().token;
        runs.push((token >> 16, token & 0xffff));
    }
    assert_eq!(runs[0].1, 65_535);
    assert_ne!(
        runs[0].0, runs[1].0,
        "a new run before the counter passes 65,535"
    );

    // A restart: a new instance number, from the startup values.
    let restarted = o.ask("config restart").await;
    let next: zenkey::model::grammar::InstanceId = restarted
        .strip_prefix("config restarted zk2/ex/rf/@zk/instance/")
        .unwrap_or_else(|| panic!("{restarted}"))
        .parse()
        .unwrap();
    assert_ne!(next, first);
    eventually("the new instance's record", || async {
        let r = read().await;
        r.instance != applied.instance && r.revision == 0
    })
    .await;
    assert!(
        o.ask("config nope")
            .await
            .starts_with("refused config nope: usage")
    );
    o.stop().await;
}

/// `owner --help` documents the `config.v2` surface a live runner drives
/// (#985 G2).
#[test]
fn the_help_documents_the_config_v2_surface() {
    for piece in [
        "--config-v2",
        "config.v2 (spec/profiles/config/v2.md)",
        "rfcfg.v1",
        "zk2/<system>/<service>/rfcfg.v1/state/config",
        "config counter <n>",
        "config counter <n> run <run>",
        "config record",
        "config record <json>",
        "--config is refused beside --config-v2",
    ] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
}

/// `--first-hop` (#982 H2): an owner on a first hop holds its instance
/// token alone (core §8.1), every interface in its descriptor marked
/// `"token": false`, and no bundle (§8.4): its contracts are not retrieved
/// from it. `--help` names the option.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_runs_on_a_first_hop() {
    assert!(
        owner::HELP.contains("--first-hop"),
        "--help names --first-hop"
    );
    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let standard =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/profiles/health/health.v1.toml");
    let standard = standard.display().to_string();
    let o = spawn_owner(&[
        "--connect",
        &ep,
        "--health-status",
        "OK:serving",
        "--first-hop",
        "ex/hop",
        &standard,
    ]);
    assert_eq!(line(&o.lines).await, format!("connected {ep}"));
    let ready = line(&o.lines).await;
    let key = ready.strip_prefix("ready ").unwrap().to_owned();
    let instance = key.rsplit('/').next().unwrap().parse().unwrap();
    let addr = "ex/hop".parse().unwrap();
    let d = loop {
        match presence::descriptor(&tool, &addr, &instance, T)
            .await
            .unwrap()
        {
            presence::Found::Nothing => continue,
            found => break found.into_descriptor().unwrap(),
        }
    };
    assert!(!d.interfaces.is_empty());
    assert!(
        d.interfaces.iter().all(|e| !e.token),
        "every interface tokenless: {:?}",
        d.interfaces
    );
    assert_eq!(
        presence::liveliness_keys(&tool, "zk2/ex/hop/@zk/**", T)
            .await
            .unwrap(),
        [key],
        "the instance token alone"
    );
    let health = zenkey::health::implementation();
    let got = zenkey::retrieval::fetch_bundle(&tool, health.iface(), health.fingerprint(), T)
        .await
        .unwrap();
    assert!(
        matches!(got, zenkey::retrieval::Retrieved::Unavailable { .. }),
        "no bundle held: {got:?}"
    );
    o.stop().await;
}

/// `--compact-descriptor`, and `--first-hop` with `--catalog` (#980 C5c):
/// the owner writes its descriptor in the compact form (core §3.3, §8.1),
/// its GET answered under `zenoh/bytes`, and the consume example given the
/// same catalog finds it by its instance token and that descriptor, and
/// reads it (observer §3.6). `--compact-descriptor` without `--catalog`
/// is refused before anything is opened, and `--help` names both.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owner_example_writes_its_descriptor_compact() {
    use zenkey::model::canonical::Fingerprint;
    use zenkey::model::catalog::Catalog;
    use zenkey::model::descriptor::Form;
    for piece in ["--compact-descriptor", "With --catalog too"] {
        assert!(owner::HELP.contains(piece), "--help names {piece:?}");
    }
    assert!(consume::HELP.contains("--catalog <path>"));
    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let contract = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contracts/interop.v1.toml");
    let interop = common::contract("interop.v1");
    let mut catalog = Catalog::new(0).unwrap();
    catalog
        .push(interop.iface.clone(), Fingerprint::of(&interop))
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("catalog.json");
    std::fs::write(&file, catalog.to_jcs()).unwrap();
    let file = file.display().to_string();
    let contract = contract.display().to_string();

    let Err(e) = owner::Options::parse(&[
        "--compact-descriptor".to_owned(),
        "ex/c".to_owned(),
        contract.clone(),
    ]) else {
        panic!("--compact-descriptor without --catalog was accepted")
    };
    assert!(
        e.contains("--compact-descriptor") && e.contains("--catalog"),
        "{e}"
    );

    for (address, flag) in [
        ("ex/hop", "--first-hop"),
        ("ex/near", "--compact-descriptor"),
    ] {
        let o = spawn_owner(&[
            "--connect",
            &ep,
            "--catalog",
            &file,
            flag,
            address,
            &contract,
        ]);
        assert_eq!(line(&o.lines).await, format!("connected {ep}"));
        let ready = line(&o.lines).await;
        let key = ready.strip_prefix("ready ").unwrap().to_owned();
        let instance = key.rsplit('/').next().unwrap().parse().unwrap();
        let at: zenkey::model::grammar::Addr = address.parse().unwrap();
        let reply = loop {
            if let Some(r) = presence::descriptor_reply(&tool, &at, &instance, T)
                .await
                .unwrap()
            {
                break r;
            }
        };
        assert_eq!(reply.form, Form::Compact, "{flag}");
        assert!(reply.bytes.len() < 48, "{flag}: {} B", reply.bytes.len());
        let held = presence::Held::new(
            std::sync::Arc::new(vec![catalog.clone()]),
            vec![std::sync::Arc::new(interop.clone())],
        );
        let d = presence::descriptor_held(&tool, &at, &instance, &held, T)
            .await
            .unwrap()
            .into_descriptor()
            .unwrap();
        assert_eq!(d.interfaces[0].iface, "interop.v1");
        assert_eq!(d.interfaces[0].token, flag != "--first-hop", "{flag}");
        if flag == "--first-hop" {
            // The consume example, given the catalog, finds the tokenless
            // owner through its compact descriptor.
            let args: Vec<String> = vec![
                "--catalog".into(),
                file.clone(),
                ep.clone(),
                address.into(),
                contract.clone(),
                "state/status".into(),
                "@op/echo".into(),
            ];
            let mut said = Vec::new();
            consume::run(&args, |l| said.push(l)).await.unwrap();
            assert_eq!(said[0], format!("present {address}"), "{said:?}");
            assert_eq!(said[2], "call value ping", "{said:?}");
        }
        o.stop().await;
    }
}
