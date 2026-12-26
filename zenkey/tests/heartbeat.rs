//! A consumer reads heartbeats (core §7.5's form 6; #978's F2):
//! `beacon.v1` uses `freshness.v1`, so its owner sends none, and these
//! tests write one by hand, raw, on the key `freshness.v2` declares, from
//! the member's own in-band stamp. `profile_freshness_v2.rs` runs an
//! owner that sends them.
//!
//! Setup: R1 a router; the owner `lab/beacon` implements `beacon.v1` as a
//! client of R1, its status's re-puts off; S a tool's consumer of it on
//! another client, subscribed to `state/status` (a collection: a state
//! with `freshness.ttl_s` = 2).
//!
//! The last five tests are a reader whose host was suspended (#1305,
//! `freshness.v1` §2.5, "A suspend"). They sit here because nothing
//! confirms a member in this setup but what the test itself puts. No test
//! can suspend its host: each tells the subscription that its host slept
//! ([`Subscription::simulate_suspend`]).

mod common;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::{client, config, contract, eventually, imp, router};
use zenkey::consumer::{Confirmation, Consumer, Delivery, Subscription};
use zenkey::model::contract::Contract;
use zenkey::model::freshness::{Horizon, Last, Observation, Reason, Verdict, judge};
use zenkey::model::grammar::IfaceId;
use zenkey::model::heartbeat::{Digest, Heartbeat, Layout, Members, Section, Time};
use zenkey::model::template::Bindings;
use zenkey::model::wire::{Run, Seq, Stamp, Tag};
use zenkey::state::StateWriter;
use zenkey::{Implementation, Service, ServiceBuilder};

const STATUS: &str = "state/status";
const KEY: &str = "zk2/lab/beacon/beacon.v1/state/status";

fn beacon() -> IfaceId {
    "beacon.v1".parse().expect("an interface")
}

/// `beacon.v1`'s heartbeat body with the status's section, `digest` over
/// what the owner holds, vouched for or not.
fn heartbeat(layout: &Layout, digest: Digest, vouched: bool, seq: u32) -> Vec<u8> {
    let sections = layout
        .collections
        .iter()
        .map(|c| {
            (c.resource() == STATUS).then_some(Section {
                digest,
                members: Members::One { vouched },
            })
        })
        .collect();
    Heartbeat {
        time: Time::Unknown,
        sections,
    }
    .envelope(
        layout,
        Stamp {
            run: Run::U16(9),
            seq: Seq::new(seq).unwrap(),
        },
    )
    .unwrap()
}

/// A hand-written heartbeat whose digest is the subscription's view
/// confirms the member, so a value put once is fresh past its horizon; one
/// whose digest is not confirms nothing, and two in a row leave the
/// collection due a read; another revision's tag is not read.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_subscription_folds_a_heartbeat_into_its_freshness() {
    let (_r1, ep) = router(None).await;
    let os = client(&ep).await;
    let rs = client(&ep).await;
    let mut b = ServiceBuilder::new(&os, config("lab/beacon"));
    b.implement(imp("beacon.v1")).unwrap();
    let status = b
        .declare_state_writer(&beacon(), STATUS, &Bindings::new())
        .await
        .unwrap();
    status.set_refresh(false);
    // Every resource exposed, as the contract requires; only the status is
    // written.
    let none = Bindings::new();
    let _intent = b
        .declare_state_writer(&beacon(), "state/intent", &none)
        .await
        .unwrap();
    let _note = b
        .declare_state_writer(&beacon(), "state/note", &none)
        .await
        .unwrap();
    let _level = b
        .declare_writer(&beacon(), "stream/level", &none)
        .await
        .unwrap();
    let _svc = b.start().await.unwrap();

    let c = Consumer::for_tool(
        &rs,
        Arc::new(contract("beacon.v1")),
        &["lab/beacon"],
        &Default::default(),
    )
    .unwrap();
    let delivered: Arc<Mutex<Vec<Stamp>>> = Arc::default();
    let confirmed: Arc<Mutex<Vec<Confirmation>>> = Arc::default();
    let (d, k) = (Arc::clone(&delivered), Arc::clone(&confirmed));
    let sub = c
        .subscribe_confirmed(
            STATUS,
            move |x: Delivery| d.lock().unwrap().extend(x.inband),
            move |x: Confirmation| k.lock().unwrap().push(x),
        )
        .await
        .unwrap();
    eventually("the status is matched", || async {
        status.writer().matching().await.unwrap()
    })
    .await;

    // The one put: S holds it under its in-band stamp.
    status.put("up").await.unwrap();
    let put_at = Instant::now();
    eventually("the put is delivered", || async {
        !delivered.lock().unwrap().is_empty()
    })
    .await;
    let stamp = delivered.lock().unwrap()[0];
    let layout = Layout::of(&contract("beacon.v1"));
    assert_eq!(
        layout
            .collections
            .iter()
            .map(|c| c.resource())
            .collect::<Vec<_>>(),
        [STATUS],
        "beacon.v1's one collection: intent's ttl is 0, note has none, level is a stream"
    );
    let hb_key = zenkey::model::heartbeat::key("lab", "beacon", &beacon());
    let h = Horizon::Within(Duration::from_secs(2));
    let judged = || judge(&h, &sub.freshness(KEY));

    // 1.5 s after the put, a heartbeat over what the owner holds.
    tokio::time::sleep_until((put_at + Duration::from_millis(1500)).into()).await;
    let held = Digest::of([(KEY, stamp)]);
    os.put(&hb_key, heartbeat(&layout, held, true, 0))
        .await
        .unwrap();
    eventually("the heartbeat confirms the status", || async {
        !confirmed.lock().unwrap().is_empty()
    })
    .await;
    {
        let c = &confirmed.lock().unwrap()[0];
        assert_eq!(c.keys, [KEY]);
        assert_eq!(c.provider.to_string(), "lab/beacon");
        assert_eq!(c.heartbeat.seq.get(), 0);
        assert_eq!(c.owner_time, Some(Time::Unknown));
    }
    assert_eq!(sub.heartbeats(), 1);
    assert!(sub.confirmed(KEY).is_some());

    // 2.5 s after the put, past its horizon: confirmed 1 s ago, fresh.
    tokio::time::sleep_until((put_at + Duration::from_millis(2500)).into()).await;
    let j = judged();
    assert_eq!(
        (j.verdict, j.reason),
        (Verdict::Fresh, Reason::WithinHorizon)
    );

    // Another revision's tag: not read, counted.
    let mut other = heartbeat(&layout, held, true, 1);
    other[0] = (other[0] & 0xf0) | ((layout.tag.get() + 1) % 16);
    assert_ne!(Tag::new(other[0] & 0x0f), Some(layout.tag));
    os.put(&hb_key, other).await.unwrap();
    eventually("another revision's heartbeat is unread", || async {
        sub.heartbeats_unread() == 1
    })
    .await;

    // A digest the view does not hold (a change it missed): nothing
    // confirmed; a second in a row leaves the collection due a read.
    let missed = Digest::of([(
        KEY,
        Stamp {
            seq: Seq::new(stamp.seq.get() + 1).unwrap(),
            ..stamp
        },
    )]);
    let provider = "lab/beacon".parse().unwrap();
    for seq in [2, 3] {
        os.put(&hb_key, heartbeat(&layout, missed, true, seq))
            .await
            .unwrap();
        eventually("the diverging heartbeat is folded", || async {
            sub.heartbeats() == u64::from(seq)
        })
        .await;
        // freshness.v2 §2.5: due at the second, and the subscription
        // re-reads at once, so the view may already be whole again.
        assert_eq!(
            sub.reread_due(&provider) || sub.rereads() > 0,
            seq == 3,
            "seq {seq}"
        );
        // 0 then 2: a heartbeat lost, the observation incomplete until 3
        // comes in sequence.
        let complete = matches!(
            sub.freshness(KEY),
            zenkey::model::freshness::Observation::Subscribed { complete: true, .. }
        );
        assert_eq!(complete, seq == 3, "seq {seq}");
    }
    assert_eq!(
        confirmed.lock().unwrap().len(),
        1,
        "a divergence confirms nothing"
    );

    // The heartbeat key's seq skipped from 0 to 2, a heartbeat lost, and 3
    // came in sequence: complete again. At 3.6 s the last confirmation is
    // 2.1 s old.
    tokio::time::sleep_until((put_at + Duration::from_millis(3600)).into()).await;
    let j = judged();
    assert_eq!(
        (j.verdict, j.reason),
        (Verdict::Stale, Reason::BeyondHorizon)
    );
}

/// Every heartbeat the view reads is handed over (#990 V6): one in step
/// confirms, one after a gap in its key's seqs says a heartbeat was lost
/// before it, one whose digest the view does not hold diverged and
/// confirms nothing, and one whose map bit is 0 has its collection absent.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn every_heartbeat_read_is_handed_over_with_its_loss_and_divergence() {
    use zenkey::consumer::{HeartbeatRead, HeartbeatSection};
    let (_r1, ep) = router(None).await;
    let os = client(&ep).await;
    let rs = client(&ep).await;
    let mut b = ServiceBuilder::new(&os, config("lab/beacon"));
    b.implement(imp("beacon.v1")).unwrap();
    let status = b
        .declare_state_writer(&beacon(), STATUS, &Bindings::new())
        .await
        .unwrap();
    status.set_refresh(false);
    let none = Bindings::new();
    let _intent = b
        .declare_state_writer(&beacon(), "state/intent", &none)
        .await
        .unwrap();
    let _note = b
        .declare_state_writer(&beacon(), "state/note", &none)
        .await
        .unwrap();
    let _level = b
        .declare_writer(&beacon(), "stream/level", &none)
        .await
        .unwrap();
    let _svc = b.start().await.unwrap();

    let c = Consumer::for_tool(
        &rs,
        Arc::new(contract("beacon.v1")),
        &["lab/beacon"],
        &Default::default(),
    )
    .unwrap();
    let delivered: Arc<Mutex<Vec<Stamp>>> = Arc::default();
    let read: Arc<Mutex<Vec<HeartbeatRead>>> = Arc::default();
    let (d, k) = (Arc::clone(&delivered), Arc::clone(&read));
    let _sub = c
        .subscribe_heartbeats(
            STATUS,
            move |x: Delivery| d.lock().unwrap().extend(x.inband),
            move |x: HeartbeatRead| k.lock().unwrap().push(x),
        )
        .await
        .unwrap();
    eventually("the status is matched", || async {
        status.writer().matching().await.unwrap()
    })
    .await;
    status.put("up").await.unwrap();
    eventually("the put is delivered", || async {
        !delivered.lock().unwrap().is_empty()
    })
    .await;
    let stamp = delivered.lock().unwrap()[0];
    let layout = Layout::of(&contract("beacon.v1"));
    let hb_key = zenkey::model::heartbeat::key("lab", "beacon", &beacon());
    let held = Digest::of([(KEY, stamp)]);
    let missed = Digest::of([(
        KEY,
        Stamp {
            seq: Seq::new(stamp.seq.get() + 1).unwrap(),
            ..stamp
        },
    )]);
    let absent = Heartbeat {
        time: Time::Unknown,
        sections: vec![None; layout.collections.len()],
    }
    .envelope(
        &layout,
        Stamp {
            run: Run::U16(9),
            seq: Seq::new(4).unwrap(),
        },
    )
    .unwrap();
    // seq 0 in step; seq 2 after 1 was lost; seq 3 diverged; seq 4 absent.
    for (n, bytes) in [
        heartbeat(&layout, held, true, 0),
        heartbeat(&layout, held, true, 2),
        heartbeat(&layout, missed, true, 3),
        absent,
    ]
    .into_iter()
    .enumerate()
    {
        os.put(&hb_key, bytes).await.unwrap();
        eventually("the heartbeat is handed over", || async {
            read.lock().unwrap().len() == n + 1
        })
        .await;
    }
    let read = read.lock().unwrap();
    let got: Vec<(u32, bool, HeartbeatSection)> = read
        .iter()
        .map(|h| (h.heartbeat.seq.get(), h.lost, h.section.clone()))
        .collect();
    assert_eq!(
        got,
        [
            (0, false, HeartbeatSection::Confirmed(vec![KEY.to_owned()])),
            (2, true, HeartbeatSection::Confirmed(vec![KEY.to_owned()])),
            (3, false, HeartbeatSection::Diverged),
            (4, false, HeartbeatSection::Absent),
        ]
    );
    assert!(read.iter().all(|h| h.provider.to_string() == "lab/beacon"));
}

/// `freshness.v2` under a namespace (#978's F3): an owner of `beacon.v2`
/// and its readers, each a session in `site`, so the heartbeat travels on
/// `site/zk2/…/freshness.v2/stream/heartbeat/beacon.v2`; a late joiner that
/// does not GET re-reads its collection by a base-relative selector the
/// session namespaces, and one that seeds from its own GET is confirmed
/// with no re-read: the replies come back base-relative, as the view reads
/// them.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_re_read_and_a_seed_under_a_namespace() {
    use common::{T, client_ns};
    let (_r1, ep) = router(None).await;
    let os = client_ns(&ep, Some("site")).await;
    let rs = client_ns(&ep, Some("site")).await;
    let wire = client(&ep).await;
    let raw: Arc<Mutex<Vec<String>>> = Arc::default();
    let w = Arc::clone(&raw);
    let _raw = wire
        .declare_subscriber("site/zk2/lab/beacon/freshness.v2/stream/heartbeat/*")
        .callback(move |s| w.lock().unwrap().push(s.key_expr().as_str().to_owned()))
        .await
        .unwrap();

    let v2: IfaceId = "beacon.v2".parse().unwrap();
    let none = Bindings::new();
    let peer = |p: &str| -> Bindings { [("peer".to_owned(), vec![p.to_owned()])].into() };
    let mut b = ServiceBuilder::new(&os, config("lab/beacon"));
    b.implement(imp("beacon.v2")).unwrap();
    let _status = b
        .declare_state_writer(&v2, "state/status", &none)
        .await
        .unwrap();
    let a = b
        .declare_state_writer(&v2, "state/peer/{peer}", &peer("a"))
        .await
        .unwrap();
    let bw = b
        .declare_state_writer(&v2, "state/peer/{peer}", &peer("b"))
        .await
        .unwrap();
    let _intent = b
        .declare_state_writer(&v2, "state/intent", &none)
        .await
        .unwrap();
    let _note = b
        .declare_state_writer(&v2, "state/note", &none)
        .await
        .unwrap();
    let _level = b.declare_writer(&v2, "stream/level", &none).await.unwrap();
    let _svc = b.start().await.unwrap();
    a.put("1").await.unwrap();
    bw.put("1").await.unwrap();
    let both = vec![
        "zk2/lab/beacon/beacon.v2/state/peer/a".to_owned(),
        "zk2/lab/beacon/beacon.v2/state/peer/b".to_owned(),
    ];

    let c = Consumer::for_tool(
        &rs,
        Arc::new(contract("beacon.v2")),
        &["lab/beacon"],
        &Default::default(),
    )
    .unwrap()
    .with_reread_timeout(T);
    let listen = |confirmed: Arc<Mutex<Vec<Confirmation>>>| {
        let c = c.clone();
        async move {
            c.subscribe_confirmed(
                "state/peer/{peer}",
                |_: Delivery| {},
                move |x: Confirmation| confirmed.lock().unwrap().push(x),
            )
            .await
            .unwrap()
        }
    };
    let late_confirmed: Arc<Mutex<Vec<Confirmation>>> = Arc::default();
    let late = listen(Arc::clone(&late_confirmed)).await;
    let seeded_confirmed: Arc<Mutex<Vec<Confirmation>>> = Arc::default();
    let seeded = listen(Arc::clone(&seeded_confirmed)).await;
    let asked = Instant::now();
    let answer = c.get_answer("state/peer/{peer}", None, T).await.unwrap();
    assert_eq!(answer.current.len(), 2, "{answer:?}");
    assert!(
        answer.current.iter().all(|x| !x.key().starts_with("site/")),
        "the replies come back base-relative"
    );
    seeded.seed(&answer, asked);

    eventually("the seeded subscription confirms both", || async {
        seeded_confirmed
            .lock()
            .unwrap()
            .iter()
            .any(|x| x.keys == both)
    })
    .await;
    assert_eq!(seeded.rereads(), 0, "seeded: no re-read");
    eventually("the late joiner re-reads once", || async {
        late.rereads() == 1
    })
    .await;
    eventually("then confirms both", || async {
        late_confirmed
            .lock()
            .unwrap()
            .iter()
            .any(|x| x.keys == both)
    })
    .await;
    assert!(
        raw.lock()
            .unwrap()
            .iter()
            .any(|k| k == "site/zk2/lab/beacon/freshness.v2/stream/heartbeat/beacon.v2"),
        "the heartbeat's wire key carries the namespace"
    );
}

/// The other owner's status, in the suspend tests.
const BUOY: &str = "zk2/lab/buoy/beacon.v1/state/status";

/// The suspend tests' horizon. A simulated sleep is 30 s or 90 s, either
/// side of it, so the wall time a test takes is never mistaken for one.
const SLOW: Duration = Duration::from_secs(60);

const FRESH: (Verdict, Reason) = (Verdict::Fresh, Reason::WithinHorizon);
const LOST: (Verdict, Reason) = (Verdict::Unobservable, Reason::Incomplete);

/// `beacon.v1` with its status's horizon at [`SLOW`]: a copy made in
/// memory.
fn slow_beacon() -> Contract {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contracts/beacon.v1.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    let slow = format!("\"freshness.ttl_s\" = {}", SLOW.as_secs());
    let copy = text.replace("\"freshness.ttl_s\" = 2", &slow);
    assert_ne!(copy, text, "beacon.v1's status has a horizon of 2 s");
    let l = zenkey::model::contract::load_str(&copy, path.parent().unwrap(), None);
    l.contract.unwrap_or_else(|| panic!("{}", l.report))
}

/// An owner of [`slow_beacon`] that confirms nothing by itself: every
/// resource exposed, its status's re-puts off.
struct Quiet {
    session: zenoh::Session,
    status: StateWriter,
    _rest: (StateWriter, StateWriter, zenkey::writer::Writer),
    _svc: Service,
}

async fn quiet(ep: &str, address: &str, contract: &Contract) -> Quiet {
    let session = client(ep).await;
    let mut b = ServiceBuilder::new(&session, config(address));
    b.implement(Implementation::new(contract.clone())).unwrap();
    let none = Bindings::new();
    let status = b
        .declare_state_writer(&beacon(), STATUS, &none)
        .await
        .unwrap();
    status.set_refresh(false);
    let intent = b
        .declare_state_writer(&beacon(), "state/intent", &none)
        .await
        .unwrap();
    let note = b
        .declare_state_writer(&beacon(), "state/note", &none)
        .await
        .unwrap();
    let level = b
        .declare_writer(&beacon(), "stream/level", &none)
        .await
        .unwrap();
    let svc = b.start().await.unwrap();
    Quiet {
        session,
        status,
        _rest: (intent, note, level),
        _svc: svc,
    }
}

/// The suspend tests' setup: `lab/beacon` and `lab/buoy`, each a [`Quiet`]
/// owner, and S, one subscription to both statuses.
struct Asleep {
    beacon: Quiet,
    buoy: Quiet,
    consumer: Consumer,
    sub: Subscription,
    delivered: Arc<Mutex<Vec<(String, Stamp)>>>,
    confirmed: Arc<Mutex<Vec<Confirmation>>>,
    layout: Layout,
    _reader: zenoh::Session,
    _router: zenoh::Session,
}

/// One member as S observes it now, judged at [`SLOW`].
#[derive(Debug)]
struct Seen {
    judged: (Verdict, Reason),
    /// Its last confirmation's age, where it has one.
    age: Option<Duration>,
    listened: Duration,
    complete: bool,
}

impl Asleep {
    async fn up() -> Self {
        let (router, ep) = router(None).await;
        let contract = slow_beacon();
        let beacon = quiet(&ep, "lab/beacon", &contract).await;
        let buoy = quiet(&ep, "lab/buoy", &contract).await;
        let reader = client(&ep).await;
        let layout = Layout::of(&contract);
        let c = Consumer::for_tool(
            &reader,
            Arc::new(contract),
            &["lab/beacon", "lab/buoy"],
            &Default::default(),
        )
        .unwrap();
        let delivered: Arc<Mutex<Vec<(String, Stamp)>>> = Arc::default();
        let confirmed: Arc<Mutex<Vec<Confirmation>>> = Arc::default();
        let (d, k) = (Arc::clone(&delivered), Arc::clone(&confirmed));
        let sub = c
            .subscribe_confirmed(
                STATUS,
                move |x: Delivery| {
                    let key = x.sample.key_expr().as_str().to_owned();
                    d.lock().unwrap().extend(x.inband.map(|s| (key, s)));
                },
                move |x: Confirmation| k.lock().unwrap().push(x),
            )
            .await
            .unwrap();
        for o in [&beacon, &buoy] {
            eventually("the status is matched", || async {
                o.status.writer().matching().await.unwrap()
            })
            .await;
        }
        Self {
            beacon,
            buoy,
            consumer: c,
            sub,
            delivered,
            confirmed,
            layout,
            _reader: reader,
            _router: router,
        }
    }

    /// Puts `owner`'s status and waits for S to hold `n` deliveries: the
    /// last one's stamp.
    async fn put(&self, owner: &Quiet, n: usize) -> Stamp {
        owner.status.put("up").await.unwrap();
        eventually("the put is delivered", || async {
            self.delivered.lock().unwrap().len() >= n
        })
        .await;
        self.delivered.lock().unwrap()[n - 1].1
    }

    fn seen(&self, key: &str) -> Seen {
        let o = self.sub.freshness(key);
        let judged = judge(&Horizon::Within(SLOW), &o);
        let Observation::Subscribed {
            last,
            listened,
            complete,
        } = o
        else {
            panic!("a subscription's observation: {o:?}")
        };
        Seen {
            judged: (judged.verdict, judged.reason),
            age: match last {
                Some(Last::Put(age)) => Some(age),
                _ => None,
            },
            listened,
            complete,
        }
    }
}

/// #1305, `freshness.v1` §2.5, "A suspend": a member held when its host
/// went to sleep, whose age the time slept carries past its horizon, is
/// unobservable, `incomplete`. It is not fresh, which it read while its age
/// stood still, and not stale by the sleep alone. Its next delivery makes
/// it fresh again, and so does the next heartbeat that vouches for it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_member_held_across_a_suspend_past_its_horizon_is_unobservable_until_confirmed() {
    let t = Asleep::up().await;
    t.put(&t.beacon, 1).await;
    let before = t.seen(KEY);
    assert_eq!(before.judged, FRESH, "{before:?}");
    assert!(before.complete, "{before:?}");

    t.sub.simulate_suspend(Duration::from_secs(90));
    let slept = t.seen(KEY);
    assert_eq!(
        slept.judged, LOST,
        "90 s asleep, past its 60 s: unobservable, never fresh and never stale: {slept:?}"
    );
    assert!(
        slept.age >= Some(Duration::from_secs(90)),
        "its age counts the sleep: {slept:?}"
    );
    assert!(!slept.complete, "what it held is a loss: {slept:?}");

    // Heard again: fresh, and the loss is behind its confirmation.
    let stamp = t.put(&t.beacon, 2).await;
    let heard = t.seen(KEY);
    assert_eq!(heard.judged, FRESH, "{heard:?}");
    assert!(heard.complete, "{heard:?}");
    assert!(heard.age < Some(SLOW), "{heard:?}");

    // Asleep once more, and this time a heartbeat vouches for it.
    t.sub.simulate_suspend(Duration::from_secs(90));
    let again = t.seen(KEY);
    assert_eq!(again.judged, LOST, "{again:?}");
    let hb_key = zenkey::model::heartbeat::key("lab", "beacon", &beacon());
    let held = Digest::of([(KEY, stamp)]);
    t.beacon
        .session
        .put(&hb_key, heartbeat(&t.layout, held, true, 0))
        .await
        .unwrap();
    eventually("the heartbeat confirms the status", || async {
        !t.confirmed.lock().unwrap().is_empty()
    })
    .await;
    let vouched = t.seen(KEY);
    assert_eq!(vouched.judged, FRESH, "{vouched:?}");
    assert!(vouched.complete, "{vouched:?}");
    assert!(vouched.age < Some(SLOW), "{vouched:?}");
}

/// #1305: a sleep shorter than what was left of the horizon leaves the
/// member fresh, and the time slept is in its age.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_suspend_shorter_than_what_was_left_of_the_horizon_leaves_a_member_fresh() {
    let t = Asleep::up().await;
    t.put(&t.beacon, 1).await;
    t.sub.simulate_suspend(Duration::from_secs(30));
    let slept = t.seen(KEY);
    assert_eq!(slept.judged, FRESH, "30 s of its 60 s: {slept:?}");
    assert!(
        slept.age >= Some(Duration::from_secs(30)),
        "its age counts the sleep: {slept:?}"
    );
    assert!(slept.age < Some(SLOW), "{slept:?}");
}

/// #1305: the loss is of what the subscription held when its host went to
/// sleep. A member first put after it woke is untouched: fresh, complete,
/// and no time slept in its age, while the member held before reads lost.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_member_put_after_a_suspend_is_untouched_by_it() {
    let t = Asleep::up().await;
    t.put(&t.beacon, 1).await;
    t.sub.simulate_suspend(Duration::from_secs(90));
    t.put(&t.buoy, 2).await;
    let (held, after) = (t.seen(KEY), t.seen(BUOY));
    assert_eq!(held.judged, LOST, "held across the sleep: {held:?}");
    assert!(!held.complete, "{held:?}");
    assert_eq!(after.judged, FRESH, "put after it: {after:?}");
    assert!(after.complete, "no loss marks it: {after:?}");
    assert!(
        after.age < Some(Duration::from_secs(30)),
        "no time slept in its age: {after:?}"
    );
}

/// #1305: how long a subscription has listened counts the time its host
/// slept. A member it knows and never heard is then no stale member: the
/// subscription did not listen while it slept, so it reads lost.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_time_a_subscription_listened_counts_a_suspend() {
    let t = Asleep::up().await;
    assert!(t.sub.listened() < SLOW, "{:?}", t.sub.listened());
    t.sub.simulate_suspend(Duration::from_secs(90));
    assert!(
        t.sub.listened() >= Duration::from_secs(90),
        "{:?}",
        t.sub.listened()
    );
    // `lab/buoy` put nothing: S holds nothing of its status.
    let silent = t.seen(BUOY);
    assert!(
        silent.listened >= Duration::from_secs(90),
        "the observation's too: {silent:?}"
    );
    assert_eq!(
        silent.judged, LOST,
        "never stale for a silence it slept through: {silent:?}"
    );

    // The hook counts up to the longest time it can hold and stays there:
    // one more sleep takes nothing back.
    t.sub.simulate_suspend(Duration::MAX);
    let most = t.sub.listened();
    assert!(most >= Duration::from_nanos(u64::MAX), "{most:?}");
    t.sub.simulate_suspend(Duration::from_secs(1));
    assert!(t.sub.listened() >= most, "{:?}", t.sub.listened());
}

/// #1305: a seed's confirmation across a suspend. A late joiner's own GET
/// seeds the view, and a snapshot's entry says when its owner last vouched
/// for the member (`freshness.v2` §2.6), which the view keeps as it keeps
/// a heartbeat's confirmation. `beacon.v1`'s owner answers per key and
/// vouches for nothing, so the test writes the entry's confirmation into
/// the answer of S's own GET, as this file writes its heartbeats.
/// - A seed whose answer carries no confirmation ends no loss: a read's
///   answer is no delivery.
/// - One whose entry the owner vouched for ends the member's loss. Its age
///   is the entry's, nothing of the sleep in it, also where the owner
///   vouched before the snapshot, further back than S has been awake since
///   the put.
/// - A member a seed confirmed before the host slept is lost from that
///   confirmation on.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_seeds_confirmation_counts_a_suspend_as_a_heartbeats_does() {
    use zenkey::model::collection::{Confirmation, Time as Built};
    use zenkey::state::Confirmed;
    let t = Asleep::up().await;
    t.put(&t.beacon, 1).await;
    t.sub.simulate_suspend(Duration::from_secs(90));
    assert_eq!(t.seen(KEY).judged, LOST);

    // S reads the collection itself, once awake. The owner's answer holds
    // the member and no confirmation of it: the member stays lost.
    let asked = Instant::now();
    let mut answer = common::eventually_some("the owner answers", || async {
        let a = t
            .consumer
            .get_answer(STATUS, None, common::T)
            .await
            .unwrap();
        a.current.iter().any(|c| c.key() == KEY).then_some(a)
    })
    .await;
    assert!(answer.confirmations.is_empty(), "{answer:?}");
    t.sub.seed(&answer, asked);
    let read = t.seen(KEY);
    assert_eq!(read.judged, LOST, "no confirmation in the answer: {read:?}");
    assert!(!read.complete, "{read:?}");

    // The same answer as a snapshot built at 1,000 s on the owner's clock,
    // whose entry the owner vouched for as it built it (confirmation 1).
    let built = Built::Known { s: 1000, ms: 0 };
    let mut vouched = |confirmation| {
        answer.confirmations.insert(
            KEY.to_owned(),
            Confirmed {
                confirmation,
                time: built,
            },
        );
        t.sub.seed(&answer, asked);
    };
    vouched(Confirmation::AtTime);
    let seeded = t.seen(KEY);
    assert_eq!(seeded.judged, FRESH, "{seeded:?}");
    assert!(seeded.complete, "the loss ends at the seed: {seeded:?}");
    assert!(seeded.age < Some(Duration::from_secs(30)), "{seeded:?}");

    // Asleep again: lost from the seed's confirmation, 90 s ago, where the
    // put's own age holds both sleeps.
    t.sub.simulate_suspend(Duration::from_secs(90));
    let again = t.seen(KEY);
    assert_eq!(again.judged, LOST, "{again:?}");
    assert!(!again.complete, "{again:?}");
    assert!(
        again.age >= Some(Duration::from_secs(90)) && again.age < Some(Duration::from_secs(180)),
        "from the seed's confirmation: {again:?}"
    );

    // Seeded once more, the owner having vouched 10 s before it built the
    // snapshot (confirmation 2): that is the member's age, and the loss is
    // over all the same. The entry's instant is then earlier on S's
    // monotonic clock than the put's arrival, and later by what S slept.
    vouched(Confirmation::At(Built::Known { s: 990, ms: 0 }));
    let earlier = t.seen(KEY);
    assert_eq!(earlier.judged, FRESH, "{earlier:?}");
    assert!(
        earlier.age >= Some(Duration::from_secs(10)) && earlier.age < Some(Duration::from_secs(40)),
        "the entry's age: {earlier:?}"
    );
    assert!(earlier.complete, "the loss ends at the seed: {earlier:?}");
}
