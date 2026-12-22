//! `config.v1` in the runtime: changing a running service's configuration
//! (`spec/profiles/config/v1.md`, #768).
//!
//! The owner's half of the profile. Every rule a fixture can check is
//! `zenkey-model`'s ([`zenkey_model::config`]): the validators, the window,
//! redaction, and [`Owner`], a pure state machine of one owner's
//! configuration. This module wraps that machine and adds what it cannot
//! do: the five operations served, the device's acts performed, the
//! deadline timer, the persisted layer written, and the view, the status
//! and the change events put, on the standard contract, embedded.
//!
//! ```text
//! ServiceBuilder::config_v1(startup, device) ─▶ Configuration: implements config.v1,
//!        │      serves set/{group} over the template, confirm, cancel, extend, and
//!        │      persist (or lists it unavailable, cause config), puts the view and the
//!        │      status, spawns the timer
//!        ▼ start()
//!   a call ─▶ Owner::set / confirm / cancel / extend ─▶ Step
//!              Step::Act ─▶ Device::apply / undo ─▶ Owner::finish ─▶ … ─▶ Done
//!              Done ─▶ the view and the status put (on a change), the events, then the reply
//!   the timer, at Owner::next_due ─▶ Owner::due ─▶ the reach apply, or the undo
//!   a desired document ─▶ Owner::converge ─▶ one set per group, then the report
//! ```
//!
//! | Rule | Here |
//! |---|---|
//! | §2.1 exposure; `persist` optional | every resource served; `persist` without a persisted layer is listed unavailable, cause `config`, and the core answers it before any handler (O3) |
//! | §2.3 the view and the status put before §8.2 step 4, on every change, confirmed every 30 s, never re-put, never deleted | put when [`ServiceBuilder::config_v1`] declares them; after every step that changes either, before the call's reply; the contract uses `freshness.v2`, so the heartbeat covering `config.v1` ([`crate::heartbeat`]) vouches for both every 28.5 s, from their `freshness.ttl_s = 60` (`freshness.v2` §2.4); no call deletes them |
//! | §2.5 the order of refusals | the core's first (O2's `fanout_forbidden`, O3's `unavailable`, a key that names no member, a request that does not decode), then [`Owner::set`]'s rows 1 to 14 |
//! | §2.6–§2.11 changes, tokens, joining, the window, hot and reach, the undo once | [`Owner`]; each [`Act`] performed once on the [`Device`], its result reported with [`Owner::finish`] |
//! | §2.7 one act at a time, `busy` meanwhile | the owner is unlocked while the device acts, so a call that arrives meanwhile is answered `busy` by the model, never queued |
//! | §2.8 the deadline; §2.9 `apply_at` | the timer sleeps until [`Owner::next_due`] and calls [`Owner::due`]; every call wakes it |
//! | §2.12 a restart is a rollback; a re-mint is a restart | a new service is a new instance: [`Owner::start`] from the startup values, nothing pending, no key held; [`crate::Service::new_epoch`] restarts the configuration in place: a pending change cancelled, the device returned ([`Device::restore_startup`]), then [`Owner::restart`] (below) |
//! | §2.13 persist | [`Device::persist_ready`] first (`unavailable`, cause `config`), then [`Owner::persist_plan`] (the values the last change set, text 0.2), the write ([`Device::persist`]; a failure is `internal`), then [`Owner::persisted`]; the owner stays locked through the write |
//! | §2.14 idempotency keys | [`Owner::set`] keeps each first answer 300 s; a restart forgets them |
//! | §2.15 sensitive values | the model's view, status, replies and edits; each request logged by [`log_request`], the device's words logged by [`device_words`] |
//! | §2.16 the startup allowlist | each group's [`GroupDecl::writable`] in [`Startup::schema`]; a group outside it answered `unavailable`, cause `config`, by the handler (core §5.1, 0.28) |
//! | §2.17 one event per change; the rate | each event [`Owner`] ends a change with, on `events/change/<occurrence>`; the rate kept by row 12, from [`Startup::events`] |
//! | §2.18 desired state | [`Configuration::set_desired`]: [`Owner::converge`] in the timer's task, one `set` per group, the report in the view and the status |
//! | §2.18 fed through `desired.v1` (text 0.4, 0.5; `desired.v1` §2.16) | [`crate::ServiceBuilder::desired_config`]: each act `desired.v1`'s reader starts converges its document whatever the revision, and a delete reverts each parameter a non-refused document named to its startup value ([`Owner::baseline_document`]), the view and the status carrying no `desired` after it |
//!
//! **The device is the application's** ([`Device`]): it applies a group,
//! runs the undo, and writes the persisted layer, each async and fallible.
//! Its words are logged only where [`device_words`] lets them be. An act
//! runs on a task of its own, so a device that panics is a refused apply,
//! or a failed undo with nothing read back, never an owner left busy.
//!
//! **A restart is a new service.** A process that restarts builds a new
//! [`ServiceBuilder`], which mints a new instance id (core §1.5) and starts
//! the owner from its startup values: the persisted layer's, the startup
//! file's, the defaults (§2.12). Nothing of the old instance carries over
//! but what the application passes in [`Startup`]: the persisted layer,
//! and the instants of the change events of the last hour
//! ([`Configuration::published`]), which keep the event's rate. A rate
//! bounds each member of the template, `events/change` is one member per
//! service, and a re-mint does not reset it (core §2.7), so an application
//! that keeps no such record lets a restarted owner publish up to 600 more
//! change events within the hour.
//!
//! **A re-mint is a restart** (§2.12): [`crate::Service::new_epoch`] on a
//! running service restarts its configuration in the new instance, with
//! its device running its startup values first:
//!
//! ```text
//! new_epoch ─▶ Configuration::restarting: a pending change cancelled, as `cancel` does
//!                 (its undo, its event); then Owner::restart_plan, each parameter off
//!                 its startup value ─▶ Device::restore_startup, once, if any; the owner held
//!          ─▶ the new instance's descriptor and run ─▶ Restarting::start: Owner::restart
//!                 (revision 0, nothing pending, no last change, no key held, the last
//!                 hour's events kept), the view and the status put ─▶ the tokens
//! ```
//!
//! Refused, the instance running on, while an act is in flight, when a
//! parameter set at runtime starts unknown (nothing returns it), when the
//! device refuses to return (by default it cannot, so a device that does
//! not implement it re-mints only while it runs its startup values), and
//! for an owner fed through `desired.v1`, which would act again on its
//! document (`desired.v1` §2.16). A cancel made before a refusal stays
//! made. A late confirm with a token of the old instance is `not_found`:
//! the new instance mints `<instance>-<n>` of its own (§2.6). A new run
//! within the instance ([`crate::Service::new_run`], core §4.3) restarts
//! nothing.
//!
//! **The contract is the published bundle**, revision 1.1
//! ([`FINGERPRINT`]), the one that uses `freshness.v2` (text 0.9, #978's
//! F4), embedded byte for byte from
//! `spec/profiles/.history/config.v1/` and served as it is, as `health.v1`'s
//! is ([`crate::health`]).
//!
//! **The owner's clock** is this host's system clock, to the millisecond,
//! shifted by [`Configuration::simulate_offset`] in a test. `apply_at` and
//! `deadline` are instants on it (§2.8). Every window is counted on the
//! time elapsed since the owner started, which a step of the system clock
//! does not move (#1278): a deadline, an `apply_at`, the 300 s a key is held
//! and the hour of the event's rate. The time the host is suspended counts
//! (#1287, Linux's `CLOCK_BOOTTIME`): a window that ends while it sleeps is
//! acted on within a second of its resuming. A step, as a node that sets its time
//! after it starts makes ([`Configuration::simulate_step`] in a test),
//! moves the instants stated after it, and an instant stated before it is
//! off by the step.

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use zenkey_model::config::{
    self as model, Act, ControlOp, ControlRequest, Converge, DeviceResult, Done, Owner, Refusal,
    SetRequest, Start, Step, Time,
};
use zenkey_model::descriptor::Cause;
use zenkey_model::grammar::IfaceId;
use zenkey_model::template::Bindings;

pub use zenkey_model::config::{
    Class, ConfigChangeEvent, ConfigStatus, ConfigView, DesiredConfig, DesiredReport, GroupDecl,
    Kind, ParamDecl, Restore, Schema, Source, Value, device_words, log_request,
};

use crate::call::{BoxFuture, OpError};
use crate::error::{Error, Result};
use crate::implementation::Implementation;
use crate::operation::{Call, OperationServer};
use crate::service::ServiceBuilder;
use crate::state::StateWriter;
use crate::writer::EventWriter;

/// The standard contract's bundle, revision 1.1 as published in
/// `spec/profiles/.history/config.v1/` (§3), byte for byte: it uses
/// `freshness.v2`, so its owner's heartbeat confirms the view and the
/// status.
/// The crate reads it through `bundles/`, a link to that file, so its
/// package carries the bytes (#929).
pub const BUNDLE: &[u8] = include_bytes!(
    "../bundles/config.v1/4778b0aae3ce092a5a61386c8616cd4470534e354b35bdc9666c75c601ad4501.bundle.json"
);

/// Its fingerprint (§3).
pub const FINGERPRINT: &str = "4778b0aae3ce092a5a61386c8616cd4470534e354b35bdc9666c75c601ad4501";

/// The read-back, as the descriptor names it (§2.3).
pub const VIEW: &str = "state/view";
/// The compact status, as the descriptor names it (§2.19).
pub const STATUS: &str = "state/status";
/// The set operation's template (§2.5).
pub const SET: &str = "@op/set/{group}";
/// `confirm` (§2.10).
pub const CONFIRM: &str = "@op/confirm";
/// `cancel` (§2.10).
pub const CANCEL: &str = "@op/cancel";
/// `extend` (§2.10).
pub const EXTEND: &str = "@op/extend";
/// `persist`, optional (§2.13).
pub const PERSIST: &str = "@op/persist";
/// The change event (§2.17).
pub const CHANGE: &str = "events/change";

/// How long past a pending change's deadline a document fed through
/// `desired.v1` waits for that change to end (its undo at the deadline, or
/// a confirm's act), before its act gives up (`desired.v1` §2.16, §2.7).
pub const DESIRED_WAIT_PAST_DEADLINE: Duration = Duration::from_secs(5);

/// How long such a document waits on an act in flight with no change
/// pending, which no deadline bounds, before its act gives up.
pub const DESIRED_WAIT_IN_FLIGHT: Duration = Duration::from_secs(60);

/// Why a document fed through `desired.v1` was not taken to its end: the
/// refusal of a `set` it made, or the wait it gave up (`desired.v1` §2.16).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DesiredEnd {
    /// The owner's own report: converged, refused or failed (§2.18).
    Report(DesiredReport),
    /// It gave up waiting for a change pending, or an act in flight, to
    /// end, or the service closed; why, for a person. What converged before
    /// the wait stays applied.
    GaveUp(String),
}

/// Why `persist` is listed unavailable without a persisted layer (§2.13).
pub const NO_LAYER: &str = "this service has no persisted layer (config.v1 §2.13)";

static IMPLEMENTATION: LazyLock<Implementation> = LazyLock::new(|| {
    Implementation::from_bundle(BUNDLE).expect("the published config.v1 bundle verifies")
});

/// The standard contract's interface id, `config.v1`.
#[must_use]
pub fn iface() -> IfaceId {
    model::IFACE.parse().expect("config.v1 is an interface id")
}

/// The standard contract, implemented from the embedded bundle: what
/// [`ServiceBuilder::config_v1`] implements, and what a reader of
/// `config.v1` is compiled against (R4).
#[must_use]
pub fn implementation() -> Implementation {
    IMPLEMENTATION.clone()
}

/// Values by group and parameter: a startup layer, the persisted layer,
/// what a device reads back.
pub type Values = BTreeMap<String, BTreeMap<String, Value>>;

/// What an owner starts from (§2.2, §2.3, §2.8, §2.13): its schema, its
/// startup layers and its device's facts. Every instance starts from
/// these, never from a runtime change of an earlier one (§2.12).
#[derive(Debug, Clone, Default)]
pub struct Startup {
    /// The groups and their parameters, each group's class and whether the
    /// startup allowlist lets a `set` reach it ([`GroupDecl::writable`],
    /// §2.16). At most 16 groups.
    pub schema: Schema,
    /// The owner's defaults, `source: default`.
    pub defaults: Values,
    /// Its startup file's values, `source: file`, over the defaults.
    pub file: Values,
    /// The persisted layer's values, `source: overlay`, over both; `None`
    /// when the owner has no persisted layer, which lists `persist`
    /// unavailable (§2.13). A parameter in no layer starts unknown.
    pub persisted: Option<Values>,
    /// The floor, in seconds, at least 1 (§2.8).
    pub floor_s: u64,
    /// How long after receiving a reach `set` its device applies it: the
    /// `apply_at` it states (§2.9), below the floor.
    pub apply_after: Duration,
    /// When the service's change events were published within the last
    /// hour, by an earlier instance: the record that keeps the event's rate
    /// across a restart (§2.17, core §2.7), from
    /// [`Configuration::published`].
    pub events: Vec<SystemTime>,
}

impl Startup {
    fn start(&self, service: String, instance: String) -> Result<Owner> {
        let mut startup: BTreeMap<String, BTreeMap<String, (Value, Source)>> = BTreeMap::new();
        for (layer, source) in [
            (&self.defaults, Source::Default),
            (&self.file, Source::File),
        ] {
            for (g, ps) in layer {
                for (p, v) in ps {
                    startup
                        .entry(g.clone())
                        .or_default()
                        .insert(p.clone(), (v.clone(), source));
                }
            }
        }
        // config.v1's wire names three kinds (§2.2). An enum and a
        // fixed-point kind are config.v2's, whose record carries them.
        // So is a text with a bound: config.v1's text is any string, and
        // its view would not state a bound this owner held a caller to.
        for g in &self.schema.groups {
            if let Some(p) = g
                .parameters
                .iter()
                .find(|p| matches!(p.kind, Kind::Text { max_bytes: Some(_) }))
            {
                return Err(Error::Contract(format!(
                    "config.v1: {}.{} is a text with a bound, which config.v1 does not state \
                     (§2.2); config.v2 serves one",
                    g.name, p.name
                )));
            }
            if let Some(p) = g
                .parameters
                .iter()
                .find(|p| matches!(p.kind, Kind::Enum { .. } | Kind::Fixed { .. }))
            {
                return Err(Error::Contract(format!(
                    "config.v1: {}.{} is of kind {}, which config.v1 does not name (§2.2); \
                     config.v2 serves one",
                    g.name,
                    p.name,
                    p.kind.as_str()
                )));
            }
        }
        Owner::start(Start {
            service,
            instance,
            schema: self.schema.clone(),
            startup,
            overlay: self.persisted.clone().unwrap_or_default(),
            floor_s: self.floor_s,
            apply_after: self.apply_after,
            persist: self.persisted.is_some(),
            events: self.events.iter().map(|t| time_of(*t)).collect(),
        })
        .map_err(|e| Error::Contract(format!("config.v1: {e}")))
    }
}

/// A failed undo (§2.11): the device's words, and what the owner reads back
/// from it, `{group: {parameter: value}}`, a parameter not in it unknown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UndoFailed {
    /// The device's words. Logged only where [`device_words`] lets them be.
    pub words: String,
    /// What the device holds now, as far as it can tell.
    pub readback: Values,
}

/// The device a `config.v1` owner configures: the application's
/// (§0, "Device"). The runtime calls it for one act at a time, and never
/// while it holds another act in flight (§2.7).
///
/// The futures are boxed ([`BoxFuture`]) so that a device is a trait
/// object: write `Box::pin(async move { … })`. A method must not call back
/// into the [`Configuration`], which waits for it.
pub trait Device: Send + Sync + 'static {
    /// Applies `values` to `group` (§2.9), whole or not at all: `Err` is
    /// the device's refusal, in its words, and leaves nothing applied. A
    /// hot group's refusal is the call's `device-refused`; a reach group's,
    /// at its `apply_at`, ends the change by its undo.
    fn apply<'a>(
        &'a self,
        group: &'a str,
        values: &'a BTreeMap<String, Value>,
    ) -> BoxFuture<'a, std::result::Result<(), String>>;

    /// The undo, once (§2.11): restores each parameter to its value before
    /// the change. Never retried, whatever it returns. `Err` ends the
    /// change `partial`, and what it reads back is the truth the view then
    /// shows.
    fn undo<'a>(
        &'a self,
        restore: &'a [Restore],
    ) -> BoxFuture<'a, std::result::Result<(), UndoFailed>>;

    /// Whether the persisted layer can be written now (§2.13): `Err`, with
    /// why, answers `persist` `unavailable` with cause `config`, first of
    /// its refusals. By default it can.
    fn persist_ready(&self) -> std::result::Result<(), String> {
        Ok(())
    }

    /// Writes the last change's values into the persisted layer (§2.13),
    /// never a sensitive one: the model refuses that change first. `Err`
    /// answers `internal` (a full disk, say), and nothing reads `overlay`.
    /// Called only when [`Startup::persisted`] is `Some`.
    fn persist<'a>(
        &'a self,
        entries: &'a Values,
    ) -> BoxFuture<'a, std::result::Result<(), String>> {
        let _ = entries;
        Box::pin(async { Err("this device has no persisted layer".to_owned()) })
    }

    /// Returns the device to its startup values before its service
    /// re-mints (§2.12, "A re-mint is a restart";
    /// [`crate::Service::new_epoch`]): each entry is a parameter whose
    /// running value is not its startup value, at that value
    /// ([`Owner::restart_plan`]). Called once, with nothing pending, and
    /// only when some parameter must move. `Err`, in the device's words,
    /// refuses the re-mint, and the instance runs on. By default it
    /// cannot, so a re-mint is refused while a runtime change stands.
    ///
    /// A device that reset on its own, its runtime values lost, is told
    /// only what the owner's view says runs off its startup values: one
    /// that must apply its startup layer again after a reset does so as it
    /// does at a process's start, which is the application's.
    fn restore_startup<'a>(
        &'a self,
        restore: &'a [Restore],
    ) -> BoxFuture<'a, std::result::Result<(), String>> {
        let _ = restore;
        Box::pin(async {
            Err("this device cannot return to its startup values in place".to_owned())
        })
    }
}

/// The instant `t` on the owner's clock (§2.8).
pub(crate) fn time_of(t: SystemTime) -> Time {
    let ms = t
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or_else(|e| -i64::try_from(e.duration().as_millis()).unwrap_or(i64::MAX));
    Time::from_millis(ms)
}

/// The time since this host booted, the time it was suspended counted;
/// `None` where the host has no such clock.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn since_boot() -> Option<Duration> {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `clock_gettime` writes one `timespec` through a valid pointer.
    let rc = unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &raw mut t) };
    if rc != 0 {
        return None;
    }
    Some(Duration::new(
        u64::try_from(t.tv_sec).ok()?,
        u32::try_from(t.tv_nsec).ok()?,
    ))
}

/// No clock of this host is known here to count a suspend.
#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn since_boot() -> Option<Duration> {
    None
}

/// The instant an owner started, on a clock that counts the time its host
/// is suspended where the host has one (§2.8, #1287).
enum Started {
    Boot(Duration),
    Monotonic(std::time::Instant),
}

impl Started {
    fn now() -> Self {
        since_boot().map_or_else(|| Self::Monotonic(std::time::Instant::now()), Self::Boot)
    }

    fn elapsed(&self) -> Duration {
        match self {
            Self::Boot(at) => since_boot().unwrap_or(*at).saturating_sub(*at),
            Self::Monotonic(at) => at.elapsed(),
        }
    }
}

/// The longest an owner sleeps before it reads its clock again: a timer
/// stops while the host is suspended, and the clock does not.
const SLICE: Duration = Duration::from_secs(1);

/// The owner's two clocks (§2.8, #1278): the time elapsed since it
/// started, counted from this host's system clock at the start, on which
/// every window is counted (the `now` [`Owner`] is given), and the wall
/// clock, this host's system clock, on which the instants it states are.
/// A step of the system clock moves the wall clock alone, and a suspend of
/// the host both (#1287). Both are shifted
/// by [`Configuration::simulate_offset`], as time passing would; only the
/// wall clock by [`Configuration::simulate_step`]. A tokio runtime whose
/// time is paused moves neither: its timers alone. `config.v2`'s owner
/// keeps one too ([`crate::config_v2`]).
pub(crate) struct OwnerClock {
    /// The system clock at the start.
    origin: Time,
    started: Started,
    offset_ms: AtomicI64,
    step_ms: AtomicI64,
}

impl OwnerClock {
    pub(crate) fn new() -> Self {
        Self {
            started: Started::now(),
            origin: time_of(SystemTime::now()),
            offset_ms: AtomicI64::new(0),
            step_ms: AtomicI64::new(0),
        }
    }

    /// The time elapsed, as an instant from the start's system clock, and
    /// how far the wall clock reads ahead of it, in milliseconds, at one
    /// reading: what [`Owner::set_wall_offset`] is set to before a call.
    pub(crate) fn read(&self) -> (Time, i64) {
        let elapsed = i64::try_from(self.started.elapsed().as_millis()).unwrap_or(i64::MAX);
        let wall = time_of(SystemTime::now());
        let offset = self.offset_ms.load(Ordering::Relaxed);
        let now = self.origin.shifted(elapsed).shifted(offset);
        let wall = wall
            .shifted(offset)
            .shifted(self.step_ms.load(Ordering::Relaxed));
        (now, wall.millis().saturating_sub(now.millis()))
    }

    /// Waits until the time elapsed reads `t`, reading it again at least
    /// once a [`SLICE`]: after a suspend, a timer still has all it had left.
    pub(crate) async fn until(&self, t: Time) {
        loop {
            let left = t.millis().saturating_sub(self.read().0.millis());
            let Ok(left @ 1..) = u64::try_from(left) else {
                return;
            };
            tokio::time::sleep(Duration::from_millis(left).min(SLICE)).await;
        }
    }

    /// The wall clock now.
    pub(crate) fn wall(&self) -> Time {
        let (now, ahead) = self.read();
        now.shifted(ahead)
    }

    /// The time elapsed now, as an instant, with `owner`'s wall offset set
    /// at the same reading.
    pub(crate) fn now(&self, owner: &mut Owner) -> Time {
        let (now, ahead) = self.read();
        owner.set_wall_offset(ahead);
        now
    }

    pub(crate) fn simulate_offset(&self, ms: i64) {
        self.offset_ms.store(ms, Ordering::Relaxed);
    }

    pub(crate) fn simulate_step(&self, ms: i64) {
        self.step_ms.store(ms, Ordering::Relaxed);
    }
}

pub(crate) fn system_of(t: Time) -> SystemTime {
    match u64::try_from(t.millis()) {
        Ok(ms) => UNIX_EPOCH + Duration::from_millis(ms),
        Err(_) => UNIX_EPOCH - Duration::from_millis(t.millis().unsigned_abs()),
    }
}

/// Performs one act on `device`, on a task of its own, and says what the
/// device said: a device that panics is a refused apply, or a failed undo
/// with nothing read back, never an owner left busy. `config.v2`'s owner
/// performs its acts so too ([`crate::config_v2`]).
pub(crate) async fn perform(device: &Arc<dyn Device>, act: &Act) -> DeviceResult {
    let device = Arc::clone(device);
    let owned = act.clone();
    let joined = tokio::spawn(async move {
        match &owned {
            Act::Apply { group, values } => device
                .apply(group, values)
                .await
                .map_err(DeviceResult::Refused),
            Act::Undo { restore } => device
                .undo(restore)
                .await
                .map_err(|f| DeviceResult::Failed {
                    words: f.words,
                    readback: f.readback,
                }),
        }
    })
    .await;
    match joined {
        Ok(Ok(())) => DeviceResult::Ok,
        Ok(Err(r)) => r,
        Err(e) => {
            let words = format!("the device's act did not complete: {e}");
            match act {
                Act::Apply { .. } => DeviceResult::Refused(words),
                Act::Undo { .. } => DeviceResult::Failed {
                    words,
                    readback: Values::new(),
                },
            }
        }
    }
}

/// A model refusal as the core's envelope (§2.5): `unavailable` with cause
/// `config`, `app` with the `ConfigError`, every other code bare.
fn envelope(r: Refusal) -> OpError {
    match r.code {
        model::Code::InvalidRequest => OpError::invalid_request(r.message),
        model::Code::NotFound => OpError::not_found(r.message),
        model::Code::Unavailable => OpError::unavailable(Cause::Config, r.message),
        model::Code::Forbidden => OpError::forbidden(r.message),
        model::Code::Busy => OpError::busy(r.message),
        model::Code::App => match &r.app {
            Some(detail) => OpError::app(r.message, detail),
            None => OpError::app_without_detail(r.message),
        },
    }
}

/// The call metadata a call claims (core O7), as the model takes it.
pub(crate) fn claimed(call: &Call) -> model::Call {
    let m = call.metadata();
    model::Call {
        actor: m.and_then(|m| m.actor.clone()),
        request_id: m.and_then(|m| m.request_id.clone()),
    }
}

/// How many times a re-mint cancels a pending change before it gives up: a
/// call can start another while the cancel acts.
pub(crate) const RESTART_TRIES: usize = 4;

/// A configuration readied to restart in a new instance (§2.12), from
/// [`Configuration::restarting`]: nothing pending, its device at its
/// startup values, its owner held so that no call lands before
/// [`Restarting::start`]. Dropped unstarted (the re-mint failed after it),
/// the old instance runs on, and says so.
pub(crate) struct Restarting<'a> {
    inner: &'a Inner,
    core: Option<tokio::sync::MutexGuard<'a, Core>>,
}

impl Restarting<'_> {
    /// The configuration restarts in `instance` (§2.12): from its startup
    /// values and persisted layer, revision 0, nothing pending, no last
    /// change, no idempotency key held, the last hour's change events still
    /// counted (§2.17); a document given by [`Configuration::set_desired`]
    /// acted on again, as a restart's is. Its view and status are put now,
    /// under the run written now, before the new instance's tokens (§2.3).
    pub(crate) async fn start(mut self, instance: &str) {
        let Some(mut c) = self.core.take() else {
            return;
        };
        c.owner = c.owner.restart(instance);
        c.first.clear();
        c.acted = None;
        c.named.clear();
        c.enqueue(&[]);
        *self.inner.instance.write().expect("not poisoned") = instance.to_owned();
        drop(c);
        tracing::info!(
            service = %self.inner.service, instance = %instance,
            "config.v1: restarted in a new instance, from its startup values (§2.12)"
        );
        self.inner.flush().await;
        self.inner.wake.notify_one();
    }
}

impl Drop for Restarting<'_> {
    fn drop(&mut self) {
        if self.core.is_some() {
            tracing::warn!(
                service = %self.inner.service, instance = %self.inner.instance(),
                "config.v1: the re-mint failed after the device returned to its startup values; \
                 the view may name values it no longer runs: close this service and start another"
            );
        }
    }
}

/// What a step left to publish, in order: the view after it, and the events
/// it ended changes with.
struct Out {
    view: ConfigView,
    events: Vec<ConfigChangeEvent>,
}

/// The owner and what it owes the bus. Every step is taken under its lock;
/// a device act is performed with it released.
struct Core {
    owner: Owner,
    /// Published in order by whoever flushes next.
    queue: VecDeque<Out>,
    /// The desired document held, the latest given (§2.18).
    desired: Option<DesiredConfig>,
    /// The revision of the last document acted on.
    acted: Option<u64>,
    /// The parameters the documents fed through `desired.v1` named since
    /// the last revert, refused ones aside: what a delete reverts
    /// (`desired.v1` §2.16).
    named: std::collections::BTreeSet<(String, String)>,
    /// The bytes each idempotency key's first answer went out as, for as
    /// long as the owner holds it (§2.14): a retry gets them again, its
    /// as-of mark the first answer's (core §5.1, "An answer sent again").
    first: BTreeMap<String, Sent>,
}

/// An answer's bytes as they went out: a value form, or an error form.
#[derive(Debug, Clone)]
struct Sent {
    form: Vec<u8>,
    error: bool,
}

impl Core {
    /// Queues the view as it stands, and `events`, for the next flush.
    fn enqueue(&mut self, events: &[ConfigChangeEvent]) {
        let view = self.owner.view();
        self.queue.push_back(Out {
            view,
            events: events.to_vec(),
        });
    }

    /// Queues what a step answered: a step that acts changes nothing a
    /// reader may see until its act ends.
    fn after(&mut self, step: &Step) {
        if let Step::Done(d) = step {
            self.enqueue(&d.events);
        }
    }
}

/// A service's `config.v1` (§2), from [`ServiceBuilder::config_v1`], and
/// again from [`crate::Service::config_v1`] once it runs.
///
/// A clone is the same handle. Its operations are served, and its timer
/// runs, until the service closes or drops; the handle stays readable
/// after.
#[derive(Clone)]
pub struct Configuration {
    inner: Arc<Inner>,
}

struct Inner {
    iface: IfaceId,
    /// The owner's address, `<system>/<service>`, as the view names it.
    service: String,
    /// The instance id it runs in: the service's, moved at a re-mint
    /// ([`Restarting::start`]).
    instance: std::sync::RwLock<String>,
    /// Fed through `desired.v1` ([`crate::ServiceBuilder::desired_config`]):
    /// its re-mint is refused (`desired.v1` §2.16).
    fed: std::sync::atomic::AtomicBool,
    schema: Schema,
    device: Arc<dyn Device>,
    core: tokio::sync::Mutex<Core>,
    /// The view last put; held while a flush puts, so puts go in order.
    published: tokio::sync::Mutex<Option<ConfigView>>,
    view: StateWriter,
    status: StateWriter,
    change: EventWriter,
    /// Every step, every desired document and every clock shift wakes the
    /// timer.
    wake: tokio::sync::Notify,
    clock: OwnerClock,
    /// The five operations' servers, until the service closes
    /// ([`Configuration::shutdown`]) or drops (the timer, as it ends). Their
    /// handlers hold this `Inner`, so taking them out is what frees it.
    servers: std::sync::Mutex<Vec<OperationServer>>,
    /// The service's close: a document fed through `desired.v1` stops
    /// waiting at it.
    closed: tokio::sync::watch::Receiver<bool>,
}

impl Configuration {
    /// Implements `config.v1` on `b` (§2.1): the contract, the view and the
    /// status put, the operations served, the timer spawned.
    pub(crate) async fn declare(
        b: &mut ServiceBuilder,
        imp: Implementation,
        startup: Startup,
        device: Arc<dyn Device>,
    ) -> Result<Self> {
        let rt = tokio::runtime::Handle::try_current()
            .map_err(|e| Error::Contract(format!("config.v1 needs a tokio runtime: {e}")))?;
        let addr = b.address()?.clone();
        let instance = b.instance().to_string();
        let owner = startup.start(addr.to_string(), instance.clone())?;
        let iface = imp.iface().clone();
        b.implement(imp)?;
        let none = Bindings::new();
        let view = b.declare_state_writer(&iface, VIEW, &none).await?;
        let status = b.declare_state_writer(&iface, STATUS, &none).await?;
        let change = b.event_writer(&iface, CHANGE, &none)?;
        let (_, _, _, closing) = b.state_parts();
        let inner = Arc::new(Inner {
            iface: iface.clone(),
            service: addr.to_string(),
            instance: std::sync::RwLock::new(instance),
            fed: std::sync::atomic::AtomicBool::new(false),
            schema: startup.schema.clone(),
            device,
            core: tokio::sync::Mutex::new(Core {
                owner,
                queue: VecDeque::new(),
                desired: None,
                acted: None,
                named: std::collections::BTreeSet::new(),
                first: BTreeMap::new(),
            }),
            published: tokio::sync::Mutex::new(None),
            view,
            status,
            change,
            wake: tokio::sync::Notify::new(),
            clock: OwnerClock::new(),
            servers: std::sync::Mutex::new(Vec::new()),
            closed: closing,
        });
        // §2.3: the view and the status before §8.2 step 4, put here, before
        // the descriptor lists config.v1 and before any token.
        inner.core.lock().await.enqueue(&[]);
        inner.flush().await;

        let mut servers: Vec<OperationServer> = Vec::new();
        let i = Arc::clone(&inner);
        servers.push(
            b.serve(&iface, SET, None, move |call| {
                let i = Arc::clone(&i);
                async move { i.on_set(call).await }
            })
            .await?,
        );
        for (resource, op) in [
            (CONFIRM, ControlOp::Confirm),
            (CANCEL, ControlOp::Cancel),
            (EXTEND, ControlOp::Extend),
        ] {
            let i = Arc::clone(&inner);
            servers.push(
                b.serve(&iface, resource, Some(&none), move |call| {
                    let i = Arc::clone(&i);
                    async move { i.on_control(op, call).await }
                })
                .await?,
            );
        }
        if startup.persisted.is_some() {
            let i = Arc::clone(&inner);
            servers.push(
                b.serve(&iface, PERSIST, Some(&none), move |call| {
                    let i = Arc::clone(&i);
                    async move { i.on_persist(call).await }
                })
                .await?,
            );
        } else {
            b.unavailable(&iface, PERSIST, Cause::Config, Some(NO_LAYER))?;
        }

        *inner.servers.lock().expect("not poisoned") = servers;
        // The timer: until the service closes or drops, when the servers go
        // with it.
        let (_, _, _, closed) = b.state_parts();
        rt.spawn(Arc::clone(&inner).run(closed));
        let cfg = Self { inner };
        b.config_v1 = Some(cfg.clone());
        Ok(cfg)
    }

    /// Undeclares the operations' servers, and waits for it: the service
    /// closes ([`crate::Service::close`]), after its tokens. A restarted
    /// instance then never shares a key with this one.
    pub(crate) async fn shutdown(&self) -> Result<()> {
        let servers = std::mem::take(&mut *self.inner.servers.lock().expect("not poisoned"));
        for s in servers {
            s.undeclare().await?;
        }
        Ok(())
    }

    /// `config.v1`.
    #[must_use]
    pub fn iface(&self) -> &IfaceId {
        &self.inner.iface
    }

    /// The instance id the configuration runs in (§2.3), the service's.
    #[must_use]
    pub fn instance(&self) -> String {
        self.inner.instance()
    }

    /// Fed through `desired.v1` from now on
    /// ([`crate::ServiceBuilder::desired_config`]).
    pub(crate) fn fed_by_desired(&self) {
        self.inner.fed.store(true, Ordering::Relaxed);
    }

    /// Readies a re-mint (§2.12, "A re-mint is a restart";
    /// [`crate::Service::new_epoch`]): nothing pending, a pending change
    /// cancelled as `cancel` does, its event published; the device
    /// returned to its startup values where a runtime change left a
    /// parameter elsewhere ([`Device::restore_startup`]); then the owner
    /// held, so that no call lands until the new instance starts it
    /// ([`Restarting::start`]).
    ///
    /// # Errors
    ///
    /// [`Error::Contract`], the instance running on (a cancel made stays
    /// made): fed through `desired.v1`; an act in flight (§2.7); a
    /// parameter set at runtime that starts unknown; the device's refusal
    /// to return; a change pending again at every try.
    pub(crate) async fn restarting(&self) -> Result<Restarting<'_>> {
        let i = &*self.inner;
        if i.fed.load(Ordering::Relaxed) {
            return Err(Error::Contract(
                "config.v1: a re-mint is a restart (config.v1 §2.12), which an owner fed through \
                 desired.v1 refuses while it runs (desired.v1 §2.16): close this service and \
                 start another"
                    .to_owned(),
            ));
        }
        // A call can start another change while the cancel acts, so it is
        // tried a few times.
        for _ in 0..RESTART_TRIES {
            let mut c = i.core.lock().await;
            if c.owner.in_flight() {
                return Err(Error::Contract(
                    "config.v1: an act is in flight (config.v1 §2.7), so the re-mint is \
                     refused: try again once it ends"
                        .to_owned(),
                ));
            }
            let pending = c.owner.view().pending.map(|p| p.token);
            let Some(token) = pending else {
                let plan = c.owner.restart_plan().map_err(|(g, p)| {
                    Error::Contract(format!(
                        "config.v1 §2.12: {g}.{p} runs a runtime value and starts unknown, so \
                         nothing returns the device to its startup values: close this service \
                         and start another"
                    ))
                })?;
                if !plan.is_empty() {
                    i.restore(&plan).await?;
                }
                return Ok(Restarting {
                    inner: i,
                    core: Some(c),
                });
            };
            tracing::info!(
                service = %i.service, instance = %i.instance(),
                token = %token,
                "config.v1: the pending change is cancelled, for a re-mint (§2.12)"
            );
            let req = ControlRequest {
                token,
                confirm_s: None,
                answer: None,
            };
            let now = i.clock.now(&mut c.owner);
            let step = c.owner.cancel(now, &req, &model::Call::default());
            c.after(&step);
            drop(c);
            let done = i.drive(step).await;
            i.flush().await;
            i.wake.notify_one();
            if let Some(Err(r)) = done.reply {
                return Err(Error::Contract(format!(
                    "config.v1: the pending change was not cancelled for a re-mint: {} ({})",
                    r.message,
                    r.code.as_str()
                )));
            }
        }
        Err(Error::Contract(
            "config.v1: a change was pending again at every try, so the re-mint is refused"
                .to_owned(),
        ))
    }

    /// The schema served (§2.2).
    #[must_use]
    pub fn schema(&self) -> &Schema {
        &self.inner.schema
    }

    /// The read-back as the owner holds it now (§2.3). Between an act's
    /// start and its end it may run ahead of the view last put, which is
    /// what a reader sees.
    pub async fn view(&self) -> ConfigView {
        self.inner.core.lock().await.owner.view()
    }

    /// The compact status as the owner holds it now (§2.19).
    pub async fn status(&self) -> ConfigStatus {
        self.inner.core.lock().await.owner.status()
    }

    /// The desired report the view and the status carry (§2.18), if any.
    pub async fn desired(&self) -> Option<DesiredReport> {
        self.inner.core.lock().await.owner.desired().cloned()
    }

    /// Gives the owner a desired document to converge (§2.18), the one a
    /// deployment binds it to: the application reads it through its own
    /// role. The owner refuses it whole, or converges it through one `set`
    /// without a window per group whose values differ, waiting while a
    /// change is pending; the outcome is the `desired` report of the view
    /// and the status. A document whose revision the owner already acted
    /// on is not acted on again in this instance (text 0.3): a later `set`
    /// that changes a value it names does not make it converge again. An
    /// owner whose document comes through `desired.v1`'s reading is fed by
    /// [`crate::ServiceBuilder::desired_config`] instead (`desired.v1`
    /// §2.16), which acts once per version, and reverts on a delete.
    pub async fn set_desired(&self, doc: DesiredConfig) {
        self.inner.core.lock().await.desired = Some(doc);
        self.inner.wake.notify_one();
    }

    /// Converges `doc` now, as `desired.v1` feeds it (§2.18, `desired.v1`
    /// §2.16): whatever its revision, since the reader acts on each version
    /// once and adopts the same document unacted; waiting while a change is
    /// pending, up to [`DESIRED_WAIT_PAST_DEADLINE`] past its deadline (or
    /// [`DESIRED_WAIT_IN_FLIGHT`] on an act in flight with none pending),
    /// and no longer than the service runs; through one `set` without a
    /// window per group whose values differ. Its report is the view's and
    /// the status's, and returned; a wait given up leaves the report as it
    /// was, and is [`DesiredEnd::GaveUp`].
    pub(crate) async fn converge_desired(&self, doc: DesiredConfig) -> DesiredEnd {
        let end = self.inner.converge_doc(&doc, true).await;
        // A refused document applied nothing: none of its parameters is a
        // delete's to revert. A converged or failed one set what it set, and
        // one given up may have set some.
        let refused = matches!(
            &end,
            DesiredEnd::Report(r) if r.outcome == model::DesiredOutcome::Refused
        );
        if !refused {
            let mut c = self.inner.core.lock().await;
            for (g, ps) in &doc.values {
                for p in ps.keys() {
                    c.named.insert((g.clone(), p.clone()));
                }
            }
        }
        self.inner.wake.notify_one();
        end
    }

    /// A delete fed through `desired.v1` (`desired.v1` §2.16, `config.v1`
    /// §2.18, text 0.5): each parameter the documents named since the last
    /// revert back at its startup value, the persisted layer's, else the
    /// startup file's or the default ([`Owner::baseline_document`]), through
    /// one `set` without a window per group that differs, waiting as
    /// [`Configuration::converge_desired`] does; and no `desired` in the
    /// view and the status from then on. `Err`: the refusal of a `set` that
    /// could not restore its group, the groups before it restored, or the
    /// wait given up. Only what was restored is forgotten: the parameters
    /// of the refusing group and of every group after it, or every one on a
    /// wait given up, stay named, so that the next delete reverts them.
    pub(crate) async fn revert_desired(&self) -> std::result::Result<(), DesiredEnd> {
        let doc = {
            let c = self.inner.core.lock().await;
            c.owner
                .baseline_document(c.named.iter().map(|(g, p)| (g.as_str(), p.as_str())))
        };
        let end = self.inner.converge_doc(&doc, false).await;
        let failed = {
            let mut c = self.inner.core.lock().await;
            let failed = match &end {
                DesiredEnd::Report(DesiredReport {
                    refusal: Some(r), ..
                }) => {
                    // Groups converge in the bytewise order of their names:
                    // those before the refusing one were restored.
                    let from = r.group.clone();
                    c.named.retain(|(g, _)| *g >= from);
                    true
                }
                DesiredEnd::Report(_) => {
                    c.named.clear();
                    false
                }
                DesiredEnd::GaveUp(_) => true,
            };
            c.owner.report_desired(None);
            c.enqueue(&[]);
            failed
        };
        self.inner.flush().await;
        self.inner.wake.notify_one();
        if failed { Err(end) } else { Ok(()) }
    }

    /// The desired document this instance holds, the latest given
    /// ([`Configuration::set_desired`]). The binding is the deployment's,
    /// so it survives a restart: an application hands it to the next
    /// instance, which acts on it once, as the first did, its converged
    /// values being runtime changes the restart rolled back (§2.18, §2.12;
    /// text 0.3, F-114).
    pub async fn desired_document(&self) -> Option<DesiredConfig> {
        self.inner.core.lock().await.desired.clone()
    }

    /// When the change events of the last hour were published, on the
    /// owner's clock as it reads now: the record the next instance starts
    /// from ([`Startup::events`]), so the event's rate holds across a
    /// restart (§2.17, core §2.7). The hour is counted on the time elapsed,
    /// so a step of the clock moves each instant with it (#1278).
    pub async fn published(&self) -> Vec<SystemTime> {
        let (now, ahead) = self.inner.clock.read();
        let c = self.inner.core.lock().await;
        c.owner
            .published(now)
            .into_iter()
            .map(|t| system_of(t.shifted(ahead)))
            .collect()
    }

    /// The owner's clock now (§2.8): the wall clock its instants are
    /// stated on.
    #[must_use]
    pub fn now(&self) -> SystemTime {
        system_of(self.inner.clock.wall())
    }

    /// Shifts the owner's clock by `ms` from this host's (negative:
    /// behind), as if that much time had passed, and runs what is owed at
    /// the new instant: windows count it, as do the instants it states. For
    /// tests and simulation, as [`crate::state::Minter::simulate_offset`]
    /// is; a deployment never sets it. State stamps are not shifted.
    pub fn simulate_offset(&self, ms: i64) {
        self.inner.clock.simulate_offset(ms);
        self.inner.wake.notify_one();
    }

    /// Steps the owner's wall clock by `ms` from this host's (negative:
    /// back), as a node that sets its time from GPS, NTP or its network
    /// after it starts does, and runs what is owed then: nothing a step
    /// alone brings. The instants it states after the step move by `ms`; a
    /// window does not, and an instant stated before the step stays, off by
    /// it (§2.8, #1278). For tests and simulation; a deployment never sets
    /// it. State stamps are not stepped.
    pub fn simulate_step(&self, ms: i64) {
        self.inner.clock.simulate_step(ms);
        self.inner.wake.notify_one();
    }

    /// The view's writer: zenoh stays reachable.
    #[must_use]
    pub fn view_writer(&self) -> &StateWriter {
        &self.inner.view
    }

    /// The status's writer: zenoh stays reachable.
    #[must_use]
    pub fn status_writer(&self) -> &StateWriter {
        &self.inner.status
    }
}

impl Inner {
    /// The instance id it runs in now.
    fn instance(&self) -> String {
        self.instance.read().expect("not poisoned").clone()
    }

    /// [`Device::restore_startup`], on a task of its own, as an act is
    /// ([`Inner::perform`]): its refusal, or its panic, refuses the re-mint.
    async fn restore(&self, plan: &[Restore]) -> Result<()> {
        tracing::info!(
            service = %self.service, instance = %self.instance(),
            parameters = plan.len(),
            "config.v1: the device returns to its startup values, for a re-mint (§2.12)"
        );
        let device = Arc::clone(&self.device);
        let owned = plan.to_vec();
        let joined = tokio::spawn(async move { device.restore_startup(&owned).await }).await;
        let words = match joined {
            Ok(Ok(())) => return Ok(()),
            Ok(Err(words)) => words,
            Err(e) => format!("the device's act did not complete: {e}"),
        };
        let act = Act::Undo {
            restore: plan.to_vec(),
        };
        let words = device_words(&self.schema, &act, &words).unwrap_or(model::REDACTED);
        tracing::warn!(
            service = %self.service, instance = %self.instance(),
            words = %words,
            "config.v1: the device did not return to its startup values, so the re-mint is \
             refused (config.v1 §2.12)"
        );
        Err(Error::Contract(format!(
            "config.v1 §2.12: the device did not return to its startup values ({words}), so \
             the re-mint is refused"
        )))
    }

    /// Performs one act on the device, on a task of its own, and says what
    /// the device said.
    async fn perform(&self, act: &Act) -> DeviceResult {
        match act {
            Act::Apply { group, values } => tracing::info!(
                service = %self.service, instance = %self.instance(),
                group = %group,
                parameters = values.len(),
                "config.v1: apply"
            ),
            Act::Undo { restore } => tracing::info!(
                service = %self.service, instance = %self.instance(),
                parameters = restore.len(),
                "config.v1: undo"
            ),
        }
        let result = perform(&self.device, act).await;
        if let DeviceResult::Refused(words) | DeviceResult::Failed { words, .. } = &result {
            let words = device_words(&self.schema, act, words).unwrap_or(model::REDACTED);
            tracing::warn!(
                service = %self.service, instance = %self.instance(),
                words = %words,
                "config.v1: the device {} (config.v1 §2.9, §2.11)",
                if matches!(act, Act::Apply { .. }) {
                    "refused an apply"
                } else {
                    "failed an undo, once: never retried"
                }
            );
        }
        result
    }

    /// Takes `step` to its end: each act performed, its result reported,
    /// until the owner answers.
    async fn drive(&self, mut step: Step) -> Done {
        loop {
            match step {
                Step::Done(done) => return done,
                Step::Act(act) => {
                    let result = self.perform(&act).await;
                    let mut c = self.core.lock().await;
                    let now = self.clock.now(&mut c.owner);
                    step = c.owner.finish(now, result);
                    c.after(&step);
                }
            }
        }
    }

    /// Puts what the steps queued, in order: the view and the status when
    /// the view changed (§2.3), then the events (§2.17).
    async fn flush(&self) {
        let mut last = self.published.lock().await;
        loop {
            let Some(out) = self.core.lock().await.queue.pop_front() else {
                break;
            };
            if last.as_ref() != Some(&out.view) {
                let status = ConfigStatus::of(&out.view);
                if let Err(e) = self.view.put_value(&out.view).await {
                    tracing::warn!(service = %self.service, instance = %self.instance(), "config.v1: the view was not put: {e}");
                }
                if let Err(e) = self.status.put_value(&status).await {
                    tracing::warn!(service = %self.service, instance = %self.instance(), "config.v1: the status was not put: {e}");
                }
                *last = Some(out.view);
            }
            for ev in &out.events {
                tracing::info!(
                    service = %ev.service, instance = %ev.instance,
                    token = %ev.token,
                    outcome = ev.outcome.as_str(),
                    revision = ev.revision,
                    "config.v1: a change ended"
                );
                let sent = match serde_json::to_vec(ev) {
                    Ok(bytes) => self.change.put(bytes).await.map(|_| ()),
                    Err(e) => Err(Error::Payload(e.to_string())),
                };
                if let Err(e) = sent {
                    // §2.17: never dropped by the owner's own rate, which
                    // row 12 keeps; this is the bus refusing it.
                    tracing::error!(service = %ev.service, instance = %ev.instance, token = %ev.token, "config.v1: a change event was not published: {e}");
                }
            }
        }
    }

    /// The reply a call is owed, or its refusal, in its form now: a value
    /// form or an error form under the instance's as-of mark.
    fn answer_form(&self, call: &Call, done: Done) -> Sent {
        let refusal = match done.reply {
            Some(Ok(reply)) => match call.value_form_of(&reply.to_json()) {
                Ok(form) => return Sent { form, error: false },
                Err(e) => OpError::internal(format!("config.v1: the reply does not encode: {e}")),
            },
            Some(Err(r)) => {
                tracing::info!(
                    service = %self.service, instance = %self.instance(),
                    code = r.code.as_str(),
                    why = %r.message,
                    "config.v1: refused"
                );
                envelope(r)
            }
            None => OpError::internal("config.v1: the owner answered nothing"),
        };
        Sent {
            form: call.error_form(&refusal),
            error: true,
        }
    }

    /// Sends an answer's bytes as they are.
    async fn send(call: &Call, sent: Sent) -> std::result::Result<(), OpError> {
        let out = if sent.error {
            call.refuse_form(sent.form).await
        } else {
            call.reply_form(sent.form).await
        };
        out.map_err(OpError::from)
    }

    /// The reply a call is owed, or its refusal.
    async fn answer(&self, call: &Call, done: Done) -> std::result::Result<(), OpError> {
        let sent = self.answer_form(call, done);
        Self::send(call, sent).await
    }

    /// `@op/set/{group}` (§2.5).
    async fn on_set(&self, call: Call) -> std::result::Result<(), OpError> {
        let group = call
            .values()
            .and_then(|v| v.get("group"))
            .and_then(|v| v.first())
            .cloned()
            .ok_or_else(|| OpError::internal("config.v1: a set names no group"))?;
        let req: SetRequest = call.request()?;
        let who = claimed(&call);
        tracing::info!(
            service = %self.service, instance = %self.instance(),
            group = %group,
            request = %log_request(&self.schema, &group, &req),
            actor = who.actor.as_deref().unwrap_or("-"),
            request_id = who.request_id.as_deref().unwrap_or("-"),
            "config.v1: set"
        );
        // §2.14: a retry within 300 s gets the first answer, the bytes it
        // went out as (core §5.1, "An answer sent again").
        let (step, replay) = {
            let mut c = self.core.lock().await;
            let now = self.clock.now(&mut c.owner);
            let replay = if c.owner.replays(now, &group, &req) {
                req.idempotency_key
                    .as_ref()
                    .and_then(|k| c.first.get(k).cloned())
            } else {
                None
            };
            let s = c.owner.set(now, &group, &req, &who);
            c.after(&s);
            (s, replay)
        };
        let done = self.drive(step).await;
        self.flush().await;
        self.wake.notify_one();
        if let Some(first) = replay {
            return Self::send(&call, first).await;
        }
        let sent = self.answer_form(&call, done);
        if let Some(k) = &req.idempotency_key {
            let mut c = self.core.lock().await;
            let now = self.clock.now(&mut c.owner);
            let Core { owner, first, .. } = &mut *c;
            first.retain(|key, _| owner.holds_key(now, key));
            if owner.holds_key(now, k) && !first.contains_key(k) {
                first.insert(k.clone(), sent.clone());
            }
        }
        Self::send(&call, sent).await
    }

    /// `confirm`, `cancel` and `extend` (§2.10).
    async fn on_control(&self, op: ControlOp, call: Call) -> std::result::Result<(), OpError> {
        let req: ControlRequest = call.request()?;
        let who = claimed(&call);
        tracing::info!(
            service = %self.service, instance = %self.instance(),
            token = %req.token,
            actor = who.actor.as_deref().unwrap_or("-"),
            request_id = who.request_id.as_deref().unwrap_or("-"),
            "config.v1: {}",
            op.as_str()
        );
        let step = {
            let mut c = self.core.lock().await;
            let now = self.clock.now(&mut c.owner);
            let s = match op {
                ControlOp::Confirm => c.owner.confirm(now, &req, &who),
                ControlOp::Cancel => c.owner.cancel(now, &req, &who),
                ControlOp::Extend => c.owner.extend(now, &req, &who),
                ControlOp::Persist => unreachable!("persist is on_persist's"),
            };
            c.after(&s);
            s
        };
        let done = self.drive(step).await;
        self.flush().await;
        self.wake.notify_one();
        self.answer(&call, done).await
    }

    /// `persist` (§2.13): served only with a persisted layer.
    async fn on_persist(&self, call: Call) -> std::result::Result<(), OpError> {
        // §2.13 row 1: a layer that cannot be written now, as no layer is,
        // first of the handler's refusals.
        if let Err(why) = self.device.persist_ready() {
            return Err(OpError::unavailable(
                Cause::Config,
                format!("the persisted layer cannot be written now: {why} (config.v1 §2.13)"),
            ));
        }
        let req: ControlRequest = call.request()?;
        tracing::info!(
            service = %self.service, instance = %self.instance(),
            token = %req.token,
            "config.v1: persist"
        );
        let done = {
            // Locked through the write: no step lands between the plan and
            // its commit.
            let mut c = self.core.lock().await;
            let now = self.clock.now(&mut c.owner);
            match c.owner.persist_plan(now, &req) {
                Err(r) => Done {
                    reply: Some(Err(r)),
                    events: Vec::new(),
                },
                Ok(plan) => {
                    if let Err(why) = self.device.persist(&plan.entries).await {
                        tracing::warn!(
                            service = %self.service, instance = %self.instance(),
                            "config.v1: the persisted layer was not written: {why}"
                        );
                        return Err(OpError::internal(format!(
                            "the persisted layer was not written: {why} (config.v1 §2.13)"
                        )));
                    }
                    let done = c.owner.persisted(plan);
                    c.enqueue(&done.events);
                    done
                }
            }
        };
        self.flush().await;
        self.wake.notify_one();
        self.answer(&call, done).await
    }

    /// Every act owed now (§2.9, §2.11), each to its end.
    async fn run_due(&self) {
        loop {
            let step = {
                let mut c = self.core.lock().await;
                let now = self.clock.now(&mut c.owner);
                let s = c.owner.due(now);
                if let Some(s) = &s {
                    c.after(s);
                }
                s
            };
            let Some(step) = step else { break };
            self.drive(step).await;
            self.flush().await;
        }
    }

    /// Converges `doc` to its end (§2.18), waiting while a change is
    /// pending or an act is in flight, and returns its report: refused,
    /// failed, or converged. With `report`, the report is the view's and the
    /// status's; without, the owner's `desired` is left as it is (a revert's
    /// own document, `desired.v1` §2.16).
    ///
    /// The wait is bounded: [`DESIRED_WAIT_PAST_DEADLINE`] past the pending
    /// change's deadline, at which the timer ends it (a change whose end
    /// hangs, its undo never returning, would hold every later version), or
    /// [`DESIRED_WAIT_IN_FLIGHT`] on an act in flight with no change pending;
    /// and it ends when the service closes or drops. Either is
    /// [`DesiredEnd::GaveUp`], with why.
    async fn converge_doc(&self, doc: &DesiredConfig, report: bool) -> DesiredEnd {
        let mut closed = self.closed.clone();
        let mut in_flight_since: Option<tokio::time::Instant> = None;
        loop {
            let (group, step) = {
                let mut c = self.core.lock().await;
                match c.owner.converge(doc) {
                    Converge::Wait => {
                        let why = match c.owner.undo_due() {
                            Some(deadline) => {
                                in_flight_since = None;
                                let past = self.clock.read().0.millis() - deadline.millis();
                                let grace = i64::try_from(DESIRED_WAIT_PAST_DEADLINE.as_millis())
                                    .unwrap_or(i64::MAX);
                                (past > grace).then(|| {
                                    format!(
                                        "the pending change did not end within {} s of its \
                                         deadline, so the document was not converged",
                                        DESIRED_WAIT_PAST_DEADLINE.as_secs()
                                    )
                                })
                            }
                            None => {
                                let since =
                                    *in_flight_since.get_or_insert_with(tokio::time::Instant::now);
                                (since.elapsed() > DESIRED_WAIT_IN_FLIGHT).then(|| {
                                    format!(
                                        "an act in flight did not end within {} s, so the \
                                         document was not converged",
                                        DESIRED_WAIT_IN_FLIGHT.as_secs()
                                    )
                                })
                            }
                        };
                        drop(c);
                        let why = why.or_else(|| {
                            (*closed.borrow())
                                .then(|| "the service closed while the document waited".to_owned())
                        });
                        if let Some(why) = why {
                            tracing::warn!(
                                service = %self.service, instance = %self.instance(),
                                revision = doc.revision,
                                "config.v1: a desired document gave up waiting (desired.v1): {why}"
                            );
                            return DesiredEnd::GaveUp(why);
                        }
                        tokio::select! {
                            () = tokio::time::sleep(Duration::from_millis(25)) => {}
                            changed = closed.changed() => {
                                if changed.is_err() {
                                    return DesiredEnd::GaveUp(
                                        "the service dropped while the document waited".to_owned(),
                                    );
                                }
                            }
                        }
                        continue;
                    }
                    Converge::Refused(r) | Converge::Converged(r) => {
                        tracing::info!(
                            service = %self.service, instance = %self.instance(),
                            revision = doc.revision,
                            report = %serde_json::to_string(&r).unwrap_or_default(),
                            "config.v1: a desired document acted on (desired.v1)"
                        );
                        if report {
                            c.owner.report_desired(Some(r.clone()));
                            c.enqueue(&[]);
                        }
                        drop(c);
                        self.flush().await;
                        return DesiredEnd::Report(r);
                    }
                    Converge::Set { group, request } => {
                        let now = self.clock.now(&mut c.owner);
                        let s = c.owner.set(now, &group, &request, &model::Call::default());
                        c.after(&s);
                        (group, s)
                    }
                }
            };
            let done = self.drive(step).await;
            if let Some(Err(refusal)) = &done.reply {
                let r = model::desired_failed(doc.revision, &group, refusal);
                tracing::info!(
                    service = %self.service, instance = %self.instance(),
                    revision = doc.revision,
                    report = %serde_json::to_string(&r).unwrap_or_default(),
                    "config.v1: a desired document failed (desired.v1)"
                );
                if report {
                    let mut c = self.core.lock().await;
                    c.owner.report_desired(Some(r.clone()));
                    c.enqueue(&[]);
                }
                self.flush().await;
                return DesiredEnd::Report(r);
            }
            self.flush().await;
        }
    }

    /// Converges the desired document held, as far as it can now (§2.18).
    async fn converge(&self) {
        loop {
            let (revision, group, step) = {
                let mut c = self.core.lock().await;
                let Some(doc) = c.desired.clone() else { return };
                if c.acted == Some(doc.revision) {
                    return;
                }
                match c.owner.converge(&doc) {
                    Converge::Wait => return,
                    Converge::Refused(report) | Converge::Converged(report) => {
                        tracing::info!(
                            service = %self.service, instance = %self.instance(),
                            revision = doc.revision,
                            report = %serde_json::to_string(&report).unwrap_or_default(),
                            "config.v1: a desired document acted on"
                        );
                        c.owner.report_desired(Some(report));
                        c.acted = Some(doc.revision);
                        c.enqueue(&[]);
                        drop(c);
                        self.flush().await;
                        return;
                    }
                    Converge::Set { group, request } => {
                        let now = self.clock.now(&mut c.owner);
                        let s = c.owner.set(now, &group, &request, &model::Call::default());
                        c.after(&s);
                        (doc.revision, group, s)
                    }
                }
            };
            let done = self.drive(step).await;
            if let Some(Err(refusal)) = &done.reply {
                let report = model::desired_failed(revision, &group, refusal);
                tracing::info!(
                    service = %self.service, instance = %self.instance(),
                    revision,
                    report = %serde_json::to_string(&report).unwrap_or_default(),
                    "config.v1: a desired document failed"
                );
                let mut c = self.core.lock().await;
                c.owner.report_desired(Some(report));
                c.acted = Some(revision);
                c.enqueue(&[]);
            }
            self.flush().await;
        }
    }

    /// The timer (§2.8, §2.9, §2.11) and the desired document (§2.18),
    /// until the service closes or drops; the servers go with it.
    async fn run(self: Arc<Self>, closed: tokio::sync::watch::Receiver<bool>) {
        self.timer(closed).await;
        drop(std::mem::take(
            &mut *self.servers.lock().expect("not poisoned"),
        ));
    }

    async fn timer(&self, mut closed: tokio::sync::watch::Receiver<bool>) {
        loop {
            if *closed.borrow() {
                return;
            }
            let next = {
                let c = self.core.lock().await;
                (!c.owner.in_flight()).then(|| c.owner.next_due()).flatten()
            };
            let sleep = async {
                match next {
                    Some(t) => self.clock.until(t).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                changed = closed.changed() => {
                    if changed.is_err() {
                        return;
                    }
                    continue;
                }
                () = self.wake.notified() => {}
                () = sleep => {}
            }
            self.run_due().await;
            self.converge().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FINGERPRINT, OwnerClock, SLICE, Started, implementation};
    use std::time::Duration;

    /// §2.8 (#1287): a window that ends while the host is suspended is
    /// acted on as it resumes. The time elapsed jumps, as `CLOCK_BOOTTIME`
    /// does over a suspend, and the timer under the wait does not.
    #[tokio::test]
    async fn a_wait_ends_when_the_clock_jumps_past_it() {
        let clock = OwnerClock::new();
        let end = clock.read().0.shifted(60_000);
        tokio::select! {
            biased;
            () = clock.until(end) => {}
            () = async {
                tokio::time::sleep(Duration::from_millis(100)).await;
                clock.simulate_offset(60_000);
                tokio::time::sleep(SLICE * 5).await;
            } => panic!("the wait slept on"),
        }
        // Its end already past: no wait at all.
        clock.until(end).await;
    }

    /// An owner on Linux counts on the clock a suspend does not stop. No
    /// test suspends its host, so this holds the choice of the clock, which
    /// is never behind the monotonic one.
    #[cfg(target_os = "linux")]
    #[test]
    fn an_owner_counts_on_the_boot_clock() {
        let started = Started::now();
        let Started::Boot(at) = started else {
            panic!("Linux has the clock")
        };
        std::thread::sleep(Duration::from_millis(20));
        assert!(started.elapsed() >= Duration::from_millis(20));
        let mut t = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `clock_gettime` writes one `timespec` through a valid pointer.
        let rc = unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &raw mut t) };
        assert_eq!(rc, 0);
        let monotonic = Duration::new(
            u64::try_from(t.tv_sec).unwrap(),
            u32::try_from(t.tv_nsec).unwrap(),
        );
        assert!(at + started.elapsed() >= monotonic);
    }

    /// The embedded bundle is the published revision, and names every
    /// resource the runtime serves.
    #[test]
    fn the_embedded_contract_is_the_published_one() {
        let imp = implementation();
        assert_eq!(imp.fingerprint().hex().to_string(), FINGERPRINT);
        assert_eq!(&**imp.bundle_bytes(), super::BUNDLE, "served byte for byte");
        for r in [
            super::VIEW,
            super::STATUS,
            super::SET,
            super::CONFIRM,
            super::CANCEL,
            super::EXTEND,
            super::PERSIST,
            super::CHANGE,
        ] {
            assert!(imp.resource(r).is_ok(), "{r}");
        }
        assert!(imp.resource(super::PERSIST).unwrap().optional);
        assert!(zenkey_model::freshness::uses_v2(imp.contract()));
        assert_eq!(
            zenkey_model::freshness::horizon_of(imp.resource(super::VIEW).unwrap()).refresh_bound(),
            Some(std::time::Duration::from_secs(30))
        );
    }

    /// An application shares the handle across tasks, and a device is a
    /// trait object.
    #[test]
    fn the_handle_is_shared_across_tasks() {
        fn shared<T: Clone + Send + Sync + 'static>() {}
        fn object(_: &dyn super::Device) {}
        shared::<super::Configuration>();
        let _ = object;
    }
}
