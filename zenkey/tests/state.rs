//! `spec/scenarios/state.md` §1–§9 (spec §4, §2.6), over core 0.73's runs
//! and seqs: every mutation carries its in-band stamp (§7.5's envelope),
//! and a Zenoh timestamp only on §4.3's table.
//!
//! Common setup: an owner `ground/fleet-mgr` with the state template
//! `plans/{vehicle}`; a consumer `vehicle-01/executor` bound with
//! `{vehicle} = self.system`. Routers R1 (ground) and R2 (vehicle) are
//! linked through a [`common::Link`] the archive scenarios cut and heal.

mod common;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use common::{
    T, client, config, contract, eventually, imp, link_to, router, router_via, router_with,
};
use zenkey::archive::{self, Archive, ArchiveConfig, Recorded};
use zenkey::consumer::Consumer;
use zenkey::model::grammar::IfaceId;
use zenkey::model::seed::{Held, Mark, admits_mark};
use zenkey::model::template::Bindings;
use zenkey::model::wire::{self, DeleteStamp, Envelope, Run, Stamp as InBand};
use zenkey::run::{FileRunStore, RunStore};
use zenkey::state::{Current, StateAnswer, StateGet, StateWriter, ValueOrder};
use zenkey::{Service, ServiceBuilder};
use zenoh::Wait;
use zenoh::bytes::Encoding;
use zenoh::key_expr::OwnedKeyExpr;
use zenoh::query::{ConsolidationMode, QueryTarget};
use zenoh::sample::{Sample, SampleKind};

/// What a union storage holds: each key's bytes and `Encoding`.
type Stored = Arc<Mutex<BTreeMap<String, (Vec<u8>, Encoding)>>>;

/// A union storage on `zk2/*/*/*/events/**` whose backend ignores `_time`,
/// like the storage manager's memory backend (spike S5). A delete removes
/// its key, as the storage manager's tombstone does: a GET's reply holds
/// nothing for it.
async fn union_storage(
    s: &zenoh::Session,
) -> (
    zenoh::pubsub::Subscriber<()>,
    zenoh::query::Queryable<()>,
    Stored,
) {
    let store: Stored = Arc::default();
    let w = Arc::clone(&store);
    let sub = s
        .declare_subscriber("zk2/*/*/*/events/**")
        .callback(move |smp: Sample| {
            if smp.kind() == SampleKind::Delete {
                w.lock().unwrap().remove(smp.key_expr().as_str());
                return;
            }
            // As a storage keeps a sample: its bytes, envelope included,
            // and its Encoding.
            w.lock().unwrap().insert(
                smp.key_expr().as_str().to_owned(),
                (
                    smp.payload().to_bytes().into_owned(),
                    smp.encoding().clone(),
                ),
            );
        })
        .await
        .unwrap();
    let r = Arc::clone(&store);
    let q = s
        .declare_queryable("zk2/*/*/*/events/**")
        .callback(move |q| {
            for (k, (v, enc)) in r.lock().unwrap().iter() {
                let ke = OwnedKeyExpr::try_from(k.clone()).unwrap();
                if q.key_expr().intersects(&ke) {
                    let _ = q.reply(ke, v.clone()).encoding(enc.clone()).wait();
                }
            }
        })
        .await
        .unwrap();
    (sub, q, store)
}

/// #1267: an event's occurrences are delivered and never held as members:
/// each has a key of its own, so a subscription that kept them would grow
/// by one at every occurrence.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_event_subscription_holds_no_member_per_occurrence() {
    let (_r1, ep) = router(None).await;
    let (os, rs) = (client(&ep).await, client(&ep).await);
    let journal: IfaceId = "journal.v1".parse().unwrap();
    let mut b = ServiceBuilder::new(&os, config("lab/journal"));
    b.implement(imp("journal.v1")).unwrap();
    let events = b
        .event_writer(&journal, "events/entries", &Bindings::new())
        .unwrap();
    let _svc = b.start().await.unwrap();
    let c = Consumer::for_tool(
        &rs,
        Arc::new(contract("journal.v1")),
        &["lab/journal"],
        &Default::default(),
    )
    .unwrap();
    let keys: Arc<Mutex<std::collections::BTreeSet<String>>> = Arc::default();
    let k = Arc::clone(&keys);
    let sub = c
        .subscribe("events/entries", move |d| {
            let key = d.sample.key_expr().as_str().to_owned();
            k.lock().unwrap().insert(key);
        })
        .await
        .unwrap();
    eventually("the subscription is routed", || async {
        events.put("probe").await.unwrap();
        !keys.lock().unwrap().is_empty()
    })
    .await;
    let before = keys.lock().unwrap().len();
    for i in 0..500 {
        events.put(format!("{i}")).await.unwrap();
    }
    eventually("each occurrence is delivered on its own key", || async {
        keys.lock().unwrap().len() >= before + 500
    })
    .await;
    assert_eq!(sub.members(), Vec::<String>::new(), "none is held");
    assert!(
        sub.last_seen(&common::addr("lab/journal")).is_some(),
        "its provider was heard"
    );
}

/// §8 (core §2.6): 1,000 occurrences dated by `put_at`, 500 within the
/// hour, a second apart, the newest at T, and 500 two hours and more before
/// T; one of an unknown time; then the owner restarts under a new run and
/// publishes two dated T − 100.5 s and T − 0.5 s. Every key ends in its
/// run and seq, and its payload is an event (§7.5's form 4). Step 4 (core
/// 0.104, F-514; 0.105, F-522): another session puts a mutation under
/// `zenoh/bytes` and a JSON document with no envelope on two keys of the
/// event no occurrence took, then deletes a third, its attachment a
/// delete's envelope. The backend ignores `_time`, so the storage holds
/// all 1,005 puts, and the consumer's replay keeps 503 by each event's
/// time: the 502 with a time in time order across the run change, then the
/// unknown one. None of step 4's three samples is delivered, by the
/// subscription or the replay. The subscription counts all three
/// undecodable, `form`, and the replay the two puts the storage answers
/// (it holds nothing for the deleted key).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s8_events_replay() {
    let (_r1, ep) = router(None).await;
    let storage = client(&ep).await;
    let reader = client(&ep).await;
    let journal: IfaceId = "journal.v1".parse().unwrap();
    let (_ssub, _sq, store) = union_storage(&storage).await;
    // The storage's subscriber must be known before an owner's puts.
    let subscribed = |s: zenoh::Session| async move {
        let probe = s
            .declare_publisher("zk2/lab/journal/journal.v1/events/entries/002g0009")
            .await
            .unwrap();
        eventually("the storage subscribes", || async {
            probe.matching_status().await.unwrap().matching()
        })
        .await;
    };
    let owner = client(&ep).await;
    let mut b = ServiceBuilder::new(&owner, config("lab/journal"));
    b.implement(imp("journal.v1")).unwrap();
    let events = b
        .event_writer(&journal, "events/entries", &Bindings::new())
        .unwrap();
    let svc = b.start().await.unwrap();
    subscribed(owner.clone()).await;
    // Steps 1 and 2.
    let t = SystemTime::now();
    for i in 0..500u64 {
        events
            .put_at(format!("new{i}"), t - Duration::from_secs(i))
            .await
            .unwrap();
        events
            .put_at(format!("old{i}"), t - Duration::from_secs(7200 + i))
            .await
            .unwrap();
    }
    events.put_untimed("unknown").await.unwrap();
    eventually("the storage holds 1,001", || async {
        store.lock().unwrap().len() == 1001
    })
    .await;
    // The consumer, subscribed from here on (step 4 asks it subscribed):
    // step 3's deliveries show its subscriber is routed before step 4's
    // puts.
    let mut b = ServiceBuilder::new(
        &reader,
        config("lab/auditor").bind("journal", &["lab/journal"]),
    );
    b.require("journal", journal.clone(), false);
    let auditor = b.start().await.unwrap();
    // Each refusal, by key and why: the subscription's (step 4) and the
    // replay's.
    let refused: Arc<Mutex<Vec<(String, zenkey::inband::Undecodable)>>> = Arc::default();
    let r = Arc::clone(&refused);
    let consumer = auditor
        .consumer("journal", Arc::new(contract("journal.v1")))
        .unwrap()
        .with_refused(move |x: zenkey::consumer::Refused| {
            let key = x.read.sample().key_expr().as_str().to_owned();
            r.lock().unwrap().push((key, x.why));
        });
    // Each delivery's key and record: a delete's payload is empty.
    let heard: Arc<Mutex<Vec<(String, String)>>> = Arc::default();
    let h = Arc::clone(&heard);
    let sub = consumer
        .subscribe("events/entries", move |d: zenkey::consumer::Delivery| {
            h.lock().unwrap().push((
                d.sample.key_expr().as_str().to_owned(),
                String::from_utf8_lossy(&d.sample.payload().to_bytes()).into_owned(),
            ));
        })
        .await
        .unwrap();
    svc.close().await.unwrap();
    // Step 3: a new instance, under a new run.
    let owner = client(&ep).await;
    let mut b = ServiceBuilder::new(&owner, config("lab/journal"));
    b.implement(imp("journal.v1")).unwrap();
    let events = b
        .event_writer(&journal, "events/entries", &Bindings::new())
        .unwrap();
    let _svc = b.start().await.unwrap();
    subscribed(owner.clone()).await;
    for (record, ago) in [("run2-a", 100_500), ("run2-b", 500)] {
        events
            .put_at(record, t - Duration::from_millis(ago))
            .await
            .unwrap();
    }
    eventually("the storage holds 1,003", || async {
        store.lock().unwrap().len() == 1003
    })
    .await;
    eventually("the subscription hears step 3's", || async {
        heard.lock().unwrap().iter().any(|(_, r)| r == "run2-b")
    })
    .await;
    // Step 4: two puts and a delete that carry no event, on occurrence
    // chunks of a 16-bit run no instance took (each instance's is a 32-bit
    // draw).
    let stray = client(&ep).await;
    let stray_key = |seq: u32| {
        let e = wire::Event {
            tag: wire::Tag::NONE,
            stamp: InBand {
                run: Run::U16(0x7777),
                seq: wire::Seq::new(seq).unwrap(),
            },
            time: zenkey::model::collection::Time::Unknown,
            record: b"",
        };
        format!("zk2/lab/journal/journal.v1/events/entries/{}", e.chunk())
    };
    let (mutation_key, json_key, delete_key) = (stray_key(1), stray_key(2), stray_key(3));
    // Each a key the consumer reads (review-bot on #1104): an events key
    // whose last chunk is a 16-bit run's occurrence chunk, run 0x7777 and
    // its seq, so a refusal below is the payload's, never the key's.
    for (key, seq) in [(&mutation_key, 1), (&json_key, 2), (&delete_key, 3)] {
        assert!(
            matches!(
                zenkey::model::grammar::parse(key),
                Ok(zenkey::model::grammar::ZkKey::Data { .. })
            ),
            "{key}: a zk2 data key"
        );
        let chunk = key.rsplit('/').next().unwrap();
        assert_eq!(chunk.len(), 8, "{key}: a 16-bit run's chunk");
        assert_eq!(
            zenkey::model::chunk::occurrence(chunk),
            Some(InBand {
                run: Run::U16(0x7777),
                seq: wire::Seq::new(seq).unwrap(),
            }),
            "{key}"
        );
    }
    let mutation = Envelope::mutation(
        wire::Tag::NONE,
        InBand {
            run: Run::U16(0x7777),
            seq: wire::Seq::new(1).unwrap(),
        },
        b"{}",
    )
    .write();
    stray
        .put(&mutation_key, mutation)
        .encoding(Encoding::ZENOH_BYTES)
        .await
        .unwrap();
    stray
        .put(&json_key, b"{}".to_vec())
        .encoding(Encoding::APPLICATION_JSON)
        .await
        .unwrap();
    stray
        .delete(&delete_key)
        .attachment(
            DeleteStamp {
                stamp: InBand {
                    run: Run::U16(0x7777),
                    seq: wire::Seq::new(3).unwrap(),
                },
            }
            .write(),
        )
        .await
        .unwrap();
    eventually("the storage holds 1,005", || async {
        store.lock().unwrap().len() == 1005
    })
    .await;
    // Expected 5, the subscription's half: none delivered, all three
    // counted undecodable.
    eventually("all three counted undecodable", || async {
        sub.undecodable() == 3
    })
    .await;
    // Each refused for carrying no event, token `form` (core §2.6). The
    // callback runs just after the count.
    eventually("all three handed to `with_refused`", || async {
        refused.lock().unwrap().len() == 3
    })
    .await;
    let mut why = refused.lock().unwrap().clone();
    why.sort_by(|a, b| a.0.cmp(&b.0));
    let mut expected = vec![mutation_key.clone(), json_key.clone(), delete_key.clone()];
    expected.sort();
    assert_eq!(
        why.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>(),
        expected,
        "step 4's three keys, each refused once"
    );
    assert!(
        why.iter()
            .all(|(_, w)| *w == zenkey::inband::Undecodable::NoEvent && w.token() == "form"),
        "{why:?}"
    );
    assert!(
        heard
            .lock()
            .unwrap()
            .iter()
            .all(|(k, r)| r != "{}" && *k != delete_key),
        "no sample that carries no event is delivered, a delete among them"
    );
    // Expected 1: each key ends in its run and seq, its payload an event;
    // step 4's two puts carry none.
    let mut runs = std::collections::HashSet::new();
    for (key, (bytes, _)) in store.lock().unwrap().iter() {
        if *key == mutation_key || *key == json_key {
            continue;
        }
        let chunk = key.rsplit('/').next().unwrap();
        assert!(matches!(chunk.len(), 8 | 12), "{key}");
        let e = wire::read_event(key, bytes)
            .expect("an event")
            .expect("read");
        assert_eq!(e.chunk(), chunk, "its stamp is its key's");
        runs.insert(e.stamp.run);
    }
    assert_eq!(runs.len(), 2, "one run per instance");

    let got = consumer
        .replay("events/entries", Duration::from_secs(3600), T)
        .await
        .unwrap();
    // Expected 2: the 503, dropped by each event's time.
    let records: Vec<String> = got
        .iter()
        .map(|d| String::from_utf8(d.sample.payload().to_bytes().into_owned()).unwrap())
        .collect();
    assert_eq!(
        records.len(),
        503,
        "the recent ones, step 2's and step 3's; neither of step 4's (Expected 5)"
    );
    assert!(records.iter().all(|r| !r.starts_with("old") && r != "{}"));
    // Expected 5, counted: the subscription's three and the replay's two
    // (the storage answers nothing for the delete's key), each `NoEvent`,
    // token `form`.
    let all = refused.lock().unwrap().clone();
    assert!(
        all.iter()
            .all(|(_, w)| *w == zenkey::inband::Undecodable::NoEvent && w.token() == "form"),
        "{all:?}"
    );
    let mut counted: Vec<String> = all.into_iter().map(|(k, _)| k).collect();
    counted.sort();
    let mut expected = vec![
        delete_key.clone(),
        json_key.clone(),
        json_key.clone(),
        mutation_key.clone(),
        mutation_key.clone(),
    ];
    expected.sort();
    assert_eq!(
        counted, expected,
        "the subscription's three, the replay's two"
    );
    // Expected 3: time order across the run change.
    let times: Vec<_> = got[..502]
        .iter()
        .map(|d| match d.occurred {
            Some(zenkey::model::collection::Time::Known { s, ms }) => (s, ms),
            other => panic!("a known time, not {other:?}"),
        })
        .collect();
    assert!(times.is_sorted(), "by time");
    let at = |r: &str| records.iter().position(|x| x == r).unwrap();
    assert_eq!(
        (at("new101") + 1, at("run2-a"), at("new100") - 1),
        (at("run2-a"), at("run2-a"), at("run2-a"))
    );
    assert_eq!(
        (at("new1") + 1, at("run2-b"), at("new0") - 1),
        (at("run2-b"), at("run2-b"), at("run2-b"))
    );
    // Expected 4: the unknown time last, never judged.
    assert_eq!(records[502], "unknown");
    assert_eq!(
        got[502].occurred,
        Some(zenkey::model::collection::Time::Unknown)
    );
}

/// #980's C2b and C2d (core §2.6): a replay's order. Its storage answers,
/// in no order, five events on occurrence chunks (§7.5's form 4) of run 7,
/// at seq 1 80 s old, seq 3 50 s old, seq 2 of an unknown time, seq 4 two
/// hours old, and run 9's seq 1 of an unknown time, and a put on a key
/// that ends in a ULID, which is no zk2 key. The two-hour-old one is
/// beyond the retention; the unknown times are never judged so, and come
/// after every known time, by seq within a run, run 7's before run 9's
/// (the order between two runs is unspecified, and the reference breaks
/// the tie by the run's value). Each delivery's in-band stamp is its key's
/// chunk.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_replay_orders_by_time_then_by_run_and_seq() {
    use zenkey::model::collection::Time;
    use zenkey::model::wire::{Event, Seq, Tag};
    let (_r1, ep) = router(None).await;
    let storage = client(&ep).await;
    let reader = client(&ep).await;
    let base = "zk2/lab/journal/journal.v1/events/entries";
    let now = SystemTime::now();
    let at = |ago: u64| {
        let s = (now - Duration::from_secs(ago))
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap();
        Time::Known {
            s: u32::try_from(s.as_secs()).unwrap(),
            ms: u16::try_from(s.subsec_millis()).unwrap(),
        }
    };
    let stamp = |run: u16, seq: u32| InBand {
        run: Run::U16(run),
        seq: Seq::new(seq).unwrap(),
    };
    let event = |run: u16, seq: u32, time: Time, record: &'static [u8]| {
        let e = Event {
            tag: Tag::NONE,
            stamp: stamp(run, seq),
            time,
            record,
        };
        (format!("{base}/{}", e.chunk()), e.write().unwrap())
    };
    let answers: Vec<(String, Vec<u8>)> = vec![
        event(7, 3, at(50), b"seq 3"),
        event(9, 1, Time::Unknown, b"run 9"),
        event(7, 4, at(7200), b"too old"),
        event(7, 2, Time::Unknown, b"unknown"),
        (
            format!("{base}/01j9zk6q6x5m2f4a8c0d3e7b9h"),
            Envelope::mutation(Tag::NONE, stamp(1, 10), b"ulid").write(),
        ),
        event(7, 1, at(80), b"seq 1"),
    ];
    let _q = storage
        .declare_queryable(format!("{base}/**"))
        .callback(move |q| {
            for (k, v) in &answers {
                let _ = q
                    .reply(k.clone(), v.clone())
                    .encoding(Encoding::ZENOH_BYTES)
                    .wait();
            }
        })
        .await
        .unwrap();
    let consumer = Consumer::for_tool(
        &reader,
        Arc::new(contract("journal.v1")),
        &["lab/journal"],
        &BTreeMap::new(),
    )
    .unwrap();
    let mut got = Vec::new();
    for _ in 0..50 {
        got = consumer
            .replay("events/entries", Duration::from_secs(3600), T)
            .await
            .unwrap();
        if got.len() == 4 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let records: Vec<String> = got
        .iter()
        .map(|d| String::from_utf8(d.sample.payload().to_bytes().into_owned()).unwrap())
        .collect();
    assert_eq!(
        records,
        ["seq 1", "seq 3", "unknown", "run 9"],
        "no ULID's key"
    );
    let stamps: Vec<Option<InBand>> = got.iter().map(|d| d.inband).collect();
    assert_eq!(
        stamps,
        [
            Some(stamp(7, 1)),
            Some(stamp(7, 3)),
            Some(stamp(7, 2)),
            Some(stamp(9, 1)),
        ],
        "an event's stamp is its key's chunk"
    );
}

fn plan() -> IfaceId {
    "mission_plan.v1".parse().unwrap()
}

fn vehicle(v: &str) -> Bindings {
    [("vehicle".to_owned(), vec![v.to_owned()])].into()
}

const ORIGIN: &str = "zk2/ground/fleet-mgr/mission_plan.v1/state/plans/vehicle-01";

/// How an owner comes up: its run store and its clock's offset.
#[derive(Default)]
struct Up {
    window_s: Option<u64>,
    store: Option<Arc<dyn RunStore>>,
    offset_ms: i64,
}

/// The owner, serving `plans/{vehicle}`, with writers for `vehicles`.
async fn fleet_mgr(
    s: &zenoh::Session,
    window_s: Option<u64>,
    vehicles: &[&str],
) -> (Service, BTreeMap<String, StateWriter>) {
    fleet_mgr_up(
        s,
        Up {
            window_s,
            ..Up::default()
        },
        vehicles,
    )
    .await
}

/// [`fleet_mgr`], brought up as `up` says.
async fn fleet_mgr_up(
    s: &zenoh::Session,
    up: Up,
    vehicles: &[&str],
) -> (Service, BTreeMap<String, StateWriter>) {
    let mut cfg = config("ground/fleet-mgr");
    cfg.tombstone_window_s = up.window_s;
    let mut b = ServiceBuilder::new(s, cfg);
    if let Some(store) = up.store {
        b.run_store(store).unwrap();
    }
    b.minter().simulate_offset(up.offset_ms);
    b.implement(imp("mission_plan.v1")).unwrap();
    b.expose(&plan(), "state/plans/{vehicle}").unwrap();
    b.serve_state(&plan()).unwrap();
    let mut svc = b.start().await.unwrap();
    let mut w = BTreeMap::new();
    for v in vehicles {
        w.insert(
            (*v).to_owned(),
            svc.state_writer(&plan(), "state/plans/{vehicle}", &vehicle(v))
                .await
                .unwrap(),
        );
    }
    (svc, w)
}

/// The run a running service's descriptor states (core §3.3).
fn described_run(svc: &Service) -> String {
    let d: serde_json::Value = serde_json::from_slice(&svc.descriptor_bytes()).unwrap();
    d["run"]
        .as_str()
        .expect("a descriptor states its run")
        .to_owned()
}

/// A consumer of `plan`, bound to the fleet manager, with `{vehicle} =
/// self.system` when `own_slice`.
async fn executor(s: &zenoh::Session, own_slice: bool) -> (Service, Consumer) {
    let mut cfg = config("vehicle-01/executor").bind("plan", &["ground/fleet-mgr"]);
    if own_slice {
        cfg.bindings
            .get_mut("plan")
            .unwrap()
            .params
            .insert("vehicle".to_owned(), "self.system".to_owned());
    }
    let mut b = ServiceBuilder::new(s, cfg);
    b.require("plan", plan(), false);
    let svc = b.start().await.unwrap();
    let c = svc
        .consumer("plan", Arc::new(contract("mission_plan.v1")))
        .unwrap();
    (svc, c)
}

/// The owner's answer with its in-band stamps (S2): what orders each key.
async fn answer(c: &Consumer, values: Option<&Bindings>) -> StateAnswer {
    // Asked again until the owner answers (#1028): under load a GET can
    // end at its timeout before the owner's reply arrives, which is no
    // answer, and nothing the owner holds moves meanwhile.
    let deadline = tokio::time::Instant::now() + common::SETTLE;
    loop {
        let a = c
            .get_answer("state/plans/{vehicle}", values, T)
            .await
            .unwrap();
        if !a.current.is_empty() {
            return a;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the owner did not answer"
        );
    }
}

/// Every sample a raw subscriber on `selector` hears, as it arrived: its
/// envelope, Encoding and Zenoh timestamp untouched.
type Raw = Arc<Mutex<Vec<Sample>>>;

async fn capture(s: &zenoh::Session, selector: &str) -> (zenoh::pubsub::Subscriber<()>, Raw) {
    let raw: Raw = Arc::default();
    let into = Arc::clone(&raw);
    let sub = s
        .declare_subscriber(selector.to_owned())
        .callback(move |smp: Sample| into.lock().unwrap().push(smp))
        .await
        .unwrap();
    (sub, raw)
}

/// A raw GET of `selector`, `All` + `None` as S4 asks (core 0.100): each
/// reply as it arrived, a snapshot's page as the per-key replies its
/// entries stand for ([`zenkey::inband::replies`]; #977's E3).
async fn raw_get(s: &zenoh::Session, selector: &str) -> Vec<Sample> {
    raw_pages(s, selector)
        .await
        .into_iter()
        .flat_map(|smp| match zenkey::inband::read(smp.clone()) {
            zenkey::inband::Read::Snapshot { page: Ok(p), .. } => zenkey::inband::replies(&smp, &p),
            _ => vec![smp],
        })
        .collect()
}

/// [`raw_get`] asked again until an owner answers (#1028): a GET under
/// load can end at its timeout before the owner's reply arrives, which is
/// no answer, and nothing the owner holds moves meanwhile.
async fn raw_get_answered(s: &zenoh::Session, selector: &str) -> Vec<Sample> {
    let deadline = tokio::time::Instant::now() + common::SETTLE;
    loop {
        let got = raw_get(s, selector).await;
        if !got.is_empty() {
            return got;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "no owner answered {selector}"
        );
    }
}

/// A raw GET of `selector`, `All` + `None`: each reply as it arrived, a
/// snapshot's pages whole.
async fn raw_pages(s: &zenoh::Session, selector: &str) -> Vec<Sample> {
    raw_get_under(s, selector, ConsolidationMode::None).await
}

/// A raw GET of `selector` under `consolidation`, each reply as it arrived.
async fn raw_get_under(
    s: &zenoh::Session,
    selector: &str,
    consolidation: ConsolidationMode,
) -> Vec<Sample> {
    let rx = s
        .get(selector)
        .target(QueryTarget::All)
        .consolidation(consolidation)
        .timeout(T)
        .await
        .unwrap();
    let mut out = Vec::new();
    while let Ok(r) = rx.recv_async().await {
        if let Ok(smp) = r.into_result() {
            out.push(smp);
        }
    }
    out
}

/// A put's in-band stamp and record, read from its raw payload.
fn sealed(s: &Sample) -> (InBand, Vec<u8>) {
    assert_eq!(
        s.encoding().to_string(),
        "zenoh/bytes",
        "an envelope's Encoding (core §7.2)"
    );
    let bytes = s.payload().to_bytes();
    let e = Envelope::parse(&bytes).expect("a mutation envelope");
    assert_eq!(e.header().form, wire::Form::Mutation);
    (e.stamp, e.record.to_vec())
}

/// A delete's in-band stamp, read from its raw attachment.
fn delete_stamp(s: &Sample) -> InBand {
    assert_eq!(s.kind(), SampleKind::Delete);
    let a = s.attachment().expect("a delete's envelope").to_bytes();
    DeleteStamp::parse(&a).expect("a delete envelope").stamp
}

/// §1: in-band stamps (S1, S2, core §4.3), and no per-put Zenoh timestamp
/// outside §4.3's table. Played twice: through R1, whose timestamping is
/// disabled, nothing of `plans/{vehicle}` carries a Zenoh timestamp,
/// which is #976's capture; through R2, which stamps, each put arrives
/// with R2's zid, its delete and its reply with none. `status`
/// (`status.v1`, which uses `freshness.v1`, `freshness.ttl_s` 60, on the
/// table) carries the owner's zid through either. Since #978's F4,
/// `health.v1`'s status uses `freshness.v2`, whose puts leave the table.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s1_in_band_stamps_and_no_per_put_hlc() {
    in_band_stamps(false).await;
    in_band_stamps(true).await;
}

async fn in_band_stamps(stamping: bool) {
    let through = if stamping {
        "R2, which stamps"
    } else {
        "R1, which does not"
    };
    let (r, ep) = router_with(
        None,
        &[(
            "timestamping/enabled",
            if stamping { "true" } else { "false" },
        )],
    )
    .await;
    let owner = client(&ep).await;
    let consumer = client(&ep).await;
    let third = client(&ep).await;
    let (_plans, plans) = capture(&consumer, "zk2/ground/fleet-mgr/mission_plan.v1/**").await;
    let (_status, status) = capture(&consumer, "zk2/ground/fleet-mgr/status.v1/**").await;
    let (_control, control) = capture(&consumer, "control/**").await;

    let mut b = ServiceBuilder::new(&owner, config("ground/fleet-mgr"));
    b.implement(imp("mission_plan.v1")).unwrap();
    b.implement(status_v1()).unwrap();
    let status_w = b
        .declare_state_writer(
            &"status.v1".parse().unwrap(),
            "state/status",
            &Bindings::new(),
        )
        .await
        .unwrap();
    let w = b
        .declare_state_writer(&plan(), "state/plans/{vehicle}", &vehicle("vehicle-01"))
        .await
        .unwrap();
    let svc = b.start().await.unwrap();
    let run = described_run(&svc);
    assert_ne!(
        owner.zid().to_string(),
        r.zid().to_string(),
        "the owner's session is not the router"
    );
    // Every writer matched before it puts (#1028): a put its session has
    // no matching subscription for yet is dropped at its source.
    let control_pub = third.declare_publisher("control/x").await.unwrap();
    eventually("subscribed", || async {
        w.writer().matching().await.unwrap()
            && status_w.writer().matching().await.unwrap()
            && control_pub.matching_status().await.unwrap().matching()
    })
    .await;

    // 1. v1, v2, the GET after v2, then the delete.
    let v1 = w.put("v1").await.unwrap();
    let v2 = w.put("v2").await.unwrap();
    let replies = raw_get_answered(&consumer, ORIGIN).await;
    assert_eq!(replies.len(), 1, "{through}: one reply");
    assert_eq!(
        &*replies[0].payload().to_bytes(),
        &v2.seal(b"v2")[..],
        "{through}: 2. the GET returns v2's bytes, its envelope included"
    );
    assert_eq!(
        replies[0].timestamp(),
        None,
        "{through}: 3. a reply carries no Zenoh timestamp"
    );
    let del = w.delete().await.unwrap();
    // 2. The control: an unstamped put of a third client's.
    control_pub.put("c").await.unwrap();
    // 3. v3 and v4 back to back.
    let v3 = w.put("v3").await.unwrap();
    let v4 = w.put("v4").await.unwrap();
    // 4. `status` twice, then its GET.
    let mark = status.lock().unwrap().len();
    status_w.put("one").await.unwrap();
    status_w.put("two").await.unwrap();

    eventually("every mutation arrives", || async {
        plans.lock().unwrap().len() >= 5
            && status.lock().unwrap().len() >= mark + 2
            && !control.lock().unwrap().is_empty()
    })
    .await;
    let got = plans.lock().unwrap().clone();
    assert_eq!(got.len(), 5, "{through}: {got:?}");

    // 1. Each put an envelope of the descriptor's run, the delete's
    //    attachment one too, each seq above the one before.
    let mut stamps = Vec::new();
    for (s, value) in got.iter().zip(["v1", "v2", "", "v3", "v4"]) {
        let stamp = if value.is_empty() {
            delete_stamp(s)
        } else {
            let (stamp, record) = sealed(s);
            assert_eq!(record, value.as_bytes(), "{through}: the record");
            stamp
        };
        assert_eq!(stamp.run.hex(), run, "{through}: the descriptor's run");
        stamps.push(stamp);
    }
    assert_eq!(
        stamps,
        [v1.stamp, v2.stamp, del.stamp, v3.stamp, v4.stamp],
        "{through}: the stamps the owner minted"
    );
    assert!(
        stamps.windows(2).all(|p| p[0].seq < p[1].seq),
        "{through}: each seq above the one before"
    );
    for v in [v1, v2, del, v3, v4] {
        assert_eq!(v.time, None, "the owner sets no Zenoh timestamp here");
    }

    // 3. No per-put HLC through R1; R2's zid on each put through R2.
    for s in &got {
        let ts = s.timestamp().map(|t| t.get_id().to_string());
        if stamping && s.kind() == SampleKind::Put {
            assert_eq!(ts, Some(r.zid().to_string()), "{through}: the router's zid");
        } else {
            assert_eq!(ts, None, "{through}: no Zenoh timestamp on {:?}", s.kind());
        }
    }
    let c = control.lock().unwrap()[0].clone();
    assert_eq!(
        c.timestamp().map(|t| t.get_id().to_string()),
        stamping.then(|| r.zid().to_string()),
        "{through}: the control's put"
    );

    // 4. v4's seq is v3's plus 1.
    assert_eq!(v4.stamp.seq.get(), v3.stamp.seq.get() + 1);

    // 5. `status` carries the owner's own Zenoh timestamp, increasing.
    let puts: Vec<Sample> = status.lock().unwrap()[mark..].to_vec();
    let times: Vec<_> = puts
        .iter()
        .map(|s| *s.timestamp().expect("a table resource's stamp"))
        .collect();
    assert!(
        times
            .iter()
            .all(|t| t.get_id().to_string() == owner.zid().to_string()),
        "{through}: the owner's zid"
    );
    assert!(times[1] > times[0], "{through}: the second above the first");
    for s in &puts {
        assert_eq!(sealed(s).0.run.hex(), run, "{through}: status's run");
    }
    let reply = raw_get_answered(&consumer, "zk2/ground/fleet-mgr/status.v1/state/status").await;
    assert_eq!(
        reply[0].timestamp().map(|t| t.get_id().to_string()),
        Some(owner.zid().to_string()),
        "{through}: the reply carries the mutation's stamp (S2)"
    );
    drop(w);
    svc.close().await.unwrap();
}

/// `status.v1`: one state, `freshness.ttl_s` 60, under `freshness.v1`, so
/// core §4.3's table lists it (row 1) and its puts carry the owner's Zenoh
/// timestamp. Never published.
fn status_v1() -> zenkey::Implementation {
    let text = "[interface]\nname = \"status\"\nmajor = 1\nminor = 0\nuses = [\"freshness.v1\"]\n\
                [resources.status]\nkind = \"state\"\ntype = { raw = \"text/plain\" }\n\
                annotations = { \"freshness.ttl_s\" = 60 }\n";
    let l = zenkey::model::contract::load_str(text, std::path::Path::new("."), None);
    zenkey::Implementation::new(l.contract.unwrap_or_else(|| panic!("{}", l.report)))
}

/// §2: within the window, a deleted key answers `reply_del` whose
/// attachment is the delete's envelope, alone and inside the collection;
/// the live key answers the bytes the owner put.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s2_a_reply_del_carries_the_delete_envelope() {
    let (_r1, ep) = router(None).await;
    let (_mgr, w) = fleet_mgr(&client(&ep).await, None, &["a", "b"]).await;
    let tool = client(&ep).await;
    let (_ex, c) = executor(&client(&ep).await, false).await;
    let a = w["a"].put("pa").await.unwrap();
    w["b"].put("pb").await.unwrap();
    let del = w["b"].delete().await.unwrap();
    const A: &str = "zk2/ground/fleet-mgr/mission_plan.v1/state/plans/a";
    const B: &str = "zk2/ground/fleet-mgr/mission_plan.v1/state/plans/b";

    // Asked again until the owner answers (#1028): the tool's session is
    // new, and under load its first GET found no queryable and came back
    // empty (`left: 0`, once in 59 loaded runs of this binary).
    let b = raw_get_answered(&tool, B).await;
    assert_eq!(b.len(), 1, "{b:?}");
    assert_eq!(delete_stamp(&b[0]), del.stamp, "the delete's envelope");
    assert_eq!(b[0].timestamp(), None);
    let all = raw_get(&tool, "zk2/ground/fleet-mgr/mission_plan.v1/state/plans/*").await;
    let by_key: BTreeMap<&str, &Sample> = all.iter().map(|s| (s.key_expr().as_str(), s)).collect();
    assert_eq!(by_key.len(), 2);
    assert_eq!(&*by_key[A].payload().to_bytes(), &a.seal(b"pa")[..]);
    assert_eq!(delete_stamp(by_key[B]), del.stamp);

    // The consumer reads the same: the deletion with its in-band stamp.
    let got = answer(&c, None).await;
    assert_eq!(got.inband.get(B), Some(&del.stamp));
    assert_eq!(got.inband.get(A), Some(&a.stamp));
    assert!(
        got.current
            .iter()
            .any(|c| c.key() == B && matches!(c, Current::Deleted { .. }))
    );
}

/// §3 (step 2): the consumer's GET (`All` + `None`, set explicitly by
/// `Consumer::get`) is answered by the owner alone, under its in-band
/// stamp. Step 1, the storage finding read from the routers' admin space,
/// is a tool's (`zenctl doctor`, #612).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s3_the_owner_is_authoritative() {
    let (_r1, ep) = router(None).await;
    let owner = client(&ep).await;
    let (mgr, w) = fleet_mgr(&owner, None, &["vehicle-01"]).await;
    let (_ex, c) = executor(&client(&ep).await, true).await;
    let t = w["vehicle-01"].put("mine").await.unwrap();
    let now = answer(&c, None).await;
    assert_eq!(now.current.len(), 1, "one answer: the owner's");
    assert_eq!(now.inband.get(ORIGIN), Some(&t.stamp));
    assert_eq!(t.stamp.run.hex(), described_run(&mgr));
}

/// Two sites: the ground (R1) with the owner, the vehicle (R2) with its
/// archive and the executor, linked by a cuttable link.
struct Sites {
    link: common::Link,
    ground: zenoh::Session,
    vehicle: zenoh::Session,
    /// The vehicle archive's watch session (#830): where it learns the
    /// owner came back, however short the outage was.
    vehicle_watch: zenoh::Session,
    _routers: (zenoh::Session, zenoh::Session),
}

async fn sites() -> Sites {
    let (r1, ep1) = router(None).await;
    let link = link_to(&ep1).await;
    let (r2, ep2) = router_via(&link).await;
    Sites {
        ground: client(&ep1).await,
        vehicle: client(&ep2).await,
        vehicle_watch: client(&ep2).await,
        link,
        _routers: (r1, r2),
    }
}

fn recorded(selector: &str) -> Recorded {
    Recorded {
        owner: common::addr("ground/fleet-mgr"),
        selector: selector.to_owned(),
        implementation: imp("mission_plan.v1"),
    }
}

/// The vehicle's archive on `s`, its owners' appearances heard on `watch`
/// (#830): a session of its own, since it reads their presence on `s`.
async fn vehicle_archive(s: &zenoh::Session, watch: &zenoh::Session, peers: &[&str]) -> Archive {
    Archive::start(
        s,
        ArchiveConfig {
            service: config("vehicle-01/archive"),
            records: vec![recorded(ORIGIN)],
            peers: peers.iter().map(|p| common::addr(p)).collect(),
            unconfirmed_horizon: None,
            watch: Some(watch.clone()),
        },
    )
    .await
    .unwrap()
}

async fn wait_owner_seen(s: &zenoh::Session, present: bool) {
    eventually(
        if present {
            "the owner is visible"
        } else {
            "the owner is gone"
        },
        || async {
            zenkey::presence::liveliness_keys(s, "zk2/ground/fleet-mgr/@zk/instance/*", T)
                .await
                .unwrap()
                .is_empty()
                != present
        },
    )
    .await;
}

/// §4: with the link cut, the owner is silent; the archive gives v3's
/// bytes as the owner put them, its envelope included, with its type
/// identity, as last-known.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s4_last_known_from_an_archive() {
    let x = sites().await;
    let (_mgr, w) = fleet_mgr(&x.ground, None, &["vehicle-01"]).await;
    let arch = vehicle_archive(&x.vehicle, &x.vehicle_watch, &[]).await;
    let (_ex, c) = executor(&x.vehicle, true).await;
    wait_owner_seen(&x.vehicle, true).await;
    eventually("the archive records", || async {
        w["vehicle-01"].put("v2").await.unwrap();
        arch.confirmed(ORIGIN) == Some(true)
    })
    .await;
    // v3, once, and the archive holding exactly it before the cut.
    let t3 = w["vehicle-01"].put("v3").await.unwrap();
    let archived = archive::archive_key(&common::addr("vehicle-01/archive"), ORIGIN);
    eventually("the archive recorded v3", || async {
        raw_get(&x.vehicle, &archived)
            .await
            .first()
            .is_some_and(|s| *s.payload().to_bytes() == t3.seal(b"v3")[..])
    })
    .await;
    x.link.cut();
    wait_owner_seen(&x.vehicle, false).await;
    assert!(matches!(
        c.get("state/plans/{vehicle}", None, T).await.unwrap(),
        StateGet::Silent
    ));
    // The archive's reply: v3's bytes verbatim, envelope included (§4.4).
    let raw = raw_get(&x.vehicle, &archived).await;
    assert_eq!(raw.len(), 1);
    assert_eq!(sealed(&raw[0]), (t3.stamp, b"v3".to_vec()));
    let lk = archive::last_known(&x.vehicle, &common::addr("vehicle-01/archive"), ORIGIN, T)
        .await
        .unwrap()
        .expect("the archive answers");
    assert_eq!(lk.value.as_deref(), Some(&b"v3"[..]), "its record");
    assert_eq!(lk.inband, Some(t3.stamp), "the owner's in-band stamp");
    assert_ne!(
        lk.timestamp.map(|t| t.get_id().to_string()),
        Some(x.ground.zid().to_string()),
        "plain state carries no Zenoh timestamp of its owner's (a router's at most)"
    );
    assert_eq!(lk.identity["iface"], "mission_plan.v1");
    assert_eq!(
        lk.identity["contract"],
        zenkey::Implementation::new(contract("mission_plan.v1"))
            .fingerprint()
            .to_string()
    );
    assert_eq!(lk.identity["type"]["kind"], "raw");
    // The same, over a pattern (#671): every origin the archive holds that
    // the pattern selects, here the one it recorded.
    let all = archive::last_known_all(
        &x.vehicle,
        &common::addr("vehicle-01/archive"),
        "zk2/ground/fleet-mgr/mission_plan.v1/state/plans/*",
        T,
    )
    .await
    .unwrap();
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0].origin, ORIGIN);
    assert_eq!(all[0].value.as_deref(), Some(&b"v3"[..]));
}

/// §5: alignment after reconnect drops a key only on a `reply_del`, keeps
/// it unconfirmed on an empty reply set, and aligns from an owner-side
/// archive while the owner is gone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s5_alignment_after_reconnect() {
    let lk = |s: &zenoh::Session| {
        let s = s.clone();
        async move {
            archive::last_known(&s, &common::addr("vehicle-01/archive"), ORIGIN, T)
                .await
                .unwrap()
        }
    };
    // 1. Deleted during the cut, within W: dropped after the heal.
    {
        let x = sites().await;
        let (_mgr, w) = fleet_mgr(&x.ground, None, &["vehicle-01"]).await;
        let arch = vehicle_archive(&x.vehicle, &x.vehicle_watch, &[]).await;
        wait_owner_seen(&x.vehicle, true).await;
        eventually("recorded", || async {
            w["vehicle-01"].put("p").await.unwrap();
            arch.confirmed(ORIGIN) == Some(true)
        })
        .await;
        x.link.cut();
        wait_owner_seen(&x.vehicle, false).await;
        w["vehicle-01"].delete().await.unwrap();
        x.link.heal();
        eventually("dropped on the owner's reply_del", || async {
            lk(&x.vehicle).await.is_some_and(|l| l.value.is_none())
        })
        .await;
    }
    // 2. The same, but the archive's read is refused once: nothing dropped,
    //    served unconfirmed.
    {
        let x = sites().await;
        let (_mgr, w) = fleet_mgr(&x.ground, None, &["vehicle-01"]).await;
        let arch = vehicle_archive(&x.vehicle, &x.vehicle_watch, &[]).await;
        wait_owner_seen(&x.vehicle, true).await;
        eventually("recorded", || async {
            w["vehicle-01"].put("p").await.unwrap();
            arch.confirmed(ORIGIN) == Some(true)
        })
        .await;
        x.link.cut();
        wait_owner_seen(&x.vehicle, false).await;
        w["vehicle-01"].delete().await.unwrap();
        // The access control refuses the archive's reads, its retries included.
        arch.refuse_next_reads(u32::MAX);
        x.link.heal();
        eventually("kept, unconfirmed", || async {
            arch.confirmed(ORIGIN) == Some(false)
        })
        .await;
        let l = lk(&x.vehicle).await.expect("still served");
        assert_eq!(l.value.as_deref(), Some(&b"p"[..]));
        assert!(!l.confirmed);
    }
    // 3. The owner is gone; an archive on its side recorded the delete.
    {
        let x = sites().await;
        let (mgr, w) = fleet_mgr(&x.ground, None, &["vehicle-01"]).await;
        let _ground_arch = Archive::start(
            &x.ground,
            ArchiveConfig {
                service: config("ground/archive"),
                records: vec![recorded(
                    "zk2/ground/fleet-mgr/mission_plan.v1/state/plans/*",
                )],
                peers: vec![],
                unconfirmed_horizon: None,
                watch: None,
            },
        )
        .await
        .unwrap();
        let arch = vehicle_archive(&x.vehicle, &x.vehicle_watch, &["ground/archive"]).await;
        wait_owner_seen(&x.vehicle, true).await;
        eventually("recorded", || async {
            w["vehicle-01"].put("p").await.unwrap();
            arch.confirmed(ORIGIN) == Some(true)
        })
        .await;
        x.link.cut();
        wait_owner_seen(&x.vehicle, false).await;
        w["vehicle-01"].delete().await.unwrap();
        drop(w);
        mgr.close().await.unwrap();
        x.link.heal();
        eventually("dropped on the owner-side archive's reply_del", || async {
            lk(&x.vehicle).await.is_some_and(|l| l.value.is_none())
        })
        .await;
    }
}

/// §5 step 4 (core §4.4; #980 C3): both archives are given the deployment
/// catalog, so each reply's attachment is the compact form, 3 bytes, where
/// a JSON one states the same identity in some hundred. The vehicle's
/// archive, starting with nothing while the link is cut and the owner gone,
/// aligns from the owner-side archive and holds v4 confirmed, as that
/// archive's compact attachment says, its bit read with no catalog. A
/// consumer holding the catalog reads the identity the JSON form states;
/// holding none, `confirmed` alone, the identity `unknown_catalog`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s5_the_compact_attachment() {
    use zenkey::model::canonical::Fingerprint;
    let revision = contract("mission_plan.v1");
    let mut catalog = zenkey::model::catalog::Catalog::new(0).unwrap();
    catalog
        .push(revision.iface.clone(), Fingerprint::of(&revision))
        .unwrap();
    let x = sites().await;
    let (mgr, w) = fleet_mgr(&x.ground, None, &["vehicle-01"]).await;
    // The owner-side archives watch a router of their own, which no owner
    // reaches, so they align only when asked: an alignment of their own at
    // the owner's token, still retrying when the owner goes, would read
    // nothing and leave the key unconfirmed (core §4.4, "Retrying").
    let (_quiet_router, quiet_ep) = router(None).await;
    let quiet = client(&quiet_ep).await;
    let on_side = |address: &str| ArchiveConfig {
        service: config(address),
        records: vec![recorded(
            "zk2/ground/fleet-mgr/mission_plan.v1/state/plans/*",
        )],
        peers: vec![],
        unconfirmed_horizon: None,
        watch: Some(quiet.clone()),
    };
    let ground_arch = Archive::start_under(&x.ground, on_side("ground/archive"), catalog.clone())
        .await
        .unwrap();
    // The JSON form's twin: an archive given no catalog.
    let json_arch = Archive::start(&x.ground, on_side("ground/json-archive"))
        .await
        .unwrap();
    eventually("both owner-side archives record v4", || async {
        w["vehicle-01"].put("v4").await.unwrap();
        ground_arch.confirmed(ORIGIN) == Some(true) && json_arch.confirmed(ORIGIN) == Some(true)
    })
    .await;
    // Each aligned once on the owner's answer, before the cut.
    eventually("both aligned on the owner's answer", || async {
        let (g, j) = (ground_arch.align(T).await, json_arch.align(T).await);
        g.is_ok_and(|a| a.confirmed == 1)
            && j.is_ok_and(|a| a.confirmed == 1)
            && ground_arch.confirmed(ORIGIN) == Some(true)
            && json_arch.confirmed(ORIGIN) == Some(true)
    })
    .await;
    let attachment = |s: &Sample| s.attachment().map(|a| a.to_bytes().into_owned());
    let compact = raw_get(
        &x.ground,
        &archive::archive_key(&common::addr("ground/archive"), ORIGIN),
    )
    .await;
    let json = raw_get(
        &x.ground,
        &archive::archive_key(&common::addr("ground/json-archive"), ORIGIN),
    )
    .await;
    let (compact, json) = (
        attachment(&compact[0]).unwrap(),
        attachment(&json[0]).unwrap(),
    );
    eprintln!(
        "state.md §5 step 4: the attachment, compact {} B against JSON {} B",
        compact.len(),
        json.len()
    );
    assert_eq!(compact.len(), 3, "the compact form");
    assert!(json.len() > 100, "the JSON form: {} B", json.len());

    // The owner goes while the link is cut; the vehicle's archive starts
    // with nothing, its peer the owner-side archive.
    x.link.cut();
    drop(w);
    mgr.close().await.unwrap();
    let arch = Archive::start_under(
        &x.vehicle,
        ArchiveConfig {
            service: config("vehicle-01/archive"),
            records: vec![recorded(ORIGIN)],
            peers: vec![common::addr("ground/archive")],
            unconfirmed_horizon: None,
            watch: Some(x.vehicle_watch.clone()),
        },
        catalog.clone(),
    )
    .await
    .unwrap();
    assert_eq!(arch.confirmed(ORIGIN), None, "it holds nothing yet");
    x.link.heal();
    // Its own alignment at the peer's token can run before the route to the
    // peer's queryable crossed (core §4.4, "Retrying"): asked again here,
    // since what is under test is the bit it reads, not when it reads it.
    eventually(
        "aligned from the owner-side archive's compact attachment",
        || async {
            arch.confirmed(ORIGIN) == Some(true) || {
                let _ = arch.align(T).await;
                false
            }
        },
    )
    .await;
    let vehicle = common::addr("vehicle-01/archive");
    let raw = raw_get(&x.vehicle, &archive::archive_key(&vehicle, ORIGIN)).await;
    assert_eq!(attachment(&raw[0]).map(|a| a.len()), Some(3));

    // Holding the catalog: the identity the JSON form states.
    let held = zenkey::presence::Held::new(Arc::new(vec![catalog]), vec![Arc::new(revision)]);
    let lk = archive::last_known_through(&x.vehicle, &vehicle, ORIGIN, &held, T)
        .await
        .unwrap()
        .expect("the archive answers");
    let twin = archive::last_known(&x.ground, &common::addr("ground/json-archive"), ORIGIN, T)
        .await
        .unwrap()
        .expect("the JSON archive answers");
    assert_eq!(lk.value.as_deref(), Some(&b"v4"[..]));
    assert!(lk.confirmed);
    assert_eq!(lk.unresolved, None);
    assert_eq!(lk.identity, twin.identity, "the JSON form's identity");
    assert_eq!(lk.identity["iface"], "mission_plan.v1");
    // Holding none: `confirmed`, and no identity, never guessed.
    let blind = archive::last_known(&x.vehicle, &vehicle, ORIGIN, T)
        .await
        .unwrap()
        .expect("the archive answers");
    assert!(blind.confirmed, "the bit needs no catalog");
    assert_eq!(blind.identity["iface"], serde_json::Value::Null);
    assert!(
        blind
            .unresolved
            .as_deref()
            .is_some_and(|w| w.starts_with("unknown_catalog")),
        "{:?}",
        blind.unresolved
    );
    // Over a pattern too.
    let all = archive::last_known_all_through(
        &x.vehicle,
        &vehicle,
        "zk2/ground/fleet-mgr/mission_plan.v1/state/plans/*",
        &held,
        T,
    )
    .await
    .unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].identity, twin.identity);
}

/// §6 step 1 (core 0.100, #977's E3): a delete during an outage reaches the
/// archive after the heal whatever the window. Within it, the owner's
/// snapshot answers the plan's key with its tombstone, and the archive holds
/// the deletion; beyond it, with a snapshot of no entry, positive evidence
/// by the omission rule, and the archive drops the key.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s6_a_window_shorter_than_the_outage() {
    for (window, tombstone) in [(5u64, true), (1u64, false)] {
        let x = sites().await;
        let (_mgr, w) = fleet_mgr(&x.ground, Some(window), &["vehicle-01"]).await;
        let arch = vehicle_archive(&x.vehicle, &x.vehicle_watch, &[]).await;
        wait_owner_seen(&x.vehicle, true).await;
        eventually("recorded", || async {
            w["vehicle-01"].put("p").await.unwrap();
            arch.confirmed(ORIGIN) == Some(true)
        })
        .await;
        x.link.cut();
        wait_owner_seen(&x.vehicle, false).await;
        w["vehicle-01"].delete().await.unwrap();
        tokio::time::sleep(Duration::from_secs(2)).await;
        x.link.heal();
        wait_owner_seen(&x.vehicle, true).await;
        let lk = || async {
            archive::last_known(&x.vehicle, &common::addr("vehicle-01/archive"), ORIGIN, T)
                .await
                .unwrap()
        };
        if tombstone {
            eventually("W covers the outage: the snapshot's tombstone", || async {
                lk().await.is_some_and(|l| l.value.is_none())
            })
            .await;
        } else {
            eventually(
                "beyond W: dropped on the owner's snapshot of no entry",
                || async { lk().await.is_none() },
            )
            .await;
        }
    }
}

/// A session with a pinned zid, as an owner that must catch up uses.
/// One put's arrival at a raw subscriber on `ORIGIN`, the first sample
/// after `from`: its stamp and its first byte, CH.
async fn heard(raw: &Raw, from: usize, what: &str) -> (InBand, u8) {
    eventually(what, || async { raw.lock().unwrap().len() > from }).await;
    let s = raw.lock().unwrap()[from].clone();
    let ch = s.payload().to_bytes()[0];
    (sealed(&s).0, ch)
}

/// §7 step 1, a record: rev 10 under run n; the owner restarts with its
/// clock 5 s behind and reads its record; rev 11 comes under run n + 1,
/// which the record holds before rev 11 is put and the new descriptor
/// states; the consumer accepts it as another run's.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s7_a_run_record_persists_across_a_restart() {
    let (_r1, ep) = router(None).await;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fleet-mgr.run");
    let store = || -> Arc<dyn RunStore> { Arc::new(FileRunStore::new(&path)) };
    let mut order = ValueOrder::new();

    let s = client(&ep).await;
    let (mgr, w) = fleet_mgr_up(
        &s,
        Up {
            store: Some(store()),
            ..Up::default()
        },
        &["vehicle-01"],
    )
    .await;
    let rev10 = w["vehicle-01"].put("rev10").await.unwrap();
    let n = match rev10.stamp.run {
        Run::U16(n) => n,
        other => panic!("a counter's run, not {other:?}"),
    };
    assert_eq!(described_run(&mgr), rev10.stamp.run.hex());
    assert_eq!(std::fs::read(&path).unwrap(), n.to_be_bytes());
    assert!(order.accept_mark(ORIGIN, Mark::InBand(rev10.stamp)));
    drop(w);
    mgr.close().await.unwrap();
    s.close().await.unwrap();

    // The restart: 5 s behind, its record read.
    let s = client(&ep).await;
    let (mgr, w) = fleet_mgr_up(
        &s,
        Up {
            store: Some(store()),
            offset_ms: -5000,
            ..Up::default()
        },
        &["vehicle-01"],
    )
    .await;
    // Durable before anything is written under it, and stated.
    assert_eq!(std::fs::read(&path).unwrap(), (n + 1).to_be_bytes());
    assert_eq!(described_run(&mgr), Run::U16(n + 1).hex());
    let rev11 = w["vehicle-01"].put("rev11").await.unwrap();
    assert_eq!(rev11.stamp.run, Run::U16(n + 1), "run n + 1");
    assert!(
        order.accept_mark(ORIGIN, Mark::InBand(rev11.stamp)),
        "the consumer accepts rev 11, another run's, whatever the clock"
    );
    let rev12 = w["vehicle-01"].put("rev12").await.unwrap();
    assert!(order.accept_mark(ORIGIN, Mark::InBand(rev12.stamp)));
    assert!(
        !order.accept_mark(ORIGIN, Mark::InBand(rev11.stamp)),
        "by seq within run n + 1 from then on"
    );
    drop(w);
    mgr.close().await.unwrap();
}

/// §7 step 2, no record: each start draws a 32-bit run, its envelopes'
/// CH `0x10` and the descriptor's `run` 8 hex digits, the two starts' runs
/// apart, and the consumer accepts rev 11 whatever the clock. Likewise a
/// record at 0xFFFF, spent, left as it is, and one that cannot be read,
/// never reset.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s7_no_record_takes_a_random_32_bit_run() {
    let (_r1, ep) = router(None).await;
    let tool = client(&ep).await;
    let (_sub, raw) = capture(&tool, ORIGIN).await;
    let dir = tempfile::tempdir().unwrap();
    let spent = dir.path().join("spent.run");
    std::fs::write(&spent, [0xff, 0xff]).unwrap();
    let unreadable = dir.path().join("unreadable.run");
    std::fs::write(&unreadable, b"abc").unwrap();

    let mut order = ValueOrder::new();
    let mut runs = Vec::new();
    for (i, (record, offset_ms)) in [
        (None, 0),
        (None, -5000),
        (Some(&spent), 0),
        (Some(&unreadable), 0),
    ]
    .into_iter()
    .enumerate()
    {
        let s = client(&ep).await;
        let (mgr, w) = fleet_mgr_up(
            &s,
            Up {
                store: record.map(|p| Arc::new(FileRunStore::new(p)) as Arc<dyn RunStore>),
                offset_ms,
                ..Up::default()
            },
            &["vehicle-01"],
        )
        .await;
        eventually("subscribed", || async {
            w["vehicle-01"].writer().matching().await.unwrap()
        })
        .await;
        let from = raw.lock().unwrap().len();
        let rev = w["vehicle-01"].put(format!("rev{}", 10 + i)).await.unwrap();
        let (stamp, ch) = heard(&raw, from, "the put arrives").await;
        assert_eq!(stamp, rev.stamp);
        assert!(matches!(stamp.run, Run::U32(_)), "a 32-bit run: {stamp:?}");
        assert_eq!(ch, 0x10, "CH: a mutation, a 32-bit run, tag 0");
        let described = described_run(&mgr);
        assert_eq!(described.len(), 8, "8 hex digits: {described}");
        assert_eq!(described, stamp.run.hex());
        assert!(
            order.accept_mark(ORIGIN, Mark::InBand(stamp)),
            "start {i}: the consumer accepts it, whatever the clock"
        );
        runs.push(stamp.run);
        drop(w);
        mgr.close().await.unwrap();
        s.close().await.unwrap();
    }
    assert_ne!(runs[0], runs[1], "two starts, two runs");
    assert_eq!(
        std::fs::read(&spent).unwrap(),
        [0xff, 0xff],
        "left as it is"
    );
    assert_eq!(std::fs::read(&unreadable).unwrap(), b"abc", "never reset");
}

/// §7 step 3, before the wrap: the next seq set to 2^24 − 2, three writes,
/// the third under a new run at seq 0, the descriptor stating it put
/// before it; the consumer accepts the third as another run's.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s7_the_run_changes_before_the_seq_wraps() {
    let (_r1, ep) = router(None).await;
    let s = client(&ep).await;
    let tool = client(&ep).await;
    let (_desc, descriptors) = capture(&tool, "zk2/ground/fleet-mgr/@zk/instance/*").await;
    // The subscription routed before the owner starts (#1244). A declared
    // subscription is not yet the router's: a put the router routes before
    // it holds the declaration reaches nobody, and Zenoh keeps nothing for
    // a subscriber that comes late. Under load the owner was up and had put
    // both its descriptors 2.5 ms after this capture, while the first put
    // from its session reached the tool after 23 ms. The descriptor has no
    // writer whose matching the test could wait for, as the others do, so
    // a put from the owner's session on a key the capture holds stands in.
    eventually("the descriptors' subscription is routed", || async {
        s.put("zk2/ground/fleet-mgr/@zk/instance/routed", "")
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
        !descriptors.lock().unwrap().is_empty()
    })
    .await;
    // A probe still on its way is no descriptor: one that lands after the
    // clear is dropped by its key below.
    descriptors.lock().unwrap().clear();
    let (mgr, w) = fleet_mgr(&s, None, &["vehicle-01"]).await;
    let w = &w["vehicle-01"];
    let n = mgr.minter().run();
    mgr.minter().simulate_seq(16_777_214);
    let mut order = ValueOrder::new();
    let first = w.put("a").await.unwrap();
    let second = w.put("b").await.unwrap();
    assert_eq!(
        (first.stamp.run, first.stamp.seq.get()),
        (n, 16_777_214),
        "the first at 2^24 − 2 of run n"
    );
    assert_eq!(
        (second.stamp.run, second.stamp.seq.get()),
        (n, 16_777_215),
        "the second at 2^24 − 1"
    );
    let third = w.put("c").await.unwrap();
    assert_ne!(third.stamp.run, n, "a new run");
    assert_eq!(third.stamp.seq.get(), 0, "from seq 0");
    // The owner's order: its descriptor states the new run once the third
    // is put, since the run changes, and the descriptor is put, before the
    // third's stamp is handed out.
    assert_eq!(described_run(&mgr), third.stamp.run.hex());
    // Said with what was heard, so a failure tells a put that never came
    // from one that came and stated another run (#1244).
    let deadline = tokio::time::Instant::now() + common::SETTLE;
    loop {
        let heard: Vec<String> = descriptors
            .lock()
            .unwrap()
            .iter()
            .filter(|d| !d.key_expr().as_str().ends_with("/routed"))
            .map(|d| {
                serde_json::from_slice::<serde_json::Value>(&d.payload().to_bytes())
                    .ok()
                    .and_then(|v| v["run"].as_str().map(str::to_owned))
                    .unwrap_or_else(|| "?".into())
            })
            .collect();
        if heard.contains(&third.stamp.run.hex()) {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "never: the descriptor stating the new run {} arrives; heard {heard:?}",
            third.stamp.run.hex()
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    for (v, accepted) in [(first, true), (second, true), (third, true)] {
        assert_eq!(
            order.accept_mark(ORIGIN, Mark::InBand(v.stamp)),
            accepted,
            "{v:?}"
        );
    }
    assert_eq!(mgr.minter().run(), third.stamp.run);
}

/// What a late joiner received of one key, in arrival order: each value
/// and its mark, whichever path brought it.
type Arrivals = Arc<Mutex<Vec<(String, Mark)>>>;

fn arrived(into: &Arrivals, sample: &Sample, mark: Option<Mark>) {
    into.lock().unwrap().push((
        String::from_utf8_lossy(&sample.payload().to_bytes()).into_owned(),
        mark.expect("an owner stamps every mutation in band (S1)"),
    ));
}

/// The late joiner's seed: S4's GET, each value with its in-band mark.
fn seeded(into: &Arrivals, got: &StateAnswer) {
    for cur in &got.current {
        if let Current::Value { sample, .. } = cur {
            arrived(into, sample, got.mark(cur));
        }
    }
}

/// What a consumer holds of [`ORIGIN`] after `arrivals`: §4.3's consumer
/// rule over each in order, from the first ([`ValueOrder`]).
fn consumer_holds(arrivals: &[(String, Mark)]) -> &str {
    let mut order = ValueOrder::new();
    let mut held = "";
    for (v, m) in arrivals {
        if order.accept_mark(ORIGIN, *m) {
            held = v.as_str();
        }
    }
    held
}

/// What a tool holds of [`ORIGIN`] after `arrivals`: §4.2's merge by each
/// value's in-band stamp, over each in order (observer §4.1): by seq within
/// one run, the later arrival across two.
fn tool_holds(arrivals: &[(String, Mark)]) -> Vec<&str> {
    let mut held = Held::Nothing;
    let mut kept = Vec::new();
    for (v, m) in arrivals {
        if admits_mark(held, Some(*m)) {
            held = held.after_mark(Some(*m));
            kept.push(v.as_str());
        }
    }
    kept
}

/// §7 step 4's late joiners across a restart (core §4.2, §4.3). A consumer
/// and a tool each seeded rev 10, in §10's order. The owner restarts, a
/// new instance with no record, and writes rev 11, then rev 12, under its
/// new run. The consumer orders by S7 from its first value on, its seed's
/// reply included: it accepts rev 11, another run's, then rev 12. The tool
/// keeps the later arrival across two runs: rev 11, then rev 12 (the
/// fleet's seeded subscriptions do so on the bus,
/// `zenkey-fleet/tests/seeding.rs`).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s7_late_joiners_across_runs() {
    let (_r1, ep) = router(None).await;
    let (_ex, c) = executor(&client(&ep).await, true).await;
    let s = client(&ep).await;
    let (mgr, w) = fleet_mgr(&s, None, &["vehicle-01"]).await;
    let rev10 = w["vehicle-01"].put("rev10").await.unwrap();

    // The late joiner: the subscription first, then S4's GET (core §4.2).
    let got: Arrivals = Arc::default();
    let live = Arc::clone(&got);
    let _sub = c
        .subscribe("state/plans/{vehicle}", move |d| {
            arrived(&live, &d.sample, d.mark());
        })
        .await
        .unwrap();
    seeded(&got, &answer(&c, None).await);
    // The seed's reply, and the subscription's copy of rev 10 when its put
    // reached the router after the subscription did: one mutation, one
    // stamp, whichever path brought it.
    let seeds = got.lock().unwrap().len();
    assert!(seeds >= 1, "the seed's reply");
    assert!(
        got.lock()
            .unwrap()
            .iter()
            .all(|(v, m)| v == "rev10" && *m == Mark::InBand(rev10.stamp)),
        "rev 10 alone, with its stamp"
    );

    // The restart: a new instance, no record, its clock 5 s behind.
    drop(w);
    mgr.close().await.unwrap();
    s.close().await.unwrap();
    let s = client(&ep).await;
    let (mgr, w) = fleet_mgr_up(
        &s,
        Up {
            offset_ms: -5000,
            ..Up::default()
        },
        &["vehicle-01"],
    )
    .await;
    // The new instance's writer matched before it puts (#1028): a put its
    // session has no matching subscription for yet is dropped at source.
    eventually(
        "the new instance's writer matches the subscription",
        || async { w["vehicle-01"].writer().matching().await.unwrap() },
    )
    .await;
    let rev11 = w["vehicle-01"].put("rev11").await.unwrap();
    let rev12 = w["vehicle-01"].put("rev12").await.unwrap();
    assert_ne!(rev11.stamp.run, rev10.stamp.run, "a new run");
    assert_eq!(rev12.stamp.run, rev11.stamp.run, "one run");
    eventually("rev 11 and rev 12 arrive", || async {
        got.lock().unwrap().len() == seeds + 2
    })
    .await;
    let arrivals = got.lock().unwrap().clone();
    assert_eq!(
        arrivals[seeds..]
            .iter()
            .map(|(v, _)| v.as_str())
            .collect::<Vec<_>>(),
        ["rev11", "rev12"]
    );

    // The consumer: §4.3's consumer rule over every arrival, the seed's first.
    let mut order = ValueOrder::new();
    let consumer: Vec<&str> = arrivals
        .iter()
        .filter(|(_, m)| order.accept_mark(ORIGIN, *m))
        .map(|(v, _)| v.as_str())
        .collect();
    assert_eq!(
        consumer,
        ["rev10", "rev11", "rev12"],
        "another run's value is accepted, and ordered by seq within it"
    );
    // The tool: §4.2's merge, the later arrival across two runs.
    assert_eq!(
        tool_holds(&arrivals),
        ["rev10", "rev11", "rev12"],
        "the merge keeps the later arrival across two runs"
    );
    drop(w);
    mgr.close().await.unwrap();
}

/// §7 step 5, a restart inside a late joiner's seed (core §4.2, §4.3).
/// The owner writes rev 10. A second session holds a queryable on the
/// plans that is not `complete`, and keeps each query it takes, so the
/// consumer's S4 GET stays open after the owner answered it. While it is
/// open, the owner restarts under a new run and writes rev 11, which the
/// subscription hears. Then the holder lets the query go, and the GET
/// ends. Its answer of rev 10, read when the GET ends, comes after rev 11's
/// live sample (core §4.3's residual risk "Inside a seed"). The consumer
/// accepts it, another
/// run's, and a tool keeps it, the later arrival: both hold rev 10 until
/// rev 12.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s7_late_joiners_across_runs_inside_the_seed() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use zenoh::query::Query;
    let (_r1, ep) = router(None).await;
    let (_ex, c) = executor(&client(&ep).await, true).await;
    let s = client(&ep).await;
    let (mgr, w) = fleet_mgr(&s, None, &["vehicle-01"]).await;
    let rev10 = w["vehicle-01"].put("rev10").await.unwrap();

    // The holder: a queryable on the plans that is not `complete`. It
    // answers no query it takes and keeps each one: dropping it is its
    // final reply, which ends the GET.
    let holder = client(&ep).await;
    let held: Arc<Mutex<Vec<Query>>> = Arc::default();
    let into = Arc::clone(&held);
    let _hold = holder
        .declare_queryable("zk2/ground/fleet-mgr/mission_plan.v1/state/plans/**")
        .complete(false)
        .callback(move |q| into.lock().unwrap().push(q))
        .await
        .unwrap();
    // The router routes a GET to it: a probe's GET reaches it.
    let probe = client(&ep).await;
    eventually("the holder takes a probe's query", || async {
        let _ = probe
            .get(ORIGIN)
            .target(QueryTarget::All)
            .timeout(T)
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(50)).await;
        let mut queries = held.lock().unwrap();
        let took = !queries.is_empty();
        queries.clear();
        took
    })
    .await;

    // The late joiner: the subscription first, then S4's GET (core §4.2).
    let got: Arrivals = Arc::default();
    let live = Arc::clone(&got);
    let _sub = c
        .subscribe("state/plans/{vehicle}", move |d| {
            arrived(&live, &d.sample, d.mark());
        })
        .await
        .unwrap();
    let open = AtomicBool::new(true);
    let seed = async {
        let answer = c
            .get_answer("state/plans/{vehicle}", None, common::SETTLE)
            .await
            .unwrap();
        open.store(false, Ordering::SeqCst);
        answer
    };
    let restart = async {
        eventually("the holder holds the GET open", || async {
            !held.lock().unwrap().is_empty()
        })
        .await;
        // The owner answered it before it restarts. The router sent the
        // GET to the owner when it sent it to the holder, so a later GET
        // that only the owner's `complete` queryable takes is answered
        // after it, on the same link.
        let rx = probe
            .get(ORIGIN)
            .target(QueryTarget::BestMatching)
            .consolidation(ConsolidationMode::None)
            .timeout(common::SETTLE)
            .await
            .unwrap();
        let first = rx.recv_async().await.expect("a reply to the probe");
        assert!(first.result().is_ok(), "the owner answers the probe");
        drop(rx);

        // The restart, inside the seed: a new instance, a new run.
        drop(w);
        mgr.close().await.unwrap();
        s.close().await.unwrap();
        let s = client(&ep).await;
        let (mgr, w) = fleet_mgr(&s, None, &["vehicle-01"]).await;
        let rev11 = w["vehicle-01"].put("rev11").await.unwrap();
        eventually("rev 11 arrives live, inside the seed", || async {
            got.lock().unwrap().iter().any(|(v, _)| v == "rev11")
        })
        .await;
        assert!(open.load(Ordering::SeqCst), "the GET is still open");
        // The holder lets its queries go: the GET ends.
        held.lock().unwrap().clear();
        (s, mgr, w, rev11)
    };
    let (answer, (_s, mgr, w, rev11)) = tokio::join!(seed, restart);
    assert_ne!(rev11.stamp.run, rev10.stamp.run, "a new run");

    // The consumer hands the seed's replies over at the GET's end, after
    // what the subscription heard during it.
    seeded(&got, &answer);
    let arrivals = got.lock().unwrap().clone();
    assert_eq!(
        arrivals.last(),
        Some(&("rev10".to_owned(), Mark::InBand(rev10.stamp))),
        "the owner's reply of rev 10 arrives last"
    );
    assert!(
        arrivals
            .iter()
            .any(|(v, m)| v == "rev11" && *m == Mark::InBand(rev11.stamp)),
        "rev 11 arrived live before it"
    );
    assert_eq!(
        consumer_holds(&arrivals),
        "rev10",
        "the consumer accepts the reply of the old run, which arrived last"
    );
    assert_eq!(
        tool_holds(&arrivals).last(),
        Some(&"rev10"),
        "the tool keeps the later arrival too"
    );

    // Until the key's next value: rev 12, under the new run.
    let rev12 = w["vehicle-01"].put("rev12").await.unwrap();
    eventually("rev 12 arrives", || async {
        got.lock()
            .unwrap()
            .iter()
            .any(|(_, m)| *m == Mark::InBand(rev12.stamp))
    })
    .await;
    let arrivals = got.lock().unwrap().clone();
    assert_eq!(consumer_holds(&arrivals), "rev12", "the consumer");
    assert_eq!(tool_holds(&arrivals).last(), Some(&"rev12"), "the tool");
    drop(w);
    mgr.close().await.unwrap();
}

/// §7 step 6, ahead: an owner 2 s ahead of its router, which stamps a
/// heartbeat, detects the drift and stops the state writes that carry a
/// Zenoh timestamp (core §4.3, "Ahead"; #978's F6): `status.v1`'s status,
/// a `freshness.v1` state with a horizon on §4.3's table, is refused, put
/// and delete; `plans/{vehicle}`, on no row, goes on, and so does an event,
/// its time unknown (core §2.6, #980's C2c).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s7_an_owner_ahead_stops_its_timed_state_writes() {
    let (_r1, ep) = router(None).await;
    let hb = client(&ep).await;
    let s = client(&ep).await;
    let mut cfg = config("ground/fleet-mgr");
    cfg.clock_reference = Some("clock/heartbeat".to_owned());
    let mut b = ServiceBuilder::new(&s, cfg);
    b.implement(imp("mission_plan.v1")).unwrap();
    b.implement(status_v1()).unwrap();
    b.implement(imp("journal.v1")).unwrap();
    let events = b
        .event_writer(
            &"journal.v1".parse().unwrap(),
            "events/entries",
            &Bindings::new(),
        )
        .unwrap();
    let heard = s
        .declare_subscriber("zk2/ground/fleet-mgr/journal.v1/events/entries/*")
        .with(flume::unbounded())
        .await
        .unwrap();
    b.minter().simulate_offset(2000);
    let w = b
        .declare_state_writer(&plan(), "state/plans/{vehicle}", &vehicle("vehicle-01"))
        .await
        .unwrap();
    let status = b
        .declare_state_writer(
            &"status.v1".parse().unwrap(),
            "state/status",
            &Bindings::new(),
        )
        .await
        .unwrap();
    assert!(status.writer().is_stamped(), "on §4.3's table");
    assert!(!w.writer().is_stamped(), "on no row");
    let mgr = b.start().await.unwrap();
    eventually("the drift is detected", || async {
        hb.put("clock/heartbeat", "tick").await.unwrap();
        mgr.minter().is_ahead()
    })
    .await;
    assert!(
        matches!(status.put("late").await, Err(zenkey::Error::ClockAhead)),
        "a state write that carries a Zenoh timestamp stops"
    );
    assert!(matches!(
        status.delete().await,
        Err(zenkey::Error::ClockAhead)
    ));
    let put = w
        .put("on time")
        .await
        .expect("an untimed state write goes on");
    assert!(put.time.is_none(), "it carries no Zenoh timestamp");
    w.delete().await.expect("and so does its delete");
    let key = events.put("ahead").await.expect("an event goes on");
    let sample = tokio::time::timeout(T, heard.recv_async())
        .await
        .expect("the event is heard")
        .unwrap();
    assert_eq!(sample.key_expr().as_str(), key);
    assert_eq!(
        zenkey::inband::event_time(&sample),
        Some(zenkey::model::collection::Time::Unknown),
        "its time unknown while the guard holds"
    );
    assert!(mgr.minter().is_ahead(), "the guard still holds");
}

/// §9: an archive that holds v1 (seq a of run n) and its delete (seq b of
/// run n) refuses a late put of the same run at an older seq, answering
/// the tombstone; and records a late put of another run, answering it:
/// nothing orders two runs (core §4.3's residual risk, as an archive
/// meets it).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s9_an_archives_backend_refuses_an_outdated_put() {
    let (_r1, ep) = router(None).await;
    let owner = client(&ep).await;
    let (_mgr, w) = fleet_mgr(&owner, None, &["vehicle-01"]).await;
    let arch_s = client(&ep).await;
    let arch_watch = client(&ep).await;
    let arch = vehicle_archive(&arch_s, &arch_watch, &[]).await;
    let w = &w["vehicle-01"];
    eventually("recorded v1", || async {
        w.put("v1").await.unwrap();
        arch.confirmed(ORIGIN) == Some(true)
    })
    .await;
    let del = w.delete().await.unwrap();
    let last_known = || async {
        archive::last_known(&arch_s, &common::addr("vehicle-01/archive"), ORIGIN, T)
            .await
            .unwrap()
    };
    eventually("recorded the delete", || async {
        last_known().await.is_some_and(|l| l.value.is_none())
    })
    .await;
    let late = |stamp: InBand, record: &'static [u8]| {
        let owner = owner.clone();
        async move {
            let bytes = Envelope {
                form: wire::Form::Mutation,
                tag: wire::Tag::NONE,
                stamp,
                record,
            }
            .write();
            owner
                .put(ORIGIN, bytes)
                .encoding(Encoding::ZENOH_BYTES)
                .await
                .unwrap();
        }
    };
    // 1. An older put of the delete's run, v0 at seq 0, reaches it late.
    assert!(del.stamp.seq.get() > 0);
    late(
        InBand {
            run: del.stamp.run,
            seq: wire::Seq::new(0).unwrap(),
        },
        b"v0",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let l = last_known().await.unwrap();
    assert!(l.value.is_none(), "a tombstone, never the older value");
    // 2. A put of another run, v9 under run m, reaches it late: recorded.
    let m = match del.stamp.run {
        Run::U32(v) => Run::U32(v ^ 1),
        Run::U16(v) => Run::U16(v ^ 1),
    };
    late(
        InBand {
            run: m,
            seq: wire::Seq::new(0).unwrap(),
        },
        b"v9",
    )
    .await;
    eventually("the other run's put is recorded and answered", || async {
        last_known()
            .await
            .is_some_and(|l| l.value.as_deref() == Some(&b"v9"[..]))
    })
    .await;
}

/// #698 (§2.3, S2): a state value and an event occurrence carry the
/// attachment their contract declares. The subscriber receives it with the
/// sample, and the owner's GET answers carry it with the value.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn state_and_events_carry_their_attachments() {
    let (_r1, ep) = router(None).await;
    let (owner, tool) = (client(&ep).await, client(&ep).await);
    let notes: IfaceId = "notes.v1".parse().unwrap();
    let mut b = ServiceBuilder::new(&owner, config("h1/notes"));
    b.implement(imp("notes.v1")).unwrap();
    let none = Bindings::new();
    let last = b
        .declare_state_writer(&notes, "state/last", &none)
        .await
        .unwrap();
    let posted = b.event_writer(&notes, "events/posted", &none).unwrap();
    let _svc = b.start().await.unwrap();

    // Each sample's payload, and its attachment if any.
    type Seen = Vec<(String, Option<Vec<u8>>)>;
    let seen: Arc<Mutex<Seen>> = Arc::default();
    let s = Arc::clone(&seen);
    let _sub = tool
        .declare_subscriber("zk2/h1/notes/notes.v1/**")
        .callback(move |sample: Sample| {
            s.lock().unwrap().push((
                String::from_utf8_lossy(&common::record(&sample)).into_owned(),
                sample.attachment().map(|a| a.to_bytes().into_owned()),
            ));
        })
        .await
        .unwrap();
    let probe = owner
        .declare_publisher("zk2/h1/notes/notes.v1/state/last")
        .await
        .unwrap();
    eventually("the tool's subscriber is matched", || async {
        probe.matching_status().await.unwrap().matching()
    })
    .await;
    drop(probe);

    last.put_with("hello", Some("by-alice")).await.unwrap();
    posted.put_with("posted", Some("by-bob")).await.unwrap();
    eventually("both samples arrive", || async {
        seen.lock().unwrap().len() == 2
    })
    .await;
    let got = seen.lock().unwrap().clone();
    assert!(
        got.contains(&("hello".to_owned(), Some(b"by-alice".to_vec()))),
        "{got:?}"
    );
    assert!(
        got.contains(&("posted".to_owned(), Some(b"by-bob".to_vec()))),
        "{got:?}"
    );

    // S2 (core 0.100, #977's E3): the owner answers its member read by
    // snapshot, whose entry is the record alone: a snapshot carries no
    // attachment (core §7.5), so the GET's reader gets the value without it.
    let replies = raw_get(&tool, "zk2/h1/notes/notes.v1/state/last").await;
    assert_eq!(replies.len(), 1, "{replies:?}");
    assert_eq!(common::record(&replies[0]), b"hello");
    assert_eq!(replies[0].attachment(), None, "a snapshot's entry has none");
}

/// Core §4.4 (0.16): an archive is never tokenless, because consumers and
/// tools find it by its interface token (S6); one configured so is refused
/// at §8.2 step 2 (0.17).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_archive_is_never_tokenless() {
    let (_r1, ep) = router(None).await;
    let s = client(&ep).await;
    let refused = Archive::start(
        &s,
        ArchiveConfig {
            service: config("vehicle-01/archive").tokenless("archive.v1".parse().unwrap()),
            records: vec![recorded(ORIGIN)],
            peers: Vec::new(),
            unconfirmed_horizon: None,
            watch: None,
        },
    )
    .await;
    let Err(e) = refused else {
        panic!("a tokenless archive starts")
    };
    assert!(e.to_string().contains("never tokenless"), "{e}");
}

/// An archive reads its owners' presence on its own session, so its watch
/// session must be another (#830, core §8.1, 0.37): its own session as one
/// is refused at the start, nothing declared.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_archive_refuses_its_own_session_as_its_watch() {
    let (_r1, ep) = router(None).await;
    let s = client(&ep).await;
    let refused = Archive::start(
        &s,
        ArchiveConfig {
            service: config("vehicle-01/archive"),
            records: vec![recorded(ORIGIN)],
            peers: vec![],
            unconfirmed_horizon: None,
            watch: Some(s.clone()),
        },
    )
    .await
    .err()
    .expect("refused");
    assert!(
        matches!(refused, zenkey::Error::ReadBesideSubscriber { .. }),
        "{refused}"
    );
    assert!(!zenkey::presence::watching(&s));
}

/// Core §2.5 (#976): an owner's advanced publisher numbers its samples, so
/// a `history` resource declares on a session without timestamping (zenoh-ext
/// refuses a cache whose samples carry neither a number nor a timestamp),
/// and a late subscriber gets its history once, each sample under its
/// envelope.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_history_resource_declares_without_timestamping() {
    use zenoh_ext::{AdvancedSubscriberBuilderExt, HistoryConfig};
    let (_r1, ep) = router_with(None, &[("timestamping/enabled", "false")]).await;
    let owner = client(&ep).await;
    let tool = client(&ep).await;
    let ticker: IfaceId = "ticker.v1".parse().unwrap();
    let mut b = ServiceBuilder::new(&owner, config("lab/ticker"));
    b.implement(imp("ticker.v1")).unwrap();
    let w = b
        .declare_writer(&ticker, "stream/tick", &Bindings::new())
        .await
        .expect("declared on a session without timestamping");
    assert!(!b.minter().session_timestamping());
    let _svc = b.start().await.unwrap();
    for v in ["t0", "t1", "t2"] {
        w.put(v).await.unwrap();
    }
    let got: Raw = Arc::default();
    let into = Arc::clone(&got);
    let _late = tool
        .declare_subscriber("zk2/lab/ticker/ticker.v1/stream/tick")
        .history(HistoryConfig::default().detect_late_publishers())
        .callback(move |s: Sample| into.lock().unwrap().push(s))
        .await
        .unwrap();
    eventually("the history arrives", || async {
        got.lock().unwrap().len() >= 3
    })
    .await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let got = got.lock().unwrap().clone();
    let read: Vec<(Vec<u8>, u32)> = got
        .iter()
        .map(|s| {
            let (stamp, record) = sealed(s);
            (record, stamp.seq.get())
        })
        .collect();
    assert_eq!(
        read,
        [
            (b"t0".to_vec(), 0),
            (b"t1".to_vec(), 1),
            (b"t2".to_vec(), 2)
        ],
        "each sample once, in order, under the key's seqs"
    );
    assert!(
        got.iter().all(|s| s.timestamp().is_none()),
        "no Zenoh timestamp"
    );
}

/// Core §8.2's posture, as the runtime reads it from the session's
/// configuration: a client's and a peer's timestamping off by default, a
/// router's on, and a stated value for the session's mode wins. A session
/// that stamps has every write given the owner's Zenoh timestamp, so its
/// GET answers carry the one its put did (S2).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_session_posture_is_read_from_its_config() {
    let (r, ep) = router(None).await;
    let open = |extra: &'static [(&'static str, &'static str)]| {
        let ep = ep.clone();
        async move {
            let mut c = zenoh::Config::default();
            c.insert_json5("mode", "\"client\"").unwrap();
            c.insert_json5("connect/endpoints", &format!("[\"{ep}\"]"))
                .unwrap();
            c.insert_json5("scouting/multicast/enabled", "false")
                .unwrap();
            for (k, v) in extra {
                c.insert_json5(k, v).unwrap();
            }
            zenoh::open(c).await.unwrap()
        }
    };
    let stamps = |s: &zenoh::Session| {
        ServiceBuilder::new(s, config("ground/fleet-mgr"))
            .minter()
            .session_timestamping()
    };
    assert!(!stamps(&open(&[]).await), "a client's default: off");
    assert!(stamps(&r), "a router's default: on");
    let on = open(&[("timestamping/enabled", "true")]).await;
    assert!(stamps(&on), "stated");
    let by_mode = open(&[(
        "timestamping/enabled",
        "{ router: false, peer: false, client: true }",
    )])
    .await;
    assert!(stamps(&by_mode), "stated for its mode");

    // A stamping session: the put carries the owner's timestamp. Its GET is
    // answered by snapshot, which carries none (core 0.100, #977's E3): S2's
    // stamp rules bind a per-key resource's replies alone.
    let (mgr, w) = fleet_mgr(&on, None, &["vehicle-01"]).await;
    let tool = client(&ep).await;
    let put = w["vehicle-01"].put("v1").await.unwrap();
    let t = put.time.expect("every write given the owner's timestamp");
    assert_eq!(t.get_id().to_string(), on.zid().to_string());
    // A new session's first GET, as s2's: asked again until answered.
    let reply = raw_get_answered(&tool, ORIGIN).await;
    assert_eq!(reply.len(), 1);
    assert_eq!(reply[0].timestamp(), None, "S2: a snapshot's entry");
    assert_eq!(common::inband(&reply[0]), Some(put.stamp));
    drop(w);
    mgr.close().await.unwrap();
}

// --- §14: a collection's snapshot, its pages (#977's E3) --------------------

const PLANS: &str = "zk2/ground/fleet-mgr/mission_plan.v1/state/plans";

/// The owner of §14: 32 plans of 110 bytes each under one run, its pages
/// cut at the default 1,024 bytes.
async fn fleet_of_32(
    s: &zenoh::Session,
    window_s: Option<u64>,
) -> (Service, BTreeMap<String, StateWriter>) {
    let mut names: Vec<String> = (0..31).map(|i| format!("v{i:02}")).collect();
    names.push("vehicle-01".to_owned());
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let (svc, w) = fleet_mgr(s, window_s, &refs).await;
    for (v, writer) in &w {
        let record = format!("{v:-<110}");
        writer.put(record.into_bytes()).await.unwrap();
    }
    (svc, w)
}

/// Every page a GET's replies hold, read, with the key it rode.
fn pages_of(replies: &[Sample]) -> Vec<(String, zenkey::model::collection::Page)> {
    replies
        .iter()
        .filter_map(|s| match zenkey::inband::read(s.clone()) {
            zenkey::inband::Read::Snapshot { page: Ok(p), .. } => {
                Some((s.key_expr().as_str().to_owned(), *p))
            }
            _ => None,
        })
        .collect()
}

/// §14 steps 1, 2 and 4: a collection read is answered with one snapshot
/// on the snapshot key, in pages of at most 1,024 bytes whose more bits
/// chain them, one run, asof and time; a member read with each member's
/// own snapshot, its one entry's id empty; a concrete key at no member with
/// one page of no entry; and under `Latest`, the control, one page of the
/// four arrives. The consumer's GET (`plans/**`, `None`) holds the snapshot
/// complete and every plan.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s14_a_collection_read_pages_and_member_reads() {
    let (_r1, ep) = router(None).await;
    let (mgr, _w) = fleet_of_32(&client(&ep).await, None).await;
    let tool = client(&ep).await;

    // Step 1: the collection read.
    let whole = raw_pages(&tool, &format!("{PLANS}/**")).await;
    let pages = pages_of(&whole);
    assert_eq!(pages.len(), 4, "{} replies", whole.len());
    let mut indices: Vec<u32> = pages.iter().map(|(_, p)| p.index).collect();
    indices.sort_unstable();
    assert_eq!(indices, [0, 1, 2, 3]);
    let run = mgr.minter().run();
    for (key, p) in &pages {
        assert_eq!(key, PLANS, "a snapshot rides its snapshot key");
        assert!(p.size() <= 1024, "page {}: {} bytes", p.index, p.size());
        assert_eq!(p.more, p.index != 3, "page {}: more", p.index);
        assert_eq!(
            (p.run, p.asof, p.time, p.coll),
            (run, pages[0].1.asof, pages[0].1.time, 0)
        );
        for e in &p.live {
            assert_eq!(
                e.confirmation,
                zenkey::model::collection::Confirmation::None
            );
        }
    }
    let ps: Vec<_> = pages.iter().map(|(_, p)| p.clone()).collect();
    let snap = zenkey::model::collection::Snapshot::complete(&ps).expect("complete");
    assert_eq!(snap.live.len(), 32);
    assert!(snap.tombs.is_empty());

    // The consumer's GET: the collection read, held complete.
    let (_ex, c) = executor(&client(&ep).await, false).await;
    let got = eventually_answer(&c, |a| a.current.len() == 32).await;
    assert!(got.complete, "{:?}", got.snapshots);
    assert_eq!(got.snapshots.len(), 1);
    assert_eq!(got.snapshots[0].key, PLANS);
    assert!(got.snapshots[0].complete());
    assert_eq!(got.snapshots[0].pages.len(), 4);

    // Step 2: member reads.
    let one = raw_pages(&tool, &format!("{PLANS}/v07")).await;
    let one = pages_of(&one);
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].0, format!("{PLANS}/v07"));
    assert_eq!(one[0].1.live.len(), 1);
    assert_eq!(one[0].1.live[0].id, "", "a member's own snapshot");
    let each = pages_of(&raw_pages(&tool, &format!("{PLANS}/*")).await);
    assert_eq!(each.len(), 32, "a snapshot per member");
    assert!(each.iter().all(|(k, p)| k != PLANS && p.live.len() == 1));
    let none = pages_of(&raw_pages(&tool, &format!("{PLANS}/v99")).await);
    assert_eq!(none.len(), 1, "a concrete key at no member");
    assert!(none[0].1.live.is_empty() && none[0].1.tombs.is_empty());
    assert!(!none[0].1.more);

    // Step 4, the control: `Latest` keeps one reply per key, and the four
    // pages share theirs. The one state GET under `Latest` left (#977's
    // E4): the scenario's control, which shows what `None` prevents (core
    // §4.2, "Why `None`"); no reader GETs so.
    let latest = raw_get_under(&tool, &format!("{PLANS}/**"), ConsolidationMode::Latest).await;
    assert_eq!(pages_of(&latest).len(), 1, "one page of the four");
}

/// GETs the consumer's answer until `done` holds of it.
async fn eventually_answer(c: &Consumer, done: impl Fn(&StateAnswer) -> bool) -> StateAnswer {
    let mut last = None;
    for _ in 0..50 {
        let a = c
            .get_answer("state/plans/{vehicle}", None, T)
            .await
            .unwrap();
        if done(&a) {
            return a;
        }
        last = Some(a);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("never: {last:?}");
}

/// §2 and §14 steps 5 and 6 at the consumer: a delete within the window is
/// a tombstone in the snapshot, a deletion with its stamp; beyond it the
/// collection's snapshot omits the member, and a member read of its key
/// draws one page of no entry, the owner's word that it has no value
/// (`StateGet::Answered` with no key, never `Silent`). Once every plan is
/// deleted and the window passes, the collection's snapshot is one page of
/// no entry, complete.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s14_a_delete_within_the_window_and_beyond_it() {
    let (_r1, ep) = router(None).await;
    let (_mgr, w) = fleet_mgr(&client(&ep).await, Some(1), &["a", "b"]).await;
    let (_ex, c) = executor(&client(&ep).await, false).await;
    w["a"].put("pa").await.unwrap();
    w["b"].put("pb").await.unwrap();
    let del = w["b"].delete().await.unwrap();
    let b = format!("{PLANS}/b");
    let within = eventually_answer(&c, |a| a.current.len() == 2).await;
    assert!(
        within
            .current
            .iter()
            .any(|x| x.key() == b && matches!(x, Current::Deleted { .. }))
    );
    assert_eq!(
        within.inband.get(&b),
        Some(&del.stamp),
        "the tombstone's stamp"
    );
    // Beyond the window: the tombstone is gone, and the snapshot omits b.
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let beyond = c
        .get_answer("state/plans/{vehicle}", None, T)
        .await
        .unwrap();
    assert!(beyond.complete);
    assert_eq!(beyond.current.len(), 1, "{beyond:?}");
    assert_eq!(beyond.current[0].key(), format!("{PLANS}/a"));
    let at_b = c
        .get_answer("state/plans/{vehicle}", Some(&vehicle("b")), T)
        .await
        .unwrap();
    assert!(at_b.current.is_empty());
    assert_eq!(at_b.snapshots.len(), 1);
    assert!(at_b.snapshots[0].complete());
    assert!(
        matches!(StateGet::from(at_b), StateGet::Answered(v) if v.is_empty()),
        "a snapshot of no entry is the owner's word"
    );
    // §14 step 6: an empty collection.
    w["a"].delete().await.unwrap();
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let empty = c
        .get_answer("state/plans/{vehicle}", None, T)
        .await
        .unwrap();
    assert!(empty.current.is_empty());
    assert_eq!(empty.snapshots.len(), 1);
    assert!(empty.snapshots[0].complete(), "one page of no entry");
    assert!(matches!(StateGet::from(empty), StateGet::Answered(v) if v.is_empty()));
}

/// `health.v1` revision 1.0, as published in
/// `spec/profiles/.history/health.v1/`: its status confirmed by
/// `freshness.v1`, so on core §4.3's table, answered per key.
fn health_v1_0() -> zenkey::Implementation {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../spec/profiles/.history/health.v1/\
         e9dbcdcb2fc325ca3121fdcacf7badd0091f62d97ab4c7d7a5f022dd8d6671df.bundle.json",
    );
    zenkey::Implementation::from_bundle(&std::fs::read(path).unwrap()).unwrap()
}

/// §15 step 2 (core §4.2, 0.102): whether a member is per key is read from
/// the owner's revision. The owner serves `status` (ttl 60) under
/// `health.v1` 1.0, which uses `freshness.v1` and which its descriptor
/// names; T holds 1.1, which uses `freshness.v2` instead and answers the
/// status by snapshot. The owner deletes `status`, and T's GET within W
/// merges its `reply_del` as a deletion: by 1.1 alone it would be a stray.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s15_an_owner_on_an_earlier_revision_answers_per_key() {
    let (_r1, ep) = router(None).await;
    let os = client(&ep).await;
    let ts = client(&ep).await;
    let earlier = health_v1_0();
    let later = zenkey::health::implementation();
    let status = "zk2/lab/svc/health.v1/state/status";
    // The two revisions read the status apart.
    assert!(
        !zenkey::model::collection::stray_reply_del(earlier.contract(), status),
        "by 1.0, a per-key resource"
    );
    assert!(
        zenkey::model::collection::stray_reply_del(later.contract(), status),
        "by 1.1, a member answered by snapshot"
    );
    let mut b = ServiceBuilder::new(&os, config("lab/svc"));
    b.implement(earlier.clone()).unwrap();
    b.expose(&zenkey::health::iface(), zenkey::health::CHECKS)
        .unwrap()
        .expose(&zenkey::health::iface(), zenkey::health::FAULTS)
        .unwrap();
    let w = b
        .declare_state_writer(&zenkey::health::iface(), "state/status", &Bindings::new())
        .await
        .unwrap();
    let svc = b.start().await.unwrap();
    let d: serde_json::Value = serde_json::from_slice(&svc.descriptor_bytes()).unwrap();
    let named = d["interfaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["iface"] == "health.v1")
        .map(|e| e["contract"].clone());
    assert_eq!(
        named,
        Some(serde_json::json!(earlier.fingerprint().to_string())),
        "the descriptor names 1.0"
    );
    w.put("serving").await.unwrap();
    let del = w.delete().await.unwrap();
    // T, a consumer on 1.1, GETs the interface's state within W.
    let t =
        Consumer::for_tool(&ts, later.shared_contract(), &["lab/svc"], &BTreeMap::new()).unwrap();
    let a = eventually_answered(&t, status).await;
    assert!(
        !a.undecodable.contains_key(status),
        "no stray: the owner's revision answers it per key: {a:?}"
    );
    assert!(
        a.current
            .iter()
            .any(|c| c.key() == status && matches!(c, Current::Deleted { .. })),
        "merged as a deletion: {a:?}"
    );
    assert_eq!(a.inband.get(status), Some(&del.stamp), "under its stamp");
    svc.close().await.unwrap();
}

/// T's GET of the status, once the owner answers it.
async fn eventually_answered(t: &Consumer, status: &str) -> StateAnswer {
    let mut last = None;
    for _ in 0..50 {
        let a = t.get_answer("state/status", None, T).await.unwrap();
        if a.current.iter().any(|c| c.key() == status) || a.undecodable.contains_key(status) {
            return a;
        }
        last = Some(a);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("the owner never answered the status: {last:?}")
}

/// §10's boundary, at the owner: a snapshot's asof is the last seq the
/// owner minted, each live entry its member's last put, and a put after the
/// answer carries a seq above asof, which the omission rule keeps.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s10_a_snapshots_asof_is_the_last_seq_minted() {
    let (_r1, ep) = router(None).await;
    let (_mgr, w) = fleet_mgr(&client(&ep).await, None, &["a", "b", "d"]).await;
    let tool = client(&ep).await;
    w["a"].put("v1").await.unwrap();
    w["b"].put("v1").await.unwrap();
    let del = w["b"].delete().await.unwrap();
    let d = w["d"].put("v1").await.unwrap();
    let pages = pages_of(&raw_pages(&tool, &format!("{PLANS}/**")).await);
    assert_eq!(pages.len(), 1);
    let p = &pages[0].1;
    assert_eq!(
        p.asof, d.stamp.seq,
        "nothing in flight: the last seq minted"
    );
    assert_eq!(p.tombs.len(), 1);
    assert_eq!(p.tombs[0].seq, del.stamp.seq);
    let next = w["a"].put("v2").await.unwrap();
    assert!(next.stamp.seq > p.asof, "a later put is above asof");
    let ps = vec![p.clone()];
    let held = [zenkey::model::seed::HeldMember {
        key: "zk2/ground/fleet-mgr/mission_plan.v1/state/plans/c",
        mark: Some(Mark::InBand(next.stamp)),
        heard_after: true,
    }];
    let c = contract("mission_plan.v1");
    assert!(
        zenkey::model::collection::omit(&c, PLANS, &ps, held).is_empty(),
        "a value above asof is newer than the snapshot"
    );
}

/// §5 at an archive: absence from the owner's complete snapshot is positive
/// evidence (§4.4). The archive records `a` and `b` under the owner's first
/// instance; a second instance, under another run, puts `a` alone. Its
/// alignment's collection read omits `b`, which the archive heard before it
/// asked, so `b` is dropped, where before #977's E3 it stayed unconfirmed.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s5_an_archive_drops_what_the_owners_complete_snapshot_omits() {
    let (_r1, ep) = router(None).await;
    let owner_s = client(&ep).await;
    let s = client(&ep).await;
    let reader = client(&ep).await;
    let (mgr, w) = fleet_mgr(&owner_s, None, &["a", "b"]).await;
    w["a"].put("pa").await.unwrap();
    w["b"].put("pb").await.unwrap();
    let archive = Archive::start(
        &s,
        ArchiveConfig {
            service: config("ground/archive"),
            records: vec![Recorded {
                owner: common::addr("ground/fleet-mgr"),
                selector: format!("{PLANS}/*"),
                implementation: imp("mission_plan.v1"),
            }],
            peers: Vec::new(),
            unconfirmed_horizon: None,
            watch: None,
        },
    )
    .await
    .unwrap();
    let a = common::addr("ground/archive");
    let b = format!("{PLANS}/b");
    eventually("the archive records b", || async {
        archive.align(T).await.unwrap();
        archive::last_known(&reader, &a, &b, T)
            .await
            .unwrap()
            .is_some()
    })
    .await;
    drop(w);
    mgr.close().await.unwrap();
    let (_mgr2, w2) = fleet_mgr(&owner_s, None, &["a"]).await;
    w2["a"].put("pa2").await.unwrap();
    // The drop is read in the archive's own store (#1028): `last_known`
    // reads a GET that drew nothing as no record, and under load a GET can
    // end at its timeout before the archive's reply.
    eventually("b is dropped on the owner's word", || async {
        archive.align(T).await.unwrap();
        archive.confirmed(&b).is_none()
    })
    .await;
    // `a` stands, and a reader is answered it: asked until the archive
    // answers, for the same reason.
    let pa = format!("{PLANS}/a");
    assert!(archive.confirmed(&pa).is_some(), "a stands");
    let lk = common::eventually_some("the archive answers a", || async {
        archive::last_known(&reader, &a, &pa, T).await.unwrap()
    })
    .await;
    assert_eq!(lk.value.as_deref(), Some(&b"pa2"[..]));
    let gone = archive::last_known(&reader, &a, &b, T).await.unwrap();
    assert!(gone.is_none(), "a reader reads no b: {gone:?}");
}

/// §5 at an archive, a put beside its alignment (core §4.2's guard; #1028).
/// The archive judges what the owner's complete snapshot omits, reads the
/// owner's descriptor for the revision the snapshot is read with, and
/// drops. A put it records while that read is out is newer than the
/// snapshot, so its key stands: what is dropped is judged on what the
/// archive holds as it drops.
///
/// The owner's second instance has put nothing when the alignment reads
/// it, so its snapshot omits `a` and `b`, and it puts `a` while its
/// descriptor is read. That read is held as `bindings.rs`' r5 holds one: a
/// queryable on an instance key of the owner's address answers nothing
/// until the test drops its query. The archive's watch session is on a
/// router no owner is on, so the alignment the test asks is the only one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s5_an_archive_keeps_a_put_it_records_while_it_reads_the_owners_descriptor() {
    let (_r1, ep) = router(None).await;
    let (_r2, elsewhere) = router(None).await;
    let owner_s = client(&ep).await;
    let s = client(&ep).await;
    let reader = client(&ep).await;
    let holder = client(&ep).await;
    let (mgr, w) = fleet_mgr(&owner_s, None, &["a", "b"]).await;
    w["a"].put("pa").await.unwrap();
    w["b"].put("pb").await.unwrap();
    let archive = Arc::new(
        Archive::start(
            &s,
            ArchiveConfig {
                service: config("ground/archive"),
                records: vec![Recorded {
                    owner: common::addr("ground/fleet-mgr"),
                    selector: format!("{PLANS}/*"),
                    implementation: imp("mission_plan.v1"),
                }],
                peers: Vec::new(),
                unconfirmed_horizon: None,
                watch: Some(client(&elsewhere).await),
            },
        )
        .await
        .unwrap(),
    );
    let at = common::addr("ground/archive");
    let (a, b) = (format!("{PLANS}/a"), format!("{PLANS}/b"));
    eventually("the archive records a and b", || async {
        archive.align(T).await.unwrap();
        archive.confirmed(&a) == Some(true) && archive.confirmed(&b) == Some(true)
    })
    .await;
    drop(w);
    mgr.close().await.unwrap();
    wait_owner_seen(&s, false).await;

    // A GET of the owner's instance keys is held from here on: only an
    // alignment with something to drop asks one. The key that holds it is
    // no instance's: an owner draws its instance id, and the GET is of
    // every instance key of the address, so a queryable on any one of them
    // is asked and, answering nothing, keeps the GET out.
    let held: Arc<Mutex<Vec<zenoh::query::Query>>> = Arc::default();
    let h = Arc::clone(&held);
    let ghost = "zk2/ground/fleet-mgr/@zk/instance/00000000000000aa";
    let _holding = holder
        .declare_queryable(ghost)
        .callback(move |q| h.lock().unwrap().push(q))
        .await
        .unwrap();
    let querier = s.declare_querier(ghost).await.unwrap();
    eventually("the archive's GETs reach the held key", || async {
        querier.matching_status().await.unwrap().matching()
    })
    .await;

    let (_mgr2, w2) = fleet_mgr(&owner_s, None, &["a"]).await;
    wait_owner_seen(&s, true).await;
    let aligning = tokio::spawn({
        let archive = Arc::clone(&archive);
        async move { archive.align(common::SETTLE).await }
    });
    eventually("the alignment reads the owner's descriptor", || async {
        !held.lock().unwrap().is_empty()
    })
    .await;
    w2["a"].put("pa2").await.unwrap();
    let reads_pa2 = || async {
        archive::last_known(&reader, &at, &a, T)
            .await
            .unwrap()
            .is_some_and(|lk| lk.value.as_deref() == Some(&b"pa2"[..]))
    };
    eventually("the archive records pa2 while the read is out", reads_pa2).await;

    held.lock().unwrap().clear();
    let aligned = aligning.await.unwrap().unwrap();
    assert!(
        archive.confirmed(&a).is_some(),
        "a stands: it was put after the alignment's read was asked ({aligned:?})"
    );
    assert_eq!(archive.confirmed(&b), None, "b is dropped: {aligned:?}");
    assert_eq!(aligned.dropped, 1, "b alone is dropped: {aligned:?}");
    // The snapshot did not report `a`, so the alignment keeps it
    // unconfirmed and counts it so: that count is what makes an archive
    // ask again.
    assert_eq!(aligned.unconfirmed, 1, "a is unconfirmed: {aligned:?}");
    eventually("a reader reads pa2 at the archive", reads_pa2).await;
}

// --- §16: a conditional read (core 0.110, #986's J1) ------------------------

/// What a GET's reply carried, as core §7.5 reads a state GET's reply.
#[derive(Debug, PartialEq, Eq)]
enum Got {
    /// A held stamp: the reply's whole payload.
    Held(InBand),
    /// A snapshot's page.
    Page(zenkey::model::collection::Page),
    /// A per-key resource's reply: the bytes its put carried.
    Put(InBand, Vec<u8>),
}

/// P's GET of `selector`, `All` + `None`, carrying `payload` under its
/// `Encoding` when given: each reply's key and what it carried, with the
/// replies as they arrived. Asked again until an owner answers (#1028):
/// nothing the owner holds moves meanwhile, and no step leaves a GET
/// unanswered.
async fn get_carrying(
    p: &zenoh::Session,
    selector: &str,
    payload: Option<(Vec<u8>, Encoding)>,
) -> (Vec<(String, Got)>, Vec<Sample>) {
    let deadline = tokio::time::Instant::now() + common::SETTLE;
    loop {
        let mut get = p
            .get(selector)
            .target(QueryTarget::All)
            .consolidation(ConsolidationMode::None)
            .timeout(T);
        if let Some((bytes, encoding)) = payload.clone() {
            get = get.payload(bytes).encoding(encoding);
        }
        let rx = get.await.unwrap();
        let mut raw = Vec::new();
        while let Ok(r) = rx.recv_async().await {
            if let Ok(smp) = r.into_result() {
                raw.push(smp);
            }
        }
        if raw.is_empty() {
            assert!(
                tokio::time::Instant::now() < deadline,
                "no owner answered {selector}"
            );
            continue;
        }
        let got = raw
            .iter()
            .map(|smp| {
                assert_eq!(smp.encoding().to_string(), "zenoh/bytes");
                let bytes = smp.payload().to_bytes();
                let got = match wire::read_get_reply(&bytes).expect("a reply §7.5 reads") {
                    wire::GetReply::Held(h) => {
                        assert_eq!(h.write(), &*bytes, "a held stamp is the whole payload");
                        Got::Held(h.stamp)
                    }
                    wire::GetReply::Page(_) => Got::Page(
                        zenkey::model::collection::Page::parse(&bytes).expect("a page reads"),
                    ),
                    wire::GetReply::Other(e) => Got::Put(e.stamp, e.record.to_vec()),
                };
                (smp.key_expr().as_str().to_owned(), got)
            })
            .collect();
        return (got, raw);
    }
}

/// A held stamp as a GET carries it: its bytes, under `zenoh/bytes`.
fn held(stamp: InBand) -> Option<(Vec<u8>, Encoding)> {
    Some((wire::HeldStamp::new(stamp).write(), Encoding::ZENOH_BYTES))
}

/// One reply on the plan's key: the plan's snapshot, one page under `run`
/// whose one entry has the empty id, `stamp` and `record` (its own run
/// stated only where it is not the header's).
#[track_caller]
fn assert_plan(got: &[(String, Got)], run: Run, stamp: InBand, record: &str, step: &str) {
    assert_eq!(got.len(), 1, "{step}: one reply, {got:?}");
    assert_eq!(got[0].0, ORIGIN, "{step}: on the plan's key");
    let Got::Page(p) = &got[0].1 else {
        panic!("{step}: the plan's snapshot, not {:?}", got[0].1);
    };
    assert_eq!((p.index, p.more), (0, false), "{step}: one page");
    assert_eq!(p.run, run, "{step}: the header's run");
    assert!(p.tombs.is_empty(), "{step}: {p:?}");
    assert_eq!(p.live.len(), 1, "{step}: one entry, {p:?}");
    let e = &p.live[0];
    assert_eq!(e.id, "", "{step}: the empty id");
    assert_eq!(e.run.unwrap_or(p.run), stamp.run, "{step}: the entry's run");
    assert_eq!(e.seq, stamp.seq, "{step}: the entry's seq");
    assert_eq!(e.record, record.as_bytes(), "{step}: the record");
}

/// One reply on the plan's key: the held stamp `stamp`, and no snapshot.
#[track_caller]
fn assert_held(got: &[(String, Got)], stamp: InBand, step: &str) {
    assert_eq!(got.len(), 1, "{step}: one reply, {got:?}");
    assert_eq!(got[0].0, ORIGIN, "{step}: on the plan's key");
    assert_eq!(got[0].1, Got::Held(stamp), "{step}: the held stamp alone");
}

/// One reply on the plan's key: a snapshot of no entry under `run`.
#[track_caller]
fn assert_no_entry(got: &[(String, Got)], run: Run, step: &str) {
    assert_eq!(got.len(), 1, "{step}: one reply, {got:?}");
    assert_eq!(got[0].0, ORIGIN, "{step}: on the plan's key");
    let Got::Page(p) = &got[0].1 else {
        panic!("{step}: a snapshot, not {:?}", got[0].1);
    };
    assert_eq!(p.run, run, "{step}: the header's run");
    assert!(p.live.is_empty() && p.tombs.is_empty(), "{step}: {p:?}");
}

/// §16's owner: `plans/vehicle-01` and §1's `status`, a per-key resource,
/// under a 16-bit run from the record at `path`, with W 2 s.
async fn conditional_owner(
    s: &zenoh::Session,
    path: &std::path::Path,
) -> (Service, StateWriter, StateWriter) {
    let mut cfg = config("ground/fleet-mgr");
    cfg.tombstone_window_s = Some(2);
    let mut b = ServiceBuilder::new(s, cfg);
    b.run_store(Arc::new(FileRunStore::new(path))).unwrap();
    b.implement(imp("mission_plan.v1")).unwrap();
    b.implement(status_v1()).unwrap();
    let status = b
        .declare_state_writer(
            &"status.v1".parse().unwrap(),
            "state/status",
            &Bindings::new(),
        )
        .await
        .unwrap();
    let plan = b
        .declare_state_writer(&plan(), "state/plans/{vehicle}", &vehicle("vehicle-01"))
        .await
        .unwrap();
    let svc = b.start().await.unwrap();
    (svc, plan, status)
}

/// §16 steps 1 to 8, the owner's answer (core 0.110 §4.2, "A conditional
/// read"; §7.5, "The held stamp"), on a real session through a router: a
/// member read of one concrete key that names the member's last mutation
/// is answered with the held stamp alone, the 6 bytes P sent; every other
/// GET whole, never refused and never left unanswered: after a put, for
/// another seq, run or width, for a payload that is no held stamp (a byte
/// after it, tag 5, a mutation's envelope, 5 bytes, `application/json`, no
/// byte), over a wildcard, as a collection read, on a per-key resource,
/// after a delete (the tombstone's stamp answered alone within W, a
/// snapshot of no entry after it) and across two restarts.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s16_a_conditional_read_is_answered_by_the_held_stamp_alone() {
    const W: Duration = Duration::from_secs(2);
    let (_r1, ep) = router(None).await;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fleet-mgr.run");
    let p = client(&ep).await;
    let s = client(&ep).await;
    let (svc, w, status_w) = conditional_owner(&s, &path).await;
    let v1 = w.put("v1").await.unwrap();
    let r = v1.stamp.run;
    let Run::U16(n) = r else {
        panic!("a 16-bit run, not {r:?}");
    };
    let at = |seq: zenkey::model::wire::Seq| InBand { run: r, seq };
    let next = |seq: zenkey::model::wire::Seq| {
        zenkey::model::wire::Seq::new(seq.get() + 1).expect("a seq")
    };

    // 1. Plain.
    let (got, _) = get_carrying(&p, ORIGIN, None).await;
    assert_plan(&got, r, v1.stamp, "v1", "1");

    // 2. Unchanged: the 6 bytes P sent, `0xe0`, R and s1, and no snapshot.
    let sent = wire::HeldStamp::new(v1.stamp).write();
    let (got, raw) = get_carrying(&p, ORIGIN, held(v1.stamp)).await;
    assert_held(&got, v1.stamp, "2");
    let mut bytes = vec![0xe0];
    bytes.extend_from_slice(&n.to_be_bytes());
    bytes.extend_from_slice(&v1.stamp.seq.get().to_be_bytes()[1..]);
    assert_eq!(sent, bytes, "2: CH, the run and the seq");
    assert_eq!(
        &*raw[0].payload().to_bytes(),
        &bytes[..],
        "2: the bytes sent"
    );
    assert_eq!(raw[0].kind(), SampleKind::Put);
    assert_eq!(raw[0].timestamp(), None, "2: no Zenoh timestamp");

    // 3. Changed.
    let v2 = w.put("v2").await.unwrap();
    let (got, _) = get_carrying(&p, ORIGIN, held(v1.stamp)).await;
    assert_plan(&got, r, v2.stamp, "v2", "3, with (R, s1)");
    let (got, _) = get_carrying(&p, ORIGIN, held(v2.stamp)).await;
    assert_held(&got, v2.stamp, "3, with (R, s2)");

    // 4. Another stamp: another run, R's value at 32 bits, the next seq.
    for (what, stamp) in [
        (
            "another run",
            InBand {
                run: Run::U16(n ^ 0x4000),
                seq: v2.stamp.seq,
            },
        ),
        (
            "R's value as a 32-bit run",
            InBand {
                run: Run::U32(u32::from(n)),
                seq: v2.stamp.seq,
            },
        ),
        ("(R, s2 + 1)", at(next(v2.stamp.seq))),
    ] {
        let (got, _) = get_carrying(&p, ORIGIN, held(stamp)).await;
        assert_plan(&got, r, v2.stamp, "v2", &format!("4, {what}"));
    }

    // 5. No held stamp: each answered whole, none refused, none unanswered.
    let s2 = wire::HeldStamp::new(v2.stamp).write();
    let trailing = [&s2[..], &[0][..]].concat();
    let mut tagged = s2.clone();
    tagged[0] |= 5;
    let mutation = Envelope::mutation(wire::Tag::NONE, v2.stamp, &[]).write();
    let bytes = |b: Vec<u8>| Some((b, Encoding::ZENOH_BYTES));
    for (what, payload) in [
        ("one byte after it", bytes(trailing)),
        ("tag 5", bytes(tagged)),
        ("a mutation's envelope", bytes(mutation)),
        ("its first 5 bytes", bytes(s2[..5].to_vec())),
        (
            "under application/json",
            Some((s2.clone(), Encoding::APPLICATION_JSON)),
        ),
        ("no byte", bytes(Vec::new())),
    ] {
        let (got, _) = get_carrying(&p, ORIGIN, payload).await;
        assert_plan(&got, r, v2.stamp, "v2", &format!("5, {what}"));
    }

    // 6. Other GETs: no held stamp answers any of the three.
    let (got, _) = get_carrying(&p, &format!("{PLANS}/*"), held(v2.stamp)).await;
    assert_plan(&got, r, v2.stamp, "v2", "6, plans/*");
    let (got, _) = get_carrying(&p, &format!("{PLANS}/**"), held(v2.stamp)).await;
    assert_eq!(got.len(), 1, "6, plans/**: {got:?}");
    assert_eq!(got[0].0, PLANS, "6: the collection's snapshot, on its key");
    let Got::Page(page) = &got[0].1 else {
        panic!("6: the collection's snapshot, not {:?}", got[0].1);
    };
    assert_eq!(page.live.len(), 1, "6: {page:?}");
    assert_eq!(
        (page.live[0].id.as_str(), page.live[0].seq),
        ("vehicle-01", v2.stamp.seq)
    );
    let one = status_w.put("one").await.unwrap();
    let status = "zk2/ground/fleet-mgr/status.v1/state/status";
    let (got, raw) = get_carrying(&p, status, held(one.stamp)).await;
    assert_eq!(got.len(), 1, "6, status: {got:?}");
    assert_eq!(got[0].0, status);
    assert_eq!(
        got[0].1,
        Got::Put(one.stamp, b"one".to_vec()),
        "6: a per-key resource's reply is the put's bytes"
    );
    assert_eq!(
        raw[0].timestamp().map(|t| t.get_id().to_string()),
        Some(s.zid().to_string()),
        "6: with their Zenoh timestamp"
    );

    // 7. A delete. Within W: the tombstone for (R, s2), the held stamp
    //    alone for (R, s3). After W: a snapshot of no entry.
    let del = w.delete().await.unwrap();
    let deleted = tokio::time::Instant::now();
    let (got, _) = get_carrying(&p, ORIGIN, held(v2.stamp)).await;
    let (again, _) = get_carrying(&p, ORIGIN, held(del.stamp)).await;
    assert!(
        deleted.elapsed() < W,
        "7: both GETs within W, or the step judges nothing"
    );
    assert_eq!(got.len(), 1, "7, with (R, s2): {got:?}");
    assert_eq!(got[0].0, ORIGIN);
    let Got::Page(page) = &got[0].1 else {
        panic!("7: a snapshot, not {:?}", got[0].1);
    };
    assert!(page.live.is_empty(), "7: {page:?}");
    assert_eq!(page.tombs.len(), 1, "7: one tombstone, {page:?}");
    assert_eq!(
        (page.tombs[0].id.as_str(), page.tombs[0].seq),
        ("", del.stamp.seq),
        "7: at s3"
    );
    assert_held(&again, del.stamp, "7, with (R, s3) within W");
    let after = common::eventually_some("7: the tombstone leaves the window", || async {
        let (got, _) = get_carrying(&p, ORIGIN, held(del.stamp)).await;
        matches!(&got[0].1, Got::Page(_)).then_some(got)
    })
    .await;
    assert!(deleted.elapsed() >= W, "7: never before W");
    assert_no_entry(&after, r, "7, with (R, s3) after W");

    // 8. A restart. The plan again, v3 at s4; the second instance, under
    //    R2, puts it again at t1; the third, under R3, puts nothing.
    let v3 = w.put("v3").await.unwrap();
    let (got, _) = get_carrying(&p, ORIGIN, None).await;
    assert_plan(&got, r, v3.stamp, "v3", "8, plain");
    drop((w, status_w));
    svc.close().await.unwrap();
    s.close().await.unwrap();

    let s = client(&ep).await;
    let (svc, w, status_w) = conditional_owner(&s, &path).await;
    let again = w.put("v3").await.unwrap();
    let r2 = again.stamp.run;
    assert_eq!(r2, Run::U16(n + 1), "8: a new run");
    let (got, _) = get_carrying(&p, ORIGIN, held(v3.stamp)).await;
    assert_plan(&got, r2, again.stamp, "v3", "8, with (R, s4)");
    drop((w, status_w));
    svc.close().await.unwrap();
    s.close().await.unwrap();

    let s = client(&ep).await;
    let (svc, _w, _status_w) = conditional_owner(&s, &path).await;
    let (got, _) = get_carrying(&p, ORIGIN, held(again.stamp)).await;
    assert_no_entry(&got, Run::U16(n + 2), "8, with (R2, t1)");
    svc.close().await.unwrap();
}

/// What a GET carried: its payload and its `Encoding`, none for a GET
/// with no payload.
type Carried = Option<(Vec<u8>, String)>;

/// §16's played owner (steps 9 and 10): a session of the test's own on the
/// fleet manager's state keys, which answers each GET with the next
/// payloads of its script, in order, on the GET's key, and keeps what each
/// GET carried.
struct Played {
    _queryable: zenoh::query::Queryable<()>,
    script: Arc<Mutex<std::collections::VecDeque<Vec<Vec<u8>>>>>,
    carried: Arc<Mutex<Vec<Carried>>>,
}

impl Played {
    async fn new(s: &zenoh::Session) -> Self {
        let script: Arc<Mutex<std::collections::VecDeque<Vec<Vec<u8>>>>> = Arc::default();
        let carried: Arc<Mutex<Vec<Carried>>> = Arc::default();
        let (next, seen) = (Arc::clone(&script), Arc::clone(&carried));
        let queryable = s
            .declare_queryable("zk2/ground/fleet-mgr/mission_plan.v1/state/**")
            .complete(true)
            .callback(move |q| {
                let Some(answers) = next.lock().unwrap().pop_front() else {
                    return;
                };
                seen.lock().unwrap().push(q.payload().map(|b| {
                    (
                        b.to_bytes().to_vec(),
                        q.encoding().map(ToString::to_string).unwrap_or_default(),
                    )
                }));
                for answer in answers {
                    q.reply(q.key_expr().clone(), answer)
                        .encoding(Encoding::ZENOH_BYTES)
                        .wait()
                        .expect("a reply");
                }
            })
            .await
            .unwrap();
        Self {
            _queryable: queryable,
            script,
            carried,
        }
    }

    /// The next GET is answered with `payloads`, one reply each, in order.
    fn answers(&self, payloads: Vec<Vec<u8>>) {
        self.script.lock().unwrap().push_back(payloads);
    }

    /// What the last GET answered carried: its payload and `Encoding`.
    fn last(&self) -> Carried {
        self.carried.lock().unwrap().last().cloned().flatten()
    }
}

/// The plan's snapshot as an owner under run `run` answers it: one page,
/// its one entry `record` at `seq`, as of that seq.
fn plan_page(run: Run, seq: u32, record: &str) -> Vec<u8> {
    use zenkey::model::collection::{Confirmation, Entry, Snapshot, Time};
    let seq = zenkey::model::wire::Seq::new(seq).expect("a seq");
    let snapshot = Snapshot {
        tag: wire::Tag::NONE,
        run,
        asof: seq,
        time: Time::Known { s: 3600, ms: 250 },
        coll: 0,
        live: vec![Entry {
            id: String::new(),
            run: None,
            seq,
            confirmation: Confirmation::None,
            record: record.as_bytes().to_vec(),
        }],
        tombs: Vec::new(),
    };
    snapshot.paginate(1024).expect("a page")[0]
        .write()
        .expect("a page writes")
}

/// What §16's consumer holds for its plan: each key's record under its
/// stamp, a value accepted by §4.3's consumer rule ([`ValueOrder`]).
#[derive(Default)]
struct Holds {
    order: ValueOrder,
    plan: BTreeMap<String, (InBand, Vec<u8>)>,
}

impl Holds {
    /// Merges a read's answer: each value the consumer rule accepts. A
    /// held stamp brought none.
    fn merge(&mut self, answer: &StateAnswer) {
        for c in &answer.current {
            let Current::Value { key, sample } = c else {
                panic!("no deletion in §16's steps 9 and 10: {c:?}");
            };
            let mark = answer.mark(c).expect("an in-band stamp");
            if self.order.accept_mark(key, mark) {
                let stamp = answer.inband[key];
                self.plan
                    .insert(key.clone(), (stamp, sample.payload().to_bytes().to_vec()));
            }
        }
    }

    /// The held stamp of each member held: what a conditional read sends.
    fn stamps(&self) -> BTreeMap<String, InBand> {
        self.plan
            .iter()
            .map(|(k, (s, _))| (k.clone(), *s))
            .collect()
    }

    #[track_caller]
    fn assert_plan(&self, stamp: InBand, record: &str, step: &str) {
        assert_eq!(self.plan.len(), 1, "{step}: its plan, once");
        assert_eq!(
            self.plan.get(ORIGIN),
            Some(&(stamp, record.as_bytes().to_vec())),
            "{step}"
        );
    }
}

/// One read of the consumer's plan, the played owner answering `payloads`:
/// with the held stamps `stamps` (a conditional read), or plain with none.
/// Asked again until a reply arrives (#1028): the played owner's queryable
/// reaches the consumer's session some time after it is declared, and under
/// load a GET can end at its timeout before the reply, which is no answer.
async fn played_read(
    owner: &Played,
    c: &Consumer,
    payloads: Vec<Vec<u8>>,
    stamps: Option<BTreeMap<String, InBand>>,
) -> zenkey::state::ConditionalAnswer {
    let stamps = stamps.unwrap_or_default();
    common::eventually_some("the played owner's answer arrives", || async {
        owner.script.lock().unwrap().clear();
        owner.answers(payloads.clone());
        let got = c
            .get_conditional("state/plans/{vehicle}", None, &stamps, T)
            .await
            .unwrap();
        let answered = !(got.unchanged.is_empty()
            && got.answer.current.is_empty()
            && got.answer.undecodable.is_empty()
            && got.answer.snapshots.is_empty());
        answered.then_some(got)
    })
    .await
}

/// §16 steps 9 and 10, the consumer's merge (core 0.110 §4.2, "A held
/// stamp in answer", "What unchanged says", "A snapshot in answer"), on a
/// real session against a played owner. Its conditional read carries the
/// held stamp of the mutation it holds, 6 bytes under `zenoh/bytes`. The
/// held stamp it sent, in answer, merges nothing and counts nothing
/// undecodable; a snapshot in answer is accepted, the mutation it held kept
/// once, a newer one taken. A held stamp that differs from the one its GET
/// carried, and one in reply to a GET that carried none, are each counted
/// undecodable, refused as `held`, and merge nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s16_a_consumer_reads_a_held_stamp_as_unchanged_only_in_answer() {
    let (_r1, ep) = router(None).await;
    let played = client(&ep).await;
    let owner = Played::new(&played).await;
    let (_ex, c) = executor(&client(&ep).await, true).await;
    let r = Run::U16(5);
    let at = |seq: u32| InBand {
        run: r,
        seq: zenkey::model::wire::Seq::new(seq).expect("a seq"),
    };
    let stamp_bytes = |seq: u32| wire::HeldStamp::new(at(seq)).write();
    // One read, the played owner answering `payload`.
    let read = |payload: Vec<u8>, stamps: Option<BTreeMap<String, InBand>>| {
        played_read(&owner, &c, vec![payload], stamps)
    };
    let mut holds = Holds::default();
    let seed = read(plan_page(r, 7, "v1"), None).await;
    assert_eq!(owner.last(), None, "a seed's GET carries no payload");
    assert!(seed.unchanged.is_empty());
    holds.merge(&seed.answer);
    holds.assert_plan(at(7), "v1", "the seed");

    // 9, first read: the held stamp (R, 7) in answer.
    let got = read(stamp_bytes(7), Some(holds.stamps())).await;
    assert_eq!(
        owner.last(),
        Some((vec![0xe0, 0, 5, 0, 0, 7], "zenoh/bytes".to_owned())),
        "9: the read carries the held stamp of the mutation held"
    );
    assert_eq!(
        got.unchanged.iter().collect::<Vec<_>>(),
        [ORIGIN],
        "9: unchanged"
    );
    assert!(got.read_again.is_empty());
    assert!(
        got.answer.current.is_empty(),
        "9: a held stamp merges nothing"
    );
    assert!(got.answer.undecodable.is_empty(), "9: nothing undecodable");
    assert!(got.answer.complete);
    holds.merge(&got.answer);
    holds.assert_plan(at(7), "v1", "9, after the first read");

    // 9, second read: the plan's snapshot, v1 at seq 7, as an owner that
    // reads no payload answers.
    let got = read(plan_page(r, 7, "v1"), Some(holds.stamps())).await;
    assert_eq!(owner.last().map(|(b, _)| b), Some(stamp_bytes(7)));
    assert!(got.unchanged.is_empty(), "9: a snapshot is no held stamp");
    assert_eq!(got.answer.inband.get(ORIGIN), Some(&at(7)));
    assert!(got.answer.undecodable.is_empty());
    assert!(got.answer.omitted.iter().all(Vec::is_empty), "{got:?}");
    holds.merge(&got.answer);
    holds.assert_plan(at(7), "v1", "9, after the second read: held once");

    // 9, third read: the plan's snapshot, v2 at seq 9.
    let got = read(plan_page(r, 9, "v2"), Some(holds.stamps())).await;
    assert_eq!(owner.last().map(|(b, _)| b), Some(stamp_bytes(7)));
    assert!(got.unchanged.is_empty());
    assert!(got.answer.undecodable.is_empty());
    holds.merge(&got.answer);
    holds.assert_plan(at(9), "v2", "9, after the third read");

    // 10. A held stamp that differs from the one the GET carried, then one
    //     in reply to a GET that carried none: each `held`, nothing merged.
    let got = read(stamp_bytes(8), Some(holds.stamps())).await;
    assert_eq!(owner.last().map(|(b, _)| b), Some(stamp_bytes(9)));
    assert!(got.unchanged.is_empty(), "10: (R, 8) answers no (R, 9)");
    assert!(got.answer.current.is_empty());
    assert_eq!(
        got.answer.undecodable.get(ORIGIN).map(|u| u.token()),
        Some("held"),
        "10: counted undecodable, refused as held"
    );
    holds.merge(&got.answer);
    holds.assert_plan(at(9), "v2", "10, after (R, 8)");

    let got = read(stamp_bytes(9), None).await;
    assert_eq!(owner.last(), None, "10: a plain read carries no payload");
    assert!(
        got.unchanged.is_empty(),
        "10: it answers no GET that carried none"
    );
    let got = got.answer;
    assert!(got.current.is_empty());
    assert_eq!(
        got.undecodable.get(ORIGIN).map(|u| u.token()),
        Some("held"),
        "10: a held stamp answers no GET that carried none"
    );
    holds.merge(&got);
    holds.assert_plan(at(9), "v2", "10, after a held stamp unasked for");
}

/// A snapshot of no entry on the plan's key, under `run` as of `asof`: an
/// instance's word that the member had no value.
fn no_entry_page(run: Run, asof: u32) -> Vec<u8> {
    use zenkey::model::collection::{Snapshot, Time};
    let snapshot = Snapshot {
        tag: wire::Tag::NONE,
        run,
        asof: zenkey::model::wire::Seq::new(asof).expect("a seq"),
        time: Time::Known { s: 3600, ms: 250 },
        coll: 0,
        live: Vec::new(),
        tombs: Vec::new(),
    };
    snapshot.paginate(1024).expect("a page")[0]
        .write()
        .expect("a page writes")
}

/// Core 0.110 §4.2, "What unchanged says", where two instances answer one
/// conditional read (`seed/held.json`'s cases 23 and 24, on a real
/// session). Unchanged first: the mutation the read named counts as heard
/// again, so the other run's snapshot of no entry spares it. The snapshot
/// first: it drops a value held from before the GET, the answer then finds
/// nothing held, and the consumer is told to read again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_conditional_read_beside_another_instances_snapshot_of_no_entry() {
    let (_r1, ep) = router(None).await;
    let played = client(&ep).await;
    let owner = Played::new(&played).await;
    let (_ex, c) = executor(&client(&ep).await, true).await;
    let held = InBand {
        run: Run::U16(5),
        seq: zenkey::model::wire::Seq::new(7).expect("a seq"),
    };
    let stamps: BTreeMap<String, InBand> = [(ORIGIN.to_owned(), held)].into();
    let unchanged = wire::HeldStamp::new(held).write();
    let other = no_entry_page(Run::U16(6), 3);

    let got = played_read(
        &owner,
        &c,
        vec![unchanged.clone(), other.clone()],
        Some(stamps.clone()),
    )
    .await;
    assert_eq!(got.unchanged.iter().collect::<Vec<_>>(), [ORIGIN]);
    assert!(got.read_again.is_empty(), "heard again, then spared");
    assert_eq!(got.answer.snapshots.len(), 1);
    assert!(got.answer.snapshots[0].complete());
    assert!(got.answer.omitted.iter().all(Vec::is_empty), "{got:?}");
    assert!(got.answer.undecodable.is_empty());

    let got = played_read(&owner, &c, vec![other, unchanged], Some(stamps)).await;
    assert_eq!(got.unchanged.iter().collect::<Vec<_>>(), [ORIGIN]);
    assert_eq!(
        got.answer.omitted,
        [vec![ORIGIN.to_owned()]],
        "the snapshot of no entry drops what the caller held from before the GET"
    );
    assert_eq!(
        got.read_again.iter().collect::<Vec<_>>(),
        [ORIGIN],
        "the answer finds nothing held: read again, with no held stamp"
    );
    assert!(got.answer.current.is_empty());
}

/// An owner black box (`zenkey/examples/owner.rs`, built at any revision)
/// run as a process, a client of the router at `ep`: its standard output
/// line by line, and its standard input. Killed when dropped.
struct BlackBox {
    child: std::process::Child,
    stdin: std::process::ChildStdin,
    lines: flume::Receiver<String>,
}

impl BlackBox {
    fn spawn(binary: &str, args: &[&str]) -> Self {
        use std::io::BufRead;
        use std::process::{Command, Stdio};
        let mut child = Command::new(binary)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("{binary}: {e}"));
        let stdin = child.stdin.take().expect("its standard input");
        let stdout = child.stdout.take().expect("its standard output");
        let (say, lines) = flume::unbounded();
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(stdout)
                .lines()
                .map_while(Result::ok)
            {
                if say.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            stdin,
            lines,
        }
    }

    /// Its next line, within [`common::SETTLE`].
    async fn line(&self) -> String {
        tokio::time::timeout(common::SETTLE, self.lines.recv_async())
            .await
            .expect("a line from the owner")
            .expect("the owner is running")
    }

    /// One command, and its answer.
    async fn ask(&mut self, command: &str) -> String {
        use std::io::Write;
        writeln!(self.stdin, "{command}").expect("the owner reads its standard input");
        self.line().await
    }
}

impl Drop for BlackBox {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Compatibility (core 0.110 §4.2, "An owner built before this version
/// reads no payload on a state GET. It answers every conditional read
/// whole."; "A snapshot in answer"): a consumer's conditional read of an
/// owner that predates the held stamp is answered with the member's
/// snapshot, and the consumer accepts it, the mutation it held kept once.
/// So is a raw GET carrying the member's own held stamp, another seq, or
/// bytes that are no held stamp.
///
/// The owner is a black box built before #986's J1, named by
/// `ZK2_OWNER_BEFORE_0_110` (`zk blackbox` at such a revision; the lane's
/// is `/srv/dev/scratch/zenkey/bin/547d202a/owner`), so the test runs only
/// where one is at hand:
///
/// ```text
/// ZK2_OWNER_BEFORE_0_110=<path> cargo nextest run -p zenkey --test state \
///     --run-ignored only -E 'test(built_before_core_0_110)'
/// ```
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "needs an owner black box built before core 0.110: ZK2_OWNER_BEFORE_0_110=<path>"]
async fn an_owner_built_before_core_0_110_answers_a_conditional_read_whole() {
    let binary = std::env::var("ZK2_OWNER_BEFORE_0_110")
        .expect("ZK2_OWNER_BEFORE_0_110 names an owner black box built before core 0.110");
    let (_r1, ep) = router(None).await;
    let contract = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/contracts/mission_plan.v1.toml");
    let mut owner = BlackBox::spawn(
        &binary,
        &[
            "--connect",
            &ep,
            "ground/fleet-mgr",
            &contract.display().to_string(),
        ],
    );
    assert_eq!(owner.line().await, format!("connected {ep}"));
    assert!(owner.line().await.starts_with("ready "), "the owner is up");
    assert_eq!(
        owner
            .ask("put mission_plan.v1 state/plans/{vehicle} vehicle-01")
            .await,
        format!("put {ORIGIN}")
    );

    // The consumer's seed, then its conditional read with the stamp it
    // holds: a snapshot in answer, accepted, the same mutation.
    let (_ex, c) = executor(&client(&ep).await, true).await;
    let mut holds = Holds::default();
    let seed = answer(&c, None).await;
    holds.merge(&seed);
    let (stamp, record) = holds.plan[ORIGIN].clone();
    let got = common::eventually_some("the owner answers the conditional read", || async {
        let got = c
            .get_conditional("state/plans/{vehicle}", None, &holds.stamps(), T)
            .await
            .unwrap();
        (!got.answer.current.is_empty()).then_some(got)
    })
    .await;
    assert!(got.unchanged.is_empty(), "it sends no held stamp: {got:?}");
    assert!(got.answer.undecodable.is_empty(), "{got:?}");
    assert!(got.answer.complete);
    assert_eq!(got.answer.snapshots.len(), 1, "the member's snapshot");
    assert!(got.answer.snapshots[0].complete());
    assert_eq!(got.answer.inband.get(ORIGIN), Some(&stamp));
    holds.merge(&got.answer);
    assert_eq!(
        holds.plan.get(ORIGIN),
        Some(&(stamp, record.clone())),
        "the mutation it held, once"
    );

    // Raw, what the owner sends for each payload: the member's snapshot.
    let p = client(&ep).await;
    let its_own = wire::HeldStamp::new(stamp).write();
    let another = wire::HeldStamp::new(InBand {
        run: stamp.run,
        seq: zenkey::model::wire::Seq::new(stamp.seq.get() + 1).expect("a seq"),
    })
    .write();
    for (what, payload) in [
        ("no payload", None),
        ("its member's own held stamp", Some(its_own)),
        ("another seq", Some(another)),
        ("bytes that are no held stamp", Some(b"junk".to_vec())),
    ] {
        let payload = payload.map(|b| (b, Encoding::ZENOH_BYTES));
        let (got, _) = get_carrying(&p, ORIGIN, payload).await;
        assert_plan(
            &got,
            stamp.run,
            stamp,
            std::str::from_utf8(&record).expect("the example's record is text"),
            what,
        );
    }
}
