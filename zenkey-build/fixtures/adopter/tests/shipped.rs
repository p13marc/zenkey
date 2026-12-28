//! What zenoh-modem ships, as this zenkey reads and generates it (#1271).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use zenkey::{ServiceBuilder, ServiceConfig};
use zenkey_adopter_test::zk2;

/// What a `declare` must fit in: tokio's default worker stack, which is what
/// zenoh-modem's daemon runs on. `codegen-test`'s `wide.rs` holds the
/// tighter bound, for `modem.v3`.
const STACK: usize = 2 << 20;

fn contracts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("contracts")
}

fn implementations() -> Vec<zenkey::Implementation> {
    vec![
        zk2::modem_v4::implementation(),
        zk2::node_v1::implementation(),
        zk2::mm_config_v1::implementation(),
        zk2::netdev_config_v1::implementation(),
        zk2::sbd_config_v1::implementation(),
        zk2::sbd_gateway_config_v1::implementation(),
        zk2::cell_config_v1::implementation(),
        zk2::sim_config_v1::implementation(),
        zk2::sx1262_config_v1::implementation(),
    ]
}

/// The build script lists its directories, so a contract crate zenoh-modem
/// adds would be copied and never generated.
#[test]
fn every_shipped_contract_is_generated() {
    let mut shipped = BTreeSet::new();
    for backend in std::fs::read_dir(contracts()).unwrap() {
        let backend = backend.unwrap().path();
        if !backend.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(backend).unwrap() {
            let file = file.unwrap().file_name().into_string().unwrap();
            if let Some(iface) = file.strip_suffix(".toml") {
                shipped.insert(iface.to_owned());
            }
        }
    }
    let generated: BTreeSet<String> = implementations()
        .iter()
        .map(|i| i.iface().to_string())
        .collect();
    assert_eq!(generated, shipped);
}

/// `modem.v4`'s fingerprint is the one zenoh-modem's own catalog holds: a
/// device in the field names its contract by it, so a zenkey that computed
/// another would leave that device unread.
#[test]
fn modem_v4_keeps_the_fingerprint_its_catalog_names() {
    let text = std::fs::read_to_string(contracts().join("modem/catalog.json")).unwrap();
    let catalog: serde_json::Value = serde_json::from_str(&text).unwrap();
    let named = catalog["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["iface"] == "modem.v4")
        .expect("the catalog lists modem.v4");
    assert_eq!(
        zk2::modem_v4::implementation().fingerprint().to_string(),
        named["contract"]
    );
}

/// `modem.v4` declares its table of reasons once, and its canonical form
/// holds it once (core §9.5, zenkey#1248): at the contract's level, on none
/// of its resources. The earlier form held it on each of them. Read from
/// the bundle the build generated, as a service holds it.
#[test]
fn modem_v4s_canonical_form_holds_its_table_of_reasons_once() {
    use zenkey::model::canonical::canonical_bytes;
    use zenkey::model::health::v2::Tables;

    let implementation = zk2::modem_v4::implementation();
    let c = implementation.contract();
    assert!(c.resources.len() > 100, "{} resources", c.resources.len());
    let bytes = canonical_bytes(c);
    let text = std::str::from_utf8(&bytes).unwrap();
    assert_eq!(text.matches("\"health.reasons\"").count(), 1);
    assert_eq!(text.matches("\"modem_no_coverage\"").count(), 1);
    assert!(text.starts_with("{\"annotations\":{\"health.reasons\":[\"modem_down\","));
    assert!(text.contains("\"format\":\"zk2-contract/draft-2\""));
    assert!(
        c.resources
            .iter()
            .all(|r| !r.annotations.contains_key("health.reasons"))
    );
    assert_eq!(Tables::of(c).reasons.map(|t| t.len()), Some(13));
}

/// Every operation answered `unavailable`, as the trait's defaults do.
struct Unserved;

impl zk2::modem_v4::Handlers for Unserved {}

/// A session that reaches nobody: declaring needs no bus.
async fn alone() -> zenkey::zenoh::Session {
    let mut c = zenkey::zenoh::Config::default();
    c.insert_json5("mode", "\"peer\"").unwrap();
    c.insert_json5("scouting/multicast/enabled", "false")
        .unwrap();
    c.insert_json5("scouting/gossip/enabled", "false").unwrap();
    c.insert_json5("listen/endpoints", "[]").unwrap();
    zenkey::zenoh::open(c).await.unwrap()
}

#[test]
fn modem_v4s_server_declares_on_a_default_worker() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(STACK)
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let session = alone().await;
        // Spawned, so the declare runs on a worker and not on this thread.
        // A stack overflow aborts the process: the test fails, loudly.
        tokio::spawn(async move {
            let mut b =
                ServiceBuilder::new(&session, ServiceConfig::new("site-a/rf0".parse().unwrap()));
            let server = zk2::modem_v4::Server::declare(&mut b, Arc::new(Unserved))
                .await
                .unwrap();
            drop(server);
            session.close().await.unwrap();
        })
        .await
        .expect("declaring modem.v4 on a 2 MiB worker");
    });
}

/// zenoh-modem serves the second majors by their names, and its calls are
/// these (`modem-mgmt/src/node.rs`): they build as they are and serve what
/// they served, now that `health()` and `alarms()` are the second majors
/// too (#1335).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn zenoh_modems_calls_serve_the_second_majors() {
    use zenkey::model::health::v2::{Kind, Tables};

    let dir = std::env::temp_dir().join(format!("zenkey-adopter-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let contract = zk2::modem_v4::contract();
    let tables = Tables::of(&contract);
    assert_eq!(tables.get(Kind::Reason).map(<[_]>::len), Some(13));

    let session = alone().await;
    let mut b = ServiceBuilder::new(&session, ServiceConfig::new("site-a/rf0".parse().unwrap()));
    let health = b.health_v2().await.unwrap();
    let mut startup = zenkey::alarms::v2::Startup::default();
    startup = startup.with_record(Arc::new(zenkey::alarms::v2::FileRecord::new(
        dir.join(format!("{}.alarms.json", "rf0")),
    )));
    let alarms: zenkey::alarms::v2::Alarms = b.alarms_v2(startup).await.unwrap();
    assert_eq!(health.iface(), &zenkey::health::v2::iface());
    assert_eq!(alarms.iface(), &zenkey::alarms::v2::iface());
    assert!(!b.implements(&zenkey::health::iface()));
    assert!(!b.implements(&zenkey::alarms::iface()));

    drop(b);
    session.close().await.unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
