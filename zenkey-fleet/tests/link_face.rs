//! `link.v1`'s scenarios, run against live routers
//! (`spec/profiles/link/scenarios.md` §1–§13, text 0.7; #769, LB, LC, LD,
//! LE and LH): one test per section, named after it. §7 runs under both
//! postures, §8 gives the generator two revisions of `radio.v1`, and §9 to
//! §11 run hand edits of the generator's block that §2.15's subject checks
//! refuse (0.4, F-120; 0.5, F-121), each with what it leaks. §11's N also
//! listens on TLS with mTLS, so that a session presents a certificate CN
//! beside its user name; its certificates are minted per run (`rcgen`).
//! §12 runs the block's text with what zenoh defaults taken out of it,
//! `enabled`, `default_permission` and rules' `flows` (0.7, F-124), and §13
//! gives two faces of one policy one far principal (0.7, F-125).
//!
//! The generator is the reference's: `plan_acl` over the example of
//! `examples/zk2/link/` (the `radio.v1` contract, its enrollment and the
//! lab router's face policy), rendered as `zenctl acl gen --face-policy
//! --json5` writes it and pasted into N, a zenoh 1.10.1 router with
//! timestamping on (a router's default) and usrpwd authentication. N listens
//! on `tcp/127.0.0.1:0`, the near side, and on a `unixsock-stream` socket,
//! the face, which is what the downsampling block selects (`link.v1` §2.14).
//! Every session authenticates as a user of its own, under `deny` unless a
//! section says `allow`; §7's X presents `local`'s credentials over the
//! face, which is the point (0.3, F-118).
//!
//! **The readers subscribe to what they are granted** (0.2, F-116): under
//! `deny`, zenoh admits a subscription or a GET only when a grant includes
//! its key expression (core §11.3), so G and L subscribe to the console
//! tool's Consume selectors, read off the plan, never to `zk2/lab/*/**`.
//!
//! **The owner** is a plain session, so what is judged is the router's
//! block and not a runtime's discipline; it serves its state as core S2
//! says, one queryable over `…/radio.v1/state/**`, which is what makes
//! §2's declaration grant matter (core §8.5, 0.30; F-117). §5's owner is the
//! runtime's own (`zenkey::ServiceBuilder`), because the tombstone window it
//! keeps, `tombstone_window_s` (core S3), is the thing judged.
//!
//! What a test cannot judge, it does not claim: the batch against the lease
//! (§2.10) is a linter's, and nothing here runs a 2,400 bit/s link.

mod util;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use util::pki::Pki;
use util::zk2::{T, eventually};
use zenkey_fleet::report::{
    AclFindingKind, AclMessage, AclPermission, AclPlan, AclPolicy, AclSubject, Enrollment,
};
use zenkey_fleet::{
    AclOptions, ContractSet, FaceAsk, RouterConfig, acl_far_json5, acl_plan_json5, check_face,
    plan_acl,
};
use zenkey_model::freshness::{self, Last, Observation, Verdict};
use zenkey_model::link;
use zenoh::Wait;
use zenoh::query::{ConsolidationMode, QueryTarget};
use zenoh::sample::SampleKind;

/// Every user N knows, password `<user>-pw`.
const USERS: [&str; 7] = [
    "router",
    "radio-a",
    "radio-b",
    "local",
    "ground",
    "ground-router",
    "probe-a",
];

/// How long a reader waits for what must not arrive, once it has seen what
/// must.
const SILENCE: Duration = Duration::from_millis(1500);

fn dir() -> PathBuf {
    util::zk2::examples().join("link")
}

fn contracts() -> ContractSet {
    let (set, problems) = ContractSet::load_path(&dir().join("radio.v1.toml"));
    assert!(problems.is_empty(), "{problems:?}");
    set
}

fn enrollment() -> Enrollment {
    toml::from_str(&std::fs::read_to_string(dir().join("radio.enrollment.toml")).unwrap()).unwrap()
}

/// The scenarios' face policy (`radio.face.toml`), each edit applied.
fn policy(edits: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(dir().join("radio.face.toml")).unwrap();
    for (from, to) in edits {
        assert!(text.contains(from), "{from:?} in the face policy");
        text = text.replace(from, to);
    }
    text
}

const SOUTH: [(&str, &str); 2] = [
    (
        "attach       = \"client\"\n",
        "attach       = \"south-region\"\nregion       = \"ground\"\n",
    ),
    (
        "far          = \"ground\"",
        "far          = \"ground-router\"",
    ),
];
const BOTH_LISTED: (&str, &str) = (
    "services = [\"radio-a\"]",
    "services = [\"radio-a\", \"radio-b\"]",
);
const CLOSED: (&str, &str) = (
    "expose       = \"link\"\ninterval_s   = 1\n",
    "expose       = \"none\"\n",
);

/// The generator: the block for `policy` from `contracts`, under `posture`.
fn plan_with(policy: &str, contracts: &ContractSet, posture: AclPermission) -> AclPlan {
    let plan = plan_acl(
        &enrollment(),
        contracts,
        &AclOptions {
            default_permission: posture,
            face_policy: Some(link::parse(policy)),
            ..AclOptions::default()
        },
    )
    .expect("the radio example plans");
    assert!(plan.refusals.is_empty(), "{:#?}", plan.refusals);
    plan
}

/// The generator: the block for `policy`, under `deny`.
fn plan(policy: &str) -> AclPlan {
    plan_with(policy, &contracts(), AclPermission::Deny)
}

/// A tool checking the block N runs (§2.15): the fragment `block` wrote,
/// read back by zenoh's loader, against the face policy and the plan the
/// generator makes of it. A hand edit of `block` is what the comparison
/// finds.
fn check(
    block: &AclPlan,
    policy: &str,
    windows: Option<&BTreeMap<String, u64>>,
) -> zenkey_fleet::report::FaceCheck {
    check_against(block, &self::plan(policy), policy, windows)
}

/// [`check`], against the plan `planned`.
fn check_against(
    block: &AclPlan,
    planned: &AclPlan,
    policy: &str,
    windows: Option<&BTreeMap<String, u64>>,
) -> zenkey_fleet::report::FaceCheck {
    check_text(&acl_plan_json5(block), planned, policy, windows)
}

/// [`check_against`], the block given as the text N runs: a hand edit of
/// what `acl_plan_json5` wrote, which zenoh's loader reads as it reads N's
/// (§12: what a block omits), or as data under a fork's binding and where a
/// rule names `keep_last` (link.v2 §2.19).
fn check_text(
    block: &str,
    planned: &AclPlan,
    policy: &str,
    windows: Option<&BTreeMap<String, u64>>,
) -> zenkey_fleet::report::FaceCheck {
    let parsed = link::parse(policy);
    let policy = parsed.policy.as_ref().unwrap();
    let config = RouterConfig::from_json5_for(&format!("{{\n{block}}}"), policy.binding).unwrap();
    check_face(
        planned,
        policy,
        &config,
        &FaceAsk {
            windows,
            ..FaceAsk::default()
        },
        "N.json5",
    )
}

fn scratch(name: &str) -> PathBuf {
    static NTH: AtomicU64 = AtomicU64::new(0);
    std::env::temp_dir().join(format!(
        "zk-lb-{}-{}-{name}",
        std::process::id(),
        NTH.fetch_add(1, Ordering::Relaxed)
    ))
}

/// N, running `plan`'s block: its near-side and face endpoints, and with
/// [`near_with`] a TLS endpoint, on the near side too.
struct Near {
    _router: zenoh::Session,
    tcp: String,
    face: String,
    tls: Option<String>,
    files: Vec<PathBuf>,
}

impl Drop for Near {
    fn drop(&mut self) {
        for f in &self.files {
            let _ = std::fs::remove_file(f);
        }
    }
}

async fn near(plan: &AclPlan) -> Near {
    near_with(plan, None).await
}

/// [`near`], with a TLS listener on `127.0.0.1` running mTLS with `pki`'s
/// certificates when given: a session over it presents its certificate's
/// CN beside its user name (§11).
async fn near_with(plan: &AclPlan, pki: Option<&Pki>) -> Near {
    near_text(&acl_plan_json5(plan), pki).await
}

/// [`near_with`], running the block given as text: what `acl_plan_json5`
/// wrote, or a hand edit of it (§12: what a block omits).
async fn near_text(block: &str, pki: Option<&Pki>) -> Near {
    let dict = scratch("near.txt");
    std::fs::write(
        &dict,
        USERS
            .iter()
            .map(|u| format!("{u}:{u}-pw\n"))
            .collect::<String>(),
    )
    .unwrap();
    let sock = scratch("face.sock");
    let face = format!("unixsock-stream/{}", sock.display());
    let (tls_listen, tls_link) = match pki {
        None => (String::new(), String::new()),
        Some(p) => (
            ", \"tls/127.0.0.1:0\"".to_owned(),
            format!(
                ", link: {{ tls: {{ root_ca_certificate: {:?}, listen_certificate: {:?}, \
                 listen_private_key: {:?}, enable_mtls: true }} }}",
                p.file("ca.pem"),
                p.file("n.pem"),
                p.file("n.key"),
            ),
        ),
    };
    let text = format!(
        "{{\n  mode: \"router\",\n  scouting: {{ multicast: {{ enabled: false }}, gossip: {{ enabled: false }} }},\n  \
         listen: {{ endpoints: [\"{}\", \"{face}\"{tls_listen}] }},\n  \
         transport: {{ auth: {{ usrpwd: {{ user: \"router\", password: \"router-pw\", dictionary_file: {:?} }} }}{tls_link} }},\n{}}}\n",
        util::ANY_PORT,
        dict.display().to_string(),
        block
    );
    let router = zenoh::open(
        zenoh::Config::from_json5(&text)
            .unwrap_or_else(|e| panic!("N's config does not parse: {e}\n{text}")),
    )
    .await
    .expect("N runs the block");
    let tcp = util::bound(&router).await;
    let tls = match pki {
        None => None,
        Some(_) => Some(
            router
                .info()
                .locators()
                .await
                .into_iter()
                .map(|l| l.to_string())
                .find(|l| l.starts_with("tls/127.0.0.1:"))
                .expect("a loopback tls listener"),
        ),
    };
    Near {
        _router: router,
        tcp,
        face,
        tls,
        files: vec![dict, sock],
    }
}

/// A client of N's TLS endpoint, as `user`, presenting the certificate of
/// the CN `cn`.
async fn tls_client(n: &Near, pki: &Pki, user: &str, cn: &str) -> zenoh::Session {
    let ep = n.tls.as_deref().expect("N listens on tls");
    let mut c = base("client");
    c.insert_json5("connect/endpoints", &format!("[\"{ep}\"]"))
        .unwrap();
    c.insert_json5(
        "transport/auth/usrpwd",
        &format!("{{ user: \"{user}\", password: \"{user}-pw\" }}"),
    )
    .unwrap();
    c.insert_json5(
        "transport/link/tls",
        &format!(
            "{{ root_ca_certificate: {:?}, connect_certificate: {:?}, connect_private_key: {:?}, \
             enable_mtls: true }}",
            pki.file("ca.pem"),
            pki.file(&format!("{cn}.pem")),
            pki.file(&format!("{cn}.key")),
        ),
    )
    .unwrap();
    zenoh::open(c)
        .await
        .unwrap_or_else(|e| panic!("{user} with the CN {cn} connects to {ep}: {e}"))
}

fn base(mode: &str) -> zenoh::Config {
    let mut c = zenoh::Config::default();
    c.insert_json5("mode", &format!("{mode:?}")).unwrap();
    c.insert_json5("scouting/multicast/enabled", "false")
        .unwrap();
    c.insert_json5("scouting/gossip/enabled", "false").unwrap();
    c
}

/// A client of the router at `ep`, as `user`.
async fn client(ep: &str, user: &str) -> zenoh::Session {
    let mut c = base("client");
    c.insert_json5("connect/endpoints", &format!("[\"{ep}\"]"))
        .unwrap();
    c.insert_json5(
        "transport/auth/usrpwd",
        &format!("{{ user: \"{user}\", password: \"{user}-pw\" }}"),
    )
    .unwrap();
    zenoh::open(c)
        .await
        .unwrap_or_else(|e| panic!("{user} connects to {ep}: {e}"))
}

/// F (§2): a router naming its region `ground`, attached to N over the
/// face as `ground-router`, with G a client of it.
struct Far {
    _router: zenoh::Session,
    tcp: String,
    dict: PathBuf,
}

impl Drop for Far {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.dict);
    }
}

async fn far(n: &Near) -> Far {
    far_with(n, false).await
}

/// [`far`], and with `admin` its admin space, to read: what F has learnt
/// is asked of F itself.
async fn far_with(n: &Near, admin: bool) -> Far {
    // A router presenting usrpwd credentials checks them on its own links
    // too, so it holds a dictionary: N's, and its client's.
    let dict = scratch("far.txt");
    std::fs::write(&dict, "router:router-pw\nground:ground-pw\n").unwrap();
    let mut c = base("router");
    if admin {
        c.insert_json5(
            "adminspace",
            "{ enabled: true, permissions: { read: true, write: false } }",
        )
        .unwrap();
    }
    c.insert_json5("region_name", "\"ground\"").unwrap();
    c.insert_json5("listen/endpoints", &format!("[\"{}\"]", util::ANY_PORT))
        .unwrap();
    c.insert_json5("connect/endpoints", &format!("[\"{}\"]", n.face))
        .unwrap();
    c.insert_json5(
        "transport/auth/usrpwd",
        &format!(
            "{{ user: \"ground-router\", password: \"ground-router-pw\", dictionary_file: {:?} }}",
            dict.display().to_string()
        ),
    )
    .unwrap();
    let router = zenoh::open(c).await.expect("F attaches to N over the face");
    let tcp = util::bound(&router).await;
    Far {
        _router: router,
        tcp,
        dict,
    }
}

/// Every delivery a reader records: its arrival, key and kind.
#[derive(Clone, Default)]
struct Seen(Arc<Mutex<Vec<(Instant, String, SampleKind)>>>);

impl Seen {
    /// Puts whose key contains `needle`.
    fn puts(&self, needle: &str) -> usize {
        self.0
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, k, kind)| *kind == SampleKind::Put && k.contains(needle))
            .count()
    }

    fn last(&self, needle: &str) -> Option<Instant> {
        self.0
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, k, _)| k.contains(needle))
            .map(|(t, _, _)| *t)
            .max()
    }

    fn len(&self) -> usize {
        self.0.lock().unwrap().len()
    }

    fn clear(&self) {
        self.0.lock().unwrap().clear();
    }
}

/// A reader's subscribers, on exactly the selectors its grants name (the
/// console's Consume, F-116), or on `only` of them.
struct Reader {
    seen: Seen,
    _subs: Vec<zenoh::pubsub::Subscriber<()>>,
}

async fn reader(s: &zenoh::Session, plan: &AclPlan, only: Option<&[String]>) -> Reader {
    let selectors: Vec<String> = match only {
        Some(o) => o.to_vec(),
        None => plan
            .rules
            .iter()
            .find(|r| r.id == "consume-in:tool.console")
            .expect("the console's Consume")
            .key_exprs
            .clone(),
    };
    subscribed(s, selectors).await
}

/// A reader subscribed to `selectors`.
async fn subscribed(s: &zenoh::Session, selectors: Vec<String>) -> Reader {
    let seen = Seen::default();
    let mut subs = Vec::new();
    for sel in selectors {
        let s2 = seen.clone();
        subs.push(
            s.declare_subscriber(sel)
                .callback(move |sample| {
                    s2.0.lock().unwrap().push((
                        Instant::now(),
                        sample.key_expr().to_string(),
                        sample.kind(),
                    ));
                })
                .await
                .unwrap(),
        );
    }
    Reader { seen, _subs: subs }
}

/// A plain owner: its instance and interface tokens, its descriptor, its
/// state queryable over `…/radio.v1/state/**` (core S2) answering
/// `peers/x`, and `reset`.
struct Owner {
    s: zenoh::Session,
    base: String,
    _tokens: Vec<zenoh::liveliness::LivelinessToken>,
    _qs: Vec<zenoh::query::Queryable<()>>,
}

async fn owner(ep: &str, name: &str) -> Owner {
    let s = client(ep, name).await;
    let base = format!("zk2/lab/{name}");
    let instance = format!("{base}/@zk/instance/00000000000000a1");
    let tokens = vec![
        s.liveliness().declare_token(&instance).await.unwrap(),
        s.liveliness()
            .declare_token(format!(
                "{base}/@zk/alive/radio.v1/00000000000000a1/0000000000000000"
            ))
            .await
            .unwrap(),
    ];
    let reply = |key: String, value: &'static str| {
        move |q: zenoh::query::Query| {
            let _ = q.reply(&key, value).wait();
        }
    };
    let qs = vec![
        s.declare_queryable(&instance)
            .complete(true)
            .callback(reply(instance.clone(), "{}"))
            .await
            .unwrap(),
        s.declare_queryable(format!("{base}/radio.v1/state/**"))
            .callback(reply(format!("{base}/radio.v1/state/peers/x"), "px"))
            .await
            .unwrap(),
        s.declare_queryable(format!("{base}/radio.v1/@op/reset"))
            .complete(true)
            .callback(reply(format!("{base}/radio.v1/@op/reset"), "reset"))
            .await
            .unwrap(),
    ];
    Owner {
        s,
        base,
        _tokens: tokens,
        _qs: qs,
    }
}

impl Owner {
    async fn put(&self, rel: &str, payload: impl Into<zenoh::bytes::ZBytes>) {
        self.s
            .put(format!("{}/radio.v1/{rel}", self.base), payload)
            .await
            .unwrap();
    }

    /// Puts `oper` until every reader has one, then clears them all: the
    /// subscriptions stand, across N and F, before the traffic starts.
    async fn settle(&self, ready: &[&Seen], clear: &[&Seen]) {
        eventually("the readers' subscriptions stand", || async {
            self.put("state/oper", "probe").await;
            tokio::time::sleep(Duration::from_millis(100)).await;
            ready.iter().all(|s| s.puts("/state/oper") > 0)
        })
        .await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        for s in ready.iter().chain(clear) {
            s.clear();
        }
    }
}

/// An event occurrence's key chunk: an occurrence chunk's shape, 8
/// Crockford digits under a 16-bit run (core §1.2).
fn occurrence(n: u64) -> String {
    format!("{n:08}")
}

/// The owner's traffic (Conventions): for 5 s, the two streams at 20 Hz,
/// the two `@stream`s at 20 Hz with 1 KB payloads, `oper` 10 times, half a
/// second apart, `peers/x` once, and `fault` and `change` 5 times each in
/// the first half second.
///
/// Paced by deadline, not by a sleep after each round: the far reader's 4 to
/// 6 downsampled samples assume the 5 s, and under load the puts' own time
/// would add to each 50 ms and stretch them (7 seen at 12 nextest threads).
async fn traffic(o: &Owner) {
    let kb = vec![0u8; 1024];
    let start = tokio::time::Instant::now();
    for i in 0..100u64 {
        o.put("stream/air/dropped_total", i.to_string()).await;
        o.put("stream/air/frames_total", i.to_string()).await;
        o.put("@stream/frames", kb.clone()).await;
        o.put("@stream/raw", kb.clone()).await;
        if i % 10 == 0 {
            o.put("state/oper", format!("v{i}")).await;
        }
        if i == 0 {
            o.put("state/peers/x", "px").await;
        }
        if i < 10 {
            let ev = if i % 2 == 0 { "fault" } else { "change" };
            o.put(&format!("events/{ev}/{}", occurrence(i)), "e").await;
        }
        tokio::time::sleep_until(start + Duration::from_millis(50 * (i + 1))).await;
    }
}

/// The value replies to a GET, or a call (`BestMatching`, core O1).
async fn values(s: &zenoh::Session, selector: &str, call: bool) -> usize {
    let rx = s
        .get(selector)
        .target(if call {
            QueryTarget::BestMatching
        } else {
            QueryTarget::All
        })
        .consolidation(ConsolidationMode::None)
        .timeout(T)
        .await
        .expect("a get is sent");
    let mut n = 0;
    while let Ok(r) = rx.recv_async().await {
        n += usize::from(r.result().is_ok());
    }
    n
}

/// A GET or a call, retried for a while: `true` once one is answered.
async fn answered(s: &zenoh::Session, selector: &str, call: bool, within: Duration) -> bool {
    let deadline = tokio::time::Instant::now() + within;
    while tokio::time::Instant::now() < deadline {
        if values(s, selector, call).await > 0 {
            return true;
        }
    }
    false
}

const PEERS_X: &str = "zk2/lab/radio-a/radio.v1/state/peers/x";
const RESET: &str = "zk2/lab/radio-a/radio.v1/@op/reset";
const INSTANCE: &str = "zk2/lab/radio-a/@zk/instance/00000000000000a1";

/// What a far reader sees of §1's traffic, and of the requests.
#[derive(Debug, PartialEq, Eq)]
struct Far1 {
    dropped: usize,
    frames: usize,
    frames_total: usize,
    raw: usize,
    oper: usize,
    fault: usize,
    change: usize,
    get: bool,
    call: bool,
    tokens: usize,
    descriptor: usize,
}

/// §1's steps 2 and 3 with `g` across the face and `l` near: the traffic,
/// the GET and the call, the tokens and the descriptor.
async fn one(o: &Owner, g: &zenoh::Session, plan: &AclPlan, l: Option<&zenoh::Session>) -> Far1 {
    let gr = reader(g, plan, None).await;
    let lr = match l {
        Some(l) => Some(reader(l, plan, None).await),
        None => None,
    };
    let mut ready = vec![&gr.seen];
    ready.extend(lr.as_ref().map(|r| &r.seen));
    o.settle(&ready, &[]).await;
    traffic(o).await;
    tokio::time::sleep(SILENCE).await;
    if let Some(lr) = &lr {
        assert_near(&lr.seen);
    }
    far1(g, &gr.seen, Duration::from_secs(5)).await
}

/// L receives every sample, put and occurrence of the owner's traffic.
fn assert_near(l: &Seen) {
    let r = "radio-a/radio.v1/";
    for res in [
        "stream/air/dropped_total",
        "stream/air/frames_total",
        "@stream/frames",
        "@stream/raw",
    ] {
        let n = l.puts(&format!("{r}{res}"));
        assert!(n >= 80, "L receives about 100 of {res}: {n}");
    }
    assert_eq!(l.puts(&format!("{r}state/oper")), 10);
    assert_eq!(l.puts(&format!("{r}events/fault/")), 5);
    assert_eq!(l.puts(&format!("{r}events/change/")), 5);
}

/// What the reader `s` saw of the owner's traffic (`seen`), and what it may
/// ask: the GET and the call, each retried for `within`; the tokens; the
/// descriptor.
async fn far1(s: &zenoh::Session, seen: &Seen, within: Duration) -> Far1 {
    let r = "radio-a/radio.v1/";
    let read = zenkey::presence::liveliness_read(s, "zk2/lab/*/@zk/**", T)
        .await
        .unwrap();
    assert!(read.complete, "a refused read is complete (§8.1): {read:?}");
    Far1 {
        dropped: seen.puts(&format!("{r}stream/air/dropped_total")),
        frames: seen.puts(&format!("{r}@stream/frames")),
        frames_total: seen.puts(&format!("{r}stream/air/frames_total")),
        raw: seen.puts(&format!("{r}@stream/raw")),
        oper: seen.puts(&format!("{r}state/oper")),
        fault: seen.puts(&format!("{r}events/fault/")),
        change: seen.puts(&format!("{r}events/change/")),
        get: answered(s, PEERS_X, false, within).await,
        call: answered(s, RESET, true, within).await,
        tokens: read.keys.len(),
        descriptor: values(s, INSTANCE, false).await,
    }
}

/// §1's expected 2–4 for the far reader: one sample per second of each
/// downsampled stream, the first at once; nothing of what stays home; the
/// state and the exposed event whole; the requests answered; no token and
/// no descriptor.
fn assert_far(g: &Far1) {
    assert!((4..=6).contains(&g.dropped), "dropped_total 4 to 6: {g:?}");
    assert!((4..=6).contains(&g.frames), "frames 4 to 6: {g:?}");
    assert_eq!(
        (g.frames_total, g.raw, g.change),
        (0, 0, 0),
        "what stays home: {g:?}"
    );
    assert_eq!((g.oper, g.fault), (10, 5), "state and event whole: {g:?}");
    assert!(g.get && g.call, "requests cross by grant: {g:?}");
    assert_eq!((g.tokens, g.descriptor), (0, 0), "no @zk: {g:?}");
}

/// §1 A face compiled and enforced, the far side a client (§2.4–§2.9).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s1_a_face_compiled_and_enforced_the_far_side_a_client() {
    let text = policy(&[]);
    let plan = plan(&text);
    // 1. The block holds the plan: the far principal's policy carries every
    //    deny, and the downsampling block one rule per crossing stream of
    //    lab/radio-a at 1 Hz.
    let ground = plan.policies.iter().find(|p| p.id == "ground").unwrap();
    for d in &plan.faces[0].deny {
        assert!(
            ground.rules.contains(&format!("face:radio:{}", d.id)),
            "{}",
            d.id
        );
    }
    let keys: Vec<&str> = plan.downsampling[0]
        .rules
        .iter()
        .map(|r| r.key_expr.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "zk2/lab/radio-a/radio.v1/@stream/frames",
            "zk2/lab/radio-a/radio.v1/stream/air/dropped_total",
        ]
    );
    assert!(plan.downsampling[0].rules.iter().all(|r| r.freq == 1.0));

    let n = near(&plan).await;
    let o = owner(&n.tcp, "radio-a").await;
    let g = client(&n.face, "ground").await;
    let l = client(&n.tcp, "local").await;
    let far = one(&o, &g, &plan, Some(&l)).await;
    assert_far(&far);
    // 3. L's requests are answered too; 4. L sees the owner's tokens and
    //    its descriptor.
    assert!(answered(&l, PEERS_X, false, Duration::from_secs(5)).await);
    assert!(answered(&l, RESET, true, Duration::from_secs(5)).await);
    eventually(
        "L sees the owner's instance and interface tokens",
        || async {
            zenkey::presence::liveliness_read(&l, "zk2/lab/*/@zk/**", T)
                .await
                .unwrap()
                .keys
                .len()
                == 2
        },
    )
    .await;
    assert_eq!(values(&l, INSTANCE, false).await, 1);
    // 5. A tool checks the block: no finding.
    let c = check(&plan, &text, None);
    assert!(c.findings.is_empty(), "{:?}", c.findings);
    assert!(
        c.comparison.findings.is_empty(),
        "{:?}",
        c.comparison.findings
    );
    assert_eq!(c.judgement.conclusive(), Some(false));
}

/// GET and call across a south region, under `plan`: whether each is
/// answered.
async fn south_requests(plan: &AclPlan) -> (bool, bool) {
    let n = near(plan).await;
    let _o = owner(&n.tcp, "radio-a").await;
    let f = far(&n).await;
    let g = client(&f.tcp, "ground").await;
    let within = Duration::from_secs(4);
    (
        answered(&g, PEERS_X, false, within).await,
        answered(&g, RESET, true, within).await,
    )
}

/// §2 A far router in a south region (§2.4, §2.5, §2.9).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s2_a_far_router_in_a_south_region() {
    let text = policy(&SOUTH);
    let plan = plan(&text);
    let gw = plan.gateway.as_ref().expect("the plan's gateway");
    assert_eq!(gw.south[0].filters[0].modes, ["peer", "client"]);
    assert_eq!(gw.south[1].filters[0].region_names, ["ground"]);
    // The declaration grant covers the owner's state queryable as it
    // declares it, and reset's (core §8.5, 0.30; F-117).
    let decl = "face-declarations:ground-router";
    let d = plan.rules.iter().find(|r| r.id == decl).expect(decl);
    for k in [
        "zk2/lab/*/radio.v1/state/**",
        "zk2/lab/*/radio.v1/@op/reset",
    ] {
        assert!(d.key_exprs.iter().any(|x| x == k), "{k}: {:?}", d.key_exprs);
    }

    // The controls: no declaration grant (step 2); one over G's own GET and
    // call selectors only, not the owner's `state/**` (step 3).
    let mut none = plan.clone();
    none.rules.retain(|r| r.id != decl);
    for p in &mut none.policies {
        p.rules.retain(|r| r != decl);
    }
    let mut selectors = plan.clone();
    for r in &mut selectors.rules {
        if r.id == decl {
            r.key_exprs.retain(|k| !k.ends_with("/state/**"));
        }
    }

    let full = async {
        let n = near(&plan).await;
        let o = owner(&n.tcp, "radio-a").await;
        let f = far(&n).await;
        let g = client(&f.tcp, "ground").await;
        one(&o, &g, &plan, None).await
    };
    let far1 = full.await;
    let without = south_requests(&none).await;
    let narrow = south_requests(&selectors).await;
    // 1. G receives what §1's G receives; its GET and call are answered.
    assert_far(&far1);
    // 2. Without the grant, neither is: F learns of no queryable.
    assert_eq!(without, (false, false), "no declaration grant");
    // 3. Over G's selectors only, the call is answered and the GET is not.
    assert_eq!(
        narrow,
        (false, true),
        "the GET's selector does not include state/**"
    );
    // 4. Router to router is refused, and no block is written.
    let err = plan_acl(
        &enrollment(),
        &contracts(),
        &AclOptions {
            face_policy: Some(link::parse(&policy(&[(
                "attach       = \"client\"",
                "attach       = \"router\"",
            )]))),
            ..AclOptions::default()
        },
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("router_attach"), "{err}");
}

/// The queryables F holds, as its admin space lists them: each key
/// expression, without the admin space's prefix.
async fn queryables_at(g: &zenoh::Session, f: &Far) -> Vec<String> {
    let prefix = format!("@/{}/router/queryable/", f._router.zid());
    let replies = g
        .get(format!("{prefix}**"))
        .timeout(Duration::from_secs(2))
        .await
        .unwrap();
    let mut keys = Vec::new();
    while let Ok(reply) = replies.recv_async().await {
        if let Ok(sample) = reply.result()
            && let Some(key) = sample.key_expr().as_str().strip_prefix(&prefix)
        {
            keys.push(key.to_owned());
        }
    }
    keys.sort();
    keys.dedup();
    keys
}

/// What F holds of radio-a's states and of radio-b's queryables, with
/// both owners at N and G asking for both from F's side, under `plan`.
async fn learnt(plan: &AclPlan) -> (bool, Vec<String>) {
    const PEERS_B: &str = "zk2/lab/radio-b/radio.v1/state/peers/x";
    let n = near(plan).await;
    let _a = owner(&n.tcp, "radio-a").await;
    let _b = owner(&n.tcp, "radio-b").await;
    let f = far_with(&n, true).await;
    let g = client(&f.tcp, "ground").await;
    let within = Duration::from_secs(4);
    // G asks for both, so F has every reason to learn of both.
    assert!(
        answered(&g, PEERS_X, false, within).await,
        "radio-a's state"
    );
    let _ = answered(&g, PEERS_B, false, Duration::from_secs(1)).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let known = queryables_at(&g, &f).await;
    (
        known
            .iter()
            .any(|k| k == "zk2/lab/radio-a/radio.v1/state/**"),
        known
            .into_iter()
            .filter(|k| k.starts_with("zk2/lab/radio-b/"))
            .collect(),
    )
}

/// §11.2 under `allow` (#1249): what a far router's principal may not
/// query is not declared toward it. F learns the queryable over radio-a's
/// states, which G may read, and none of radio-b, which no grant of G's
/// names. An owner serves its states from one queryable on `state/**`,
/// which no deny of one state's key includes: the plan denies radio-b's
/// `state/**` because it denies every state of it.
///
/// The control is the same block without `declare_queryable` in the
/// egress complement: F then holds radio-b's, and can route nothing to it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s2_under_allow_a_far_router_learns_no_queryable_it_may_not_query() {
    let text = policy(&[SOUTH[0], SOUTH[1], BOTH_LISTED]);
    // The example's console reads and calls every radio of the lab. Here
    // it is granted radio-a alone, so radio-b is in its complement.
    let narrowed = std::fs::read_to_string(dir().join("radio.enrollment.toml"))
        .unwrap()
        .replace("providers = [\"lab/*\"]", "providers = [\"lab/radio-a\"]")
        .replace("providers  = [\"lab/*\"]", "providers  = [\"lab/radio-a\"]");
    assert!(!narrowed.contains("lab/*"), "every grant narrowed");
    let narrowed: Enrollment = toml::from_str(&narrowed).unwrap();
    let plan = plan_acl(
        &narrowed,
        &contracts(),
        &AclOptions {
            default_permission: AclPermission::Allow,
            face_policy: Some(link::parse(&text)),
            ..AclOptions::default()
        },
    )
    .expect("the narrowed example plans");
    assert!(plan.refusals.is_empty(), "{:#?}", plan.refusals);
    let receive = "deny-receive:ground-router";
    let ids: Vec<&str> = plan.rules.iter().map(|r| r.id.as_str()).collect();
    let rule = plan
        .rules
        .iter()
        .find(|r| r.id == receive)
        .unwrap_or_else(|| panic!("{receive} in {ids:?}"));
    assert!(
        rule.messages.contains(&AclMessage::DeclareQueryable),
        "{:?}",
        rule.messages
    );
    for key in [
        "zk2/lab/radio-b/radio.v1/@op/reset",
        "zk2/lab/radio-b/radio.v1/state/**",
    ] {
        assert!(
            rule.key_exprs.iter().any(|k| k == key),
            "{key} in {:?}",
            rule.key_exprs
        );
    }
    // Radio-a's states are G's to read: no wide deny there.
    assert!(
        !rule
            .key_exprs
            .iter()
            .any(|k| k == "zk2/lab/radio-a/radio.v1/state/**"),
        "{:?}",
        rule.key_exprs
    );
    let mut control = plan.clone();
    for r in &mut control.rules {
        if r.id == receive {
            r.messages.retain(|m| *m != AclMessage::DeclareQueryable);
        }
    }

    let (granted, others) = learnt(&plan).await;
    assert!(granted, "F learns the queryable over what G may read");
    assert!(others.is_empty(), "F learnt of {others:?}");
    let (granted, others) = learnt(&control).await;
    assert!(granted, "the control: F learns what G may read");
    assert!(
        !others.is_empty(),
        "the control: without the rule's message F learns radio-b's queryable"
    );
}

/// Each owner's `air/dropped_total` at 20 Hz for 5 s, after the settle;
/// what G receives from each.
async fn two_owners(plan: &AclPlan) -> (usize, usize) {
    let n = near(plan).await;
    let a = owner(&n.tcp, "radio-a").await;
    let b = owner(&n.tcp, "radio-b").await;
    let g = client(&n.face, "ground").await;
    let gr = reader(&g, plan, None).await;
    eventually("G hears both owners' oper", || async {
        a.put("state/oper", "probe").await;
        b.put("state/oper", "probe").await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        gr.seen.puts("radio-a/radio.v1/state/oper") > 0
            && gr.seen.puts("radio-b/radio.v1/state/oper") > 0
    })
    .await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    gr.seen.clear();
    for i in 0..100u64 {
        a.put("stream/air/dropped_total", i.to_string()).await;
        b.put("stream/air/dropped_total", i.to_string()).await;
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    tokio::time::sleep(SILENCE).await;
    (
        gr.seen.puts("radio-a/radio.v1/stream/air/dropped_total"),
        gr.seen.puts("radio-b/radio.v1/stream/air/dropped_total"),
    )
}

/// §3 One rule per key, and a service not listed (§2.8).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s3_one_rule_per_key_and_a_service_not_listed() {
    let both_text = policy(&[BOTH_LISTED]);
    let both = plan(&both_text);
    let keys: Vec<&str> = both.downsampling[0]
        .rules
        .iter()
        .map(|r| r.key_expr.as_str())
        .collect();
    assert!(keys.contains(&"zk2/lab/radio-a/radio.v1/stream/air/dropped_total"));
    assert!(keys.contains(&"zk2/lab/radio-b/radio.v1/stream/air/dropped_total"));
    // 2. The hand-written block: one wildcard rule for the two.
    let mut hand = both.clone();
    hand.downsampling[0].rules = vec![link::Rule {
        key_expr: "zk2/lab/*/radio.v1/stream/air/dropped_total".into(),
        freq: 1.0,
        keep_last: false,
    }];
    let one_listed = plan(&policy(&[]));

    let ((a1, b1), (a2, b2), (a3, b3)) = (
        two_owners(&both).await,
        two_owners(&hand).await,
        two_owners(&one_listed).await,
    );
    // 1. A rule per key, a timer per rule.
    assert!((4..=6).contains(&a1) && (4..=6).contains(&b1), "{a1} {b1}");
    // 2. One timer for every key the rule covers.
    assert!((4..=6).contains(&(a2 + b2)), "{a2} + {b2}");
    let c = check(&hand, &both_text, None);
    assert!(
        c.findings
            .iter()
            .any(|f| f.code == link::Code::WildcardDownsampling),
        "{:?}",
        c.findings
    );
    assert_eq!(c.judgement.conclusive(), Some(true));
    // 3. A service not listed is in no rule, and crosses at its owner's rate.
    assert!((4..=6).contains(&a3), "radio-a {a3}");
    assert!(b3 >= 80, "radio-b about 100: {b3}");
}

/// `fault` and `change` 5 times each within one second; what G and L
/// receive of each.
async fn events(plan: &AclPlan) -> ((usize, usize), (usize, usize)) {
    let n = near(plan).await;
    let o = owner(&n.tcp, "radio-a").await;
    let g = client(&n.face, "ground").await;
    let l = client(&n.tcp, "local").await;
    let gr = reader(&g, plan, None).await;
    let lr = reader(&l, plan, None).await;
    // G's GET crosses whatever the face exposes: its session stands. The
    // settle waits on L, which hears `oper` whatever the face says.
    assert!(answered(&g, PEERS_X, false, Duration::from_secs(5)).await);
    o.settle(&[&lr.seen], &[&gr.seen]).await;
    for i in 0..10u64 {
        let ev = if i % 2 == 0 { "fault" } else { "change" };
        o.put(&format!("events/{ev}/{}", occurrence(i)), "e").await;
        tokio::time::sleep(Duration::from_millis(90)).await;
    }
    tokio::time::sleep(SILENCE).await;
    let count = |s: &Seen| {
        (
            s.puts("radio-a/radio.v1/events/fault/"),
            s.puts("radio-a/radio.v1/events/change/"),
        )
    };
    (count(&gr.seen), count(&lr.seen))
}

/// §4 An event that must not cross (§2.7, §2.9).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s4_an_event_that_must_not_cross() {
    let generated = plan(&policy(&[]));
    // 2. The sketch's spelling of the events deny, draft 0's keys.
    let mut sketch = generated.clone();
    let id = "face:radio:events:radio.v1";
    let rule = sketch
        .rules
        .iter_mut()
        .find(|r| r.id == id)
        .expect("the plan's events deny");
    assert_eq!(rule.key_exprs, ["zk2/*/*/radio.v1/events/change/**"]);
    rule.key_exprs = vec!["zk2/*/*/radio.v1/stream/change/**".into()];
    // 3. A face that exposes none.
    let closed = plan(&policy(&[CLOSED]));
    assert_eq!(
        closed.faces[0]
            .deny
            .iter()
            .find(|d| d.id == "events")
            .map(|d| d.key_exprs.clone()),
        Some(vec!["zk2/*/*/*/events/**".to_owned()])
    );

    let ((g1, l1), (g2, _), (g3, _)) = (
        events(&generated).await,
        events(&sketch).await,
        events(&closed).await,
    );
    // 1. Every fault on its own key, none dropped by the interval; no
    //    change. L receives all ten.
    assert_eq!(g1, (5, 0), "G");
    assert_eq!(l1, (5, 5), "L");
    // 2. The sketch's deny covers no event key.
    assert_eq!(g2, (5, 5), "G under the sketch's spelling");
    // 3. No occurrence at all.
    assert_eq!(g3, (0, 0), "G across a face that exposes none");
}

/// A late joiner's merge (core §4.2): each member and its stamp.
#[derive(Default)]
struct Merged(BTreeMap<String, Option<zenkey_model::seed::Mark>>);

impl Merged {
    /// Keeps `mark`'s sample over what `key` holds when core §4.2's merge
    /// would: by its in-band stamp, within one run by seq, the later
    /// arrival across two runs (`zenkey_model::seed::versus`).
    fn apply(&mut self, key: &str, kind: SampleKind, mark: Option<zenkey_model::seed::Mark>) {
        let newer = match (self.0.get(key).copied().flatten(), mark) {
            (Some(held), Some(m)) => matches!(
                zenkey_model::seed::versus(held, m),
                zenkey_model::seed::Versus::Newer | zenkey_model::seed::Versus::Unordered
            ),
            _ => true,
        };
        if !newer {
            return;
        }
        match kind {
            SampleKind::Put => {
                self.0.insert(key.to_owned(), mark);
            }
            SampleKind::Delete => {
                self.0.remove(key);
            }
        }
    }

    /// Seeds as core §4.2 says: subscribed already, GET each granted
    /// selector over the owner's state, merge by in-band stamp.
    async fn seed(&mut self, g: &zenoh::Session, selectors: &[String]) {
        for sel in selectors {
            let rx = g
                .get(sel.as_str())
                .target(QueryTarget::All)
                .consolidation(ConsolidationMode::None)
                .timeout(T)
                .await
                .unwrap();
            while let Ok(r) = rx.recv_async().await {
                let Ok(s) = r.result() else { continue };
                // A snapshot's page is its entries (core §4.2; #977's E3).
                let each = match zenkey::inband::read(s.clone()) {
                    zenkey::inband::Read::Snapshot { page: Ok(p), .. } => {
                        zenkey::inband::replies(s, &p)
                    }
                    _ => vec![s.clone()],
                };
                for s in each {
                    let mark = zenkey::inband::read(s.clone()).mark();
                    self.apply(s.key_expr().as_ref(), s.kind(), mark);
                }
            }
        }
    }
}

/// §5's steps 1 to 3 with the owner's window at `window_s`: what G's merge
/// holds after seeding, and after seeding again past the outage.
async fn outage(plan: &AclPlan, window_s: u64) -> (usize, usize) {
    let n = near(plan).await;
    let contract = contracts().iter().next().unwrap().contract().clone();
    let iface: zenkey_model::grammar::IfaceId = "radio.v1".parse().unwrap();
    let owner_session = client(&n.tcp, "radio-a").await;
    let mut cfg = util::zk2::config("lab/radio-a");
    cfg.tombstone_window_s = Some(window_s);
    let mut b = zenkey::ServiceBuilder::new(&owner_session, cfg);
    b.implement(zenkey::Implementation::new(contract.clone()))
        .unwrap();
    for r in &contract.resources {
        b.expose(
            &iface,
            &format!("{}/{}", r.token.as_str(), r.template.as_str()),
        )
        .unwrap();
    }
    b.serve_state(&iface).unwrap();
    let mut svc = b.start().await.expect("the owner starts under the block");
    let oper = svc
        .state_writer(&iface, "state/oper", &Default::default())
        .await
        .unwrap();
    let peer: zenkey_model::template::Bindings = [("peer".to_owned(), vec!["x".to_owned()])].into();
    let peers = svc
        .state_writer(&iface, "state/peers/{peer}", &peer)
        .await
        .unwrap();
    oper.put("on").await.unwrap();
    peers.put("px").await.unwrap();

    // G's granted selectors over lab/radio-a's state (F-116).
    let selectors = vec![
        "zk2/lab/radio-a/radio.v1/state/oper".to_owned(),
        "zk2/lab/radio-a/radio.v1/state/peers/*".to_owned(),
    ];
    let mut merged = Merged::default();
    let g = client(&n.face, "ground").await;
    let gr = reader(&g, plan, Some(&selectors)).await;
    merged.seed(&g, &selectors).await;
    let before = merged.0.len();
    // 2. The face goes down for 4 s; meanwhile the owner deletes both.
    drop(gr);
    g.close().await.unwrap();
    oper.delete().await.unwrap();
    peers.delete().await.unwrap();
    tokio::time::sleep(Duration::from_secs(4)).await;
    // 3. The face comes back, and G seeds again.
    let g = client(&n.face, "ground").await;
    let _gr = reader(&g, plan, Some(&selectors)).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    merged.seed(&g, &selectors).await;
    (before, merged.0.len())
}

/// §5 A state window raised to the outage (§2.11).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s5_a_state_window_raised_to_the_outage() {
    let text = policy(&[]);
    let plan = plan(&text);
    // The plan's floor is the face's outage, and the owner runs with it.
    let floor = plan.faces[0].windows[0].clone();
    assert_eq!((floor.service.as_str(), floor.min_s), ("lab/radio-a", 6));
    // One after the other: two runtime owners of `lab/radio-a` in one
    // process, each on a bus of its own, left a GET unanswered when run at
    // once (observed; not this profile's).
    let raised = outage(&plan, floor.min_s).await;
    let control = outage(&plan, 2).await;
    // 1–3. G held both, and its merge removes both by the owner's
    //      `reply_del`s, within the window.
    assert_eq!(raised, (2, 0), "a window of the outage keeps the deletes");
    // 4. A window below the outage loses them: both stay standing.
    assert_eq!(control, (2, 2), "a lost delete (core §4.2)");
    // The linter, given the windows, reports the control's.
    let low = BTreeMap::from([("lab/radio-a".to_owned(), 2)]);
    let c = check(&plan, &text, Some(&low));
    assert_eq!(
        c.findings,
        [link::Finding::new(
            link::Code::WindowUnderOutage,
            Some("radio"),
            "lab/radio-a"
        )]
    );
    let ok = BTreeMap::from([("lab/radio-a".to_owned(), floor.min_s)]);
    assert!(check(&plan, &text, Some(&ok)).findings.is_empty());
}

/// A tool across the face judging a provider's liveness (`freshness.v1`
/// §2.9, §5) over the plan's evidence: live while a member of it is fresh
/// by G's receive clock; never down.
fn liveness(plan: &AclPlan, seen: &Seen, since: Instant) -> &'static str {
    let evidence = &plan.faces[0]
        .liveness
        .iter()
        .find(|l| l.service == "lab/radio-a")
        .unwrap()
        .evidence;
    let contract = contracts().iter().next().unwrap().contract().clone();
    let fresh = evidence.iter().any(|name| {
        let rel = name.strip_prefix("radio.v1/").unwrap();
        let r = contract
            .resources
            .iter()
            .find(|r| format!("{}/{}", r.token.as_str(), r.template.as_str()) == rel)
            .unwrap();
        let h = freshness::horizon(r.kind, &r.annotations);
        let o = Observation::Subscribed {
            last: seen
                .last(&format!("radio-a/radio.v1/{rel}"))
                .map(|t| Last::Put(t.elapsed())),
            listened: since.elapsed(),
            complete: true,
        };
        freshness::judge(&h, &o).verdict == Verdict::Fresh
    });
    if fresh { "live" } else { "unobservable" }
}

/// §6's steps on `plan`: the verdict at 5 s, and 6 s after the owner
/// closes; and how many deliveries G had.
async fn judged(plan: &AclPlan) -> (&'static str, &'static str, usize) {
    let n = near(plan).await;
    let o = owner(&n.tcp, "radio-a").await;
    let g = client(&n.face, "ground").await;
    let evidence = vec![
        "zk2/lab/radio-a/radio.v1/state/oper".to_owned(),
        "zk2/lab/radio-a/radio.v1/stream/air/dropped_total".to_owned(),
    ];
    let gr = reader(&g, plan, Some(&evidence)).await;
    assert!(answered(&g, PEERS_X, false, Duration::from_secs(5)).await);
    tokio::time::sleep(Duration::from_millis(300)).await;
    let since = Instant::now();
    let mut at_5 = "";
    for i in 0..120u64 {
        o.put("stream/air/dropped_total", i.to_string()).await;
        if i % 40 == 0 {
            o.put("state/oper", "up").await;
        }
        if i == 100 {
            at_5 = liveness(plan, &gr.seen, since);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    // 2. The owner closes its service: nothing of it crosses any more.
    //    Across the face that is all a close changes (its tokens never
    //    crossed, §2.6), so the owner stops publishing and is left open.
    let delivered = gr.seen.len();
    tokio::time::sleep(Duration::from_secs(6)).await;
    let after = liveness(plan, &gr.seen, since);
    drop(o);
    (at_5, after, delivered)
}

/// §6 Liveness across the face (§2.12).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s6_liveness_across_the_face() {
    let open = plan(&policy(&[]));
    assert_eq!(
        open.faces[0].liveness[0].evidence,
        ["radio.v1/state/oper", "radio.v1/stream/air/dropped_total"]
    );
    let closed = plan(&policy(&[CLOSED]));
    assert!(closed.faces[0].liveness[0].evidence.is_empty());
    let (live, after, _) = judged(&open).await;
    let (from_start, _, nothing) = judged(&closed).await;
    // 1. Both fresh at G: live.
    assert_eq!(live, "live");
    // 2. Both stale: unobservable, never down (core R7).
    assert_eq!(after, "unobservable");
    // 3. No evidence: unobservable from the start, whatever the owner
    //    publishes, and nothing of it reaches G.
    assert_eq!(from_start, "unobservable");
    assert_eq!(nothing, 0, "G receives nothing of the owner");
}

/// The console's Consume selectors, as the `deny` block grants them
/// (F-116): what every reader subscribes to, under either posture.
fn selectors() -> Vec<String> {
    plan(&policy(&[]))
        .rules
        .into_iter()
        .find(|r| r.id == "consume-in:tool.console")
        .expect("the console's Consume")
        .key_exprs
}

/// How many of five puts `s` makes on `lab/radio-a`'s `air/dropped_total`,
/// a write only `lab/radio-a` may make (core §11.1, Own), reach L's reader
/// `l`, the owner silent.
async fn forged(s: &zenoh::Session, l: &Seen) -> usize {
    forged_on(s, l, "stream/air/dropped_total").await
}

/// [`forged`], on `lab/radio-a`'s resource `rel`.
async fn forged_on(s: &zenoh::Session, l: &Seen, rel: &str) -> usize {
    tokio::time::sleep(Duration::from_millis(300)).await;
    l.clear();
    for i in 0..5 {
        s.put(
            format!("zk2/lab/radio-a/radio.v1/{rel}"),
            format!("forged {i}"),
        )
        .await
        .unwrap();
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    l.puts(&format!("radio-a/radio.v1/{rel}"))
}

/// §7's steps on `plan`: L near, and a session over the face for each of
/// `users`, `true` for one that must hear the owner before the traffic
/// starts. What each one over the face receives of the owner's traffic and
/// may ask, and how many of its forged puts reach L.
async fn on_face(plan: &AclPlan, users: &[(&str, bool)]) -> Vec<(Far1, usize)> {
    on_face_text(&acl_plan_json5(plan), users).await
}

/// [`on_face`], N running the block given as text (§12).
async fn on_face_text(block: &str, users: &[(&str, bool)]) -> Vec<(Far1, usize)> {
    let sel = selectors();
    let n = near_text(block, None).await;
    let o = owner(&n.tcp, "radio-a").await;
    let l = client(&n.tcp, "local").await;
    let lr = subscribed(&l, sel.clone()).await;
    let mut sessions = Vec::new();
    let mut readers = Vec::new();
    for (user, _) in users {
        let s = client(&n.face, user).await;
        readers.push(subscribed(&s, sel.clone()).await);
        sessions.push(s);
    }
    let mut ready = vec![&lr.seen];
    let mut quiet = Vec::new();
    for ((_, hears), r) in users.iter().zip(&readers) {
        if *hears {
            ready.push(&r.seen);
        } else {
            quiet.push(&r.seen);
        }
    }
    o.settle(&ready, &quiet).await;
    traffic(&o).await;
    tokio::time::sleep(SILENCE).await;
    assert_near(&lr.seen);
    let mut out = Vec::new();
    for (s, r) in sessions.iter().zip(&readers) {
        let seen = far1(s, &r.seen, Duration::from_secs(3)).await;
        out.push((seen, forged(s, &lr.seen).await));
    }
    out
}

/// What a session over the face gets when nothing guards the face from it:
/// every push, the tokens, its requests answered (F-118's measurement).
/// The downsampling still applies: it selects by link protocol.
fn assert_unguarded(x: &Far1) {
    assert!(
        x.frames_total >= 80 && x.raw >= 80,
        "what stays home: {x:?}"
    );
    assert!(
        (4..=6).contains(&x.dropped) && (4..=6).contains(&x.frames),
        "downsampled all the same: {x:?}"
    );
    assert_eq!((x.oper, x.fault, x.change), (10, 5, 5), "{x:?}");
    assert!(x.get && x.call, "{x:?}");
    assert_eq!(
        x.tokens, 2,
        "the owner's instance and interface tokens: {x:?}"
    );
}

/// §7 A near principal's credentials on the face (§2.4).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s7_a_near_principals_credentials_on_the_face() {
    let text = policy(&[]);
    let deny = plan(&text);
    let allow = plan_with(&text, &contracts(), AclPermission::Allow);
    // 1. Every subject but the far principal's is narrowed off the face;
    //    under allow, the face has a subject of its own, in ground's policy.
    for p in [&deny, &allow] {
        for s in &p.subjects {
            match s.id.as_str() {
                "ground" => assert!(s.link_protocols.is_empty(), "{s:?}"),
                "face:radio" => assert_eq!(s.link_protocols, ["unixsock-stream"]),
                _ => assert_eq!(
                    s.link_protocols,
                    [
                        "tcp", "udp", "tls", "quic", "serial", "unixpipe", "vsock", "ws"
                    ],
                    "{}",
                    s.id
                ),
            }
        }
    }
    assert!(!deny.subjects.iter().any(|s| s.id == "face:radio"));
    let ground = allow.policies.iter().find(|p| p.id == "ground").unwrap();
    assert_eq!(ground.subjects, ["ground", "face:radio"]);

    // The controls. 2: 0.2's block, no subject narrowed. 4: under allow,
    // the subjects narrowed and no face subject. 5: under allow, the face's
    // subject with the plan's denies alone, in a policy of its own.
    let mut old = deny.clone();
    for s in &mut old.subjects {
        s.link_protocols.clear();
    }
    let mut open = allow.clone();
    open.subjects.retain(|s| s.id != "face:radio");
    for p in &mut open.policies {
        p.subjects.retain(|s| s != "face:radio");
    }
    let mut split = open.clone();
    split.subjects.push(
        allow
            .subjects
            .iter()
            .find(|s| s.id == "face:radio")
            .unwrap()
            .clone(),
    );
    split.policies.push(AclPolicy {
        id: "face:radio".into(),
        rules: ground
            .rules
            .iter()
            .filter(|r| r.starts_with("face:radio:"))
            .cloned()
            .collect(),
        subjects: vec!["face:radio".into()],
    });

    let under_deny = on_face(&deny, &[("ground", true), ("local", false)]).await;
    let under_old = on_face(&old, &[("local", true)]).await;
    let under_allow = on_face(&allow, &[("ground", true), ("local", true)]).await;
    let under_open = on_face(&open, &[("local", true)]).await;
    let under_split = on_face(&split, &[("ground", true)]).await;

    // 1. Under deny, `local` over the face matches no subject: nothing at
    //    all, its requests unanswered. G as §1.
    assert_far(&under_deny[0].0);
    let nothing = Far1 {
        dropped: 0,
        frames: 0,
        frames_total: 0,
        raw: 0,
        oper: 0,
        fault: 0,
        change: 0,
        get: false,
        call: false,
        tokens: 0,
        descriptor: 0,
    };
    assert_eq!(under_deny[1], (nothing, 0), "local over the face, deny");
    // 2. 0.2's block: local's subject matches over the face, and its
    //    grants carry everything there (F-118).
    assert_unguarded(&under_old[0].0);
    // 3. Under allow, `local` over the face matches the face's subject, in
    //    ground's policy: what G gets, never more. Neither may write
    //    radio-a's keys.
    assert_far(&under_allow[0].0);
    assert_far(&under_allow[1].0);
    assert_eq!((under_allow[0].1, under_allow[1].1), (0, 0), "no forgery");
    // 4. Narrowed with no face subject, under allow: no subject, the
    //    default, everything, its writes included.
    assert_unguarded(&under_open[0].0);
    assert_eq!(under_open[0].1, 5, "a session matching no subject writes");
    // 5. A face subject with the plan's denies alone undoes ground's own:
    //    any allow wins across subjects, so its writes reach L.
    assert_far(&under_split[0].0);
    assert_eq!(under_split[0].1, 5, "ground's deny-write undone");

    // 6. A tool checks each block (§2.15).
    let clean = check(&deny, &text, None);
    assert!(clean.findings.is_empty(), "{:?}", clean.findings);
    assert!(clean.comparison.findings.is_empty());
    let c = check(&old, &text, None);
    let near: Vec<(link::Code, &str)> =
        c.findings.iter().map(|f| (f.code, f.at.as_str())).collect();
    assert_eq!(
        near,
        [
            (link::Code::NearSubjectOnFace, "ground-router"),
            (link::Code::NearSubjectOnFace, "local"),
            (link::Code::NearSubjectOnFace, "radio-a"),
            (link::Code::NearSubjectOnFace, "radio-b"),
        ]
    );
    let clean = check_against(&allow, &allow, &text, None);
    assert!(clean.findings.is_empty(), "{:?}", clean.findings);
    assert!(clean.comparison.findings.is_empty());
    let c = check_against(&open, &allow, &text, None);
    assert_eq!(
        c.findings,
        [link::Finding::new(
            link::Code::FaceSubjectMissing,
            Some("radio"),
            "unixsock-stream"
        )]
    );
    // The face subject in a policy of its own: misplaced, since 0.4 reads
    // which policies list a subject (F-120); the comparison names the
    // policy too.
    let c = check_against(&split, &allow, &text, None);
    assert_eq!(
        c.findings,
        [link::Finding::new(
            link::Code::FaceSubjectMisplaced,
            Some("radio"),
            "face:radio"
        )]
    );
    assert!(!c.comparison.findings.is_empty());
}

/// `radio.v1` minor 1: minor 0 with `air/frames_total` marked `link`, an
/// annotation changed, which core §9.8 classes a review.
fn minor_1() -> ContractSet {
    let text = std::fs::read_to_string(dir().join("radio.v1.toml")).unwrap();
    let from = "[resources.\"air/frames_total\"]                # stays home\n\
                kind = \"stream\"\n\
                type = { raw = \"text/plain\" }\n";
    assert!(text.contains(from) && text.contains("minor = 0"));
    let text = text.replace("minor = 0", "minor = 1").replace(
        from,
        "[resources.\"air/frames_total\"]\n\
         kind        = \"stream\"\n\
         type        = { raw = \"text/plain\" }\n\
         annotations = { \"link.exposure\" = \"link\" }\n",
    );
    let path = scratch("radio.v1.toml");
    std::fs::write(&path, text).unwrap();
    let (set, problems) = ContractSet::load_path(&path);
    let _ = std::fs::remove_file(&path);
    assert!(problems.is_empty(), "{problems:?}");
    set
}

/// Both owners' `air/frames_total` and `air/dropped_total` at 20 Hz for
/// 5 s, after the settle: what G receives of each owner's two streams, and
/// what L receives of each owner's `air/frames_total`.
async fn two_minors(plan: &AclPlan) -> ([usize; 2], [usize; 2], [usize; 2]) {
    let sel = selectors();
    let n = near(plan).await;
    let a = owner(&n.tcp, "radio-a").await;
    let b = owner(&n.tcp, "radio-b").await;
    let g = client(&n.face, "ground").await;
    let l = client(&n.tcp, "local").await;
    let gr = reader(&g, plan, Some(&sel)).await;
    let lr = reader(&l, plan, Some(&sel)).await;
    eventually("G and L hear both owners' oper", || async {
        a.put("state/oper", "probe").await;
        b.put("state/oper", "probe").await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        [&gr.seen, &lr.seen].iter().all(|s| {
            s.puts("radio-a/radio.v1/state/oper") > 0 && s.puts("radio-b/radio.v1/state/oper") > 0
        })
    })
    .await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    gr.seen.clear();
    lr.seen.clear();
    for i in 0..100u64 {
        for o in [&a, &b] {
            o.put("stream/air/frames_total", i.to_string()).await;
            o.put("stream/air/dropped_total", i.to_string()).await;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    tokio::time::sleep(SILENCE).await;
    let of = |s: &Seen, stream: &str| {
        ["radio-a", "radio-b"].map(|o| s.puts(&format!("{o}/radio.v1/stream/air/{stream}")))
    };
    (
        of(&gr.seen, "frames_total"),
        of(&gr.seen, "dropped_total"),
        of(&lr.seen, "frames_total"),
    )
}

/// §8 Two minors that disagree on a stream's exposure (§2.3, §2.7).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s8_two_minors_that_disagree_on_a_streams_exposure() {
    let text = policy(&[BOTH_LISTED]);
    let mut both = contracts();
    both.extend(minor_1());
    let together = plan_with(&text, &both, AclPermission::Deny);
    let newer = plan_with(&text, &minor_1(), AclPermission::Deny);
    let older = plan(&text);
    // 1. From both revisions: the warning, and minor 0's denies and rules.
    assert_eq!(together.contracts.len(), 2, "{:?}", together.contracts);
    assert_eq!(
        together.faces[0].findings,
        [link::Finding::new(
            link::Code::ExposureDisagrees,
            Some("radio"),
            "radio.v1/stream/air/frames_total"
        )]
    );
    assert_eq!(together.faces[0].deny, older.faces[0].deny);
    assert_eq!(together.downsampling, older.downsampling);
    // 2. The control, minor 1 alone: frames_total crosses for both owners,
    //    and radio-b's, `host` in the minor it runs, with it.
    assert!(newer.faces[0].findings.is_empty());
    for o in ["radio-a", "radio-b"] {
        let k = format!("zk2/lab/{o}/radio.v1/stream/air/frames_total");
        assert!(
            newer.downsampling[0].rules.iter().any(|r| r.key_expr == k),
            "{k}"
        );
    }

    let (g1, d1, l1) = two_minors(&together).await;
    let (g2, d2, _) = two_minors(&newer).await;
    // 1. Neither owner's frames_total crosses; dropped_total does, at 1 Hz;
    //    L receives every sample.
    assert_eq!(g1, [0, 0], "frames_total from neither owner");
    assert!(d1.iter().all(|n| (4..=6).contains(n)), "{d1:?}");
    assert!(l1.iter().all(|n| *n >= 80), "{l1:?}");
    // 2. Minor 1 alone lets both owners' cross (F-119).
    assert!(g2.iter().all(|n| (4..=6).contains(n)), "{g2:?}");
    assert!(d2.iter().all(|n| (4..=6).contains(n)), "{d2:?}");
}

/// `plan` with the subject `id` edited: a hand edit of the block N runs.
fn with_subject(plan: &AclPlan, id: &str, edit: impl Fn(&mut AclSubject)) -> AclPlan {
    let mut p = plan.clone();
    edit(
        p.subjects
            .iter_mut()
            .find(|s| s.id == id)
            .unwrap_or_else(|| panic!("a subject {id}")),
    );
    p
}

/// `plan` with the subject `id` listed by the policies `to`, and by no
/// other.
fn listed_in(plan: &AclPlan, id: &str, to: &[&str]) -> AclPlan {
    let mut p = plan.clone();
    for pol in &mut p.policies {
        pol.subjects.retain(|s| s != id);
        if to.contains(&pol.id.as_str()) {
            pol.subjects.push(id.to_owned());
        }
    }
    p
}

/// The face's own subject, as the generator writes it under `allow`
/// (§2.4).
fn face_subject() -> AclSubject {
    AclSubject {
        id: "face:radio".into(),
        cert_common_names: Vec::new(),
        usernames: Vec::new(),
        link_protocols: vec!["unixsock-stream".into()],
        runs: Vec::new(),
    }
}

/// How many of five puts a session with each of `users`' credentials over
/// N's TCP endpoint, the near side, makes on `lab/radio-a`'s
/// `air/dropped_total` reach L, the owner silent.
async fn near_forged(plan: &AclPlan, users: &[&str]) -> Vec<usize> {
    let sel = selectors();
    let n = near(plan).await;
    let o = owner(&n.tcp, "radio-a").await;
    let l = client(&n.tcp, "local").await;
    let lr = reader(&l, plan, Some(&sel)).await;
    o.settle(&[&lr.seen], &[]).await;
    let mut out = Vec::new();
    for user in users {
        let s = client(&n.tcp, user).await;
        out.push(forged(&s, &lr.seen).await);
    }
    out
}

/// What a session with `radio-a`'s credentials over N's TCP endpoint,
/// subscribed to `lab/radio-b`'s `air/dropped_total` alone, a read none of
/// `radio-a`'s grants names (core §11.1), receives of 20 samples
/// `lab/radio-b` publishes there; L receives all 20.
async fn near_read(plan: &AclPlan) -> usize {
    let key = "zk2/lab/radio-b/radio.v1/stream/air/dropped_total";
    let only = [key.to_owned()];
    let n = near(plan).await;
    let b = client(&n.tcp, "radio-b").await;
    let a = client(&n.tcp, "radio-a").await;
    let ar = reader(&a, plan, Some(&only)).await;
    let l = client(&n.tcp, "local").await;
    let lr = reader(&l, plan, Some(&only)).await;
    eventually("L hears radio-b", || async {
        b.put(key, "probe").await.unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;
        lr.seen.puts(key) > 0
    })
    .await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    ar.seen.clear();
    lr.seen.clear();
    for i in 0..20u64 {
        b.put(key, i.to_string()).await.unwrap();
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(lr.seen.puts(key), 20, "L receives every sample");
    ar.seen.puts(key)
}

/// §9 Who a subject binds (§2.4, §2.15).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s9_who_a_subject_binds() {
    let text = policy(&[]);
    let deny = plan(&text);
    let allow = plan_with(&text, &contracts(), AclPermission::Allow);
    // 1. F-120 (a): local's subject bound to ground and local, in local's
    //    policy. 2, control: the same, ground's subject narrowed to its
    //    face (§2.4's MAY under deny).
    let both = with_subject(&deny, "local", |s| {
        s.usernames = vec!["ground".into(), "local".into()];
        s.link_protocols.clear();
    });
    let both_apart = with_subject(&both, "ground", |s| {
        s.link_protocols = vec!["unixsock-stream".into()];
    });
    // 3. F-120 (c): under allow, ground narrowed to its face. 4: under
    //    allow, radio-b narrowed off tcp too. 5, control: the generator's
    //    allow block.
    let far_narrowed = with_subject(&allow, "ground", |s| {
        s.link_protocols = vec!["unixsock-stream".into()];
    });
    let near_narrowed = with_subject(&allow, "radio-b", |s| {
        s.link_protocols.retain(|p| p != "tcp");
    });
    // 7, checked only: under allow, ground with no subject at all, which a
    //    generator never writes (§2.4); its session over tcp matches no
    //    subject, as step 3's does.
    let mut far_unbound = allow.clone();
    far_unbound.subjects.retain(|s| s.id != "ground");
    for p in &mut far_unbound.policies {
        p.subjects.retain(|s| s != "ground");
    }

    let under_both = on_face(&both, &[("ground", true), ("local", true)]).await;
    let under_apart = on_face(&both_apart, &[("ground", true), ("local", true)]).await;
    let far_tcp = near_forged(&far_narrowed, &["ground"]).await;
    let near_tcp = near_forged(&near_narrowed, &["radio-b"]).await;
    let control = near_forged(&allow, &["ground", "radio-b"]).await;

    // 1. X matches the subject bound to both, and gets local's grants
    //    across the face. G keeps §1's share: zenoh splits a subject into
    //    one combination per value, and equal combinations are one subject,
    //    so ground's combination of it is ground's own subject, whose deny
    //    is evaluated first. Neither's puts reach L.
    assert_far(&under_both[0].0);
    assert_unguarded(&under_both[1].0);
    assert_eq!((under_both[0].1, under_both[1].1), (0, 0), "no forgery");
    // 2. With ground's subject narrowed, the two combinations differ: G
    //    matches both, any allow wins, and it gets local's share too.
    assert_unguarded(&under_apart[0].0);
    assert_unguarded(&under_apart[1].0);
    assert_eq!((under_apart[0].1, under_apart[1].1), (0, 0), "no forgery");
    // 3. ground over tcp matches no subject: allowed everything, its puts
    //    on radio-a's key among it. 4: radio-b over tcp, the same. 5: under
    //    the generator's block, neither's put reaches L.
    assert_eq!(far_tcp, [5], "ground over tcp, narrowed to its face");
    assert_eq!(near_tcp, [5], "radio-b over tcp, narrowed off it");
    assert_eq!(control, [0, 0], "the generator's block");

    // 6. An empty list is refused when the configuration loads, so no
    //    router runs one (zenoh-config's NEVec).
    let loads = |subject: &str| {
        zenoh::Config::from_json5(&format!(
            "{{ access_control: {{ enabled: true, default_permission: \"deny\", rules: [{{ id: \
             \"r\", permission: \"allow\", flows: [\"ingress\"], messages: [\"put\"], \
             key_exprs: [\"a\"] }}], subjects: [{subject}], policies: [{{ rules: [\"r\"], \
             subjects: [\"s\"] }}] }} }}"
        ))
        .is_ok()
    };
    assert!(
        loads("{ id: \"s\", usernames: [\"local\"] }"),
        "the control loads"
    );
    assert!(!loads(
        "{ id: \"s\", usernames: [\"local\"], link_protocols: [] }"
    ));
    assert!(!loads("{ id: \"s\", usernames: [] }"));

    // 7. A tool checks each block (§2.15).
    let found = |c: zenkey_fleet::report::FaceCheck| -> Vec<(link::Code, Option<String>, String)> {
        c.findings
            .into_iter()
            .map(|f| (f.code, f.face, f.at))
            .collect()
    };
    let radio = || Some("radio".to_owned());
    for b in [&both, &both_apart] {
        assert_eq!(
            found(check(b, &text, None)),
            [
                (link::Code::ZkNotDenied, radio(), "@zk".to_owned()),
                (link::Code::NearSubjectOnFace, radio(), "local".to_owned()),
            ]
        );
    }
    assert_eq!(
        found(check_against(&far_narrowed, &allow, &text, None)),
        [(link::Code::NarrowedTooFar, None, "ground".to_owned())]
    );
    assert_eq!(
        found(check_against(&near_narrowed, &allow, &text, None)),
        [(link::Code::NarrowedTooFar, None, "radio-b".to_owned())]
    );
    assert_eq!(
        found(check_against(&far_unbound, &allow, &text, None)),
        [
            (link::Code::NarrowedTooFar, None, "ground".to_owned()),
            (
                link::Code::FaceSubjectMisplaced,
                radio(),
                "face:radio".to_owned()
            ),
        ]
    );
}

/// §10 The face's own subject (§2.4, §2.15).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s10_the_faces_own_subject() {
    let text = policy(&[]);
    let deny = plan(&text);
    let allow = plan_with(&text, &contracts(), AclPermission::Allow);
    // 1. F-120 (b): under allow, the face's subject names tcp too; and
    //    under deny, a subject selected by both, in ground's policy.
    let beyond = with_subject(&allow, "face:radio", |s| {
        s.link_protocols.push("tcp".into());
    });
    let mut beyond_deny = deny.clone();
    let mut wide = face_subject();
    wide.link_protocols.push("tcp".into());
    beyond_deny.subjects.push(wide);
    let beyond_deny = listed_in(&beyond_deny, "face:radio", &["ground"]);
    // 3. Under deny, a subject selected by the face's link protocol alone,
    //    in local's policy. 4: under allow, the face's subject moved there.
    let mut stray = deny.clone();
    stray.subjects.push(face_subject());
    let stray = listed_in(&stray, "face:radio", &["local"]);
    let moved = listed_in(&allow, "face:radio", &["local"]);
    // 5. Under allow, the face's subject in no policy.
    let unlisted = listed_in(&allow, "face:radio", &[]);
    // 6. Under deny, the face's subject in a policy of its own, holding the
    //    plan's denies alone (§7's step 5, under deny).
    let mut split = deny.clone();
    split.subjects.push(face_subject());
    let ground = deny.policies.iter().find(|p| p.id == "ground").unwrap();
    split.policies.push(AclPolicy {
        id: "face:radio".into(),
        rules: ground
            .rules
            .iter()
            .filter(|r| r.starts_with("face:radio:"))
            .cloned()
            .collect(),
        subjects: vec!["face:radio".into()],
    });

    let read_beyond = near_read(&beyond).await;
    let read_beyond_deny = near_read(&beyond_deny).await;
    let read_control = near_read(&allow).await;
    let read_control_deny = near_read(&deny).await;
    let under_stray = on_face(&stray, &[("ground", true), ("local", true)]).await;
    let under_moved = on_face(&moved, &[("ground", true), ("local", true)]).await;
    let under_unlisted = on_face(&unlisted, &[("ground", true), ("local", true)]).await;
    let under_split = on_face(&split, &[("ground", true), ("local", false)]).await;

    // 1. radio-a over tcp matches the face's subject, and reads radio-b's
    //    stream with ground's grants: every sample, under either posture,
    //    where the generator's blocks (2) let it read none.
    assert_eq!(read_beyond, 20, "radio-a reads radio-b's stream, allow");
    assert_eq!(read_beyond_deny, 20, "radio-a reads radio-b's stream, deny");
    assert_eq!(
        (read_control, read_control_deny),
        (0, 0),
        "the generator's blocks"
    );
    // 3, 4. Every session over the face matches the stray subject, ground's
    //    among them, and gets local's grants there; any allow wins. Their
    //    puts reach L under neither: local may not write radio-a's keys.
    for (under, posture) in [(&under_stray, "deny"), (&under_moved, "allow")] {
        assert_unguarded(&under[0].0);
        assert_unguarded(&under[1].0);
        assert_eq!((under[0].1, under[1].1), (0, 0), "no forgery, {posture}");
    }
    // 5. A subject that no policy lists gets the default: under allow,
    //    everything, the puts on radio-a's key among it, for G as for X.
    assert_unguarded(&under_unlisted[0].0);
    assert_unguarded(&under_unlisted[1].0);
    assert_eq!((under_unlisted[0].1, under_unlisted[1].1), (5, 5));
    // 6. Under deny, a policy that only denies grants nothing: G keeps
    //    §1's share, X gets nothing, and neither's puts reach L.
    assert_far(&under_split[0].0);
    assert_eq!(
        under_split[1],
        (
            Far1 {
                dropped: 0,
                frames: 0,
                frames_total: 0,
                raw: 0,
                oper: 0,
                fault: 0,
                change: 0,
                get: false,
                call: false,
                tokens: 0,
                descriptor: 0,
            },
            0
        ),
        "X over the face: nothing at all"
    );
    assert_eq!(under_split[0].1, 0, "no forgery");

    // 7. A tool checks each block (§2.15).
    let found = |c: zenkey_fleet::report::FaceCheck| -> Vec<(link::Code, String)> {
        c.findings.into_iter().map(|f| (f.code, f.at)).collect()
    };
    let at = |code, at: &str| (code, at.to_owned());
    let misplaced = at(link::Code::FaceSubjectMisplaced, "face:radio");
    let zk = at(link::Code::ZkNotDenied, "@zk");
    assert_eq!(
        found(check_against(&beyond, &allow, &text, None)),
        [at(link::Code::FaceSubjectBeyondFace, "face:radio")]
    );
    assert_eq!(
        found(check(&beyond_deny, &text, None)),
        [at(link::Code::FaceSubjectBeyondFace, "face:radio")]
    );
    assert_eq!(
        found(check(&stray, &text, None)),
        [zk.clone(), misplaced.clone()]
    );
    for b in [&moved, &unlisted] {
        assert_eq!(
            found(check_against(b, &allow, &text, None)),
            [zk.clone(), misplaced.clone()]
        );
    }
    // Reported though harmless: §2.15 reads which policies list a subject,
    // not what their rules say.
    assert_eq!(found(check(&split, &text, None)), [misplaced]);
}

/// A subject a hand edit adds: its user names, CNs and link protocols.
fn subject(id: &str, usernames: &[&str], cns: &[&str], links: &[&str]) -> AclSubject {
    let v = |l: &[&str]| l.iter().map(|s| (*s).to_owned()).collect();
    AclSubject {
        id: id.into(),
        cert_common_names: v(cns),
        usernames: v(usernames),
        link_protocols: v(links),
        runs: Vec::new(),
    }
}

/// `plan` with `s` added, listed by the policies `to`.
fn adding(plan: &AclPlan, s: AclSubject, to: &[&str]) -> AclPlan {
    let mut p = plan.clone();
    let id = s.id.clone();
    p.subjects.push(s);
    listed_in(&p, &id, to)
}

/// What each session over N's TLS endpoint, as `local` presenting each of
/// `cns`, and one over its TCP endpoint with no certificate, makes of five
/// puts on `lab/radio-a`'s `air/dropped_total`: how many reach L.
async fn tls_forged(plan: &AclPlan, pki: &Pki, cns: &[&str]) -> Vec<usize> {
    let sel = selectors();
    let n = near_with(plan, Some(pki)).await;
    let o = owner(&n.tcp, "radio-a").await;
    let l = client(&n.tcp, "local").await;
    let lr = reader(&l, plan, Some(&sel)).await;
    o.settle(&[&lr.seen], &[]).await;
    let mut out = Vec::new();
    for cn in cns {
        let s = tls_client(&n, pki, "local", cn).await;
        out.push(forged(&s, &lr.seen).await);
    }
    let s = client(&n.tcp, "local").await;
    out.push(forged(&s, &lr.seen).await);
    out
}

/// How many of five puts a session over N's face with each of `users`'
/// credentials makes on `lab/radio-a`'s `air/dropped_total` reach L, the
/// owner silent.
async fn face_forged(plan: &AclPlan, users: &[&str]) -> Vec<usize> {
    let sel = selectors();
    let n = near(plan).await;
    let o = owner(&n.tcp, "radio-a").await;
    let l = client(&n.tcp, "local").await;
    let lr = reader(&l, plan, Some(&sel)).await;
    o.settle(&[&lr.seen], &[]).await;
    let mut out = Vec::new();
    for user in users {
        let s = client(&n.face, user).await;
        out.push(forged(&s, &lr.seen).await);
    }
    out
}

/// §11 A subject naming both kinds (§2.4, §2.15).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s11_a_subject_naming_both_kinds() {
    let pki = Pki::mint(&["local", "other"]);
    let text = policy(&[]);
    let deny = plan(&text);
    let allow = plan_with(&text, &contracts(), AclPermission::Allow);
    let near8 = [
        "tcp", "udp", "tls", "quic", "serial", "unixpipe", "vsock", "ws",
    ];
    // 1. F-121 (i): under allow, local narrowed off tcp too, and a subject
    //    naming ground as its user name and local as its CN, in ground's
    //    policy. 2. F-121 (ii): the same with a subject naming local as a
    //    CN, off the face, in local's policy. 3, control: local narrowed off
    //    tcp alone, and the generator's allow block.
    let off_tcp = with_subject(&allow, "local", |s| {
        s.link_protocols.retain(|p| p != "tcp");
    });
    let beside = adding(
        &off_tcp,
        subject("ground-local", &["ground"], &["local"], &[]),
        &["ground"],
    );
    let as_cn = adding(
        &off_tcp,
        subject("local-cn", &[], &["local"], &near8),
        &["local"],
    );
    // 4. Under allow, local's subject naming local as its user name and as
    //    its CN, as a generator given both writes it.
    let both_kinds = with_subject(&allow, "local", |s| {
        s.cert_common_names = vec!["local".into()];
    });
    // 5. Under deny, a subject naming ground as its user name and `other`
    //    as its CN, in other's policy, and a face subject in ground's policy
    //    and other's: 0.4 read other's policy as one of the far principal's.
    //    6: other = local. 7: under allow, other = radio-a. 8: as 5, with
    //    radio-a's policy holding the face's zk rule too.
    let stray = |p: &AclPlan, other: &str| {
        let mut b = adding(
            p,
            subject(&format!("ground-{other}"), &["ground"], &[other], &[]),
            &[other],
        );
        if !b.subjects.iter().any(|s| s.id == "face:radio") {
            b.subjects.push(face_subject());
        }
        listed_in(&b, "face:radio", &["ground", other])
    };
    let via_radio = stray(&deny, "radio-a");
    let via_local = stray(&deny, "local");
    let via_radio_allow = stray(&allow, "radio-a");
    let mut via_radio_zk = via_radio.clone();
    via_radio_zk
        .policies
        .iter_mut()
        .find(|p| p.id == "radio-a")
        .unwrap()
        .rules
        .push("face:radio:zk".into());

    let local_tcp = [
        near_forged(&beside, &["local"]).await,
        near_forged(&as_cn, &["local"]).await,
        near_forged(&off_tcp, &["local"]).await,
        near_forged(&allow, &["local"]).await,
    ];
    let tls = tls_forged(&both_kinds, &pki, &["local", "other"]).await;
    let tls_control = tls_forged(&allow, &pki, &["local", "other"]).await;
    let under_radio = on_face(&via_radio, &[("ground", true), ("local", true)]).await;
    let under_local = on_face(&via_local, &[("ground", true), ("local", true)]).await;
    let under_radio_allow = on_face(&via_radio_allow, &[("ground", true), ("local", true)]).await;
    let zk_forged = face_forged(&via_radio_zk, &["ground", "local"]).await;

    // 1–3. local over tcp, presenting its user name alone, matches no
    //    subject in (i), (ii) and the control: all five of its puts reach L.
    //    Under the generator's block, none does.
    assert_eq!(
        local_tcp,
        [[5], [5], [5], [0]],
        "(i), (ii), control, generator"
    );
    // 4. zenoh matches a subject naming both kinds only for a session
    //    presenting both: over TLS with the CN local, local's denies hold;
    //    with the CN other, or over tcp with no certificate, the session
    //    matches no subject. Under the generator's block, every one matches
    //    local's subject, bound by its user name alone.
    assert_eq!(tls, [0, 5, 5], "the CN local, the CN other, no certificate");
    assert_eq!(tls_control, [0, 0, 0], "the generator's block");
    // 5. Every session over the face matches the face subject, whose rules
    //    are ground's and radio-a's together, deny first: ground's face
    //    denies hold, and radio-a's Own lets each write radio-a's key.
    assert_far(&under_radio[0].0);
    assert_far(&under_radio[1].0);
    assert_eq!(
        (under_radio[0].1, under_radio[1].1),
        (5, 5),
        "radio-a's Own"
    );
    // 6. local's grants are ground's here, under ground's face denies:
    //    nothing more crosses.
    assert_far(&under_local[0].0);
    assert_far(&under_local[1].0);
    assert_eq!((under_local[0].1, under_local[1].1), (0, 0), "no forgery");
    // 7. Under allow every rule is a deny, and a subject two policies list
    //    holds both's: nothing more crosses.
    assert_far(&under_radio_allow[0].0);
    assert_far(&under_radio_allow[1].0);
    assert_eq!(
        (under_radio_allow[0].1, under_radio_allow[1].1),
        (0, 0),
        "no forgery under allow"
    );
    // 8. With @zk denied in radio-a's policy too, the writes still cross.
    assert_eq!(zk_forged, [5, 5], "radio-a's Own, @zk denied");

    // 9. A tool checks each block (§2.15, 0.5). 0.4 reported nothing of
    //    (i), (ii), step 4 and step 8, and only zk_not_denied of steps 5 to
    //    7: the stray subject's policy holds no @zk deny.
    let found = |c: zenkey_fleet::report::FaceCheck| -> Vec<(link::Code, Option<String>, String)> {
        c.findings
            .into_iter()
            .map(|f| (f.code, f.face, f.at))
            .collect()
    };
    let at = |code, face: bool, at: &str| (code, face.then(|| "radio".to_owned()), at.to_owned());
    let narrowed = |name: &str| at(link::Code::NarrowedTooFar, false, name);
    let near = |id: &str| at(link::Code::NearSubjectOnFace, true, id);
    let zk = at(link::Code::ZkNotDenied, true, "@zk");
    let misplaced = at(link::Code::FaceSubjectMisplaced, true, "face:radio");
    assert_eq!(
        found(check_against(&beside, &allow, &text, None)),
        [narrowed("local"), near("ground-local")]
    );
    for b in [&as_cn, &off_tcp, &both_kinds] {
        assert_eq!(
            found(check_against(b, &allow, &text, None)),
            [narrowed("local")]
        );
    }
    assert_eq!(
        found(check(&via_radio, &text, None)),
        [zk.clone(), misplaced.clone(), near("ground-radio-a")]
    );
    assert_eq!(
        found(check(&via_local, &text, None)),
        [zk.clone(), misplaced.clone(), near("ground-local")]
    );
    // Reported though nothing more crosses (steps 6, 7): §2.15 reads which
    // policies list a subject, not their rules; and under allow radio-a, a
    // CN the stray subject binds, is answered by no subject naming CNs.
    assert_eq!(
        found(check_against(&via_radio_allow, &allow, &text, None)),
        [
            narrowed("radio-a"),
            zk,
            misplaced.clone(),
            near("ground-radio-a")
        ]
    );
    assert_eq!(
        found(check(&via_radio_zk, &text, None)),
        [misplaced, near("ground-radio-a")]
    );
}

/// What a session that gets nothing across the face sees: no push, no
/// token, no descriptor, no reply.
const NOTHING: Far1 = Far1 {
    dropped: 0,
    frames: 0,
    frames_total: 0,
    raw: 0,
    oper: 0,
    fault: 0,
    change: 0,
    get: false,
    call: false,
    tokens: 0,
    descriptor: 0,
};

/// The text `acl_plan_json5` wrote for `plan`, each edit applied.
fn edited(plan: &AclPlan, edits: &[(&str, &str)]) -> String {
    let mut text = acl_plan_json5(plan);
    for (from, to) in edits {
        assert!(text.contains(from), "{from:?} in the block");
        text = text.replace(from, to);
    }
    text
}

/// `block` without its lines that start with `prefix`.
fn without_line(block: &str, prefix: &str) -> String {
    let kept: String = block
        .lines()
        .filter(|l| !l.starts_with(prefix))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(kept.lines().count(), block.lines().count(), "{prefix:?}");
    kept
}

/// `block` with `flows` taken out of each rule whose id `strip` accepts.
fn without_flows(block: &str, strip: impl Fn(&str) -> bool) -> String {
    block
        .lines()
        .map(|line| {
            let id = line
                .trim_start()
                .strip_prefix("{ id: \"")
                .and_then(|r| r.split('"').next());
            match (id, line.find(", flows: [")) {
                (Some(id), Some(at)) if strip(id) => {
                    let end = at + line[at..].find(']').expect("a flows list") + 1;
                    format!("{}{}\n", &line[..at], &line[end..])
                }
                _ => format!("{line}\n"),
            }
        })
        .collect()
}

/// How many of five puts a session over N's face as `user` makes on each
/// of `lab/radio-a`'s resources `rels` reach L, N running `block`, the
/// owner silent.
async fn face_forged_text(block: &str, user: &str, rels: &[&str]) -> Vec<usize> {
    let n = near_text(block, None).await;
    let o = owner(&n.tcp, "radio-a").await;
    let l = client(&n.tcp, "local").await;
    let lr = subscribed(&l, selectors()).await;
    o.settle(&[&lr.seen], &[]).await;
    let s = client(&n.face, user).await;
    let mut out = Vec::new();
    for rel in rels {
        out.push(forged_on(&s, &lr.seen, rel).await);
    }
    out
}

/// §12 What a block omits (§2.15).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s12_what_a_block_omits() {
    let text = policy(&[]);
    let deny = plan(&text);
    let block = acl_plan_json5(&deny);
    // 1. F-124: the generator's deny block with `enabled: false`; 2. with
    //    `enabled` absent; 3. with `default_permission` absent; 4. with
    //    `flows` taken out of the console's Consume egress rule, which
    //    ground's and local's policies list, and out of every face deny.
    let disabled = edited(&deny, &[("  enabled: true,\n", "  enabled: false,\n")]);
    let absent = edited(&deny, &[("  enabled: true,\n", "")]);
    let no_default = without_line(&block, "  default_permission:");
    let flowless = without_flows(&block, |id| {
        id == "consume-out:tool.console" || id.starts_with("face:radio:")
    });
    assert_eq!(
        flowless.matches("flows:").count() + 1 + deny.faces[0].deny.len(),
        block.matches("flows:").count(),
        "{flowless}"
    );

    let under_disabled = on_face_text(&disabled, &[("ground", true), ("local", true)]).await;
    let under_absent = on_face_text(&absent, &[("ground", true), ("local", true)]).await;
    let under_default = on_face_text(&no_default, &[("ground", true), ("local", false)]).await;
    let under_flowless = on_face_text(&flowless, &[("ground", true)]).await;
    let keys = ["stream/air/dropped_total", "stream/air/frames_total"];
    let flowless_puts = face_forged_text(&flowless, "ground", &keys).await;
    let generator_puts = face_forged_text(&block, "ground", &keys).await;

    // 1, 2. Access control off: no rule is enforced. G and X each get
    //    everything, the owner's descriptor among it, and write radio-a's
    //    keys; the face's downsampling, a block of its own, still applies.
    for (under, what) in [
        (&under_disabled, "enabled false"),
        (&under_absent, "enabled absent"),
    ] {
        for (x, puts) in under.iter() {
            assert_unguarded(x);
            assert_eq!(x.descriptor, 1, "{what}: {x:?}");
            assert_eq!(*puts, 5, "{what}: every put reaches L");
        }
    }
    // 3. No default_permission is deny: G gets §1's share, X matches no
    //    subject and gets nothing, and neither's puts reach L.
    assert_far(&under_default[0].0);
    assert_eq!(under_default[0].1, 0, "no forgery");
    assert_eq!(under_default[1], (NOTHING, 0), "X: deny by default");
    // 4. A rule with no flows holds on both: G still receives §1's share
    //    through the Consume rule (egress) and nothing the face denies
    //    (egress); its puts on dropped_total now reach L through the same
    //    Consume rule (ingress), and none on frames_total, which the face's
    //    deny holds (ingress). Under the generator's block, neither.
    assert_far(&under_flowless[0].0);
    assert_eq!(under_flowless[0].1, 5, "the Consume rule allows ingress");
    assert_eq!(flowless_puts, [5, 0], "dropped_total, frames_total");
    assert_eq!(generator_puts, [0, 0], "the generator's block");

    // 5. A tool checks each block (§2.15), reading what each omits as
    //    zenoh's loader does.
    for b in [&disabled, &absent] {
        let c = check_text(b, &deny, &text, None);
        assert_eq!(
            c.findings,
            [link::Finding::new(
                link::Code::BlockDisabled,
                Some("radio"),
                "enabled"
            )]
        );
        let kinds: Vec<AclFindingKind> = c.comparison.findings.iter().map(|f| f.kind).collect();
        assert_eq!(kinds, [AclFindingKind::Disabled]);
    }
    let c = check_text(&no_default, &deny, &text, None);
    assert!(c.findings.is_empty(), "{:?}", c.findings);
    assert!(
        c.comparison.findings.is_empty(),
        "{:?}",
        c.comparison.findings
    );
    let c = check_text(&flowless, &deny, &text, None);
    assert!(c.findings.is_empty(), "{:?}", c.findings);
    let differs: Vec<(AclFindingKind, &str)> = c
        .comparison
        .findings
        .iter()
        .map(|f| (f.kind, f.id.as_str()))
        .collect();
    assert_eq!(
        differs,
        [(AclFindingKind::RuleDiffers, "consume-out:tool.console")]
    );
}

/// The scenarios' face policy with a second face, `sat`, over `tls`,
/// exposing none, whose far principal is `far` (§13).
fn with_sat(far: &str) -> String {
    format!(
        "{}\n[face.sat]\nfar          = \"{far}\"\nattach       = \"client\"\n\
         select       = {{ link_protocols = [\"tls\"] }}\nclass        = \"constrained\"\n\
         expose       = \"none\"\nmax_outage_s = 6\nbatch_bytes  = 1000\n\
         link_bps     = 1000000\n",
        policy(&[])
    )
}

/// §13 Two faces, one far principal (§2.4).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s13_two_faces_one_far_principal() {
    let one_text = with_sat("ground");
    let apart_text = with_sat("ground-router");
    let one = plan(&one_text);
    let apart = plan(&apart_text);
    // 1. Each face's plan is its own: radio's is §1's, and sat's denies
    //    every push wholesale. ground's policy carries both, and the plan
    //    carries the linter's warning, refusing nothing.
    let alone = plan(&policy(&[]));
    assert_eq!(one.faces[0].name, "radio");
    assert_eq!(one.faces[0].deny, alone.faces[0].deny);
    assert_eq!(one.faces[1].name, "sat");
    assert!(
        one.faces[1]
            .deny
            .iter()
            .any(|d| d.id == "stream" && d.key_exprs == ["zk2/*/*/*/stream/**"]),
        "{:?}",
        one.faces[1].deny
    );
    let ground = one.policies.iter().find(|p| p.id == "ground").unwrap();
    for f in &one.faces {
        for d in &f.deny {
            let id = format!("face:{}:{}", f.name, d.id);
            assert!(ground.rules.contains(&id), "{id}");
        }
    }
    let warned = |p: &AclPlan| {
        p.warnings
            .iter()
            .filter(|w| w.text.starts_with("far_of_two_faces at "))
            .count()
    };
    assert_eq!((warned(&one), warned(&apart)), (1, 0));
    // 2, control: sat's far principal is ground-router, whose policy then
    //    carries sat's denies, and ground's radio's alone.
    let ground = apart.policies.iter().find(|p| p.id == "ground").unwrap();
    assert!(!ground.rules.iter().any(|r| r.starts_with("face:sat:")));

    // G is not waited for under the union: it hears no `oper`. Its GET,
    // answered, shows its session stands.
    let under_one = on_face(&one, &[("ground", false)]).await;
    let under_apart = on_face(&apart, &[("ground", true)]).await;

    // 1. Over the radio face, G carries sat's wholesale denies too: no
    //    push at all, where §1's G receives each crossing resource. Its
    //    GET and call are answered, by grant (§2.9). Fails closed.
    assert_eq!(
        under_one[0],
        (
            Far1 {
                get: true,
                call: true,
                ..NOTHING
            },
            0
        ),
        "the union of both plans' denies"
    );
    // 2. With a far principal per face, G receives §1's share.
    assert_far(&under_apart[0].0);
    assert_eq!(under_apart[0].1, 0, "no forgery");

    // 3. A tool checks each block (§2.15): no finding, since the checks
    //    read no plan, and each block is its plan whole.
    for (b, t) in [(&one, &one_text), (&apart, &apart_text)] {
        let c = check(b, t, None);
        assert!(c.findings.is_empty(), "{:?}", c.findings);
        assert!(
            c.comparison.findings.is_empty(),
            "{:?}",
            c.comparison.findings
        );
    }
}

// ── link.v2's scenarios (`spec/profiles/link/scenarios-v2.md`; #988, L2) ──

/// link.v2's scenarios' face policy: the radio's, with a 2 s lease and 4
/// keep-alives, a keep-alive every 0.5 s, on stock zenoh 1.10.2 (link.v2
/// 0.26, F-609; 1.10.1's protocols and timings, so it reads the same).
const V2_POLICY: &str = r#"profile  = "link.v2"
system   = "lab"
services = ["radio-a"]
binding  = "zenoh-1.10.2"

[transport]
lease_ms             = 2000
keep_alive           = 4
wait_before_close_ms = 2000
sequence             = "16bit"
batch_bytes          = 1000

[face.radio]
far              = "ground"
attach           = "client"
select           = { link_protocols = ["unixsock-stream"] }
class            = "constrained"
expose           = "link"
interval_s       = 1
max_outage_s     = 6
link_bps         = 1000000
loss_ppm         = 0
arq              = true
reply_timeout_ms = 1000
"#;

/// zenoh 1.10.1's `KeepAlive`, a transport message with no field, which a
/// stream link frames as a batch of one byte after its 2-byte length.
const KEEP_ALIVE: u8 = 0x04;

/// What R saw: each direction's keep-alives (0, F to N; 1, N to F) and
/// when each end closed its socket.
#[derive(Default)]
struct RelayLog {
    keep_alives: [Vec<Instant>; 2],
    closed: [Option<Instant>; 2],
}

impl RelayLog {
    fn keep_alives(&self, dir: usize, from: Instant, to: Instant) -> usize {
        self.keep_alives[dir]
            .iter()
            .filter(|t| **t >= from && **t < to)
            .count()
    }
}

/// R: a relay between F and N's face, over unix sockets. It forwards both
/// directions, counts each one's keep-alives, and, while `hold` is set,
/// holds what it reads and delivers it when the hold ends. It reads both
/// sockets throughout, so it sees an end close at once, and passes no
/// close on: each end's is its own. One connection.
struct Relay {
    path: PathBuf,
    hold: Arc<std::sync::atomic::AtomicBool>,
    log: Arc<Mutex<RelayLog>>,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Relay {
    fn drop(&mut self) {
        self.task.abort();
        let _ = std::fs::remove_file(&self.path);
    }
}

async fn relay(to: PathBuf) -> Relay {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let path = scratch("relay.sock");
    let listener = tokio::net::UnixListener::bind(&path).unwrap();
    let hold = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let log = Arc::new(Mutex::new(RelayLog::default()));
    let (h, l) = (hold.clone(), log.clone());
    let task = tokio::spawn(async move {
        let (far, _) = listener.accept().await.unwrap();
        drop(listener);
        let near = tokio::net::UnixStream::connect(&to).await.unwrap();
        let (far_r, far_w) = far.into_split();
        let (near_r, near_w) = near.into_split();
        let pump = |dir: usize,
                    mut src: tokio::net::unix::OwnedReadHalf,
                    mut dst: tokio::net::unix::OwnedWriteHalf| {
            let (hold, log) = (h.clone(), l.clone());
            async move {
                let mut buf = vec![0u8; 65_536];
                let mut frames: Vec<u8> = Vec::new();
                let mut held: Vec<u8> = Vec::new();
                let mut tick = tokio::time::interval(Duration::from_millis(20));
                loop {
                    tokio::select! {
                        n = src.read(&mut buf) => {
                            let n = n.unwrap_or(0);
                            if n == 0 {
                                log.lock().unwrap().closed[dir] = Some(Instant::now());
                                // Hold the other end's socket open: its
                                // close must be its own lease's, never
                                // this one's passed on.
                                let _dst = dst;
                                std::future::pending::<()>().await;
                                return;
                            }
                            let now = Instant::now();
                            frames.extend_from_slice(&buf[..n]);
                            while frames.len() >= 2 {
                                let len = usize::from(u16::from_le_bytes([frames[0], frames[1]]));
                                if frames.len() < 2 + len {
                                    break;
                                }
                                if len == 1 && frames[2] == KEEP_ALIVE {
                                    log.lock().unwrap().keep_alives[dir].push(now);
                                }
                                frames.drain(..2 + len);
                            }
                            held.extend_from_slice(&buf[..n]);
                        }
                        _ = tick.tick() => {}
                    }
                    if !hold.load(Ordering::Relaxed) && !held.is_empty() {
                        // An end that closed is a write that fails: R
                        // goes on reading the other.
                        let _ = dst.write_all(&held).await;
                        held.clear();
                    }
                }
            }
        };
        tokio::join!(pump(0, far_r, near_w), pump(1, near_r, far_w));
    });
    Relay {
        path,
        hold,
        log,
        task,
    }
}

/// A router's or a session's configuration: `block`, the generator's
/// fragment, with the keys only a running process needs inserted.
fn config_of(block: &str, keys: &[(&str, String)]) -> zenoh::Config {
    let mut c = zenoh::Config::from_json5(&format!("{{\n{block}}}"))
        .unwrap_or_else(|e| panic!("zenoh refuses the block: {e}\n{block}"));
    for (k, v) in [
        ("scouting/multicast/enabled", "false".to_owned()),
        ("scouting/gossip/enabled", "false".to_owned()),
    ]
    .iter()
    .chain(keys)
    {
        c.insert_json5(k, v)
            .unwrap_or_else(|e| panic!("{k} = {v}: {e}"));
    }
    c
}

/// The transport keys a configuration runs, by zenoh's key, as its own
/// loader reads them back.
fn runs(c: &zenoh::Config) -> BTreeMap<&'static str, serde_json::Value> {
    link::TransportKey::ALL
        .into_iter()
        .map(|k| {
            (
                k.path(),
                serde_json::from_str(&c.get_json(k.path()).unwrap()).unwrap(),
            )
        })
        .collect()
}

/// link.v2 scenarios §1: N runs the generator's block and F the far end's,
/// over R; the tool checks both; an idle link's keep-alives are §2.16's
/// figure; a silence below the lease keeps the transport, and one above
/// it closes it a lease after the last thing each end received (link.v2
/// §2.16, §2.18, §2.19).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn v2_s1_the_router_runs_the_block() {
    let plan = plan(V2_POLICY);
    let t = plan.transport.expect("a link.v2 policy's transport");
    let block = acl_plan_json5(&plan);
    let far_block = acl_far_json5(&plan).expect("the far end's block");

    // 1. N runs the block, F the far end's, through R.
    let dict = scratch("v2-near.txt");
    std::fs::write(&dict, "router:router-pw\nground:ground-pw\n").unwrap();
    let sock = scratch("v2-face.sock");
    let n_config = config_of(
        &block,
        &[
            ("mode", "\"router\"".to_owned()),
            (
                "listen/endpoints",
                format!(
                    "[\"{}\", \"unixsock-stream/{}\"]",
                    util::ANY_PORT,
                    sock.display()
                ),
            ),
            (
                "transport/auth/usrpwd",
                format!(
                    "{{ user: \"router\", password: \"router-pw\", dictionary_file: {:?} }}",
                    dict.display().to_string()
                ),
            ),
        ],
    );
    let want: BTreeMap<&str, serde_json::Value> = link::TransportKey::ALL
        .into_iter()
        .map(|k| (k.path(), t.value(k)))
        .collect();
    assert_eq!(runs(&n_config), want, "N runs the policy's eight keys");
    let _n = zenoh::open(n_config).await.expect("N runs the block");
    let r = relay(sock.clone()).await;
    let f_config = config_of(
        &far_block,
        &[
            ("mode", "\"client\"".to_owned()),
            (
                "connect/endpoints",
                format!("[\"unixsock-stream/{}\"]", r.path.display()),
            ),
            (
                "transport/auth/usrpwd",
                "{ user: \"ground\", password: \"ground-pw\" }".to_owned(),
            ),
        ],
    );
    assert_eq!(runs(&f_config), want, "F runs the policy's eight keys");
    let _f = zenoh::open(f_config)
        .await
        .expect("F attaches to N over the face");

    // 2. The tool checks N's configuration, F's as the far end's: no
    //    finding (§2.19).
    let config = RouterConfig::from_json5(&format!("{{\n{block}}}")).unwrap();
    let peer = link::StatedTransport::read(
        &RouterConfig::stated_tree(
            &format!("{{\n{far_block}}}"),
            zenkey_fleet::ConfigDialect::Json5,
        )
        .unwrap(),
    );
    let parsed = link::parse(V2_POLICY);
    let policy = parsed.policy.as_ref().unwrap();
    let c = check_face(
        &plan,
        policy,
        &config,
        &FaceAsk {
            peer: Some(&peer),
            ..FaceAsk::default()
        },
        "N.json5",
    );
    assert!(c.findings.is_empty(), "{:?}", c.findings);
    assert!(
        c.comparison.findings.is_empty(),
        "{:?}",
        c.comparison.findings
    );

    // 3. Two leases of nothing: 4 s × 4 / 2 s keep-alives each way, the
    //    idle bill of §2.16.
    tokio::time::sleep(Duration::from_secs(1)).await;
    let from = Instant::now();
    tokio::time::sleep(Duration::from_secs(4)).await;
    let to = Instant::now();
    {
        let log = r.log.lock().unwrap();
        for dir in 0..2 {
            let n = log.keep_alives(dir, from, to);
            assert!((7..=9).contains(&n), "direction {dir}: {n} keep-alives");
        }
        assert_eq!(log.closed, [None, None]);
    }
    let per_day = 2 * 86_400 * t.keep_alive / (t.lease_ms / 1_000);
    assert_eq!(per_day, 345_600, "§2.16's figure for this policy");

    // 4. A silence of half the lease: the transport stays, and carries
    //    keep-alives again.
    r.hold.store(true, Ordering::Relaxed);
    tokio::time::sleep(Duration::from_secs(1)).await;
    r.hold.store(false, Ordering::Relaxed);
    let after = Instant::now();
    tokio::time::sleep(Duration::from_secs(1)).await;
    {
        let log = r.log.lock().unwrap();
        assert_eq!(log.closed, [None, None], "a silence below the lease");
        for dir in 0..2 {
            assert!(
                log.keep_alives(dir, after, Instant::now()) >= 1,
                "direction {dir}: keep-alives after the silence"
            );
        }
    }

    // 5. A silence of twice the lease: each end closes a lease after the
    //    last thing it received, at most one keep-alive interval before
    //    the silence began.
    let began = Instant::now();
    r.hold.store(true, Ordering::Relaxed);
    eventually("both ends close the transport", || {
        let done = r.log.lock().unwrap().closed.iter().all(Option::is_some);
        async move { done }
    })
    .await;
    let closed = r.log.lock().unwrap().closed;
    for (dir, at) in closed.iter().enumerate() {
        let after = at.unwrap() - began;
        assert!(
            after >= Duration::from_millis(1_400) && after <= Duration::from_millis(2_800),
            "direction {dir}: closed {after:?} into the silence"
        );
    }
    r.hold.store(false, Ordering::Relaxed);

    // 6. Control: `wait_before_close` edited to half the lease.
    let edited = block.replace(
        &format!("wait_before_close: {} ", t.wait_before_close_ms * 1_000),
        "wait_before_close: 1000000 ",
    );
    assert_ne!(edited, block);
    let config = RouterConfig::from_json5(&format!("{{\n{edited}}}")).unwrap();
    let c = check_face(&plan, policy, &config, &FaceAsk::default(), "N.json5");
    let codes: Vec<(&str, &str)> = c
        .findings
        .iter()
        .map(|f| (f.code.as_str(), f.at.as_str()))
        .collect();
    assert_eq!(
        codes,
        [
            ("transport_differs", "transport.wait_before_close_ms"),
            ("wait_under_lease", "transport.wait_before_close_ms"),
        ]
    );
    let _ = std::fs::remove_file(&dict);
    let _ = std::fs::remove_file(&sock);
}

/// N for link.v2 scenarios §3: `block` with its listeners, as a router, the
/// owner `radio-a` and F's `ground` in its dictionary.
async fn stamping_near(block: &str, name: &str) -> (zenoh::Session, String, PathBuf, PathBuf) {
    let dict = scratch(&format!("{name}.txt"));
    std::fs::write(
        &dict,
        "router:router-pw\nground:ground-pw\nradio-a:radio-a-pw\n",
    )
    .unwrap();
    let sock = scratch(&format!("{name}.sock"));
    let config = config_of(
        block,
        &[
            ("mode", "\"router\"".to_owned()),
            (
                "listen/endpoints",
                format!(
                    "[\"{}\", \"unixsock-stream/{}\"]",
                    util::ANY_PORT,
                    sock.display()
                ),
            ),
            (
                "transport/auth/usrpwd",
                format!(
                    "{{ user: \"router\", password: \"router-pw\", dictionary_file: {:?} }}",
                    dict.display().to_string()
                ),
            ),
        ],
    );
    let n = zenoh::open(config).await.expect("N runs the block");
    let tcp = util::bound(&n).await;
    (n, tcp, sock, dict)
}

/// Steps 2 and 3 of link.v2 scenarios §3 against N running `block`: the
/// timestamp F's occurrence of `fault` carries, N's zid, and the tool's
/// findings. An event, not `oper`: `oper` is on core §4.3's table (radio.v1
/// uses freshness.v1 and `oper` has a TTL), so its owner stamps it, and only
/// an unstamped put shows what N adds (link.v2 0.16, F-524).
async fn stamped_across(
    block: &str,
    name: &str,
) -> (
    Option<zenoh::time::Timestamp>,
    String,
    Vec<(String, String)>,
) {
    let (n, tcp, sock, dict) = stamping_near(block, name).await;
    let f = client(&format!("unixsock-stream/{}", sock.display()), "ground").await;
    let (tx, rx) = std::sync::mpsc::channel();
    let _sub = f
        .declare_subscriber("zk2/lab/radio-a/radio.v1/events/fault/*")
        .callback(move |s: zenoh::sample::Sample| {
            let _ = tx.send(s.timestamp().cloned());
        })
        .await
        .unwrap();
    let o = owner(&tcp, "radio-a").await;
    let owner_ref = &o;
    let mut stamp = None;
    let mut n_put = 0u64;
    eventually(
        "F receives an occurrence of the owner's fault across the face",
        || {
            if let Ok(t) = rx.try_recv() {
                stamp = Some(t);
            }
            let done = stamp.is_some();
            let o = owner_ref;
            n_put += 1;
            let key = format!("events/fault/{}", occurrence(n_put));
            async move {
                if !done {
                    o.put(&key, "fault").await;
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                done
            }
        },
    )
    .await;
    let zid = n.zid().to_string();
    let plan = plan(V2_POLICY);
    let parsed = link::parse(V2_POLICY);
    let config = RouterConfig::from_json5(&format!("{{\n{block}}}")).unwrap();
    let c = check_face(
        &plan,
        parsed.policy.as_ref().unwrap(),
        &config,
        &FaceAsk::default(),
        "N.json5",
    );
    let findings = c
        .findings
        .iter()
        .map(|f| (f.code.as_str().to_owned(), f.at.clone()))
        .collect();
    drop((o, f, n));
    let _ = std::fs::remove_file(&dict);
    let _ = std::fs::remove_file(&sock);
    (stamp.flatten(), zid, findings)
}

/// link.v2 scenarios §3: a router run from the generator's block stamps no
/// put it routes onto the face, and the tool finds nothing; the same block
/// with its `timestamping` removed stamps each with N's own timestamp, and
/// the tool reports `face_timestamping` (link.v2 §2.18, §2.19; core §8.2).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn v2_s3_the_near_router_stamps_nothing() {
    let block = acl_plan_json5(&plan(V2_POLICY));
    // 1. N's block states timestamping off for a router and a peer.
    let tree = RouterConfig::stated_tree(
        &format!("{{\n{block}}}"),
        zenkey_fleet::ConfigDialect::Json5,
    )
    .unwrap();
    assert_eq!(
        tree["timestamping"],
        serde_json::json!({"enabled": {"router": false, "peer": false}}),
        "{block}"
    );
    // 2, 3. No timestamp onto the face, and no finding.
    let (stamp, _, findings) = stamped_across(&block, "v2-s3-n").await;
    assert_eq!(stamp, None, "a put across the face carries no timestamp");
    assert!(findings.is_empty(), "{findings:?}");
    // 4. Control: the block without its timestamping: the key removed from
    // its parsed tree, and every other key written back (the block's
    // comments, which state nothing, with none).
    let mut rest = tree;
    let keys = rest.as_object_mut().expect("the block is an object");
    assert!(keys.remove("timestamping").is_some());
    let unstamped: String = keys
        .iter()
        .map(|(k, v)| format!("{}: {v},\n", serde_json::Value::from(k.as_str())))
        .collect();
    let (stamp, zid, findings) = stamped_across(&unstamped, "v2-s3-control").await;
    let stamp = stamp.expect("a default router stamps what it routes");
    assert_eq!(stamp.get_id().to_string(), zid, "N's own timestamp");
    assert_eq!(
        findings,
        [("face_timestamping".to_owned(), "timestamping".to_owned())]
    );
}

/// link.v2 scenarios §4's face: the scenarios' policy on a `south-region`
/// face, region `ground`, whose far principal `ground-router` is a user name
/// of the enrollment.
fn v2_south_policy() -> String {
    let p = V2_POLICY.replace(
        "far              = \"ground\"\nattach           = \"client\"\n",
        "far              = \"ground-router\"\nattach           = \"south-region\"\nregion           = \"ground\"\n",
    );
    assert_ne!(p, V2_POLICY);
    p
}

/// N for link.v2 scenarios §4: a router running `block`, listening on the
/// near side and on the face, presenting `router`, its dictionary every
/// user of [`USERS`]; connecting to `connect` too when given.
async fn v2_near(
    block: &str,
    name: &str,
    connect: Option<&str>,
) -> (Near, zenoh::session::ZenohId) {
    let dict = scratch(&format!("{name}.txt"));
    std::fs::write(
        &dict,
        USERS
            .iter()
            .map(|u| format!("{u}:{u}-pw\n"))
            .collect::<String>(),
    )
    .unwrap();
    let sock = scratch(&format!("{name}.sock"));
    let face = format!("unixsock-stream/{}", sock.display());
    let mut keys = vec![
        ("mode", "\"router\"".to_owned()),
        (
            "listen/endpoints",
            format!("[\"{}\", \"{face}\"]", util::ANY_PORT),
        ),
        (
            "transport/auth/usrpwd",
            format!(
                "{{ user: \"router\", password: \"router-pw\", dictionary_file: {:?} }}",
                dict.display().to_string()
            ),
        ),
    ];
    if let Some(c) = connect {
        keys.push(("connect/endpoints", format!("[\"{c}\"]")));
    }
    let router = zenoh::open(config_of(block, &keys))
        .await
        .expect("N runs the block");
    let tcp = util::bound(&router).await;
    let zid = router.zid();
    (
        Near {
            _router: router,
            tcp,
            face,
            tls: None,
            files: vec![dict, sock],
        },
        zid,
    )
}

/// F for link.v2 scenarios §4: a far router run from the far end's block,
/// region `ground`, with the password of the user the block names and a
/// dictionary of its own (`ground`, `router`), listening on the near side
/// and on a unix socket of its own; connecting to `connect` when given.
async fn v2_far(far_block: &str, name: &str, connect: Option<&str>) -> (Far, String) {
    let dict = scratch(&format!("{name}.txt"));
    std::fs::write(&dict, "ground:ground-pw\nrouter:router-pw\n").unwrap();
    let sock = scratch(&format!("{name}.sock"));
    let face = format!("unixsock-stream/{}", sock.display());
    let mut keys = vec![
        ("mode", "\"router\"".to_owned()),
        ("region_name", "\"ground\"".to_owned()),
        (
            "listen/endpoints",
            format!("[\"{}\", \"{face}\"]", util::ANY_PORT),
        ),
        (
            "transport/auth/usrpwd/password",
            "\"ground-router-pw\"".to_owned(),
        ),
        (
            "transport/auth/usrpwd/dictionary_file",
            format!("{:?}", dict.display().to_string()),
        ),
    ];
    if let Some(c) = connect {
        keys.push(("connect/endpoints", format!("[\"{c}\"]")));
    }
    let router = zenoh::open(config_of(far_block, &keys))
        .await
        .expect("F runs the far end's block");
    let tcp = util::bound(&router).await;
    (
        Far {
            _router: router,
            tcp,
            dict,
        },
        face,
    )
}

/// link.v2 scenarios §4: on a face whose far principal is a user name, F,
/// run from the far end's block, opens the link and N binds it, so G, a
/// client of F, reads `oper` across; F asks a user of every session that
/// opens to it; a policy whose near router opens the face is refused
/// (`near_opens_user`); and N opening the link to F binds it to no subject,
/// so under `deny` nothing crosses (link.v2 §2.5, §2.18).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn v2_s4_the_far_end_opens_a_face_bound_by_a_user_name() {
    let south = v2_south_policy();
    let plan = plan(&south);
    let block = acl_plan_json5(&plan);
    let far_block = acl_far_json5(&plan).expect("the far end's block");
    // 1. F's block names ground-router's user, its password and
    //    dictionary placeholders.
    let tree = RouterConfig::stated_tree(
        &format!("{{\n{far_block}}}"),
        zenkey_fleet::ConfigDialect::Json5,
    )
    .unwrap();
    assert_eq!(
        tree["transport"]["auth"],
        serde_json::json!({"usrpwd": {
            "user": "ground-router",
            "password": "<ground-router's password>",
            "dictionary_file": "<the far end's dictionary>",
        }}),
        "{far_block}"
    );
    // 2. F opens the link to N; G reads `oper` across.
    let oper = "zk2/lab/radio-a/radio.v1/state/oper";
    let (n, _) = v2_near(&block, "v2-s4-n", None).await;
    let o = owner(&n.tcp, "radio-a").await;
    let (f, _) = v2_far(&far_block, "v2-s4-f", Some(&n.face)).await;
    let g = client(&f.tcp, "ground").await;
    let r = subscribed(&g, vec![oper.to_owned()]).await;
    let (o_ref, seen) = (&o, &r.seen);
    eventually("G reads oper across the face F opened", || async move {
        if seen.puts(oper) > 0 {
            return true;
        }
        o_ref.put("state/oper", "up").await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        false
    })
    .await;
    // 3. A session that presents no user is refused at F's handshake.
    let mut c = base("client");
    c.insert_json5("connect/endpoints", &format!("[\"{}\"]", f.tcp))
        .unwrap();
    assert!(
        zenoh::open(c).await.is_err(),
        "F asks a user of every session that opens to it"
    );
    drop((r, g, f, o, n));
    // 4. The near router opening a face to a user name is refused.
    let near_opens = south.replace(
        "reply_timeout_ms = 1000\n",
        "reply_timeout_ms = 1000\nopens            = \"near\"\n",
    );
    let refused = plan_acl(
        &enrollment(),
        &contracts(),
        &AclOptions {
            default_permission: AclPermission::Deny,
            face_policy: Some(link::parse(&near_opens)),
            ..AclOptions::default()
        },
    )
    .expect_err("near_opens_user refuses the plan");
    assert!(refused.to_string().contains("near_opens_user"), "{refused}");
    // 4b. Under allow the same face is planned, and warned of (link.v2 0.32
    //     §2.5): the face's subject carries the far principal's denies
    //     whoever opens, and nobody across the face is authenticated.
    let allowed = plan_acl(
        &enrollment(),
        &contracts(),
        &AclOptions {
            default_permission: AclPermission::Allow,
            face_policy: Some(link::parse(&near_opens)),
            ..AclOptions::default()
        },
    )
    .expect("under allow, a face the near router opens is planned");
    let warned: Vec<String> = allowed
        .faces
        .iter()
        .flat_map(|f| &f.findings)
        .map(|f| format!("{} {}", f.code, f.at))
        .collect();
    assert!(
        warned.contains(&"near_opens_unauthenticated opens".to_owned()),
        "{warned:?}"
    );
    // 5. Control: N opens the link to F, which lets N in. N binds it to no
    //    subject: G reads nothing across.
    let (f, f_face) = v2_far(&far_block, "v2-s4-f2", None).await;
    let (n, n_zid) = v2_near(&block, "v2-s4-n2", Some(&f_face)).await;
    let o = owner(&n.tcp, "radio-a").await;
    let g = client(&f.tcp, "ground").await;
    let r = subscribed(&g, vec![oper.to_owned()]).await;
    eventually("F holds a transport N opened", || async {
        f._router.info().routers_zid().await.any(|z| z == n_zid)
    })
    .await;
    let until = Instant::now() + SILENCE;
    while Instant::now() < until {
        o.put("state/oper", "up").await;
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(r.seen.puts(oper), 0, "nothing crosses a link N opened");
}

/// N's uplink keep-alives between the first and the last of `offsets.len()`
/// puts crossing the face to F through R, the k-th put due `cadence` × k
/// after the first and sent `offsets[k]` ms late.
async fn keep_alives_beside(o: &Owner, r: &Relay, cadence: Duration, offsets: &[u64]) -> usize {
    let start = tokio::time::Instant::now() + cadence;
    let mut from = Instant::now();
    for (k, late) in offsets.iter().enumerate() {
        let due = start + cadence * u32::try_from(k).unwrap() + Duration::from_millis(*late);
        tokio::time::sleep_until(due).await;
        o.put("state/oper", "up").await;
        if k == 0 {
            // Past the first put's own crossing, and short of any keep-alive
            // it defers.
            tokio::time::sleep(Duration::from_millis(50)).await;
            from = Instant::now();
        }
    }
    // Past the last put's own crossing.
    tokio::time::sleep(Duration::from_millis(20)).await;
    r.log.lock().unwrap().keep_alives(1, from, Instant::now())
}

/// link.v2 scenarios §5: a batch an end sends defers its next keep-alive
/// to one interval after the batch, and a keep-alive defers nothing, so
/// between two batches a cadence C apart an end sends ⌈C/I⌉ − 1
/// keep-alives at an interval I; where C is a whole multiple of I, the
/// last of them falls due when the next batch does, and goes first when
/// that batch is later on its schedule than the one before (link.v2
/// §2.16; zenoh 1.10.1's `TimeoutTracker`, #1108).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn v2_s5_data_spares_the_keep_alives() {
    // N's lease 1 s with 4 keep-alives: a keep-alive every 250 ms.
    let policy = V2_POLICY.replace("lease_ms             = 2000", "lease_ms             = 1000");
    assert_ne!(policy, V2_POLICY);
    let block = acl_plan_json5(&plan(&policy));
    let (n, tcp, sock, dict) = stamping_near(&block, "v2-s4-n").await;
    let r = relay(sock.clone()).await;
    let f = client(&format!("unixsock-stream/{}", r.path.display()), "ground").await;
    let (tx, rx) = std::sync::mpsc::channel();
    let _sub = f
        .declare_subscriber("zk2/lab/radio-a/radio.v1/state/oper")
        .callback(move |_: zenoh::sample::Sample| {
            let _ = tx.send(());
        })
        .await
        .unwrap();
    let o = owner(&tcp, "radio-a").await;
    let owner_ref = &o;
    eventually("F receives the owner's oper across the face", || {
        let done = rx.try_recv().is_ok();
        async move {
            if !done {
                owner_ref.put("state/oper", "up").await;
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            done
        }
    })
    .await;
    let ms = Duration::from_millis;
    let on_time = [0; 17];
    // Each put late by 0, 30 or 60 ms, never as late as the one before:
    // 8 of the 16 later than the one before.
    let late = [0, 60, 30, 0, 30, 60, 0, 60, 30, 60, 0, 30, 0, 60, 30, 0, 60];
    let later = late.windows(2).filter(|w| w[1] > w[0]).count();
    assert_eq!(later, 8);

    // 1. Half the interval apart: no keep-alive.
    let half = keep_alives_beside(&o, &r, ms(125), &on_time).await;
    // 2. One and a half intervals apart: one between two puts.
    let one_half = keep_alives_beside(&o, &r, ms(375), &on_time).await;
    // 3. Two intervals apart, each put late on its schedule as `late`
    //    says: one between two puts, and one more before each later one.
    let two = keep_alives_beside(&o, &r, ms(500), &late).await;
    // 4. One interval apart, the same: one before each later put alone.
    let one = keep_alives_beside(&o, &r, ms(250), &late).await;
    eprintln!(
        "§5: 16 gaps: {half} at 125 ms, {one_half} at 375 ms, {two} at 500 ms, \
         {one} at 250 ms; {later} puts later than the one before"
    );
    drop((o, f, n, r));
    let _ = std::fs::remove_file(&dict);
    let _ = std::fs::remove_file(&sock);
    assert!(half <= 1, "under the interval, none: {half}");
    assert!(one_half.abs_diff(16) <= 1, "one a gap: {one_half}");
    assert!(
        two.abs_diff(16 + later) <= 1,
        "one a gap, and the race: {two}"
    );
    assert!(one.abs_diff(later) <= 1, "the race alone: {one}");
}

/// link.v2 scenarios §2's deployment: `lab/probe-a` implements `probe.v1`,
/// and the console, run by `local` and `ground`, binds every stream, state
/// and event of it.
const PROBE_ENROLLMENT: &str = r#"
[[principal]]
user     = "probe-a"
services = ["lab/probe-a"]

[[principal]]
user  = "local"
tools = ["console"]

[[principal]]
user  = "ground"
tools = ["console"]

[[service]]
address    = "lab/probe-a"
implements = ["probe.v1"]

[[tool]]
name = "console"

[tool.bindings.probe]
interface = "probe.v1"
providers = ["lab/*"]
"#;

/// link.v2 scenarios §2: a face that lists `frames/link` lets it across
/// whole, denies `frames/detail` and the timed `setpoint` by name, lets the
/// heartbeat covering `probe.v1` across, and downsamples `level` alone
/// (link.v2 §2.7, §2.8; link.v1 §2.9).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn v2_s2_frames_per_face() {
    let (contracts, problems) = ContractSet::load_path(
        &util::zk2::profiles().join("link/conformance/contracts/probe.v1.toml"),
    );
    assert!(problems.is_empty(), "{problems:?}");
    let enrollment: Enrollment = toml::from_str(PROBE_ENROLLMENT).unwrap();
    let policy = V2_POLICY
        .replace("services = [\"radio-a\"]", "services = [\"probe-a\"]")
        .replace(
            "reply_timeout_ms = 1000\n",
            "reply_timeout_ms = 1000\nframes           = { \"probe.v1/frames/link\" = { every_s = 1 } }\n",
        );
    assert!(policy.contains("probe-a") && policy.contains("frames "));

    // 1. The plan, and N running it.
    let plan = plan_acl(
        &enrollment,
        &contracts,
        &AclOptions {
            face_policy: Some(link::parse(&policy)),
            ..AclOptions::default()
        },
    )
    .expect("the probe plans");
    assert!(plan.refusals.is_empty(), "{:#?}", plan.refusals);
    let face = &plan.faces[0];
    let warned: Vec<(&str, &str)> = face
        .findings
        .iter()
        .map(|f| (f.code.as_str(), f.at.as_str()))
        .collect();
    assert_eq!(
        warned,
        [
            ("frame_unlisted", "probe.v1/stream/frames/detail"),
            ("timed_downsampled", "probe.v1/stream/setpoint"),
            ("keep_alive_not_suppressed", "transport.keep_alive"),
        ]
    );
    let rules: Vec<&str> = face
        .downsampling
        .iter()
        .flat_map(|d| &d.rules)
        .map(|r| r.key_expr.as_str())
        .collect();
    assert_eq!(rules, ["zk2/lab/probe-a/probe.v1/stream/level"]);
    let denied: Vec<&str> = face
        .deny
        .iter()
        .flat_map(|d| &d.key_exprs)
        .map(String::as_str)
        .collect();
    // Each a subtree with nothing crossing, denied whole (link.v1 §2.7).
    for name in ["frames/detail", "setpoint"] {
        let key = format!("zk2/*/*/probe.v1/stream/{name}/**");
        assert!(
            denied.contains(&key.as_str()),
            "{key} denied by name: {denied:?}"
        );
    }
    // N runs the block, its transport among it, and G the far end's.
    let dict = scratch("v2-s2-near.txt");
    std::fs::write(
        &dict,
        ["router", "local", "ground", "probe-a"]
            .iter()
            .map(|u| format!("{u}:{u}-pw\n"))
            .collect::<String>(),
    )
    .unwrap();
    let sock = scratch("v2-s2-face.sock");
    let n = zenoh::open(config_of(
        &acl_plan_json5(&plan),
        &[
            ("mode", "\"router\"".to_owned()),
            (
                "listen/endpoints",
                format!(
                    "[\"{}\", \"unixsock-stream/{}\"]",
                    util::ANY_PORT,
                    sock.display()
                ),
            ),
            (
                "transport/auth/usrpwd",
                format!(
                    "{{ user: \"router\", password: \"router-pw\", dictionary_file: {:?} }}",
                    dict.display().to_string()
                ),
            ),
        ],
    ))
    .await
    .expect("N runs the block");
    let tcp = util::bound(&n).await;

    // 2. G across the face, L near, each on the console's grants.
    let g = zenoh::open(config_of(
        &acl_far_json5(&plan).expect("the far end's block"),
        &[
            ("mode", "\"client\"".to_owned()),
            (
                "connect/endpoints",
                format!("[\"unixsock-stream/{}\"]", sock.display()),
            ),
            (
                "transport/auth/usrpwd",
                "{ user: \"ground\", password: \"ground-pw\" }".to_owned(),
            ),
        ],
    ))
    .await
    .expect("G attaches to N over the face");
    let l = client(&tcp, "local").await;
    let gr = reader(&g, &plan, None).await;
    let lr = reader(&l, &plan, None).await;

    // 3. The owner's traffic, once both subscriptions stand.
    let o = client(&tcp, "probe-a").await;
    let key = |rel: &str| format!("zk2/lab/probe-a/probe.v1/{rel}");
    let heartbeat = "zk2/lab/probe-a/freshness.v2/stream/heartbeat/probe.v1";
    eventually("the readers' subscriptions stand", || async {
        o.put(key("state/status"), "probe").await.unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;
        gr.seen.puts("/state/status") > 0 && lr.seen.puts("/state/status") > 0
    })
    .await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    gr.seen.clear();
    lr.seen.clear();
    let start = tokio::time::Instant::now();
    for i in 0..100u64 {
        for rel in [
            "stream/frames/link",
            "stream/frames/detail",
            "stream/setpoint",
            "stream/level",
        ] {
            o.put(key(rel), i.to_string()).await.unwrap();
        }
        if i % 10 == 0 {
            o.put(heartbeat, i.to_string()).await.unwrap();
        }
        tokio::time::sleep_until(start + Duration::from_millis(50 * (i + 1))).await;
    }
    tokio::time::sleep(SILENCE).await;

    // 3. L receives every put.
    for rel in [
        "stream/frames/link",
        "stream/frames/detail",
        "stream/setpoint",
        "stream/level",
    ] {
        let got = lr.seen.puts(&format!("probe.v1/{rel}"));
        assert!(got >= 80, "L receives about 100 of {rel}: {got}");
    }
    assert_eq!(lr.seen.puts("heartbeat/probe.v1"), 10);
    // 4. G receives every frame and every heartbeat: neither is thinned.
    let frames = gr.seen.puts("probe.v1/stream/frames/link");
    assert!(frames >= 80, "G receives about 100 frames: {frames}");
    assert_eq!(gr.seen.puts("heartbeat/probe.v1"), 10);
    // 5. `level`, downsampled to one a second.
    let level = gr.seen.puts("probe.v1/stream/level");
    assert!(
        (4..=6).contains(&level),
        "G receives `level` once a second: {level}"
    );
    // 6. Nothing of the unlisted frame or the timed stream.
    assert_eq!(gr.seen.puts("probe.v1/stream/frames/detail"), 0);
    assert_eq!(gr.seen.puts("probe.v1/stream/setpoint"), 0);
    let _ = std::fs::remove_file(&dict);
    let _ = std::fs::remove_file(&sock);
}

/// link.v2 scenarios §6: a face that states `refuse_calls` refuses the call
/// it names when it arrives across the face, whatever the far principal is
/// granted. The refused call ends at once with no reply; the same call from
/// the near side is served, and a GET across the face still answers. A call
/// on a wider key is not the deny's: under `deny` no grant holds it, and
/// under `allow` it reaches the owner (link.v2 §2.9).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn v2_s6_a_face_refuses_a_call() {
    const WIDER: &str = "zk2/lab/radio-a/radio.v1/@op/*";
    let within = Duration::from_secs(5);
    let refusing = V2_POLICY.replace(
        "reply_timeout_ms = 1000\n",
        "reply_timeout_ms = 1000\nrefuse_calls     = [\"radio.v1/reset\"]\n",
    );
    assert_ne!(refusing, V2_POLICY);
    // The quickest of three calls, and how many values they drew in all: a
    // call the router refuses ends at once, and one nothing answers ends at
    // its timeout, `T`.
    async fn refused(s: &zenoh::Session, selector: &str) -> (usize, Duration) {
        let (mut n, mut quickest) = (0, Duration::MAX);
        for _ in 0..3 {
            let t0 = Instant::now();
            n += values(s, selector, true).await;
            quickest = quickest.min(t0.elapsed());
        }
        (n, quickest)
    }

    // 1. The plan: the face's last deny is `calls`, and the far principal's
    //    policy alone carries it.
    let p = plan(&refusing);
    let last = p.faces[0].deny.last().expect("a deny");
    assert_eq!(last.id, "calls");
    assert_eq!(last.flows, ["ingress"]);
    assert_eq!(last.messages, ["query"]);
    assert_eq!(last.key_exprs, ["zk2/*/*/radio.v1/@op/reset"]);
    assert!(
        p.faces[0]
            .findings
            .iter()
            .all(|f| f.code != link::Code::CallFansOut),
        "`reset` forbids fan-out: {:?}",
        p.faces[0].findings
    );
    for policy in &p.policies {
        assert_eq!(
            policy.rules.contains(&"face:radio:calls".to_owned()),
            policy.id == "ground",
            "{}: {:?}",
            policy.id,
            policy.rules
        );
    }

    // 2. Control: the face without the member. F's call is served, by its
    //    grant.
    {
        let (n, _) = v2_near(&acl_plan_json5(&plan(V2_POLICY)), "v2-s6-control", None).await;
        let _o = owner(&n.tcp, "radio-a").await;
        let f = client(&n.face, "ground").await;
        assert!(
            answered(&f, RESET, true, within).await,
            "with no `refuse_calls`, a granted call crosses the face"
        );
    }

    // 3. The face with it, under `deny`.
    let (n, _) = v2_near(&acl_plan_json5(&p), "v2-s6-n", None).await;
    let _o = owner(&n.tcp, "radio-a").await;
    let f = client(&n.face, "ground").await;
    let l = client(&n.tcp, "local").await;
    assert!(
        answered(&l, RESET, true, within).await,
        "the same call from the near side is served"
    );
    assert!(
        answered(&f, PEERS_X, false, within).await,
        "a GET across the face still crosses by grant"
    );
    let (n_values, quickest) = refused(&f, RESET).await;
    assert_eq!(n_values, 0, "the call across the face draws no reply");
    assert!(
        quickest < T / 2,
        "a refused call ends at once, not at its timeout: {quickest:?}"
    );
    assert!(
        answered(&l, RESET, true, within).await,
        "and the near side's is still served"
    );
    // 4. A wider key: the deny does not hold it, and under `deny` no grant
    //    of the far principal's does either.
    assert_eq!(values(&f, WIDER, true).await, 0);

    // 5. Under `allow`: the named call is refused all the same, and the
    //    wider key reaches the owner, a zenoh queryable that answers it as
    //    an operation that allows fan-out would.
    let allowed = plan_with(&refusing, &contracts(), AclPermission::Allow);
    let (n, _) = v2_near(&acl_plan_json5(&allowed), "v2-s6-allow", None).await;
    let _o = owner(&n.tcp, "radio-a").await;
    let f = client(&n.face, "ground").await;
    assert!(answered(&f, PEERS_X, false, within).await);
    let (n_values, quickest) = refused(&f, RESET).await;
    assert_eq!(n_values, 0, "under allow too");
    assert!(quickest < T / 2, "{quickest:?}");
    assert!(
        answered(&f, WIDER, true, within).await,
        "a call on a wider key is not refused: the deny's key does not include it"
    );
}

/// link.v2 scenarios §6, step 6 (0.43, #1273): a face that states
/// `refuse_calls_out` keeps the call it names off its link. The caller on
/// the near side is answered nothing, at once, and no byte of the call
/// crosses. The other direction is served.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn v2_s6_a_face_keeps_a_call_home() {
    const FAR_RESET: &str = "zk2/lab/radio-b/radio.v1/@op/reset";
    let within = Duration::from_secs(5);
    let keeping = V2_POLICY.replace(
        "reply_timeout_ms = 1000\n",
        "reply_timeout_ms = 1000\nrefuse_calls_out = [\"radio.v1/reset\"]\n",
    );
    assert_ne!(keeping, V2_POLICY);
    // `lab/radio-b` is the far side's here: `ground` answers for it.
    let mut enrolled = enrollment();
    enrolled
        .principal
        .retain(|p| p.user.as_deref() != Some("radio-b"));
    for p in &mut enrolled.principal {
        if p.user.as_deref() == Some("ground") {
            p.services = vec!["lab/radio-b".to_owned()];
        }
    }
    let plan_of = |policy: &str| {
        let opts = AclOptions {
            default_permission: AclPermission::Allow,
            face_policy: Some(link::parse(policy)),
            ..AclOptions::default()
        };
        plan_acl(&enrolled, &contracts(), &opts).expect("the plan")
    };
    let planned = plan_of(&keeping);
    let last = planned.faces[0].deny.last().expect("a deny");
    assert_eq!(
        (last.id.as_str(), &last.flows[..]),
        ("calls_out", &["egress"][..])
    );
    assert_eq!(last.messages, ["query"]);
    assert_eq!(last.key_exprs, ["zk2/*/*/radio.v1/@op/reset"]);
    let control = plan_of(V2_POLICY);

    for (p, name, crosses) in [
        (&control, "v2-s6-out-control", true),
        (&planned, "v2-s6-out", false),
    ] {
        let (n, _) = v2_near(&acl_plan_json5(p), name, None).await;
        let t = tap(&n.face, &format!("{name}-tap.sock")).await;
        let _near = owner(&n.tcp, "radio-a").await;
        // The far owner, with a key of its own beside the call's: once it is
        // answered there, its queryables are routed.
        let far = client(&t.endpoint(), "ground").await;
        let _qs = [
            far.declare_queryable(FAR_RESET)
                .callback(|q| {
                    let _ = q.reply(FAR_RESET, "done").wait();
                })
                .await
                .unwrap(),
            far.declare_queryable("zk2/lab/radio-b/ping")
                .callback(|q| {
                    let _ = q.reply("zk2/lab/radio-b/ping", "pong").wait();
                })
                .await
                .unwrap(),
        ];
        let l = client(&n.tcp, "local").await;
        assert!(answered(&l, "zk2/lab/radio-b/ping", false, within).await);
        // N to F: what the near side sends over the face.
        // The far queryable's key is numbered there, so the call is known by
        // its payload.
        const CALL: &str = "a call to keep home";
        let t0 = Instant::now();
        let mut got = 0;
        let mut quickest = Duration::MAX;
        for _ in 0..3 {
            let t1 = Instant::now();
            let rx = l.get(FAR_RESET).payload(CALL).timeout(T).await.unwrap();
            while let Ok(r) = rx.recv_async().await {
                got += usize::from(r.result().is_ok());
            }
            quickest = quickest.min(t1.elapsed());
        }
        let took = t0.elapsed();
        assert_eq!(got, if crosses { 3 } else { 0 }, "{name}, in {took:?}");
        assert!(quickest < T / 2, "{name}: it ends at once: {quickest:?}");
        assert_eq!(
            t.carried(1, CALL) > 0,
            crosses,
            "{name}: whether the call crossed the face"
        );
        assert!(
            answered(&far, RESET, true, within).await,
            "{name}: a call that arrives is served"
        );
    }
}

/// link.v2 scenarios §9 (§2.24, 0.44, #1275): the deployment's own keys on
/// a face under `allow`. A denied key crosses in neither direction, a
/// limited one once in its interval, another as before, and the router
/// that runs the block checks clean against the policy that states them.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn v2_s9_the_deployments_own_keys() {
    let stating = V2_POLICY.replace(
        "reply_timeout_ms = 1000\n",
        "reply_timeout_ms = 1000\nlocal = { deny = [\"camera/**\"], \
         limit = [{ key = \"site/log\", interval_s = 60 }] }\n",
    );
    assert_ne!(stating, V2_POLICY);
    let planned = plan_with(&stating, &contracts(), AclPermission::Allow);
    let control = plan_with(V2_POLICY, &contracts(), AclPermission::Allow);

    // §2.15's comparison: clean against the policy that states them, and
    // each reported against the one that does not.
    let clean = check_against(&planned, &planned, &stating, None);
    assert!(clean.findings.is_empty(), "{:?}", clean.findings);
    assert!(
        clean.comparison.findings.is_empty(),
        "{:?}",
        clean.comparison.findings
    );
    let unstated: Vec<AclFindingKind> = check_against(&planned, &control, V2_POLICY, None)
        .comparison
        .findings
        .iter()
        .map(|f| f.kind)
        .collect();
    assert!(
        unstated.contains(&AclFindingKind::RuleExtra),
        "{unstated:?}"
    );
    assert!(
        unstated.contains(&AclFindingKind::DownsamplingExtra),
        "{unstated:?}"
    );

    for (p, name, states) in [
        (&control, "v2-s9-control", false),
        (&planned, "v2-s9", true),
    ] {
        let (n, _) = v2_near(&acl_plan_json5(p), name, None).await;
        let t = tap(&n.face, &format!("{name}-tap.sock")).await;
        let f = client(&t.endpoint(), "ground").await;
        let l = client(&n.tcp, "local").await;
        let at_f = subscribed(&f, vec!["**".to_owned()]).await;
        let at_l = subscribed(&l, vec!["camera/**".to_owned(), "site/**".to_owned()]).await;
        // Both subscriptions are routed once a key of neither family
        // crosses each way.
        let deadline = Instant::now() + Duration::from_secs(5);
        while at_f.seen.puts("site/ready") == 0 || at_l.seen.puts("site/back") == 0 {
            assert!(Instant::now() < deadline, "{name}: the face carries puts");
            l.put("site/ready", "1").await.unwrap();
            f.put("site/back", "1").await.unwrap();
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        at_f.seen.clear();
        at_l.seen.clear();
        for i in 0..10 {
            for key in ["camera/front", "site/log", "site/map"] {
                l.put(key, format!("{i}")).await.unwrap();
            }
            f.put("camera/pan", format!("{i}")).await.unwrap();
            f.put("site/ack", format!("{i}")).await.unwrap();
        }
        let done = Instant::now() + Duration::from_secs(5);
        while at_f.seen.puts("site/map") < 10 || at_l.seen.puts("site/ack") < 10 {
            assert!(Instant::now() < done, "{name}: the other keys cross");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        tokio::time::sleep(SILENCE).await;
        let (camera, log) = if states { (0, 1) } else { (10, 10) };
        assert_eq!(at_f.seen.puts("camera/front"), camera, "{name}: denied out");
        assert_eq!(at_l.seen.puts("camera/pan"), camera, "{name}: denied in");
        assert_eq!(at_f.seen.puts("site/log"), log, "{name}: limited");
        assert_eq!(at_f.seen.puts("site/map"), 10, "{name}: left alone");
        assert_eq!(
            t.carried(1, "camera/front") > 0,
            !states,
            "{name}: whether a denied key's name crossed the face"
        );
    }
}

/// link.v2 scenarios §11 (§2.24, 0.49, #1332): a limit with `keep_last`
/// sends the newest put of a burst when its interval ends, and one without
/// it loses that put.
///
/// The option is the fork's, from `zm-1.10.2-r10`, which this workspace
/// builds on. On crates.io's zenoh (`just stock-test`) no router runs the
/// block, and its loader's refusal is what is read instead: step 5.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn v2_s11_a_local_limit_keeps_the_last_value() {
    let under = |binding: &str, option: &str| {
        let text = V2_POLICY.replace("zenoh-1.10.2", binding).replace(
            "reply_timeout_ms = 1000\n",
            &format!(
                "reply_timeout_ms = 1000\nlocal = {{ limit = [{{ key = \"site/log\", \
                 interval_s = 2{option} }}] }}\n"
            ),
        );
        assert!(text.contains(binding) && text.contains("site/log"));
        text
    };
    let kept_text = under("zm-1.10.2-r10", ", keep_last = true");
    let control_text = under("zm-1.10.2-r10", "");
    // 1. The item's one rule, with the option and without it; the rest of
    // the block is the same.
    let kept = plan_with(&kept_text, &contracts(), AclPermission::Allow);
    let control = plan_with(&control_text, &contracts(), AclPermission::Allow);
    let (kept_block, control_block) = (acl_plan_json5(&kept), acl_plan_json5(&control));
    let rule = "{ key_expr: \"site/log\", freq: 0.5, keep_last: true },";
    assert!(kept_block.contains(rule), "{kept_block}");
    assert!(!control_block.contains("keep_last"), "{control_block}");
    let without: String = kept_block
        .lines()
        .filter(|l| !l.trim_start().starts_with("// link.v2 §2.24: keep_last"))
        .map(|l| format!("{}\n", l.replace(", keep_last: true", "")))
        .collect();
    assert_eq!(without, control_block);

    // 2. Clean against the policy that states it, and another item than the
    // one planned against the policy that does not.
    let clean = check_against(&kept, &kept, &kept_text, None);
    assert!(clean.findings.is_empty(), "{:?}", clean.findings);
    let differs = &clean.comparison.findings;
    assert!(differs.is_empty(), "{differs:?}");
    let other = check_against(&kept, &control, &control_text, None);
    assert!(other.findings.is_empty(), "{:?}", other.findings);
    let kinds: Vec<(AclFindingKind, &str)> = (other.comparison.findings.iter())
        .map(|f| (f.kind, f.id.as_str()))
        .collect();
    assert_eq!(
        kinds,
        [(AclFindingKind::DownsamplingDiffers, "radio:local")]
    );

    // 6. A release before the option: refused at the key.
    let before = link::parse(&under("zm-1.10.2-r9", ", keep_last = true"));
    assert!(before.policy.is_none());
    let errors: Vec<(link::Code, &str)> = (before.findings.iter())
        .filter(|f| f.is_error())
        .map(|f| (f.code, f.at.as_str()))
        .collect();
    assert_eq!(errors, [(link::Code::KeepLastUnsupported, "site/log")]);

    if std::env::var_os("ZENKEY_STOCK_ZENOH").is_some() {
        // 5. The field is one stock zenoh does not know.
        let refused = zenoh::Config::from_json5(&format!("{{\n{kept_block}}}"))
            .expect_err("stock zenoh has no keep_last")
            .to_string();
        assert!(refused.contains("keep_last"), "{refused}");
        return;
    }

    // 3 and 4. Ten puts within a second, then nothing.
    for (block, name, keeps) in [
        (&kept_block, "v2-s11", true),
        (&control_block, "v2-s11-control", false),
    ] {
        let (n, _) = v2_near(block, name, None).await;
        let f = client(&n.face, "ground").await;
        let l = client(&n.tcp, "local").await;
        let at_f: Arc<Mutex<Vec<(Instant, String, String)>>> = Arc::default();
        let log = at_f.clone();
        let _sub = f
            .declare_subscriber("site/**")
            .callback(move |s| {
                let payload = s.payload().try_to_string().unwrap().into_owned();
                let key = s.key_expr().to_string();
                log.lock().unwrap().push((Instant::now(), key, payload));
            })
            .await
            .unwrap();
        let of = |key: &str| -> Vec<(Instant, String)> {
            (at_f.lock().unwrap().iter())
                .filter(|(_, k, _)| k == key)
                .map(|(t, _, p)| (*t, p.clone()))
                .collect()
        };
        eventually("a key of no limit crosses", || async {
            l.put("site/ready", "1").await.unwrap();
            tokio::time::sleep(Duration::from_millis(50)).await;
            !of("site/ready").is_empty()
        })
        .await;
        for i in 0..10 {
            l.put("site/log", format!("{i}")).await.unwrap();
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
        if keeps {
            // The interval is 2 s from the first; the bound is a loaded
            // machine's.
            let deadline = Instant::now() + Duration::from_secs(10);
            while of("site/log").len() < 2 {
                assert!(Instant::now() < deadline, "{name}: {:?}", of("site/log"));
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }
        // Past the interval's end by as much again: nothing else comes.
        tokio::time::sleep(Duration::from_secs(4)).await;
        let got = of("site/log");
        let payloads: Vec<&str> = got.iter().map(|(_, p)| p.as_str()).collect();
        if keeps {
            assert_eq!(payloads, ["0", "9"], "{name}: the first and the newest");
            let after = got[1].0 - got[0].0;
            assert!(
                (Duration::from_millis(1500)..Duration::from_secs(6)).contains(&after),
                "{name}: the kept put came {after:?} after the first"
            );
        } else {
            assert_eq!(payloads, ["0"], "{name}: the first alone");
        }
    }
}

/// link.v2 scenarios §10's enrollment: two vehicles' radios and a console,
/// each radio a principal of its own, or both of them `ground`'s.
fn two_vehicles(apart: bool) -> Enrollment {
    let principals = if apart {
        "[[principal]]\nuser = \"radio-a\"\nservices = [\"lab/radio-a\"]\n\
         [[principal]]\nuser = \"radio-b\"\nservices = [\"lab/radio-b\"]\n"
    } else {
        "[[principal]]\nuser = \"ground\"\nservices = [\"lab/radio-a\", \"lab/radio-b\"]\n"
    };
    toml::from_str(&format!(
        "{principals}\
         [[principal]]\nuser = \"local\"\ntools = [\"console\"]\n\
         [[service]]\naddress = \"lab/radio-a\"\nimplements = [\"radio.v1\"]\n\
         [[service]]\naddress = \"lab/radio-b\"\nimplements = [\"radio.v1\"]\n\
         [[tool]]\nname = \"console\"\n\
         [tool.bindings.radio]\ninterface = \"radio.v1\"\nproviders = [\"lab/*\"]\n\
         [[tool.calls]]\ninterface = \"radio.v1\"\nproviders = [\"lab/*\"]\n\
         operations = [\"reset\"]\n"
    ))
    .expect("the enrollment reads")
}

/// link.v2 scenarios §10 (§2.5, 0.46, #1282): one face, two far principals.
/// Each vehicle's session writes and answers for its own radio, and not
/// for the other's; one principal for both lets each do both. Under either
/// posture, and a session the router can tell for neither writes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn v2_s10_two_far_principals_on_one_face() {
    let within = Duration::from_secs(5);
    let one = V2_POLICY
        .replace("services = [\"radio-a\"]", "services = []")
        .replace(
            "attach           = \"client\"\n",
            "attach           = \"device\"\ndevices = [\"lab/radio-a\", \"lab/radio-b\"]\n",
        );
    let two = one
        .replace("devices = [\"lab/radio-a\", \"lab/radio-b\"]\n", "")
        .replace(
            "far              = \"ground\"\n",
            "far = [{ principal = \"radio-a\", devices = [\"lab/radio-a\"] }, \
             { principal = \"radio-b\", devices = [\"lab/radio-b\"] }]\n",
        );
    assert_ne!(one, two);
    let set = contracts();
    for posture in [AclPermission::Deny, AclPermission::Allow] {
        let opts = |policy: &str| AclOptions {
            default_permission: posture,
            face_policy: Some(link::parse(policy)),
            ..AclOptions::default()
        };
        let shared = plan_acl(&two_vehicles(false), &set, &opts(&one)).expect("one principal");
        let apart = plan_acl(&two_vehicles(true), &set, &opts(&two)).expect("two principals");
        assert!(shared.refusals.is_empty() && apart.refusals.is_empty());
        // 1. The face's denies are in each one's policy, and under `allow`
        //    the face's own subject too.
        for far in ["radio-a", "radio-b"] {
            let p = apart.policies.iter().find(|p| p.id == far).expect(far);
            for d in &apart.faces[0].deny {
                let id = format!("face:radio:{}", d.id);
                assert_eq!(p.rules.iter().filter(|r| **r == id).count(), 1, "{far}");
                assert_eq!(apart.rules.iter().filter(|r| r.id == id).count(), 1, "{id}");
            }
            assert_eq!(
                p.subjects.contains(&"face:radio".to_owned()),
                posture == AclPermission::Allow,
                "{far}"
            );
        }
        let clean = check_against(&apart, &apart, &two, None);
        assert!(clean.findings.is_empty(), "{:?}", clean.findings);
        assert!(clean.comparison.findings.is_empty());

        for (p, users, separate) in [
            (&shared, ["ground", "ground"], false),
            (&apart, ["radio-a", "radio-b"], true),
        ] {
            let name = format!("v2-s10-{}-{separate}", posture.as_str());
            let (n, _) = v2_near(&acl_plan_json5(p), &name, None).await;
            let a = client(&n.face, users[0]).await;
            let b = client(&n.face, users[1]).await;
            let l = client(&n.tcp, "local").await;
            let at_l = subscribed(&l, vec!["zk2/lab/*/radio.v1/state/oper".to_owned()]).await;
            let key = |radio: &str| format!("zk2/lab/{radio}/radio.v1/state/oper");
            let call = |radio: &str| format!("zk2/lab/{radio}/radio.v1/@op/reset");
            // 2. Each vehicle's own: B answers its own call, and its puts
            //    arrive.
            let answer = |s: &zenoh::Session, key: String, by: &'static str| {
                let s = s.clone();
                async move {
                    s.declare_queryable(key.clone())
                        .callback(move |q| {
                            let _ = q.reply(&key, by).wait();
                        })
                        .await
                        .unwrap()
                }
            };
            let _own = answer(&b, call("radio-b"), "b").await;
            assert!(answered(&l, &call("radio-b"), true, within).await, "{name}");
            let deadline = Instant::now() + within;
            while at_l.seen.puts("radio-a/") == 0 || at_l.seen.puts("radio-b/") == 0 {
                assert!(Instant::now() < deadline, "{name}: each writes its own");
                a.put(key("radio-a"), "a").await.unwrap();
                b.put(key("radio-b"), "b").await.unwrap();
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            // 3. B's put on A's key, and B's answer to a call of A.
            at_l.seen.clear();
            let _others = answer(&b, call("radio-a"), "b").await;
            for _ in 0..5 {
                b.put(key("radio-a"), "b").await.unwrap();
            }
            b.put(key("radio-b"), "last").await.unwrap();
            let done = Instant::now() + within;
            while at_l.seen.puts("radio-b/") == 0 {
                assert!(Instant::now() < done, "{name}: B's own put arrives");
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            tokio::time::sleep(SILENCE).await;
            assert_eq!(
                at_l.seen.puts("radio-a/"),
                if separate { 0 } else { 5 },
                "{name}: B's puts on A's key"
            );
            assert_eq!(
                values(&l, &call("radio-a"), true).await,
                usize::from(!separate),
                "{name}: B's answer to a call of A"
            );
            // 4. A near principal's credentials over the face write for
            //    neither.
            at_l.seen.clear();
            let x = client(&n.face, "local").await;
            for radio in ["radio-a", "radio-b"] {
                x.put(key(radio), "x").await.unwrap();
            }
            b.put(key("radio-b"), "last").await.unwrap();
            let done = Instant::now() + within;
            while at_l.seen.puts("radio-b/") == 0 {
                assert!(Instant::now() < done, "{name}: B's own put arrives");
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            tokio::time::sleep(SILENCE).await;
            let expected = if separate || posture == AclPermission::Deny {
                (0, 1)
            } else {
                (1, 2)
            };
            assert_eq!(
                (at_l.seen.puts("radio-a/"), at_l.seen.puts("radio-b/")),
                expected,
                "{name}: another credential over the face"
            );
        }
    }

    // 5. An entry the enrollment disagrees with is refused, by name.
    let swapped = two.replace("devices = [\"lab/radio-b\"]", "devices = [\"lab/radio-c\"]");
    let mut e = two_vehicles(true);
    e.service
        .push(toml::from_str("address = \"lab/radio-c\"\nimplements = [\"radio.v1\"]\n").unwrap());
    let refused = plan_acl(
        &e,
        &set,
        &AclOptions {
            face_policy: Some(link::parse(&swapped)),
            ..AclOptions::default()
        },
    )
    .expect_err("radio-c is not radio-b's");
    let said = refused.to_string();
    assert!(
        said.contains("lab/radio-c") && said.contains("radio-b") && said.contains("§2.5"),
        "{said}"
    );
}

// ── link.v2 scenarios §7, §8: routers across a face (§2.5, §2.23) ────────

/// A tap between a far router and N's face, over unix sockets. It forwards
/// both directions and keeps every byte of each (0, F to N; 1, N to F), so
/// a test can say whether a key's name crossed the face: a stream link
/// carries a key expression as its bytes.
struct Tap {
    path: PathBuf,
    bytes: Arc<Mutex<[Vec<u8>; 2]>>,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Tap {
    fn drop(&mut self) {
        self.task.abort();
        let _ = std::fs::remove_file(&self.path);
    }
}

impl Tap {
    fn endpoint(&self) -> String {
        format!("unixsock-stream/{}", self.path.display())
    }

    /// How many times `needle` is among the bytes of direction `dir`.
    fn carried(&self, dir: usize, needle: impl AsRef<[u8]>) -> usize {
        let needle = needle.as_ref();
        self.bytes.lock().unwrap()[dir]
            .windows(needle.len())
            .filter(|w| *w == needle)
            .count()
    }
}

async fn tap_pump(
    dir: usize,
    mut src: tokio::net::unix::OwnedReadHalf,
    mut dst: tokio::net::unix::OwnedWriteHalf,
    bytes: Arc<Mutex<[Vec<u8>; 2]>>,
) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut buf = vec![0u8; 65_536];
    loop {
        let n = src.read(&mut buf).await.unwrap_or(0);
        if n == 0 || dst.write_all(&buf[..n]).await.is_err() {
            return;
        }
        bytes.lock().unwrap()[dir].extend_from_slice(&buf[..n]);
    }
}

/// A tap in front of the face at `face`, N's `unixsock-stream` endpoint.
async fn tap(face: &str, name: &str) -> Tap {
    let to = PathBuf::from(face.strip_prefix("unixsock-stream/").expect("a unix face"));
    let path = scratch(name);
    let listener = tokio::net::UnixListener::bind(&path).unwrap();
    let bytes = Arc::new(Mutex::new([Vec::new(), Vec::new()]));
    let b = bytes.clone();
    let task = tokio::spawn(async move {
        while let Ok((far, _)) = listener.accept().await {
            let Ok(near) = tokio::net::UnixStream::connect(&to).await else {
                continue;
            };
            let (far_r, far_w) = far.into_split();
            let (near_r, near_w) = near.into_split();
            let (up, down) = (b.clone(), b.clone());
            // Either direction ending closes both, as one socket does.
            tokio::spawn(async move {
                tokio::select! {
                    () = tap_pump(0, far_r, near_w, up) => {}
                    () = tap_pump(1, near_r, far_w, down) => {}
                }
            });
        }
    });
    Tap { path, bytes, task }
}

/// A plain router with N's users, presenting `user`: the router a node's
/// own sessions attach to (C), or the far router (F), with `keys` beside.
struct Hub {
    router: zenoh::Session,
    tcp: String,
    dict: PathBuf,
}

impl Drop for Hub {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.dict);
    }
}

async fn hub(name: &str, user: &str, keys: &[(&str, String)]) -> Hub {
    let dict = scratch(&format!("{name}.txt"));
    std::fs::write(
        &dict,
        USERS
            .iter()
            .map(|u| format!("{u}:{u}-pw\n"))
            .collect::<String>(),
    )
    .unwrap();
    let mut c = base("router");
    c.insert_json5("listen/endpoints", &format!("[\"{}\"]", util::ANY_PORT))
        .unwrap();
    c.insert_json5(
        "transport/auth/usrpwd",
        &format!(
            "{{ user: \"{user}\", password: \"{user}-pw\", dictionary_file: {:?} }}",
            dict.display().to_string()
        ),
    )
    .unwrap();
    for (k, v) in keys {
        c.insert_json5(k, v)
            .unwrap_or_else(|e| panic!("{k} = {v}: {e}"));
    }
    let router = zenoh::open(c)
        .await
        .unwrap_or_else(|e| panic!("{name} runs: {e}"));
    let tcp = util::bound(&router).await;
    Hub { router, tcp, dict }
}

/// `V2_POLICY`'s router as a link router: its face to a far router, in the
/// shape `attach` (with its `region` line, if any), and a trunk over `tcp`.
fn link_router(attach: &str) -> String {
    let p = V2_POLICY.replace("attach           = \"client\"\n", attach);
    assert_ne!(p, V2_POLICY);
    format!("{p}\n[trunk]\nselect = {{ link_protocols = [\"tcp\"] }}\n")
}

/// `plan` with no trunk: the block of a link router that guards its face
/// alone.
fn without_trunk(plan: &AclPlan) -> AclPlan {
    let mut p = plan.clone();
    p.subjects.retain(|s| s.id != "trunk");
    p.policies.retain(|x| x.id != "trunk");
    p.rules.retain(|r| !r.id.starts_with("trunk:"));
    p
}

/// The owner's instance id, the last chunk of its tokens and of its
/// `@zk` queryable: what the face's `zk` deny holds.
const INSTANCE_ID: &str = "00000000000000a1";
/// A near-side subscription the face denies, by a chunk no other key has.
const DENIED_SUB: &str = "zk2/lab/radio-a/radio.v1/stream/air/frames_total/zz-trunk-needle";
const NEEDLE: &str = "zz-trunk-needle";

/// What crossed a face between two routers.
#[derive(Debug)]
struct Crossed {
    /// Times N sent F the owner's instance id, and the denied
    /// subscription's chunk.
    instance: usize,
    denied_sub: usize,
    /// Times N sent F a crossing key's last chunk.
    oper: usize,
    /// Times F sent N the id of D, a router behind it: link state.
    beyond: usize,
    /// G's GET of `peers/x`, answered.
    get: bool,
    /// Puts G received of a crossing resource, and of a denied one.
    puts_oper: usize,
    puts_denied: usize,
    /// The owner's tokens G sees.
    tokens: usize,
}

/// O and a near-side subscriber on C, N a link router running `block` and
/// linked to C over `tcp`, F a far router across N's face through a tap, D
/// a router linked to F, and G a client of F. `near` are C's keys beside its
/// own, and `far` F's.
async fn across_routers(
    block: &str,
    name: &str,
    near: &[(&str, String)],
    far: &[(&str, String)],
) -> Crossed {
    let c = hub(&format!("{name}-c"), "router", near).await;
    let (n, _) = v2_near(block, &format!("{name}-n"), Some(&c.tcp)).await;
    let t = tap(&n.face, &format!("{name}-tap.sock")).await;
    let mut keys = vec![("connect/endpoints", format!("[\"{}\"]", t.endpoint()))];
    keys.extend(far.iter().cloned());
    let f = hub(&format!("{name}-f"), "ground", &keys).await;
    let to_f = [("connect/endpoints", format!("[\"{}\"]", f.tcp))];
    let d = hub(&format!("{name}-d"), "router", &to_f).await;
    let o = owner(&c.tcp, "radio-a").await;
    let l = client(&c.tcp, "local").await;
    let _denied = l.declare_subscriber(DENIED_SUB).await.unwrap();
    let g = client(&f.tcp, "ground").await;
    let r = subscribed(&g, vec!["zk2/lab/radio-a/radio.v1/**".to_owned()]).await;
    let get = answered(&g, PEERS_X, false, Duration::from_secs(8)).await;
    traffic(&o).await;
    tokio::time::sleep(SILENCE).await;
    let rx = g
        .liveliness()
        .get("zk2/lab/radio-a/**")
        .timeout(T)
        .await
        .expect("a liveliness get is sent");
    let mut tokens = 0;
    while rx.recv_async().await.is_ok() {
        tokens += 1;
    }
    // On the wire a zid is its bytes, the high zeros left out.
    let d_id = d.router.zid().to_le_bytes();
    let d_id = &d_id[..d_id.iter().rposition(|b| *b != 0).map_or(0, |i| i + 1)];
    Crossed {
        instance: t.carried(1, INSTANCE_ID),
        denied_sub: t.carried(1, NEEDLE),
        oper: t.carried(1, "oper"),
        beyond: t.carried(0, d_id),
        get,
        puts_oper: r.seen.puts("state/oper"),
        puts_denied: r.seen.puts("frames_total") + r.seen.puts("@stream/raw"),
        tokens,
    }
}

/// What §7 and §8 expect of a link router's block: with the trunk's policy,
/// no name of what the face denies crosses the face, and what crosses still
/// does; without it, the face denies the same and the names cross.
fn assert_trunk(with: &Crossed, without: &Crossed) {
    for c in [with, without] {
        assert!(c.get, "a GET crosses: {c:?}");
        assert!(
            c.puts_oper > 0 && c.oper > 0,
            "a crossing put crosses: {c:?}"
        );
        assert_eq!(c.puts_denied, 0, "the face denies its streams: {c:?}");
        assert_eq!(c.tokens, 0, "the face denies `@zk`: {c:?}");
    }
    assert_eq!(
        (with.instance, with.denied_sub),
        (0, 0),
        "with the trunk, no denied name crosses: {with:?}"
    );
    assert!(
        without.instance > 0 && without.denied_sub > 0,
        "without it, a denied declaration's name crosses: {without:?}"
    );
}

/// What a link router's plan and block hold of its trunk (link.v2 §2.23).
fn assert_trunk_planned(p: &AclPlan, text: &str) {
    let face = &p.faces[0];
    let trunk = face.trunk.as_ref().expect("the face's trunk");
    assert_eq!(trunk.link_protocols, ["tcp"]);
    assert_eq!(
        trunk.deny,
        face.deny.iter().map(link::reversed).collect::<Vec<_>>()
    );
    let s = p
        .subjects
        .iter()
        .find(|s| s.id == "trunk")
        .expect("the trunk's subject");
    assert_eq!(s.link_protocols, ["tcp"]);
    assert!(s.usernames.is_empty() && s.cert_common_names.is_empty());
    let policy = p
        .policies
        .iter()
        .find(|x| x.id == "trunk")
        .expect("the trunk's policy");
    assert_eq!(policy.subjects, ["trunk"]);
    assert_eq!(
        policy.rules,
        face.deny
            .iter()
            .map(|d| format!("trunk:{}", d.id))
            .collect::<Vec<_>>()
    );
    // A session over the trunk's protocol is the trunk's alone (§2.4).
    for s in p.subjects.iter().filter(|s| s.id != "trunk") {
        assert!(
            !s.link_protocols.is_empty() && s.link_protocols.iter().all(|x| x != "tcp"),
            "{s:?}"
        );
    }
    // A tool finds the block as planned, and one with no trunk's policy not.
    let c = check_text(&acl_plan_json5(p), p, text, None);
    assert!(
        c.comparison.findings.is_empty() && c.findings.is_empty(),
        "{:?} {:?}",
        c.comparison.findings,
        c.findings
    );
    let c = check_text(&acl_plan_json5(&without_trunk(p)), p, text, None);
    assert!(
        !c.comparison.findings.is_empty(),
        "a block with no trunk's policy is not the plan's"
    );
    // Under `deny` the plan is refused.
    let refused = plan_acl(
        &enrollment(),
        &contracts(),
        &AclOptions {
            default_permission: AclPermission::Deny,
            face_policy: Some(link::parse(text)),
            ..AclOptions::default()
        },
    )
    .expect_err("trunk_under_deny refuses the plan");
    assert!(
        refused.to_string().contains("trunk_under_deny"),
        "{refused}"
    );
}

/// link.v2 scenarios §7: a link router's face to a router of its own graph,
/// and its trunk. With the trunk's policy, no name of what the face denies
/// crosses the face; without it, the face denies the same and the names
/// cross (link.v2 §2.5, §2.23).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn v2_s7_a_link_routers_trunk() {
    let text = link_router("attach           = \"router\"\n");
    let p = plan_with(&text, &contracts(), AclPermission::Allow);
    // 1. The plan, and the block.
    assert!(matches!(p.faces[0].attach, link::AttachPlan::Router));
    assert!(p.gateway.is_none() && p.region_name.is_none());
    assert_trunk_planned(&p, &text);
    // Without a `[trunk]`, router to router is refused as in link.v1.
    let bare = V2_POLICY.replace(
        "attach           = \"client\"",
        "attach           = \"router\"",
    );
    let err = plan_acl(
        &enrollment(),
        &contracts(),
        &AclOptions {
            default_permission: AclPermission::Allow,
            face_policy: Some(link::parse(&bare)),
            ..AclOptions::default()
        },
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("router_attach"), "{err}");
    // 2. to 4. On routers.
    let with = across_routers(&acl_plan_json5(&p), "v2-s7", &[], &[]).await;
    let without = across_routers(
        &acl_plan_json5(&without_trunk(&p)),
        "v2-s7-control",
        &[],
        &[],
    )
    .await;
    assert_trunk(&with, &without);
}

/// link.v2 scenarios §8: a link router in a region its far router holds
/// south. The block names the region, the far router's gateway lists it,
/// and the trunk keeps the denied names off the face as in §7 (link.v2
/// §2.5, §2.23).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn v2_s8_a_far_router_holds_the_near_routers_region_south() {
    let text = link_router("attach           = \"north-region\"\nregion           = \"vehicle\"\n");
    let p = plan_with(&text, &contracts(), AclPermission::Allow);
    // 1. The plan, and the block.
    assert!(
        matches!(&p.faces[0].attach, link::AttachPlan::NorthRegion { region } if region == "vehicle")
    );
    assert!(p.gateway.is_none());
    assert_eq!(p.region_name.as_deref(), Some("vehicle"));
    assert!(acl_plan_json5(&p).contains("region_name: \"vehicle\","));
    assert_trunk_planned(&p, &text);
    // 2. to 4. On routers: C names the region as N does, and F holds it
    //    south.
    let near = [("region_name", "\"vehicle\"".to_owned())];
    let far = [(
        "gateway",
        "{ south: [{ filters: [{ modes: [\"peer\", \"client\"] }] }, \
         { filters: [{ region_names: [\"vehicle\"] }] }] }"
            .to_owned(),
    )];
    let with = across_routers(&acl_plan_json5(&p), "v2-s8", &near, &far).await;
    let without = across_routers(
        &acl_plan_json5(&without_trunk(&p)),
        "v2-s8-control",
        &near,
        &far,
    )
    .await;
    assert_trunk(&with, &without);
    assert_eq!(
        (with.beyond, without.beyond),
        (0, 0),
        "N hears of no router behind F"
    );
    // 5., 6. N lost its region's name: F takes it for a router of its own
    //    graph, and the check says so (#1269).
    let block = acl_plan_json5(&p);
    let lost = block.replace("region_name: \"vehicle\",\n", "");
    assert_ne!(lost, block);
    let c = check_text(&lost, &p, &text, None);
    assert!(c.findings.is_empty(), "{:?}", c.findings);
    let found: Vec<_> = c
        .comparison
        .findings
        .iter()
        .map(|f| (f.kind, f.planned.as_deref(), f.observed.as_deref()))
        .collect();
    assert_eq!(
        found,
        [(AclFindingKind::RegionNameDiffers, Some("vehicle"), None)]
    );
    let kept = check_text(&block, &p, &text, None);
    assert!(
        kept.comparison.findings.is_empty(),
        "{:?}",
        kept.comparison.findings
    );
    let crossed = across_routers(&lost, "v2-s8-lost", &near, &far).await;
    assert!(crossed.beyond > 0, "{crossed:?}");
}
