//! zk2's `check conform` (#703), the reads: one service, read through a
//! session in the deployment's namespace as its consumers and callers read
//! it, against the contract revision its descriptor claims.
//!
//! What is read, in order:
//! 1. presence and every instance's descriptor (§8.1, §3.3), and from the
//!    descriptors the revision claimed and the resources exposed;
//! 2. the claimed bundle, from its holders through a store of its own, so a
//!    holder is asked even when `--contracts` holds the revision (§8.4);
//! 3. over one window, at once: a subscription on every exposed stream,
//!    state and event resource through the runtime's consumer (R1, R6); a
//!    state GET on every exposed state resource (S4's GET, which S2 says
//!    the owner answers); a call of every exposed operation the run may
//!    call — an `idempotent` one, or every one under `call_all` — with a
//!    request synthesized from the bundle; and, for a templated operation
//!    that forbids fan-out, a call over its template's wildcard (O2), whose
//!    refusal must come before any handler runs;
//! 4. at the window's end, for `freshness.v1` (#720): each member's last
//!    delivery on this host's monotonic clock, each stamping clock's offset
//!    at receipt, and this host's wall clock, which the GET replies' stamps
//!    are aged against;
//! 5. for the population budget (core §2.7, 0.24; #735): each delivery's
//!    instant on this host's monotonic clock and its stamp, per key, which
//!    a stream's and an event's members and an event's rate are counted
//!    from; whether each state GET ran to its final reply, a complete
//!    reading of a state population; and, when a templated stream or any
//!    event is exposed, whether the owner held its instance token from
//!    before the window until a lease after its end — a liveliness
//!    subscriber on its instance tokens, then a read of them, before the
//!    window opens, kept for the longer of the lease and
//!    `wait_before_close`, and the reply timeout, after it (0.25; observer
//!    §5.2) — which a window needs to be a complete reading of a stream's
//!    or an event's, and a rate window to be clean; and, over the same
//!    span, what this run saw of its own receive path (0.27, #753): a
//!    ticker's worst gap and its session's transports closed
//!    ([`crate::bus::stall`]), without which no window is lossless.
//!
//! **What the subscriptions see of a loss** (0.25, #740). Each one is the
//! runtime's consumer, a plain zenoh subscriber: it counts what this tool
//! fell behind on ([`Heard::lagged`]) and what passed the arrival cap, and
//! it detects no misses ([`Heard::misses_detected`] is `None`), even where
//! a resource declares miss detection. What a router dropped when it gave
//! up on this run is not in any of them: [`crate::bus::stall`] watches for
//! that. Whether a window lost no delivery is the judge's, by
//! `zenkey_model::budget::lossless`.
//!
//! Nothing is judged here: [`crate::judge::conform`] decides every case
//! from the [`ConformObservation`] this returns.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use zenkey_model::authoring::Kind;
use zenkey_model::canonical::Fingerprint;
use zenkey_model::contract::{Body, Fanout, Resource};
use zenkey_model::freshness::{ClockMeasure, Observation};
use zenkey_model::grammar::{Addr, GRAMMAR, IfaceId};
use zenkey_model::template::{Bindings, Segment};
use zenoh::Session;
use zenoh::query::{ConsolidationMode, QueryTarget};

use crate::bus::contracts::BundleStore;
use crate::bus::presence::Scope;
use crate::judge::doctor::DoctorBus;
use crate::model::catalog::{ContractSet, ContractState, Observed, Revision};
use crate::model::render::Member;
use crate::model::target::Target;
use crate::report::{CaseId, OperationReport, StateReport, WatchSample};

/// How many samples a resource's subscription keeps for the judge; past
/// it they are counted, and the cases say what they judged.
pub const SAMPLE_CAP: usize = 256;

/// How many deliveries' instants a resource's subscription keeps for the
/// budget (§2.7); past it, [`Heard::arrivals_capped`] says so, and a count
/// from what was kept is a lower bound still.
pub const ARRIVAL_CAP: usize = 65_536;

/// One delivery, as the budget counts it (§2.7): when it arrived, on this
/// host's monotonic clock from the subscription's declaration, and the
/// stamp it carried.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arrival {
    pub at: Duration,
    pub stamp: Option<crate::report::Stamp>,
}

/// What a `check conform` run waits for and may do.
#[derive(Debug, Clone, Copy)]
pub struct ConformSpec {
    /// Each read's timeout: presence, a descriptor, a retrieval, a GET, a
    /// call.
    pub timeout: Duration,
    /// How long the data resources are listened to: the window opens once
    /// every subscription stands, so each one listens for at least this.
    pub window: Duration,
    /// Call every exposed operation, not only the `idempotent` ones: each
    /// call is a write (`--i-know`).
    pub call_all: bool,
    /// The seed requests are synthesized with.
    pub seed: u64,
    /// Trust every admin-space answer on the operator's word (§4.2), as
    /// the doctor's `trust_admin`.
    pub trust_admin: bool,
    /// The operator's word that this tool's grants let it call the service,
    /// or that the deployment runs no access control (§5.1, 0.17). No tool
    /// can observe its grants (§11.3): without this, a present owner's
    /// silence is unobservable, never the O3 finding (O5).
    pub calls_granted: bool,
    /// The operator's word that this tool's clock and the owners' agree
    /// within the HLC delta (`freshness.v1` §2.6, ground 1). Without it, a
    /// GET reply's stamp is aged only against a clock this run measured on
    /// a live put of the same clock, and is unobservable otherwise.
    pub clocks_synced: bool,
    /// The routers' lease, keep-alives and `wait_before_close`.
    ///
    /// - **The lease:** a path gone silent withdraws the owner's token only
    ///   when it runs out, so a window's owner is watched for it, or
    ///   `wait_before_close` when that is longer, and `timeout` more, after
    ///   the window ([`ConformSpec::presence_tail`], observer §5.2).
    /// - **`wait_before_close`:** how long a router waits on this run's
    ///   full queue before it closes the transport. With the lease less
    ///   one of the routers' keep-alive intervals, it is the longest this
    ///   run may stall and still read a window lossless (core §2.7, 0.27;
    ///   [`ConformSpec::stall_bound`]).
    ///
    /// The deployment's word, never this run's session configuration,
    /// which states only its own pushes': a face policy's `[transport]`,
    /// its binding's defaults (zm-1.10.2-r1's `wait_before_close` is 10 s),
    /// or zenoh 1.10.1's, `zenkey_model::budget::Routers::default`
    /// (#1011).
    pub routers: zenkey_model::budget::Routers,
    /// The cases `--skip` names. A skipped case sends nothing: an
    /// operation is called only when `operation` is asked, its fan-out
    /// probed only when `fanout-refused` is, and a standby probed only when
    /// `redundancy-standby` is (text 0.4 of `redundancy.v1`, F-222). The
    /// rows themselves are marked by [`crate::report::ConformReport::skip`].
    pub skip: Skipped,
    /// The deployment's word that the owner is on a first hop (core §8.1):
    /// a face policy lists it on a device face (`link.v2` §2.5), which is
    /// how a tool knows (observer §3.11). Such an owner holds no bundle
    /// (core §8.2 step 3, §8.4), so `contract-served` asks none of it: a
    /// holder on this side of its hop serving one passes, and none is not
    /// asked, never the owner's violation. A tool told nothing reads the
    /// owner as any owner.
    pub first_hop: bool,
}

/// The cases a run skips, as a set over [`CaseId`]: `Copy`, as
/// [`ConformSpec`] is. One bit per case, indexed by the case itself, so
/// the lookup is total (review on PR #867).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Skipped(u64);

// Every case has a bit of a `u64`: `CaseId::ALL` lists every case (its
// pinned-shape test), so at most 64 fit, and a 65th fails the build.
const _: () = assert!(CaseId::ALL.len() <= u64::BITS as usize);

impl Skipped {
    /// The set of `cases`.
    #[must_use]
    pub fn of(cases: &[CaseId]) -> Skipped {
        Skipped(cases.iter().fold(0, |m, c| m | Self::bit(*c)))
    }

    /// The case's bit: its discriminant, which a fieldless enum numbers
    /// from 0 in declaration order, below `ALL.len()`, so below 64.
    fn bit(c: CaseId) -> u64 {
        1u64 << (c as u32)
    }

    /// Whether `c` is asked: not skipped.
    #[must_use]
    pub fn asks(&self, c: CaseId) -> bool {
        self.0 & Self::bit(c) == 0
    }
}

impl ConformSpec {
    /// The longest this run's reader may stall over a window and the lease
    /// after it (core §2.7, 0.27): `wait_before_close`, or the lease less
    /// one of the routers' keep-alive intervals when shorter.
    pub fn stall_bound(&self) -> Duration {
        self.routers.stall_bound()
    }

    /// How long after a window's end the owner's instance tokens are
    /// watched: the longer of the lease and `wait_before_close`, and the
    /// reply timeout for the withdrawal's transit (observer §5.2,
    /// `zenkey_model::budget::presence_tail`). Before observer text 0.6
    /// (zk2py round 85's F-320) it was the lease alone, so a
    /// `wait_before_close` longer than the lease never lengthened it.
    pub fn presence_tail(&self) -> Duration {
        self.routers.presence_tail(self.timeout)
    }

    /// How much of a subscription's listening counts toward a window's
    /// span: what it listened past its declaration plus the reply timeout,
    /// when it is taken to have reached the owner (core §2.7, 0.25).
    pub fn counted(&self, listened: Duration) -> Duration {
        listened.saturating_sub(self.timeout)
    }
}

/// What one resource's subscription heard in the window.
#[derive(Debug, Clone, Default)]
pub struct Heard {
    /// The samples kept, at most [`SAMPLE_CAP`].
    pub samples: Vec<WatchSample>,
    /// Samples delivered, kept or not.
    pub received: u64,
    /// Samples this tool fell behind on, discarded on a wildcard key (R6),
    /// and on a concrete key no member of the resource names.
    pub lagged: u64,
    pub discarded: u64,
    pub unresolved: u64,
    /// The key expressions subscribed, base-relative.
    pub selectors: Vec<String>,
    /// Each member delivered in the window, as a `freshness.v1`
    /// observation at the window's end (§2.5): its last delivery's age on
    /// this host's monotonic clock, and how long the subscription listened.
    pub members: BTreeMap<String, Observation>,
    /// Per stamping clock, the offset at receipt of the delivery whose
    /// stamp came closest to this host's clock: what a GET reply's stamp is
    /// trusted against (§2.6, ground 2).
    pub clocks: BTreeMap<String, ClockMeasure>,
    /// How long the subscription listened: from its declaration to the
    /// window's end. A member it never heard is judged on this (§2.5).
    pub listened: Duration,
    /// Every put delivered, by key, at most [`ARRIVAL_CAP`] in all: what a
    /// stream's or an event's population and an event's rate are counted
    /// from (§2.7). An event's key still carries its occurrence chunk.
    pub arrivals: BTreeMap<String, Vec<Arrival>>,
    /// Puts delivered past [`ARRIVAL_CAP`], not kept.
    pub arrivals_capped: u64,
    /// The misses the subscription detected (core §2.5, §2.7), or `None`
    /// when it does not detect misses — every subscription this run makes,
    /// today: the runtime's consumer is a plain zenoh subscriber.
    pub misses_detected: Option<u64>,
}

/// Whether the owner held its instance token over the whole window and a
/// lease after it (§2.7, 0.25): a window of a stream or an event is a
/// complete reading, and a rate window clean, only then.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindowPresence {
    /// The instance tokens a read just before the window found.
    pub held: BTreeSet<String>,
    /// Whether that read ran to the routers' final reply (§8.1).
    pub complete: bool,
    /// That read's session was cut off while it ran (core §8.1, 0.38).
    pub cut_off_during: bool,
    /// Those tokens a liveliness subscriber, declared before the read, saw
    /// deleted by the time it was read: the window's end and [`Self::tail`].
    pub gone: BTreeSet<String>,
    /// How long after the window's end the subscriber was read. The run
    /// waits [`ConformSpec::presence_tail`] only where a window could read
    /// clean: a resource `reliable` with `block`, and a window long enough.
    pub tail: Duration,
}

impl WindowPresence {
    /// Present throughout: a complete read found a token, and none of the
    /// tokens it found was deleted by the time the subscriber was read,
    /// at least `tail` after the window's end (0.25).
    pub fn throughout(&self, tail: Duration) -> bool {
        self.complete && !self.held.is_empty() && self.gone.is_empty() && self.tail >= tail
    }
}

/// What a call over an operation's template wildcard drew (O2).
#[derive(Debug, Clone, Default)]
pub struct FanoutSeen {
    /// The key expression called, base-relative.
    pub selector: String,
    /// Value replies: the operation ran for a call it forbids.
    pub values: usize,
    /// The codes of the owners' errors, in their error form (§5.2).
    pub codes: Vec<String>,
    /// The transport's error replies, a timeout and any reply error under
    /// another `Encoding` among them (§5.2).
    pub transport: Vec<String>,
}

/// One operation, as the run treated it.
#[derive(Debug, Clone)]
pub enum OpObserved {
    /// Not called: not `idempotent`, and the run was not told to call every
    /// operation.
    NotCalled,
    /// Called, and what came back; with the fan-out probe for a templated
    /// operation that forbids fan-out.
    Called {
        call: std::result::Result<Box<OperationReport>, String>,
        fanout: Option<std::result::Result<FanoutSeen, String>>,
    },
}

/// Everything one `check conform` run read, as values.
#[derive(Debug, Clone)]
pub struct ConformObservation {
    /// The namespace the session is in; empty for the bus root.
    pub namespace: String,
    pub address: Addr,
    pub iface: IfaceId,
    pub spec: ConformSpec,
    /// A fingerprint, or a prefix of one, the caller named: the service
    /// must claim it.
    pub asked_fp: Option<String>,
    /// The service's presence and descriptors.
    pub presence: std::result::Result<Observed, String>,
    /// The claimed bundle, as its holders served it (§8.4); `None` when no
    /// revision could be told from the descriptors.
    pub served: Option<std::result::Result<ContractState, String>>,
    /// The revision the suite decodes with: the one served, else the one
    /// `--contracts` holds, else the standard one every tool holds compiled
    /// in (`model::standard`).
    pub revision: Option<Arc<Revision>>,
    /// Each exposed stream, state and event resource's subscription.
    pub heard: BTreeMap<String, std::result::Result<Heard, String>>,
    /// Each exposed state resource's GET (S2).
    pub gets: BTreeMap<String, std::result::Result<StateReport, String>>,
    /// Whether each state resource's GET ran to its final reply, with no
    /// error reply: the one complete reading of its population (§2.7).
    pub gets_complete: BTreeMap<String, bool>,
    /// Whether the owner held its instance token over the window (§2.7);
    /// `None` when no templated stream or event is exposed, so nothing
    /// needed it.
    pub window_presence: Option<std::result::Result<WindowPresence, String>>,
    /// What this run's reader saw of its own receive path over the window
    /// and the watch after it — its ticker's worst gap and its session's
    /// transports closed (§2.7, 0.27); `None` when no templated stream or
    /// event is exposed, as for [`Self::window_presence`].
    pub reader_stall: Option<std::result::Result<crate::bus::stall::StallSeen, String>>,
    /// Each exposed operation.
    pub calls: BTreeMap<String, OpObserved>,
    /// The routers' admin space, read un-namespaced: an owner's own stamp
    /// proves S1 only against the routers it verified (§4.2, 0.17).
    pub admin: Option<std::result::Result<crate::judge::doctor::AdminSpace, String>>,
    /// This host's clock at the window's end: the instant every member's
    /// freshness is judged at, a GET reply's stamp aged against it
    /// (`freshness.v1` §2.6). `None` when no window ran.
    pub read_at: Option<SystemTime>,
    /// The service's `health.v1` reading (#721, PF), over the same window,
    /// when a descriptor of it lists `health.v1` (§2.7); `None` otherwise.
    pub health: Option<crate::bus::health::HealthObservation>,
    /// The service's `config.v1` reads and probes (#768, CC), over the same
    /// window, when a descriptor of it lists `config.v1` (§2.1); `None`
    /// otherwise.
    pub config: Option<ConfigConform>,
    /// The service's alarms (#800, AC), one S4 GET of its
    /// `alarms.v1/state/alarms/*`, when a descriptor of it lists
    /// `alarms.v1` (§2.13); `None` otherwise.
    pub alarms: Option<std::result::Result<crate::model::alarms::SeedRead, String>>,
    /// The service's `alarms.v2` alarms (#984's S3), when a descriptor of
    /// it lists `alarms.v2`, read as that text says (§2.1): one collection
    /// read of its `alarms.v2/state/**`, and its table and epoch from the
    /// revisions its descriptors name. `None` otherwise.
    pub alarms_v2: Option<
        std::result::Result<
            (
                crate::model::alarms::SlotRead,
                crate::model::alarms::V2Words,
            ),
            String,
        >,
    >,
    /// The service's metric members of the interface (#819, TC), read over
    /// the same window by `telemetry.v1`'s reader: each sample's
    /// conformance, and each pair's continuity with presence. `None` when
    /// the presence read failed.
    pub telemetry: Option<crate::bus::telemetry::TelemetryObservation>,
    /// The service's timed streams of the interface (#908, MC), read over
    /// the same window by `timing.v1`'s tool reader: each arrival read in
    /// its subscriber's callback, the owner's presence followed, this
    /// run's stalls and losses counted. `None` when the presence read
    /// failed, or both `timing-*` cases are skipped (a skipped case sends
    /// nothing).
    pub timing: Option<crate::bus::timing::TimingObservation>,
    /// The service as a `desired.v1` target (#840, DD), read as `zenctl
    /// desired` reads it, after the suite: its roles, its reports and each
    /// slice from its author. `None` when its claimed revision declares no
    /// requirement and no `desired.v1.Report` resource, or the presence
    /// read failed.
    pub desired: Option<crate::model::desired::DesiredRead>,
    /// The service's standbys probed (#841, RC), after the suite and the
    /// desired.v1 reading, when its claimed revision is one `redundancy.v1`
    /// governs and a descriptor in the presence read marks the interface
    /// standby; `None` otherwise.
    pub redundancy: Option<StandbyConform>,
}

impl ConformObservation {
    /// The revision the served descriptors claim for the interface: one
    /// fingerprint, or why there is none to test.
    pub fn claimed(&self) -> std::result::Result<Fingerprint, String> {
        let o = self
            .presence
            .as_ref()
            .map_err(|e| format!("the presence read could not be made: {e}"))?;
        let want = self.iface.to_string();
        let fps: BTreeSet<&str> = o
            .descriptors
            .iter()
            .flatten()
            .filter_map(|(_, r)| r.descriptor())
            .flat_map(|d| d.interfaces.iter())
            .filter(|e| e.iface == want)
            .map(|e| e.contract.as_str())
            .collect();
        match fps.len() {
            0 => Err(format!("no descriptor of {} lists {want}", self.address)),
            1 => {
                let fp = fps.into_iter().next().expect("one");
                Fingerprint::parse(fp).map_err(|e| format!("{fp:?} is not a fingerprint: {e}"))
            }
            _ => Err(format!(
                "{} claims {want} at {} revisions ({}): one service, one revision under test",
                self.address,
                fps.len(),
                fps.into_iter().collect::<Vec<_>>().join(", ")
            )),
        }
    }

    /// The resources of the revision the service exposes, by its
    /// descriptors' compact rule (§3.3), across its instances.
    pub fn exposed(&self) -> Vec<&Resource> {
        let (Ok(o), Some(rev)) = (&self.presence, &self.revision) else {
            return Vec::new();
        };
        let mut names: BTreeSet<String> = BTreeSet::new();
        let mut out = Vec::new();
        for d in o
            .descriptors
            .iter()
            .flatten()
            .filter_map(|(_, r)| r.descriptor())
        {
            for r in d.exposed(rev.contract()).unwrap_or_default() {
                if names.insert(zenkey::implementation::resource_name(r)) {
                    out.push(r);
                }
            }
        }
        out
    }
}

/// One `check conform` run: [`observe`], then
/// [`crate::judge::conform::judge`].
pub async fn run_conform(
    bus: &DoctorBus,
    offline: &ContractSet,
    catalogs: &crate::model::deployment::Catalogs,
    address: Addr,
    iface: IfaceId,
    asked_fp: Option<String>,
    spec: ConformSpec,
) -> crate::report::ConformReport {
    let obs = observe(bus, offline, catalogs, address, iface, asked_fp, spec).await;
    crate::judge::conform::judge(&obs)
}

/// The reads of the module doc: the service's through `bus.session`, in
/// the deployment's namespace, and the routers' admin space through
/// `bus.raw`, in none (S1, §4.2, 0.17). When a descriptor of the service
/// lists `health.v1`, its health is read over the same window, beside the
/// suite (#721, PF); when one lists `config.v1`, its configuration is read
/// and probed over it too (#768, CC). A GET's entries (alarms, health,
/// config) are dated under the catalog each owner's descriptor names, read
/// through `catalogs`, the `--catalog` given (`bus::query::EntryEpochs`;
/// #1087).
pub async fn observe(
    bus: &DoctorBus,
    offline: &ContractSet,
    catalogs: &crate::model::deployment::Catalogs,
    address: Addr,
    iface: IfaceId,
    asked_fp: Option<String>,
    spec: ConformSpec,
) -> ConformObservation {
    let t = spec.timeout;
    let session = &bus.session;
    // The run's store of revisions, seeded with --contracts: the telemetry
    // reader's and the desired.v1 reading's, so one retrieves what the other
    // already holds. The suite's served bundle has a store of its own, so
    // its holders are asked whatever --contracts holds.
    let store = BundleStore::new(t);
    store.seed(offline);
    let scope = Scope::service(&address);
    // A compact descriptor (core §3.3) reads through the catalogs given and
    // the run's store.
    let describing = crate::bus::presence::Describing::new(catalogs, &store);
    let (presence, admin) = tokio::join!(
        crate::bus::presence::observe_through(session, &scope, t, &describing),
        crate::judge::doctor::admin_space(&bus.raw, t, spec.trust_admin),
    );
    let presence = presence.map_err(|e| crate::one_line(&e));
    let listed = match &presence {
        Ok(o) => matches!(
            crate::model::health::listing(o, &address),
            zenkey_model::health::Listing::Listed { .. }
        ),
        Err(_) => false,
    };
    let health = async {
        let Ok(o) = &presence else {
            return None;
        };
        if !listed {
            return None;
        }
        let spec = crate::bus::health::HealthSpec {
            timeout: t,
            window: Some(spec.window),
            grace: crate::judge::doctor::DEFAULT_GRACE,
            clocks_synced: spec.clocks_synced,
            face: None,
            catalogs: catalogs.clone(),
            contracts: crate::model::catalog::ContractSet::default(),
        };
        let target = crate::bus::health::HealthTarget::One(address.clone());
        Some(
            crate::bus::health::observe(
                session,
                &bus.namespace,
                target,
                spec,
                Some(o.clone()),
                |_| {},
            )
            .await,
        )
    };
    let config = async {
        let Ok(o) = &presence else {
            return None;
        };
        if crate::model::config::listing(o, &address) == crate::report::ConfigPremise::Listed {
            return Some(
                config_suite(session, &bus.namespace, &address, o, None, spec, catalogs).await,
            );
        }
        // config.v2 (#985 G3): asked of the config interface itself.
        if crate::model::config::listing_v2(o, &address) != crate::report::ConfigPremise::Listed {
            return None;
        }
        let cspec = crate::bus::config::ConfigSpec {
            contracts: offline.clone(),
            store: Some(store.clone()),
            ..crate::bus::config::ConfigSpec::new(t)
        };
        let target =
            crate::bus::config::find_v2(session, &address, &cspec, Some(&Ok(o.clone()))).await?;
        if target.as_ref().is_ok_and(|t| t.iface != iface) {
            return None;
        }
        Some(
            config_suite(
                session,
                &bus.namespace,
                &address,
                o,
                Some(target),
                spec,
                catalogs,
            )
            .await,
        )
    };
    let alarms = async {
        let Ok(o) = &presence else {
            return None;
        };
        let book = {
            let mut b = crate::model::alarms::AlarmBook::new(
                crate::model::alarms::AlarmScope::of(&address),
                crate::model::alarms::BookSpec::new(t),
            );
            b.presence_read(o, std::time::Instant::now());
            b
        };
        if !matches!(
            book.presence_of(&address),
            zenkey_model::alarms::Presence::Present(zenkey_model::alarms::Listing::Listed { .. })
        ) || book.major_of(&address) == Some(zenkey_model::alarms::Major::V2)
        {
            return None;
        }
        let scope = crate::model::alarms::AlarmScope::of(&address);
        // Dated under the catalog the owner's descriptor names, read
        // through the catalogs given, 0 where it names none (#1087).
        let epochs = crate::bus::query::EntryEpochs::observed(catalogs, o);
        Some(crate::bus::alarms::get(session, scope.alarms_selector(), t, &epochs).await)
    };
    let alarms_v2 = async {
        let Ok(o) = &presence else {
            return None;
        };
        let mut book = crate::model::alarms::AlarmBook::new(
            crate::model::alarms::AlarmScope::of(&address),
            crate::model::alarms::BookSpec::new(t),
        );
        book.presence_read(o, std::time::Instant::now());
        if book.major_of(&address) != Some(zenkey_model::alarms::Major::V2) {
            return None;
        }
        let scope = crate::model::alarms::AlarmScope::of(&address);
        let epochs = crate::bus::query::EntryEpochs::observed(catalogs, o);
        let mut aspec = crate::bus::alarms::AlarmSpec::new(t);
        aspec.catalogs = catalogs.clone();
        aspec.contracts = offline.clone();
        let words = crate::bus::alarms::words_v2(session, &aspec, Some(o), &epochs).await;
        Some(
            crate::bus::alarms::get_v2(session, &scope.v2_get_selector(), t)
                .await
                .map(|read| (read, words)),
        )
    };
    let telemetry = async {
        if presence.is_err() {
            return None;
        }
        let mut tspec = crate::bus::telemetry::TelemetrySpec::new(t, spec.window);
        tspec.routers = spec.routers;
        tspec.catalogs = catalogs.clone();
        let scope = crate::model::telemetry::TelemetryScope::of(&address).with_iface(iface.clone());
        Some(
            crate::bus::telemetry::observe(
                session,
                bus.watch.as_ref(),
                &bus.namespace,
                scope,
                &store,
                offline,
                tspec,
                |_| {},
            )
            .await,
        )
    };
    let timing = async {
        if presence.is_err()
            || !(spec.skip.asks(CaseId::TimingPeriod) || spec.skip.asks(CaseId::TimingDeadline))
        {
            return None;
        }
        let mut tspec = crate::bus::timing::TimingSpec::new(t, spec.window);
        tspec.routers = spec.routers;
        tspec.catalogs = catalogs.clone();
        let scope = crate::model::timing::TimingScope::of(&address).with_iface(iface.clone());
        Some(
            crate::bus::timing::observe(
                session,
                bus.watch.as_ref(),
                &bus.namespace,
                scope,
                &store,
                offline,
                tspec,
                |_| {},
            )
            .await,
        )
    };
    let suite = suite(
        bus,
        offline,
        catalogs,
        address.clone(),
        iface.clone(),
        asked_fp,
        spec,
        presence.clone(),
        admin,
    );
    let (mut obs, health, config, alarms, alarms_v2, telemetry, timing) =
        tokio::join!(suite, health, config, alarms, alarms_v2, telemetry, timing);
    obs.health = health;
    obs.config = config;
    obs.alarms = alarms;
    obs.alarms_v2 = alarms_v2;
    obs.telemetry = telemetry;
    obs.timing = timing;
    // desired.v1 (#840, DD): a revision that declares a requirement or
    // holds a report resource is a target's to judge.
    let target = obs.revision.as_ref().is_some_and(|r| {
        !r.contract().requires.is_empty()
            || !crate::model::desired::report_resources(r.contract()).is_empty()
    });
    if obs.presence.is_ok() && target {
        let mut ds = crate::bus::desired::DesiredSpec::new(t);
        // No case reads an archive's last-known.
        ds.archives = false;
        ds.catalogs = catalogs.clone();
        obs.desired = Some(
            crate::bus::desired::observe(session, Some(&obs.address), &ds, &store, offline).await,
        );
    }
    // redundancy (#841, RC; either major, #987's N3): a governed revision
    // with an instance marked standby has its standbys probed, then
    // presence read again,
    // unless the case is skipped (text 0.4, F-222: a skipped case sends
    // nothing). The probes are guarded by every revision of the interface
    // in hand (#862's review): the one under test, and those held offline.
    if let (Ok(first), Some(rev)) = (&obs.presence, obs.revision.clone())
        && obs.spec.skip.asks(CaseId::RedundancyStandby)
        && matches!(
            zenkey_model::redundancy::either_declaration_of(rev.contract(), false),
            zenkey_model::redundancy::Declaration::Governed(_)
        )
        && marks_standby(first, &obs.iface)
    {
        let guard: Vec<&Revision> = offline.of_iface(&obs.iface).map(|r| r.as_ref()).collect();
        obs.redundancy =
            Some(standby_suite(session, &obs.address, &rev, &guard, t, &describing).await);
    }
    obs
}

/// The suite's reads, after presence and the admin space.
#[allow(clippy::too_many_arguments)]
async fn suite(
    bus: &DoctorBus,
    offline: &ContractSet,
    catalogs: &crate::model::deployment::Catalogs,
    address: Addr,
    iface: IfaceId,
    asked_fp: Option<String>,
    spec: ConformSpec,
    presence: std::result::Result<Observed, String>,
    admin: std::result::Result<crate::judge::doctor::AdminSpace, String>,
) -> ConformObservation {
    let t = spec.timeout;
    let session = &bus.session;
    // A GET's answer is dated under the catalog the owner's descriptor
    // names, read through the catalogs given, as the alarms, health and
    // config reads are (#1087): under epoch 0, a state the owner confirmed
    // by its heartbeat reads stale under any catalog with an epoch (#1192).
    let dating = catalogs.dating(match &presence {
        Ok(o) => crate::model::deployment::Stated::of(
            &crate::model::catalog::Catalog::new(o).stated_catalogs(&address),
        ),
        Err(_) => crate::model::deployment::Stated::Unread,
    });
    let mut obs = ConformObservation {
        namespace: bus.namespace.clone(),
        address,
        iface,
        spec,
        asked_fp,
        presence,
        served: None,
        revision: None,
        heard: BTreeMap::new(),
        gets: BTreeMap::new(),
        gets_complete: BTreeMap::new(),
        window_presence: None,
        reader_stall: None,
        calls: BTreeMap::new(),
        admin: Some(admin),
        read_at: None,
        health: None,
        config: None,
        alarms: None,
        alarms_v2: None,
        telemetry: None,
        timing: None,
        desired: None,
        redundancy: None,
    };
    let Ok(fp) = obs.claimed() else {
        return obs;
    };
    if obs
        .asked_fp
        .as_deref()
        .is_some_and(|p| !fp.hex().to_string().starts_with(p))
    {
        return obs;
    }
    // A store of its own: the holders are asked whatever --contracts holds.
    let served = BundleStore::new(t)
        .fetch(session, &obs.iface, &fp)
        .await
        .map_err(|e| crate::one_line(&e));
    // None served: the revision --contracts holds, or the standard one
    // every tool holds compiled in, which a first-hop owner's deployment
    // gives each reader for want of a holder (core §8.4).
    obs.revision = match &served {
        Ok(ContractState::Held(r)) => Some(Arc::clone(r)),
        _ => offline
            .get(&obs.iface, &fp)
            .or_else(|| crate::model::standard::revision(&obs.iface, &fp))
            .cloned(),
    };
    obs.served = Some(served);
    let Some(rev) = obs.revision.clone() else {
        return obs;
    };
    let target = match Target::parse(&obs.address.to_string()) {
        Ok(t) => t,
        Err(_) => return obs,
    };
    let exposed: Vec<Resource> = obs.exposed().into_iter().cloned().collect();

    // §2.7: a window of a stream or an event is complete, and a rate window
    // clean, only with the owner present throughout. The subscriber first,
    // so a token the read finds and that goes later is seen going: on the
    // wire keys from no namespace, where a namespaced subscriber without
    // history would never hear it (#872, #875).
    let windowed = exposed
        .iter()
        .any(|r| (r.kind == Kind::Stream && r.template.has_params()) || r.kind == Kind::Event);
    let presence_watch = if windowed {
        Some(watch_instances(bus.watch.as_ref(), session, &obs.address, t).await)
    } else {
        None
    };
    // 0.27: and only with this run's own receive path never stalled long
    // enough for a router to give up on it — its ticker and its session's
    // transport events, watched as long as the owner is.
    let stall_watch = if windowed {
        Some(crate::bus::stall::StallWatch::start(session).await)
    } else {
        None
    };
    // The subscriptions first, so what the GETs and the calls stir up is
    // heard too.
    let unbound = Bindings::new();
    let Window {
        watches,
        refused,
        deadline,
        read_at,
    } = open_window(
        exposed.iter().filter(|r| r.kind != Kind::Operation),
        |r| crate::bus::consume::watch(session, &rev, &target, r, &unbound),
        spec.window,
    )
    .await;
    obs.heard
        .extend(refused.into_iter().map(|(name, why)| (name, Err(why))));
    obs.read_at = Some(read_at);
    let listen =
        futures_util::future::join_all(watches.into_iter().map(|(name, mut w)| async move {
            let mut heard = Heard {
                selectors: w.selectors().to_vec(),
                ..Heard::default()
            };
            let mut kept = 0usize;
            while let Ok(Some(sample)) = tokio::time::timeout_at(deadline, w.next()).await {
                heard.received += 1;
                // §2.7: a put's instant, on this host's clock, and its stamp.
                if matches!(sample.event, crate::report::WatchEvent::Put { .. }) {
                    if kept < ARRIVAL_CAP {
                        kept += 1;
                        heard
                            .arrivals
                            .entry(sample.key.clone())
                            .or_default()
                            .push(Arrival {
                                at: w.subscription().listened(),
                                stamp: sample.timestamp.clone(),
                            });
                    } else {
                        heard.arrivals_capped += 1;
                    }
                }
                if heard.samples.len() < SAMPLE_CAP {
                    heard.samples.push(sample);
                }
            }
            heard.lagged = w.lagged();
            heard.discarded = w.discarded();
            heard.unresolved = w.unresolved();
            // freshness.v1 §2.5: each member as the window's end sees it.
            let sub = w.subscription();
            heard.members = sub
                .members()
                .into_iter()
                .map(|k| {
                    let o = sub.freshness(&k);
                    (k, o)
                })
                .collect();
            heard.clocks = sub.clock_offsets();
            heard.listened = sub.listened();
            (name, heard)
        }));
    let asks = async {
        let mut gets = BTreeMap::new();
        let mut complete = BTreeMap::new();
        for r in exposed.iter().filter(|r| r.kind == Kind::State) {
            let read = crate::bus::consume::StateRead {
                revision: &rev,
                owner: &obs.address,
                resource: r,
                values: &Bindings::new(),
                timeout: t,
            };
            let name = zenkey::implementation::resource_name(r);
            let got = crate::bus::consume::get_state_answer_in(session, read, dating)
                .await
                .map(|(report, done)| {
                    complete.insert(name.clone(), done);
                    report
                })
                .map_err(|e| crate::one_line(&e));
            gets.insert(name, got);
        }
        let mut calls = BTreeMap::new();
        for r in exposed.iter().filter(|r| r.kind == Kind::Operation) {
            let name = zenkey::implementation::resource_name(r);
            calls.insert(
                name,
                call(session, &rev, &target, &obs.address, r, spec).await,
            );
        }
        (gets, complete, calls)
    };
    let (heard, (gets, complete, calls)) = tokio::join!(listen, asks);
    obs.heard.extend(heard.into_iter().map(|(n, h)| (n, Ok(h))));
    obs.gets = gets;
    obs.gets_complete = complete;
    obs.calls = calls;
    // 0.25: the watch outlasts the window by the longer of a lease and
    // `wait_before_close`, and the reply timeout (observer §5.2), where a
    // window could read clean: a resource reliable with `block` whose
    // subscription listened for its span or period. Elsewhere nothing
    // waits on it.
    let tail = if windowed && clean_reachable(&exposed, &spec, &obs.heard) {
        spec.presence_tail()
    } else {
        Duration::ZERO
    };
    if presence_watch.as_ref().is_some_and(Result::is_ok) && !tail.is_zero() {
        tokio::time::sleep_until(deadline + tail).await;
    }
    let read_at = tokio::time::Instant::now();
    obs.window_presence = presence_watch.map(|w| w.and_then(|w| w.read(read_at, deadline)));
    obs.reader_stall = stall_watch.map(|w| w.map(|w| w.read()));
    obs
}

/// The suite's subscriptions, and the window they listen in.
struct Window<W> {
    /// Each subscription declared, by its resource's name.
    watches: Vec<(String, W)>,
    /// Each one refused, and why.
    refused: Vec<(String, String)>,
    /// The window's end.
    deadline: tokio::time::Instant,
    /// The window's end on this host's wall clock: every watch observes its
    /// members then, and the GET replies are aged then (freshness.v1 §2.6).
    read_at: SystemTime,
}

/// Declares a subscription on each of `resources` with `watch`, one after
/// another, then opens the window (#1317).
///
/// - **The window opens once every subscription stands.** Its end is taken
///   after the last declaration, so each one listens for at least `window`,
///   however long the others took to declare.
/// - **It yields after each declaration.** zenoh declares in place, so a
///   watch of an untimed resource never suspends. The readers [`observe`]
///   joins with the suite share its task: they get their turn here,
///   between two watches.
async fn open_window<'r, W, F>(
    resources: impl Iterator<Item = &'r Resource>,
    mut watch: impl FnMut(&'r Resource) -> F,
    window: Duration,
) -> Window<W>
where
    F: Future<Output = crate::Result<W>>,
{
    let (mut watches, mut refused) = (Vec::new(), Vec::new());
    for r in resources {
        let name = zenkey::implementation::resource_name(r);
        match watch(r).await {
            Ok(w) => watches.push((name, w)),
            Err(e) => refused.push((name, crate::one_line(&e))),
        }
        tokio::task::yield_now().await;
    }
    Window {
        watches,
        refused,
        deadline: tokio::time::Instant::now() + window,
        read_at: SystemTime::now() + window,
    }
}

/// Whether a window of this run could read clean (§2.7, 0.25): some
/// windowed resource is `reliable` with `block`, so its window can be
/// lossless, and its subscription counts at least its liveness span (a
/// templated stream or event) or its rate's period (an event).
///
/// A resource's window is what its own subscription listened, in `heard`,
/// as the judge counts it. The first declared listens for longer than
/// [`ConformSpec::window`] by the others' declarations (#1317), so it can
/// count a span or a period that the window asked falls short of. A
/// subscription refused has no window.
fn clean_reachable(
    exposed: &[Resource],
    spec: &ConformSpec,
    heard: &BTreeMap<String, std::result::Result<Heard, String>>,
) -> bool {
    use zenkey_model::authoring::{Congestion, Reliability};
    exposed.iter().any(|r| {
        let Body::Data(d) = &r.body else {
            return false;
        };
        if d.reliability != Reliability::Reliable || d.congestion != Congestion::Block {
            return false;
        }
        let Some(Ok(h)) = heard.get(&zenkey::implementation::resource_name(r)) else {
            return false;
        };
        let counted = spec.counted(h.listened);
        let span = r
            .template
            .has_params()
            .then(|| zenkey_model::budget::liveness(r.kind, d.retention_s.map(Duration::from_secs)))
            .flatten();
        let period = d.rate.map(|rate| rate.limit().1);
        [span, period]
            .into_iter()
            .flatten()
            .any(|need| counted >= need)
    })
}

/// What [`watch_instances`] hands back: the read's tokens, the deletes seen
/// so far, the subscriber that keeps seeing them until dropped, and its
/// watch session's barrier, which says whether the session's transport
/// moved since.
struct InstanceWatch {
    presence: WindowPresence,
    /// The instance tokens' selector, base-relative.
    selector: String,
    gone: Arc<std::sync::Mutex<BTreeSet<String>>>,
    _subscriber: zenoh::pubsub::Subscriber<()>,
    barrier: zenkey::presence::Barrier,
}

impl InstanceWatch {
    /// The window's presence, read at `read_at`, `deadline` being the
    /// window's end: the tokens the read found and those seen deleted
    /// since. Not read when the watch session's transport moved meanwhile
    /// (#851, #872): its subscriber is declared again at a router that has
    /// to read it, and a token withdrawn while it was down is in no history,
    /// so nothing shows the owner stayed.
    fn read(
        self,
        read_at: tokio::time::Instant,
        deadline: tokio::time::Instant,
    ) -> std::result::Result<WindowPresence, String> {
        if !self.barrier.established() {
            return Err(format!(
                "the watch session's transport moved while its instance tokens were watched \
                 on `{}`: a withdrawal then may not have been heard (core §8.1)",
                self.selector
            ));
        }
        let mut p = self.presence;
        let gone = self.gone.lock().expect("not poisoned");
        p.gone = p.held.intersection(&gone).cloned().collect();
        p.tail = read_at.saturating_duration_since(deadline);
        Ok(p)
    }
}

/// A callback liveliness subscriber on `addr`'s instance tokens (§8.1: a
/// subscriber beside a GET is callback-driven), on `watch`, a watch session
/// of its own, and its barrier made there; then a read of them on
/// `session`, which holds no liveliness subscriber (#830, core §8.1, 0.37):
/// the tokens held when the window opens, and every one deleted from then
/// on. Only deletes are kept: the read says what is held.
///
/// The watch session is in no namespace, on the wire keys, and its
/// subscriber has no history ([`crate::WatchSession`], #875): zenoh 1.10.1
/// tells a subscriber without history that a token declared before it went
/// by its key, which a namespaced session does not strip (#872), so the
/// owner's going, its token declared before the run as every owner's is,
/// was never heard there, and the window read it present throughout. Heard
/// on the wire, each key arrives base-relative, as the read's do.
async fn watch_instances(
    watch: Option<&crate::WatchSession>,
    session: &Session,
    addr: &Addr,
    timeout: Duration,
) -> std::result::Result<InstanceWatch, String> {
    let selector = format!("{GRAMMAR}/{}/{}/@zk/instance/*", addr.system, addr.service);
    let Some(watch) = watch.filter(|w| w.zid() != session.zid()) else {
        return Err(format!(
            "watching `{selector}` needs a watch session of its own: no presence read is made \
             beside a liveliness subscriber (#830, core §8.1)"
        ));
    };
    let gone: Arc<std::sync::Mutex<BTreeSet<String>>> = Arc::default();
    let g = Arc::clone(&gone);
    let subscriber = watch
        .subscribe("a window's instance tokens", &selector, move |h| {
            if !h.held {
                g.lock().expect("not poisoned").insert(h.key);
            }
        })
        .await
        .map_err(|e| format!("a liveliness subscriber on `{selector}`: {e}"))?;
    // The routers have read the subscriber before the read below, on the
    // other session, is answered (#830, #851).
    let barrier = watch
        .barrier(&selector, timeout)
        .await
        .map_err(|e| format!("the barrier of `{selector}`: {e}"))?;
    if !barrier.establish().await {
        return Err(format!(
            "the liveliness subscriber on `{selector}` did not settle within the timeout"
        ));
    }
    let read = zenkey::presence::liveliness_read(session, &selector, timeout)
        .await
        .map_err(|e| format!("the read of `{selector}`: {e}"))?;
    Ok(InstanceWatch {
        presence: WindowPresence {
            complete: read.complete,
            cut_off_during: read.cut_off_during,
            held: read.keys.into_iter().collect(),
            gone: BTreeSet::new(),
            tail: Duration::ZERO,
        },
        selector,
        gone,
        _subscriber: subscriber,
        barrier,
    })
}

/// A member value per template parameter: what a concrete call to a
/// templated operation names. The owner may hold no such member; its
/// refusal (`not_found`) is an answer all the same.
fn member(r: &Resource) -> Bindings {
    r.template
        .params()
        .map(|(name, _)| (name.to_owned(), vec!["conform".to_owned()]))
        .map(|(name, mut v)| {
            if r.params.get(&name) == Some(&zenkey_model::authoring::ParamType::Uint) {
                v = vec!["0".to_owned()];
            }
            (name, v)
        })
        .collect()
}

/// One operation: called when the run may (an `idempotent` one, or every
/// one under `call_all`), with a request synthesized from the bundle; and
/// for a templated one that forbids fan-out, called over its wildcard too.
async fn call(
    session: &Session,
    rev: &Revision,
    target: &Target,
    addr: &Addr,
    r: &Resource,
    spec: ConformSpec,
) -> OpObserved {
    let Body::Operation(op) = &r.body else {
        return OpObserved::NotCalled;
    };
    if !(op.idempotent || spec.call_all) {
        return OpObserved::NotCalled;
    }
    // A skipped case sends nothing (F-222).
    let (calling, probing) = (
        spec.skip.asks(CaseId::Operation),
        spec.skip.asks(CaseId::FanoutRefused),
    );
    if !calling && !probing {
        return OpObserved::NotCalled;
    }
    let name = zenkey::implementation::resource_name(r);
    let request = crate::tape::synth::Synth::new(spec.seed)
        .sample(rev, r, Member::Request, 0)
        .map(|s| s.bytes);
    let call = match &request {
        _ if !calling => Err("not made: the operation case is skipped".to_owned()),
        Err(why) => Err(format!("no request could be synthesized: {why}")),
        Ok(bytes) => match crate::model::target::plan_call(rev, target.clone(), &name, member(r)) {
            Err(e) => Err(crate::one_line(&e)),
            Ok(plan) => crate::bus::operation::call(
                session,
                crate::bus::operation::OperationCall {
                    revision: rev,
                    plan: &plan,
                    request: bytes.clone(),
                    epoch: crate::model::deployment::Epoch::Assumed,
                    timeout: spec.timeout,
                    retries: 0,
                    expiry: None,
                },
            )
            .await
            .map(Box::new)
            .map_err(|e| crate::one_line(&e)),
        },
    };
    let fanout = (r.template.has_params() && op.fanout != Fanout::Allowed).then(|| {
        let bytes = request.clone().unwrap_or_default();
        (rev.iface().clone(), bytes)
    });
    let fanout = match fanout {
        Some(_) if !probing => Some(Err(
            "not made: the fanout-refused case is skipped".to_owned()
        )),
        Some((iface, bytes)) => Some(
            fanout_probe(
                session,
                addr,
                &iface,
                (rev.contract(), r),
                bytes,
                spec.timeout,
            )
            .await,
        ),
        None => None,
    };
    OpObserved::Called { call, fanout }
}

/// A call over the template's wildcard (O2): target `All`, consolidation
/// `None`, every reply kept apart — a value (the operation ran), an
/// owner's error in its error form (§5.2, the runtime's
/// [`zenkey::client::classify`]), the transport's own error. Its request is
/// `record` in the request form, as every caller writes it (core §5.1),
/// under `zenoh/bytes`.
async fn fanout_probe(
    session: &Session,
    addr: &Addr,
    iface: &IfaceId,
    (contract, r): (&zenkey_model::contract::Contract, &Resource),
    record: Vec<u8>,
    timeout: Duration,
) -> std::result::Result<FanoutSeen, String> {
    let Body::Operation(op) = &r.body else {
        return Err(format!("{}/{} is no operation", r.token, r.template));
    };
    let request = zenkey_model::forms::Forms::of(contract, op)?.request(&record);
    let mut chunks: Vec<String> = vec![
        GRAMMAR.to_owned(),
        addr.system.to_string(),
        addr.service.to_string(),
        iface.to_string(),
        "@op".to_owned(),
    ];
    for seg in r.template.segments() {
        chunks.push(match seg {
            Segment::Literal(l) => l.clone(),
            Segment::Param(_) | Segment::Rest(_) => "*".to_owned(),
        });
    }
    let selector = chunks.join("/");
    let replies = session
        .get(&selector)
        .payload(request)
        .encoding(zenoh::bytes::Encoding::ZENOH_BYTES)
        .target(QueryTarget::All)
        .consolidation(ConsolidationMode::None)
        .timeout(timeout)
        .await
        .map_err(|e| format!("GET {selector}: {e}"))?;
    let mut seen = FanoutSeen {
        selector,
        ..FanoutSeen::default()
    };
    while let Ok(reply) = replies.recv_async().await {
        match reply.result() {
            Ok(_) => seen.values += 1,
            Err(e) => match zenkey::client::classify(e) {
                zenkey::client::ErrorReply::Refused(r) => seen.codes.push(r.code),
                zenkey::client::ErrorReply::Transport(t) => seen.transport.push(t.to_string()),
            },
        }
    }
    Ok(seen)
}

// ─── config.v1 (#768, CC) ───────────────────────────────────────────────────

/// The token a control probe carries: one no owner mints (the reference
/// mints `<instance>-<n>`, §2.6), so it names nothing.
pub const PROBE_TOKEN: &str = "zk2-conform-probe";

/// The revision a refusal probe expects: one no owner reaches in an
/// instance (an act at a time, 600 changes an hour, §2.17), so even an
/// owner that skipped the row under test refuses it at row 7.
pub const PROBE_REVISION: u64 = 1 << 40;

/// `config.v2`'s refusal probe's revision: the most its 32 bits hold
/// (v2 §2.3), which no owner reaches in an instance.
pub const PROBE_REVISION_V2: u32 = u32::MAX;

/// `config.v2`'s control probe's token: the widest 48 bits, run
/// `ffffffff` and count 65,535 (v2 §2.6), which no owner is near minting.
pub const PROBE_TOKEN_V2: u64 = zenkey_model::config::v2::TOKEN_MAX;

/// What the text says a probe is answered (§2.5, §2.9, §2.10, §2.13).
#[derive(Debug, Clone)]
pub enum ProbeExpect {
    /// A refusal: one of these codes, each with the `unavailable` cause it
    /// carries, and the rule that names it.
    Refused {
        codes: &'static [(&'static str, Option<&'static str>)],
        rule: &'static str,
    },
    /// A call over the template's wildcard: `fanout_forbidden`, before any
    /// handler runs (core O2).
    Fanout,
    /// Nothing: the probe was not made.
    Nothing,
    /// A dry run of `parameter`'s running `value` in `group`: `applied`,
    /// the would-be view against `view`, the one read first.
    DryRun {
        view: Box<zenkey_model::config::ConfigView>,
        group: String,
        parameter: String,
        value: zenkey_model::config::Value,
    },
}

/// What a probe drew.
#[derive(Debug, Clone)]
pub enum ProbeOutcome {
    /// Not made, and why: the reason is the case's.
    NotMade(String),
    /// A call through the runtime's client, and its reply.
    Call(std::result::Result<Box<crate::report::ConfigActReport>, String>),
    /// A call over the wildcard, every reply kept apart.
    Fanout(std::result::Result<FanoutSeen, String>),
}

/// One probe of `config.v1`, the case it answers and its subject.
#[derive(Debug, Clone)]
pub struct ConfigProbe {
    pub case: crate::report::CaseId,
    /// `@op/<operation>`, as the case's subject.
    pub subject: String,
    pub expect: ProbeExpect,
    pub outcome: ProbeOutcome,
}

/// What `check conform` read of a service's `config.v1` (#768, CC): a GET
/// as the window opens, the reading over the window (its subscription and
/// the GET at its end), and the probes, made while the window listens.
#[derive(Debug, Clone)]
pub struct ConfigConform {
    pub first: std::result::Result<crate::bus::config::ConfigGet, String>,
    pub reading: crate::bus::config::ConfigObservation,
    pub probes: Vec<ConfigProbe>,
    /// A `config.v2` owner's config interface (#985 G3), or why none could
    /// be read; `None` for `config.v1`.
    pub v2:
        Option<std::result::Result<crate::model::config::V2Target, crate::model::config::V2Unread>>,
}

/// Whether `address`'s descriptors list `config.v1`'s `persist` unavailable
/// with cause `config` (§2.13, core §3.3).
fn persist_unavailable(
    presence: &Observed,
    address: &Addr,
    v2: Option<&crate::model::config::V2Target>,
) -> bool {
    let iface = v2.map_or_else(
        || zenkey_model::config::IFACE.to_owned(),
        |t| t.iface.to_string(),
    );
    presence
        .descriptors
        .iter()
        .flatten()
        .filter(|((a, _), _)| a == address)
        .filter_map(|(_, r)| r.descriptor())
        .flat_map(|d| d.interfaces.iter())
        .filter(|e| e.iface == iface)
        .flat_map(|e| e.unavailable.iter())
        .any(|u| {
            u.resource == zenkey::config_v1::PERSIST
                && u.cause == zenkey_model::descriptor::Cause::Config
        })
}

/// One probe through the runtime's client, with the call metadata a tool
/// claims (core O7).
async fn probe_call(
    session: &Session,
    namespace: &str,
    address: &Addr,
    op: crate::bus::config::ConfigOp,
    body: serde_json::Value,
    timeout: Duration,
    v2: Option<&crate::model::config::V2Target>,
) -> ProbeOutcome {
    let call = crate::bus::config::ConfigCall {
        namespace,
        address,
        op,
        request: body.clone(),
        shown: body,
        secrets: Vec::new(),
        sensitive: BTreeSet::new(),
        metadata: Some(zenkey::CallMetadata {
            actor: Some("zenctl check conform".to_owned()),
            request_id: Some(zenkey::call::request_id(SystemTime::now())),
        }),
        timeout,
        across_face: false,
        checked: None,
        v2: v2.cloned(),
    };
    ProbeOutcome::Call(
        crate::bus::config::call(session, call)
            .await
            .map(Box::new)
            .map_err(|e| crate::one_line(&e)),
    )
}

/// The probes of `config.v1` the text makes checkable without changing
/// anything, against the view read first. Each refusal probe is a dry run
/// against [`PROBE_REVISION`]; a probe a broken owner could act on (a
/// control operation while a change is pending, `persist` while a last
/// change exists) is made only under `call_all` (`--i-know`).
async fn config_probes(
    session: &Session,
    namespace: &str,
    address: &Addr,
    presence: &Observed,
    view: Option<&zenkey_model::config::ConfigView>,
    spec: ConformSpec,
    v2: Option<&crate::model::config::V2Target>,
) -> Vec<ConfigProbe> {
    use crate::bus::config::ConfigOp;
    use crate::report::CaseId;
    let t = spec.timeout;
    // config.v2's fields are narrower (v2 §2.3, §2.6): a revision and a
    // token no owner reaches within them.
    let refusal_body = serde_json::json!({
        "values": {}, "dry_run": true,
        "expected_revision": if v2.is_some() { u64::from(PROBE_REVISION_V2) } else { PROBE_REVISION },
    });
    let probe_token = if v2.is_some() {
        PROBE_TOKEN_V2.to_string()
    } else {
        PROBE_TOKEN.to_owned()
    };
    let mut out = Vec::new();
    let probe = |case, subject: String, expect, outcome| ConfigProbe {
        case,
        subject,
        expect,
        outcome,
    };
    const NOT_FOUND: &[(&str, Option<&str>)] = &[("not_found", None)];
    const UNAVAILABLE: &[(&str, Option<&str>)] = &[("unavailable", Some("config"))];
    const NO_LAST: &[(&str, Option<&str>)] =
        &[("not_found", None), ("unavailable", Some("config"))];
    let controls = [
        (ConfigOp::Confirm, "@op/confirm"),
        (ConfigOp::Cancel, "@op/cancel"),
        (ConfigOp::Extend, "@op/extend"),
    ];
    match view {
        None => {
            let why = "no view was read as the window opened: the groups and the state a probe \
                       needs are the view's";
            for subject in [
                "@op/set/{group}: a group the schema does not declare",
                "@op/set/{group}: a group outside the allowlist",
                "@op/confirm",
                "@op/cancel",
                "@op/extend",
                "@op/persist",
            ] {
                out.push(probe(
                    CaseId::ConfigRefusal,
                    subject.to_owned(),
                    ProbeExpect::Nothing,
                    ProbeOutcome::NotMade(why.to_owned()),
                ));
            }
            out.push(probe(
                CaseId::ConfigDryRun,
                "@op/set/{group}".to_owned(),
                ProbeExpect::Nothing,
                ProbeOutcome::NotMade(why.to_owned()),
            ));
        }
        Some(v) => {
            let unknown = (0..)
                .map(|i| match i {
                    0 => "zk2-conform-none".to_owned(),
                    i => format!("zk2-conform-none-{i}"),
                })
                .find(|n| !v.groups.iter().any(|g| &g.name == n))
                .expect("a name the view does not declare");
            let undeclared = if v2.is_some() {
                ProbeOutcome::NotMade(
                    "config.v2 serves a set for each settable group alone: a group the contract \
                     does not declare has no key, and a call there reaches no queryable \
                     (config.v2 §2.4)"
                        .into(),
                )
            } else {
                probe_call(
                    session,
                    namespace,
                    address,
                    ConfigOp::Set {
                        group: unknown.clone(),
                    },
                    refusal_body.clone(),
                    t,
                    v2,
                )
                .await
            };
            out.push(probe(
                CaseId::ConfigRefusal,
                format!("@op/set/{unknown}"),
                ProbeExpect::Refused {
                    codes: NOT_FOUND,
                    rule: "a set on a group the schema does not declare is refused not_found \
                           (config.v1 §2.5, row 3)",
                },
                undeclared,
            ));
            let shut = v.groups.iter().find(|g| !g.writable);
            out.push(probe(
                CaseId::ConfigRefusal,
                match shut {
                    Some(g) => format!("@op/set/{}", g.name),
                    None => "@op/set/{group}: a group outside the allowlist".to_owned(),
                },
                ProbeExpect::Refused {
                    codes: UNAVAILABLE,
                    rule: "a set on a group outside the startup allowlist is refused \
                           unavailable, cause config, before its values are read (config.v1 \
                           §2.5, row 4; §2.16)",
                },
                match shut {
                    Some(g) => {
                        probe_call(
                            session,
                            namespace,
                            address,
                            ConfigOp::Set {
                                group: g.name.clone(),
                            },
                            refusal_body.clone(),
                            t,
                            v2,
                        )
                        .await
                    }
                    None => ProbeOutcome::NotMade(
                        "every group the view declares is writable: no allowlist to probe".into(),
                    ),
                },
            ));
            let pending = v.pending.is_some();
            for (op, subject) in controls {
                let mut body = serde_json::json!({"token": probe_token});
                if op == ConfigOp::Extend {
                    body["confirm_s"] = serde_json::json!(1);
                }
                let outcome = if pending && !spec.call_all {
                    ProbeOutcome::NotMade(
                        "a change is pending, and an owner that skipped its token check would act \
                         on it: a write, made only under --i-know"
                            .into(),
                    )
                } else {
                    probe_call(session, namespace, address, op, body, t, v2).await
                };
                out.push(probe(
                    CaseId::ConfigRefusal,
                    subject.to_owned(),
                    ProbeExpect::Refused {
                        codes: NOT_FOUND,
                        rule: "a control operation whose token names no pending change is \
                               refused not_found (config.v1 §2.10)",
                    },
                    outcome,
                ));
            }
            let body = serde_json::json!({"token": probe_token});
            let (expect, outcome) = if persist_unavailable(presence, address, v2) {
                (
                    ProbeExpect::Refused {
                        codes: UNAVAILABLE,
                        rule: "persist, listed unavailable with cause config, is answered \
                               unavailable with that cause before any handler runs (config.v1 \
                               §2.13, core O3)",
                    },
                    probe_call(session, namespace, address, ConfigOp::Persist, body, t, v2).await,
                )
            } else {
                let expect = ProbeExpect::Refused {
                    codes: NO_LAST,
                    rule: "persist with a token that is not the last change's is refused \
                           not_found, or unavailable, cause config, by a persisted layer that \
                           cannot be written now (config.v1 §2.13)",
                };
                if v.last_change.is_some() && !spec.call_all {
                    (
                        expect,
                        ProbeOutcome::NotMade(
                            "a last change exists, and an owner that skipped its token check \
                             would persist it: a write, made only under --i-know"
                                .into(),
                        ),
                    )
                } else {
                    (
                        expect,
                        probe_call(session, namespace, address, ConfigOp::Persist, body, t, v2)
                            .await,
                    )
                }
            };
            out.push(probe(
                CaseId::ConfigRefusal,
                "@op/persist".to_owned(),
                expect,
                outcome,
            ));
            let candidate = v
                .groups
                .iter()
                .filter(|g| g.writable && g.class == zenkey_model::config::Class::Hot)
                .find_map(|g| {
                    g.parameters
                        .iter()
                        .filter(|p| !p.sensitive)
                        .find_map(|p| p.value.clone().map(|val| (g, p, val)))
                });
            match (pending, candidate) {
                (true, _) => out.push(probe(
                    CaseId::ConfigDryRun,
                    "@op/set/{group}".to_owned(),
                    ProbeExpect::Nothing,
                    ProbeOutcome::NotMade(
                        "a change is pending: a dry run is busy then (config.v1 §2.5, row 5)"
                            .into(),
                    ),
                )),
                (false, None) => out.push(probe(
                    CaseId::ConfigDryRun,
                    "@op/set/{group}".to_owned(),
                    ProbeExpect::Nothing,
                    ProbeOutcome::NotMade("no hot, writable group shows a value to run dry".into()),
                )),
                (false, Some((g, p, value))) => {
                    let body = serde_json::json!({
                        "values": {p.name.clone(): value.clone()}, "dry_run": true,
                    });
                    let outcome = probe_call(
                        session,
                        namespace,
                        address,
                        ConfigOp::Set {
                            group: g.name.clone(),
                        },
                        body,
                        t,
                        v2,
                    )
                    .await;
                    out.push(probe(
                        CaseId::ConfigDryRun,
                        format!("@op/set/{}", g.name),
                        ProbeExpect::DryRun {
                            view: Box::new(v.clone()),
                            group: g.name.clone(),
                            parameter: p.name.clone(),
                            value,
                        },
                        outcome,
                    ));
                }
            }
        }
    }
    if v2.is_some() {
        out.push(probe(
            CaseId::ConfigRefusal,
            "@op/set/*".to_owned(),
            ProbeExpect::Nothing,
            ProbeOutcome::NotMade(
                "config.v2's operations are concrete, one key per settable group: no template \
                 to fan out over (config.v2 §2.21)"
                    .into(),
            ),
        ));
        return out;
    }
    let config = zenkey::config_v1::implementation();
    let set = config
        .contract()
        .resources
        .iter()
        .find(|r| zenkey::implementation::resource_name(r) == zenkey::config_v1::SET)
        .cloned()
        .expect("config.v1 declares set/{group}");
    let bytes = serde_json::to_vec(&refusal_body).expect("a JSON body");
    out.push(probe(
        CaseId::ConfigRefusal,
        "@op/set/*".to_owned(),
        ProbeExpect::Fanout,
        ProbeOutcome::Fanout(
            fanout_probe(
                session,
                address,
                &crate::bus::config::iface(),
                (config.contract(), &set),
                bytes,
                t,
            )
            .await,
        ),
    ));
    out
}

/// `config.v1`'s reads and probes for `check conform` (#768, CC): a GET as
/// the window opens, then the reading over the window and the probes, at
/// once.
async fn config_suite(
    session: &Session,
    namespace: &str,
    address: &Addr,
    presence: &Observed,
    v2: Option<std::result::Result<crate::model::config::V2Target, crate::model::config::V2Unread>>,
    spec: ConformSpec,
    catalogs: &crate::model::deployment::Catalogs,
) -> ConfigConform {
    let t = spec.timeout;
    let target = v2.as_ref().and_then(|v| v.as_ref().ok());
    let first = match &v2 {
        None => {
            let selector =
                crate::bus::config::ConfigTarget::One(address.clone()).state_selector(false);
            // Dated under the catalogs given (see the alarms').
            let epochs = crate::bus::query::EntryEpochs::observed(catalogs, presence);
            crate::bus::config::get(session, &selector, t, &epochs).await
        }
        Some(Ok(target)) => {
            crate::bus::config::get_records(
                session,
                &[(address.clone(), target.clone())],
                t,
                catalogs,
            )
            .await
        }
        Some(Err(u)) => Err(u.why.clone()),
    };
    let view = first
        .as_ref()
        .ok()
        .and_then(|g| g.services.get(address))
        .and_then(|d| match target {
            None => d
                .view
                .as_ref()
                .and_then(|r| r.value.clone())
                .and_then(|v| v.ok()),
            Some(target) => d
                .record
                .as_ref()
                .and_then(|r| r.value.as_ref())
                .and_then(|v| v.as_ref().ok())
                .map(|g| {
                    crate::model::config::view_of(
                        &target.revision.interface,
                        &g.state,
                        &address.to_string(),
                    )
                }),
        });
    let cspec = crate::bus::config::ConfigSpec {
        window: Some(spec.window),
        clocks_synced: spec.clocks_synced,
        // The interface is decided: the reading reads by it.
        v2: v2.clone(),
        ..crate::bus::config::ConfigSpec::new(t)
    };
    let reading = crate::bus::config::observe(
        session,
        namespace,
        address.clone(),
        cspec,
        Some(presence.clone()),
    );
    // An interface that could not be read asks nothing of the owner.
    let unread = matches!(v2, Some(Err(_)));
    let probes = async {
        if unread {
            return Vec::new();
        }
        config_probes(
            session,
            namespace,
            address,
            presence,
            view.as_ref(),
            spec,
            target,
        )
        .await
    };
    let (reading, probes) = tokio::join!(reading, probes);
    ConfigConform {
        first,
        reading,
        probes,
        v2,
    }
}

#[cfg(test)]
mod tail_tests {
    use super::*;

    fn spec(lease: u64, wait_before_close: u64) -> ConformSpec {
        ConformSpec {
            timeout: Duration::from_secs(1),
            window: Duration::from_secs(4),
            call_all: false,
            seed: 0,
            trust_admin: false,
            calls_granted: false,
            clocks_synced: false,
            routers: zenkey_model::budget::Routers {
                lease: Duration::from_secs(lease),
                wait_before_close: Duration::from_secs(wait_before_close),
                ..Default::default()
            },
            skip: Skipped::default(),
            first_hop: false,
        }
    }

    /// A window's owner is watched past its end for the longer of the
    /// lease and `wait_before_close`, plus the reply timeout (observer
    /// §5.2, zk2py round 85's F-320): a router that waits
    /// `wait_before_close` before it closes a transport tells the
    /// withdrawal that late.
    #[test]
    fn the_tail_with_wait_before_close_above_the_lease_is_the_longer_one() {
        let s = Duration::from_secs;
        assert_eq!(
            spec(10, 5).presence_tail(),
            s(11),
            "zenoh 1.10.1's defaults: the lease"
        );
        assert_eq!(
            spec(1, 5).presence_tail(),
            s(6),
            "a 1 s lease beside zenoh 1.10.1's default 5 s wait_before_close"
        );
        assert_eq!(
            spec(1, 10).presence_tail(),
            s(11),
            "a 1 s lease beside zm-1.10.2-r1's default 10 s wait_before_close (#1011)"
        );
        assert!(spec(1, 5).presence_tail() > spec(1, 0).presence_tail());
    }

    /// Two events of rate `low`, one occurrence a minute: `fault`,
    /// `reliable` with `block` as an event is by default, and `noise`,
    /// best-effort, no window of which is lossless.
    fn events() -> Vec<Resource> {
        let text = "[interface]\nname = \"beacon\"\nmajor = 1\nminor = 0\n\n\
                    [resources.fault]\nkind = \"event\"\ntype = { raw = \"text/plain\" }\n\
                    rate = \"low\"\nretention = \"1d\"\n\n\
                    [resources.noise]\nkind = \"event\"\ntype = { raw = \"text/plain\" }\n\
                    rate = \"low\"\nretention = \"1d\"\n\
                    reliability = \"best_effort\"\ncongestion = \"drop\"\n";
        let l = zenkey_model::contract::load_str(text, std::path::Path::new("."), None);
        l.contract
            .unwrap_or_else(|| panic!("{}", l.report))
            .resources
    }

    /// What each of `events` heard, by its resource's name: `fault` for
    /// that long, or refused, and `noise` for an hour.
    fn heard(
        events: &[Resource],
        fault: Option<Duration>,
    ) -> BTreeMap<String, std::result::Result<Heard, String>> {
        let listened = |listened| Heard {
            listened,
            ..Heard::default()
        };
        events
            .iter()
            .map(|r| {
                let name = zenkey::implementation::resource_name(r);
                let h = if name.ends_with("fault") {
                    fault.map(listened).ok_or_else(|| "refused".to_owned())
                } else {
                    Ok(listened(Duration::from_secs(3600)))
                };
                (name, h)
            })
            .collect()
    }

    /// #1317: the owner is watched past a window's end where a
    /// subscription's own listening counts its period, as the judge counts
    /// it, and the first declared listens for longer than the window by
    /// the others' declarations. A 60.9 s window counts 59.9 s past the
    /// 1 s reply timeout, short of `low`'s minute, and a subscription
    /// declared 0.3 s before it opened counts 60.2 s. Decided on the
    /// window asked, no watch would follow, and that subscription's rate
    /// would read as an owner not shown present, its tokens watched 0.0 s
    /// past the window's end.
    #[test]
    fn the_tail_is_waited_where_a_subscription_listened_for_its_period() {
        let ms = Duration::from_millis;
        let mut spec = spec(10, 5);
        spec.window = ms(60_900);
        let events = events();
        assert_eq!(events.len(), 2);
        assert!(
            !clean_reachable(&events, &spec, &heard(&events, Some(spec.window))),
            "the window asked alone: 59.9 s counted, short of the minute"
        );
        assert!(
            clean_reachable(&events, &spec, &heard(&events, Some(ms(61_200)))),
            "declared 0.3 s before the window opened: 60.2 s counted"
        );
        assert!(
            clean_reachable(&events, &spec, &heard(&events, Some(ms(61_000)))),
            "the minute exactly"
        );
        // Best-effort's hour counts for nothing, and a subscription
        // refused has no window to read.
        assert!(
            !clean_reachable(&events, &spec, &heard(&events, None)),
            "`fault` refused, `noise` an hour"
        );
        assert!(
            !clean_reachable(&events, &spec, &BTreeMap::new()),
            "nothing subscribed"
        );
    }
}

#[cfg(test)]
mod window_tests {
    use super::*;

    /// The data resources of `sensor.v1`, a contract of the runtime's
    /// tests: four streams and two states.
    fn data() -> Vec<Resource> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../zenkey/tests/contracts/sensor.v1.toml");
        let l = zenkey_model::contract::load_path(&path);
        let c = l.contract.unwrap_or_else(|| panic!("{}", l.report));
        c.resources
            .into_iter()
            .filter(|r| r.kind != Kind::Operation)
            .collect()
    }

    /// #1317: the window opens once every subscription stands. Each
    /// declaration takes a second of tokio's paused clock, so together
    /// they take three windows of 2 s, and each subscription still has the
    /// whole window from its declaration to the window's end: the last
    /// exactly, the others longer. An end set before the declarations
    /// would pass before the third stood.
    ///
    /// `read_at` is that end on the wall clock, which a paused clock
    /// leaves running: at least a window after the last declaration there
    /// too, where one taken before the declarations falls short of it.
    #[tokio::test(start_paused = true)]
    async fn the_window_opens_once_every_subscription_stands() {
        let (data, window) = (data(), Duration::from_secs(2));
        assert_eq!(data.len(), 6, "sensor.v1's data resources");
        let opened = open_window(
            data.iter(),
            |_| async {
                tokio::time::sleep(Duration::from_secs(1)).await;
                Ok((tokio::time::Instant::now(), SystemTime::now()))
            },
            window,
        )
        .await;
        assert!(opened.refused.is_empty(), "{:?}", opened.refused);
        assert_eq!(opened.watches.len(), data.len());
        let listens: Vec<Duration> = opened
            .watches
            .iter()
            .map(|(_, (declared, _))| opened.deadline.saturating_duration_since(*declared))
            .collect();
        for ((name, _), listens) in opened.watches.iter().zip(&listens) {
            assert!(
                *listens >= window,
                "{name} stands for {listens:?} of the {window:?} window"
            );
        }
        assert_eq!(listens.first(), Some(&Duration::from_secs(7)));
        assert_eq!(listens.last(), Some(&window), "no later than it must");
        let (_, (_, last)) = opened.watches.last().expect("six of them");
        assert!(
            opened.read_at >= *last + window,
            "read_at is {:?} after the last declaration, short of the {window:?} window",
            opened.read_at.duration_since(*last)
        );
    }

    /// #1317: the readers `observe` joins with the suite share its task,
    /// and get their turn between two declarations, each of which ends
    /// without suspending, as zenoh's do. `sibling` stands for those
    /// readers: polled beside the suite, it counts its polls, and each
    /// declaration finds one more than the one before. A declaration
    /// refused is told with its reason, and the rest are still made.
    #[tokio::test]
    async fn a_reader_beside_the_suite_gets_its_turn_between_two_declarations() {
        use std::cell::{Cell, RefCell};
        let data = data();
        let polls = Cell::new(0_u32);
        let found = RefCell::new(Vec::new());
        let suite = open_window(
            data.iter(),
            |r| {
                found.borrow_mut().push(polls.get());
                std::future::ready(match r.kind {
                    Kind::State => Err(crate::Error::unaskable("a state", "refused here")),
                    _ => Ok(()),
                })
            },
            Duration::ZERO,
        );
        let sibling = std::future::poll_fn(|_| {
            polls.set(polls.get() + 1);
            std::task::Poll::<()>::Pending
        });
        let opened = tokio::select! {
            biased;
            opened = suite => opened,
            () = sibling => unreachable!("it never ends"),
        };
        let found = found.into_inner();
        assert_eq!(found.len(), data.len(), "every declaration made");
        assert!(
            found.windows(2).all(|w| w[0] < w[1]),
            "the sibling's polls at each declaration: {found:?}"
        );
        assert_eq!(opened.watches.len(), 4, "the streams");
        assert_eq!(opened.refused.len(), 2, "the states");
        assert!(
            opened
                .refused
                .iter()
                .all(|(_, why)| why.contains("refused here")),
            "{:?}",
            opened.refused
        );
    }
}

#[cfg(test)]
mod watch_tests {
    /// A window's owner is watched on a watch session of its own (#830):
    /// with none, or the session the run reads through, the watch is
    /// refused before anything is declared, and says why.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_window_watch_needs_a_watch_session_of_its_own() {
        let mut c = zenoh::Config::default();
        c.insert_json5("mode", "\"peer\"").unwrap();
        c.insert_json5("scouting/multicast/enabled", "false")
            .unwrap();
        c.insert_json5("listen/endpoints", "[]").unwrap();
        let s = zenoh::open(c).await.expect("a session");
        let addr: zenkey_model::grammar::Addr = "h1/tc".parse().unwrap();
        let w = crate::WatchSession::by_hand(&s, "");
        for watch in [None, Some(&w)] {
            let refused = super::watch_instances(watch, &s, &addr, std::time::Duration::ZERO)
                .await
                .map(|_| ())
                .expect_err("refused");
            assert!(refused.contains("watch session"), "{refused}");
        }
        assert!(!zenkey::presence::watching(&s), "nothing declared");
        s.close().await.unwrap();
    }
}

// ─── redundancy.v1 (#841, RC) ───────────────────────────────────────────────

/// One probe of what a standby must not expose (`redundancy.v1` §2.4): a
/// GET over one resource's wildcard at the address, target `All`,
/// consolidation `None`, every reply attributed by its replier's zid, a
/// value and an envelope alike.
#[derive(Debug, Clone, Default)]
pub struct ExposureProbe {
    /// The resource probed, `<kind token>/<template>`.
    pub resource: String,
    /// Whether it is an operation: every operation queryable answers a
    /// call over its wildcard before any handler runs (core O2, O3), where
    /// a state queryable holding nothing answers nothing.
    pub operation: bool,
    /// The key expression asked, base-relative.
    pub selector: String,
    /// Each reply's replier zid, as zenoh states it.
    pub repliers: Vec<String>,
    /// Replies zenoh named no replier of.
    pub unattributed: usize,
    /// Why the GET did not run to its final reply: an error reply with no
    /// replier, a timeout among them; `None` when it did.
    pub incomplete: Option<String>,
}

/// The standbys' probes of one `check conform` run (`redundancy.v1` §2.4).
#[derive(Debug, Clone)]
pub struct StandbyConform {
    /// Each state resource's and each operation's probe, or why it could
    /// not be made.
    pub probes: Vec<std::result::Result<ExposureProbe, String>>,
    /// The operations not probed, each with why.
    pub not_probed: Vec<(String, String)>,
    /// The second presence read, after the probes, with its descriptors: a
    /// standby is one in both reads.
    pub second: std::result::Result<Observed, String>,
}

/// Whether a descriptor in `o` lists `iface` marked standby.
fn marks_standby(o: &Observed, iface: &IfaceId) -> bool {
    let want = iface.to_string();
    o.descriptors
        .iter()
        .flatten()
        .filter_map(|(_, r)| r.descriptor())
        .flat_map(|d| d.interfaces.iter())
        .any(|e| e.iface == want && e.standby)
}

/// A resource's key expression at `addr`, base-relative, each parameter a
/// `*` and a rest parameter `**`.
fn wildcard_of(addr: &Addr, iface: &IfaceId, r: &Resource) -> Vec<String> {
    let mut chunks: Vec<String> = vec![
        GRAMMAR.to_owned(),
        addr.system.to_string(),
        addr.service.to_string(),
        iface.to_string(),
        r.token.to_string(),
    ];
    for seg in r.template.segments() {
        chunks.push(match seg {
            Segment::Literal(l) => l.clone(),
            Segment::Param(_) => "*".to_owned(),
            Segment::Rest(_) => "**".to_owned(),
        });
    }
    chunks
}

/// One probe of [`exposure_plan`]: the resource, whether an operation,
/// and the key expression asked.
#[derive(Debug, Clone)]
pub struct PlannedProbe {
    pub resource: String,
    pub operation: bool,
    pub selector: zenoh::key_expr::KeyExpr<'static>,
}

/// [`exposure_plan`]'s answer: each probe to make (or why it cannot be
/// put), and each resource not probed, with why.
pub type ExposurePlan = (
    Vec<std::result::Result<PlannedProbe, String>>,
    Vec<(String, String)>,
);

/// The probes of §2.4 for `rev` at `addr` (`redundancy.v1` §2.15, text
/// 0.4): every state resource, and every operation that forbids fan-out,
/// over a key expression that is a wildcard — a templated operation's
/// template with `*` for each parameter, a template-less one's name
/// followed by `$*`. Each wildcard is asked only if it intersects the key
/// of no operation whose fan-out is allowed in any revision of `guard`:
/// every revision of the interface in hand (the one under test, those the
/// address's descriptors name, those held offline; #862's review), since
/// a call over a wildcard runs such an operation's handler, a write (text
/// 0.4, F-221).
///
/// **What a probe can still reach.** `append$*` reaches every operation of
/// the interface at the address whose name begins with `append`, so an
/// operation a revision not in hand declares (a minor this reader never
/// saw) whose fan-out is allowed would run. A probe reaches nothing
/// outside the address and the interface's `@op` and `state` chunks: a
/// state probe is a read, and a verbatim chunk is never crossed (core
/// §1.3).
pub fn exposure_plan(addr: &Addr, rev: &Revision, guard: &[&Revision]) -> ExposurePlan {
    use zenoh::key_expr::KeyExpr;
    let iface = rev.iface().clone();
    // The revisions guarding, each once by fingerprint: `guard` may hold
    // the one under test too, when it is held offline (review on PR #867).
    let mut seen = std::collections::BTreeSet::new();
    let allowed: Vec<(String, KeyExpr<'static>)> = std::iter::once(&rev)
        .chain(guard.iter())
        .filter(|g| g.iface() == &iface && seen.insert(g.fingerprint().clone()))
        .flat_map(|g| {
            g.contract()
                .resources
                .iter()
                .filter(|r| matches!(&r.body, Body::Operation(op) if op.fanout == Fanout::Allowed))
                .filter_map(|r| {
                    KeyExpr::autocanonize(wildcard_of(addr, &iface, r).join("/"))
                        .ok()
                        .map(|k| (g.fingerprint().to_string(), k))
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let mut probes = Vec::new();
    let mut not_probed = Vec::new();
    for r in &rev.contract().resources {
        let name = zenkey::implementation::resource_name(r);
        let mut chunks = wildcard_of(addr, &iface, r);
        let operation = match (&r.kind, &r.body) {
            (Kind::State, _) => false,
            (Kind::Operation, Body::Operation(op)) if op.fanout == Fanout::Allowed => {
                not_probed.push((
                    name,
                    "fanout = \"allowed\": a call over its wildcard would run it, a write".into(),
                ));
                continue;
            }
            (Kind::Operation, _) => {
                if !r.template.has_params()
                    && let Some(last) = chunks.last_mut()
                {
                    last.push_str("$*");
                }
                true
            }
            _ => continue,
        };
        let selector = chunks.join("/");
        let ke = match KeyExpr::autocanonize(selector.clone()) {
            Ok(k) => k,
            Err(e) => {
                probes.push(Err(format!(
                    "{name}: {selector:?} is no key expression: {e}"
                )));
                continue;
            }
        };
        if operation && let Some((fp, other)) = allowed.iter().find(|(_, a)| a.intersects(&ke)) {
            not_probed.push((
                name,
                format!(
                    "its probe {selector} would reach {other}, an operation whose fanout is \
                     \"allowed\" (revision {fp}), and run it"
                ),
            ));
            continue;
        }
        probes.push(Ok(PlannedProbe {
            resource: name,
            operation,
            selector: ke,
        }));
    }
    (probes, not_probed)
}

/// [`exposure_plan`]'s probes made, then presence again.
async fn standby_suite(
    session: &Session,
    addr: &Addr,
    rev: &Revision,
    guard: &[&Revision],
    timeout: Duration,
    describing: &crate::bus::presence::Describing,
) -> StandbyConform {
    let (planned, not_probed) = exposure_plan(addr, rev, guard);
    let mut probes = Vec::new();
    for p in planned {
        probes.push(match p {
            Ok(p) => exposure_probe(session, p.resource, p.operation, p.selector, timeout).await,
            Err(e) => Err(e),
        });
    }
    let second =
        crate::bus::presence::observe_through(session, &Scope::service(addr), timeout, describing)
            .await
            .map_err(|e| crate::one_line(&e));
    StandbyConform {
        probes,
        not_probed,
        second,
    }
}

async fn exposure_probe(
    session: &Session,
    resource: String,
    operation: bool,
    ke: zenoh::key_expr::KeyExpr<'static>,
    timeout: Duration,
) -> std::result::Result<ExposureProbe, String> {
    let selector = ke.to_string();
    let replies = session
        .get(ke)
        .target(QueryTarget::All)
        .consolidation(ConsolidationMode::None)
        .timeout(timeout)
        .await
        .map_err(|e| format!("GET {selector}: {e}"))?;
    let mut seen = ExposureProbe {
        resource,
        operation,
        selector,
        ..ExposureProbe::default()
    };
    while let Ok(reply) = replies.recv_async().await {
        match reply.replier_id() {
            Some(id) => seen.repliers.push(id.zid().to_string()),
            None => match reply.result() {
                Err(e) => {
                    seen.incomplete = Some(format!(
                        "an error reply no replier sent: {}",
                        String::from_utf8_lossy(&e.payload().to_bytes())
                    ))
                }
                Ok(_) => seen.unattributed += 1,
            },
        }
    }
    Ok(seen)
}

#[cfg(test)]
mod probe_tests {
    use super::*;

    fn revision(name: &str) -> Revision {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../zenkey/tests/contracts")
            .join(format!("{name}.toml"));
        let l = zenkey_model::contract::load_path(&path);
        Revision::from_contract(
            l.contract.unwrap_or_else(|| panic!("{}", l.report)),
            crate::report::ContractSource::File,
        )
    }

    /// The probes planned, by resource, in order.
    fn names(planned: &[std::result::Result<PlannedProbe, String>]) -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = planned
            .iter()
            .flatten()
            .map(|p| (p.resource.clone(), p.selector.to_string()))
            .collect();
        v.sort();
        v
    }

    /// `redundancy.v1` §2.15 (text 0.4, F-221, #862's review): `ledger.v1`
    /// alone probes `append` over `append$*`; with a second revision of the
    /// interface in hand that adds `appendall`, fan-out allowed, the same
    /// probe would run it, so it is never asked, and says why.
    #[test]
    fn a_probe_is_guarded_by_every_revision_in_hand() {
        let addr: Addr = "lab/ledger".parse().unwrap();
        let ledger = revision("ledger.v1");
        let appendall = revision("ledger-appendall.v1");
        let (planned, not_probed) = exposure_plan(&addr, &ledger, &[]);
        assert_eq!(
            names(&planned),
            [
                (
                    "@op/append".to_owned(),
                    "zk2/lab/ledger/ledger.v1/@op/append$*".to_owned()
                ),
                (
                    "state/balance".to_owned(),
                    "zk2/lab/ledger/ledger.v1/state/balance".to_owned()
                ),
            ]
        );
        assert!(not_probed.is_empty(), "{not_probed:?}");
        let (planned, not_probed) = exposure_plan(&addr, &ledger, &[&appendall]);
        assert_eq!(names(&planned).len(), 1, "the state alone: {planned:?}");
        let (name, why) = &not_probed[0];
        assert_eq!(name, "@op/append");
        assert!(why.contains("@op/appendall"), "{why}");
        assert!(why.contains(&appendall.fingerprint().to_string()), "{why}");
        // The revision under test declaring it: `appendall` itself is never
        // probed, and `append`'s probe is guarded by it.
        let (planned, not_probed) = exposure_plan(&addr, &appendall, &[]);
        assert_eq!(names(&planned).len(), 1, "{planned:?}");
        let mut refused: Vec<&str> = not_probed.iter().map(|(n, _)| n.as_str()).collect();
        refused.sort_unstable();
        assert_eq!(refused, ["@op/append", "@op/appendall"]);
    }

    /// The revision under test held offline too guards once, and a reason
    /// names it once (review on PR #867).
    #[test]
    fn a_revision_in_hand_twice_guards_once() {
        let addr: Addr = "lab/ledger".parse().unwrap();
        let appendall = revision("ledger-appendall.v1");
        let (_, not_probed) = exposure_plan(&addr, &appendall, &[&appendall, &appendall]);
        let why = &not_probed
            .iter()
            .find(|(n, _)| n == "@op/append")
            .expect("append not probed")
            .1;
        assert_eq!(
            why.matches(&appendall.fingerprint().to_string()).count(),
            1,
            "{why}"
        );
        assert_eq!(not_probed.len(), 2, "{not_probed:?}");
    }

    #[test]
    fn a_skipped_set_asks_every_case_but_its_own() {
        let s = Skipped::of(&[CaseId::Operation, CaseId::RedundancyStandby]);
        assert!(!s.asks(CaseId::Operation) && !s.asks(CaseId::RedundancyStandby));
        assert!(s.asks(CaseId::FanoutRefused) && s.asks(CaseId::ContractServed));
        assert!(CaseId::ALL.iter().all(|c| Skipped::default().asks(*c)));
        // One bit per case: skipping every case asks none.
        let every = Skipped::of(&CaseId::ALL);
        assert!(CaseId::ALL.iter().all(|c| !every.asks(*c)));
        for c in CaseId::ALL {
            let one = Skipped::of(&[c]);
            assert_eq!(
                CaseId::ALL.iter().filter(|x| !one.asks(**x)).count(),
                1,
                "{c}"
            );
        }
    }
}
