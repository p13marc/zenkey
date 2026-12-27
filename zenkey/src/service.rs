//! A service's life (spec §1.5, §3.3, §8.1–§8.2): declare resources, come
//! up in the order that makes alive ⇒ callable, keep the descriptor
//! current, re-mint the instance id make-before-break, and hold member
//! tokens.
//!
//! ```text
//! ServiceBuilder::new ─ the address resolved: a minted system, once per run
//!        │              (hostid.v1 §2.7); `self.system/<service>` providers
//!        │              spelled out (R1, 0.20). A failure declares nothing.
//!        │
//!        ├─ implement / require / declare_* / expose / unavailable
//!        │
//!        ▼ start()                                          (§8.2)
//!   1. resources: already declared on the builder
//!   2. every required resource exposed; every optional one exposed,
//!      unavailable, or implied absent by a missing capability
//!   3. the descriptor (checked, put, served) and one contract queryable
//!      per implemented interface, none on a first hop
//!   4. the instance token, then the interface tokens: on a first hop
//!      none, every interface tokenless (core §8.1, #982)
//!        │
//!        ▼
//!     Service ─ set_capabilities / new_epoch / new_run / declare_member / cycle_member
//! ```
//!
//! A service implementing either major of health
//! ([`ServiceBuilder::health`], [`ServiceBuilder::health_v1`]) has its
//! status put before step 3, as both texts' §2.3 makes a MUST
//! ([`crate::health`]); one implementing `config.v1` through
//! [`ServiceBuilder::config_v1`] has its view and status put when it
//! declares them, as `config.v1` §2.3 makes a MUST ([`crate::config_v1`]),
//! and one implementing a config contract through
//! [`ServiceBuilder::config_v2`] its record ([`crate::config_v2`]);
//! one implementing `alarms.v1` through [`ServiceBuilder::alarms_v1`] adopts
//! its previous instance's alarms there, putting each again before
//! anything is alive (`alarms.v1` §2.9, [`crate::alarms`]), and one
//! implementing `alarms.v2` through [`ServiceBuilder::alarms`] its
//! records by slot (`alarms.v2` §2.9, [`crate::alarms::v2`]); an author of
//! `desired.v1` documents through [`ServiceBuilder::desired_author`] puts
//! again there what its record keeps (`desired.v1` §2.11), and a target
//! through [`ServiceBuilder::desired_target`] puts its baseline report
//! there, then reads from step 4 on, after the tokens ([`crate::desired`]).
//! One electing its governed interfaces through
//! [`ServiceBuilder::redundancy`] claims at steps 3 and 4, each governed
//! interface marked standby and holding no token, then elects; it takes
//! over in steps 1 to 4's order and steps down in their reverse
//! ([`crate::redundancy`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, RwLock};

use zenkey_model::descriptor::{Cause, Form};
use zenkey_model::grammar::{
    Addr, IfaceId, InstanceId, Key, KindToken, alive_key, contract_key, data_key, instance_key,
    member_key,
};
use zenkey_model::slug::chunk_slug;
use zenkey_model::template::{Bindings, Segment};
use zenoh::Wait;
use zenoh::bytes::Encoding;
use zenoh::key_expr::OwnedKeyExpr;
use zenoh::liveliness::LivelinessToken;
use zenoh::pubsub::Publisher;
use zenoh::query::{Query, Queryable};

use crate::budget::Budget;
use crate::config::ServiceConfig;
use crate::consumer::Consumer;
use crate::descriptor;
use crate::error::{Error, Result, zenoh};
use crate::gate::{Gate, QSlot};
use crate::hostid::{HostIdError, HostIdMinter, Minted};
use crate::implementation::{Implementation, missing_capability, resource_name};
use crate::qos;
use crate::state::{ClockGuard, DEFAULT_WINDOW, Minter, StateWriter, Store};
use crate::telemetry::{Epochs, Meter, Metric, frame_series};
use crate::writer::{EventWriter, Writer};
use zenkey_model::catalog::{Catalog, EPOCH_WITHOUT_CATALOG};
use zenkey_model::contract::Contract;
use zenkey_model::redundancy::Major;
use zenkey_model::telemetry::frames::FieldSeries;

/// One implemented interface, and what this instance does with it.
#[derive(Debug, Clone)]
pub(crate) struct ImplState {
    pub(crate) imp: Implementation,
    /// Resources declared (or exposed for later), by descriptor name.
    pub(crate) exposed: BTreeSet<String>,
    /// Optional resources absent here, by descriptor name (§3.3).
    pub(crate) unavailable: BTreeMap<String, (Cause, Option<String>)>,
    /// Lowered template bounds, keyed `<kind token>/<template>` (§3.3).
    pub(crate) cardinality: BTreeMap<String, u64>,
    /// Each stream, state and event resource's budget (§2.7, #741), keyed
    /// as `cardinality`: shared by every writer of the resource.
    pub(crate) budgets: BTreeMap<String, Arc<Budget>>,
    /// Each metric resource's declaration (`telemetry.v1`, #819), keyed as
    /// `cardinality`: what every writer of it checks.
    pub(crate) metrics: BTreeMap<String, Arc<Metric>>,
    /// Each frame resource's series (`telemetry.v2` §2.16, #983 T3), keyed
    /// as `cardinality`: what every frame writer of it meters.
    pub(crate) series: BTreeMap<String, Arc<[FieldSeries]>>,
    /// A governed interface's gate (`redundancy.v1` §2.4, #841): every
    /// resource of it declared only while the instance serves it.
    pub(crate) gate: Option<Arc<Gate>>,
    /// Its collections, when its contract uses `freshness.v2` and has one:
    /// what its heartbeat covers (#978's F3, [`crate::heartbeat`]).
    pub(crate) heartbeat: Option<Arc<zenkey_model::heartbeat::Layout>>,
}

impl ImplState {
    /// The packed type every writer of `r` seals and admits its records by
    /// (core §7.6), when `r`'s type is one.
    /// Its `time` fields count from `epoch`, the service's catalog's.
    fn packed(
        &self,
        r: &zenkey_model::contract::Resource,
        epoch: i64,
    ) -> Result<Option<crate::writer::PackedType>> {
        crate::writer::PackedType::of(self.imp.contract(), r, epoch)
    }

    /// The frame layout of `r` (core §7.7): its `frame` table over its
    /// packed record type. A resource that is no frame resource is refused.
    fn frame_layout_of(
        &self,
        r: &zenkey_model::contract::Resource,
    ) -> Result<zenkey_model::frame::Layout> {
        zenkey_model::frame::Layout::of_resource(self.imp.contract(), r)
            .map_err(|e| Error::Contract(format!("{}/{}: {e}", r.token, r.template)))?
            .ok_or_else(|| {
                Error::Contract(format!(
                    "{}/{} is no frame resource: write it with a Writer",
                    r.token, r.template
                ))
            })
    }

    /// The budget every writer of `r` keeps (§2.7).
    fn budget(&self, r: &zenkey_model::contract::Resource) -> Option<Arc<Budget>> {
        self.budgets.get(&resource_name(r)).cloned()
    }

    /// The `telemetry.v1` meter of a writer of `r` on the member `values`
    /// binds, for a metric resource.
    fn meter(
        &self,
        r: &zenkey_model::contract::Resource,
        values: &Bindings,
        epochs: &Arc<Epochs>,
    ) -> Option<Meter> {
        let m = self.metrics.get(&resource_name(r))?;
        Some(Meter::new(
            Arc::clone(m),
            Arc::clone(epochs),
            self.imp.iface(),
            values,
        ))
    }
}

/// A role through which data reaches this component (§3.1). Its bindings
/// come from the configuration (R1).
#[derive(Debug, Clone)]
pub(crate) struct Role {
    pub(crate) role: String,
    pub(crate) interface: IfaceId,
    /// The contract that declares it, or `None` for the component's
    /// manifest (§3.3).
    pub(crate) declared_by: Option<IfaceId>,
    pub(crate) optional: bool,
}

/// A service being declared. Nothing is visible on the bus as alive until
/// [`ServiceBuilder::start`].
pub struct ServiceBuilder {
    session: zenoh::Session,
    /// Its `self.system` providers spelled out (R1, 0.20) once the address
    /// is resolved.
    config: ServiceConfig,
    /// The address, resolved once when the builder is made (`hostid.v1`
    /// §2.7), or why it could not be: then nothing is declared, and
    /// [`ServiceBuilder::start`] returns why.
    addr: std::result::Result<Addr, Arc<HostIdError>>,
    /// How the system was minted, for a minted address (§2.8).
    minted: Option<Minted>,
    /// The host name a minted system states as `meta.host` (§2.13).
    host: Option<String>,
    instance: InstanceId,
    /// The epochs its metric writers write (`telemetry.v1` §2.9), the
    /// instance id first.
    epochs: Arc<Epochs>,
    impls: Vec<ImplState>,
    roles: Vec<Role>,
    /// Shared with its operation servers (O3, #621).
    ops: Arc<crate::operation::Availability>,
    minter: Arc<Minter>,
    store: Arc<Store>,
    /// Interfaces whose state this service answers GETs for (S2).
    state_ifaces: BTreeSet<IfaceId>,
    /// Set when the service closes, and dropped with it: its state
    /// writers' refreshers stop on either (`freshness.v1` §2.4).
    closed: tokio::sync::watch::Sender<bool>,
    /// `health.v2`, once [`ServiceBuilder::health`] implemented it, or
    /// `health.v1`, once [`ServiceBuilder::health_v1`] did.
    pub(crate) health: Option<crate::health::Health>,
    /// `config.v1`, once [`ServiceBuilder::config_v1`] implemented it.
    pub(crate) config_v1: Option<crate::config_v1::Configuration>,
    /// `config.v2`, once [`ServiceBuilder::config_v2`] implemented it.
    pub(crate) config_v2: Option<crate::config_v2::Configuration>,
    /// `alarms.v1`, once [`ServiceBuilder::alarms_v1`] implemented it.
    pub(crate) alarms_v1: Option<crate::alarms::Alarms>,
    /// `alarms.v2`, once [`ServiceBuilder::alarms`] implemented it.
    pub(crate) alarms_v2: Option<crate::alarms::v2::Alarms>,
    /// `desired.v1`'s desired resources this service authors.
    pub(crate) desired_authors: Vec<crate::desired::Author>,
    /// `desired.v1`'s roles this service holds as a target.
    pub(crate) desired_targets: Vec<crate::desired::Target>,
    /// Why a role was refused at its declaration (`desired.v1` §2.1, text
    /// 0.7, F-224): [`ServiceBuilder::start`] then refuses to start, as
    /// §8.2 step 2 refuses an invalid declaration, so a service never
    /// starts without the role it was given.
    pub(crate) refused: Vec<String>,
    /// `redundancy.v1`, once [`ServiceBuilder::redundancy`] configured it.
    redundancy: Option<crate::redundancy::Redundancy>,
    /// `arbitration.v1`'s roles (#909): each the revision of its required
    /// interface the consumer holds (§2.3), which [`ServiceBuilder::start`]
    /// reads the declaration over.
    arbitrated: BTreeMap<String, Arc<zenkey_model::contract::Contract>>,
    /// The deployment catalog it was given (core §8.6), once
    /// [`ServiceBuilder::catalog`] gave it one.
    catalog: Option<Arc<Catalog>>,
}

/// Why a second configuration is refused (`config.v2` §1).
const ONE_CONFIGURATION: &str = "an instance implements config.v1's standard contract or a config contract, never \
     both: it has one configuration (config.v2 §1)";

/// Why a profile's owner the runtime implements is refused on a governed
/// interface (`redundancy.v1` §2.4, #841; `redundancy.v2` §2.4, which keeps
/// it): it writes its keys before the instance is elected, at its start or
/// its re-mint, and outside the gate a standby's writes go through, so a
/// standby would write them.
fn not_elected(what: &str, iface: &IfaceId, major: Option<Major>) -> String {
    let major = major.unwrap_or(Major::V1);
    format!(
        "{what} on {iface}, which {major} governs: it writes the interface's keys before \
         any election and outside its gate, so a standby would write them; not at this version \
         ({major} §2.4)"
    )
}

/// The major of `redundancy` that governs `c`'s interface, if either does
/// (`redundancy.v2` §2.2): `None` where its `uses` lists neither.
fn governing(c: &Contract) -> Option<Major> {
    zenkey_model::redundancy::Major::of(&c.uses)
}

fn mint() -> InstanceId {
    InstanceId::from_u64(rand::random())
}

/// Says how a service's system was minted, at every start (`hostid.v1`
/// §2.6): an ephemeral one as a warning, with every path tried.
fn log_minted(addr: &Addr, m: &Minted) {
    let trail = crate::hostid::Trail(m.trail());
    if m.is_ephemeral() {
        tracing::warn!(
            address = %addr,
            inputs = %trail,
            "hostid.v1: this system is EPHEMERAL: no input gave an id and the shared file \
             was not created, so it lives for this run only and another start mints another \
             (hostid.v1 §2.6)"
        );
    } else {
        tracing::info!(
            address = %addr,
            from = m.source().unwrap_or("?"),
            inputs = %trail,
            "hostid.v1: the system is minted from this host's id"
        );
    }
}

/// `health.v2` §2.3: an instance has one status, so an owner MUST NOT
/// implement `health.v1` and `health.v2` in one instance. Refuses `iface`
/// where it is one major and `impls` holds the other.
fn other_health_major(impls: &[ImplState], iface: &IfaceId) -> Result<()> {
    use zenkey_model::health::Major;
    let Some(major) = Major::named(&iface.to_string()) else {
        return Ok(());
    };
    let held = impls
        .iter()
        .filter_map(|s| Major::named(&s.imp.iface().to_string()))
        .find(|m| *m != major);
    match held {
        Some(other) => Err(Error::Contract(format!(
            "{iface}: this service implements {} already, and an instance implements one major \
             of health, never both (health.v2 §2.3)",
            other.iface()
        ))),
        None => Ok(()),
    }
}

/// `alarms.v2` §2.1: an instance has one set of alarms, so an owner MUST
/// NOT implement `alarms.v1` and `alarms.v2` in one instance. Refuses
/// `iface` where it is one major and `impls` holds the other.
fn other_alarms_major(impls: &[ImplState], iface: &IfaceId) -> Result<()> {
    use zenkey_model::alarms::Major;
    let Some(major) = Major::named(&iface.to_string()) else {
        return Ok(());
    };
    let held = impls
        .iter()
        .filter_map(|s| Major::named(&s.imp.iface().to_string()))
        .find(|m| *m != major);
    match held {
        Some(other) => Err(Error::Contract(format!(
            "{iface}: this service implements {} already, and an instance implements one major \
             of alarms, never both (alarms.v2 §2.1)",
            other.iface()
        ))),
        None => Ok(()),
    }
}

/// Finds the state of `iface`.
fn find<'s>(impls: &'s [ImplState], iface: &IfaceId) -> Result<&'s ImplState> {
    impls
        .iter()
        .find(|s| s.imp.iface() == iface)
        .ok_or_else(|| Error::NotImplemented(iface.clone()))
}

fn find_mut<'s>(impls: &'s mut [ImplState], iface: &IfaceId) -> Result<&'s mut ImplState> {
    impls
        .iter_mut()
        .find(|s| s.imp.iface() == iface)
        .ok_or_else(|| Error::NotImplemented(iface.clone()))
}

/// The exposed collections of `s`'s interface of kind token `token` its
/// state queryable over `root` answers (core §4.2, "Answering a state
/// GET"; #977's E3): each `state` or `@state` resource, its index among its
/// token's, its snapshot key, its tag, and whether it is a per-key
/// resource, a state §4.3's table lists (`freshness.v1`'s horizon, a
/// `desired.v1` desired resource, a metric resource, every state of an
/// interface `redundancy.v1` governs), or one with a horizon under
/// `freshness.v2`. A `desired.v2` desired resource is no per-key resource
/// (core 0.112), nor a state of an interface `redundancy.v2` governs (core
/// 0.119, `redundancy.v2` §2.6).
fn answered(
    s: &ImplState,
    token: KindToken,
    root: &str,
    epoch: i64,
) -> Result<Vec<crate::state::Answered>> {
    use zenkey_model::template::Segment;
    let c = s.imp.contract();
    let v2 = zenkey_model::freshness::uses_v2(c);
    let mut out = Vec::new();
    for r in c.resources.iter().filter(|r| r.token == token) {
        let name = resource_name(r);
        if !s.exposed.contains(&name) {
            continue;
        }
        let Some(coll) = zenkey_model::collection::coll_of(c, r) else {
            continue;
        };
        let horizon = matches!(
            zenkey_model::freshness::horizon_of(r),
            zenkey_model::freshness::Horizon::Within(_)
        );
        // Core 0.112: a desired resource of a revision that uses
        // `desired.v2` is answered by snapshot (`desired.v2` §2.4).
        let desired = !zenkey_model::desired::v2::uses_v2(c)
            && matches!(
                zenkey_model::desired::declaration_of(r),
                zenkey_model::desired::Declaration::Declared(_)
            );
        // redundancy.v1 §2.10: every state of a governed interface is per
        // key; a `redundancy.v2` one's is answered by snapshot (v2 §2.6).
        let governed_per_key = s.gate.is_some() && governing(c) == Some(Major::V1);
        let per_key =
            (horizon && !v2) || desired || s.metrics.contains_key(&name) || governed_per_key;
        let chunks: Vec<&str> = r
            .template
            .segments()
            .iter()
            .map(|g| match g {
                Segment::Literal(l) => l.as_str(),
                Segment::Param(_) => "*",
                Segment::Rest(_) => "**",
            })
            .collect();
        let pattern =
            OwnedKeyExpr::try_from(format!("{root}/{}", chunks.join("/"))).map_err(zenoh)?;
        out.push(crate::state::Answered {
            root: root.to_owned(),
            template: r.template.clone(),
            pattern,
            snapshot_key: zenkey_model::collection::snapshot_prefix(&r.template)
                .map(|p| format!("{root}/{}", p.join("/"))),
            coll,
            tag: s
                .packed(r, epoch)
                .ok()
                .flatten()
                .map_or(zenkey_model::wire::Tag::NONE, |p| p.tag()),
            per_key,
            horizon: horizon && v2,
            epoch,
            // Only a `desired.v2` desired resource's GETs are kept, for
            // its author's `reads` (review of #1156).
            reads: zenkey_model::desired::v2::uses_v2(c)
                && r.annotations
                    .contains_key(zenkey_model::desired::TARGET_PARAM),
        });
    }
    Ok(out)
}

impl ServiceBuilder {
    /// Starts declaring the service `config.address` on `session`, with a
    /// freshly minted instance id (§1.5).
    ///
    /// A minted address (`@hostid.v1/<service>`) is resolved here, through
    /// the process's minter ([`HostIdMinter::global`]): at most once per
    /// run (`hostid.v1` §2.7), and before anything is declared. When it
    /// cannot be, every method that needs the address returns why, and so
    /// does [`ServiceBuilder::start`]: the service declares nothing (§2.6).
    /// [`ServiceConfig::resolve`] mints the same system before the session
    /// opens, where the caller can.
    #[must_use]
    pub fn new(session: &zenoh::Session, config: ServiceConfig) -> Self {
        Self::with_hostid(session, config, HostIdMinter::global())
    }

    /// As [`ServiceBuilder::new`], minting through `hostid` instead of the
    /// process's minter: a test's, on a root of its own.
    #[must_use]
    pub fn with_hostid(
        session: &zenoh::Session,
        mut config: ServiceConfig,
        hostid: &HostIdMinter,
    ) -> Self {
        let window = config
            .tombstone_window_s
            .map_or(DEFAULT_WINDOW, std::time::Duration::from_secs);
        let page_bytes = config
            .snapshot_page_bytes
            .unwrap_or(crate::state::DEFAULT_PAGE_BYTES);
        let (addr, minted) = match config.resolve_with(hostid) {
            Ok(r) => (Ok(r.address), r.minted),
            Err(e) => (Err(Arc::new(e)), None),
        };
        if let Ok(a) = &addr {
            // R1 (0.20): `self.system/<service>`, resolved once, as the
            // address is.
            for b in config.bindings.values_mut() {
                *b = b.resolved(&a.system);
            }
        }
        if let (Ok(a), Some(m)) = (&addr, &minted) {
            log_minted(a, m);
        }
        let host = minted.as_ref().and_then(|_| crate::hostid::hostname());
        let instance = mint();
        Self {
            session: session.clone(),
            config,
            addr,
            minted,
            host,
            epochs: Epochs::new(instance.clone()),
            instance,
            impls: Vec::new(),
            roles: Vec::new(),
            ops: Arc::default(),
            minter: Arc::new(Minter::new(session)),
            store: Arc::new(Store::new(window, page_bytes)),
            state_ifaces: BTreeSet::new(),
            closed: tokio::sync::watch::Sender::new(false),
            health: None,
            config_v1: None,
            config_v2: None,
            alarms_v1: None,
            alarms_v2: None,
            desired_authors: Vec::new(),
            desired_targets: Vec::new(),
            arbitrated: BTreeMap::new(),
            refused: Vec::new(),
            redundancy: None,
            catalog: None,
        }
    }

    /// Gives the service the deployment catalog it writes under (core
    /// §8.6): its descriptor states the catalog's id (§3.3), and its packed
    /// records' `time` fields count from the catalog's epoch, where they
    /// count from 0 without one (§7.6). Its consumers read under the same
    /// epoch, the deployment's word. Refused once a resource is exposed,
    /// since a writer counts its times from the epoch it was declared
    /// under, and refused when it was given one already.
    pub fn catalog(&mut self, catalog: Catalog) -> Result<&mut Self> {
        if let Some(held) = &self.catalog {
            return Err(Error::Contract(format!(
                "the service was given catalog {} already: a service writes under one (core §8.6)",
                held.id()
            )));
        }
        if self.impls.iter().any(|s| !s.exposed.is_empty()) {
            return Err(Error::Contract(format!(
                "catalog {}: given after a resource was exposed, whose writers count their \
                 `time` fields from the epoch they were declared under: give the catalog first \
                 (core §8.6)",
                catalog.id()
            )));
        }
        self.catalog = Some(Arc::new(catalog));
        Ok(self)
    }

    /// The deployment catalog it was given, if any (core §8.6).
    pub(crate) fn catalog_held(&self) -> Option<&Catalog> {
        self.catalog.as_deref()
    }

    /// The deployment epoch its `time` fields count from, in seconds: its
    /// catalog's, else 0 (core §7.6, §8.6).
    #[must_use]
    pub fn deployment_epoch(&self) -> i64 {
        self.catalog
            .as_ref()
            .map_or(EPOCH_WITHOUT_CATALOG, |c| c.epoch())
    }

    /// Takes part in `redundancy`'s election for every governed interface
    /// this service implements, now or later ([`crate::redundancy`], #841,
    /// #987's N2): an interface whose contract lists `redundancy.v1` or
    /// `redundancy.v2` in `uses`. [`ServiceBuilder::start`] then claims
    /// (its descriptor marks each governed interface standby, its instance
    /// token), and elects on `startup`'s sessions: the instance serves an
    /// interface only once elected, and stands by otherwise, declaring
    /// none of its resources and writing none of its keys. The handle
    /// returned says each interface's role.
    ///
    /// Refused when it is configured already, when this service's session
    /// runs without timestamping and implements a `redundancy.v1`
    /// interface (v1 §2.10: a candidate's session stamps every write,
    /// F-467; [`ServiceBuilder::start`] refuses one implemented after; a
    /// `redundancy.v2` candidate's session runs as any owner's, v2 §2.10),
    /// when `startup`'s reader is this service's session or
    /// a watch session, or its watch is the service's session or the reader
    /// (§2.5 step 1, §2.7; text 0.2, F-204). A governed interface without
    /// it is refused at start.
    pub fn redundancy(
        &mut self,
        startup: crate::redundancy::RedundancyStartup,
    ) -> Result<crate::redundancy::Redundancy> {
        if self.redundancy.is_some() {
            return Err(Error::Contract(
                "redundancy.v1 is configured twice on this service".to_owned(),
            ));
        }
        let governs_v1 = self
            .impls
            .iter()
            .any(|s| governing(s.imp.contract()) == Some(Major::V1));
        crate::redundancy::stamps_for_v1(&self.session, governs_v1)?;
        let r = crate::redundancy::Redundancy::new(&self.session, startup)?;
        self.redundancy = Some(r.clone());
        Ok(r)
    }

    /// Holds `role` as an arbitrated role (`arbitration.v1`, #909,
    /// [`crate::arbitration`]), compiled against `required`, the revision
    /// of its required interface the consumer holds (§2.3, core R4):
    /// [`ServiceBuilder::start`] reads the role's declaration over it, and
    /// refuses to start when it is invalid (§2.2), nothing declared. The
    /// consumer arbitrates once the service runs:
    /// [`Service::consumer`] on the same revision, then
    /// [`crate::consumer::Consumer::arbitrate`].
    ///
    /// Refused for a role this service does not hold, one another
    /// interface's revision is given for, one a component's manifest
    /// declares (§2.2's `manifest_role`: 1.0 arbitrates contracts' roles
    /// only), and one carrying no `arbitration.policy`. A role carrying one
    /// that is not given here is still checked at start, by §2.2's checks 1
    /// to 5, which need no revision.
    ///
    /// **Checked here, at once** (text 0.3, F-274): the declaration is read
    /// over `required` and the role's parameter bindings as configured, and
    /// an invalid one is refused here with the error
    /// [`ServiceBuilder::start`] would give, `not started: <address>: role
    /// …: arbitration.v1 invalid: <reason>…` (`Error::NotExposed`). So a
    /// caller that puts a state's value before its tokens (core §8.2,
    /// "State values") calls this first, and puts nothing of an instance
    /// that never starts (§2.2: "nothing of the instance is declared or
    /// put"). [`ServiceBuilder::start`] reads it again.
    pub fn arbitrate(
        &mut self,
        role: &str,
        required: Arc<zenkey_model::contract::Contract>,
    ) -> Result<&mut Self> {
        let r = self
            .roles
            .iter()
            .find(|r| r.role == role)
            .ok_or_else(|| Error::Contract(format!("this service has no role {role:?}")))?;
        if r.interface != required.iface {
            return Err(Error::Contract(format!(
                "role {role:?} requires {}, not {}",
                r.interface, required.iface
            )));
        }
        let Some(by) = r.declared_by.as_ref() else {
            return Err(Error::Contract(format!(
                "role {role:?}: arbitration.v1 {}",
                crate::arbitration::invalid_words(&[crate::arbitration::Invalid::ManifestRole])
            )));
        };
        let carries = find(&self.impls, by)?
            .imp
            .contract()
            .requires
            .get(role)
            .is_some_and(|req| {
                req.annotations
                    .contains_key(zenkey_model::arbitration::POLICY)
            });
        if !carries {
            return Err(Error::Contract(format!(
                "role {role:?} carries no arbitration.policy in {by}: it is not arbitrated \
                 (arbitration.v1 §2.2)"
            )));
        }
        let addr = self.address()?;
        check_role(r, &self.impls, &self.config, Some(&required), addr)?;
        self.arbitrated.insert(role.to_owned(), required);
        Ok(self)
    }

    /// A test's hook: the instance id this service comes up with, in place
    /// of the one minted (core §1.5 mints one at every start, which a
    /// deployment never chooses). `redundancy.v1`'s scenarios order their
    /// instances by it (`spec/profiles/redundancy/scenarios.md`).
    #[doc(hidden)]
    pub fn set_instance_id(&mut self, id: InstanceId) -> &mut Self {
        self.epochs.set_instance(id.clone());
        self.instance = id;
        self
    }

    /// A governed interface's gate, when `iface` is governed and
    /// implemented.
    pub(crate) fn gate_of(&self, iface: &IfaceId) -> Option<Arc<Gate>> {
        find(&self.impls, iface).ok().and_then(|s| s.gate.clone())
    }

    /// The major of `redundancy` governing `iface`, when it is implemented
    /// and governed by either (`redundancy.v2` §2.2).
    fn governing_of(&self, iface: &IfaceId) -> Option<Major> {
        find(&self.impls, iface)
            .ok()
            .and_then(|s| governing(s.imp.contract()))
    }

    /// Refuses a raw zenoh declaration on a governed interface, which the
    /// runtime could not undeclare while it stands by (`redundancy.v1`
    /// §2.4, which `redundancy.v2` keeps).
    fn not_governed(&self, iface: &IfaceId, what: &str) -> Result<()> {
        if self.gate_of(iface).is_some() {
            let major = self.governing_of(iface).unwrap_or(Major::V1);
            return Err(Error::Contract(format!(
                "{iface} is governed by {major}: declare its {what} through the runtime's \
                 writers and servers, which a standby holds undeclared ({major} §2.4)"
            )));
        }
        Ok(())
    }

    /// Implements `health.v2`, its standard contract embedded
    /// ([`crate::health`]): the status's writer is declared, the checks'
    /// template exposed and the faults' writer declared, and the handle
    /// returned puts them as packed records, on change only. Their words
    /// are written by the profile's tables and by the tables the service's
    /// own contracts declare (`health.reasons`, `health.details`,
    /// `health.codes`; §2.10), whichever side of this call they are
    /// implemented on. [`ServiceBuilder::start`] puts the status before
    /// step 3, `unknown` with the reason `starting` unless
    /// [`crate::health::Health::set_status`] put one first (§2.3), and with
    /// a clock reference configured publishes one `clock_ahead` fault per
    /// hold of the clock guard (§2.5); the heartbeat covering `health.v2`
    /// carries the ahead time meanwhile (`freshness.v2` §2.10).
    ///
    /// Give the deployment catalog first ([`ServiceBuilder::catalog`]): the
    /// records' times count from its epoch, and from 1970 with none.
    /// Refused when the service implements `health.v2` already, and when it
    /// implements `health.v1` ([`ServiceBuilder::health_v1`]): an owner MUST
    /// NOT implement both majors in one instance (§2.3).
    pub async fn health(&mut self) -> Result<crate::health::Health> {
        self.health_with(crate::health::v2::implementation()).await
    }

    /// [`ServiceBuilder::health`] on `imp`, another revision of
    /// `health.v2` (R4): its resources the standard's, and its
    /// `freshness.ttl_s` the horizon the heartbeat covering it confirms the
    /// status within (`freshness.v2` §2.4). A later minor, or a test's copy
    /// with a short horizon (the scenarios' conventions). Refused as
    /// [`ServiceBuilder::health`] is, and when `imp` is not `health.v2`.
    pub async fn health_with(&mut self, imp: Implementation) -> Result<crate::health::Health> {
        self.health_of(crate::health::Major::V2, imp).await
    }

    /// Implements `health.v1`, the first major, its standard contract
    /// embedded, in place of `health.v2`: the same handle, its status,
    /// checks and faults put as JSON. For an owner whose readers know that
    /// major alone. [`ServiceBuilder::start`] puts the status before step 3,
    /// `UNSPECIFIED` with reason `"starting"` unless
    /// [`crate::health::Health::set_status`] put one first (§2.3), and with
    /// a clock reference configured, reports a clock ahead as `clock_ahead`
    /// faults (§2.5). Refused when the service implements `health.v1`
    /// already, and when it implements `health.v2`: an instance has one
    /// status (`health.v2` §2.3).
    pub async fn health_v1(&mut self) -> Result<crate::health::Health> {
        self.health_v1_with(crate::health::implementation()).await
    }

    /// [`ServiceBuilder::health_v1`] on `imp`, another revision of
    /// `health.v1`, as [`ServiceBuilder::health_with`] is of `health.v2`:
    /// its `freshness.ttl_s` is the heartbeat's horizon, and the period of
    /// the `clock_ahead` fault with it. Refused as
    /// [`ServiceBuilder::health_v1`] is, and when `imp` is not `health.v1`.
    pub async fn health_v1_with(&mut self, imp: Implementation) -> Result<crate::health::Health> {
        self.health_of(crate::health::Major::V1, imp).await
    }

    /// [`ServiceBuilder::health`], by its major's name.
    pub async fn health_v2(&mut self) -> Result<crate::health::Health> {
        self.health().await
    }

    /// [`ServiceBuilder::health_with`], by its major's name.
    pub async fn health_v2_with(&mut self, imp: Implementation) -> Result<crate::health::Health> {
        self.health_with(imp).await
    }

    async fn health_of(
        &mut self,
        major: crate::health::Major,
        imp: Implementation,
    ) -> Result<crate::health::Health> {
        let iface: IfaceId = major.iface().parse().expect("an interface id");
        if *imp.iface() != iface {
            return Err(Error::Contract(format!(
                "{} is not {iface}: a health owner implements a revision of its major",
                imp.iface()
            )));
        }
        other_health_major(&self.impls, &iface)?;
        if self.health.is_some() || self.implements(&iface) {
            return Err(Error::Duplicate(iface));
        }
        crate::health::Health::declare(self, major, imp).await
    }

    /// `health.v2` §2.10: the instance's own tables of words, the one
    /// table of each kind among the contracts implemented so far.
    pub(crate) fn health_tables(&self) -> crate::health::v2::InstanceTables {
        let held: Vec<crate::health::v2::Tables> = self
            .impls
            .iter()
            .map(|s| crate::health::v2::Tables::of(s.imp.contract()))
            .collect();
        crate::health::v2::Tables::of_instance(&held)
    }

    /// Implements `config.v1`, its standard contract embedded
    /// ([`crate::config_v1`]): the owner starts from `startup`, never from
    /// a runtime change of an earlier instance (§2.12), and configures
    /// `device`. The view and the status are put here, so before step 4
    /// (§2.3); `set/{group}` is served over the template, `confirm`,
    /// `cancel` and `extend` on their keys, and `persist` with a persisted
    /// layer, else listed unavailable with cause `config` (§2.13). The
    /// deadline timer runs until the service closes. Refused when the
    /// service implements `config.v1` already, or when `startup` is not one
    /// an owner can start from (a floor of 0, more than 16 groups, a layer
    /// naming an undeclared parameter, …).
    pub async fn config_v1(
        &mut self,
        startup: crate::config_v1::Startup,
        device: Arc<dyn crate::config_v1::Device>,
    ) -> Result<crate::config_v1::Configuration> {
        self.config_v1_with(crate::config_v1::implementation(), startup, device)
            .await
    }

    /// [`ServiceBuilder::config_v1`] on `imp`, another revision of
    /// `config.v1` (R4): its resources the standard's, and its
    /// `freshness.ttl_s` the horizon the heartbeat confirms the view and
    /// the status within (`freshness.v2` §2.4). A later minor, or a
    /// test's copy with a short horizon (the scenarios' conventions).
    /// Refused as [`ServiceBuilder::config_v1`] is, and when `imp` is not
    /// `config.v1`.
    pub async fn config_v1_with(
        &mut self,
        imp: Implementation,
        startup: crate::config_v1::Startup,
        device: Arc<dyn crate::config_v1::Device>,
    ) -> Result<crate::config_v1::Configuration> {
        let iface = crate::config_v1::iface();
        if *imp.iface() != iface {
            return Err(Error::Contract(format!(
                "{} is not {iface}: a config.v1 owner implements a revision of it",
                imp.iface()
            )));
        }
        if self.config_v1.is_some() || self.implements(&iface) {
            return Err(Error::Duplicate(iface));
        }
        if self.config_v2.is_some() {
            return Err(Error::Contract(ONE_CONFIGURATION.to_owned()));
        }
        crate::config_v1::Configuration::declare(self, imp, startup, device).await
    }

    /// Implements `config.v2` over the service's config contract, which
    /// the builder implements already ([`crate::config_v2`]): the one
    /// interface whose contract lists `config.v2` in `uses` (§2.1), its
    /// contract linted (§2.2). The owner starts from `startup`, never from a
    /// runtime change of an earlier instance (§2.12), and configures
    /// `device`, `config.v1`'s [`crate::config_v1::Device`]. The record is
    /// put here, so before step 4 (§2.3); each settable group's `set/<g>` is
    /// served, `confirm`, `cancel` and `extend`, and `persist` with a
    /// persisted layer, else listed unavailable with cause `config`
    /// (§2.13). The timer runs until the service closes. Its instance
    /// number is the run taken here, so a run store
    /// ([`ServiceBuilder::run_store`]) is given before. Refused when the
    /// service implements no config contract or two, `config.v2` already
    /// or `config.v1` (one configuration, §1), when the contract does not
    /// lint, when `startup.device_schema` differs from it (Appendix B), or
    /// when `startup` is not one an owner can start from.
    pub async fn config_v2(
        &mut self,
        startup: crate::config_v2::Startup,
        device: Arc<dyn crate::config_v1::Device>,
    ) -> Result<crate::config_v2::Configuration> {
        if let Some(c) = &self.config_v2 {
            return Err(Error::Duplicate(c.iface().clone()));
        }
        if self.config_v1.is_some() || self.implements(&crate::config_v1::iface()) {
            return Err(Error::Contract(ONE_CONFIGURATION.to_owned()));
        }
        crate::config_v2::Configuration::declare(self, startup, device).await
    }

    /// Implements `alarms.v2`, its standard contract embedded
    /// ([`crate::alarms::v2`]): the templates `state/alarms/{slot}` and
    /// `state/words/{slot}` are exposed and their GETs served, `startup`'s
    /// bound applied, and the previous instance's alarms adopted from
    /// `startup`'s record by slot, each put again before this returns, so
    /// before any GET is answered and before the instance token (§2.9). The
    /// handle returned raises, refreshes and resolves the alarms, each one
    /// packed record on its slot, written by the table the service's own
    /// contracts declare (`alarms.rules`, §4) or by words; each firing one
    /// is confirmed every 427.5 s by the heartbeat covering `alarms.v2`
    /// (§2.7).
    ///
    /// Implement the contract that holds the table first, and give the
    /// deployment catalog first ([`ServiceBuilder::catalog`]): adoption
    /// writes by the table in force here, and the records' times count from
    /// the catalog's epoch, and from 1970 with none. Refused when the
    /// service implements `alarms.v2` already, and when it implements
    /// `alarms.v1` ([`ServiceBuilder::alarms_v1`]): an owner MUST NOT
    /// implement both majors in one instance (§2.1).
    pub async fn alarms(
        &mut self,
        startup: crate::alarms::v2::Startup,
    ) -> Result<crate::alarms::v2::Alarms> {
        self.alarms_with(crate::alarms::v2::implementation(), startup)
            .await
    }

    /// [`ServiceBuilder::alarms`] on `imp`, another revision of `alarms.v2`
    /// (R4): its `state/alarms/{slot}` must be a packed state with a
    /// horizon, and its `state/words/{slot}` a JSON state. Its
    /// `freshness.ttl_s` sets the confirmation period and §2.5's refresh
    /// window, half of it. A later minor, or a test's copy with a short
    /// horizon.
    pub async fn alarms_with(
        &mut self,
        imp: Implementation,
        startup: crate::alarms::v2::Startup,
    ) -> Result<crate::alarms::v2::Alarms> {
        let iface = crate::alarms::v2::iface();
        other_alarms_major(&self.impls, &iface)?;
        if self.alarms_v2.is_some() || self.implements(&iface) {
            return Err(Error::Duplicate(iface));
        }
        if zenkey_model::redundancy::is_governed(imp.contract()) {
            return Err(Error::Contract(not_elected(
                "alarms.v2's owner",
                &iface,
                governing(imp.contract()),
            )));
        }
        crate::alarms::v2::Alarms::declare(self, imp, startup).await
    }

    /// Implements `alarms.v1`, the first major, its standard contract
    /// embedded ([`crate::alarms`]), in place of `alarms.v2`: the template
    /// `state/alarms/{alert_key}` is exposed and its GETs served, `startup`'s
    /// bound applied, and the previous instance's alarms adopted from
    /// `startup`'s record, else its archive, each put again before this
    /// returns, so before any GET is answered and before the instance token
    /// (§2.9). The handle returned raises, refreshes and resolves the
    /// alarms; each firing one is confirmed every 427.5 s (§2.7). For an
    /// owner whose readers know that major alone. Refused when the service
    /// implements `alarms.v1` already, and when it implements `alarms.v2`.
    pub async fn alarms_v1(
        &mut self,
        startup: crate::alarms::Startup,
    ) -> Result<crate::alarms::Alarms> {
        self.alarms_v1_with(crate::alarms::implementation(), startup)
            .await
    }

    /// [`ServiceBuilder::alarms_v1`] on `imp`, another revision of
    /// `alarms.v1`: its `state/alarms/{alert_key}` must be a JSON state, and
    /// its `freshness.ttl_s` sets the confirmation period, half of it with
    /// the refresher's lead (`freshness.v1` §2.4). A later minor, or a
    /// test's copy with a short horizon. Refused when the service implements
    /// `alarms.v2`: an instance implements one major (`alarms.v2` §2.1).
    pub async fn alarms_v1_with(
        &mut self,
        imp: Implementation,
        startup: crate::alarms::Startup,
    ) -> Result<crate::alarms::Alarms> {
        let iface = crate::alarms::iface();
        other_alarms_major(&self.impls, &iface)?;
        if self.alarms_v1.is_some() || self.implements(&iface) {
            return Err(Error::Duplicate(iface));
        }
        if zenkey_model::redundancy::is_governed(imp.contract()) {
            return Err(Error::Contract(not_elected(
                "alarms.v1's owner",
                &iface,
                governing(imp.contract()),
            )));
        }
        crate::alarms::Alarms::declare(self, imp, startup).await
    }

    /// [`ServiceBuilder::alarms`], by its major's name.
    pub async fn alarms_v2(
        &mut self,
        startup: crate::alarms::v2::Startup,
    ) -> Result<crate::alarms::v2::Alarms> {
        self.alarms(startup).await
    }

    /// [`ServiceBuilder::alarms_with`], by its major's name.
    pub async fn alarms_v2_with(
        &mut self,
        imp: Implementation,
        startup: crate::alarms::v2::Startup,
    ) -> Result<crate::alarms::v2::Alarms> {
        self.alarms_with(imp, startup).await
    }

    /// `alarms.v2` §4: the instance's table of rules, the one
    /// `alarms.rules` among the contracts implemented so far, none where
    /// none holds one or two hold two different lists.
    pub(crate) fn alarms_table(&self) -> Option<Vec<zenkey_model::alarms::v2::Rule>> {
        let held: Vec<Option<Vec<zenkey_model::alarms::v2::Rule>>> = self
            .impls
            .iter()
            .map(|s| zenkey_model::alarms::v2::table_of(s.imp.contract()))
            .collect();
        zenkey_model::alarms::v2::instance_table(held.iter().map(Option::as_deref))
            .table()
            .map(<[_]>::to_vec)
    }

    /// Authors the desired resource `resource` (`state/<template>`) of
    /// `iface`, which this service implements ([`crate::desired`],
    /// `desired.v1` §2.11): the resource exposed and its GETs served, then
    /// the previous instance's documents and deletes taken over from
    /// `startup`'s record, else its archive, and put again before this
    /// returns ([`crate::desired::Pace::All`]), so before the instance token.
    /// The handle returned puts a document only on a content change, and
    /// deletes. Refused for a resource whose `desired.target_param` is not
    /// a valid declaration (§2.2).
    pub async fn desired_author(
        &mut self,
        iface: &IfaceId,
        resource: &str,
        startup: crate::desired::AuthorStartup,
    ) -> Result<crate::desired::Author> {
        if self
            .desired_authors
            .iter()
            .any(|a| a.iface() == iface && a.resource() == resource)
        {
            return Err(Error::Contract(format!(
                "{iface} {resource:?} is authored twice (desired.v1 §2.11)"
            )));
        }
        if self.gate_of(iface).is_some() {
            return Err(Error::Contract(not_elected(
                "a desired.v1 author",
                iface,
                self.governing_of(iface),
            )));
        }
        crate::desired::Author::declare(self, iface, resource, startup).await
    }

    /// Holds the role `role` as a target of `author`'s desired resource
    /// `resource` (`state/<template>`; [`crate::desired`], `desired.v1`
    /// §2.5–§2.10): `author` is the required interface's implementation the
    /// target is compiled against (R4), its bundle what documents are
    /// decoded and checked by. The role's configured binding gives the
    /// slice's key (§2.3); an optional role left unbound is the kill switch
    /// (§2.12). The report is put here, at `report`, before the tokens; the
    /// target reads from [`ServiceBuilder::start`] on, after the tokens, and
    /// acts on `handler`. Refused for a role this service does not hold, an
    /// invalid declaration or binding, or a watch session that is this
    /// service's own.
    pub async fn desired_target(
        &mut self,
        role: &str,
        author: &Implementation,
        resource: &str,
        report: crate::desired::ReportAt,
        handler: Arc<dyn crate::desired::Handler>,
        startup: crate::desired::TargetStartup,
    ) -> Result<crate::desired::Target> {
        self.no_target_yet(role)?;
        if self.gate_of(&report.iface).is_some() {
            return Err(Error::Contract(not_elected(
                "a desired.v1 target's report",
                &report.iface,
                self.governing_of(&report.iface),
            )));
        }
        crate::desired::Target::declare(
            self,
            role,
            author,
            resource,
            Some(report),
            handler,
            startup,
        )
        .await
    }

    /// `config.v1`'s owner as a target (`desired.v1` §2.16): the role
    /// `role`, as [`ServiceBuilder::desired_target`] holds it, each act made
    /// on the `config.v1` this builder implements
    /// ([`ServiceBuilder::config_v1`], called first), or its `config.v2`
    /// ([`ServiceBuilder::config_v2`]), whose record carries the report
    /// (`config.v2` §2.18). A put is converged
    /// once in the instance, whatever its revision, and reported in the view
    /// and the status; a delete reverts each parameter the documents it
    /// acted on named to its startup value, and the view and the status
    /// carry no `desired` from then on (`config.v1` §2.18, text 0.5). Its
    /// `desired.v1.Report` is put at `report`, if given: `config.v1`'s
    /// standard contract carries none (§2.16).
    pub async fn desired_config(
        &mut self,
        role: &str,
        author: &Implementation,
        resource: &str,
        report: Option<crate::desired::ReportAt>,
        startup: crate::desired::TargetStartup,
    ) -> Result<crate::desired::Target> {
        self.no_target_yet(role)?;
        if let Some(r) = &report
            && self.gate_of(&r.iface).is_some()
        {
            return Err(Error::Contract(not_elected(
                "a desired.v1 target's report",
                &r.iface,
                self.governing_of(&r.iface),
            )));
        }
        let cfg = match (self.config_v1.clone(), self.config_v2.clone()) {
            (Some(c), _) => {
                // desired.v1 §2.16: its re-mint is refused.
                c.fed_by_desired();
                crate::desired::Configured::V1(c)
            }
            (None, Some(c)) => {
                c.fed_by_desired();
                crate::desired::Configured::V2(c)
            }
            (None, None) => {
                return Err(Error::Contract(
                    "desired.v1 §2.16: implement config.v1 (ServiceBuilder::config_v1) or a \
                     config contract (ServiceBuilder::config_v2) first"
                        .to_owned(),
                ));
            }
        };
        let handler = Arc::new(crate::desired::ConfigHandler { cfg });
        crate::desired::Target::declare(self, role, author, resource, report, handler, startup)
            .await
    }

    fn no_target_yet(&self, role: &str) -> Result<()> {
        if self.desired_targets.iter().any(|t| t.role() == role) {
            return Err(Error::Contract(format!(
                "role {role:?} is held as a desired.v1 target twice"
            )));
        }
        Ok(())
    }

    /// The service's stamp minter (§4.3): its runs and seqs, the table's
    /// Zenoh timestamps, whose catch-up goes through it before the first
    /// write.
    #[must_use]
    pub fn minter(&self) -> &Arc<Minter> {
        &self.minter
    }

    /// Takes the service's 16-bit runs from `store`, a record kept with it
    /// wherever it runs (core §4.3): each instance its next run, made
    /// durable before anything is written under it. Without one, every run
    /// is a random 32-bit draw. Refused once a write took a run, so it
    /// comes before any profile that puts at its declaration
    /// ([`ServiceBuilder::alarms`], [`ServiceBuilder::desired_author`]);
    /// and [`ServiceBuilder::start`] refuses it beside
    /// [`ServiceBuilder::redundancy`], whose candidates draw 32-bit runs.
    pub fn run_store(&mut self, store: Arc<dyn crate::run::RunStore>) -> Result<&mut Self> {
        self.minter.set_store(store)?;
        Ok(self)
    }

    /// A [`StateWriter`] on a state member: stamped puts and deletes (S1),
    /// answered by the service's state queryables (S2, S3), which `start`
    /// declares for this interface. Exposes the resource. Where the
    /// contract declares `freshness.ttl_s` above 0, the writer re-puts the
    /// member at least every ttl/2 (`freshness.v1` §2.4), from its first put
    /// on, before `start` included, until it drops or the service closes.
    pub async fn declare_state_writer(
        &mut self,
        iface: &IfaceId,
        resource: &str,
        values: &Bindings,
    ) -> Result<StateWriter> {
        let key = self.key(iface, resource, values)?;
        let s = find(&self.impls, iface)?;
        let r = s.imp.resource(resource)?.clone();
        let budget = s.budget(&r);
        let meter = s.meter(&r, values, &self.epochs);
        if !matches!(r.token, KindToken::State | KindToken::ExplicitState) {
            return Err(Error::Contract(format!(
                "{iface} {resource:?} is not state"
            )));
        }
        let packed = s.packed(&r, self.deployment_epoch())?;
        self.expose(iface, resource)?;
        self.state_ifaces.insert(iface.clone());
        let gate = self.gate_of(iface);
        let w = Writer::declare_gated(
            &self.session,
            &self.minter,
            key.into_keyexpr(),
            &r,
            values,
            gate,
        )
        .await?
        .bounded(budget)
        .metered(meter)
        .packed(packed);
        Ok(StateWriter::new(
            w,
            Arc::clone(&self.store),
            Arc::clone(&self.minter),
            &zenkey_model::freshness::horizon_of(&r),
            self.closed.subscribe(),
        ))
    }

    /// Answers state GETs for `iface` (S2) although its writers come later,
    /// through [`Service::state_writer`].
    pub fn serve_state(&mut self, iface: &IfaceId) -> Result<&mut Self> {
        find(&self.impls, iface)?;
        self.state_ifaces.insert(iface.clone());
        Ok(self)
    }

    /// The instance id this service will come up with.
    #[must_use]
    pub fn instance(&self) -> &InstanceId {
        &self.instance
    }

    /// The address this service comes up at, resolved (`hostid.v1` §2.7),
    /// or why it has none (§2.6, or a configuration error, §2.3).
    pub fn address(&self) -> Result<&Addr> {
        self.addr.as_ref().map_err(|e| Error::HostId(Arc::clone(e)))
    }

    /// How its system was minted, for a minted address (`hostid.v1`).
    #[must_use]
    pub fn minted(&self) -> Option<&Minted> {
        self.minted.as_ref()
    }

    /// Implements an interface. Its contract's requirements become roles of
    /// this service, `declared_by` it (§3.3).
    ///
    /// A contract that uses `freshness.v2` and has a collection (a state
    /// with a horizon above 0) brings the profile's standard contract with
    /// it, implemented once ([`crate::heartbeat`]): its heartbeat covering
    /// the interface is exposed, and sent from [`ServiceBuilder::start`]'s
    /// tokens on. Implementing `freshness.v2` again after that is no
    /// change.
    pub fn implement(&mut self, imp: Implementation) -> Result<&mut Self> {
        let fv2 = crate::heartbeat::iface();
        if imp.iface() == &fv2
            && self
                .impls
                .iter()
                .any(|s| s.imp.iface() == &fv2 && s.imp.fingerprint() == imp.fingerprint())
        {
            return Ok(self);
        }
        if self.impls.iter().any(|s| s.imp.iface() == imp.iface()) {
            return Err(Error::Duplicate(imp.iface().clone()));
        }
        other_health_major(&self.impls, imp.iface())?;
        other_alarms_major(&self.impls, imp.iface())?;
        for (role, req) in &imp.contract().requires {
            self.roles.push(Role {
                role: role.clone(),
                interface: req.interface.clone(),
                declared_by: Some(imp.iface().clone()),
                optional: req.optional,
            });
        }
        let budgets = imp
            .contract()
            .resources
            .iter()
            .filter_map(|r| Some((resource_name(r), Arc::new(Budget::new(imp.iface(), r)?))))
            .collect();
        let metrics = imp
            .contract()
            .resources
            .iter()
            .filter_map(|r| Some((resource_name(r), Arc::new(Metric::of(imp.contract(), r)?))))
            .collect();
        let series = imp
            .contract()
            .resources
            .iter()
            .filter_map(|r| Some((resource_name(r), frame_series(imp.contract(), r)?)))
            .collect();
        // redundancy.v1 §2.2, v2 §2.2: a contract listing either major in
        // `uses` governs its interface, whose resources are born standing
        // by.
        let gate = zenkey_model::redundancy::is_governed(imp.contract())
            .then(|| Gate::new(imp.iface().clone()));
        // freshness.v2 §2.4 (#978's F3): its collections are vouched for by
        // a heartbeat, and its states with a horizon leave §4.3's table.
        let heartbeat = zenkey_model::freshness::uses_v2(imp.contract())
            .then(|| Arc::new(zenkey_model::heartbeat::Layout::of(imp.contract())))
            .filter(|l| !l.collections.is_empty());
        if let Some(l) = &heartbeat {
            self.store.cover(Arc::clone(l));
            self.minter.cover(imp.iface());
        }
        // desired.v2 §2.4 (#986's J3): its desired resources leave §4.3's
        // table, a document's version its in-band stamp.
        if zenkey_model::desired::v2::uses_v2(imp.contract()) {
            self.minter.version_in_band(imp.iface());
        }
        self.impls.push(ImplState {
            imp,
            exposed: BTreeSet::new(),
            unavailable: BTreeMap::new(),
            cardinality: BTreeMap::new(),
            budgets,
            metrics,
            series,
            gate,
            heartbeat: heartbeat.clone(),
        });
        if heartbeat.is_some() {
            if !self.implements(&fv2) {
                self.implement(crate::heartbeat::implementation())?;
            }
            self.expose(&fv2, crate::heartbeat::HEARTBEAT)?;
            // Revision 1.1's owner heartbeat key is optional (v2 §3):
            // `start` exposes it or lists it unavailable, once every
            // interface is implemented (`settle_owner_heartbeats`).
        }
        // health.v2 §2.10: a contract may bring one of the instance's own
        // tables of words, or one that differs from another's.
        if let Some(h) = &self.health {
            h.retable(self.health_tables());
        }
        // alarms.v2 §4: likewise its table of rules.
        if let Some(a) = &self.alarms_v2 {
            a.retable(self.alarms_table());
        }
        Ok(self)
    }

    /// `freshness.v2` §2.4's owner heartbeat at step 2 (#1110's H3): which
    /// interfaces the service's owner heartbeats cover, and with it the
    /// standard contract's `stream/heartbeats/{class}` in the descriptor.
    ///
    /// - With [`ServiceConfig::owner_heartbeat()`] set and no catalog given,
    ///   the start is refused, nothing declared: a group names its
    ///   interface by its index in the catalog.
    /// - Covered: each implemented interface with a collection whose
    ///   revision the catalog lists, up to 15 groups a key
    ///   ([`crate::heartbeat::cover`]). The resource is then exposed.
    /// - Covering none, the option off or the catalog listing none of
    ///   them, the resource is listed unavailable, cause `config` (core
    ///   §3.3: the cause says why it is absent here, and it is the
    ///   deployment's configuration that leaves it out). An application
    ///   that listed it itself is taken at its word, and covers none.
    /// - A service that implements a revision of `freshness.v2` without
    ///   the resource (1.0, implemented by the application before any
    ///   contract that uses the profile) covers none and lists no row:
    ///   its contract declares no owner heartbeat key (D005). It sends
    ///   heartbeats alone, and says so once when the option is set.
    ///
    /// Both rows go through the builder's own [`ServiceBuilder::expose`]
    /// and [`ServiceBuilder::unavailable`], so each is checked as an
    /// application's would be.
    /// The form its descriptor is written in (core §3.3, §8.1; #980 C5c):
    /// [`ServiceConfig::writes_compact`]. The compact form asked for
    /// ([`ServiceConfig::compact_descriptor`](crate::ServiceConfig::compact_descriptor))
    /// is refused, nothing declared, without a catalog (an entry names its
    /// revision by its index there) and beside a role (the form carries no
    /// `requires`).
    fn descriptor_form(&self) -> Result<Form> {
        let (catalog, role) = (self.catalog.is_some(), !self.roles.is_empty());
        if self.config.compact_descriptor == Some(true) {
            if !catalog {
                return Err(Error::NotExposed(
                    "`compact_descriptor` is set and the service was given no catalog: a \
                     compact descriptor names each revision by its index in the deployment \
                     catalog (core §3.3, §8.6). Give the service its catalog, or leave the \
                     option off"
                        .to_owned(),
                ));
            }
            if role {
                return Err(Error::NotExposed(
                    "`compact_descriptor` is set and the service holds a role: the compact \
                     descriptor has no `requires`, so an instance with a role writes the JSON \
                     form (core §3.3, §8.1)"
                        .to_owned(),
                ));
            }
        }
        Ok(if self.config.writes_compact(catalog, role) {
            Form::Compact
        } else {
            Form::Json
        })
    }

    fn settle_owner_heartbeats(&mut self) -> Result<Vec<(IfaceId, u16)>> {
        if self.config.owner_heartbeat && self.catalog.is_none() {
            return Err(Error::NotExposed(
                "`owner_heartbeat` is set and the service was given no catalog: an owner \
                 heartbeat names each interface it covers by its index in the deployment \
                 catalog (freshness.v2 §2.4, core §8.6). Give the service its catalog, or \
                 leave the option off"
                    .to_owned(),
            ));
        }
        let fv2 = crate::heartbeat::iface();
        let owner = crate::heartbeat::OWNER_HEARTBEATS;
        let Ok(hb) = find(&self.impls, &fv2) else {
            return Ok(Vec::new());
        };
        // Revision 1.1's resource: an earlier revision has none to serve
        // or to list.
        if hb.imp.resource(owner).is_err() {
            if self.config.owner_heartbeat {
                tracing::warn!(
                    revision = %hb.imp.fingerprint(),
                    "`owner_heartbeat` is set, and the revision of freshness.v2 this service \
                     implements declares no owner heartbeat key (`stream/heartbeats/{{class}}` \
                     is revision 1.1's): it sends its interfaces' heartbeats alone"
                );
            }
            return Ok(Vec::new());
        }
        let listed = hb.unavailable.contains_key(owner);
        let exposed = hb.exposed.contains(owner);
        let covered = match &self.catalog {
            Some(catalog) if self.config.owner_heartbeat && !listed => crate::heartbeat::cover(
                self.impls
                    .iter()
                    .filter_map(|s| {
                        let layout = s.heartbeat.as_ref()?;
                        let index = catalog.index_of(s.imp.iface(), s.imp.fingerprint())?;
                        Some((index, s.imp.iface().clone(), layout.classes()))
                    })
                    .collect(),
            ),
            _ => Vec::new(),
        };
        if !covered.is_empty() {
            self.expose(&fv2, owner)?;
        } else if !listed && !exposed {
            self.unavailable(&fv2, owner, Cause::Config, None)?;
        }
        Ok(covered)
    }

    /// Whether this service implements `iface` already.
    #[must_use]
    pub fn implements(&self, iface: &IfaceId) -> bool {
        self.impls.iter().any(|s| s.imp.iface() == iface)
    }

    /// Whether an optional resource is absent here (§3.3): gated on a
    /// capability not held, or listed [`ServiceBuilder::unavailable`]. A
    /// required resource is never absent. Generated servers declare what is
    /// not (#611).
    pub fn is_absent(&self, iface: &IfaceId, resource: &str) -> Result<bool> {
        let s = find(&self.impls, iface)?;
        let r = s.imp.resource(resource)?;
        Ok(r.optional
            && (missing_capability(r, &self.config.capabilities).is_some()
                || s.unavailable.contains_key(resource)))
    }

    /// Declares a role from the component's manifest (§3.1), not from a
    /// contract. Its bindings come from the configuration.
    pub fn require(&mut self, role: &str, interface: IfaceId, optional: bool) -> &mut Self {
        self.roles.push(Role {
            role: role.to_owned(),
            interface,
            declared_by: None,
            optional,
        });
        self
    }

    /// Marks an optional resource absent here, with its cause (§3.3). A
    /// required resource cannot be unavailable (D005).
    pub fn unavailable(
        &mut self,
        iface: &IfaceId,
        resource: &str,
        cause: Cause,
        reason: Option<&str>,
    ) -> Result<&mut Self> {
        let s = find_mut(&mut self.impls, iface)?;
        let r = s.imp.resource(resource)?;
        if !r.optional {
            return Err(Error::Contract(format!(
                "{iface} {resource:?} is required, so it cannot be unavailable"
            )));
        }
        s.unavailable
            .insert(resource.to_owned(), (cause, reason.map(str::to_owned)));
        Ok(self)
    }

    /// Lowers a template's bound for this instance (§3.3). It cannot raise
    /// it (D007), and it cannot lower it below the members its writers have
    /// made live already (§2.7, #741): that is [`Error::Budget`], the bound
    /// unchanged.
    pub fn cardinality(&mut self, iface: &IfaceId, resource: &str, n: u64) -> Result<&mut Self> {
        let s = find_mut(&mut self.impls, iface)?;
        let r = s.imp.resource(resource)?;
        match r.cardinality {
            Some(ceiling) if n <= ceiling => {}
            _ => {
                return Err(Error::Contract(format!(
                    "{iface} {resource:?}: {n} is not a lowering of the contract's bound {:?}",
                    r.cardinality
                )));
            }
        }
        if let Some(b) = s.budget(r) {
            b.lower(n, std::time::Instant::now())?;
        }
        s.cardinality.insert(resource.to_owned(), n);
        if let Some(h) = &self.health
            && h.iface() == iface
            && resource == crate::health::CHECKS
        {
            h.lower_checks(n);
        }
        Ok(self)
    }

    /// Records that this instance serves `resource`, without declaring
    /// anything: for a template whose members appear later, or a resource
    /// declared on the session directly.
    pub fn expose(&mut self, iface: &IfaceId, resource: &str) -> Result<&mut Self> {
        let held = self.config.capabilities.clone();
        let s = find_mut(&mut self.impls, iface)?;
        let r = s.imp.resource(resource)?;
        if let Some(cap) = missing_capability(r, &held) {
            return Err(Error::Gated {
                iface: iface.clone(),
                resource: resource.to_owned(),
                capability: cap.to_owned(),
            });
        }
        s.exposed.insert(resource_name(r));
        Ok(self)
    }

    /// The concrete key of a resource member: `values` binds every template
    /// parameter, raw (they are slugged here, §1.4).
    pub fn key(&self, iface: &IfaceId, resource: &str, values: &Bindings) -> Result<Key> {
        resource_key(self.address()?, &self.impls, iface, resource, values)
    }

    /// Every member of a resource's template, as one key expression: each
    /// parameter becomes `*`, a rest parameter `**`.
    pub fn pattern(&self, iface: &IfaceId, resource: &str) -> Result<OwnedKeyExpr> {
        let addr = self.address()?;
        let s = find(&self.impls, iface)?;
        let r = s.imp.resource(resource)?;
        let mut chunks = vec![
            "zk2".to_owned(),
            addr.system.to_string(),
            addr.service.to_string(),
            iface.to_string(),
            r.token.to_string(),
        ];
        chunks.extend(r.template.segments().iter().map(|seg| match seg {
            Segment::Literal(l) => l.clone(),
            Segment::Param(_) => "*".to_owned(),
            Segment::Rest(_) => "**".to_owned(),
        }));
        OwnedKeyExpr::try_from(chunks.join("/")).map_err(zenoh)
    }

    /// Declares a publisher on a resource member, with the contract's QoS
    /// (§2.4), and exposes the resource. Streams, state and events only.
    ///
    /// A raw zenoh publisher: the runtime does not see its puts, so keeping
    /// the resource's budget (§2.7) with it is the caller's. The writers
    /// ([`ServiceBuilder::declare_writer`], [`ServiceBuilder::declare_state_writer`],
    /// [`ServiceBuilder::event_writer`]) keep it.
    pub async fn declare_publisher(
        &mut self,
        iface: &IfaceId,
        resource: &str,
        values: &Bindings,
    ) -> Result<Publisher<'static>> {
        let key = self.key(iface, resource, values)?;
        let r = find(&self.impls, iface)?.imp.resource(resource)?.clone();
        let zenkey_model::contract::Body::Data(d) = &r.body else {
            return Err(Error::Contract(format!(
                "{iface} {resource:?} is an operation: it is served by a queryable"
            )));
        };
        self.not_governed(iface, "publishers")?;
        self.expose(iface, resource)?;
        self.session
            .declare_publisher(key.into_keyexpr())
            .reliability(qos::reliability(d.reliability))
            .congestion_control(qos::congestion(d.congestion))
            .priority(qos::priority(d.priority))
            .express(d.express)
            .await
            .map_err(zenoh)
    }

    /// Declares a queryable on a resource member, or on every member when
    /// `values` is `None`, and exposes the resource. An operation's
    /// queryable is `complete` (O1); state and events answer GETs. Streams
    /// take no queryable.
    pub async fn declare_queryable<C>(
        &mut self,
        iface: &IfaceId,
        resource: &str,
        values: Option<&Bindings>,
        callback: C,
    ) -> Result<Queryable<()>>
    where
        C: Fn(Query) + Send + Sync + 'static,
    {
        let r = find(&self.impls, iface)?.imp.resource(resource)?.clone();
        if matches!(r.token, KindToken::Stream | KindToken::ExplicitStream) {
            return Err(Error::Contract(format!(
                "{iface} {resource:?} is a stream: it takes no queryable"
            )));
        }
        let ke = match values {
            Some(v) => self.key(iface, resource, v)?.into_keyexpr(),
            None => self.pattern(iface, resource)?,
        };
        self.not_governed(iface, "queryables")?;
        self.expose(iface, resource)?;
        self.session
            .declare_queryable(ke)
            .complete(r.token == KindToken::Op)
            .callback(callback)
            .await
            .map_err(zenoh)
    }

    /// Declares a [`Writer`] on a stream or state member, with the
    /// contract's QoS and `Encoding`, and exposes the resource.
    pub async fn declare_writer(
        &mut self,
        iface: &IfaceId,
        resource: &str,
        values: &Bindings,
    ) -> Result<Writer> {
        let key = self.key(iface, resource, values)?;
        let s = find(&self.impls, iface)?;
        let r = s.imp.resource(resource)?.clone();
        let budget = s.budget(&r);
        let meter = s.meter(&r, values, &self.epochs);
        let packed = s.packed(&r, self.deployment_epoch())?;
        let gate = s.gate.clone();
        self.expose(iface, resource)?;
        Ok(Writer::declare_gated(
            &self.session,
            &self.minter,
            key.into_keyexpr(),
            &r,
            values,
            gate,
        )
        .await?
        .bounded(budget)
        .metered(meter)
        .packed(packed))
    }

    /// A [`crate::frame::FrameWriter`] on a frame resource (core §7.7), with
    /// the contract's QoS, and exposes the resource. A frame resource has
    /// no parameter, so it is the resource's one key.
    pub async fn declare_frame_writer(
        &mut self,
        iface: &IfaceId,
        resource: &str,
    ) -> Result<crate::frame::FrameWriter> {
        let none = Bindings::default();
        let key = self.key(iface, resource, &none)?;
        let s = find(&self.impls, iface)?;
        let r = s.imp.resource(resource)?.clone();
        let layout = s.frame_layout_of(&r)?;
        let budget = s.budget(&r);
        let gate = s.gate.clone();
        let series = s.series.get(&resource_name(&r)).cloned();
        let epoch = self.deployment_epoch();
        self.expose(iface, resource)?;
        let w = Writer::declare_framed(&self.session, &self.minter, key.into_keyexpr(), &r, gate)
            .await?
            .bounded(budget);
        Ok(crate::frame::FrameWriter::new(
            w,
            layout,
            &self.minter,
            epoch,
            series,
        ))
    }

    /// An [`EventWriter`] for an event's member, and exposes the resource.
    pub fn event_writer(
        &mut self,
        iface: &IfaceId,
        resource: &str,
        values: &Bindings,
    ) -> Result<EventWriter> {
        let key = self.key(iface, resource, values)?;
        let s = find(&self.impls, iface)?;
        let r = s.imp.resource(resource)?.clone();
        let budget = s.budget(&r);
        let packed = s.packed(&r, self.deployment_epoch())?;
        let gate = s.gate.clone();
        let epoch = self.deployment_epoch();
        self.expose(iface, resource)?;
        Ok(EventWriter::new(
            &self.session,
            &self.minter,
            key.to_string(),
            &r,
            values,
            epoch,
        )?
        .bounded(budget)
        .gated(gate)
        .packed(packed)
        .closing(self.closed.subscribe()))
    }

    /// Brings the service up in the order of §8.2. On any refusal, nothing
    /// alive is declared.
    pub async fn start(mut self) -> Result<Service> {
        // Before step 1 (hostid.v1 §2.7): a service whose minted system
        // could not be had declared nothing, and starts nothing (§2.6).
        let addr = self.address()?.clone();
        // Core §8.1, "On a first hop" (#982 H2): an owner on a first hop
        // implements neither archive.v1 nor a governed interface, refused
        // at step 2, nothing declared; every interface it implements joins
        // the tokenless set, so it holds its instance token alone.
        if self.config.first_hop {
            first_hop(&self.impls)?;
            let all: Vec<IfaceId> = self.impls.iter().map(|s| s.imp.iface().clone()).collect();
            self.config.tokenless.extend(all);
        }
        // 2. A role refused at its declaration refuses the start, nothing
        // declared (desired.v1 §2.1, text 0.7, F-224).
        if let Some(why) = self.refused.first() {
            return Err(Error::NotExposed(why.clone()));
        }
        // freshness.v2 §2.4 (#1110): the interfaces its owner heartbeats
        // cover, refused without a catalog, and the resource's row.
        let owner_cover = self.settle_owner_heartbeats()?;
        // Core §3.3, §8.1 (#980 C5c): the descriptor's form, the compact
        // one asked for refused without a catalog or beside a role.
        let compact = self.descriptor_form()? == Form::Compact;
        // Exposure.
        check_exposure(&self.impls, &self.config)?;
        // timing.v1 §2.6 (#908): an owner of a stream declaring a lifespan
        // states its session's zid as `meta.zid`, the id its writers stamp
        // with; a configuration stating another would make every stamp of
        // it foreign to its readers, so it is refused, nothing declared.
        check_lifespan_zid(&self.impls, &self.config, &self.session)?;
        // §4.4, §8.2 step 2 (0.17): an archive is never tokenless. The set
        // is the deployment's configuration, so naming the archive in it is
        // refused whether or not this owner implements it.
        if self.config.tokenless.contains(&crate::archive::iface()) {
            return Err(Error::NotExposed(
                "archive.v1 is in the tokenless set, and an archive is never tokenless: \
                 consumers and tools find it by its interface token (§4.4)"
                    .to_owned(),
            ));
        }
        // redundancy.v1 §2.2, §2.14 (#841), v2 §2.2: every governed
        // interface's declaration valid, read as a reader of both majors
        // reads it, and taking part in an election; under `external`, a
        // lock to ask, and with `refuse_without_lock` the lock held
        // (§2.11). Nothing is declared before.
        let governed = crate::redundancy::elections(
            &self.impls,
            &self.config.tokenless,
            self.redundancy.is_some(),
        )?;
        // v1 §2.10 (F-467): a `redundancy.v1` candidate's session stamps,
        // for an interface implemented after `redundancy()` too.
        let governs_v1 = governed.iter().any(|g| g.4 == Major::V1);
        if self.redundancy.is_some() {
            crate::redundancy::stamps_for_v1(&self.session, governs_v1)
                .map_err(|e| Error::NotExposed(e.to_string()))?;
        }
        // Core §4.3: a candidate of a governed interface draws 32-bit runs,
        // so a run store beside it is refused, nothing declared.
        if self.redundancy.is_some() && self.minter.has_store() {
            return Err(Error::NotExposed(
                "a redundancy candidate takes random 32-bit runs (core §4.3): \
                 ServiceBuilder::run_store is refused beside ServiceBuilder::redundancy"
                    .to_owned(),
            ));
        }
        if let Some(r) = &self.redundancy {
            let external = governed
                .iter()
                .any(|(_, e, ..)| *e == crate::redundancy::Election::External);
            if external && r.startup().lock.is_none() {
                return Err(Error::NotExposed(
                    "redundancy.v1 §2.11: an interface's election is external, and \
                     RedundancyStartup gives no lock to ask"
                        .to_owned(),
                ));
            }
            if external && !r.may_start().await {
                return Err(Error::NotExposed(
                    "redundancy.v1 §2.11: the deployment's lock is not held, and this instance \
                     refuses to start without it"
                        .to_owned(),
                ));
            }
        }
        for r in &self.roles {
            let bound = self
                .config
                .bindings
                .get(&r.role)
                .is_some_and(|b| !b.providers.is_empty());
            if !r.optional && !bound {
                return Err(Error::NotExposed(format!(
                    "role {:?} ({}) is required and the configuration binds it to nothing (R1)",
                    r.role, r.interface
                )));
            }
        }
        // arbitration.v1 §2.2 (#909): every role carrying a policy read
        // over the revision held, refused when invalid, nothing declared.
        check_arbitration(
            &self.roles,
            &self.impls,
            &self.config,
            &self.arbitrated,
            &addr,
        )?;
        // Core §8.2's posture: an owner's session runs without
        // timestamping, a candidate of a `redundancy.v1` interface excepted
        // (a `redundancy.v2` one is any owner, v2 §2.10). Not
        // a refusal: the session then stamps what the runtime gives no
        // timestamp, so the runtime gives every write its own (S2).
        if self.minter.session_timestamping() && !governs_v1 {
            tracing::warn!(
                address = %addr,
                "this owner's session runs with timestamping enabled, which stamps every put and \
                 delete it is not given a timestamp for: each write is given the owner's, so its \
                 GET answers carry it (core §8.2 asks an owner's session to run without \
                 timestamping)"
            );
        }
        // O3: `unavailable` answered for the optional operations not served.
        let ops = crate::operation::Ops::start(&self).await?;
        // Core §4.3, §3.3: the run, taken here if no write took it yet, so
        // the first descriptor states it.
        let run = self.minter.run();
        let served = Arc::new(Served {
            session: self.session.clone(),
            minter: Arc::clone(&self.minter),
            inputs: Mutex::new(Inputs {
                addr: addr.clone(),
                minted: self.minted.is_some(),
                host: self.host.clone(),
                instance: self.instance.clone(),
                run,
                catalog: self.catalog.clone(),
                compact,
                impls: self.impls.clone(),
                roles: self.roles.clone(),
                config: self.config.clone(),
            }),
            current: Mutex::new(Arc::new(RwLock::new(Bytes::empty()))),
            putting: Mutex::new(()),
            fell_back: Mutex::new(None),
        });
        // A run change within the instance puts the descriptor stating it
        // first (§3.3).
        self.minter
            .listen(Arc::downgrade(&served) as std::sync::Weak<dyn crate::state::RunListener>);
        let mut svc = Service {
            heartbeats: crate::heartbeat::Tasks::default(),
            _guard: self.redundancy.clone().map(RedundancyGuard),
            alive: BTreeMap::new(),
            instance_token: None,
            members: BTreeMap::new(),
            descriptor_q: None,
            contract_qs: Vec::new(),
            ops,
            state_qs: BTreeMap::new(),
            clock: None,
            health: self.health,
            config_v1: self.config_v1,
            config_v2: self.config_v2,
            alarms_v1: self.alarms_v1,
            alarms_v2: self.alarms_v2,
            desired_authors: self.desired_authors,
            desired_targets: self.desired_targets,
            redundancy: self.redundancy,
            served,
            session: self.session,
            config: self.config,
            addr,
            minted: self.minted,
            instance: self.instance,
            epochs: self.epochs,
            impls: self.impls,
            roles: self.roles,
            minter: self.minter,
            store: self.store,
            closed: self.closed,
            catalog: self.catalog,
            owner_cover,
        };
        // 1. (continued) The state queryables, with the other resources.
        for iface in &self.state_ifaces {
            svc.ensure_state_server(iface).await?;
        }
        // health.v1 §2.3: the status before step 4, and before the
        // descriptor lists health.v1, so a GET made at either finds it.
        if let Some(h) = &svc.health {
            h.bring_up().await?;
        }
        if let Some(key) = svc.config.clock_reference.clone() {
            svc.clock = Some(ClockGuard::start(&svc.session, &key, Arc::clone(&svc.minter)).await?);
            // health.v1 §2.5: a clock ahead is reported as a fault.
            if let Some(h) = &svc.health {
                h.watch_clock(svc.closed.subscribe());
            }
        }
        // 3. The descriptor, then the contracts. Its seq is the as-of
        // mark's (§3.3): what was written before it, the health status and
        // the state values put before the tokens among them.
        let run = svc.minter.run();
        let seq = svc.minter.last_seq(run);
        let (q, current) = svc
            .serve_descriptor(&svc.instance.clone(), run, seq)
            .await?;
        svc.served.set_current(current);
        svc.descriptor_q = Some(q);
        // Core §8.4: an owner on a first hop holds no bundle; the deployment
        // holds them on the near side (§8.2 step 3).
        let held: &[ImplState] = if svc.config.first_hop {
            &[]
        } else {
            &svc.impls
        };
        for s in held {
            let key = contract_key(s.imp.iface(), s.imp.fingerprint().hex())?;
            let bytes = Arc::clone(s.imp.bundle_bytes());
            let reply_key = key.clone().into_keyexpr();
            let q = svc
                .session
                .declare_queryable(key.into_keyexpr())
                .complete(true)
                .callback(move |q| {
                    let _ = q
                        .reply(reply_key.clone(), bytes.to_vec())
                        .encoding(Encoding::APPLICATION_JSON)
                        .wait();
                })
                .await
                .map_err(zenoh)?;
            svc.contract_qs.push(q);
        }
        // 4. The instance token, then the interface tokens.
        let instance = svc.instance.clone();
        svc.instance_token = Some(svc.token(instance_key(&svc.addr, &instance)?).await?);
        svc.alive = svc.declare_alive(&instance).await?;
        // redundancy.v1 §2.5 (#841): the claim is made (the descriptor
        // marks each governed interface standby, the instance token); its
        // watch and round trips, then the election.
        if let Some(r) = svc.redundancy.clone() {
            r.start(&svc, governed).await?;
        }
        // desired.v1 §2.5: each target reads from here on, after the tokens,
        // its baseline report put before them (§2.10).
        for t in &svc.desired_targets {
            t.start(svc.closed.subscribe());
        }
        // freshness.v2 §2.4 (#978's F3): each covered interface's heartbeat,
        // from here on, after the tokens.
        svc.start_heartbeats().await?;
        Ok(svc)
    }
}

/// Core §8.1's first hop at step 2 (#982 H2): `archive.v1` and an
/// interface whose contract uses either major of `redundancy` each need
/// presence on their peers' side of the face, so an owner on a first hop
/// implementing either is refused, nothing declared (`redundancy.v2`
/// §2.13).
fn first_hop(impls: &[ImplState]) -> Result<()> {
    for s in impls {
        let iface = s.imp.iface();
        let why = if *iface == crate::archive::iface() {
            Some("an archive is found by its interface token (§4.4)")
        } else if let Some(major) = governing(s.imp.contract()) {
            Some(match major {
                Major::V1 => "its contract uses redundancy.v1, whose election needs presence (§6)",
                Major::V2 => "its contract uses redundancy.v2, whose election needs presence (§6)",
            })
        } else {
            None
        };
        if let Some(why) = why {
            return Err(Error::NotExposed(format!(
                "{iface} is refused on a first hop: an owner on a first hop implements neither \
                 archive.v1 nor a governed interface, and {why} (core §8.1, §8.2 step 2)"
            )));
        }
    }
    Ok(())
}

/// `arbitration.v1` §2.2 at start (#909): each role whose declaring
/// contract's requirement carries `arbitration.policy`, read over the
/// revision of its required interface [`ServiceBuilder::arbitrate`] gave
/// (checks 1 to 5 alone without one) and the role's parameter bindings as
/// configured. An invalid declaration refuses the start, as §8.2 step 2
/// refuses (`redundancy.v1` §2.2's precedent).
fn check_arbitration(
    roles: &[Role],
    impls: &[ImplState],
    config: &ServiceConfig,
    held: &BTreeMap<String, Arc<zenkey_model::contract::Contract>>,
    addr: &Addr,
) -> Result<()> {
    for r in roles {
        check_role(r, impls, config, held.get(&r.role).map(Arc::as_ref), addr)?;
    }
    Ok(())
}

/// [`check_arbitration`] of one role, over `held`, the revision of its
/// required interface given (`None`: checks 1 to 5 alone). A role no
/// contract declares, or one its declaring contract does not require, is
/// not this profile's here.
fn check_role(
    r: &Role,
    impls: &[ImplState],
    config: &ServiceConfig,
    held: Option<&zenkey_model::contract::Contract>,
    addr: &Addr,
) -> Result<()> {
    use zenkey_model::arbitration::{self, Declaration};
    let Some(by) = r.declared_by.as_ref() else {
        return Ok(());
    };
    let Ok(s) = find(impls, by) else {
        return Ok(());
    };
    let Some(req) = s.imp.contract().requires.get(&r.role) else {
        return Ok(());
    };
    let role = arbitration::Role::of(s.imp.contract(), req);
    let rev = held.map(arbitration::Revision::of);
    let params = config
        .bindings
        .get(&r.role)
        .map(|b| b.params.clone())
        .unwrap_or_default();
    if let Declaration::Invalid(why) = arbitration::declaration(&role, rev.as_ref(), &params) {
        return Err(Error::NotExposed(format!(
            "{addr}: role {:?} ({}): arbitration.v1 {}",
            r.role,
            r.interface,
            crate::arbitration::invalid_words(&why)
        )));
    }
    Ok(())
}

/// Validates §8.2 step 2 for every implemented interface.
fn check_exposure(impls: &[ImplState], config: &ServiceConfig) -> Result<()> {
    let mut problems = Vec::new();
    for s in impls {
        for r in &s.imp.contract().resources {
            let name = resource_name(r);
            // A declared resource whose capability is lost later is simply
            // absent, implied by the capability (§3.3); `expose` refuses to
            // declare one whose capability is not held in the first place.
            if s.exposed.contains(&name) {
                continue;
            }
            if !r.optional {
                problems.push(format!(
                    "{} {name:?} is required and not exposed",
                    s.imp.iface()
                ));
            } else if missing_capability(r, &config.capabilities).is_none()
                && !s.unavailable.contains_key(&name)
            {
                problems.push(format!(
                    "{} {name:?} is optional and neither exposed nor listed unavailable",
                    s.imp.iface()
                ));
            }
        }
        for name in s.unavailable.keys() {
            if s.exposed.contains(name) {
                problems.push(format!(
                    "{} {name:?} is both exposed and listed unavailable",
                    s.imp.iface()
                ));
            }
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(Error::NotExposed(problems.join("; ")))
    }
}

/// `timing.v1` §2.6: a service implementing a stream that declares a
/// lifespan, whose configuration's `meta` states a `zid` other than its
/// session's (by value, core §3.3), is refused.
fn check_lifespan_zid(
    impls: &[ImplState],
    config: &ServiceConfig,
    session: &zenoh::Session,
) -> Result<()> {
    let Some(stated) = config.meta.get("zid") else {
        return Ok(());
    };
    // A session's zid is lowercase hexadecimal (core Appendix B), so it
    // always reads as a value; a stated zid that does not read as one
    // states no zid this session holds.
    let own = zenkey_model::timing::zid_value(&session.zid().to_string());
    let stated_value = stated.as_str().and_then(zenkey_model::timing::zid_value);
    if own.is_some() && stated_value == own {
        return Ok(());
    }
    for s in impls {
        for r in &s.imp.contract().resources {
            let lifespan = zenkey_model::timing::declaration_of(r)
                .declared()
                .is_some_and(|d| d.lifespan.is_some());
            if lifespan {
                return Err(Error::NotExposed(format!(
                    "{} {:?} declares timing.lifespan_ms, so its owner states its session's zid \
                     {} as meta.zid, and the configuration states {stated} (timing.v1 §2.6)",
                    s.imp.iface(),
                    resource_name(r),
                    session.zid()
                )));
            }
        }
    }
    Ok(())
}

/// Whether an interface exposes at least one resource now (§8.1): the
/// condition for holding its interface token.
pub(crate) fn exposes_any(s: &ImplState, held: &BTreeSet<String>) -> bool {
    s.imp
        .contract()
        .resources
        .iter()
        .any(|r| s.exposed.contains(&resource_name(r)) && missing_capability(r, held).is_none())
}

fn resource_key(
    addr: &Addr,
    impls: &[ImplState],
    iface: &IfaceId,
    resource: &str,
    values: &Bindings,
) -> Result<Key> {
    let s = find(impls, iface)?;
    let r = s.imp.resource(resource)?;
    let chunks = r
        .template
        .build(values)
        .map_err(|e| Error::Contract(format!("{iface} {resource:?}: {e}")))?;
    let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
    Ok(data_key(addr, iface, r.token, &refs)?)
}

/// A running service. Dropping it undeclares its tokens first, then its
/// queryables; [`Service::close`] does the same and waits for it.
pub struct Service {
    // Tokens first: fields drop in declaration order. The heartbeats before
    // them (freshness.v2 §2.4: none after the tokens go), and the
    // elections' guard: a governed interface's token goes first.
    heartbeats: crate::heartbeat::Tasks,
    _guard: Option<RedundancyGuard>,
    alive: BTreeMap<IfaceId, LivelinessToken>,
    instance_token: Option<LivelinessToken>,
    members: BTreeMap<(IfaceId, String), (InstanceId, LivelinessToken)>,
    descriptor_q: Option<Queryable<()>>,
    contract_qs: Vec<Queryable<()>>,
    ops: crate::operation::Ops,
    state_qs: BTreeMap<IfaceId, Vec<Arc<QSlot>>>,
    clock: Option<ClockGuard>,
    /// `health.v1` or `health.v2`, when the builder implemented one
    /// (`health.v1` §2.3, `health.v2` §2.3).
    health: Option<crate::health::Health>,
    /// `config.v1`, when the builder implemented it.
    config_v1: Option<crate::config_v1::Configuration>,
    /// `config.v2`, when the builder implemented it.
    config_v2: Option<crate::config_v2::Configuration>,
    /// `alarms.v1`, when the builder implemented it.
    alarms_v1: Option<crate::alarms::Alarms>,
    /// `alarms.v2`, when the builder implemented it.
    alarms_v2: Option<crate::alarms::v2::Alarms>,
    /// `desired.v1`'s authored resources and target roles.
    desired_authors: Vec<crate::desired::Author>,
    desired_targets: Vec<crate::desired::Target>,
    /// `redundancy.v1`, when the builder configured it.
    redundancy: Option<crate::redundancy::Redundancy>,
    /// The descriptor as served, shared with `redundancy.v1`'s elections.
    served: Arc<Served>,
    session: zenoh::Session,
    config: ServiceConfig,
    /// Resolved once at start, and kept across every re-mint (`hostid.v1`
    /// §2.7).
    addr: Addr,
    minted: Option<Minted>,
    instance: InstanceId,
    /// The epochs its metric writers write (`telemetry.v1` §2.9).
    epochs: Arc<Epochs>,
    impls: Vec<ImplState>,
    roles: Vec<Role>,
    minter: Arc<Minter>,
    store: Arc<Store>,
    /// Set by [`Service::close`], dropped with the service: either stops
    /// its state writers' refreshers (`freshness.v1` §2.4).
    closed: tokio::sync::watch::Sender<bool>,
    /// The deployment catalog it writes under (core §8.6).
    catalog: Option<Arc<Catalog>>,
    /// The interfaces its owner heartbeats cover, each with its index in
    /// the catalog, in ascending order of the indices (`freshness.v2`
    /// §2.4, #1110): none unless [`ServiceConfig::owner_heartbeat()`].
    owner_cover: Vec<(IfaceId, u16)>,
}

impl Service {
    /// The address, resolved: a minted system spelled out.
    #[must_use]
    pub fn address(&self) -> &Addr {
        &self.addr
    }

    /// The deployment catalog it writes under (core §8.6), when its builder
    /// was given one ([`ServiceBuilder::catalog`]).
    #[must_use]
    pub fn catalog(&self) -> Option<&Catalog> {
        self.catalog.as_deref()
    }

    /// The deployment epoch its `time` fields count from, in seconds: its
    /// catalog's, else 0 (core §7.6, §8.6).
    #[must_use]
    pub fn deployment_epoch(&self) -> i64 {
        self.catalog
            .as_ref()
            .map_or(EPOCH_WITHOUT_CATALOG, |c| c.epoch())
    }

    /// How its system was minted, for a minted address (`hostid.v1`); `None`
    /// for a literal one.
    #[must_use]
    pub fn minted(&self) -> Option<&Minted> {
        self.minted.as_ref()
    }

    /// The current instance id (§1.5).
    #[must_use]
    pub fn instance(&self) -> &InstanceId {
        &self.instance
    }

    /// The instance key: the instance token's and the descriptor's.
    pub fn instance_key(&self) -> Result<Key> {
        Ok(instance_key(&self.addr, &self.instance)?)
    }

    /// The descriptor currently served, as its bytes: the JSON form's, or
    /// the compact form's where [`Service::descriptor_form`] says so (core
    /// §3.3).
    #[must_use]
    pub fn descriptor_bytes(&self) -> Arc<[u8]> {
        self.served.bytes().bytes
    }

    /// The form the descriptor is served in (core §3.3, §8.1): the JSON
    /// one under `application/json`, or the compact one under
    /// `zenoh/bytes` ([`ServiceConfig::compact_descriptor`](crate::ServiceConfig::compact_descriptor)).
    #[must_use]
    pub fn descriptor_form(&self) -> Form {
        self.served.bytes().form
    }

    /// Its `redundancy.v1` elections, when [`ServiceBuilder::redundancy`]
    /// configured them: the handle the builder returned.
    #[must_use]
    pub fn redundancy(&self) -> Option<&crate::redundancy::Redundancy> {
        self.redundancy.as_ref()
    }

    /// A governed interface's gate, when `iface` is governed.
    pub(crate) fn gate_of(&self, iface: &IfaceId) -> Option<Arc<Gate>> {
        find(&self.impls, iface).ok().and_then(|s| s.gate.clone())
    }

    /// The concrete key of a resource member (see [`ServiceBuilder::key`]).
    pub fn key(&self, iface: &IfaceId, resource: &str, values: &Bindings) -> Result<Key> {
        resource_key(&self.addr, &self.impls, iface, resource, values)
    }

    /// A [`Writer`] on a member of an exposed resource: for templates whose
    /// members appear while the service runs. Exposure is fixed at start, so
    /// an unexposed resource is refused.
    pub async fn writer(
        &self,
        iface: &IfaceId,
        resource: &str,
        values: &Bindings,
    ) -> Result<Writer> {
        let r = self.exposed(iface, resource)?;
        let key = self.key(iface, resource, values)?;
        let s = find(&self.impls, iface)?;
        let (budget, meter) = (s.budget(&r), s.meter(&r, values, &self.epochs));
        let packed = s.packed(&r, self.deployment_epoch())?;
        Ok(Writer::declare_gated(
            &self.session,
            &self.minter,
            key.into_keyexpr(),
            &r,
            values,
            s.gate.clone(),
        )
        .await?
        .bounded(budget)
        .metered(meter)
        .packed(packed))
    }

    /// A [`StateWriter`] on a member of an exposed state resource, for
    /// templates whose members appear while the service runs. The
    /// interface's state queryables are declared on first use. It re-puts
    /// the member as [`ServiceBuilder::declare_state_writer`]'s does.
    pub async fn state_writer(
        &mut self,
        iface: &IfaceId,
        resource: &str,
        values: &Bindings,
    ) -> Result<StateWriter> {
        let r = self.exposed(iface, resource)?;
        if !matches!(r.token, KindToken::State | KindToken::ExplicitState) {
            return Err(Error::Contract(format!(
                "{iface} {resource:?} is not state"
            )));
        }
        self.ensure_state_server(iface).await?;
        let key = self.key(iface, resource, values)?;
        let s = find(&self.impls, iface)?;
        let (budget, meter) = (s.budget(&r), s.meter(&r, values, &self.epochs));
        let packed = s.packed(&r, self.deployment_epoch())?;
        let w = Writer::declare_gated(
            &self.session,
            &self.minter,
            key.into_keyexpr(),
            &r,
            values,
            s.gate.clone(),
        )
        .await?
        .bounded(budget)
        .metered(meter)
        .packed(packed);
        Ok(StateWriter::new(
            w,
            Arc::clone(&self.store),
            Arc::clone(&self.minter),
            &zenkey_model::freshness::horizon_of(&r),
            self.closed.subscribe(),
        ))
    }

    /// The service's state stamp minter (§4.3).
    #[must_use]
    pub fn minter(&self) -> &Arc<Minter> {
        &self.minter
    }

    /// The calls this service refused `expired` since it started (core
    /// §5.1, O8): each arrived with a deadline its clock had passed by more
    /// than the tolerance, and no handler ran for it.
    #[must_use]
    pub fn calls_expired(&self) -> u64 {
        self.ops.availability.deadlines().expired()
    }

    /// The calls that stated a deadline and ran unjudged since this
    /// service started, because it could not trust its clock (core §5.1,
    /// O8): its clock guard held it ahead (§4.3), or the application said
    /// its clock is unknown ([`Minter::set_clock_unknown`]). Each might
    /// have been past its deadline.
    #[must_use]
    pub fn calls_run_untrusted(&self) -> u64 {
        self.ops.availability.deadlines().untrusted()
    }

    /// The heartbeats, owner heartbeats and frames this service put with
    /// the unknown time since it started ([`Minter::unknown_times_written`]):
    /// a reader across a face whose clocks agree reads none of them late
    /// (`freshness.v2` §2.4, §2.5), so while it rises that protection is
    /// off for this owner.
    #[must_use]
    pub fn unknown_times_written(&self) -> u64 {
        self.minter.unknown_times_written()
    }

    /// Its health, when [`ServiceBuilder::health`] or
    /// [`ServiceBuilder::health_v1`] implemented it: the handle the builder
    /// returned, one type for both majors.
    #[must_use]
    pub fn health(&self) -> Option<&crate::health::Health> {
        self.health.as_ref()
    }

    /// Its `config.v1`, when [`ServiceBuilder::config_v1`] implemented it:
    /// the handle the builder returned.
    #[must_use]
    pub fn config_v1(&self) -> Option<&crate::config_v1::Configuration> {
        self.config_v1.as_ref()
    }

    /// Its `config.v2`, when [`ServiceBuilder::config_v2`] implemented it:
    /// the handle the builder returned.
    #[must_use]
    pub fn config_v2(&self) -> Option<&crate::config_v2::Configuration> {
        self.config_v2.as_ref()
    }

    /// Its `alarms.v2`, when [`ServiceBuilder::alarms`] implemented it: the
    /// handle the builder returned.
    #[must_use]
    pub fn alarms(&self) -> Option<&crate::alarms::v2::Alarms> {
        self.alarms_v2.as_ref()
    }

    /// Its `alarms.v1`, when [`ServiceBuilder::alarms_v1`] implemented it:
    /// the handle the builder returned.
    #[must_use]
    pub fn alarms_v1(&self) -> Option<&crate::alarms::Alarms> {
        self.alarms_v1.as_ref()
    }

    /// [`Service::alarms`], by its major's name.
    #[must_use]
    pub fn alarms_v2(&self) -> Option<&crate::alarms::v2::Alarms> {
        self.alarms()
    }

    /// Its authorship of `iface`'s desired resource `resource`, when
    /// [`ServiceBuilder::desired_author`] declared it.
    #[must_use]
    pub fn desired_author(
        &self,
        iface: &IfaceId,
        resource: &str,
    ) -> Option<&crate::desired::Author> {
        self.desired_authors
            .iter()
            .find(|a| a.iface() == iface && a.resource() == resource)
    }

    /// Its `desired.v1` role `role`, when [`ServiceBuilder::desired_target`]
    /// or [`ServiceBuilder::desired_config`] declared it.
    #[must_use]
    pub fn desired_target(&self, role: &str) -> Option<&crate::desired::Target> {
        self.desired_targets.iter().find(|t| t.role() == role)
    }

    /// Declares `iface`'s state queryables, once: one over `state/**` and
    /// one over `@state/**` where the contract has such resources (S2).
    /// Each answers its exposed collections (core §4.2; #977's E3): their
    /// snapshot keys, their `coll` indices, and which are per key.
    async fn ensure_state_server(&mut self, iface: &IfaceId) -> Result<()> {
        if self.state_qs.contains_key(iface) {
            return Ok(());
        }
        let s = find(&self.impls, iface)?;
        let gate = s.gate.clone();
        let epoch = self.deployment_epoch();
        let mut qs = Vec::new();
        for token in [KindToken::State, KindToken::ExplicitState] {
            if !s.imp.contract().resources.iter().any(|r| r.token == token) {
                continue;
            }
            let root = format!(
                "zk2/{}/{}/{iface}/{token}",
                self.addr.system, self.addr.service
            );
            self.store
                .answer_collections(answered(s, token, &root, epoch)?);
            let ke = OwnedKeyExpr::try_from(format!("{root}/**")).map_err(zenoh)?;
            let store = Arc::clone(&self.store);
            let minter = Arc::clone(&self.minter);
            // redundancy.v1 §2.4: a governed interface's, only while it
            // serves.
            qs.push(
                QSlot::declare(
                    &self.session,
                    ke,
                    false,
                    Arc::new(move |q| store.answer(&q, &minter, &root)),
                    gate.as_ref(),
                )
                .await?,
            );
        }
        self.state_qs.insert(iface.clone(), qs);
        Ok(())
    }

    /// A [`crate::frame::FrameWriter`] on an exposed frame resource (core
    /// §7.7): for an owner that starts writing its frames after start.
    /// Exposure is fixed at start, so an unexposed resource is refused.
    pub async fn frame_writer(
        &self,
        iface: &IfaceId,
        resource: &str,
    ) -> Result<crate::frame::FrameWriter> {
        let r = self.exposed(iface, resource)?;
        let none = Bindings::default();
        let key = self.key(iface, resource, &none)?;
        let s = find(&self.impls, iface)?;
        let layout = s.frame_layout_of(&r)?;
        let w = Writer::declare_framed(
            &self.session,
            &self.minter,
            key.into_keyexpr(),
            &r,
            s.gate.clone(),
        )
        .await?
        .bounded(s.budget(&r));
        Ok(crate::frame::FrameWriter::new(
            w,
            layout,
            &self.minter,
            self.deployment_epoch(),
            s.series.get(&resource_name(&r)).cloned(),
        ))
    }

    /// An [`EventWriter`] on a member of an exposed event.
    pub fn event_writer(
        &self,
        iface: &IfaceId,
        resource: &str,
        values: &Bindings,
    ) -> Result<EventWriter> {
        let r = self.exposed(iface, resource)?;
        let key = self.key(iface, resource, values)?;
        let s = find(&self.impls, iface)?;
        let epoch = self.deployment_epoch();
        Ok(EventWriter::new(
            &self.session,
            &self.minter,
            key.to_string(),
            &r,
            values,
            epoch,
        )?
        .bounded(s.budget(&r))
        .gated(s.gate.clone())
        .packed(s.packed(&r, self.deployment_epoch())?)
        .closing(self.closed.subscribe()))
    }

    /// The members of `resource` its writers hold live now, and its bound
    /// in force with whose it is (core §2.7, #741); `None` for an
    /// operation.
    pub fn budget(
        &self,
        iface: &IfaceId,
        resource: &str,
    ) -> Result<Option<(u64, zenkey_model::budget::Bound, crate::budget::Source)>> {
        let s = find(&self.impls, iface)?;
        let r = s.imp.resource(resource)?;
        Ok(s.budget(r).map(|b| {
            let (bound, source) = b.bound();
            (b.live(std::time::Instant::now()), bound, source)
        }))
    }

    /// The consumer of `role`, compiled against `contract`, the required
    /// interface's (R4: any revision of its major). Its providers and
    /// parameter bindings are the configuration's (R1, R2).
    pub fn consumer(
        &self,
        role: &str,
        contract: std::sync::Arc<zenkey_model::contract::Contract>,
    ) -> Result<Consumer> {
        let r = self
            .roles
            .iter()
            .find(|r| r.role == role)
            .ok_or_else(|| Error::Contract(format!("this service has no role {role:?}")))?;
        if r.interface != contract.iface {
            return Err(Error::Contract(format!(
                "role {role:?} requires {}, not {}",
                r.interface, contract.iface
            )));
        }
        let b = self.config.bindings.get(role).cloned().unwrap_or_default();
        // arbitration.v1 §2.2: the role's requirement, from the contract
        // declaring it.
        let declaring = r
            .declared_by
            .as_ref()
            .and_then(|by| find(&self.impls, by).ok())
            .map(|s| s.imp.shared_contract());
        Ok(Consumer::new(
            &self.session,
            Some(&self.addr),
            role,
            contract,
            &b.providers,
            &b.params,
        )?
        // timing.v1 §2.6: ε, the binding's.
        .with_clock_bound(b.clock_bound_ms.map(std::time::Duration::from_millis))
        .with_declaring(declaring)
        // Core §8.6: the deployment's epoch, its catalog's, and the
        // catalog it reads an owner heartbeat's indices through.
        .with_deployment_epoch(self.deployment_epoch())
        .with_catalogs(self.catalog.as_deref().into_iter().cloned())
        // `freshness.v1` §2.5: a delivery's own time is read against this
        // service's clock, by its trust.
        .with_minter(Arc::clone(&self.minter)))
    }

    fn exposed(&self, iface: &IfaceId, resource: &str) -> Result<zenkey_model::contract::Resource> {
        let s = find(&self.impls, iface)?;
        let r = s.imp.resource(resource)?;
        if !s.exposed.contains(&resource_name(r)) {
            return Err(Error::Contract(format!(
                "{iface} {resource:?} was not exposed before start (§8.2)"
            )));
        }
        Ok(r.clone())
    }

    /// The interfaces for which this instance holds an interface token now:
    /// a governed one's only while it serves (`redundancy.v1` §2.4).
    #[must_use]
    pub fn tokens_held(&self) -> Vec<IfaceId> {
        let mut held: Vec<IfaceId> = self.alive.keys().cloned().collect();
        if let Some(r) = &self.redundancy {
            held.extend(r.tokens_held());
            held.sort();
        }
        held
    }

    /// Replaces the held capabilities (§3.3). The descriptor is put again,
    /// and interface tokens follow exposure (§8.1). Refused, with nothing
    /// changed, if a resource the new set ungates is neither exposed nor
    /// listed unavailable.
    pub async fn set_capabilities(&mut self, capabilities: BTreeSet<String>) -> Result<()> {
        let mut next = self.config.clone();
        next.capabilities = capabilities;
        check_exposure(&self.impls, &next)?;
        self.config = next;
        self.ops
            .availability
            .refresh(&self.impls, &self.config.capabilities);
        self.sync_served();
        self.publish_descriptor()?;
        let instance = self.instance.clone();
        let want: BTreeSet<IfaceId> = self.wanted_tokens();
        self.alive.retain(|iface, _| want.contains(iface));
        for s in &self.impls {
            let iface = s.imp.iface();
            if want.contains(iface) && !self.alive.contains_key(iface) {
                let key = alive_key(
                    &self.addr,
                    iface,
                    &instance,
                    &s.imp.fingerprint().hex().fp16(),
                )?;
                let t = self.token(key).await?;
                self.alive.insert(iface.clone(), t);
            }
        }
        Ok(())
    }

    /// Lists an optional resource as unavailable, or clears it (`None`),
    /// and puts the descriptor again.
    pub fn set_unavailable(
        &mut self,
        iface: &IfaceId,
        resource: &str,
        entry: Option<(Cause, Option<&str>)>,
    ) -> Result<()> {
        let s = find_mut(&mut self.impls, iface)?;
        if !s.imp.resource(resource)?.optional {
            return Err(Error::Contract(format!(
                "{iface} {resource:?} is required, so it cannot be unavailable"
            )));
        }
        match entry {
            Some((cause, reason)) => {
                s.unavailable
                    .insert(resource.to_owned(), (cause, reason.map(str::to_owned)));
            }
            None => {
                s.unavailable.remove(resource);
            }
        }
        self.ops
            .availability
            .refresh(&self.impls, &self.config.capabilities);
        self.sync_served();
        self.publish_descriptor()
    }

    /// Mints a new instance id (§1.5) **make-before-break** (§8.1): the new
    /// descriptor, instance token and interface tokens are declared first,
    /// then the old ones are undeclared. A watcher sees one or two live
    /// instance tokens, never none.
    ///
    /// The new instance writes under a new run (core §1.5, §4.3), which its
    /// descriptor states: that descriptor is put first, then every write
    /// goes under the run, the re-puts below included. The spec's SHOULD of
    /// a new session, so that the table's timestamps' id changes too
    /// (§1.5), is the caller's: the runtime never owns the session.
    ///
    /// A service implementing `config.v1` through
    /// [`ServiceBuilder::config_v1`] restarts its configuration with it
    /// (`config.v1` §2.12, "A re-mint is a restart"): a pending change is
    /// cancelled first, as `cancel` does; the device is returned to its
    /// startup values where a runtime change left a parameter elsewhere
    /// ([`crate::config_v1::Device::restore_startup`]); and the new instance
    /// starts from its startup values, revision 0, nothing pending, no last
    /// change, no idempotency key held, the last hour's change events still
    /// counted (§2.17). Its view and status are put under the new run,
    /// before its tokens (§2.3). Refused, the instance running on (a cancel
    /// made stays made), while an act is in flight, when a parameter set at
    /// runtime starts unknown, when the device refuses to return, and for
    /// an owner fed through `desired.v1` ([`ServiceBuilder::desired_config`],
    /// `desired.v1` §2.16).
    ///
    /// A service implementing `config.v2` through
    /// [`ServiceBuilder::config_v2`] restarts its configuration the same way
    /// (`config.v1` §2.12, which `config.v2` keeps; #1064), with the same
    /// refusals: its record's instance number is the new instance's run,
    /// and its record is put under it, before its tokens (`config.v2` §2.3).
    ///
    /// A service implementing `alarms.v1` through
    /// [`ServiceBuilder::alarms_v1`] puts every alarm it holds again from
    /// the new instance, after its descriptor and before its tokens
    /// (`alarms.v1` §2.9); one implementing `alarms.v2`
    /// ([`ServiceBuilder::alarms`]) puts each firing record again on its slot
    /// there, `at` kept, and holds no resolved one from then on (`alarms.v2`
    /// §2.9); and an author of
    /// `desired.v1` documents every document it keeps, and every delete
    /// within its window (`desired.v1` §2.11). An author's new epoch is
    /// refused while the clock guard holds ([`Error::ClockAhead`]), nothing
    /// changed: a document carries a Zenoh timestamp. An alarm carries none,
    /// so the guard holds no alarm's re-put (core §4.3, #978's F6). A re-put that fails otherwise returns its error
    /// with the old instance kept, writing under the new run, which its
    /// descriptor is put again stating (§3.3).
    pub async fn new_epoch(&mut self) -> Result<InstanceId> {
        // An author's re-puts below carry a Zenoh timestamp, which the clock
        // guard refuses (core §4.3, "Ahead"): refused here instead, before
        // the new instance's run, descriptor or electors move. An alarm's
        // carry none, unless the session stamps every put (§8.2).
        let timed_alarms = (self.alarms_v1.is_some() || self.alarms_v2.is_some())
            && self.minter.session_timestamping();
        // A `desired.v2` author's carry none either (`desired.v2` §2.4).
        let timed_documents = self
            .desired_authors
            .iter()
            .any(|a| a.major() == crate::desired::Major::V1 || self.minter.session_timestamping());
        if (timed_alarms || timed_documents) && self.minter.is_ahead() {
            return Err(Error::ClockAhead);
        }
        // config.v1 §2.12: a re-mint is a restart of the configuration,
        // readied first (nothing pending, the device at its startup values)
        // and held until the new instance starts it, or refused.
        let config = self.config_v1.clone();
        let restarting = match &config {
            Some(c) => Some(c.restarting().await?),
            None => None,
        };
        // config.v2 keeps it (#1064).
        let config_v2 = self.config_v2.clone();
        let restarting_v2 = match &config_v2 {
            Some(c) => Some(c.restarting().await?),
            None => None,
        };
        let next = mint();
        // Core §1.5, §4.3: the new instance's run, which its descriptor
        // states before anything is written under it.
        let run = self.minter.next_run();
        // redundancy.v1 §2.9 (text 0.2, F-209): every elector told of the
        // new id before its tokens, a standby's included, and held, so that
        // no takeover or step-down runs through the re-mint.
        let remints = match &self.redundancy {
            Some(r) => r.remint(&next).await,
            None => Vec::new(),
        };
        // The put mints no seq, and none is minted under the new run yet.
        let seq = zenkey_model::wire::Seq::new(0).expect("0");
        let (q, current) = self.serve_descriptor(&next, run, seq).await?;
        self.minter.begin(run);
        self.served.set_run(run);
        // config.v1 §2.3, §2.12: the new instance's view and status, under
        // its run, before its tokens.
        if let Some(r) = restarting {
            r.start(&next.to_string()).await;
        }
        // config.v2 §2.3, §2.12: its record, its instance number the run.
        if let Some(r) = restarting_v2 {
            r.start().await;
        }
        // alarms.v1 §2.9: each alarm kept put again from the new instance,
        // under its run, before its new instance token. desired.v1 §2.11:
        // so is each document an author keeps, and each delete within its
        // window. A target keeps its acts and its report: the process that
        // applied them runs on.
        let reput = async {
            if let Some(a) = &self.alarms_v1 {
                a.reput_all().await?;
            }
            // alarms.v2 §2.9: each firing record on its slot, `at` kept;
            // the new instance holds no resolved one.
            if let Some(a) = &self.alarms_v2 {
                a.new_instance().await?;
            }
            for a in &self.desired_authors {
                a.reput_all().await?;
            }
            Ok::<_, Error>(())
        };
        if let Err(e) = reput.await {
            // The old instance writes on under the new run: its descriptor
            // states it (§3.3).
            let _ = self.served.publish();
            return Err(e);
        }
        let token = self.token(instance_key(&self.addr, &next)?).await?;
        let alive = self.declare_alive(&next).await?;
        // A serving governed interface's token, make-before-break too.
        let mut governed = Vec::with_capacity(remints.len());
        for r in &remints {
            governed.push(r.make(&next).await?);
        }
        // Break: the old tokens, then the old descriptor queryable.
        let old_alive = std::mem::replace(&mut self.alive, alive);
        let old_token = self.instance_token.replace(token);
        let old_q = self.descriptor_q.replace(q);
        self.served.set_current(current);
        self.instance = next.clone();
        self.sync_served();
        // telemetry.v1 §2.9: every metric writer's epoch moves with it.
        self.epochs.set_instance(next.clone());
        let old_governed: Vec<LivelinessToken> = remints
            .iter()
            .zip(governed)
            .filter_map(|(r, t)| r.swap(t))
            .collect();
        for (_, t) in old_alive {
            t.undeclare().await.map_err(zenoh)?;
        }
        for t in old_governed {
            t.undeclare().await.map_err(zenoh)?;
        }
        if let Some(t) = old_token {
            t.undeclare().await.map_err(zenoh)?;
        }
        if let Some(q) = old_q {
            q.undeclare().await.map_err(zenoh)?;
        }
        drop(remints);
        Ok(next)
    }

    /// Takes a new run within this instance (core §4.3's MAY) and returns
    /// it: every stream, state and event key of the service is written
    /// under it from now on, each seq from 0. The descriptor stating it is
    /// put first (§3.3), under the minter's lock, so nothing is written
    /// under the new run before it. A run that changes within an instance
    /// mints no new instance (§4.3).
    ///
    /// - **Not for a counter reset.** An owner whose counters reset (a
    ///   process's restart, a device re-enumerated) mints a new instance
    ///   (core §1.5): [`Service::new_epoch`], which takes a new run too, and
    ///   on a `config.v1` service restarts its configuration (`config.v1`
    ///   §2.12).
    /// - **Nothing else moves.** The instance id and its tokens, every
    ///   member's epoch, and what `config.v1`, `alarms.v1` and `desired.v1`
    ///   hold stay as they are. Nothing is put again: a value keeps the
    ///   stamp it was put under, which a consumer orders against the new
    ///   run's as another run's (§4.3's consumer rule).
    /// - **A frame's counter** is compared with nothing across it, and a
    ///   reader pairs its counts across as a reset, in band, with no rate
    ///   (`telemetry.v2` §2.19): the counter did not restart. A
    ///   `telemetry.v1` epoch, the instance id or a member's (§2.9), does
    ///   not move.
    pub fn new_run(&self) -> zenkey_model::wire::Run {
        self.minter.new_run()
    }

    /// Declares the member token of `value` (§8.1), for the interface's
    /// template that declares `epoch`. Returns the member's epoch.
    ///
    /// A member's first token takes the epoch a metric writer already wrote
    /// on it, if one did (`telemetry.v1` §2.9: a member exists from its first
    /// value, core §8.1); a token declared again is cycled, with a new
    /// epoch, which every metric writer of the member writes from then on.
    ///
    /// On a governed interface, only while the instance serves it
    /// (`redundancy.v1` §2.12): [`Error::Standby`] otherwise, and a
    /// step-down withdraws every member token, which the application
    /// declares again as each member appears after a later takeover (§2.6
    /// step 4).
    pub async fn declare_member(&mut self, iface: &IfaceId, value: &str) -> Result<InstanceId> {
        self.member_template(iface)?;
        let gate = self.gate_of(iface);
        if let Some(g) = &gate {
            g.admit()?;
        }
        let member = chunk_slug(value);
        let held = match &gate {
            Some(g) => g.holds_member(&member),
            None => self.members.contains_key(&(iface.clone(), member.clone())),
        };
        let epoch = if held {
            self.epochs.cycled(iface, &member)
        } else {
            self.epochs.first_token(iface, &member)
        };
        let key = member_key(&self.addr, iface, &member, &epoch)?;
        let token = self.token(key).await?;
        let old = match &gate {
            Some(g) => g.hold_member(member, epoch.clone(), token)?,
            None => self
                .members
                .insert((iface.clone(), member), (epoch.clone(), token)),
        };
        if let Some((_, old)) = old {
            old.undeclare().await.map_err(zenoh)?;
        }
        Ok(epoch)
    }

    /// Whether this instance holds `value`'s member token of `iface` now
    /// (§8.1). On a governed interface, only while it serves: a step-down
    /// withdraws every member token (`redundancy.v1` §2.12), so an
    /// application that declares its members at each takeover asks this
    /// first, since [`Service::declare_member`] of a member held cycles it,
    /// a new epoch (#841, RD).
    #[must_use]
    pub fn holds_member(&self, iface: &IfaceId, value: &str) -> bool {
        let member = chunk_slug(value);
        match self.gate_of(iface) {
            Some(g) => g.holds_member(&member),
            None => self.members.contains_key(&(iface.clone(), member)),
        }
    }

    /// Cycles a member's token when its continuity breaks (§8.1): the new
    /// epoch's token first, then the old one. Other members are untouched.
    pub async fn cycle_member(&mut self, iface: &IfaceId, value: &str) -> Result<InstanceId> {
        self.declare_member(iface, value).await
    }

    /// Withdraws a member's token.
    pub async fn remove_member(&mut self, iface: &IfaceId, value: &str) -> Result<()> {
        let member = chunk_slug(value);
        let held = match self.gate_of(iface) {
            Some(g) => g.take_member(&member),
            None => self.members.remove(&(iface.clone(), member.clone())),
        };
        if let Some((_, t)) = held {
            self.epochs.removed(iface, &member);
            t.undeclare().await.map_err(zenoh)?;
        }
        Ok(())
    }

    /// Stops its heartbeats (`freshness.v2` §2.4) and its state writers'
    /// re-puts (`freshness.v1` §2.4), then undeclares the tokens, then the
    /// queryables, and waits for each.
    pub async fn close(mut self) -> Result<()> {
        self.heartbeats.stop().await;
        self.closed.send_replace(true);
        // redundancy.v1 (#841): every election stopped, its writes, then
        // each governed interface's tokens, before the rest.
        if let Some(r) = &self.redundancy {
            r.shutdown().await?;
        }
        for (_, t) in std::mem::take(&mut self.alive) {
            t.undeclare().await.map_err(zenoh)?;
        }
        for (_, (_, t)) in std::mem::take(&mut self.members) {
            t.undeclare().await.map_err(zenoh)?;
        }
        if let Some(t) = self.instance_token.take() {
            t.undeclare().await.map_err(zenoh)?;
        }
        if let Some(r) = &self.redundancy {
            r.unexpose_all().await?;
        }
        // config.v1: its operations go with the tokens, so a restarted
        // instance never shares a key with this one (§2.12).
        if let Some(c) = &self.config_v1 {
            c.shutdown().await?;
        }
        if let Some(c) = &self.config_v2 {
            c.shutdown().await?;
        }
        if let Some(q) = self.descriptor_q.take() {
            q.undeclare().await.map_err(zenoh)?;
        }
        for q in std::mem::take(&mut self.contract_qs) {
            q.undeclare().await.map_err(zenoh)?;
        }
        Ok(())
    }

    /// The interfaces its owner heartbeats cover (`freshness.v2` §2.4,
    /// #1110), each with its index in the catalog the service was given,
    /// in ascending order of the indices: one group each on the owner
    /// heartbeat key of every class its collections have, and no heartbeat
    /// of its own. Empty unless [`ServiceConfig::owner_heartbeat()`] is set.
    #[must_use]
    pub fn owner_heartbeat_cover(&self) -> &[(IfaceId, u16)] {
        &self.owner_cover
    }

    /// Starts the heartbeat tasks (`freshness.v2` §2.4). One per interface
    /// with a collection that no owner heartbeat covers: its writer
    /// declared through the interface's gate, so a standby sends none; its
    /// map bits the collections this instance exposes. And one per class
    /// of the covered interfaces' collections (#1110's H3): its groups the
    /// covered interfaces with a collection of the class, each one's map
    /// bits the exposed collections of that class alone.
    async fn start_heartbeats(&mut self) -> Result<()> {
        let fv2 = crate::heartbeat::iface();
        let Ok(hb) = find(&self.impls, &fv2) else {
            return Ok(());
        };
        let r = hb.imp.resource(crate::heartbeat::HEARTBEAT)?.clone();
        // Its time counts from the catalog's epoch, as the frames' do
        // (v2 §2.4, #1080).
        let epoch = self.deployment_epoch();
        let mut tasks = Vec::new();
        // Each covered interface, as a group: its index, its layout, the
        // collections this instance exposes, and its gate.
        let mut covered = Vec::new();
        for s in &self.impls {
            let Some(layout) = &s.heartbeat else {
                continue;
            };
            let exposed: Vec<bool> = layout
                .collections
                .iter()
                .map(|c| {
                    let name = c.resource();
                    s.exposed.contains(&name)
                        && !s.unavailable.contains_key(&name)
                        && s.imp.resource(&name).is_ok_and(|r| {
                            missing_capability(r, &self.config.capabilities).is_none()
                        })
                })
                .collect();
            // One form per interface (v2 §2.4): a covered interface sends
            // no heartbeat of its own.
            if let Some((_, index)) = self.owner_cover.iter().find(|(i, _)| i == s.imp.iface()) {
                covered.push((*index, Arc::clone(layout), exposed, s.gate.clone()));
                continue;
            }
            let Some(period) = crate::heartbeat::period(layout) else {
                continue;
            };
            let values: Bindings = [(
                crate::heartbeat::PARAM.to_owned(),
                vec![s.imp.iface().to_string()],
            )]
            .into();
            let key = resource_key(
                &self.addr,
                &self.impls,
                &fv2,
                crate::heartbeat::HEARTBEAT,
                &values,
            )?;
            let writer = Writer::declare_gated(
                &self.session,
                &self.minter,
                key.into_keyexpr(),
                &r,
                &values,
                s.gate.clone(),
            )
            .await?;
            let beat = crate::heartbeat::Beat {
                writer,
                layout: Arc::clone(layout),
                exposed,
                store: Arc::clone(&self.store),
                minter: Arc::clone(&self.minter),
                period,
                epoch,
            };
            tasks.push(tokio::spawn(beat.run(self.closed.subscribe())));
        }
        // Nothing covered: no owner heartbeat key to write, and none to
        // look up in a revision that may not declare one.
        if covered.is_empty() {
            self.heartbeats.0.extend(tasks);
            return Ok(());
        }
        covered.sort_by_key(|(index, ..)| *index);
        let owner = hb.imp.resource(crate::heartbeat::OWNER_HEARTBEATS)?.clone();
        for class in zenkey_model::heartbeat::Class::ALL {
            let groups: Vec<crate::heartbeat::Covered> = covered
                .iter()
                .filter(|(_, layout, ..)| layout.collections.iter().any(|c| c.class == class))
                .map(|(index, layout, exposed, gate)| crate::heartbeat::Covered {
                    index: *index,
                    layout: Arc::clone(layout),
                    // Only its class (v2 §2.4): no map bit of a collection
                    // of the other class on this key.
                    exposed: layout
                        .collections
                        .iter()
                        .zip(exposed)
                        .map(|(c, on)| *on && c.class == class)
                        .collect(),
                    gate: gate.clone(),
                })
                .collect();
            let Some(period) =
                crate::heartbeat::owner_period(groups.iter().map(|g| &*g.layout), class)
            else {
                continue;
            };
            let values: Bindings = [(
                crate::heartbeat::OWNER_PARAM.to_owned(),
                vec![class.as_str().to_owned()],
            )]
            .into();
            let key = resource_key(
                &self.addr,
                &self.impls,
                &fv2,
                crate::heartbeat::OWNER_HEARTBEATS,
                &values,
            )?;
            // freshness.v2 is no governed interface: the key's writer is
            // declared at once, and each group asks its interface's gate.
            let writer = Writer::declare_gated(
                &self.session,
                &self.minter,
                key.into_keyexpr(),
                &owner,
                &values,
                None,
            )
            .await?;
            let beat = crate::heartbeat::OwnerBeat {
                writer,
                class,
                groups,
                store: Arc::clone(&self.store),
                minter: Arc::clone(&self.minter),
                period,
                epoch,
            };
            tasks.push(tokio::spawn(beat.run(self.closed.subscribe())));
        }
        self.heartbeats.0.extend(tasks);
        Ok(())
    }

    fn member_template(&self, iface: &IfaceId) -> Result<()> {
        let s = find(&self.impls, iface)?;
        if s.imp.contract().resources.iter().any(|r| r.epoch.is_some()) {
            Ok(())
        } else {
            Err(Error::Contract(format!(
                "{iface} has no template that declares `epoch`, so it has no members"
            )))
        }
    }

    fn wanted_tokens(&self) -> BTreeSet<IfaceId> {
        self.impls
            .iter()
            .filter(|s| !self.config.tokenless.contains(s.imp.iface()))
            // redundancy.v1 §2.6: a governed interface's token is its
            // election's, declared last at a takeover.
            .filter(|s| s.gate.is_none())
            .filter(|s| exposes_any(s, &self.config.capabilities))
            .map(|s| s.imp.iface().clone())
            .collect()
    }

    async fn declare_alive(
        &self,
        instance: &InstanceId,
    ) -> Result<BTreeMap<IfaceId, LivelinessToken>> {
        let want = self.wanted_tokens();
        let mut out = BTreeMap::new();
        for s in self.impls.iter().filter(|s| want.contains(s.imp.iface())) {
            let key = alive_key(
                &self.addr,
                s.imp.iface(),
                instance,
                &s.imp.fingerprint().hex().fp16(),
            )?;
            out.insert(s.imp.iface().clone(), self.token(key).await?);
        }
        Ok(out)
    }

    async fn token(&self, key: Key) -> Result<LivelinessToken> {
        self.session
            .liveliness()
            .declare_token(key.into_keyexpr())
            .await
            .map_err(zenoh)
    }

    /// Copies what the descriptor is made of into [`Served`], after a
    /// change of it.
    fn sync_served(&self) {
        let mut i = self.served.inputs.lock().expect("not poisoned");
        i.instance = self.instance.clone();
        i.impls = self.impls.clone();
        i.roles = self.roles.clone();
        i.config = self.config.clone();
    }

    /// Declares the descriptor's queryable on `instance`'s key and puts the
    /// descriptor there, stating `run` and, in the compact form, `seq`
    /// (§3.3). The GET answers the form of the last put, under its
    /// `Encoding`.
    async fn serve_descriptor(
        &self,
        instance: &InstanceId,
        run: zenkey_model::wire::Run,
        seq: zenkey_model::wire::Seq,
    ) -> Result<(Queryable<()>, Arc<RwLock<Bytes>>)> {
        let bytes = self.served.encode_with(instance, run, seq)?;
        let key = instance_key(&self.addr, instance)?.into_keyexpr();
        let current = Arc::new(RwLock::new(bytes.clone()));
        let shared = Arc::clone(&current);
        let reply_key = key.clone();
        let q = self
            .session
            .declare_queryable(key.clone())
            .complete(true)
            .callback(move |q| {
                let now = shared.read().expect("not poisoned").clone();
                let _ = q
                    .reply(reply_key.clone(), now.bytes.to_vec())
                    .encoding(now.encoding())
                    .wait();
            })
            .await
            .map_err(zenoh)?;
        bytes.put(&self.session, key).await?;
        Ok((q, current))
    }

    /// Re-encodes the descriptor, swaps it into the queryable and puts it
    /// (§3.3: put on every change).
    fn publish_descriptor(&mut self) -> Result<()> {
        self.served.publish()
    }
}

/// What the descriptor is made of (§3.3), as [`Served`] keeps it.
struct Inputs {
    addr: Addr,
    minted: bool,
    host: Option<String>,
    instance: InstanceId,
    /// The run the instance writes under (§3.3, §4.3).
    run: zenkey_model::wire::Run,
    /// The catalog it writes under, stated as `catalog` (§3.3, §8.6), and
    /// what a compact descriptor's indices are read through.
    catalog: Option<Arc<Catalog>>,
    /// The descriptor is written in the compact form (§3.3, §8.1;
    /// [`ServiceBuilder::descriptor_form`]).
    compact: bool,
    impls: Vec<ImplState>,
    roles: Vec<Role>,
    config: ServiceConfig,
}

/// A descriptor's bytes as served (core §3.3, "What carries it"), and
/// their form, which their `Encoding` tells.
#[derive(Debug, Clone)]
pub(crate) struct Bytes {
    pub(crate) bytes: Arc<[u8]>,
    pub(crate) form: Form,
}

impl Bytes {
    fn empty() -> Bytes {
        Bytes {
            bytes: Arc::from(Vec::new()),
            form: Form::Json,
        }
    }

    /// `application/json` for the JSON form, `zenoh/bytes` for the
    /// compact one.
    fn encoding(&self) -> Encoding {
        match self.form {
            Form::Json => Encoding::APPLICATION_JSON,
            Form::Compact => Encoding::ZENOH_BYTES,
        }
    }

    /// The Zenoh timestamp its put carries: the JSON form's, from the
    /// session's clock; none for the compact one, whose envelope's run and
    /// seq order its puts (§3.3, §4.3's "What keeps its wire").
    fn timestamp(&self, session: &zenoh::Session) -> Option<zenoh::time::Timestamp> {
        (self.form == Form::Json).then(|| session.new_timestamp())
    }

    /// Puts it on the instance key `key`.
    async fn put(&self, session: &zenoh::Session, key: OwnedKeyExpr) -> Result<()> {
        session
            .put(key, self.bytes.to_vec())
            .encoding(self.encoding())
            .timestamp(self.timestamp(session))
            .await
            .map_err(zenoh)
    }

    /// [`Bytes::put`], waiting.
    fn put_wait(&self, session: &zenoh::Session, key: OwnedKeyExpr) -> Result<()> {
        session
            .put(key, self.bytes.to_vec())
            .encoding(self.encoding())
            .timestamp(self.timestamp(session))
            .wait()
            .map_err(zenoh)
    }
}

/// The descriptor as served (§3.3), and what it is made of: the service's,
/// shared with `redundancy.v1`'s elections, which put it again at a
/// takeover and a step-down, each governed interface's mark read from its
/// gate (§2.6 step 3, §2.9 step 3).
pub(crate) struct Served {
    session: zenoh::Session,
    /// What a compact descriptor's seq is read from (§3.3): the as-of
    /// mark's. Lock order: the minter's, then this one's.
    minter: Arc<Minter>,
    inputs: Mutex<Inputs>,
    /// What the current descriptor queryable answers.
    current: Mutex<Arc<RwLock<Bytes>>>,
    /// One encode-and-put at a time, so that puts go out in order.
    putting: Mutex<()>,
    /// Why the compact form asked for was last written as JSON, said
    /// once for each reason.
    fell_back: Mutex<Option<String>>,
}

impl Served {
    /// The descriptor of `instance` stating `run` and, in the compact
    /// form, `seq`, checked, then encoded in its form (§3.3). One with no
    /// compact form is written as JSON, and why is said once.
    fn encode_with(
        &self,
        instance: &InstanceId,
        run: zenkey_model::wire::Run,
        seq: zenkey_model::wire::Seq,
    ) -> Result<Bytes> {
        let i = self.inputs.lock().expect("not poisoned");
        let zid = self.session.zid().to_string();
        let id = descriptor::Identity {
            addr: &i.addr,
            minted: i.minted,
            host: i.host.as_deref(),
            zid: &zid,
            run,
            catalog: i.catalog.as_ref().map(|c| c.id()),
        };
        let d = descriptor::build(&id, instance, &i.impls, &i.roles, &i.config);
        let json = descriptor::encode_checked(&d, &i.impls)?;
        let catalog = i.catalog.as_deref().filter(|_| i.compact);
        let Some(catalog) = catalog else {
            return Ok(Bytes {
                bytes: json.into(),
                form: Form::Json,
            });
        };
        match descriptor::encode_compact(d, seq, i.minted, catalog, &i.impls) {
            Ok(bytes) => {
                *self.fell_back.lock().expect("not poisoned") = None;
                Ok(Bytes {
                    bytes: bytes.into(),
                    form: Form::Compact,
                })
            }
            Err(e) => {
                let why = e.to_string();
                let mut said = self.fell_back.lock().expect("not poisoned");
                if said.as_deref() != Some(why.as_str()) {
                    tracing::warn!(
                        service = %i.addr,
                        "the descriptor has no compact form, so it is written as JSON (core \
                         §3.3, \"Which descriptors have one\"): {why}"
                    );
                    *said = Some(why);
                }
                Ok(Bytes {
                    bytes: json.into(),
                    form: Form::Json,
                })
            }
        }
    }

    /// The run its descriptor states from now on, put at the next change.
    fn set_run(&self, run: zenkey_model::wire::Run) {
        self.inputs.lock().expect("not poisoned").run = run;
    }

    /// The bytes the current queryable answers, and their form.
    fn bytes(&self) -> Bytes {
        let current = self.current.lock().expect("not poisoned");
        current.read().expect("not poisoned").clone()
    }

    fn set_current(&self, current: Arc<RwLock<Bytes>>) {
        *self.current.lock().expect("not poisoned") = current;
    }

    /// Re-encodes the descriptor, swaps it into the queryable and puts it
    /// (§3.3: put on every change). A compact one's seq is the as-of
    /// mark's, read from the minter before anything here is locked (the
    /// lock order); a run moved meanwhile has minted nothing it reads, so
    /// it states 0.
    pub(crate) fn publish(&self) -> Result<()> {
        let run = self.inputs.lock().expect("not poisoned").run;
        let seq = self.minter.last_seq(run);
        self.publish_at(run, seq)
    }

    /// [`Served::publish`], the seq `seq` where the run is still `run`.
    fn publish_at(&self, run: zenkey_model::wire::Run, seq: zenkey_model::wire::Seq) -> Result<()> {
        let _putting = self.putting.lock().expect("not poisoned");
        let (instance, addr, now) = {
            let i = self.inputs.lock().expect("not poisoned");
            (i.instance.clone(), i.addr.clone(), i.run)
        };
        let seq = if now == run {
            seq
        } else {
            zenkey_model::wire::Seq::new(0).expect("0")
        };
        let bytes = self.encode_with(&instance, now, seq)?;
        {
            let current = self.current.lock().expect("not poisoned");
            *current.write().expect("not poisoned") = bytes.clone();
        }
        let key = instance_key(&addr, &instance)?.into_keyexpr();
        bytes.put_wait(&self.session, key)
    }
}

/// A run change within the instance (core §4.3): the descriptor states it,
/// and is put before anything is written under it (§3.3). Called under the
/// minter's lock, so it reads nothing of the minter: the put mints no seq,
/// and none is minted under the new run yet, so its seq is 0.
impl crate::state::RunListener for Served {
    fn run_changed(&self, run: zenkey_model::wire::Run) {
        self.set_run(run);
        if let Err(e) = self.publish_at(run, zenkey_model::wire::Seq::new(0).expect("0")) {
            tracing::warn!(run = %run, "the descriptor stating a new run was not put: {e}");
        }
    }
}

/// Stops a service's elections and drops their tokens first when the
/// service drops without [`Service::close`].
struct RedundancyGuard(crate::redundancy::Redundancy);

impl Drop for RedundancyGuard {
    fn drop(&mut self) {
        self.0.abort();
    }
}

// What the operation layer (`operation.rs`, `client.rs`, #621) reads.
impl ServiceBuilder {
    pub(crate) fn session(&self) -> &zenoh::Session {
        &self.session
    }

    pub(crate) fn config(&self) -> &ServiceConfig {
        &self.config
    }

    pub(crate) fn impls(&self) -> &[ImplState] {
        &self.impls
    }

    pub(crate) fn availability(&self) -> &Arc<crate::operation::Availability> {
        &self.ops
    }

    /// The templates the requirement of `role` names (core §3.1):
    /// `Ok(None)` for every resource, the default, which a requirement
    /// naming none names, and so does a role the component's manifest
    /// declares: its descriptor names no declaring contract (core §3.3),
    /// so every resource of its interface is what a tool reads it to
    /// name, and the runtime reads it so too (desired.v1 §2.1, text 0.7).
    /// A lookup that fails, a role this service does not hold or a
    /// declaring contract without the requirement, is an error, never
    /// every resource.
    pub(crate) fn role_resources(&self, role: &str) -> Result<Option<Vec<String>>> {
        let r = self
            .roles
            .iter()
            .find(|r| r.role == role)
            .ok_or_else(|| Error::Contract(format!("this service has no role {role:?}")))?;
        let Some(by) = r.declared_by.as_ref() else {
            return Ok(None);
        };
        let req = find(&self.impls, by)?
            .imp
            .contract()
            .requires
            .get(role)
            .ok_or_else(|| Error::Contract(format!("{by} declares no role {role:?}")))?;
        Ok(req.resources.clone())
    }

    /// A role this service holds (§3.1): its interface, and whether it is
    /// optional.
    pub(crate) fn role_of(&self, role: &str) -> Result<(IfaceId, bool)> {
        self.roles
            .iter()
            .find(|r| r.role == role)
            .map(|r| (r.interface.clone(), r.optional))
            .ok_or_else(|| Error::Contract(format!("this service has no role {role:?}")))
    }

    /// The budget every writer of `resource` keeps (core §2.7): the
    /// runtime's own writers made outside the builder (`alarms.v1`'s).
    pub(crate) fn budget_of(
        &self,
        iface: &IfaceId,
        resource: &str,
    ) -> Option<Arc<crate::budget::Budget>> {
        let s = find(&self.impls, iface).ok()?;
        s.budget(s.imp.resource(resource).ok()?)
    }

    /// What a state writer made outside the builder is made of
    /// (`health.v1`'s checks): the session, the store its GETs are answered
    /// from, the stamp minter, and the service's close.
    pub(crate) fn state_parts(
        &self,
    ) -> (
        zenoh::Session,
        Arc<Store>,
        Arc<Minter>,
        tokio::sync::watch::Receiver<bool>,
    ) {
        (
            self.session.clone(),
            Arc::clone(&self.store),
            Arc::clone(&self.minter),
            self.closed.subscribe(),
        )
    }
}

impl Service {
    pub(crate) fn session(&self) -> &zenoh::Session {
        &self.session
    }

    /// What it reads a descriptor through (core §3.3): the catalog it
    /// writes under and the revisions it implements, each other revision a
    /// compact descriptor names retrieved (§8.4). An instance of its own
    /// address names its revisions, so a peer's reads with none retrieved.
    pub(crate) fn held(&self) -> crate::presence::Held {
        crate::presence::Held::new(
            Arc::new(self.catalog.as_deref().into_iter().cloned().collect()),
            self.impls
                .iter()
                .map(|s| Arc::new(s.imp.contract().clone()))
                .collect(),
        )
        .retrieving()
    }

    pub(crate) fn served(&self) -> Arc<Served> {
        Arc::clone(&self.served)
    }

    pub(crate) fn store(&self) -> Arc<Store> {
        Arc::clone(&self.store)
    }

    pub(crate) fn config(&self) -> &ServiceConfig {
        &self.config
    }

    pub(crate) fn impls(&self) -> &[ImplState] {
        &self.impls
    }

    pub(crate) fn roles(&self) -> &[Role] {
        &self.roles
    }

    pub(crate) fn ops(&self) -> &crate::operation::Ops {
        &self.ops
    }
}
