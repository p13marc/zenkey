//! Fixtures shared by the integration suites (#532).
//!
//! `tests/panes/` renders surfaces one at a time; `shots.rs` renders the whole
//! window. Both need the same contracts, and the window needs a bus that is
//! not there — so the bus is a fixture too: [`World`] drives a bus-less
//! [`Zengui`] through its public messages exactly as the link would, minus the
//! link. Nothing here reaches past `zengui`'s public API.

#![allow(dead_code)]

pub mod scenes;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use zengui::app::Zengui;
use zengui::config::Settings;
use zengui::message::{BusMsg, BusTick, LinkState, Message, WatchedTotals};
use zengui::prefs::Prefs;
use zenkey_fleet::StatsTable;
use zenkey_fleet::{KeyTreeSnapshot, SampleView};

/// The zk2 contracts the window's world is described by (#614, FL6a): the
/// walkthrough and tcgui examples, loaded exactly as `--contracts` loads
/// them — tcgui's bindings file beside its contracts included, said as a
/// problem and skipped.
pub fn contract_paths() -> Vec<PathBuf> {
    let examples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../examples/zk2");
    vec![examples.join("walkthrough"), examples.join("tcgui")]
}

/// [`contract_paths`], loaded.
pub fn contracts() -> Arc<zengui::services::contracts::LoadedContracts> {
    Arc::new(zengui::services::contracts::load_all(&contract_paths()))
}

/// The metered world's contracts (#819, TD): [`contract_paths`], the
/// runtime's `telemetry.v1` scenario contract `meter.v1` (a Point counter
/// with its epoch in the Point, a bare counter with its epoch in the
/// attachment, one with neither, a Point histogram and a bare gauge), and
/// zenoh-modem's `modem.v3`, whose bare numbers carry their units only in
/// their declarations.
pub fn metered_contract_paths() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut paths = contract_paths();
    paths.push(root.join("../zenkey/tests/contracts/meter.v1.toml"));
    paths.push(root.join("../examples/zk2/zenoh-modem"));
    paths
}

/// The framed world's contracts (#981 K2): [`contract_paths`] and the
/// runtime's frame reader's contract, `linkframes.v1`.
pub fn framed_contract_paths() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut paths = contract_paths();
    paths.push(root.join("../zenkey/tests/contracts/frames/linkframes.v1.toml"));
    paths
}

/// The meterframe world's contracts (#983 T2): [`contract_paths`] and
/// `telemetry.v2`'s scenarios' contract, `meterframe.v1`, whose frame
/// resources declare their fields' series.
pub fn meterframe_contract_paths() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut paths = contract_paths();
    paths.push(root.join("../spec/profiles/telemetry/conformance/contracts/meterframe.v1.toml"));
    paths
}

/// The packed world's contracts (#979 B2): [`contract_paths`] and the
/// runtime's packed vectors' contract, `packed.v1`.
pub fn packed_contract_paths() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut paths = contract_paths();
    paths.push(root.join("../zenkey/tests/contracts/packed"));
    paths
}

/// The owner-heartbeat world's contracts (#1110's H3): [`contract_paths`],
/// the three of `freshness.v2`'s scenarios §8, `beacon.v2`, `dial.v1` and
/// `pulse.v1`, which `lab/w2` implements, and `freshness.v2`'s standard
/// contract, which its descriptor names: a scene retrieves no bundle, so
/// the window is given it as `--contracts` gives one.
pub fn w2_contract_paths() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut paths = contract_paths();
    paths.extend(W2_IFACES.map(|i| root.join(format!("../zenkey/tests/contracts/{i}.toml"))));
    paths.push(root.join("../spec/profiles/freshness/freshness.v2.toml"));
    paths
}

/// Settings for a window with no bus behind it: nothing to dial, the
/// contracts named (they arrive as a message instead), the default scope.
pub fn settings() -> Settings {
    Settings {
        namespace: String::new(),
        connect: vec!["tcp/10.0.4.2:7447".into()],
        listen: vec![],
        scouting: None,
        zenoh_config: None,
        contracts: contract_paths(),
        catalogs: vec![],
        timeout_secs: 5,
        scope: zengui::scope::ScopePreset::Everything,
        selectors: vec![],
        eager: false,
        admin_declared: false,
        echo_lines: 500,
        history_entries: 50,
        max_keys: 50_000,
        across: None,
        binding: Default::default(),
    }
}

/// A window, constructed and never connected: the link `Task` is dropped,
/// so no session ever opens.
pub fn window(prefs: Prefs) -> Zengui {
    Zengui::with_prefs(settings(), prefs, None).0
}

/// Feed one message, dropping the task it returns — there is no runtime
/// here, which is the point: whatever a task would have answered, the scene
/// answers itself with the message it would have produced.
pub fn send(app: &mut Zengui, message: Message) {
    let _ = app.update(message);
}

/// The wire axes a sample rides (core §2.4): what the monitor reads off
/// every sample, and what the Inspector compares against the declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Axes {
    pub priority: zenoh::qos::Priority,
    pub congestion: zenoh::qos::CongestionControl,
    pub reliability: zenoh::qos::Reliability,
    pub express: bool,
}

impl Axes {
    /// zenoh's defaults: what a raw put rides, and all a key no contract
    /// types can ride.
    pub const DEFAULT: Axes = Axes {
        priority: zenoh::qos::Priority::DEFAULT,
        congestion: zenoh::qos::CongestionControl::DEFAULT,
        reliability: zenoh::qos::Reliability::DEFAULT,
        express: false,
    };

    /// The axes `key` rides when its owner writes it (#614, FL12): its
    /// resource's declared QoS, mapped as the runtime's writer maps it
    /// (`zenkey::qos`), when `lens` resolves the key to a stream, state or
    /// event; zenoh's defaults for any other key.
    pub fn declared(lens: &zenkey_fleet::Lens<'_>, key: &str) -> Axes {
        use zenkey_model::contract::Body;
        let resolution = lens.resolve(key);
        match resolution.resolved.as_ref().map(|r| &r.resource().body) {
            Some(Body::Data(d)) => Axes {
                priority: zenkey::qos::priority(d.priority),
                congestion: zenkey::qos::congestion(d.congestion),
                reliability: zenkey::qos::reliability(d.reliability),
                express: d.express,
            },
            _ => Axes::DEFAULT,
        }
    }
}

/// One sample, as the monitor would hand it over, on zenoh's default axes.
pub fn sample(key: &str, payload: &[u8], encoding: &str, at: Instant) -> Arc<SampleView> {
    sample_on(key, payload, encoding, at, Axes::DEFAULT)
}

/// One sample on the axes it rode.
pub fn sample_on(
    key: &str,
    payload: &[u8],
    encoding: &str,
    at: Instant,
    axes: Axes,
) -> Arc<SampleView> {
    view(
        key,
        payload,
        encoding,
        zenoh::sample::SampleKind::Put,
        at,
        axes,
    )
}

/// [`sample_on`], carrying `attachment` (#819, TD): a bare counter's
/// in-band epoch rides one (`telemetry.v1` §2.4).
pub fn sample_attached(
    key: &str,
    payload: &[u8],
    encoding: &str,
    at: Instant,
    axes: Axes,
    attachment: Option<&[u8]>,
) -> Arc<SampleView> {
    let mut v = view(
        key,
        payload,
        encoding,
        zenoh::sample::SampleKind::Put,
        at,
        axes,
    );
    Arc::get_mut(&mut v).expect("just made").attachment =
        attachment.map(|a| zenoh::bytes::ZBytes::from(a.to_vec()));
    v
}

/// A tombstone (core §4.2) — retirement, not an empty put.
pub fn tombstone(key: &str, at: Instant) -> Arc<SampleView> {
    view(
        key,
        b"",
        "",
        zenoh::sample::SampleKind::Delete,
        at,
        Axes::DEFAULT,
    )
}

fn view(
    key: &str,
    payload: &[u8],
    encoding: &str,
    kind: zenoh::sample::SampleKind,
    at: Instant,
    axes: Axes,
) -> Arc<SampleView> {
    Arc::new(SampleView {
        key: key.to_string(),
        payload: zenoh::bytes::ZBytes::from(payload.to_vec()),
        encoding: encoding.to_string(),
        kind,
        timestamp: None,
        stamped_by: None,
        attachment: None,
        priority: axes.priority,
        congestion_control: axes.congestion,
        reliability: axes.reliability,
        express: axes.express,
        source: None,
        received: at,
    })
}

/// A small fleet, built to exercise every row anatomy the tree and echo
/// have: zk2 keys the lens resolves (#614, FL6a) — a protobuf stream and
/// state under `robot1/nav`, JSON state under `host-a/tc` — beside one whose
/// value fails its schema and one whose bytes are not their declared type,
/// so all four conformance poles have a key; v1 keys, foreign since the
/// port; foreign keys from a non-convention publisher and from another
/// deployment; a state leaf that retires; and numeric leaves whose values
/// wander so a series has something to plot.
///
/// Every zk2 key rides the axes its contract declares (#614, FL12), as an
/// owner writing through the runtime does, so the Inspector reads a match;
/// a key no contract types rides zenoh's defaults. A stranger's raw put on
/// an owned key is the one sample that rides other axes, and only when a
/// scene asks for it ([`World::tick_with_stranger`]).
pub struct World {
    stats: StatsTable,
    t0: Instant,
    ticks: u32,
    contracts: Arc<zengui::services::contracts::LoadedContracts>,
    catalog: Arc<zenkey_fleet::Catalog>,
    presence: Arc<zenkey_fleet::LivePresence>,
    seeded: Vec<zenkey_fleet::PresenceTransition>,
    /// The presence read both were built from: what a health reading of
    /// this world reads presence and descriptors as (#614, FL9).
    observed: zenkey_fleet::model::catalog::Observed,
    /// Each publisher's axes ([`Axes::declared`]), resolved once.
    axes: std::collections::BTreeMap<&'static str, Axes>,
    /// Whether `lab/meter` and `site-a/rf0` publish beside the rest
    /// ([`World::metered`], #819, TD).
    metered: bool,
    /// `robot1/teleop`'s `twist_cmd.v1` beside the rest ([`World::timed`],
    /// #908, MC).
    timed: bool,
    /// The one publisher whose samples ride in their owner's zk2c envelope
    /// (core §4.3, #976 A4; [`World::sealing`]): run `0003`, a seq per
    /// tick, under `zenoh/bytes`. Every other feed keeps its plain wire.
    sealed: Option<&'static str>,
    /// Across a constrained face ([`World::across`], #990 V7): the pump's
    /// selectors, the face scope's, and only the feeds they reach publish.
    scope: Option<Vec<String>>,
    /// `lab/packed`'s packed sensor stream beside the rest
    /// ([`World::packed`], #979 B2).
    packed: bool,
    /// `lab/modem`'s two frame resources beside the rest
    /// ([`World::framed`], #981 K2).
    framed: bool,
    /// `lab/meterframe`'s `telemetry.v2` frames beside the rest
    /// ([`World::meterframed`], #983 T2).
    meterframed: bool,
    /// What the last tick published, as [`World::verdicts`] checks it.
    last: Vec<Published>,
}

/// One publisher's payload in one tick: `(key, bytes, encoding,
/// attachment)`.
type Published = (&'static str, Vec<u8>, &'static str, Option<Vec<u8>>);

pub const ORIGIN_A: &str = "h-3fa9c2d41b7e";
pub const ORIGIN_B: &str = "h-9c04d2e1a7f3";
pub const USED: &str = "v1/h-3fa9c2d41b7e/telemetry/sysinfo/disk/var-log/used";
pub const HEALTH: &str = "v1/h-3fa9c2d41b7e/state/sysinfo/health";

/// `robot1/nav`'s position stream: a `nav.v2.Position` protobuf, valid.
pub const POSITION: &str = "zk2/robot1/nav/nav.v2/stream/position";
/// `robot1/teleop`'s command stream (#908, MC): `twist_cmd.v1`'s `cmd`, a
/// `twist_cmd.v1.Twist` protobuf, timed (period 20 ms, deadline 100 ms,
/// lifespan 100 ms) and published once a tick, 250 ms apart: missed
/// between every two samples, its owner present.
pub const TWIST_CMD: &str = "zk2/robot1/teleop/twist_cmd.v1/stream/cmd";
/// The timed publisher ([`World::timed`]).
const TIMED_FEEDS: &[(&str, &str, &str, &str, &str)] = &[(
    TWIST_CMD,
    "twist_cmd.v1",
    "stream",
    "cmd",
    "application/protobuf",
)];
/// `lab/packed`'s sensor stream (#979 B2): `packed.v1`'s `sensor`, a
/// `packed:Sensor` record of four fixed-point readings, 40 bits, sealed in
/// its envelope with its layout's tag ([`World::packed`]).
pub const PACKED_SENSOR: &str = "zk2/lab/packed/packed.v1/stream/sensor";
/// `lab/packed`'s `reading/u1` state member: `packed:Sensor` too, read by
/// S4's GET in the `inspector-packed` scene.
pub const PACKED_READING: &str = "zk2/lab/packed/packed.v1/state/reading/u1";
/// The report's sensor record (`spec/conformance/packed/vectors.json`):
/// 21.5 °C, 43.5 %, 1013.2 hPa, 3.7 V, in 40 bits.
pub const PACKED_RECORD: [u8; 5] = [0x4c, 0xea, 0xfb, 0xdc, 0xaa];
/// The packed publisher ([`World::packed`]).
const PACKED_FEEDS: &[(&str, &str, &str, &str, &str)] = &[(
    PACKED_SENSOR,
    "packed.v1",
    "stream",
    "sensor",
    "zenoh/bytes",
)];
/// `robot1/nav`'s status state: a `nav.v2.Status` protobuf, valid.
pub const NAV_STATUS: &str = "zk2/robot1/nav/nav.v2/state/status";
/// `robot1/nav`'s origin state, carrying bytes that are no `nav.v2.Origin`:
/// the undecodable pole.
pub const NAV_ORIGIN: &str = "zk2/robot1/nav/nav.v2/state/origin";
/// `host-a/tc`'s `eth0`: a `json:NetworkInterface`, valid.
pub const ETH0: &str = "zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0";
/// `host-a/tc`'s `wlan0`: JSON that decodes and fails its schema — the
/// invalid pole.
pub const WLAN0: &str = "zk2/host-a/tc/tc.netif.v1/state/interfaces/default/wlan0";

/// The `config.v1` owner of the Config scenes (#768, CD): the profile's
/// `rf`, as `scenarios.md` names it.
pub const RF0: &str = "lab/rf0";
/// Its instance; its tokens are `<instance>-<n>` (§2.6, the reference's).
pub const RF0_INSTANCE: &str = "00000000000000a1";

/// The `redundancy.v1` pair of the redundancy scene (#841, RC): ZenSight's
/// catalog singleton, `zs.catalog.v1`, with an incumbent and its standby.
pub const CATALOG: &str = "lab/catalog";
/// Its incumbent, holding the interface's token, and its standby, marked
/// and holding none.
pub const CATALOG_SERVING: &str = "00000000000000c1";
pub const CATALOG_STANDBY: &str = "00000000000000c2";

/// `zs.catalog.v1`, as `examples/zk2/zensight` holds it: governed by
/// `redundancy.v1` (election `claim`).
pub fn catalog_revision() -> Arc<zenkey_fleet::model::catalog::Revision> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../examples/zk2/zensight/zs.catalog.v1.toml");
    let l = zenkey_model::contract::load_path(&path);
    Arc::new(zenkey_fleet::model::catalog::Revision::from_contract(
        l.contract.unwrap_or_else(|| panic!("{}", l.report)),
        zenkey_fleet::report::ContractSource::File,
    ))
}

/// The arbitrated consumer of the arbitration scene (#909, BC): the
/// scenarios' `lab/rudder-l` on `rudder.v1`, its role `cmd` over
/// `steer.v1` bound to `[lab/safety, lab/*]`, as scenarios §9 binds it.
pub const RUDDER: &str = "lab/rudder-l";
pub const RUDDER_INSTANCE: &str = "00000000000000d1";
pub const RUDDER_BINDING: [&str; 2] = ["lab/safety", "lab/*"];

/// One of the arbitration scenarios' contracts, as the runtime's tests
/// keep it (`zenkey/tests/contracts/`).
pub fn arbitration_revision(name: &str) -> Arc<zenkey_fleet::model::catalog::Revision> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../zenkey/tests/contracts")
        .join(format!("{name}.toml"));
    let l = zenkey_model::contract::load_path(&path);
    Arc::new(zenkey_fleet::model::catalog::Revision::from_contract(
        l.contract.unwrap_or_else(|| panic!("{}", l.report)),
        zenkey_fleet::report::ContractSource::File,
    ))
}

/// The instant a config reading of this world ended, on this host's clock:
/// fixed, so a countdown renders the same twice.
pub fn config_read_at() -> std::time::SystemTime {
    let ms = zenkey_model::config::Time::parse("2026-10-18T09:00:00.000Z")
        .expect("an instant")
        .millis();
    std::time::SystemTime::UNIX_EPOCH + Duration::from_millis(ms as u64)
}

/// The tick a Config scene's countdown reads: 13 s after the reading, so
/// a deadline a minute after it is 47 s away.
pub fn config_now() -> std::time::SystemTime {
    config_read_at() + Duration::from_secs(13)
}

/// `(key, payload at tick n, encoding)`, one row per publisher.
type Feed = (&'static str, fn(u32) -> Vec<u8>, &'static str);

const FEEDS: &[Feed] = &[
    (
        USED,
        |n| json_point(61.0 + f64::from(n % 7) * 0.8),
        "application/json",
    ),
    (
        "v1/h-3fa9c2d41b7e/telemetry/sysinfo/system/load",
        |n| json_point(0.42 + f64::from(n % 5) * 0.11),
        "application/json",
    ),
    (
        "v1/h-3fa9c2d41b7e/telemetry/sysinfo/system/uptime",
        |n| json_point(86_400.0 + f64::from(n)),
        "application/json",
    ),
    (
        HEALTH,
        |_| br#"{"state":"ok","since":"2026-10-05T08:00:00Z"}"#.to_vec(),
        "application/json",
    ),
    (
        "v1/h-9c04d2e1a7f3/telemetry/sysinfo/system/load",
        |n| json_point(1.7 + f64::from(n % 3) * 0.2),
        "application/json",
    ),
    (
        "v1/h-9c04d2e1a7f3/telemetry/sysinfo/no/such/thing",
        |n| format!("{n}").into_bytes(),
        "text/plain",
    ),
    (
        "demo/example/foo",
        |n| format!("hello #{n}").into_bytes(),
        "text/plain",
    ),
    (
        "someotherbase/v1/h-0123456789ab/state/p/a",
        |_| vec![0xa1, 0x61, 0x6b, 0x18, 0x2a],
        "application/cbor",
    ),
];

/// The zk2 publishers a contract refuses (#614, FL6a): a value its schema
/// rejects, and bytes that are not their declared type. Published last in
/// a tick, so they lead echo's newest-first stream.
const REFUSED_FEEDS: &[Feed] = &[
    (
        WLAN0,
        |_| br#"{"name":"wlan0","index":-1,"namespace":"default","is_up":"yes"}"#.to_vec(),
        "application/json",
    ),
    (
        NAV_ORIGIN,
        // A field tag no varint can finish: not a `nav.v2.Origin`.
        |_| vec![0x0a, 0xff, 0xff, 0xff],
        "application/protobuf",
    ),
];

/// The zk2 publishers whose payloads the contract itself makes (#614,
/// FL6a): `(key, iface, kind token, template, encoding)`, synthesized per
/// tick as `zenctl gen` would (`zenkey_fleet::Synth`), so each is a valid
/// instance of its declared type and wanders like a live owner's.
const SYNTH_FEEDS: &[(&str, &str, &str, &str, &str)] = &[
    (
        POSITION,
        "nav.v2",
        "stream",
        "position",
        "application/protobuf",
    ),
    (
        NAV_STATUS,
        "nav.v2",
        "state",
        "status",
        "application/protobuf",
    ),
    (
        ETH0,
        "tc.netif.v1",
        "state",
        "interfaces/{ns}/{iface}",
        "application/json",
    ),
];

/// `lab/meter`, implementing `meter.v1` (#819, TD).
pub const METER: &str = "lab/meter";
/// A Point declared a counter, unit `1`, its epoch in the Point: an epoch
/// that changes at tick [`FRAMES_RESET_AT`] (a restart the owner marked),
/// the count starting again — a reset, with no rate across it.
pub const FRAMES: &str = "zk2/lab/meter/meter.v1/stream/frames";
/// The tick `frames` starts its second epoch at.
pub const FRAMES_RESET_AT: u32 = 16;
/// A bare counter in `By`, its epoch in the Epoch attachment: a drop at
/// tick [`BYTES_DROP_AT`] within that one epoch — `decreased`, the finding.
pub const BYTES: &str = "zk2/lab/meter/meter.v1/stream/bytes";
/// The tick `bytes` goes backwards at.
pub const BYTES_DROP_AT: u32 = 22;
/// A bare counter with no unit and no epoch: a drop at tick 14, which no
/// epoch places, so a reset, assumed — and its unit unknown.
pub const DROPS: &str = "zk2/lab/meter/meter.v1/stream/drops";
/// A Point declared a histogram, in `s`, over `[0.005, 0.01, 0.025]`.
pub const LATENCY: &str = "zk2/lab/meter/meter.v1/stream/latency";
/// A bare gauge in `dBm`.
pub const LEVEL: &str = "zk2/lab/meter/meter.v1/stream/level";
/// `site-a/rf0`, one zenoh-modem device, implementing `modem.v3`.
pub const MODEM: &str = "site-a/rf0";
/// modem's `sdu/tx_bytes_total`: a bare JSON integer, a counter in `By` by
/// its declaration alone.
pub const TX_BYTES: &str = "zk2/site-a/rf0/modem.v3/stream/sdu/tx_bytes_total";
/// modem's `radio/rssi`: a bare JSON number, a gauge in `dBm`.
pub const RSSI: &str = "zk2/site-a/rf0/modem.v3/stream/radio/rssi";

/// The instant tick 0's Points were measured at, Unix epoch milliseconds;
/// a tick is 250 ms.
const MEASURED_T0_MS: i64 = 1_792_400_000_000;

/// A Point of `kind` measured at tick `n`, carrying `value`, and `epoch`
/// and `unit` when given.
pub fn metric_point(
    n: u32,
    kind: &str,
    value: serde_json::Value,
    unit: Option<&str>,
    epoch: Option<&str>,
) -> Vec<u8> {
    let mut p = serde_json::json!({
        "timestamp": MEASURED_T0_MS + 250 * i64::from(n),
        "value": {"type": kind, "value": value},
    });
    if let Some(u) = unit {
        p["unit"] = serde_json::json!(u);
    }
    if let Some(e) = epoch {
        p["epoch"] = serde_json::json!(e);
    }
    serde_json::to_vec(&p).expect("a Point")
}

/// A counter's count `k` steps into an epoch: never decreasing, its steps
/// uneven so its rate moves.
fn count(k: u32) -> u64 {
    40 * u64::from(k) + 10 * u64::from(k % 4)
}

/// `(key, payload and attachment at tick n, encoding)`, one row per
/// metered publisher.
type MeteredFeed = (
    &'static str,
    fn(u32) -> (Vec<u8>, Option<Vec<u8>>),
    &'static str,
);

/// The metered publishers (#819, TD): what `lab/meter` and `site-a/rf0`
/// put each tick, each conforming to its declaration.
const METERED_FEEDS: &[MeteredFeed] = &[
    (
        FRAMES,
        |n| {
            let (epoch, k) = if n < FRAMES_RESET_AT {
                ("00000000000000a1", n)
            } else {
                ("00000000000000a2", n - FRAMES_RESET_AT)
            };
            (
                metric_point(
                    n,
                    "counter",
                    serde_json::json!(count(k)),
                    Some("1"),
                    Some(epoch),
                ),
                None,
            )
        },
        "application/json",
    ),
    (
        BYTES,
        |n| {
            let v = if n < BYTES_DROP_AT {
                1500 * u64::from(n) + 300 * u64::from(n % 3)
            } else {
                9000 + 1500 * u64::from(n - BYTES_DROP_AT)
            };
            (
                v.to_string().into_bytes(),
                Some(br#""00000000000000b1""#.to_vec()),
            )
        },
        "application/json",
    ),
    (
        DROPS,
        |n| {
            let v = if n < 14 { n / 2 } else { (n - 14) / 3 };
            (v.to_string().into_bytes(), None)
        },
        "application/json",
    ),
    (
        LATENCY,
        |n| {
            let n = u64::from(n);
            let counts = [n, 2 * n, n, n / 4];
            let total: u64 = counts.iter().sum();
            let mean = 0.0105 + 0.0025 * (n as f64 * 0.45).sin();
            let value = serde_json::json!({
                "buckets": [0.005, 0.01, 0.025],
                "counts": counts,
                "count": total,
                "sum": (total as f64 * mean * 1e6).round() / 1e6,
            });
            (
                metric_point(
                    n as u32,
                    "histogram",
                    value,
                    Some("s"),
                    Some("00000000000000a1"),
                ),
                None,
            )
        },
        "application/json",
    ),
    (
        LEVEL,
        |n| {
            let v = -71.0 + 6.0 * (f64::from(n) * 0.4).sin();
            (format!("{v:.1}").into_bytes(), None)
        },
        "application/json",
    ),
    (
        TX_BYTES,
        |n| {
            let v = 4096 * u64::from(n) + 512 * u64::from(n % 5);
            (v.to_string().into_bytes(), None)
        },
        "application/json",
    ),
    (
        RSSI,
        |n| {
            let v = -67.5 + 3.0 * (f64::from(n) * 0.3).cos();
            (format!("{v:.1}").into_bytes(), None)
        },
        "application/json",
    ),
];

fn json_point(value: f64) -> Vec<u8> {
    format!(r#"{{"value":{value:.2},"unit":"%","ts":"2026-10-05T09:12:44Z"}}"#).into_bytes()
}

/// One synthesized payload of `iface`'s `token/template` resource at `tick`.
fn synth(
    set: &zenkey_fleet::ContractSet,
    iface: &str,
    token: &str,
    template: &str,
    tick: u32,
) -> Vec<u8> {
    let iface: zenkey_model::grammar::IfaceId = iface.parse().expect("an interface");
    let revision = set.of_iface(&iface).next().expect("the contract is held");
    let resource = revision
        .contract()
        .resources
        .iter()
        .find(|r| r.token.as_str() == token && r.template.as_str() == template)
        .expect("the resource is declared");
    zenkey_fleet::Synth::new(7)
        .sample(
            revision,
            resource,
            zenkey_fleet::Member::Type,
            u64::from(tick),
        )
        .expect("the contract's own type synthesizes")
        .bytes
}

/// `lab/modem`'s link frames (#981 K2): `linkframes.v1`'s `frames/link`,
/// one record a frame, the queue under a deadband of 4.
pub const FRAME_LINK: &str = "zk2/lab/modem/linkframes.v1/stream/frames/link";
/// `lab/modem`'s sampler frames: `frames/sample`, three records a frame,
/// every 10 s ±500 ms.
pub const FRAME_SAMPLE: &str = "zk2/lab/modem/linkframes.v1/stream/frames/sample";

/// A frame resource of `linkframes.v1`'s layout, read from its contract.
pub fn frame_layout(template: &str) -> zenkey_model::frame::Layout {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../zenkey/tests/contracts/frames/linkframes.v1.toml");
    let c = zenkey_model::contract::load_path(&path)
        .contract
        .expect("linkframes.v1 loads");
    let r = c
        .resources
        .iter()
        .find(|r| r.template.as_str() == template)
        .expect("the frame resource");
    zenkey_model::frame::Layout::of_resource(&c, r)
        .expect("a layout")
        .expect("a frame resource")
}

/// `lab/meterframe`'s link readings (#983 T2): `meterframe.v1`'s
/// `frames/link`, one record a frame, its four fields `telemetry.v2`
/// series, `dropped` a 32-bit counter mirroring `sdu/dropped_total`.
pub const METERFRAME_LINK: &str = "zk2/lab/meterframe/meterframe.v1/stream/frames/link";
/// `lab/meterframe`'s byte counter: `frames/bytes`, three scheduled
/// records a frame, every 1 s ±100 ms, `rx` a 24-bit counter.
pub const METERFRAME_BYTES: &str = "zk2/lab/meterframe/meterframe.v1/stream/frames/bytes";

/// A frame resource of `meterframe.v1`'s layout, read from its contract.
pub fn meterframe_layout(template: &str) -> zenkey_model::frame::Layout {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../spec/profiles/telemetry/conformance/contracts/meterframe.v1.toml");
    let c = zenkey_model::contract::load_path(&path)
        .contract
        .expect("meterframe.v1 loads");
    let r = c
        .resources
        .iter()
        .find(|r| r.template.as_str() == template)
        .expect("the frame resource");
    zenkey_model::frame::Layout::of_resource(&c, r)
        .expect("a layout")
        .expect("a frame resource")
}

/// What `lab/meterframe` puts at tick `n` ([`World::meterframed`]): on
/// `frames/link` one full record a minute, `dropped` up 3 a tick but at
/// tick 20, where it goes back by 10 (outside its 32-bit serial window: a
/// wrap or a decrease, no rate), the queue beyond its range every seventh
/// tick and the wait absent every fifth; on `frames/bytes` three records a
/// frame, each scheduled after record 0, `rx` up 300 a record across its
/// 24-bit wrap.
fn meterframe_feeds(n: u32) -> Vec<(&'static str, Vec<u8>)> {
    use serde_json::json;
    let mut out = Vec::new();
    let link = meterframe_layout("frames/link");
    let dropped = if n == 20 { 3 * n - 10 } else { 3 * n };
    let mut values = json!({"dropped": dropped, "duty_available": n % 2});
    values["queue_depth"] = if n % 7 == 3 {
        json!("out_of_range")
    } else {
        json!(10 + n % 5)
    };
    if n % 5 != 4 {
        values["duty_wait_ms"] = json!(format!("{}", 1500 + 100 * (n % 3)));
    }
    let v = json!({"time": {"s": 3600 + 60 * n, "ms": 0},
                   "records": [{"full": true, "values": values}]});
    out.push((METERFRAME_LINK, frame_envelope(&link, n, &v)));
    let bytes = meterframe_layout("frames/bytes");
    let rx = |i: u32| (16_776_000 + 300 * (3 * n + i)) % (1 << 24);
    let v = json!({"time": {"s": 7200 + 3 * n, "ms": 0}, "records": [
        {"full": true, "values": {"rx": rx(0)}},
        {"full": true, "at": "scheduled", "values": {"rx": rx(1)}},
        {"full": true, "at": "scheduled", "values": {"rx": rx(2)}}]});
    out.push((METERFRAME_BYTES, frame_envelope(&bytes, 3 * n, &v)));
    out
}

/// A frame in core §7.5's envelope (form 5, the layout's tag), `value` in
/// `spec/conformance/frame/bodies.json`'s spelling, record 0 at `seq` of
/// run `0001`.
pub fn frame_envelope(
    l: &zenkey_model::frame::Layout,
    seq: u32,
    value: &serde_json::Value,
) -> Vec<u8> {
    use zenkey_model::wire::{Run, Seq, Stamp};
    zenkey_model::frame::Frame::from_json(value, l, None)
        .expect("a frame")
        .envelope(
            l,
            Stamp {
                run: Run::U16(1),
                seq: Seq::new(seq).expect("a seq"),
            },
        )
        .expect("an envelope")
}

/// What `lab/modem` puts at tick `n` ([`World::framed`]): on `frames/link`
/// a keyframe every eighth tick, the wait absent, a delta of `dropped`
/// alone otherwise, and nothing at each tick 5 mod 8, a frame lost, so the
/// next one's omitted fields read `unknown`; on `frames/sample` three
/// records a tick, the second scheduled and the third measured late.
fn frame_feeds(n: u32) -> Vec<(&'static str, Vec<u8>)> {
    use serde_json::json;
    let mut out = Vec::new();
    let link = frame_layout("frames/link");
    let t = json!({"s": 3600 + 60 * n, "ms": 0});
    if n.is_multiple_of(8) {
        let v = json!({"time": t, "records": [{"full": true, "values": {
            "dropped": n, "queue_depth": 12, "duty_available": 1}}]});
        out.push((FRAME_LINK, frame_envelope(&link, n, &v)));
    } else if n % 8 != 5 {
        let v = json!({"time": t, "records": [{"full": false, "values": {"dropped": n}}]});
        out.push((FRAME_LINK, frame_envelope(&link, n, &v)));
    }
    let sample = frame_layout("frames/sample");
    let v = json!({"time": {"s": 7200 + 30 * n, "ms": 0}, "records": [
        {"full": true, "values": {"temperature": "21.5", "rssi": -85, "link_up": true, "mode": "rx"}},
        {"full": false, "at": "scheduled", "values": {"temperature": "22"}},
        {"full": false, "at": 20750, "values": {"rssi": -90}}]});
    out.push((FRAME_SAMPLE, frame_envelope(&sample, 3 * n, &v)));
    out
}

/// A packed record at tick `n` in core §7.5's envelope, CH carrying
/// `packed:Sensor`'s tag, as the runtime's writer seals it (#979 B2).
pub fn packed_envelope(n: u32, record: &[u8]) -> Vec<u8> {
    use zenkey_model::wire::{Envelope, Run, Seq, Stamp, Tag};
    Envelope {
        form: zenkey_model::wire::Form::Mutation,
        // `packed:Sensor`'s tag (spec/conformance/packed/vectors.json).
        tag: Tag::new(4).expect("a tag"),
        stamp: Stamp {
            run: Run::U16(1),
            seq: Seq::new(n).expect("a seq"),
        },
        record,
    }
    .write()
}

/// `lab/w2`, the owner of `freshness.v2`'s scenarios §8 (#1110's H3): it
/// implements [`W2_IFACES`] under a catalog that lists them at indices 0,
/// 1 and 2, and confirms them by owner heartbeats.
pub const W2: &str = "lab/w2";

/// `lab/w2`'s interfaces, in its catalog's order.
pub const W2_IFACES: [&str; 3] = ["beacon.v2", "dial.v1", "pulse.v1"];

/// `lab/w2`'s owner heartbeat keys, the `host` class's and the `link`
/// class's (`freshness.v2` §3).
pub const W2_HOST: &str = "zk2/lab/w2/freshness.v2/stream/heartbeats/host";
pub const W2_LINK: &str = "zk2/lab/w2/freshness.v2/stream/heartbeats/link";

/// The catalog `lab/w2` was given, and the window with it: `set`'s
/// revisions of [`W2_IFACES`] at indices 0, 1 and 2.
pub fn w2_catalog(set: &zenkey_fleet::ContractSet) -> zenkey_model::catalog::Catalog {
    let mut c = zenkey_model::catalog::Catalog::new(0).expect("a catalog");
    for name in W2_IFACES {
        let iface: zenkey_model::grammar::IfaceId = name.parse().expect("an interface");
        let rev = set.of_iface(&iface).next().expect("held");
        c.push(iface, rev.fingerprint().clone()).expect("an entry");
    }
    c
}

/// The deployment the lens sees (#614, FL6a), as a catalog built by hand
/// from tokens and descriptors with the real fingerprints of what
/// [`contracts`] loaded — the fleet's own skeleton tests' recipe — and the
/// presence projection seeded from the same read: `robot1/nav` serving
/// `nav.v2` and `host-a/tc` serving `tc.netif.v1`, each with one instance.
/// An address named again is the same instance implementing one interface
/// more; `named` is the address whose descriptor states a catalog, and its
/// id (core §3.3).
fn deployment(
    set: &zenkey_fleet::ContractSet,
    addresses: &[(&str, &str)],
    named: Option<(&str, zenkey_model::catalog::CatalogId)>,
) -> (
    Arc<zenkey_fleet::Catalog>,
    zenkey_fleet::LivePresence,
    Vec<zenkey_fleet::PresenceTransition>,
    zenkey_fleet::model::catalog::Observed,
) {
    use std::collections::BTreeMap;
    use zenkey_fleet::model::catalog::{DescriptorRead, Observed};
    use zenkey_model::descriptor::{Descriptor, InterfaceEntry};
    use zenkey_model::grammar::{Addr, IfaceId, InstanceId, alive_key, instance_key};

    let mut keys = Vec::new();
    let mut descriptors = BTreeMap::new();
    let mut instances: BTreeMap<&str, InstanceId> = BTreeMap::new();
    for (id, (address, iface)) in (1u64..).zip(addresses.iter().copied()) {
        let addr: Addr = address.parse().expect("an address");
        let iface: IfaceId = iface.parse().expect("an interface");
        let fingerprint = set
            .of_iface(&iface)
            .next()
            .expect("held")
            .fingerprint()
            .clone();
        let first = !instances.contains_key(address);
        let instance = instances
            .entry(address)
            .or_insert_with(|| InstanceId::from_u64(id))
            .clone();
        if first {
            keys.push(instance_key(&addr, &instance).expect("a key").to_string());
        }
        keys.push(
            alive_key(&addr, &iface, &instance, &fingerprint.hex().fp16())
                .expect("a key")
                .to_string(),
        );
        let entry = InterfaceEntry {
            iface: iface.to_string(),
            contract: fingerprint.to_string(),
            minor: Some(0),
            standby: false,
            token: true,
            unavailable: Vec::new(),
            cardinality: BTreeMap::new(),
        };
        match descriptors.get_mut(&(addr.clone(), instance.clone())) {
            Some(DescriptorRead::Served(d)) => d.interfaces.push(entry),
            _ => {
                descriptors.insert(
                    (addr, instance.clone()),
                    DescriptorRead::Served(Box::new(Descriptor {
                        format: "zk2-descriptor/0.1".into(),
                        service: address.into(),
                        instance: instance.to_string(),
                        run: None,
                        catalog: named.filter(|(a, _)| *a == address).map(|(_, id)| id.hex()),
                        interfaces: vec![entry],
                        capabilities: Vec::new(),
                        requires: Vec::new(),
                        profiles: Vec::new(),
                        meta: BTreeMap::new(),
                    })),
                );
            }
        }
    }
    let mut observed = Observed::from_keys("zk2/*/*/@zk/**", &keys, true);
    observed.descriptors = Some(descriptors);
    let catalog = Arc::new(zenkey_fleet::Catalog::new(&observed));
    let mut presence = zenkey_fleet::LivePresence::new(zenkey_fleet::PresenceScope::all());
    let seeded = presence.seed(&observed, std::time::SystemTime::now());
    (catalog, presence, seeded, observed)
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

impl World {
    pub fn new() -> World {
        World::build(contracts(), &World::ADDRESSES, false)
    }

    /// The world with `lab/meter` and `site-a/rf0` beside it (#819, TD):
    /// [`metered_contract_paths`] loaded, both addresses placed by presence,
    /// and their metric streams publishing each tick ([`METERED_FEEDS`]).
    pub fn metered() -> World {
        let contracts = Arc::new(zengui::services::contracts::load_all(
            &metered_contract_paths(),
        ));
        let mut addresses = World::ADDRESSES.to_vec();
        addresses.push((METER, "meter.v1"));
        addresses.push((MODEM, "modem.v3"));
        World::build(contracts, &addresses, true)
    }

    /// The world with `robot1/teleop` beside it (#908, MC): its timed
    /// `twist_cmd.v1` command stream placed by presence and publishing each
    /// tick ([`TWIST_CMD`]), from the walkthrough's contracts.
    pub fn timed() -> World {
        let mut addresses = World::ADDRESSES.to_vec();
        addresses.push(("robot1/teleop", "twist_cmd.v1"));
        let mut w = World::build(contracts(), &addresses, false);
        w.timed = true;
        w
    }

    /// The world with `lab/packed` beside it (#979 B2): its `packed:Sensor`
    /// stream placed by presence and publishing each tick, each record
    /// sealed in its envelope with its layout's tag ([`PACKED_SENSOR`]).
    pub fn packed() -> World {
        let contracts = Arc::new(zengui::services::contracts::load_all(
            &packed_contract_paths(),
        ));
        let mut addresses = World::ADDRESSES.to_vec();
        addresses.push(("lab/packed", "packed.v1"));
        let mut w = World::build(contracts, &addresses, false);
        w.packed = true;
        w
    }

    /// The world with `lab/modem` beside it (#981 K2): its two frame
    /// resources placed by presence and publishing each tick, as core §7.7
    /// frames hand-written in their envelopes ([`frame_envelope`]).
    pub fn framed() -> World {
        let contracts = Arc::new(zengui::services::contracts::load_all(
            &framed_contract_paths(),
        ));
        let mut addresses = World::ADDRESSES.to_vec();
        addresses.push(("lab/modem", "linkframes.v1"));
        let mut w = World::build(contracts, &addresses, false);
        w.framed = true;
        w
    }

    /// The world with `lab/meterframe` beside it (#983 T2): its
    /// `telemetry.v2` frame resources placed by presence and publishing
    /// each tick, hand-written frames in their envelopes
    /// ([`meterframe_feeds`]).
    pub fn meterframed() -> World {
        let contracts = Arc::new(zengui::services::contracts::load_all(
            &meterframe_contract_paths(),
        ));
        let mut addresses = World::ADDRESSES.to_vec();
        addresses.push(("lab/meterframe", "meterframe.v1"));
        let mut w = World::build(contracts, &addresses, false);
        w.meterframed = true;
        w
    }

    /// The world with `lab/w2` beside it (#1110's H3): `freshness.v2`'s
    /// scenarios §8's owner, implementing [`W2_IFACES`] and `freshness.v2`
    /// in one instance whose descriptor states its catalog, which the
    /// window was given too ([`w2_catalog`], loaded as `--catalog` loads
    /// one). It publishes nothing of its own each tick: the scene sends
    /// its members and its owner heartbeats ([`World::tick_samples`]).
    pub fn owner_heartbeats() -> World {
        static NTH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let paths = w2_contract_paths();
        let set = zengui::services::contracts::load_all(&paths).set;
        let catalog = w2_catalog(&set);
        // The catalog as a file, read as a reader reads one.
        let file = std::env::temp_dir().join(format!(
            "zengui-w2-catalog-{}-{}.json",
            std::process::id(),
            NTH.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::write(&file, catalog.to_jcs()).expect("the catalog's file");
        let contracts = Arc::new(zengui::services::contracts::load_with(
            &paths,
            std::slice::from_ref(&file),
        ));
        let _ = std::fs::remove_file(&file);
        assert_eq!(
            contracts
                .catalogs
                .held()
                .iter()
                .map(|c| c.id())
                .collect::<Vec<_>>(),
            [catalog.id()],
            "the catalog loads: {:?}",
            contracts.problems
        );
        let mut addresses = World::ADDRESSES.to_vec();
        addresses.extend(W2_IFACES.map(|i| (W2, i)));
        addresses.push((W2, zenkey_model::heartbeat::PROFILE));
        World::build_named(contracts, &addresses, false, Some((W2, catalog.id())))
    }

    fn build(
        contracts: Arc<zengui::services::contracts::LoadedContracts>,
        addresses: &[(&str, &str)],
        metered: bool,
    ) -> World {
        World::build_named(contracts, addresses, metered, None)
    }

    fn build_named(
        contracts: Arc<zengui::services::contracts::LoadedContracts>,
        addresses: &[(&str, &str)],
        metered: bool,
        named: Option<(&str, zenkey_model::catalog::CatalogId)>,
    ) -> World {
        let (catalog, presence, seeded, observed) = deployment(&contracts.set, addresses, named);
        let lens =
            zenkey_fleet::Lens::new("", Some(&catalog), &*contracts.set).offline(&contracts.set);
        let axes = FEEDS
            .iter()
            .chain(REFUSED_FEEDS)
            .map(|(key, ..)| *key)
            .chain(SYNTH_FEEDS.iter().map(|(key, ..)| *key))
            .chain(METERED_FEEDS.iter().map(|(key, ..)| *key))
            .chain(TIMED_FEEDS.iter().map(|(key, ..)| *key))
            .chain(PACKED_FEEDS.iter().map(|(key, ..)| *key))
            .chain([FRAME_LINK, FRAME_SAMPLE, METERFRAME_LINK, METERFRAME_BYTES])
            .map(|key| (key, Axes::declared(&lens, key)))
            .collect();
        World {
            stats: StatsTable::new(),
            // Far enough back that every rate has settled and every age
            // reads as a plausible live bus.
            t0: Instant::now()
                .checked_sub(Duration::from_secs(40))
                .unwrap_or_else(Instant::now),
            ticks: 0,
            contracts,
            catalog,
            presence: Arc::new(presence),
            seeded,
            observed,
            axes,
            metered,
            timed: false,
            sealed: None,
            scope: None,
            packed: false,
            framed: false,
            meterframed: false,
            last: Vec::new(),
        }
    }

    /// This world with `key`'s samples in their owner's zk2c envelope
    /// (#976 A4): run `0003`, seq 40 at the first tick and one more at
    /// each, under `zenoh/bytes`, the record the feed's payload.
    pub fn sealing(mut self, key: &'static str) -> World {
        self.sealed = Some(key);
        self
    }

    /// The world as a window across a constrained face sees it (#990 V7):
    /// its pump subscribed to `selectors` alone, so only the feeds they
    /// reach arrive, and presence is never sent.
    pub fn across(mut self, selectors: Vec<String>) -> World {
        self.scope = Some(selectors);
        self
    }

    /// The contracts this world was built from.
    pub fn contracts(&self) -> Arc<zengui::services::contracts::LoadedContracts> {
        Arc::clone(&self.contracts)
    }

    /// `addr`'s `health.v1`, as the engine judges a reading of this world
    /// (#614, FL9): presence and the descriptors as the world holds them,
    /// and both readings' GETs answered by nobody — no address here
    /// implements `health.v1`, so its verdict is "not asked", in the
    /// engine's own words.
    pub fn health(&self, addr: &str) -> Arc<zenkey_fleet::report::HealthReport> {
        let addr: zenkey_model::grammar::Addr = addr.parse().expect("an address");
        let target = zenkey_fleet::HealthTarget::One(addr);
        let got = zenkey_fleet::bus::health::HealthGet {
            v2: Default::default(),
            selector: target.state_selector(),
            read_at: std::time::SystemTime::now(),
            complete: true,
            services: Default::default(),
        };
        Arc::new(zenkey_fleet::judge_health(
            &zenkey_fleet::HealthObservation {
                revisions: Default::default(),
                tables: Default::default(),
                namespace: String::new(),
                target,
                spec: zenkey_fleet::HealthSpec {
                    contracts: Default::default(),
                    timeout: Duration::from_secs(2),
                    window: None,
                    grace: Duration::from_secs(1),
                    clocks_synced: false,
                    face: None,
                    catalogs: Default::default(),
                },
                presence: Some(Ok(self.observed.clone())),
                first: Ok(got.clone()),
                second: Ok(got),
                window: None,
                archived: None,
            },
        ))
    }

    /// The window as the link leaves it once the sessions are up (#614,
    /// FL6a): the contracts in hand, the presence link's first landing —
    /// the projection seeded, the lens's catalog beside it — and the pump
    /// running.
    pub fn connect(&self, app: &mut Zengui) {
        send(
            app,
            Message::Bus(BusMsg::ContractsLoaded(Arc::clone(&self.contracts))),
        );
        send(
            app,
            Message::Bus(BusMsg::Presence(0, self.presence_update())),
        );
        send(app, Message::Bus(BusMsg::Link(LinkState::Pumping)));
    }

    /// The presence link's landing for this world: what `connect` sends.
    pub fn presence_update(&self) -> Arc<zengui::presence_link::PresenceUpdate> {
        Arc::new(zengui::presence_link::PresenceUpdate {
            presence: Arc::clone(&self.presence),
            moved: self.seeded.clone(),
            catalog: Some(Arc::clone(&self.catalog)),
            generation: 1,
            seed: zenkey_fleet::SeedOutcome::Complete,
        })
    }

    /// A presence landing for this world with an archive beside it (#614,
    /// FL8a): `ground/archive` holding its instance token and an
    /// `archive.v1` interface token, so a last-known read has a provider to
    /// ask. The lens moves with it (generation 2).
    pub fn presence_update_with_archive(&self) -> Arc<zengui::presence_link::PresenceUpdate> {
        use zenkey_model::grammar::{Addr, InstanceId, Sha256Hex, ZkKey};
        let addr: Addr = "ground/archive".parse().expect("an address");
        let instance = InstanceId::from_u64(9);
        let fp = Sha256Hex::new(&"cd".repeat(32))
            .expect("a fingerprint")
            .fp16();
        let mut observed = self.observed.clone();
        observed.with_token(ZkKey::Instance {
            addr: addr.clone(),
            instance: instance.clone(),
        });
        observed.with_token(ZkKey::Alive {
            addr,
            iface: zengui::value::ARCHIVE.clone(),
            instance,
            fp,
        });
        let mut presence = zenkey_fleet::LivePresence::new(zenkey_fleet::PresenceScope::all());
        let moved = presence.seed(&observed, std::time::SystemTime::now());
        Arc::new(zengui::presence_link::PresenceUpdate {
            presence: Arc::new(presence),
            moved,
            catalog: Some(Arc::new(zenkey_fleet::Catalog::new(&observed))),
            generation: 2,
            seed: zenkey_fleet::SeedOutcome::Complete,
        })
    }

    /// The world's presence read with `lab/rf0` beside it (#768, CD): its
    /// instance token, its `config.v1` interface token, and a descriptor
    /// that lists `config.v1` — the gate the profile names (§2.1) — and
    /// `freshness.v1`, which the contract uses (core §3.3).
    pub fn observed_with_config(&self) -> zenkey_fleet::model::catalog::Observed {
        use std::collections::BTreeMap;
        use zenkey_fleet::model::catalog::DescriptorRead;
        use zenkey_model::descriptor::{Descriptor, InterfaceEntry};
        use zenkey_model::grammar::{Addr, InstanceId, Sha256Hex, ZkKey};
        let addr: Addr = RF0.parse().expect("an address");
        let instance: InstanceId = RF0_INSTANCE.parse().expect("an instance id");
        let fp = Sha256Hex::new(zenkey::config_v1::FINGERPRINT)
            .expect("a fingerprint")
            .fp16();
        let mut observed = self.observed.clone();
        observed.with_token(ZkKey::Instance {
            addr: addr.clone(),
            instance: instance.clone(),
        });
        observed.with_token(ZkKey::Alive {
            addr: addr.clone(),
            iface: zenkey::config_v1::iface(),
            instance: instance.clone(),
            fp,
        });
        let mut descriptors = observed.descriptors.clone().unwrap_or_default();
        descriptors.insert(
            (addr, instance),
            DescriptorRead::Served(Box::new(Descriptor {
                format: "zk2-descriptor/0.1".into(),
                service: RF0.into(),
                instance: RF0_INSTANCE.into(),
                run: None,
                catalog: None,
                interfaces: vec![InterfaceEntry {
                    iface: zenkey_model::config::IFACE.into(),
                    contract: format!("sha256:{}", zenkey::config_v1::FINGERPRINT),
                    minor: Some(0),
                    standby: false,
                    token: true,
                    unavailable: Vec::new(),
                    cardinality: BTreeMap::new(),
                }],
                capabilities: Vec::new(),
                requires: Vec::new(),
                profiles: vec!["freshness.v1".into()],
                meta: BTreeMap::new(),
            })),
        );
        observed.descriptors = Some(descriptors);
        observed
    }

    /// This world's presence with `lab/catalog` beside it (#841, RC): the
    /// incumbent holding `zs.catalog.v1`'s token, the standby holding its
    /// instance token alone, its descriptor marking the interface standby.
    pub fn observed_with_catalog(&self) -> zenkey_fleet::model::catalog::Observed {
        use std::collections::BTreeMap;
        use zenkey_fleet::model::catalog::DescriptorRead;
        use zenkey_model::descriptor::{Descriptor, InterfaceEntry};
        use zenkey_model::grammar::{Addr, InstanceId, ZkKey};
        let addr: Addr = CATALOG.parse().expect("an address");
        let rev = catalog_revision();
        let mut observed = self.observed.clone();
        let mut descriptors = observed.descriptors.clone().unwrap_or_default();
        for (id, serving) in [(CATALOG_SERVING, true), (CATALOG_STANDBY, false)] {
            let instance: InstanceId = id.parse().expect("an instance id");
            observed.with_token(ZkKey::Instance {
                addr: addr.clone(),
                instance: instance.clone(),
            });
            if serving {
                observed.with_token(ZkKey::Alive {
                    addr: addr.clone(),
                    iface: rev.iface().clone(),
                    instance: instance.clone(),
                    fp: rev.fingerprint().hex().fp16(),
                });
            }
            descriptors.insert(
                (addr.clone(), instance),
                DescriptorRead::Served(Box::new(Descriptor {
                    format: "zk2-descriptor/0.1".into(),
                    service: CATALOG.into(),
                    instance: id.into(),
                    run: None,
                    catalog: None,
                    interfaces: vec![InterfaceEntry {
                        iface: rev.iface().to_string(),
                        contract: rev.fingerprint().to_string(),
                        minor: Some(0),
                        standby: !serving,
                        token: true,
                        unavailable: Vec::new(),
                        cardinality: BTreeMap::new(),
                    }],
                    capabilities: Vec::new(),
                    requires: Vec::new(),
                    profiles: vec!["redundancy.v1".into(), "freshness.v1".into()],
                    meta: BTreeMap::from([
                        ("zid".to_owned(), serde_json::json!(format!("{id}0"))),
                        ("host".to_owned(), serde_json::json!("catalog-01")),
                    ]),
                })),
            );
        }
        observed.descriptors = Some(descriptors);
        observed
    }

    /// A presence landing for this world with `lab/catalog` beside it. The
    /// lens moves with it (generation 2).
    pub fn presence_update_with_catalog(&self) -> Arc<zengui::presence_link::PresenceUpdate> {
        let observed = self.observed_with_catalog();
        let mut presence = zenkey_fleet::LivePresence::new(zenkey_fleet::PresenceScope::all());
        let moved = presence.seed(&observed, std::time::SystemTime::now());
        Arc::new(zengui::presence_link::PresenceUpdate {
            presence: Arc::new(presence),
            moved,
            catalog: Some(Arc::new(zenkey_fleet::Catalog::new(&observed))),
            generation: 2,
            seed: zenkey_fleet::SeedOutcome::Complete,
        })
    }

    /// `lab/catalog`'s `redundancy.v1` reading, judged by the engine from
    /// two reads of [`World::observed_with_catalog`] a grace apart, the
    /// catalog's revision in hand: one incumbent, one standby.
    pub fn catalog_redundancy(&self) -> Arc<zenkey_fleet::report::RedundancyReport> {
        use zenkey_fleet::model::catalog::ContractState;
        let rev = catalog_revision();
        let read = self.observed_with_catalog();
        let mut contracts = std::collections::BTreeMap::new();
        contracts.insert(
            (rev.iface().clone(), rev.fingerprint().clone()),
            Ok(ContractState::Held(Arc::clone(&rev))),
        );
        let obs = zenkey_fleet::RedundancyObservation {
            cut_off: None,
            first: Some(Ok(read.clone())),
            second: Some(Ok(read)),
            apart: Duration::from_secs(2),
            contracts,
            asked: vec!["zk2/lab/catalog/@zk/**".into()],
        };
        let addr: zenkey_model::grammar::Addr = CATALOG.parse().expect("an address");
        Arc::new(zenkey_fleet::judge_redundancy(
            "",
            Some(&addr),
            &zenkey_fleet::RedundancySpec::new(Duration::from_secs(2)),
            &obs,
        ))
    }

    /// This world's presence with `lab/rudder-l` beside it (#909, BC): its
    /// instance token and its descriptor, requiring `cmd` of `steer.v1`,
    /// declared by `rudder.v1`, bound to [`RUDDER_BINDING`].
    pub fn observed_with_rudder(&self) -> zenkey_fleet::model::catalog::Observed {
        use std::collections::BTreeMap;
        use zenkey_fleet::model::catalog::DescriptorRead;
        use zenkey_model::descriptor::{Descriptor, InterfaceEntry, RequireEntry};
        use zenkey_model::grammar::{Addr, InstanceId, ZkKey};
        let addr: Addr = RUDDER.parse().expect("an address");
        let rudder = arbitration_revision("rudder.v1");
        let instance: InstanceId = RUDDER_INSTANCE.parse().expect("an instance id");
        let mut observed = self.observed.clone();
        let mut descriptors = observed.descriptors.clone().unwrap_or_default();
        observed.with_token(ZkKey::Instance {
            addr: addr.clone(),
            instance: instance.clone(),
        });
        observed.with_token(ZkKey::Alive {
            addr: addr.clone(),
            iface: rudder.iface().clone(),
            instance: instance.clone(),
            fp: rudder.fingerprint().hex().fp16(),
        });
        descriptors.insert(
            (addr, instance),
            DescriptorRead::Served(Box::new(Descriptor {
                format: "zk2-descriptor/0.1".into(),
                service: RUDDER.into(),
                instance: RUDDER_INSTANCE.into(),
                run: None,
                catalog: None,
                interfaces: vec![InterfaceEntry {
                    iface: rudder.iface().to_string(),
                    contract: rudder.fingerprint().to_string(),
                    minor: Some(0),
                    standby: false,
                    token: true,
                    unavailable: Vec::new(),
                    cardinality: BTreeMap::new(),
                }],
                capabilities: Vec::new(),
                requires: vec![RequireEntry {
                    role: "cmd".into(),
                    interface: "steer.v1".into(),
                    declared_by: Some("rudder.v1".into()),
                    bindings: RUDDER_BINDING.iter().map(|b| (*b).to_owned()).collect(),
                    params: BTreeMap::new(),
                    optional: false,
                }],
                profiles: vec!["arbitration.v1".into()],
                meta: BTreeMap::from([("zid".to_owned(), serde_json::json!("d10"))]),
            })),
        );
        observed.descriptors = Some(descriptors);
        observed
    }

    /// A presence landing for this world with `lab/rudder-l` beside it.
    /// The lens moves with it (generation 2).
    pub fn presence_update_with_rudder(&self) -> Arc<zengui::presence_link::PresenceUpdate> {
        let observed = self.observed_with_rudder();
        let mut presence = zenkey_fleet::LivePresence::new(zenkey_fleet::PresenceScope::all());
        let moved = presence.seed(&observed, std::time::SystemTime::now());
        Arc::new(zengui::presence_link::PresenceUpdate {
            presence: Arc::new(presence),
            moved,
            catalog: Some(Arc::new(zenkey_fleet::Catalog::new(&observed))),
            generation: 2,
            seed: zenkey_fleet::SeedOutcome::Complete,
        })
    }

    /// `lab/rudder-l`'s `arbitration.v1` reading, judged by the engine: its
    /// role read from [`World::observed_with_rudder`] over `rudder.v1` and
    /// `steer.v1` in hand, and the tool's own view over 600 ms, two
    /// deadlines of 300 ms, fed teleop's samples and then autopilot's (the
    /// wildcard ranking autopilot first): valid, autopilot selected, the
    /// binding's wildcard a warning.
    pub fn rudder_arbitration(&self) -> Arc<zenkey_fleet::report::ArbitrationReport> {
        use zenkey_fleet::model::arbitration::{Declaring, read_role, served, subjects};
        let rudder = arbitration_revision("rudder.v1");
        let steer = arbitration_revision("steer.v1");
        let observed = self.observed_with_rudder();
        let subject = subjects(served(&observed), None)
            .into_iter()
            .find(|s| s.consumer.as_ref().is_some_and(|c| c.to_string() == RUDDER))
            .expect("lab/rudder-l's role");
        let read = read_role(
            &subject,
            Declaring::Held(rudder.contract()),
            &[(steer.fingerprint().clone(), steer.contract())],
        );
        let declared = read.arbitrated.clone().expect("arbitrated");
        let binding = read.reading.binding.clone().expect("a binding");
        let t0 = Instant::now();
        let ms = |n: u64| t0 + Duration::from_millis(n);
        let mut book =
            zenkey_fleet::ViewBook::new(&declared, binding, subject.params.clone(), false, t0);
        for n in 0..12u64 {
            book.sample(
                ms(20 + n * 50),
                "zk2/lab/teleop/steer.v1/stream/cmd",
                false,
                None,
                None,
            );
            if n >= 2 {
                book.sample(
                    ms(45 + n * 50),
                    "zk2/lab/autopilot/steer.v1/stream/cmd",
                    false,
                    None,
                    None,
                );
            }
        }
        let listened = zenkey_fleet::ArbitrationListened {
            end: ms(600),
            watching: true,
            reads: 0,
            round_trips: 1,
            asked: vec![],
            notes: vec![],
        };
        let obs = zenkey_fleet::ArbitrationObservation {
            namespace: String::new(),
            target: Some(RUDDER.parse().expect("an address")),
            role: None,
            listen: Duration::from_millis(600),
            asked: vec!["zk2/lab/rudder-l/@zk/**".into()],
            roles: vec![zenkey_fleet::RoleObserved {
                subject,
                read,
                view: Some((book, listened)),
            }],
            skipped: vec![],
            unobservable: None,
        };
        Arc::new(zenkey_fleet::judge_arbitration(&obs))
    }

    /// A presence landing for this world with `lab/rf0` beside it, the
    /// `config.v1` owner (#768, CD). The lens moves with it (generation 2).
    pub fn presence_update_with_config(&self) -> Arc<zengui::presence_link::PresenceUpdate> {
        let observed = self.observed_with_config();
        let mut presence = zenkey_fleet::LivePresence::new(zenkey_fleet::PresenceScope::all());
        let moved = presence.seed(&observed, std::time::SystemTime::now());
        Arc::new(zengui::presence_link::PresenceUpdate {
            presence: Arc::new(presence),
            moved,
            catalog: Some(Arc::new(zenkey_fleet::Catalog::new(&observed))),
            generation: 2,
            seed: zenkey_fleet::SeedOutcome::Complete,
        })
    }

    /// `lab/rf0`'s view (§2.3), the profile's `rf` owner as the scenarios
    /// run it (`scenarios.md`'s conventions), at revision 3: `duty` hot,
    /// its fraction a runtime change a restart would not keep; `sim` hot,
    /// its `pin` sensitive — declared, sourced, never valued (§2.15);
    /// `queue` outside the allowlist; `radio` reach; `modulation` contract.
    /// The last change set `duty`; with `pending`, a reach change on
    /// `radio` is pending and applied, its deadline a minute after
    /// [`config_read_at`]. Its desired report: revision 4, converged.
    pub fn config_view(&self, pending: bool) -> zenkey_model::config::ConfigView {
        let mut v = serde_json::json!({
            "service": RF0, "instance": RF0_INSTANCE, "revision": 3, "confirm_floor_s": 10,
            "last_change": {"token": format!("{RF0_INSTANCE}-2"), "groups": ["duty"]},
            "desired": {"observed_revision": 4, "outcome": "converged"},
            "groups": [
                {"name": "duty", "class": "hot", "description": "the transmit duty cycle",
                 "writable": true,
                 "parameters": [{"name": "fraction_ppm", "kind": "integer", "min": 0,
                                 "max": 1_000_000, "unit": "ppm",
                                 "description": "the share of airtime", "value": 20_000,
                                 "source": "runtime", "startup": 10_000}]},
                {"name": "radio", "class": "reach", "description": "the radio channel",
                 "writable": true,
                 "parameters": [{"name": "frequency_hz", "kind": "integer",
                                 "min": 150_000_000, "max": 960_000_000, "unit": "Hz",
                                 "description": "the carrier frequency",
                                 "value": 868_100_000, "source": "file"}]},
                {"name": "sim", "class": "hot", "description": "the SIM", "writable": true,
                 "parameters": [{"name": "pin", "kind": "text",
                                 "description": "the SIM's PIN", "sensitive": true,
                                 "source": "file"}]},
                {"name": "queue", "class": "hot", "description": "the transmit queue",
                 "writable": false,
                 "parameters": [{"name": "tx_queue_len", "kind": "integer", "min": 0,
                                 "unit": "packets", "description": "the queue's length",
                                 "value": 100, "source": "default"}]},
                {"name": "modulation", "class": "contract",
                 "description": "what the transport was started against", "writable": true,
                 "parameters": [{"name": "spreading_factor", "kind": "integer", "min": 7,
                                 "max": 12, "description": "the LoRa spreading factor",
                                 "value": 9, "source": "file"}]}
            ]
        });
        if pending {
            v["revision"] = serde_json::json!(4);
            v["pending"] = serde_json::json!({
                "token": format!("{RF0_INSTANCE}-3"), "groups": ["radio"],
                "deadline": "2026-10-18T09:01:00.000Z", "applied": true
            });
            v["groups"][1]["parameters"][0]["value"] = serde_json::json!(869_525_000);
            v["groups"][1]["parameters"][0]["source"] = serde_json::json!("runtime");
            v["groups"][1]["parameters"][0]["startup"] = serde_json::json!(868_100_000);
        }
        serde_json::from_value(v).expect("a ConfigView")
    }

    /// The change events of `lab/rf0`'s first two changes (§2.17): a `sim`
    /// change whose pin edit is redacted, rolled back at its deadline, then
    /// `duty` applied without a window.
    pub fn config_events(&self) -> Vec<zenkey_model::config::ConfigChangeEvent> {
        serde_json::from_value(serde_json::json!([
            {"service": RF0, "instance": RF0_INSTANCE, "revision": 2,
             "token": format!("{RF0_INSTANCE}-1"), "outcome": "rolled-back",
             "edits": [{"group": "sim", "parameter": "pin", "redacted": true}],
             "actor": "ops"},
            {"service": RF0, "instance": RF0_INSTANCE, "revision": 3,
             "token": format!("{RF0_INSTANCE}-2"), "outcome": "applied",
             "edits": [{"group": "duty", "parameter": "fraction_ppm", "old": 10_000,
                        "new": 20_000}],
             "actor": "ops"}
        ]))
        .expect("change events")
    }

    /// A reading of `lab/rf0` as the engine judges it (#768, CD): presence
    /// and the descriptor as [`World::observed_with_config`] holds them, the
    /// GET answered with `view` and its status stamped four seconds before
    /// [`config_read_at`], the operator's word on the clocks (so a stamp's
    /// age is judged), and `events` replayed for the change `token` names.
    pub fn config_report(
        &self,
        view: &zenkey_model::config::ConfigView,
        events: Vec<zenkey_model::config::ConfigChangeEvent>,
        token: Option<&str>,
    ) -> Arc<zenkey_fleet::report::ConfigReport> {
        use zenkey_fleet::bus::config::{ConfigReplay, ServiceDocs};
        use zenkey_fleet::bus::health::{Replied, Stamped};
        use zenkey_model::config::ConfigStatus;
        let addr: zenkey_model::grammar::Addr = RF0.parse().expect("an address");
        let stamp = Some(Stamped {
            time: config_read_at() - Duration::from_secs(4),
            clock: "a1b2c3d4e5f60718".into(),
        });
        let docs = ServiceDocs {
            view: Some(Replied {
                value: Some(Ok(view.clone())),
                stamp: stamp.clone(),
            }),
            status: Some(Replied {
                value: Some(Ok(ConfigStatus::of(view))),
                stamp,
            }),
            record: None,
        };
        let target = zenkey_fleet::ConfigTarget::One(addr.clone());
        let mut spec = zenkey_fleet::ConfigSpec::new(Duration::from_secs(5));
        spec.clocks_synced = true;
        spec.token = token.map(str::to_owned);
        spec.instance = token.map(|_| RF0_INSTANCE.to_owned());
        let replay = token.map(|_| {
            Ok(ConfigReplay {
                selector: format!("zk2/{RF0}/config.v1/events/change/*"),
                events,
                undecodable: 0,
            })
        });
        Arc::new(zenkey_fleet::judge_config(
            &zenkey_fleet::ConfigObservation {
                namespace: String::new(),
                address: addr.clone(),
                spec,
                presence: Some(Ok(self.observed_with_config())),
                get: Ok(zenkey_fleet::ConfigGet {
                    selector: target.state_selector(false),
                    read_at: config_read_at(),
                    complete: true,
                    services: [(addr, docs)].into(),
                }),
                window: None,
                replay,
                v2: None,
            },
        ))
    }

    /// `lab/rf0` as a `config.v2` owner (#985 G3) on the spec's `rfcfg.v1`
    /// (`spec/profiles/config/conformance/contracts/`), read through it: the
    /// record of `records.json`'s idle case with a last change on `duty`
    /// (its fraction differing from its startup value) and, with
    /// `pending`, a reach change on `radio` armed under a two-minute
    /// window, applied at once, its deadline a minute after
    /// [`config_read_at`]. Its interface lands beside the report, as the
    /// tool's sweep lands it.
    pub fn config_report_v2(
        &self,
        pending: bool,
    ) -> (
        Arc<zenkey_fleet::report::ConfigReport>,
        zenkey_fleet::model::config::V2Target,
    ) {
        use zenkey_fleet::bus::config::ServiceDocs;
        use zenkey_fleet::bus::health::{Replied, Stamped};
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../spec/profiles/config/conformance/contracts/rfcfg.v1.toml");
        let l = zenkey_model::contract::load_path(&path);
        let contract = l
            .contract
            .unwrap_or_else(|| panic!("rfcfg.v1:\n{}", l.report));
        let fingerprint = zenkey_model::canonical::Fingerprint::of(&contract);
        let target = zenkey_fleet::model::config::V2Target::of(
            Arc::new(contract),
            fingerprint,
            zenkey_fleet::DeploymentEpoch::Stated(0),
        )
        .expect("rfcfg.v1 reads");
        let read_ms = zenkey_model::config::Time::parse("2026-10-18T09:00:00.000Z")
            .expect("an instant")
            .millis();
        let mut state = serde_json::json!({
            "instance": 4660, "revision": 1, "floor_s": 10, "would_be": false,
            "pending": null, "last": {"token": 305438721u64, "groups": ["duty"]}, "desired": null,
            "groups": {
                "duty": {"writable": true, "params": {
                    "fraction_ppm": {"source": "runtime", "differs": true, "value": 20000},
                    "period_s": {"source": "default", "differs": false, "value": 3600},
                    "enforce": {"source": "default", "differs": false, "value": true}}},
                "radio": {"writable": true, "params": {
                    "frequency_hz": {"source": "file", "differs": false, "value": 868100000}}},
                "link": {"writable": true, "params": {
                    "net_id": {"source": "default", "differs": false, "value": 1}}},
                "sim": {"writable": true, "params": {
                    "pin": {"source": "file"},
                    "attempts": {"source": "default", "differs": false, "value": 3}}},
                "queue": {"writable": false, "params": {
                    "tx_queue_len": {"source": "default", "differs": false, "value": 100}}},
                "modulation": {"params": {
                    "spreading_factor": {"source": "file", "differs": false, "value": 9}}}
            }
        });
        if pending {
            state["revision"] = serde_json::json!(2);
            state["pending"] = serde_json::json!({
                "token": 305438722u64, "groups": ["radio"], "apply_at": null,
                "deadline": read_ms + 60_000, "applied": true
            });
            state["groups"]["radio"]["params"]["frequency_hz"] =
                serde_json::json!({"source": "runtime", "differs": true, "value": 869525000});
        }
        let state: zenkey_model::config::v2::State =
            serde_json::from_value(state).expect("a record");
        let size = target
            .revision
            .interface
            .write_record(&state, 0)
            .expect("the record writes")
            .bytes
            .len()
            + 6;
        let addr: zenkey_model::grammar::Addr = RF0.parse().expect("an address");
        let docs = ServiceDocs {
            record: Some(Replied {
                value: Some(Ok(zenkey_fleet::model::config::RecordGot {
                    state,
                    inband: Some(zenkey_model::wire::Stamp {
                        run: zenkey_model::wire::Run::U16(0x1234),
                        seq: zenkey_model::wire::Seq::new(41).expect("a seq"),
                    }),
                    size,
                })),
                stamp: Some(Stamped {
                    time: config_read_at() - Duration::from_secs(4),
                    clock: "a1b2c3d4e5f60718".into(),
                }),
            }),
            ..ServiceDocs::default()
        };
        let mut spec = zenkey_fleet::ConfigSpec::new(Duration::from_secs(5));
        spec.clocks_synced = true;
        let report = zenkey_fleet::judge_config(&zenkey_fleet::ConfigObservation {
            namespace: String::new(),
            address: addr.clone(),
            spec,
            presence: Some(Ok(self.observed_with_config())),
            get: Ok(zenkey_fleet::ConfigGet {
                selector: target.revision.record_key(&addr),
                read_at: config_read_at(),
                complete: true,
                services: [(addr, docs)].into(),
            }),
            window: None,
            replay: None,
            v2: Some(Ok(target.clone())),
        });
        (Arc::new(report), target)
    }

    /// Every publisher's payload at tick `n`.
    fn payloads(&self, n: u32) -> Vec<Published> {
        let mut out: Vec<Published> = FEEDS
            .iter()
            .map(|(key, payload, encoding)| (*key, payload(n), *encoding, None))
            .collect();
        for (key, iface, token, template, encoding) in SYNTH_FEEDS {
            let bytes = synth(&self.contracts.set, iface, token, template, n);
            out.push((key, bytes, encoding, None));
        }
        if self.metered {
            for (key, payload, encoding) in METERED_FEEDS {
                let (bytes, attachment) = payload(n);
                out.push((key, bytes, encoding, attachment));
            }
        }
        if self.timed {
            for (key, iface, token, template, encoding) in TIMED_FEEDS {
                let bytes = synth(&self.contracts.set, iface, token, template, n);
                out.push((key, bytes, encoding, None));
            }
        }
        if self.packed {
            for (key, iface, token, template, encoding) in PACKED_FEEDS {
                let record = synth(&self.contracts.set, iface, token, template, n);
                out.push((key, packed_envelope(n, &record), encoding, None));
            }
        }
        if self.framed {
            for (key, bytes) in frame_feeds(n) {
                out.push((key, bytes, "zenoh/bytes", None));
            }
        }
        if self.meterframed {
            for (key, bytes) in meterframe_feeds(n) {
                out.push((key, bytes, "zenoh/bytes", None));
            }
        }
        out.extend(
            REFUSED_FEEDS
                .iter()
                .map(|(key, payload, encoding)| (*key, payload(n), *encoding, None)),
        );
        out
    }

    /// The lens the window resolves with once connected — the same inputs,
    /// session-free — for the checks a scene answers itself.
    pub fn check(&self, key: &str, bytes: &[u8], encoding: &str) -> zenkey_fleet::Checked {
        self.check_attached(key, bytes, encoding, None)
    }

    /// [`World::check`] with the sample's attachment (#819, TD): a bare
    /// counter's in-band epoch is read there (`telemetry.v1` §2.4).
    pub fn check_attached(
        &self,
        key: &str,
        bytes: &[u8],
        encoding: &str,
        attachment: Option<&[u8]>,
    ) -> zenkey_fleet::Checked {
        zenkey_fleet::Lens::new("", Some(&self.catalog), &*self.contracts.set)
            .offline(&self.contracts.set)
            .check_sample(
                key,
                zenkey_fleet::Member::Type,
                (!encoding.is_empty()).then_some(encoding),
                bytes,
                attachment,
            )
    }

    /// What the last tick published: `(key, bytes, encoding, attachment)`.
    pub fn published(&self) -> impl Iterator<Item = (&str, &[u8], &str, Option<&[u8]>)> {
        self.last
            .iter()
            .map(|(k, b, e, a)| (*k, b.as_slice(), *e, a.as_deref()))
    }

    /// The metered publishers' keys (#819, TD).
    pub fn metered_keys() -> impl Iterator<Item = &'static str> {
        METERED_FEEDS.iter().map(|(key, ..)| *key)
    }

    /// The contracts this world loaded, as `ContractsLoaded` hands them.
    pub fn loaded(&self) -> Arc<zengui::services::contracts::LoadedContracts> {
        Arc::clone(&self.contracts)
    }

    /// A key's identity through the lens the window resolves with once
    /// connected (#614, FL7) — what its identity cache holds for the key.
    pub fn resolve(&self, key: &str) -> zenkey_fleet::Resolution {
        zenkey_fleet::Lens::new("", Some(&self.catalog), &*self.contracts.set)
            .offline(&self.contracts.set)
            .resolve(key)
    }

    /// `keys`' identities through this world's lens over `namespace`, held
    /// as the window's identity cache holds them (#614, FL7). The catalog is
    /// namespace-relative, so the same deployment reads under any namespace.
    pub fn identities(&self, namespace: &str, keys: &[&str]) -> zenkey_fleet::IdentityCache {
        let lens = zenkey_fleet::Lens::new(namespace, Some(&self.catalog), &*self.contracts.set)
            .offline(&self.contracts.set);
        let mut cache = zenkey_fleet::IdentityCache::default();
        for key in keys {
            cache.ensure(&lens, key);
        }
        cache
    }

    /// A state read of `key` as the window's task lands it (#614, FL8a):
    /// the S4 report the fleet hands back — its row rendered through the
    /// world's contract, stamped in band (run 0003, seq 12), and with a
    /// Zenoh timestamp only on a resource core §4.3's table lists — or an
    /// archive's last-known one, checked and attributed through the world's
    /// lens. `body: None` is silence.
    pub fn state_read(
        &self,
        key: &str,
        body: Option<&[u8]>,
        archive: Option<&str>,
    ) -> zengui::value::StateAnswer {
        self.state_read_on(key, body, "", archive)
    }

    /// [`World::state_read`], the body read on `encoding`: an envelope's
    /// bytes on `zenoh/bytes`, so a packed record is decoded by its tag
    /// (#979 B2), as the fleet renders a row the runtime read with its tag.
    pub fn state_read_on(
        &self,
        key: &str,
        body: Option<&[u8]>,
        encoding: &str,
        archive: Option<&str>,
    ) -> zengui::value::StateAnswer {
        use zenkey_fleet::report::{StateReading, StateReport, StateRow, StateValue};
        let resolution = self.resolve(key);
        let resolved = resolution.resolved.as_ref().expect("a state key resolves");
        let table = zenkey_fleet::model::inband::on_the_table(
            resolved.revision.contract(),
            resolved.resource(),
        );
        // A `freshness.v2` collection's member (`tc.netif.v1`'s interfaces
        // since #978's F5): its reply carries its last confirmation as its
        // Zenoh timestamp, as the fleet reads it (`bus::consume`).
        let confirmed = zenkey_model::freshness::uses_v2(resolved.revision.contract())
            && matches!(
                zenkey_model::freshness::horizon_of(resolved.resource()),
                zenkey_model::freshness::Horizon::Within(_)
            );
        let stamp = || zenkey_fleet::report::Stamp {
            time: "2026-10-05T09:12:44.250000000Z".into(),
            clock: "a1b2c3d4e5f60718".into(),
        };
        let rows = body
            .map(|body| StateRow {
                key: key.to_string(),
                value: StateValue::Value {
                    payload: Box::new(self.check(key, body, encoding).rendering),
                },
                bytes: Some(body.to_vec().into()),
                inband: Some(zenkey_fleet::report::InbandStamp {
                    run: "0003".into(),
                    seq: 12,
                }),
                timestamp: (table || confirmed).then(stamp),
                last_confirmation: confirmed.then(stamp),
                confirmed: archive.map(|_| true),
                identity: None,
            })
            .into_iter()
            .collect();
        let report = StateReport {
            snapshots: Vec::new(),
            reading: match archive {
                Some(_) => StateReading::LastKnown,
                None => StateReading::Current,
            },
            address: resolved.address.to_string(),
            iface: resolved.iface.to_string(),
            fingerprint: resolved.revision.fingerprint().to_string(),
            resource: resolved.resource_name(),
            values: resolved.values.clone(),
            selectors: vec![key.to_string()],
            archive: archive.map(str::to_string),
            timeout_s: 5.0,
            rows,
        };
        let lens = zenkey_fleet::Lens::new("", Some(&self.catalog), &*self.contracts.set)
            .offline(&self.contracts.set);
        let owner = resolved.address.to_string();
        zengui::value::StateAnswer::new(report, &resolution, |clock| {
            lens.provenance(Some(&owner), clock)
        })
    }

    /// The presence read the lens resolves addresses through.
    pub fn catalog(&self) -> Arc<zenkey_fleet::Catalog> {
        Arc::clone(&self.catalog)
    }

    /// The presence projection, seeded when the world was built.
    pub fn presence(&self) -> Arc<zenkey_fleet::LivePresence> {
        Arc::clone(&self.presence)
    }

    /// A contract store seeded with the world's contracts, as the window's
    /// is once they load (§8.5).
    pub fn store(&self) -> zenkey_fleet::BundleStore {
        let store = zenkey_fleet::BundleStore::new(Duration::from_secs(1));
        store.seed(&self.contracts.set);
        store
    }

    /// The declared keyspace the window builds once connected (#614, FL6b):
    /// zk2's contract skeleton over the same lens [`World::check`] resolves
    /// with, and no admin space — what `Deployment::refresh_skeleton` makes
    /// of this world.
    pub fn skeleton(&self) -> zenkey_fleet::Skeleton {
        let lens = zenkey_fleet::Lens::new("", Some(&self.catalog), &*self.contracts.set)
            .offline(&self.contracts.set);
        zenkey_fleet::Skeleton::build(&lens, None)
    }

    /// The addresses this world's catalog places, with the interface each
    /// provides: `robot1/nav` serving `nav.v2`, `host-a/tc` `tc.netif.v1`.
    pub const ADDRESSES: [(&'static str, &'static str); 2] =
        [("robot1/nav", "nav.v2"), ("host-a/tc", "tc.netif.v1")];

    /// What the bounded validation batch would have answered (#164) for
    /// every publisher's newest payload, through the lens: the four poles,
    /// each on the key that earns it.
    pub fn verdicts(&self, app: &mut Zengui) {
        let batch = self
            .last
            .iter()
            .map(|(key, bytes, encoding, attachment)| {
                (
                    key.to_string(),
                    self.check_attached(key, bytes, encoding, attachment.as_deref())
                        .conformance,
                )
            })
            .collect();
        send(app, Message::Bus(BusMsg::VerdictsChecked(batch)));
    }

    /// One 250 ms monitor tick: every feed publishes once, on its axes, and
    /// the tick carries the snapshot, the samples and the counters a real
    /// one would.
    pub fn tick(&mut self, app: &mut Zengui) {
        self.tick_inner(app, None, None);
    }

    /// One tick in which `key` publishes `bytes` in place of its feed's
    /// payload (#819, TD): a scene's one odd sample — a Point whose tag
    /// disagrees with its declaration — as the newest the key holds.
    pub fn tick_with(&mut self, app: &mut Zengui, key: &'static str, bytes: Vec<u8>) {
        self.tick_inner(app, None, Some((key, bytes)));
    }

    /// One tick in which, after every feed, a stranger puts `key`'s payload
    /// again, raw, on zenoh's default axes (#614, FL12): the second writer
    /// on an owned key that the spray sends and no owner writing through
    /// the runtime would. The key's newest sample is the stranger's, so its
    /// Inspector compares the declared QoS against axes the owner did not
    /// choose.
    pub fn tick_with_stranger(&mut self, app: &mut Zengui, key: &'static str) {
        self.tick_inner(app, Some(key), None);
    }

    fn tick_inner(
        &mut self,
        app: &mut Zengui,
        stranger: Option<&'static str>,
        swap: Option<(&'static str, Vec<u8>)>,
    ) {
        let n = self.ticks;
        let at = self.t0 + Duration::from_millis(250) * (n + 1);
        let mut samples = Vec::new();
        let mut payloads = self.payloads(n);
        if let Some((key, bytes)) = swap {
            let row = payloads
                .iter_mut()
                .find(|p| p.0 == key)
                .unwrap_or_else(|| panic!("{key} is no publisher of this world"));
            row.1 = bytes;
        }
        if let Some(key) = self.sealed {
            use zenkey_model::wire::{Envelope, Run, Seq, Stamp, Tag};
            let row = payloads
                .iter_mut()
                .find(|p| p.0 == key)
                .unwrap_or_else(|| panic!("{key} is no publisher of this world"));
            row.1 = Envelope {
                form: zenkey_model::wire::Form::Mutation,
                tag: Tag::NONE,
                stamp: Stamp {
                    run: Run::U16(3),
                    seq: Seq::new(40 + n).expect("a seq"),
                },
                record: &row.1,
            }
            .write();
            row.2 = "zenoh/bytes";
        }
        if let Some(scope) = &self.scope {
            let reached = |key: &str| {
                let k = zenoh::key_expr::KeyExpr::new(key).expect("a key");
                scope.iter().any(|s| {
                    zenoh::key_expr::KeyExpr::new(s.as_str()).is_ok_and(|s| s.intersects(&k))
                })
            };
            payloads.retain(|p| reached(p.0));
        }
        let feeds = payloads.len();
        let mut stray = None;
        for (key, body, encoding, attachment) in &payloads {
            self.stats.record(key, body.len(), None, at, None, None);
            let axes = self.axes.get(key).copied().unwrap_or(Axes::DEFAULT);
            samples.push(sample_attached(
                key,
                body,
                encoding,
                at,
                axes,
                attachment.as_deref(),
            ));
            if stranger == Some(*key) {
                stray = Some(sample(key, body, encoding, at));
            }
        }
        self.last = payloads;
        if let Some(key) = stranger {
            let stray = stray.unwrap_or_else(|| panic!("{key} is no publisher of this world"));
            self.stats
                .record(key, stray.payload.len(), None, at, None, None);
            samples.push(stray);
        }
        // Every 12th tick the health leaf retires and comes back (core
        // §4.2): the tree, the echo and the history all have a tombstone to
        // draw.
        if n % 12 == 11 {
            samples.push(tombstone(HEALTH, at));
        }
        let totals = WatchedTotals {
            samples: u64::from(n + 1) * feeds as u64,
            bytes: u64::from(n + 1) * 420,
            rate_hz: feeds as f64 * 4.0,
        };
        let tick = BusTick {
            tree: Arc::new(KeyTreeSnapshot::build(&self.stats)),
            samples,
            lagged: 0,
            coalesced: 0,
            keys: feeds,
            keys_evicted: 0,
            keys_unwatched: 0,
            watched: Arc::from(self.scope.clone().unwrap_or_else(|| vec!["**".to_string()])),
            seeded: Vec::new(),
            merge_evicted: 0,
            totals,
        };
        self.ticks += 1;
        send(app, Message::Bus(BusMsg::Tick(Arc::new(tick))));
    }

    /// One tick carrying `samples` alone, each `(key, payload, encoding)`
    /// at the tick's instant, beside no feed of the world's: what a scene
    /// that hand-writes a heartbeat and its members sends (#990 V6).
    pub fn tick_samples(&mut self, app: &mut Zengui, samples: &[(&str, Vec<u8>, &str)]) {
        let n = self.ticks;
        let at = self.t0 + Duration::from_millis(250) * (n + 1);
        let views: Vec<Arc<SampleView>> = samples
            .iter()
            .map(|(key, body, encoding)| {
                self.stats.record(key, body.len(), None, at, None, None);
                sample(key, body, encoding, at)
            })
            .collect();
        let tick = BusTick {
            tree: Arc::new(KeyTreeSnapshot::build(&self.stats)),
            samples: views,
            lagged: 0,
            coalesced: 0,
            keys: samples.len(),
            keys_evicted: 0,
            keys_unwatched: 0,
            watched: Arc::from(vec!["**".to_string()]),
            seeded: Vec::new(),
            merge_evicted: 0,
            totals: WatchedTotals {
                samples: samples.len() as u64,
                bytes: samples.iter().map(|s| s.1.len() as u64).sum(),
                rate_hz: 4.0,
            },
        };
        self.ticks += 1;
        send(app, Message::Bus(BusMsg::Tick(Arc::new(tick))));
    }

    pub fn ticks(&mut self, app: &mut Zengui, n: u32) {
        for _ in 0..n {
            self.tick(app);
        }
    }
}
