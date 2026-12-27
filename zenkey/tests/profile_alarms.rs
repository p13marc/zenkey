//! `spec/profiles/alarms/scenarios.md` §1–§7 (`alarms.v1`, #800, AB), one
//! test per section, named after it. §8–§10 are a tool's (#800, AC).
//!
//! Common setup, the text's: R1 is a router with timestamping on, a
//! router's default. The owner `lab/svc` implements `alarms.v1` through
//! [`ServiceBuilder::alarms_v1`], as a client of R1. S records every delivery
//! under `zk2/lab/svc/alarms.v1/**` (arrival on this host's monotonic
//! clock, key, kind, payload, stamp), with a consumer's subscription on the
//! alarms for their freshness; G GETs `zk2/lab/svc/alarms.v1/state/alarms/*`
//! as core S4 says, through a tool's consumer, its clock on the
//! deployment's word (every session here runs on one host). "Reads" is
//! `zenkey_model::alarms::Track` over S's deliveries of a key, and every
//! verdict is `zenkey_model::alarms`'s judges'.
//!
//! **The horizon.** §2 waits 905 s and §6 about 910 s at the contract's
//! 900 s: they run in the slow tier, `#[ignore]`d. Their fast variants run
//! the same owner code on a test's copy of the standard contract whose
//! `freshness.ttl_s` is 4, never published: [`ServiceBuilder::alarms_v1_with`]
//! takes the confirmation period from it, its heartbeat every 1.9 s, and S
//! reads that heartbeat with the copy. The fast variants check what the
//! owner sends, and the slow ones the verdicts at 900 s.
//!
//! **The heartbeat** (text 0.11, #978's F4): the contract uses
//! `freshness.v2`, so the owner never re-puts a firing alarm, and its
//! heartbeat covering `alarms.v1` vouches for it by a bit. H reads those
//! heartbeats raw. A put carries no Zenoh timestamp of the owner's: S's
//! deliveries arrive under R1's stamp, and the in-band stamp is what S
//! checks of them (core §4.3, S1).

mod common;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use common::{Beats, T, addr, client, config, eventually, eventually_some, router};
use zenkey::alarms::{
    self, Act, Alarms, Condition, FileRecord, Retired, Severity, Source, Startup,
};
use zenkey::consumer::{Consumer, Subscription};
use zenkey::model::alarms::{
    self as am, Alarm, Answer, Judged, Latest, Listing, Presence, Reading, Reason, Seed,
    SetVerdict, Track, Transition,
};
use zenkey::model::freshness::{ClockTrust, DEFAULT_DELTA, Observation, Verdict};
use zenkey::model::grammar::{InstanceId, ZkKey};
use zenkey::model::seed::Mark;
use zenkey::state::{Current, StateAnswer};
use zenkey::{Implementation, ServiceBuilder, ServiceConfig, presence};
use zenoh::sample::{Sample, SampleKind};
use zenoh::time::Timestamp;

/// The scenarios' jitter allowance on loopback.
const JITTER: Duration = Duration::from_millis(200);

/// The owner of `scenarios.md`'s conventions.
const SVC: &str = "lab/svc";

/// §3's tombstone window, which the scenario configures (core S3): any
/// window checks the rule, the default's 60 s as well.
const WINDOW: Duration = Duration::from_secs(5);

/// A's alert key (§2.2).
const A_KEY: &str = "a659f813308ad1da";

/// The alarms' resource, as a consumer names it.
const RES: &str = alarms::ALARMS;

/// The alarm A at `severity`: rule `link_down`, labels `{peer: r2, port:
/// eth0}`.
fn alarm_a(severity: Severity) -> Condition {
    Condition::new("link_down", severity, "link to r2 down on eth0")
        .label("peer", "r2")
        .label("port", "eth0")
}

/// The alarm B: rule `disk_full`, labels `{mount: /var}`.
fn alarm_b() -> Condition {
    Condition::new("disk_full", Severity::Warning, "/var is 97% full").label("mount", "/var")
}

/// The key of the alarm `alert_key` of `lab/svc`.
fn key_of(alert_key: &str) -> String {
    format!("zk2/{SVC}/alarms.v1/state/alarms/{alert_key}")
}

/// The heartbeat key covering `lab/svc`'s `alarms.v1`.
const HB_KEY: &str = "zk2/lab/svc/freshness.v2/stream/heartbeat/alarms.v1";

/// H: `lab/svc`'s heartbeats covering `alarms.v1`, read with `imp`.
async fn heartbeats(
    s: &zenoh::Session,
    imp: &Implementation,
) -> (zenoh::pubsub::Subscriber<()>, Beats) {
    let layout = zenkey::model::heartbeat::Layout::of(imp.contract());
    common::heartbeats(s, HB_KEY, layout).await
}

/// The ranks a heartbeat vouches for in `alarms.v1`'s one collection.
fn vouched(b: &common::Beat) -> Vec<u64> {
    b.hb.sections
        .first()
        .cloned()
        .flatten()
        .map(|s| s.members.vouched())
        .unwrap_or_default()
}

/// A test's copy of the standard contract, its `freshness.ttl_s` set to
/// `ttl_s`: never published, never in `spec/`.
fn fast(ttl_s: u64) -> Implementation {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/profiles/alarms/alarms.v1.toml");
    let standard = std::fs::read_to_string(&path).unwrap();
    let text = standard.replace(
        "\"freshness.ttl_s\" = 900",
        &format!("\"freshness.ttl_s\" = {ttl_s}"),
    );
    assert_ne!(text, standard, "the horizon is the standard's 900");
    let l = zenkey::model::contract::load_str(&text, path.parent().unwrap(), None);
    Implementation::new(l.contract.unwrap_or_else(|| panic!("{}", l.report)))
}

/// One delivery, as S records it.
#[derive(Debug, Clone)]
struct Rec {
    at: Instant,
    key: String,
    delete: bool,
    payload: Vec<u8>,
    stamp: Option<Timestamp>,
    inband: Option<zenkey::model::wire::Stamp>,
}

impl Rec {
    fn alert_key(&self) -> Option<&str> {
        self.key.split_once("/state/alarms/").map(|x| x.1)
    }

    fn is_instance(&self) -> bool {
        self.key.contains("/@zk/instance/")
    }

    fn doc(&self) -> Alarm {
        am::decode(&self.payload).expect("an alarms.v1 document")
    }
}

type Log = Arc<Mutex<Vec<Rec>>>;

fn snapshot(log: &Log) -> Vec<Rec> {
    log.lock().unwrap().clone()
}

fn push(log: &Log, x: &Sample) {
    log.lock().unwrap().push(Rec {
        at: Instant::now(),
        key: x.key_expr().as_str().to_owned(),
        delete: x.kind() == SampleKind::Delete,
        payload: common::record(x),
        stamp: x.timestamp().copied(),
        inband: common::inband(x),
    });
}

/// S's recording subscriber on the owner's alarms, and on its instance
/// tokens, into one log in arrival order.
struct Recorder {
    _data: zenoh::pubsub::Subscriber<()>,
    _tokens: zenoh::pubsub::Subscriber<()>,
    log: Log,
}

async fn record(s: &zenoh::Session) -> Recorder {
    let log: Log = Arc::default();
    let w = Arc::clone(&log);
    let data = s
        .declare_subscriber(format!("zk2/{SVC}/alarms.v1/**"))
        .callback(move |x: Sample| push(&w, &x))
        .await
        .unwrap();
    let w = Arc::clone(&log);
    let tokens = s
        .liveliness()
        .declare_subscriber(format!("zk2/{SVC}/@zk/instance/*"))
        .callback(move |x: Sample| {
            if x.kind() == SampleKind::Put {
                push(&w, &x);
            }
        })
        .await
        .unwrap();
    Recorder {
        _data: data,
        _tokens: tokens,
        log,
    }
}

/// S's deliveries of the alarm `alert_key`.
fn of(log: &[Rec], alert_key: &str) -> Vec<Rec> {
    log.iter()
        .filter(|r| r.alert_key() == Some(alert_key))
        .cloned()
        .collect()
}

/// S reads its deliveries of one key, in order (§2.6).
fn reads(recs: &[Rec]) -> Vec<Transition> {
    let mut t = Track::default();
    recs.iter()
        .map(|r| {
            if r.delete {
                t.apply(am::Sample::Delete)
            } else {
                match am::decode(&r.payload) {
                    Ok(a) => t.apply(am::Sample::Put(&a)),
                    Err(_) => t.apply(am::Sample::Unreadable),
                }
            }
        })
        .collect()
}

/// Waits until S holds at least `n` deliveries of `alert_key`; returns them.
async fn deliveries(log: &Log, alert_key: &str, n: usize) -> Vec<Rec> {
    eventually(&format!("{n} deliveries of {alert_key}"), || async {
        of(&log.lock().unwrap(), alert_key).len() >= n
    })
    .await;
    of(&snapshot(log), alert_key)
}

/// Waits for the moment S sees a new instance token, past the first `n`
/// deliveries in its log, polling every millisecond: "before the new
/// instance token" is observed by a GET made then (§2.9, scenarios §5,
/// text 0.5, F-135), as core §8.2 observes "before the tokens". The order
/// of S's receipts against the token is not the owner's: S hears a put and
/// a token on two subscriptions, as different messages with no order kept
/// between them.
async fn at_new_token(log: &Log, n: usize) {
    let deadline = Instant::now() + common::SETTLE;
    while !snapshot(log)[n..].iter().any(Rec::is_instance) {
        assert!(Instant::now() < deadline, "never: the new instance token");
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
}

/// A tool's consumer of `lab/svc`'s `alarms.v1`, on the standard contract.
fn reader(s: &zenoh::Session) -> Consumer {
    reader_of(s, &alarms::implementation())
}

/// A tool's consumer of `lab/svc`'s `alarms.v1` on `imp`'s revision: a
/// heartbeat's tag is its covered revision's, so S reads a test copy's
/// heartbeats with that copy (`freshness.v2` §2.5).
fn reader_of(s: &zenoh::Session, imp: &Implementation) -> Consumer {
    Consumer::for_tool(s, imp.shared_contract(), &[SVC], &Default::default()).unwrap()
}

/// Waits until the owner's session sees S's subscription, so that its
/// first put of an alarm, on a publisher declared at the raise, is not
/// filtered out before it (zenoh's write-side filtering).
async fn seen_by(owner: &zenoh::Session) {
    let p = owner
        .declare_publisher(key_of("0000000000000000"))
        .await
        .unwrap();
    eventually("S's subscription reaches the owner", || async {
        p.matching_status().await.unwrap().matching()
    })
    .await;
}

/// An owner at `cfg`'s address implementing `imp` from `startup`, not
/// started.
async fn owner(
    s: &zenoh::Session,
    cfg: ServiceConfig,
    imp: Implementation,
    startup: Startup,
) -> (ServiceBuilder, Alarms) {
    let mut b = ServiceBuilder::new(s, cfg);
    let a = b.alarms_v1_with(imp, startup).await.unwrap();
    (b, a)
}

/// What the owner's descriptor states of its instance (core §3.3): its
/// `meta.zid`, whose stamps are its own, and its `run`, under which it
/// answers a GET (§2.14 step 5).
#[derive(Debug, Clone)]
struct Described {
    zid: String,
    run: Option<String>,
}

/// The owner's presence as a tool reads it (§2.13): its instance token and
/// descriptor, waiting for the token (a start returns before its
/// declarations reach R1), and what the descriptor states of it.
async fn presence_of(tool: &zenoh::Session, want: Option<&InstanceId>) -> (Presence, Described) {
    let instance = || async {
        presence::tokens(tool, &format!("zk2/{SVC}/@zk/**"), T)
            .await
            .unwrap()
            .into_iter()
            .find_map(|k| match k {
                ZkKey::Instance { instance, .. } if want.is_none_or(|w| *w == instance) => {
                    Some(instance)
                }
                _ => None,
            })
    };
    // The instance the poll found, never a second read: under load a
    // second liveliness read can come back without the token.
    let instance = eventually_some("the owner's instance token", instance).await;
    let d = presence::descriptor(tool, &addr(SVC), &instance, T)
        .await
        .unwrap()
        .into_descriptor()
        .unwrap();
    let described = Described {
        zid: d.meta["zid"].as_str().unwrap().to_owned(),
        run: d.run.clone(),
    };
    let p = Presence::Present(
        d.interfaces
            .iter()
            .find(|e| e.iface == "alarms.v1")
            .map_or(Listing::NotListed, |e| Listing::Listed { token: e.token }),
    );
    (p, described)
}

/// G's S4 GET of the owner's alarms.
async fn get(c: &Consumer) -> StateAnswer {
    c.get_answer(RES, None, T).await.unwrap()
}

/// G's reply for the key of `alert_key`.
fn reply<'a>(a: &'a StateAnswer, alert_key: &str) -> Option<&'a Current> {
    a.current.iter().find(|c| c.key() == key_of(alert_key))
}

/// The latest sample of a reply, as §2.14 reads it.
fn latest_of(c: &Current) -> Latest {
    match c {
        Current::Deleted { .. } => Latest::Deleted,
        Current::Value { sample, .. } => match am::decode(&sample.payload().to_bytes()) {
            Ok(a) if a.state == am::State::Firing => Latest::Firing,
            Ok(_) => Latest::Resolved,
            Err(_) => Latest::Undecodable,
        },
    }
}

/// The deployment's word for G's clock (`freshness.v1` §2.6, ground 1).
const TRUSTED: ClockTrust = ClockTrust::Trusted {
    delta: DEFAULT_DELTA,
};

/// G judges its reply for `alert_key` (§2.14): §5's first question and
/// its last.
/// The run of the snapshot G's answer listed `key` in: the run its
/// instance answered under (core §7.5); `None` for a per-key reply.
fn snapshot_run(a: &StateAnswer, key: &str) -> Option<String> {
    a.snapshots
        .iter()
        .rev()
        .find(|h| {
            key.strip_prefix(h.key.as_str())
                .is_some_and(|r| r.is_empty() || r.starts_with('/'))
        })
        .map(|h| h.run.to_string())
}

fn judge_g(
    a: &StateAnswer,
    alert_key: &str,
    presence: Presence,
    owner: &Described,
) -> (Judged, Judged) {
    let c = reply(a, alert_key).expect("a reply for the key");
    let obs = [c.freshness(TRUSTED)];
    // §2.14 step 5 (text 0.14): a snapshot's entry is attributed by the
    // snapshot's run against the run the descriptor states, a per-key
    // reply by its stamp against `meta.zid`.
    let previous_instance = match snapshot_run(a, c.key()) {
        Some(run) => owner.run.as_ref().is_some_and(|stated| *stated != run),
        None => c.clock().is_some_and(|id| id != owner.zid),
    };
    let r = Reading {
        presence,
        observations: &obs,
        latest: Some(latest_of(c)),
        previous_instance,
        held_whole: false,
        left_out: false,
    };
    (am::firing(&r), am::stale_firing(&r))
}

/// S judges its deliveries of `alert_key` (§2.14): its subscription's age
/// of the key, and its latest delivery.
fn judge_s(
    sub: &Subscription,
    log: &[Rec],
    alert_key: &str,
    presence: Presence,
    zid: &str,
) -> (Judged, Judged) {
    let recs = of(log, alert_key);
    let last = recs.last().expect("a delivery of the key");
    let obs: [Observation; 1] = [sub.freshness(&key_of(alert_key))];
    let latest = if last.delete {
        Latest::Deleted
    } else {
        match am::decode(&last.payload) {
            Ok(a) if a.state == am::State::Firing => Latest::Firing,
            Ok(_) => Latest::Resolved,
            Err(_) => Latest::Undecodable,
        }
    };
    // §2.14 step 5 (text 0.11): a freshness.v2 owner's put carries no
    // stamp of its own, so S's delivery is unattributable.
    let _ = zid;
    let r = Reading {
        presence,
        observations: &obs,
        latest: Some(latest),
        previous_instance: false,
        held_whole: false,
        left_out: false,
    };
    (am::firing(&r), am::stale_firing(&r))
}

fn pair(j: Judged) -> (Answer, Reason) {
    (j.answer, j.reason)
}

/// Milliseconds since the Unix epoch, on this host's clock.
fn now_ms() -> u64 {
    u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap()
}

/// §1: nothing firing, then A raised, put whole and answered by GET; a
/// duplicate observation puts nothing, and no second key appears.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s1_raise() {
    let (_r1, ep) = router(None).await;
    let os = client(&ep).await;
    let rs = client(&ep).await;
    let owner_zid = os.zid().to_string();
    let s = record(&rs).await;
    let g = reader(&rs);

    // 1. Nothing firing: G's GET ends at its final reply with no value.
    let (b, a) = owner(
        &os,
        config(SVC),
        alarms::implementation(),
        Startup::default(),
    )
    .await;
    assert_eq!(a.max_alarms(), 256);
    assert_eq!(a.adoption().source, Source::Nothing);
    let svc = b.start().await.unwrap();
    let (presence, owner_said) = presence_of(&rs, None).await;
    assert_eq!(owner_said.zid, owner_zid);
    assert_eq!(presence, Presence::Present(Listing::Listed { token: true }));
    let first = get(&g).await;
    assert!(first.complete, "at its final reply (core S2)");
    assert!(first.current.is_empty(), "no value: {:?}", first.current);
    let set = am::owner_set(presence, Some(Seed::Complete { members: 0 }), None);
    assert_eq!(
        (set.verdict, set.reason),
        (SetVerdict::Unobservable, Reason::NoMember),
        "an empty reply set alone is no verdict (core O5)"
    );

    // 2. A raised.
    seen_by(&os).await;
    let before = now_ms();
    let done = a.raise(alarm_a(Severity::Warning)).await.unwrap();
    assert_eq!((done.alert_key.as_str(), done.act), (A_KEY, Act::Raised));
    let recs = deliveries(&s.log, A_KEY, 1).await;
    let put = &recs[0];
    assert!(!put.delete);
    assert!(put.inband.is_some(), "its in-band stamp (core S1)");
    assert!(
        put.stamp
            .is_none_or(|t| t.get_id().to_string() != owner_zid),
        "no Zenoh timestamp of the owner's (freshness.v2 §2.4): {:?}",
        put.stamp
    );
    let doc = put.doc();
    assert_eq!(doc, done.document);
    assert_eq!(
        (doc.state, doc.severity, doc.observed_at_ms),
        (am::State::Firing, Severity::Warning, None)
    );
    assert!(
        doc.timestamp >= before.saturating_sub(1000) && doc.timestamp <= now_ms() + 1000,
        "within 1 s of the step: {} against {before}",
        doc.timestamp
    );
    assert_eq!(reads(&recs), [Transition::Raised]);
    let answer = get(&g).await;
    let c = reply(&answer, A_KEY).expect("G's reply holds A");
    let Current::Value { sample, .. } = c else {
        panic!("a value: {c:?}")
    };
    assert_eq!(am::decode(&sample.payload().to_bytes()).unwrap(), doc);
    assert_eq!(
        answer.mark(c),
        put.inband.map(Mark::InBand),
        "under the put's in-band stamp (core S2)"
    );
    // freshness.v2 0.7 §2.6 (#977's E3): the snapshot's entry carries its
    // confirmation, which the consumer stamps on the owner's clock, named
    // by its address: a snapshot carries no zid.
    assert_eq!(
        c.clock(),
        Some(zenkey::inband::owner_clock(c.key()).to_string()),
        "the entry carries its confirmation, the owner's clock (freshness.v2 §2.6)"
    );
    // alarms.v1 0.14 scenarios §1 step 2: a snapshot under the run the
    // owner's descriptor states (core §3.3).
    assert!(owner_said.run.is_some(), "the descriptor states its run");
    assert_eq!(
        snapshot_run(&answer, c.key()),
        owner_said.run,
        "G's answer for A is a snapshot under the descriptor's run"
    );
    let (firing, stale) = judge_g(&answer, A_KEY, presence, &owner_said);
    assert_eq!(pair(firing), (Answer::Yes, Reason::Firing));
    assert_eq!(pair(stale), (Answer::No, Reason::Fresh));

    // 3. The same condition again, its labels given in another order.
    let again = Condition::new("link_down", Severity::Warning, "link to r2 down on eth0")
        .label("port", "eth0")
        .label("peer", "r2");
    let done = a.raise(again).await.unwrap();
    assert_eq!((done.alert_key.as_str(), done.act), (A_KEY, Act::Unchanged));
    tokio::time::sleep(Duration::from_secs(1)).await;
    let log = snapshot(&s.log);
    let recs = of(&log, A_KEY);
    assert!(
        reads(&recs)[1..]
            .iter()
            .all(|t| *t == Transition::Confirmed),
        "nothing, or the same document: {recs:?}"
    );
    let keys: std::collections::BTreeSet<&str> = log.iter().filter_map(Rec::alert_key).collect();
    assert_eq!(
        keys.into_iter().collect::<Vec<_>>(),
        [A_KEY],
        "no second key"
    );
    assert_eq!(a.held().await.len(), 1);
    svc.close().await.unwrap();
}

/// §2 on `imp`: an escalation, a refresh, then nothing for `quiet`, past
/// the horizon: no re-put, a heartbeat at most `bound` apart vouching for
/// A, and S judging A firing at the end.
async fn escalate_refresh_confirm(imp: Implementation, quiet: Duration, bound: Duration) {
    let (_r1, ep) = router(None).await;
    let os = client(&ep).await;
    let rs = client(&ep).await;
    let s = record(&rs).await;
    let (_h, beats) = heartbeats(&rs, &imp).await;
    let tag = zenkey::model::heartbeat::Layout::of(imp.contract()).tag;
    let g = reader_of(&rs, &imp);
    let sub = g.subscribe(RES, |_| {}).await.unwrap();
    let (b, a) = owner(&os, config(SVC), imp, Startup::default()).await;
    let svc = b.start().await.unwrap();
    let (presence, owner_said) = presence_of(&rs, None).await;
    seen_by(&os).await;
    let t0 = a
        .raise(alarm_a(Severity::Warning))
        .await
        .unwrap()
        .document
        .timestamp;
    deliveries(&s.log, A_KEY, 1).await;

    // 1. Escalated to critical.
    let done = a.raise(alarm_a(Severity::Critical)).await.unwrap();
    assert_eq!(done.act, Act::Escalated);
    let recs = deliveries(&s.log, A_KEY, 2).await;
    let escalated = recs[1].doc();
    assert_eq!(escalated.severity, Severity::Critical);
    assert!(escalated.timestamp > t0, "a new timestamp, later than t0");
    assert_eq!(escalated.observed_at_ms, None);
    assert_eq!(reads(&recs), [Transition::Raised, Transition::Escalated]);

    // 2. Refreshed: the summary changes, and a host-scoped label comes.
    let refresh = Condition::new(
        "link_down",
        Severity::Critical,
        "link to r2 down on eth0, 3 retries",
    )
    .label("peer", "r2")
    .label("port", "eth0")
    .label("host.id", "h-3fa9c2d41b7e");
    assert_eq!(refresh.alert_key(), A_KEY, "host.id is host-scoped (§2.2)");
    let done = a.raise(refresh).await.unwrap();
    assert_eq!((done.alert_key.as_str(), done.act), (A_KEY, Act::Refreshed));
    let recs = deliveries(&s.log, A_KEY, 3).await;
    let refreshed = recs[2].doc();
    assert_eq!(
        refreshed.timestamp, escalated.timestamp,
        "the timestamp kept"
    );
    assert!(
        refreshed
            .observed_at_ms
            .is_some_and(|o| o >= refreshed.timestamp)
    );
    assert_eq!(reads(&recs)[2], Transition::Refreshed);
    let refreshed_at = recs[2].at;

    // 3. Nothing for `quiet`, past the horizon: no re-put; the heartbeat
    // vouches for A at most `bound` apart (`freshness.v2` §2.4), and S
    // judges A firing.
    let end = refreshed_at + quiet;
    tokio::time::sleep_until(end.into()).await;
    let recs = of(&snapshot(&s.log), A_KEY);
    assert_eq!(recs.len(), 3, "never re-put: {recs:#?}");
    let seen = common::assert_cadence(&beats, refreshed_at, end, bound, JITTER, tag);
    assert!(
        seen.iter().all(|b| vouched(b) == [0]),
        "each vouches for A, the one firing alarm"
    );
    // At the contract's own horizon, the copy's 4 s or the standard's 900 s.
    let j = g.freshness(RES, &[sub.freshness(&key_of(A_KEY))]).unwrap();
    assert_eq!(j.verdict, Verdict::Fresh, "past the horizon: {j:?}");
    let (firing, _) = judge_s(&sub, &snapshot(&s.log), A_KEY, presence, &owner_said.zid);
    assert_eq!(pair(firing), (Answer::Yes, Reason::Firing));
    svc.close().await.unwrap();
}

/// §2, fast: the contract's ttl 4 s, so a heartbeat every 1.9 s.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s2_escalate_refresh_and_confirm() {
    escalate_refresh_confirm(fast(4), Duration::from_secs(7), Duration::from_secs(2)).await;
}

/// §2 at the standard contract: 905 s of nothing, a heartbeat every 450 s.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "slow tier: §2 waits 905 s at the contract's 900 s horizon"]
async fn s2_escalate_refresh_and_confirm_at_900_s() {
    escalate_refresh_confirm(
        alarms::implementation(),
        Duration::from_secs(905),
        Duration::from_secs(450),
    )
    .await;
}

/// §3: a resolve is a resolved put, then a delete within 1 s; G reads the
/// delete as a `reply_del` within the window, and nothing after it. The
/// owner's tombstone window is the scenario's 5 s (core S3).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s3_resolve_then_delete() {
    let (_r1, ep) = router(None).await;
    let os = client(&ep).await;
    let rs = client(&ep).await;
    let owner_zid = os.zid().to_string();
    let s = record(&rs).await;
    let g = reader(&rs);
    let mut cfg = config(SVC);
    cfg.tombstone_window_s = Some(WINDOW.as_secs());
    let (b, a) = owner(&os, cfg, alarms::implementation(), Startup::default()).await;
    let svc = b.start().await.unwrap();
    let (presence, owner_said) = presence_of(&rs, None).await;
    seen_by(&os).await;
    let raised = a.raise(alarm_a(Severity::Warning)).await.unwrap().document;
    deliveries(&s.log, A_KEY, 1).await;

    // 1. Resolved.
    let before = now_ms();
    let done = a.resolve(A_KEY).await.unwrap().expect("A held");
    assert_eq!(done.act, Act::Resolved);
    let recs = deliveries(&s.log, A_KEY, 3).await;
    let resolved = recs[1].doc();
    assert!(!recs[1].delete && recs[2].delete);
    assert_eq!(resolved.state, am::State::Resolved);
    assert!(resolved.timestamp > raised.timestamp, "a new timestamp");
    assert_eq!(resolved.observed_at_ms, None);
    assert!(
        recs[2].at - recs[1].at <= Duration::from_secs(1),
        "the delete within 1 s: {:?}",
        recs[2].at - recs[1].at
    );
    assert_eq!(
        reads(&recs),
        [
            Transition::Raised,
            Transition::Resolved,
            Transition::Retired
        ]
    );
    assert!(a.held().await.is_empty());
    assert!(a.resolve(A_KEY).await.unwrap().is_none(), "nothing held");

    // 2. Within 1 s of the delete: a tombstone in the owner's snapshot, with
    // the delete's in-band stamp and no confirmation (core S2, §7.5: a
    // tombstone's is 0; #977's E3).
    let answer = get(&g).await;
    let c = reply(&answer, A_KEY).expect("a reply for A");
    assert!(matches!(c, Current::Deleted { .. }), "{c:?}");
    assert_eq!(
        answer.mark(c),
        recs[2].inband.map(Mark::InBand),
        "the delete's in-band stamp (core S3)"
    );
    assert!(
        recs[2]
            .stamp
            .is_none_or(|t| t.get_id().to_string() != owner_zid),
        "the delete carries no Zenoh timestamp of the owner's (core §4.3's table): {:?}",
        recs[2].stamp
    );
    assert_eq!(c.timestamp(), None, "a tombstone carries no confirmation");
    let _ = before;
    let (firing, _) = judge_g(&answer, A_KEY, presence, &owner_said);
    assert_eq!(pair(firing), (Answer::No, Reason::Deleted));

    // 3. 10 s after it, past the 5 s window: nothing for the key.
    tokio::time::sleep_until((recs[2].at + WINDOW + Duration::from_secs(5)).into()).await;
    let answer = get(&g).await;
    assert!(answer.complete);
    assert!(reply(&answer, A_KEY).is_none(), "{:?}", answer.current);
    svc.close().await.unwrap();
}

/// §4: a re-raise after a resolve, on the same key, later than the
/// resolve.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s4_re_raise() {
    let (_r1, ep) = router(None).await;
    let os = client(&ep).await;
    let rs = client(&ep).await;
    let s = record(&rs).await;
    let (b, a) = owner(
        &os,
        config(SVC),
        alarms::implementation(),
        Startup::default(),
    )
    .await;
    let svc = b.start().await.unwrap();
    presence_of(&rs, None).await;
    seen_by(&os).await;
    a.raise(alarm_a(Severity::Warning)).await.unwrap();
    let resolved = a.resolve(A_KEY).await.unwrap().unwrap().document;
    deliveries(&s.log, A_KEY, 3).await;

    let done = a.raise(alarm_a(Severity::Warning)).await.unwrap();
    assert_eq!(done.act, Act::Raised);
    let recs = deliveries(&s.log, A_KEY, 4).await;
    let again = recs[3].doc();
    assert_eq!(again.state, am::State::Firing);
    assert!(
        again.timestamp > resolved.timestamp,
        "later than the resolve's"
    );
    assert_eq!(
        reads(&recs),
        [
            Transition::Raised,
            Transition::Resolved,
            Transition::Retired,
            Transition::Raised
        ]
    );
    svc.close().await.unwrap();
}

/// §5: a restart adopts from its record. The kept alarms are put again by
/// the new instance before its instance token and before any GET answers
/// them — a GET the moment S sees the token answers them under the new
/// instance's stamps, and a `reply_del` for each key it retired (text 0.5,
/// F-135); a resolved document and a phantom are deleted; an alarm whose
/// condition cleared while the owner was down is resolved at its first
/// evaluation.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s5_a_restart_mid_incident() {
    let (_r1, ep) = router(None).await;
    let rs = client(&ep).await;
    let s = record(&rs).await;
    let g = reader(&rs);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("alarms.json");
    let startup = || Startup::default().with_record(Arc::new(FileRecord::new(&path)));

    // Setup: A firing at critical since t0, and B firing.
    let os = client(&ep).await;
    let (b, a) = owner(&os, config(SVC), alarms::implementation(), startup()).await;
    let svc = b.start().await.unwrap();
    presence_of(&rs, None).await;
    seen_by(&os).await;
    let a_doc = a.raise(alarm_a(Severity::Critical)).await.unwrap().document;
    let b_raised = a.raise(alarm_b()).await.unwrap();
    let (b_key, b_doc) = (b_raised.alert_key, b_raised.document);
    deliveries(&s.log, A_KEY, 1).await;
    deliveries(&s.log, &b_key, 1).await;

    // 1. The process ends without closing; S listens 3 s.
    drop(a);
    drop(svc);
    os.close().await.unwrap();
    tokio::time::sleep(Duration::from_secs(3)).await;
    let before = snapshot(&s.log);
    assert!(
        before
            .iter()
            .filter(|r| r.alert_key().is_some())
            .all(|r| !r.delete && r.doc().state == am::State::Firing),
        "no delete and no resolved put (§2.9)"
    );

    // The record, and the two documents a test writes into it.
    let mut file: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let mut held: Vec<&str> = file["alarms"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    held.sort_unstable();
    let mut want = vec![A_KEY, b_key.as_str()];
    want.sort_unstable();
    assert_eq!(held, want, "the record holds A and B");
    let r_doc = serde_json::json!({
        "timestamp": a_doc.timestamp - 60_000, "rule": "fan_failed", "severity": "warning",
        "state": "resolved", "summary": "fan 2 stopped"
    });
    let r_key = am::derive("fan_failed", []).key;
    let p_key = "0000000000000001";
    file["alarms"][&r_key] = r_doc;
    file["alarms"][p_key] = serde_json::to_value(&a_doc).unwrap();
    std::fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();

    // 2. B's condition clears while the owner is down. 3. It restarts, in
    // a new process, so a new session, and evaluates its rules once.
    let os = client(&ep).await;
    let new_zid = os.zid().to_string();
    let (b, a) = owner(&os, config(SVC), alarms::implementation(), startup()).await;
    let adoption = a.adoption();
    assert_eq!(adoption.source, Source::Record);
    let mut adopted = adoption.adopted.clone();
    adopted.sort();
    let mut want = vec![A_KEY.to_owned(), b_key.clone()];
    want.sort();
    assert_eq!(adopted, want);
    let mut retired = adoption.retired.clone();
    retired.sort_by(|x, y| x.0.cmp(&y.0));
    let mut want_retired = vec![
        (p_key.to_owned(), Retired::Phantom),
        (r_key.clone(), Retired::Resolved),
    ];
    want_retired.sort_by(|x, y| x.0.cmp(&y.0));
    assert_eq!(retired, want_retired);
    assert!(adoption.resolved.is_empty() && adoption.over_bound.is_empty());
    let svc = b.start().await.unwrap();
    let instance = svc.instance().clone();

    // G GETs the moment S sees the new instance token (the SHOULD, as core
    // §8.2 observes it): snapshots under the new instance's run listing A
    // firing, t0 kept, and B, unchanged, each put again under that run,
    // and a tombstone of R's key and of P's, which it deleted before its
    // token (text 0.14).
    at_new_token(&s.log, before.len()).await;
    let at_token = get(&g).await;
    assert!(
        at_token.complete,
        "the GET at the token ran to its final reply"
    );
    let new_run = svc.minter().run().to_string();
    for (k, doc) in [(A_KEY, &a_doc), (b_key.as_str(), &b_doc)] {
        let c = reply(&at_token, k).unwrap_or_else(|| panic!("{k} answered at the token"));
        let Current::Value { sample, .. } = c else {
            panic!("{k}: a value at the token, not {c:?}")
        };
        assert_eq!(
            &am::decode(&sample.payload().to_bytes()).unwrap(),
            doc,
            "{k} unchanged, its timestamp kept"
        );
        // freshness.v2 §2.6 (#977's E3): the snapshot's confirmation, on
        // the owner's clock named by its address.
        assert_eq!(
            c.clock(),
            Some(zenkey::inband::owner_clock(c.key()).to_string()),
            "{k}: its confirmation, the owner's clock"
        );
        assert_eq!(
            snapshot_run(&at_token, c.key()).as_deref(),
            Some(new_run.as_str()),
            "{k}: in a snapshot under the new instance's run"
        );
        assert!(
            matches!(at_token.mark(c), Some(Mark::InBand(s)) if s.run == svc.minter().run()),
            "{k}: put again under that run"
        );
    }
    for k in [r_key.as_str(), p_key] {
        let c = reply(&at_token, k).unwrap_or_else(|| panic!("{k}: a reply_del at the token"));
        assert!(matches!(c, Current::Deleted { .. }), "{k}: {c:?}");
        assert!(
            matches!(at_token.mark(c), Some(Mark::InBand(s)) if s.run == svc.minter().run()),
            "{k}'s delete stamped in band by the new instance's run"
        );
        assert_eq!(
            c.clock(),
            None,
            "{k}'s tombstone carries no confirmation (core §7.5; #977's E3)"
        );
    }

    // The first evaluation: A still holds, B's condition is clear.
    assert_eq!(
        a.raise(alarm_a(Severity::Critical)).await.unwrap().act,
        Act::Unchanged
    );
    assert_eq!(a.resolve(&b_key).await.unwrap().unwrap().act, Act::Resolved);

    // What S received, listed without an order against the token (F-135):
    // A unchanged under the new instance's stamp id, the deletes of R's and
    // P's keys, B's put, then B's resolved put and delete.
    deliveries(&s.log, &b_key, 4).await;
    let after = snapshot(&s.log)[before.len()..].to_vec();
    let a_put = after
        .iter()
        .find(|r| r.alert_key() == Some(A_KEY))
        .expect("A put again");
    assert_eq!(a_put.doc(), a_doc, "unchanged, t0 kept");
    assert_eq!(
        a_put.inband.map(|s| s.run),
        Some(svc.minter().run()),
        "under the new instance's run"
    );
    let all = snapshot(&s.log);
    assert_eq!(
        reads(&of(&all, A_KEY)),
        [Transition::Raised, Transition::Confirmed]
    );
    assert_eq!(reads(&of(&all, &r_key)), [Transition::Retired]);
    assert_eq!(reads(&of(&all, p_key)), [Transition::Retired]);
    assert_eq!(
        reads(&of(&all, &b_key)),
        [
            Transition::Raised,
            Transition::Confirmed,
            Transition::Resolved,
            Transition::Retired
        ]
    );

    // 4. G: A in a snapshot under the new instance's run, which its
    // descriptor states as `run` (§2.14 step 5, text 0.14).
    let (presence, owner_said) = presence_of(&rs, Some(&instance)).await;
    assert_eq!(owner_said.zid, new_zid);
    assert_eq!(
        owner_said.run.as_deref(),
        Some(new_run.as_str()),
        "the new instance's descriptor states its run"
    );
    assert_eq!(
        snapshot_run(&at_token, &key_of(A_KEY)),
        owner_said.run,
        "3. the snapshots at the token are under the run the descriptor states"
    );
    let answer = get(&g).await;
    let c = reply(&answer, A_KEY).expect("A answered");
    assert_eq!(
        c.clock(),
        Some(zenkey::inband::owner_clock(c.key()).to_string()),
        "its confirmation, on the owner's clock (freshness.v2 §2.6)"
    );
    assert_eq!(
        snapshot_run(&answer, c.key()),
        owner_said.run,
        "A's snapshot is under the run the descriptor states"
    );
    let (firing, _) = judge_g(&answer, A_KEY, presence, &owner_said);
    assert_eq!(
        pair(firing),
        (Answer::Yes, Reason::Firing),
        "never previous_instance"
    );
    let record = FileRecord::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let kept: Vec<&str> = record.iter().map(|k| k.alert_key.as_str()).collect();
    assert_eq!(kept, [A_KEY], "the record holds what the instance holds");
    svc.close().await.unwrap();
}

/// §6 on `imp`: the owner stops confirming A and keeps its tokens; for
/// `quiet` after the last heartbeat that vouched for A, S receives no put
/// of it, and its heartbeats with A's bit clear; G's GET still answers it,
/// under that last confirmation. Returns S's subscription and log, G's
/// consumer, the owner's presence and descriptor, the heartbeats, and what keeps
/// the bus up.
async fn stops_confirming(
    imp: Implementation,
    quiet: Duration,
) -> (
    impl Sized,
    Subscription,
    Vec<Rec>,
    Consumer,
    Presence,
    Described,
    Alarms,
    Beats,
) {
    let (r1, ep) = router(None).await;
    let os = client(&ep).await;
    let rs = client(&ep).await;
    let s = record(&rs).await;
    let (h, beats) = heartbeats(&rs, &imp).await;
    let g = reader_of(&rs, &imp);
    let sub = g.subscribe(RES, |_| {}).await.unwrap();
    let (b, a) = owner(&os, config(SVC), imp, Startup::default()).await;
    let svc = b.start().await.unwrap();
    let (presence, owner_said) = presence_of(&rs, None).await;
    seen_by(&os).await;
    a.raise(alarm_a(Severity::Warning)).await.unwrap();
    deliveries(&s.log, A_KEY, 1).await;
    assert_eq!(a.is_confirming(A_KEY).await, Some(true));

    eventually("a heartbeat vouches for A", || async {
        beats.lock().unwrap().iter().any(|b| vouched(b) == [0])
    })
    .await;

    // 1. Its evaluation of A's rule stops, and so does its heartbeat's
    // vouching for A.
    assert!(a.set_confirming(A_KEY, false).await);
    assert_eq!(a.is_confirming(A_KEY).await, Some(false));
    let cleared = Instant::now();
    let before = of(&snapshot(&s.log), A_KEY);
    let last = beats
        .lock()
        .unwrap()
        .iter()
        .filter(|b| b.at <= cleared && vouched(b) == [0])
        .map(|b| b.at)
        .max()
        .expect("a heartbeat vouched for A");
    let confirmed = reply(&get(&g).await, A_KEY)
        .and_then(Current::timestamp)
        .expect("its last confirmation");
    tokio::time::sleep_until((last + quiet).into()).await;
    let log = snapshot(&s.log);
    assert_eq!(of(&log, A_KEY).len(), before.len(), "no put of A");
    let after: Vec<common::Beat> = beats
        .lock()
        .unwrap()
        .iter()
        .filter(|b| b.at > cleared + JITTER)
        .cloned()
        .collect();
    assert!(!after.is_empty(), "its heartbeats go on");
    assert!(
        after.iter().all(|b| vouched(b).is_empty()),
        "each with A's bit clear"
    );
    // Read until it is seen: under load one liveliness read comes back
    // without a token that is held (#1028).
    let tokens = eventually_some("its instance token held", || async {
        let tokens = presence::tokens(&rs, &format!("zk2/{SVC}/@zk/instance/*"), T)
            .await
            .unwrap();
        (!tokens.is_empty()).then_some(tokens)
    })
    .await;
    assert_eq!(tokens.len(), 1, "its instance token held");
    let answer = get(&g).await;
    let c = reply(&answer, A_KEY).expect("its GETs still answer A");
    assert!(
        c.timestamp().is_some_and(|t| t <= confirmed),
        "under its last confirmation, not a newer one"
    );
    (
        (r1, os, rs, s, svc, h),
        sub,
        log,
        g,
        presence,
        owner_said,
        a,
        beats,
    )
}

/// §6, fast: the contract's ttl 4 s; no confirmation of A for six of its
/// heartbeat periods, and its confirmation back on, the next heartbeat
/// vouches for it again, with no put.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s6_a_hung_owner_goes_stale() {
    let (bus, sub, log, g, _presence, _zid, a, beats) =
        stops_confirming(fast(4), Duration::from_secs(12)).await;
    // At the copy's horizon, 4 s: stale (§2.14's judges read 900 s, the
    // standard's, which the slow variant checks).
    let j = g.freshness(RES, &[sub.freshness(&key_of(A_KEY))]).unwrap();
    assert_eq!(j.verdict, Verdict::Stale, "{j:?}");
    // Its evaluation back: the next heartbeat vouches for A.
    let held = reply(&get(&g).await, A_KEY)
        .and_then(Current::timestamp)
        .expect("stamped");
    assert!(a.set_confirming(A_KEY, true).await);
    let start = Instant::now();
    eventually("A confirmed again", || async {
        beats
            .lock()
            .unwrap()
            .iter()
            .any(|b| b.at > start && vouched(b) == [0])
    })
    .await;
    assert!(
        start.elapsed() < Duration::from_secs(2) + JITTER,
        "at the next heartbeat: {:?}",
        start.elapsed()
    );
    eventually("G's reply carries the new confirmation", || async {
        reply(&get(&g).await, A_KEY)
            .and_then(Current::timestamp)
            .is_some_and(|t| t > held)
    })
    .await;
    assert_eq!(
        of(&log, A_KEY).len(),
        1,
        "no put of A: its heartbeat confirms it"
    );
    drop(bus);
}

/// §6 at the standard contract: 905 s after S's last delivery of A, S and
/// G judge it stale, never firing now and never resolved.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "slow tier: §6 waits 905 s at the contract's 900 s horizon"]
async fn s6_a_hung_owner_goes_stale_at_900_s() {
    let (bus, sub, log, g, presence, owner_said, _a, _beats) =
        stops_confirming(alarms::implementation(), Duration::from_secs(905)).await;
    // 2. S judges.
    let (firing, stale) = judge_s(&sub, &log, A_KEY, presence, &owner_said.zid);
    assert_eq!(pair(firing), (Answer::Unobservable, Reason::Stale));
    assert_eq!(pair(stale), (Answer::Yes, Reason::Stale));
    // G GETs and judges: A firing, under a stamp more than 900.5 s old.
    let answer = get(&g).await;
    let c = reply(&answer, A_KEY).unwrap();
    let age = SystemTime::now()
        .duration_since(c.timestamp().unwrap().get_time().to_system_time())
        .unwrap();
    assert!(age > Duration::from_millis(900_500), "{age:?}");
    assert_eq!(latest_of(c), Latest::Firing);
    let (firing, stale) = judge_g(&answer, A_KEY, presence, &owner_said);
    assert_eq!(pair(firing), (Answer::Unobservable, Reason::Stale));
    assert_eq!(pair(stale), (Answer::Yes, Reason::Stale));
    drop(bus);
}

/// §7: at the descriptor's bound of 2, a third raise is refused and its
/// writer told; nothing held is resolved or deleted to make room.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s7_at_the_bound() {
    let (_r1, ep) = router(None).await;
    let os = client(&ep).await;
    let rs = client(&ep).await;
    let s = record(&rs).await;
    let (b, a) = owner(
        &os,
        config(SVC),
        alarms::implementation(),
        Startup::default().with_cardinality(2),
    )
    .await;
    assert_eq!(a.max_alarms(), 2);
    let svc = b.start().await.unwrap();
    presence_of(&rs, None).await;
    let d = presence::descriptor(&rs, &addr(SVC), svc.instance(), T)
        .await
        .unwrap()
        .into_descriptor()
        .unwrap();
    let e = d
        .interfaces
        .iter()
        .find(|e| e.iface == "alarms.v1")
        .unwrap();
    assert_eq!(
        e.cardinality.get(alarms::ALARMS),
        Some(&2),
        "{:?}",
        e.cardinality
    );
    seen_by(&os).await;

    // 1. A and B.
    a.raise(alarm_a(Severity::Warning)).await.unwrap();
    let b_key = a.raise(alarm_b()).await.unwrap().alert_key;
    deliveries(&s.log, A_KEY, 1).await;
    deliveries(&s.log, &b_key, 1).await;

    // 2. C refused, its writer told.
    let c = Condition::new("link_down", Severity::Warning, "link to r3 down on eth1")
        .label("peer", "r3")
        .label("port", "eth1");
    let c_key = c.alert_key();
    let refused = a.raise(c.clone()).await.unwrap_err();
    let zenkey::Error::Budget(r) = &refused else {
        panic!("a budget refusal: {refused}")
    };
    assert_eq!(
        r.breach,
        zenkey::budget::Breach::Bound {
            bound: 2,
            source: zenkey::budget::Source::Descriptor,
            live: 2
        }
    );
    tokio::time::sleep(Duration::from_secs(1)).await;
    let log = snapshot(&s.log);
    assert!(of(&log, &c_key).is_empty(), "no put of C");
    assert_eq!(of(&log, A_KEY).len(), 1, "no resolve or delete of A");
    assert_eq!(of(&log, &b_key).len(), 1, "nor of B");
    assert_eq!(a.held().await.len(), 2);

    // 3. B resolved, then C raised.
    a.resolve(&b_key).await.unwrap().unwrap();
    assert_eq!(a.raise(c).await.unwrap().act, Act::Raised);
    let recs = deliveries(&s.log, &c_key, 1).await;
    assert_eq!(recs[0].doc().state, am::State::Firing);
    let b_recs = deliveries(&s.log, &b_key, 3).await;
    assert_eq!(
        reads(&b_recs),
        [
            Transition::Raised,
            Transition::Resolved,
            Transition::Retired
        ]
    );
    let log = snapshot(&s.log);
    let b_deleted = log
        .iter()
        .position(|r| r.alert_key() == Some(b_key.as_str()) && r.delete)
        .unwrap();
    let c_put = log
        .iter()
        .position(|r| r.alert_key() == Some(c_key.as_str()))
        .unwrap();
    assert!(b_deleted < c_put, "B resolved and deleted, then C");
    svc.close().await.unwrap();
}

/// A re-mint in one session (§2.9): every alarm is put again before the
/// new instance's token — a GET the moment S sees the token answers A under
/// the re-put's stamp, later than the raise's though the session, and so
/// the stamp's id, is the same (text 0.5, F-135).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_re_mint_puts_every_alarm_again() {
    let (_r1, ep) = router(None).await;
    let os = client(&ep).await;
    let rs = client(&ep).await;
    let s = record(&rs).await;
    let (b, a) = owner(
        &os,
        config(SVC),
        alarms::implementation(),
        Startup::default(),
    )
    .await;
    let mut svc = b.start().await.unwrap();
    presence_of(&rs, None).await;
    seen_by(&os).await;
    let raised = a.raise(alarm_a(Severity::Warning)).await.unwrap().document;
    let first = deliveries(&s.log, A_KEY, 1).await[0]
        .inband
        .expect("stamped in band");
    let g = reader(&rs);
    let n = snapshot(&s.log).len();
    svc.new_epoch().await.unwrap();
    at_new_token(&s.log, n).await;
    let at_token = get(&g).await;
    let c = reply(&at_token, A_KEY).expect("A answered at the token");
    let Current::Value { sample, .. } = c else {
        panic!("a value at the token, not {c:?}")
    };
    assert_eq!(am::decode(&sample.payload().to_bytes()).unwrap(), raised);
    assert!(
        matches!(at_token.mark(c), Some(Mark::InBand(s)) if s != first),
        "the re-put's in-band stamp, not the raise's"
    );
    deliveries(&s.log, A_KEY, 2).await;
    assert_eq!(
        reads(&of(&snapshot(&s.log), A_KEY)),
        [Transition::Raised, Transition::Confirmed]
    );
    assert!(svc.alarms_v1().is_some());
    svc.close().await.unwrap();
}

/// Core §1.5, §4.3 (#976): a new epoch takes a new run, which the new
/// instance's descriptor states, and the alarms it puts again from the new
/// instance (§2.9) go under that run.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_new_epoch_takes_a_new_run() {
    let (_r1, ep) = router(None).await;
    let os = client(&ep).await;
    let rs = client(&ep).await;
    let s = record(&rs).await;
    let (b, a) = owner(
        &os,
        config(SVC),
        alarms::implementation(),
        Startup::default(),
    )
    .await;
    let mut svc = b.start().await.unwrap();
    presence_of(&rs, None).await;
    seen_by(&os).await;
    a.raise(alarm_a(Severity::Warning)).await.unwrap();
    let g = reader(&rs);
    let before = get(&g).await;
    let c = reply(&before, A_KEY).expect("A answered");
    let Some(Mark::InBand(old)) = before.mark(c) else {
        panic!("an in-band stamp (S1): {c:?}")
    };
    assert_eq!(old.run, svc.minter().run());
    let n = snapshot(&s.log).len();
    svc.new_epoch().await.unwrap();
    let run = svc.minter().run();
    assert_ne!(run, old.run, "a new instance, a new run");
    let d: serde_json::Value = serde_json::from_slice(&svc.descriptor_bytes()).unwrap();
    assert_eq!(d["run"], run.hex(), "the new descriptor states it");
    at_new_token(&s.log, n).await;
    let at_token = get(&g).await;
    let c = reply(&at_token, A_KEY).expect("A answered at the token");
    assert_eq!(
        at_token.mark(c),
        Some(Mark::InBand(zenkey::model::wire::Stamp {
            run,
            seq: zenkey::model::wire::Seq::new(0).unwrap(),
        })),
        "the re-put, the new run's first mutation"
    );
    svc.close().await.unwrap();
}

/// §2.9's second source: with no record, a restart adopts from an explicit
/// read of an archive on its own side, last-known, never from a GET of its
/// own keys; and puts what it adopts again under its new session's stamps.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_restart_adopts_from_an_archive_on_its_own_side() {
    use zenkey::archive::{Archive, ArchiveConfig, Recorded};

    let (_r1, ep) = router(None).await;
    let xs = client(&ep).await;
    let rs = client(&ep).await;
    let g = reader(&rs);
    let arch = Archive::start(
        &xs,
        ArchiveConfig {
            service: config("lab/archive"),
            records: vec![Recorded {
                owner: addr(SVC),
                selector: format!("zk2/{SVC}/alarms.v1/state/alarms/*"),
                implementation: alarms::implementation(),
            }],
            peers: Vec::new(),
            unconfirmed_horizon: None,
            watch: None,
        },
    )
    .await
    .unwrap();

    let os = client(&ep).await;
    let (b, a) = owner(
        &os,
        config(SVC),
        alarms::implementation(),
        Startup::default(),
    )
    .await;
    let svc = b.start().await.unwrap();
    presence_of(&rs, None).await;
    let raised = a.raise(alarm_a(Severity::Critical)).await.unwrap().document;
    eventually("the archive records A", || async {
        arch.confirmed(&key_of(A_KEY)).is_some()
    })
    .await;
    svc.close().await.unwrap();
    drop(a);
    os.close().await.unwrap();

    let os = client(&ep).await;
    let new_zid = os.zid().to_string();
    let (b, a) = owner(
        &os,
        config(SVC),
        alarms::implementation(),
        Startup::default().with_archive(addr("lab/archive"), T),
    )
    .await;
    let adoption = a.adoption();
    assert_eq!(adoption.source, Source::Archive);
    assert_eq!(adoption.adopted, [A_KEY]);
    assert_eq!(
        a.get(A_KEY).await,
        Some(raised.clone()),
        "its timestamp kept"
    );
    let svc = b.start().await.unwrap();
    let (presence, owner_said) = presence_of(&rs, Some(svc.instance())).await;
    assert_eq!(owner_said.zid, new_zid);
    let answer = get(&g).await;
    let c = reply(&answer, A_KEY).expect("A answered");
    // A snapshot's confirmation names the owner by its address, whatever
    // its zid (freshness.v2 §2.6, #977's E3); its stamp is the new run's.
    assert_eq!(
        c.clock(),
        Some(zenkey::inband::owner_clock(c.key()).to_string()),
        "the owner's clock"
    );
    assert_eq!(
        answer.inband.get(c.key()).map(|s| s.run),
        Some(svc.minter().run()),
        "under the new stamps"
    );
    let (firing, _) = judge_g(&answer, A_KEY, presence, &owner_said);
    assert_eq!(pair(firing), (Answer::Yes, Reason::Firing));
    svc.close().await.unwrap();
}
