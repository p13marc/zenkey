//! Core §3.3's compact descriptor, read beside the JSON one (#980's C5b):
//! the runtime's readers, `presence::serving` through a consumer,
//! `answer::owner_revision_held` and the retrieval of a revision a compact
//! descriptor names (§8.4), which a profile's reader makes once and keeps
//! (#1322). Each owner is `common::compact_owner`'s, a raw session, so both
//! forms answer one descriptor; the runtime's own writer (C5c) is
//! `constrained.rs`' §10 step 7.
//!
//! A reader tells the forms apart by the reply's `Encoding` alone, reads a
//! compact one through the catalogs it holds, and without one reads none
//! of it (`unknown_catalog`), never a guess (§8.6).

mod common;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::compact_owner::{self, RUN};
use common::{T, client, contract, eventually, router};
use zenkey::answer::{OwnerRevision, owner_revision, owner_revision_held};
use zenkey::consumer::Consumer;
use zenkey::model::canonical::Fingerprint;
use zenkey::model::catalog::Catalog;
use zenkey::model::contract::Contract;
use zenkey::model::descriptor::Form;
use zenkey::model::grammar::{Addr, InstanceId};
use zenkey::model::wire::Run;
use zenkey::presence::{self, Found, Held};
use zenoh::bytes::Encoding;

const JSON: &str = "lab/json";
const COMPACT: &str = "lab/compact";
const INSTANCE: &str = "00000000000000c5";

fn addr(s: &str) -> Addr {
    s.parse().expect("an address")
}

fn instance() -> InstanceId {
    INSTANCE.parse().expect("an instance id")
}

/// `nav.v2` (one capability gate, `imu`) and `ping.v1` (none).
fn revisions() -> (Contract, Contract) {
    (contract("nav.v2"), contract("ping.v1"))
}

/// The two owners, each listing `revisions` tokenless with `imu` held: one
/// answering the JSON form, one the compact form. The catalog lists both
/// revisions.
async fn owners(
    s: &zenoh::Session,
    revisions: &[&Contract],
) -> (Catalog, compact_owner::Owner, compact_owner::Owner) {
    let catalog = compact_owner::catalog(revisions);
    let d = |a| compact_owner::descriptor(a, INSTANCE, &catalog, revisions, false, &["imu"], None);
    let json = compact_owner::serve(s, &d(JSON), Form::Json, Vec::new()).await;
    let bytes = compact_owner::compact(&d(COMPACT), &catalog, revisions);
    let compact = compact_owner::serve(s, &d(COMPACT), Form::Compact, bytes).await;
    (catalog, json, compact)
}

/// One GET each: the JSON form reads with nothing held; the compact one
/// reads through the catalog and its revisions to the same members, and
/// holding no catalog it is not read, `unknown_catalog`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_compact_descriptor_reads_through_its_catalog_beside_a_json_one() {
    let (_r, ep) = router(None).await;
    let (owner, tool) = (client(&ep).await, client(&ep).await);
    let (nav, ping) = revisions();
    let (catalog, _json, _compact) = owners(&owner, &[&nav, &ping]).await;
    let held = Held::new(
        Arc::new(vec![catalog.clone()]),
        vec![Arc::new(nav.clone()), Arc::new(ping.clone())],
    );
    let json = eventually_found(&tool, JSON, &Held::default()).await;
    let compact = eventually_found(&tool, COMPACT, &held).await;
    let (Found::Descriptor(j, _), Found::Descriptor(c, bytes)) = (json, compact) else {
        panic!("both read");
    };
    assert!(
        bytes.len() < 30,
        "the compact form's bytes: {}",
        bytes.len()
    );
    assert_eq!(c.service, COMPACT);
    assert_eq!(c.instance, INSTANCE);
    assert_eq!(c.run.as_deref(), Some(RUN));
    assert_eq!(c.catalog, Some(catalog.id().hex()));
    assert_eq!(c.capabilities, j.capabilities);
    assert_eq!(c.interfaces.len(), 2);
    for (c, j) in c.interfaces.iter().zip(&j.interfaces) {
        assert_eq!(
            (&c.iface, &c.contract, c.token, c.standby),
            (&j.iface, &j.contract, j.token, j.standby)
        );
    }
    // Holding no catalog: the JSON form still reads, the compact one does not.
    let none = presence::descriptor(&tool, &addr(COMPACT), &instance(), T)
        .await
        .unwrap();
    match none {
        Found::Unread(why) => assert!(why.starts_with("unknown_catalog"), "{why}"),
        other => panic!("not read without a catalog: {other:?}"),
    }
    // Holding the catalog and not `ping.v1`, retrieving nothing: its bitmap
    // has no width to read by (`unknown_revision`).
    let lacking = Held::new(Arc::new(vec![catalog]), vec![Arc::new(nav)]);
    match presence::descriptor_held(&tool, &addr(COMPACT), &instance(), &lacking, T)
        .await
        .unwrap()
    {
        Found::Unread(why) => assert!(why.starts_with("unknown_revision"), "{why}"),
        other => panic!("a revision not held: {other:?}"),
    }
}

/// A revision the compact descriptor names and the reader lacks is
/// retrieved from its holder (§8.4) before the rest is read; with no
/// holder it cannot be had, and the descriptor is not read.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_revision_the_reader_lacks_is_retrieved_first() {
    let (_r, ep) = router(None).await;
    let (owner, tool) = (client(&ep).await, client(&ep).await);
    let (nav, ping) = revisions();
    let (catalog, _json, mut compact) = owners(&owner, &[&nav, &ping]).await;
    let held = Held::new(Arc::new(vec![catalog]), vec![Arc::new(nav.clone())]).retrieving();
    eventually("the instance's descriptor answers", || async {
        !matches!(
            presence::descriptor_held(&tool, &addr(COMPACT), &instance(), &held, T).await,
            Ok(Found::Nothing)
        )
    })
    .await;
    match presence::descriptor_held(&tool, &addr(COMPACT), &instance(), &held, T)
        .await
        .unwrap()
    {
        Found::Unread(why) => assert!(why.starts_with("unknown_revision"), "{why}"),
        other => panic!("no holder of ping.v1: {other:?}"),
    }
    compact.hold(&ping).await;
    let named = vec![(ping.iface.clone(), Fingerprint::of(&ping))];
    eventually("ping.v1 is retrieved", || async {
        zenkey::retrieval::revisions(&tool, &named, &[Arc::new(nav.clone())], T)
            .await
            .len()
            == 1
    })
    .await;
    assert!(
        zenkey::retrieval::revisions(&tool, &named, &[Arc::new(ping.clone())], T)
            .await
            .is_empty(),
        "a revision held is not retrieved"
    );
    match presence::descriptor_held(&tool, &addr(COMPACT), &instance(), &held, T)
        .await
        .unwrap()
    {
        Found::Descriptor(d, _) => assert_eq!(d.interfaces[1].iface, "ping.v1"),
        other => panic!("read once ping.v1 is retrieved: {other:?}"),
    }
}

/// A queryable answering `bytes` under `encoding` on `key`, with the count
/// of the GETs that reached it.
async fn counting(
    s: &zenoh::Session,
    key: zenoh::key_expr::OwnedKeyExpr,
    bytes: Arc<[u8]>,
    encoding: Encoding,
) -> (zenoh::query::Queryable<()>, Arc<AtomicUsize>) {
    use zenoh::Wait;
    let asked = Arc::new(AtomicUsize::new(0));
    let (reply, counted) = (key.clone(), Arc::clone(&asked));
    let answering = s
        .declare_queryable(key)
        .complete(true)
        .callback(move |q| {
            counted.fetch_add(1, Ordering::SeqCst);
            let _ = q
                .reply(reply.clone(), bytes.to_vec())
                .encoding(encoding.clone())
                .wait();
        })
        .await
        .expect("a queryable");
    (answering, asked)
}

/// A holder of `revision`'s bundle on its contract key (core §8.4), with
/// the count of the GETs that reached it.
async fn counting_holder(
    s: &zenoh::Session,
    revision: &Contract,
) -> (zenoh::query::Queryable<()>, Arc<AtomicUsize>) {
    let imp = zenkey::Implementation::new(revision.clone());
    let key = zenkey::model::grammar::contract_key(imp.iface(), imp.fingerprint().hex())
        .expect("a contract key")
        .into_keyexpr();
    let bundle = Arc::clone(imp.bundle_bytes());
    counting(s, key, bundle, Encoding::APPLICATION_JSON).await
}

/// `lab/compact`'s `instance`, its compact descriptor naming `revisions`
/// through `catalog` as `owners`' does: its instance token and its
/// descriptor's queryable, to hold, with the count of the descriptor GETs
/// that reached it.
async fn counted_instance(
    s: &zenoh::Session,
    instance: &str,
    catalog: &Catalog,
    revisions: &[&Contract],
) -> (
    (
        zenoh::liveliness::LivelinessToken,
        zenoh::query::Queryable<()>,
    ),
    Arc<AtomicUsize>,
) {
    let d = compact_owner::descriptor(COMPACT, instance, catalog, revisions, false, &["imu"], None);
    let bytes = compact_owner::compact(&d, catalog, revisions);
    let id: InstanceId = instance.parse().expect("an instance id");
    let key = zenkey::model::grammar::instance_key(&addr(COMPACT), &id)
        .expect("an instance key")
        .into_keyexpr();
    let token = s
        .liveliness()
        .declare_token(key.clone())
        .await
        .expect("an instance token");
    let (descriptor, asked) = counting(s, key, bytes.into(), Encoding::ZENOH_BYTES).await;
    ((token, descriptor), asked)
}

/// Waits until `tool` retrieves `revision` from a holder.
async fn retrievable(tool: &zenoh::Session, revision: &Contract) {
    let fp = Fingerprint::of(revision);
    eventually("the revision's holder answers", || async {
        matches!(
            zenkey::retrieval::fetch_bundle(tool, &revision.iface, &fp, T).await,
            Ok(zenkey::retrieval::Retrieved::Bundle(..))
        )
    })
    .await;
}

/// Waits until `tool` sees the token of each of `lab/compact`'s `instances`
/// and each one's descriptor answers. The descriptors are read holding
/// both revisions, so no holder is asked.
async fn described(
    tool: &zenoh::Session,
    catalog: &Catalog,
    nav: &Contract,
    ping: &Contract,
    instances: &[&str],
) {
    let held = Held::new(
        Arc::new(vec![catalog.clone()]),
        vec![Arc::new(nav.clone()), Arc::new(ping.clone())],
    );
    let mut tokens: Vec<String> = instances
        .iter()
        .map(|i| format!("zk2/{COMPACT}/@zk/instance/{i}"))
        .collect();
    tokens.sort();
    eventually("each instance is seen and its descriptor read", || async {
        let seen =
            presence::liveliness_keys(tool, &format!("zk2/{COMPACT}/@zk/instance/*"), T).await;
        if !seen.is_ok_and(|keys| keys == tokens) {
            return false;
        }
        for i in instances {
            let i: InstanceId = i.parse().expect("an instance id");
            let found = presence::descriptor_held(tool, &addr(COMPACT), &i, &held, T).await;
            if !matches!(found, Ok(Found::Descriptor(..))) {
                return false;
            }
        }
        true
    })
    .await;
}

/// A profile's reader keeps the revision it retrieved to read a compact
/// descriptor (#1322). `lab/compact` names `ping.v1`, which the reader
/// lacks. While nobody holds it the descriptor is not read,
/// `no_descriptor`, and the reader keeps nothing of that. Once a holder is
/// there, two reads cost it one GET, and the descriptor is read both
/// times: it lists no `health.v2`, `not_listed`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_reader_retrieves_a_revision_a_compact_descriptor_names_once() {
    use zenkey::model::health::Reason;
    let (_r, ep) = router(None).await;
    let (owner, tool) = (client(&ep).await, client(&ep).await);
    let (nav, ping) = revisions();
    let (catalog, _json, _compact) = owners(&owner, &[&nav, &ping]).await;
    described(&tool, &catalog, &nav, &ping, &[INSTANCE]).await;
    let reader = zenkey::health::v2::Reader::new(&tool, &[COMPACT])
        .unwrap()
        .with_catalog(&catalog)
        .with_contracts([Arc::new(nav.clone())]);
    let read = reader.read().await.unwrap();
    assert_eq!(
        read[&addr(COMPACT)].judged.reason,
        Reason::NoDescriptor,
        "nobody holds ping.v1"
    );
    let (_holder, asked) = counting_holder(&owner, &ping).await;
    retrievable(&tool, &ping).await;
    let base = asked.load(Ordering::SeqCst);
    for n in 1..=2 {
        let read = reader.read().await.unwrap();
        assert_eq!(
            read[&addr(COMPACT)].judged.reason,
            Reason::NotListed,
            "read {n}: the descriptor is read"
        );
    }
    assert_eq!(
        asked.load(Ordering::SeqCst) - base,
        1,
        "ping.v1 is retrieved at the first of the two reads and kept for the second"
    );
}

/// Two instances whose compact descriptors name one revision the reader
/// lacks cost its holder one GET (#1322): what the descriptors of one read
/// name is had once for all of them. Both are read: the one read asks each
/// instance for its descriptor, and leaves none unread, `not_listed`, where
/// one not read is `no_descriptor`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_reader_retrieves_once_a_revision_two_instances_name() {
    use zenkey::model::alarms::Reason;
    const SECOND: &str = "00000000000000c6";
    let (_r, ep) = router(None).await;
    let (owner, tool) = (client(&ep).await, client(&ep).await);
    let (nav, ping) = revisions();
    let revs = [&nav, &ping];
    let catalog = compact_owner::catalog(&revs);
    let (_first, first) = counted_instance(&owner, INSTANCE, &catalog, &revs).await;
    let (_second, second) = counted_instance(&owner, SECOND, &catalog, &revs).await;
    let (_holder, asked) = counting_holder(&owner, &ping).await;
    retrievable(&tool, &ping).await;
    described(&tool, &catalog, &nav, &ping, &[INSTANCE, SECOND]).await;
    let count = || [&asked, &first, &second].map(|n| n.load(Ordering::SeqCst));
    let base = count();
    let reader = zenkey::alarms::v2::Reader::new(&tool, &[COMPACT])
        .unwrap()
        .with_catalog(&catalog)
        .with_contracts([Arc::new(nav.clone())]);
    let read = reader.read().await.unwrap();
    let now = count();
    assert_eq!(
        (now[1] - base[1], now[2] - base[2]),
        (1, 1),
        "the one read asks each instance for its descriptor"
    );
    assert_eq!(
        read[&addr(COMPACT)].set.reason,
        Reason::NotListed,
        "and leaves neither unread"
    );
    assert_eq!(
        now[0] - base[0],
        1,
        "one GET for the revision both instances name"
    );
}

/// The descriptor lists the standard `health.v2` too, so the reader's
/// third step wants every revision it names, `ping.v1` among them (#1322).
/// It finds the one its first step kept: two reads cost the holder one
/// GET. Before, the count was 3: one at each step of the first read, and
/// one at the first step of the second.
///
/// Nobody holds `health.v2`'s bundle: both steps take it from the
/// contracts this crate embeds. The first reads the descriptor through it,
/// where one not read is `no_descriptor`; the third takes the status's
/// horizon from it, so the status nobody put is `silent`, where one with
/// no horizon is `not_a_horizon`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_reader_finds_at_its_third_step_the_revision_its_first_kept() {
    use zenkey::model::freshness::Reason as Freshness;
    use zenkey::model::health::Reason;
    let (_r, ep) = router(None).await;
    let (owner, tool) = (client(&ep).await, client(&ep).await);
    let (nav, ping) = revisions();
    let health = zenkey::health::v2::implementation().shared_contract();
    let (catalog, _json, _compact) = owners(&owner, &[&nav, &ping, &*health]).await;
    let (_holder, asked) = counting_holder(&owner, &ping).await;
    retrievable(&tool, &ping).await;
    described(&tool, &catalog, &nav, &ping, &[INSTANCE]).await;
    let base = asked.load(Ordering::SeqCst);
    let reader = zenkey::health::v2::Reader::new(&tool, &[COMPACT])
        .unwrap()
        .with_catalog(&catalog)
        .with_contracts([Arc::new(nav.clone())]);
    for n in 1..=2 {
        let read = reader.read().await.unwrap();
        assert_eq!(
            read[&addr(COMPACT)].judged.reason,
            Reason::Freshness(Freshness::Silent),
            "read {n}: the descriptor is read, and its status judged at health.v2's horizon"
        );
    }
    assert_eq!(
        asked.load(Ordering::SeqCst) - base,
        1,
        "ping.v1 is wanted at both steps of both reads, and retrieved once"
    );
}

/// `presence::serving`, through a consumer of `nav.v2` bound to both
/// owners, each tokenless: holding the catalog, both serve; holding none,
/// the compact one's address is undescribed, `unknown_catalog` its reason,
/// and the read not complete (observer §3.6), never absent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn serving_reads_a_tokenless_provider_by_its_compact_descriptor() {
    let (_r, ep) = router(None).await;
    let (owner, tool) = (client(&ep).await, client(&ep).await);
    let (nav, ping) = revisions();
    let (catalog, _json, mut compact) = owners(&owner, &[&nav, &ping]).await;
    compact.hold(&ping).await;
    let consumer = |c: Option<&Catalog>| {
        let k =
            Consumer::for_tool(&tool, Arc::new(nav.clone()), &["lab/*"], &BTreeMap::new()).unwrap();
        match c {
            Some(c) => k.with_catalogs([c.clone()]),
            None => k,
        }
    };
    let with = consumer(Some(&catalog));
    eventually(
        "both serve, the compact one read through the catalog",
        || async {
            with.presence(T)
                .await
                .is_ok_and(|p| p.complete && p.providers == vec![addr(COMPACT), addr(JSON)])
        },
    )
    .await;
    let without = consumer(None);
    let p = without.presence(T).await.unwrap();
    assert_eq!(p.providers, vec![addr(JSON)], "{p:?}");
    assert_eq!(p.undescribed, vec![addr(COMPACT)], "{p:?}");
    assert!(
        !p.complete,
        "a descriptor not read leaves the read not complete"
    );
    assert!(
        p.errors
            .iter()
            .any(|e| e.contains(COMPACT) && e.contains("not read: unknown_catalog")),
        "{:?}",
        p.errors
    );
}

/// A consumer of a first-hop device's own interface (core §8.4; rc-023's
/// part B): `lab/hop`, the runtime's owner on its first hop given the
/// catalog, implements `health.v1`, which uses `freshness.v2`, and
/// `ping.v1`. It writes its descriptor compact, all three tokenless, and
/// holds no bundle, nor does anyone else. A consumer of `ping.v1` holding
/// only its own contract and the catalog reads the descriptor, the two
/// standard contracts this crate's own (`zenkey::standard`), and binds:
/// the device serves, the read complete. Before, it retrieved them from
/// no holder, and the device was undescribed, never bound.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_consumer_holding_its_own_contract_binds_a_first_hop_device() {
    use zenkey::{Implementation, ServiceBuilder, ServiceConfig};
    const HOP: &str = "lab/hop";
    let (_r, ep) = router(None).await;
    let (device, ground) = (client(&ep).await, client(&ep).await);
    let ping = contract("ping.v1");
    let fp = |hex: &str| Fingerprint::parse(&format!("sha256:{hex}")).expect("a fingerprint");
    let mut catalog = Catalog::new(0).expect("a catalog");
    for (iface, f) in [
        (zenkey::health::iface(), fp(zenkey::health::FINGERPRINT)),
        (
            zenkey::heartbeat::iface(),
            fp(zenkey::heartbeat::FINGERPRINT),
        ),
        (ping.iface.clone(), Fingerprint::of(&ping)),
    ] {
        catalog.push(iface, f).expect("an entry");
    }
    let mut b = ServiceBuilder::new(&device, ServiceConfig::new(addr(HOP)).first_hop());
    b.catalog(catalog.clone()).expect("the catalog first");
    let health = b.health_v1().await.expect("health.v1");
    b.implement(Implementation::new(ping.clone()))
        .expect("ping.v1");
    for r in &ping.resources {
        let _ = b.expose(&ping.iface, &zenkey::implementation::resource_name(r));
    }
    let svc = b.start().await.expect("lab/hop starts");
    assert_eq!(
        svc.descriptor_form(),
        Form::Compact,
        "a first hop given a catalog"
    );

    let consumer = Consumer::for_tool(&ground, Arc::new(ping.clone()), &[HOP], &BTreeMap::new())
        .expect("a consumer")
        .with_catalogs([catalog.clone()]);
    eventually("the device serves, its descriptor read", || async {
        consumer
            .presence(T)
            .await
            .is_ok_and(|p| p.complete && p.providers == vec![addr(HOP)])
    })
    .await;
    assert_eq!(
        consumer.wait_for_provider(T).await.expect("a read"),
        Some(addr(HOP)),
        "bound"
    );

    // What it read: every interface, from its own contract, the standard
    // two and the catalog; no holder of any bundle answered.
    let held = Held::new(Arc::new(vec![catalog]), vec![Arc::new(ping)]).retrieving();
    match presence::descriptor_held(&ground, &addr(HOP), svc.instance(), &held, T)
        .await
        .expect("a GET")
    {
        Found::Descriptor(d, _) => {
            let listed: std::collections::BTreeSet<(String, bool)> = d
                .interfaces
                .iter()
                .map(|e| (e.iface.clone(), e.token))
                .collect();
            assert_eq!(
                listed,
                [
                    ("freshness.v2", false),
                    ("health.v1", false),
                    ("ping.v1", false)
                ]
                .map(|(i, t)| (i.to_owned(), t))
                .into(),
            );
        }
        other => panic!("read through its own contract and the catalog: {other:?}"),
    }
    let replies = ground
        .get("zk2/@zk/contract/**")
        .timeout(T)
        .await
        .expect("a GET");
    let mut served = 0;
    while let Ok(r) = replies.recv_async().await {
        served += usize::from(r.result().is_ok());
    }
    assert_eq!(
        served, 0,
        "a first hop holds no bundle, and nobody else does"
    );
    drop(health);
    svc.close().await.expect("close");
}

/// `answer::owner_revision_held`: the descriptor stating the snapshot's
/// run names the revision, in either form; a compact one read through no
/// catalog is no word (`Unread`), never a guess.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_owners_revision_is_read_from_either_form() {
    let (_r, ep) = router(None).await;
    let (owner, tool) = (client(&ep).await, client(&ep).await);
    let (nav, ping) = revisions();
    let (catalog, _json, mut compact) = owners(&owner, &[&nav, &ping]).await;
    compact.hold(&ping).await;
    let run = Run::from_hex(RUN).expect("a run");
    let fp = Fingerprint::of(&nav).to_string();
    let key = |a: &str| format!("zk2/{a}/nav.v2/state/pose");
    let held = Held::new(Arc::new(vec![catalog]), vec![Arc::new(nav.clone())]).retrieving();
    eventually("the JSON owner's revision is named", || async {
        owner_revision(&tool, &key(JSON), run, &nav.iface, T).await
            == OwnerRevision::Named(fp.clone())
    })
    .await;
    eventually("the compact owner's revision is named", || async {
        owner_revision_held(&tool, &key(COMPACT), run, &nav.iface, &held, T).await
            == OwnerRevision::Named(fp.clone())
    })
    .await;
    assert_eq!(
        owner_revision(&tool, &key(COMPACT), run, &nav.iface, T).await,
        OwnerRevision::Unread,
        "holding no catalog, the compact descriptor is no word"
    );
    let other = Run::from_hex("0008").expect("a run");
    assert_eq!(
        owner_revision_held(&tool, &key(COMPACT), other, &nav.iface, &held, T).await,
        OwnerRevision::Unread,
        "no descriptor states run 0008"
    );
}

/// The descriptor of `address`'s instance, once one answers.
async fn eventually_found(tool: &zenoh::Session, address: &str, held: &Held) -> Found {
    let (a, i) = (addr(address), instance());
    let get = || presence::descriptor_held(tool, &a, &i, held, T);
    eventually("the descriptor answers", || async {
        !matches!(get().await, Ok(Found::Nothing))
    })
    .await;
    get().await.unwrap()
}

/// The runtime's other readers (#980 C5b2): a `Client` given the catalog
/// finds a tokenless provider by its compact descriptor, one given none
/// leaves it undescribed; `presence::heard` reads a compact descriptor's
/// put by its form, and `Found::zid` its `meta.zid`, which `timing` and
/// `arbitration` attribute a stamp by.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_client_and_a_put_read_the_compact_form() {
    use zenkey::Client;
    let (_r, ep) = router(None).await;
    let (owner, tool) = (client(&ep).await, client(&ep).await);
    let (nav, ping) = revisions();
    let revs = [&nav, &ping];
    let catalog = compact_owner::catalog(&revs);
    let d = compact_owner::descriptor(
        COMPACT,
        INSTANCE,
        &catalog,
        &revs,
        false,
        &["imu"],
        Some("a1b2"),
    );
    let bytes = compact_owner::compact(&d, &catalog, &revs);
    // The put first, heard by a subscriber holding the catalog and both
    // revisions, and by one holding no catalog.
    let held = Held::new(
        Arc::new(vec![catalog.clone()]),
        vec![Arc::new(nav.clone()), Arc::new(ping.clone())],
    );
    type Heard = Vec<(bool, Option<u128>)>;
    let heard: Arc<std::sync::Mutex<Heard>> = Arc::default();
    let h = Arc::clone(&heard);
    let _sub = tool
        .declare_subscriber("zk2/lab/*/@zk/instance/*")
        .callback(move |s| {
            for (with, held) in [(true, &held), (false, &Held::default())] {
                if let Some((_, _, found)) = presence::heard(&s, held) {
                    h.lock().unwrap().push((with, found.zid()));
                }
            }
        })
        .await
        .unwrap();
    let key = format!("zk2/{COMPACT}/@zk/instance/{INSTANCE}");
    eventually("the put is heard both ways", || async {
        owner
            .put(key.as_str(), bytes.clone())
            .encoding(zenoh::bytes::Encoding::ZENOH_BYTES)
            .await
            .unwrap();
        heard.lock().unwrap().len() >= 2
    })
    .await;
    let got = heard.lock().unwrap().clone();
    assert!(got.contains(&(true, Some(0xa1b2))), "{got:?}");
    assert!(got.contains(&(false, None)), "never a guess: {got:?}");

    let mut compact = compact_owner::serve(&owner, &d, Form::Compact, bytes).await;
    compact.hold(&ping).await;
    let with = Client::new(&tool, Arc::new(nav.clone()), &["lab/*"])
        .unwrap()
        .with_catalogs([catalog]);
    eventually(
        "the client finds the provider by its compact descriptor",
        || async {
            with.presence(T)
                .await
                .is_ok_and(|p| p.complete && p.providers == vec![addr(COMPACT)])
        },
    )
    .await;
    let without = Client::new(&tool, Arc::new(nav), &["lab/*"]).unwrap();
    let p = without.presence(T).await.unwrap();
    assert!(p.providers.is_empty(), "{p:?}");
    assert_eq!(p.undescribed, vec![addr(COMPACT)], "{p:?}");
    let fleet = with.fleet();
    eventually("its fleet keeps the catalog", || async {
        fleet
            .presence(T)
            .await
            .is_ok_and(|p| p.providers == vec![addr(COMPACT)])
    })
    .await;
}
