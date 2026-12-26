//! Consuming through a role (spec §3.2): data reaches a component from the
//! providers its configuration binds the role to, never from a provider
//! named in code.
//!
//! - **R1:** a binding is a list of service addresses, exact
//!   (`vehicle-01/teleop`) or wildcard (`vehicle-01/*`, `*/tc`). It resolves
//!   at once: a subscription needs no presence. A service's
//!   `self.system/<service>` is spelled out when it starts (0.20); a tool,
//!   with no system of its own, is refused one.
//! - **R2:** a template parameter may be bound, to `self.system`,
//!   `self.service` or a value. Unbound parameters select every member.
//! - **R5:** a consumer MAY wait on presence for its providers. A provider
//!   is present by its interface token, or, for an interface in its
//!   tokenless set, by an instance token whose descriptor marks the
//!   interface `"token": false` (§8.1, U22); it is absent only by a
//!   complete read (observer §3.6), and a read possibly incomplete leaves
//!   it unobservable (#1015).
//! - **R6:** a sample whose key expression is not concrete is discarded and
//!   counted: zenoh delivers a put on a wildcard key with the publisher's key.
//! - **R7:** where presence cannot be observed (a constrained face),
//!   liveness is judged from the freshness of what crosses, and silence is
//!   *unobservable*, never *down*.
//!
//! **`timing.v1`** (#908): every [`Delivery`] carries its arrival, taken in
//! the subscriber's callback, its stamp and its lifespan's judgement. A
//! subscription to a timed stream judges each provider's members' deadline
//! and each sample's lifespan, as [`crate::timing`] says, and hands its
//! events to [`Consumer::subscribe_timed`]'s second callback; a sample that
//! arrives expired is discarded, counted ([`Subscription::expired`]), and
//! never delivered.
//!
//! **The zk2c envelope** (core §4.3, §7.5): every data sample is read
//! through [`crate::inband`], so a stream, state or event sample that
//! carries an envelope is delivered with its record as its payload and its
//! run and seq as [`Delivery::inband`], what orders it
//! ([`Delivery::mark`]). One whose envelope is refused is undecodable:
//! never delivered, and counted ([`Subscription::undecodable`],
//! [`StateAnswer::undecodable`]). So is a record of a packed type (core
//! §7.6) its layout refuses under the tag its CH carried
//! ([`crate::inband::admit`]): another revision's, by its tag or its
//! length. A tool that shows samples is handed each one a subscription
//! refuses, with its refusal ([`Consumer::with_refused`]), so it never
//! drops one silently (observer §7.3). A sample with no envelope, an `@stream` sample's or a foreign
//! key's, is delivered as it arrived, ordered by its Zenoh timestamp where
//! it carries one.
//!
//! **Heartbeats** (core §7.5's form 6, #978's F2): a subscription to a
//! collection, a state with a horizon above 0 whose template it binds no
//! parameter of, also hears each bound provider's heartbeat covering the
//! interface (`zenkey_model::heartbeat::key`), and folds it into a
//! `zenkey_model::freshness::View` per provider, from the members it
//! delivered. A heartbeat whose section's digest is the view's confirms
//! the members it vouches for, so [`Subscription::freshness`] ages a
//! member from its last confirmation, a put or a heartbeat
//! ([`Consumer::subscribe_confirmed`] hands each one over).
//! `freshness.v2` adopts it (#978's F3): an owner of a contract that uses
//! it sends a heartbeat per interface, and a reader's rule is v2 §2.5's.
//! After two heartbeats in a row whose digest is not the view's, the
//! subscription re-reads the provider's collection by S4's GET on its own
//! ([`Subscription::rereads`]), and the answer replaces the view, merged
//! with what it heard since it asked; a late joiner seeds the views from
//! its own GET ([`Subscription::seed`]). A re-read delivers nothing: it
//! makes the view whole, so the next heartbeat confirms. One whose answer
//! is possibly incomplete replaces nothing, is counted
//! ([`Subscription::rereads_incomplete`]), and the next waits a back-off
//! of the re-read's timeout (#1263).
//!
//! **Frames** (core §7.7, #981's K2): a subscription to a frame resource
//! reads each put as a frame, its body parsed with the resource's layout
//! ([`crate::inband::admit_frame`]), and keeps one
//! `zenkey_model::frame::Reader` per key, so [`Delivery::frame`] carries
//! each record's seq, time and field states: `known`, `within` its delta,
//! `absent`, or `unknown` at a gap, a rewind, a run it does not hold and
//! past a deadband, never a value nor 0 (core §7.7's MUST NOT). A body its
//! layout refuses, a mutation on a frame resource and a frame on any other
//! are undecodable, refused as any other sample.

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use zenkey_model::authoring::Kind;
use zenkey_model::contract::{Body, Contract, Resource};
use zenkey_model::freshness::{
    Applied, Arrival, Arrived, ClockMeasure, ClockTrust, Delivered, Evidence, Horizon, Judged,
    Last, Observation, SectionRead, StampAge, View, Views,
};
use zenkey_model::grammar::{Addr, IfaceId, KindToken, ZkKey, parse};
use zenkey_model::packed::Layout;
use zenkey_model::seed::Mark;
use zenkey_model::slug::chunk_slug;
use zenkey_model::template::{Bindings, Segment};
use zenoh::key_expr::OwnedKeyExpr;
use zenoh::pubsub::Subscriber;
use zenoh::sample::Sample;
use zenoh::time::Timestamp;

use crate::clock::Moment;
use crate::error::{Error, Result, zenoh};
use crate::state::{ConditionalAnswer, Current, Minter, StateAnswer, StateGet, ValueOrder};
use crate::timing::{self, LifespanSample, MemberState, OwnerState, TimingEvent};
use crate::wait::Waited;

/// One bound provider address: a position is `None` for `*`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provider {
    system: Option<String>,
    service: Option<String>,
}

impl Provider {
    /// Parses `<system>/<service>`, either position `*` (R1).
    pub fn parse(s: &str) -> Result<Self> {
        let bad = || {
            Error::Contract(format!(
                "binding {s:?} is not <system>/<service> (each a name or *)"
            ))
        };
        let (sys, svc) = s.split_once('/').ok_or_else(bad)?;
        if sys == crate::config::SELF_SYSTEM {
            // R1 (0.20): a service's runtime spells it out at start, so only
            // a tool, which has no system of its own, gets here.
            return Err(Error::Contract(format!(
                "binding {s:?} names the service's own system, which a tool has none of (R1)"
            )));
        }
        let pos = |p: &str| -> Result<Option<String>> {
            if p == "*" {
                Ok(None)
            } else if zenkey_model::chunk::is_plain_chunk(p) {
                Ok(Some(p.to_owned()))
            } else {
                Err(bad())
            }
        };
        Ok(Self {
            system: pos(sys)?,
            service: pos(svc)?,
        })
    }

    /// Whether `addr` is one of the services this binding names.
    #[must_use]
    pub fn matches(&self, addr: &Addr) -> bool {
        self.system
            .as_deref()
            .is_none_or(|s| s == addr.system.as_str())
            && self
                .service
                .as_deref()
                .is_none_or(|s| s == addr.service.as_str())
    }

    pub(crate) fn chunks(&self) -> (&str, &str) {
        (
            self.system.as_deref().unwrap_or("*"),
            self.service.as_deref().unwrap_or("*"),
        )
    }

    /// Whether it names one address, neither position `*`.
    pub(crate) fn is_exact(&self) -> bool {
        self.system.is_some() && self.service.is_some()
    }

    /// The address it names, where it names one.
    pub(crate) fn address(&self) -> Option<Addr> {
        Addr::new(self.system.as_deref()?, self.service.as_deref()?).ok()
    }

    /// The binding that names `addr` alone.
    pub(crate) fn exact(addr: &Addr) -> Self {
        Self {
            system: Some(addr.system.to_string()),
            service: Some(addr.service.to_string()),
        }
    }
}

/// Whether presence can be observed for a role's providers (R7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    /// Tokens reach this consumer.
    Observable,
    /// They do not: the providers sit across a constrained face whose `@zk`
    /// traffic is denied (§8.5).
    Unavailable,
}

/// A provider's liveness as a consumer can judge it (R7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Liveness {
    /// Presence is observable, and the provider serves the interface: it
    /// holds the interface's token, or, for an interface in its tokenless
    /// set, an instance token whose descriptor lists the interface
    /// `"token": false` (§8.1, #1015).
    Present,
    /// Presence is observable, and a complete read shows the provider
    /// serving none of it: absence, as only a complete read establishes it
    /// (§8.1, observer §3.6).
    Absent,
    /// Presence is unavailable, and data arrived within the window.
    Fresh,
    /// Nothing can tell, so not *down*: presence is unavailable and nothing
    /// arrived within the window (R7), or the presence read was possibly
    /// incomplete (§8.1: it ended at its timeout or with another error
    /// reply, was cut off while it ran or ran to the session's interests
    /// timeout, or a descriptor it needed did not answer) and did not show
    /// the provider (observer §3.6, "an address unobservable, never down").
    Unobservable,
}

/// One delivered sample, attributed (R3's edge, observed).
#[derive(Debug, Clone)]
pub struct Delivery {
    /// The provider whose key carried it.
    pub provider: Addr,
    /// `<kind token>/<template>`.
    pub resource: String,
    /// The template's parameters, unslugged.
    pub values: Bindings,
    pub sample: Sample,
    /// When it arrived, on this host's monotonic clock, read in the
    /// subscriber's callback (`timing.v1` §2.5): a replay's, when its reply
    /// was read.
    pub arrival: Instant,
    /// Its Zenoh timestamp, if it carries one (core §4.1): its time, where
    /// a profile reads one.
    pub stamp: Option<Timestamp>,
    /// Its envelope's run and seq, when it carried one (core §7.5): what
    /// orders it, whatever Zenoh timestamp it also carries. `sample`'s
    /// payload is then the envelope's record.
    pub inband: Option<zenkey_model::wire::Stamp>,
    /// Its envelope's CH tag, when it carried one: a packed record's
    /// type's (core §7.6), which the consumer admitted it by; 0 otherwise.
    pub tag: Option<zenkey_model::wire::Tag>,
    /// Its lifespan's judgement at its arrival (`timing.v1` §2.6): live, or
    /// unobservable or not asked with why. An expired sample is never
    /// delivered.
    pub lifespan: LifespanSample,
    /// A frame's records, as the subscription's reader of its key read
    /// them (core §7.7): `None` for a sample of any other resource, and
    /// for a delete. `sample`'s payload is then the frame's body.
    pub frame: Option<FrameRead>,
    /// An event's time (core §7.5's form 4; #980's C2b), from the
    /// deployment epoch, known or unknown: `None` for every sample that is
    /// no event.
    pub occurred: Option<zenkey_model::collection::Time>,
    /// Whether it arrived late (`freshness.v1` §2.5, "A late delivery"):
    /// across a face whose policy states `clocks_agree = true`
    /// ([`Consumer::across`]), its own time was behind this reader's clock
    /// by more than its resource's ttl plus the delta. Its value is the
    /// member's, and known to be old: it confirmed nothing, and an
    /// application does not show it as current. `false` for every
    /// delivery across no such face, and for a replay's.
    pub late: bool,
    /// Whether it confirmed nothing for want of a time (`freshness.v2`
    /// §2.5, "A put with no time"): across such a face, a put that carries
    /// no time, of a member this subscription follows its owner's
    /// heartbeat for. Its value is the member's, written nobody knows
    /// when: the member's heartbeat confirms it, read by its time.
    /// `false` for every other delivery.
    pub unconfirmed: bool,
}

/// A frame as a subscription's reader of its key read it (core §7.7,
/// "The reader's fields"; #981's K2): its layout, which names its fields,
/// each record's seq, time and field states, and the deployment epoch its
/// record type's `time` fields count from.
#[derive(Debug, Clone)]
pub struct FrameRead {
    pub layout: Arc<zenkey_model::frame::Layout>,
    pub applied: zenkey_model::frame::Applied,
    /// The consumer's deployment epoch ([`Consumer::with_deployment_epoch`],
    /// core §8.6), which a packed record's `time` fields read under too.
    pub epoch: i64,
}

impl FrameRead {
    /// The frame as `spec/conformance/frame/apply.json` spells a reading
    /// (`zenkey_model::frame::Applied::reading`), its `time` fields under
    /// [`FrameRead::epoch`].
    ///
    /// # Errors
    /// A `time` field's instant past an `i64` of milliseconds under it.
    pub fn reading(
        &self,
    ) -> std::result::Result<serde_json::Value, zenkey_model::frame::ReadRefusal> {
        self.applied.reading(&self.layout, Some(self.epoch))
    }

    /// Field `name`'s state in record `index`: `None` for no such record
    /// or field. An `unknown` or `absent` field holds no code.
    #[must_use]
    pub fn field(&self, index: usize, name: &str) -> Option<zenkey_model::frame::FieldState> {
        let i = self.layout.fields().iter().position(|f| f.name == name)?;
        self.applied.records.get(index)?.fields.get(i).copied()
    }
}

impl Delivery {
    /// What orders it among its key's values: its in-band stamp, else its
    /// Zenoh timestamp ([`crate::state::ValueOrder::accept_mark`]).
    #[must_use]
    pub fn mark(&self) -> Option<Mark> {
        Mark::of(
            self.inband,
            self.stamp.as_ref().map(crate::inband::stamp_of),
        )
    }
}

/// A sample a subscription or a replay refused as undecodable (core §7.5,
/// §7.6, §2.6): its envelope refused, a packed record its type's layout
/// refuses, or a sample on an events key that carries no event. Never
/// delivered nor ordered, and counted ([`Subscription::undecodable`]);
/// handed to [`Consumer::with_refused`]'s callback, for a tool that shows
/// it with its refusal named (observer §7.3), and for a replay's count.
#[derive(Debug, Clone)]
pub struct Refused {
    /// The provider whose key carried it.
    pub provider: Addr,
    /// `<kind token>/<template>`.
    pub resource: String,
    /// The template's parameters, unslugged.
    pub values: Bindings,
    /// The sample as [`crate::inband::read`] read it: an envelope's record
    /// with its run, seq and tag, a refused envelope's sample as it
    /// arrived, or a sample with no envelope.
    pub read: crate::inband::Read,
    /// Why it is undecodable.
    pub why: crate::inband::Undecodable,
    /// When it arrived, on this host's monotonic clock, read in the
    /// subscriber's callback, or as the replay read its reply.
    pub arrival: Instant,
}

/// What [`Consumer::with_refused`] hands each refused sample to.
type OnRefused = Arc<dyn Fn(Refused) + Send + Sync>;

/// What a gated read hands each GET's replies to, once the GET ended,
/// before it merges any (`redundancy.v2` §2.10: a follower's fence over its
/// seed, [`crate::follow`]). It returns those it admits, in their order.
pub(crate) trait ReplyGate: Send + Sync {
    fn admit<'a>(&'a self, replies: Vec<Sample>) -> crate::call::BoxFuture<'a, Vec<Sample>>;
}

/// One GET's replies, as a state read takes them: as they arrive, or once
/// a gate admitted them.
enum Replies {
    Stream(Waited<zenoh::query::Reply>),
    Held(std::vec::IntoIter<Sample>),
}

impl Replies {
    /// The next reply's sample; an error reply makes the read incomplete.
    async fn next(&mut self, complete: &mut bool) -> Option<Sample> {
        match self {
            Replies::Stream(rx) => {
                while let Some(reply) = rx.next().await {
                    match reply.into_result() {
                        Ok(sample) => return Some(sample),
                        Err(_) => *complete = false,
                    }
                }
                *complete &= !rx.cut();
                None
            }
            Replies::Held(it) => it.next(),
        }
    }
}

/// A role's consumer, compiled against the required interface's contract
/// (R4: any revision of the major is fine).
#[derive(Clone)]
pub struct Consumer {
    session: zenoh::Session,
    role: String,
    contract: Arc<Contract>,
    providers: Vec<Provider>,
    params: BTreeMap<String, String>,
    presence: Presence,
    /// A watch session of the consumer's own (core §8.1, 0.37), where its
    /// timed subscriptions follow their owners' tokens (`timing.v1` §2.5).
    watch: Option<zenoh::Session>,
    /// ε, the deployment's stated bound on how far an owner's stamps and
    /// this host's wall clock disagree (`timing.v1` §2.6). `None`: nothing
    /// is discarded.
    epsilon: Option<Duration>,
    /// The contract declaring the role (core §3.3): what
    /// [`Consumer::arbitrate`] reads its requirement from. `None` for a
    /// role a component's manifest declares, and for a tool's consumer
    /// until [`Consumer::declared_by`].
    declaring: Option<Arc<Contract>>,
    /// Where a subscription hands each sample it refuses as undecodable
    /// ([`Consumer::with_refused`]). `None`: counted alone.
    refused: Option<OnRefused>,
    /// How long a re-read of a diverged collection waits for its replies
    /// (`freshness.v2` §2.5; core §8.1: timeouts are the caller's).
    reread_timeout: Duration,
    /// How long a subscription holds a deletion, at least
    /// ([`Consumer::with_deletions_kept`]).
    deletions_kept: Duration,
    /// Whether a state's subscriptions hand over every arrival, in the
    /// order they came ([`Consumer::with_every_arrival`]).
    every_arrival: bool,
    /// How long a read of an owner's descriptor waits for its replies, to
    /// learn the catalog it names (core §8.6, §8.1).
    catalog_timeout: Duration,
    /// The deployment epoch its typed reads count packed `time` fields
    /// from, in seconds (core §7.6, §8.6): its service's catalog's, else 0.
    epoch: i64,
    /// The face its providers sit across (core §8.1, §8.5;
    /// [`Consumer::across`]). `None`: no face.
    far: Option<zenkey_model::link::FarSide>,
    /// Across a face whose medium repairs no lost frame, where its
    /// subscriptions are declared again and repaired (core §8.5): one for
    /// the consumer and its clones, made at its first subscription, so a
    /// subscription with no horizon follows its others (#1185).
    redeclaring: Arc<tokio::sync::OnceCell<Arc<crate::redeclare::Redeclaring>>>,
    /// The deployment catalogs it holds (core §8.6): what it reads an
    /// owner heartbeat's indices through. None: every group it hears is
    /// refused `unknown_catalog`, and confirms nothing.
    catalogs: Arc<Vec<zenkey_model::catalog::Catalog>>,
    /// The clock it reads a delivery's own time against across a face
    /// whose deployment gave its word on the clocks (`freshness.v1` §2.5,
    /// "A late delivery").
    clock: ReaderClock,
    /// The tests' count (`cfg(test)`) of the layouts its subscriptions
    /// computed ([`Consumer::layout`]).
    #[cfg(test)]
    layouts: Arc<AtomicU64>,
}

/// A reader's clock, and whether it trusts it (`freshness.v1` §2.5, "A
/// clock it cannot trust"), as [`zenkey_model::deadline::Clock`] reads an
/// owner's (core §5.1): one notion of trust for both.
/// - **A service's consumer** reads its service's minter
///   ([`Minter::clock_trust`]): unknown by the application's word
///   ([`Minter::set_clock_unknown`]), ahead while the clock guard holds
///   (core §4.3), else the session's clock now.
/// - **A tool's consumer** has no minter and no clock guard: its clock is
///   this host's wall clock.
/// - **Either** is unknown while its application says so
///   ([`Consumer::set_clock_unknown`]).
#[derive(Clone, Default)]
struct ReaderClock {
    minter: Option<Arc<Minter>>,
    unknown: Arc<std::sync::atomic::AtomicBool>,
}

impl ReaderClock {
    /// The clock now.
    fn trust(&self) -> zenkey_model::deadline::Clock {
        use zenkey_model::deadline::Clock;
        if self.unknown.load(Ordering::Relaxed) {
            return Clock::Unknown;
        }
        match &self.minter {
            Some(m) => m.clock_trust(),
            None => SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_or(Clock::Unknown, |d| {
                    Clock::At(i128::try_from(d.as_millis()).unwrap_or(i128::MAX))
                }),
        }
    }
}

/// What a subscription reads a delivery's own time with (`freshness.v1`
/// §2.5, "A late delivery"): only across a face whose policy states
/// `clocks_agree = true` ([`Consumer::across`]).
#[derive(Clone)]
struct LateCheck {
    clock: ReaderClock,
    /// The deployment epoch a heartbeat's and a frame's time count from,
    /// in seconds (core §8.6).
    epoch: i64,
}

impl LateCheck {
    /// The clock tolerance: the HLC's delta, as a call's deadline takes
    /// it (core §5.1).
    fn tolerance_ms() -> u64 {
        u64::try_from(crate::state::HLC_DELTA.as_millis()).unwrap_or(u64::MAX)
    }

    /// This reader at one heartbeat's arrival.
    fn across(&self) -> zenkey_model::freshness::Across {
        zenkey_model::freshness::Across {
            clock: self.clock.trust(),
            epoch: self.epoch,
            tolerance_ms: Self::tolerance_ms(),
        }
    }
}

/// The instant a delivery carries, in milliseconds since the Unix epoch
/// (`freshness.v1` §2.5, "A delivery's own time"): a frame's last
/// record's, under the deployment epoch `epoch`, and any other put's or
/// sample's Zenoh timestamp, whichever clock set it. `None` for a
/// delivery that carries none, a frame whose time is unknown among them.
fn own_time_ms(sample: &Sample, frame: Option<&FrameRead>, epoch: i64) -> Option<i128> {
    match frame {
        Some(f) => f
            .applied
            .records
            .last()
            .and_then(|r| r.at_ms)
            .map(|ms| i128::from(epoch) * 1000 + i128::from(ms)),
        None => sample
            .timestamp()
            .map(|t| i128::try_from(t.get_time().to_duration().as_millis()).unwrap_or(i128::MAX)),
    }
}

/// The members of a state or a stream a subscription holds, and the
/// deletions among them in the order they were heard: a deletion is held
/// for [`Consumer::with_deletions_kept`]'s time and then forgotten, so a
/// collection whose members come and go holds its live members and its
/// recent deletions, never every key it ever had (`freshness.v1` §2.5, "A
/// delete it forgot").
#[derive(Default)]
struct Members {
    held: BTreeMap<String, Delivered<Moment>>,
    deletions: VecDeque<Deletion>,
    forgotten: u64,
}

/// One delete heard: when, whose, and of which key.
struct Deletion {
    at: Moment,
    provider: Addr,
    key: String,
}

impl Members {
    /// Holds what the last delivery of `key` showed.
    fn insert(&mut self, provider: &Addr, key: &str, m: Delivered<Moment>) {
        if m.deleted() {
            self.deletions.push_back(Deletion {
                at: m.at(),
                provider: provider.clone(),
                key: key.to_owned(),
            });
        }
        self.held.insert(key.to_owned(), m);
    }

    /// Forgets each deletion heard more than `kept` before `now`, unless
    /// its member was delivered since, and returns those forgotten.
    ///
    /// The time is the monotonic clock's, as [`Turn`]'s is, never an age's:
    /// a deletion is kept through a suspend of the host. What a face held
    /// meanwhile arrives after the resume, and a put older than the
    /// deletion must still find it.
    fn forget(&mut self, now: Moment, kept: Duration) -> Vec<Deletion> {
        let mut out = Vec::new();
        while self
            .deletions
            .front()
            .is_some_and(|d| now.instant().saturating_duration_since(d.at.instant()) > kept)
        {
            let Some(d) = self.deletions.pop_front() else {
                break;
            };
            if self
                .held
                .get(&d.key)
                .is_some_and(|m| m.deleted() && m.at() == d.at)
            {
                self.held.remove(&d.key);
                self.forgotten += 1;
                out.push(d);
            }
        }
        out
    }
}

/// The order of a state subscription's deliveries (core §4.3's consumer
/// rule): each key's last accepted mark, and the deliveries accepted that
/// wait to be handed over, in the order they were accepted. Zenoh calls a
/// subscriber from one task per transport, so two bearers deliver one key
/// at once: the lock on this is held while a delivery is ordered and its
/// books are written, and never while the callback runs.
#[derive(Default)]
struct Turn {
    order: ValueOrder,
    /// The deletions the order holds, oldest first, each forgotten as
    /// [`Members`]' are: a seed's tombstones among them.
    deletions: VecDeque<(Instant, String, Mark)>,
    queue: VecDeque<Delivery>,
    delivering: bool,
}

impl Turn {
    /// Whether a value of `key` marked `mark`, a deletion if `deleted`,
    /// is accepted at `now` (core §4.3's consumer rule), the deletions
    /// heard more than `kept` before forgotten first.
    fn accept(
        &mut self,
        key: &str,
        mark: Mark,
        deleted: bool,
        now: Instant,
        kept: Duration,
    ) -> bool {
        while self
            .deletions
            .front()
            .is_some_and(|(at, ..)| now.saturating_duration_since(*at) > kept)
        {
            if let Some((_, key, mark)) = self.deletions.pop_front() {
                self.order.forget(&key, mark);
            }
        }
        let newer = self.order.accept_mark(key, mark);
        if newer && deleted {
            self.deletions.push_back((now, key.to_owned(), mark));
        }
        newer
    }
}

/// Hands the deliveries that wait to `callback`, in order, under no lock:
/// one caller at a time hands over, and a delivery accepted meanwhile is
/// taken by it. So a callback may put, read or call back into its
/// subscription.
///
/// A callback that panics is handed the deliveries that wait all the same:
/// nothing else would hand them over until the next one arrived. Its first
/// panic goes on to the caller once none waits.
fn hand_over(turn: &Mutex<Turn>, callback: &(impl Fn(Delivery) + ?Sized)) {
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
    let mut panicked = None;
    loop {
        let next = {
            let mut t = turn.lock().expect("not poisoned");
            if t.delivering {
                break;
            }
            let Some(d) = t.queue.pop_front() else {
                break;
            };
            t.delivering = true;
            d
        };
        // What the callback captured is its own: a later delivery is handed
        // to it after a panic with or without this.
        let handed = catch_unwind(AssertUnwindSafe(|| callback(next)));
        turn.lock().expect("not poisoned").delivering = false;
        if let Err(panic) = handed {
            panicked.get_or_insert(panic);
        }
    }
    if let Some(panic) = panicked {
        resume_unwind(panic);
    }
}

/// How long a re-read waits unless [`Consumer::with_reread_timeout`] says
/// otherwise: a GET's timeout, the caller's choice (core §8.1).
pub const REREAD_TIMEOUT: Duration = Duration::from_secs(5);

/// How long a read of an owner's descriptor, for the catalog it names,
/// waits unless [`Consumer::with_owner_catalog_timeout`] says otherwise: a
/// GET's timeout, the caller's choice (core §8.1).
pub const OWNER_CATALOG_TIMEOUT: Duration = Duration::from_secs(5);

/// A live subscription through a role. Dropping it undeclares it, and
/// stops its `timing.v1` engine.
pub struct Subscription {
    _subs: Vec<Subscriber<()>>,
    /// Each bound provider's heartbeat subscriber, for a collection.
    _heartbeats: Vec<Subscriber<()>>,
    /// Across a face whose medium repairs no lost frame, its consumer's
    /// subscriptions declared again, and repaired, after silence (core
    /// §8.5), and its own slots among them, in place of the two above:
    /// forgotten when it drops.
    redeclaring: Option<(
        Arc<crate::redeclare::Redeclaring>,
        Vec<crate::redeclare::SlotId>,
    )>,
    /// The collection it follows by heartbeats, if any.
    followed: Option<Arc<Followed>>,
    seen: Arc<Seen>,
    /// When it was declared: the origin of its deadlines (`timing.v1`
    /// §2.5).
    since: Instant,
    /// The same instant as an age counts from it: how long it has listened
    /// (`freshness.v1` §2.5), the time its host was suspended counted.
    declared: Moment,
    timing: Option<timing::Running>,
}

/// A subscription's slots in its consumer's
/// [`crate::redeclare::Redeclaring`] while it is built: forgotten when it
/// drops unbuilt, so a subscription that fails partway leaves none live
/// (#1185's review).
struct Slots {
    rd: Option<Arc<crate::redeclare::Redeclaring>>,
    ids: Vec<crate::redeclare::SlotId>,
}

impl Slots {
    fn new(rd: Option<Arc<crate::redeclare::Redeclaring>>) -> Self {
        Self {
            rd,
            ids: Vec::new(),
        }
    }

    /// The subscription is built: its slots are its own from now on.
    fn built(
        mut self,
    ) -> Option<(
        Arc<crate::redeclare::Redeclaring>,
        Vec<crate::redeclare::SlotId>,
    )> {
        let ids = std::mem::take(&mut self.ids);
        self.rd.take().map(|rd| (rd, ids))
    }
}

impl Drop for Slots {
    fn drop(&mut self) {
        if let Some(rd) = &self.rd {
            rd.forget(&self.ids);
        }
    }
}

impl Drop for Subscription {
    /// Its slots leave its consumer's [`crate::redeclare::Redeclaring`],
    /// their subscribers and repairs dropped, as its own subscribers are.
    fn drop(&mut self) {
        if let Some((rd, slots)) = self.redeclaring.take() {
            rd.forget(&slots);
        }
    }
}

#[derive(Default)]
struct Seen {
    /// Whether the deliveries are ordered (core §4.3): a state's, unless
    /// its consumer asked for every arrival.
    ordered: bool,
    /// How long a deletion is held ([`Consumer::with_deletions_kept`]).
    deletions_kept: Duration,
    discarded: AtomicU64,
    unresolved: AtomicU64,
    undecodable: AtomicU64,
    /// Each provider's last delivery that is evidence it is live
    /// (`freshness.v1` §2.9), as an age counts from it ([`Moment`]):
    /// [`Consumer::liveness`] judges its window on it across a face.
    last: Mutex<BTreeMap<Addr, Moment>>,
    /// A state's deliveries in order, and those dropped as outdated.
    turn: Mutex<Turn>,
    outdated: AtomicU64,
    /// Each member's last delivery and last confirmation, on this host's
    /// monotonic clock, with what tells how long the host was suspended
    /// since ([`Moment`]; `freshness.v1` §2.5): a state's and a stream's.
    /// An event's occurrences are not held: each has a key of its own, no
    /// horizon and no confirmation to keep.
    members: Mutex<Members>,
    /// Deliveries refused as late, heartbeats among them, and those that
    /// carried a time this reader could not judge, its clock not trusted
    /// (`freshness.v1` §2.5, "A late delivery").
    late: AtomicU64,
    read_untrusted: AtomicU64,
    /// Puts taken as no confirmation for want of a time (`freshness.v2`
    /// §2.5, "A put with no time").
    unconfirmed: AtomicU64,
    /// Per stamping clock, the delivery whose stamp came closest to this
    /// host's clock at receipt: what `freshness.v1` §2.6 measures a GET
    /// reader's clock from.
    clocks: Mutex<BTreeMap<String, ClockMeasure>>,
    /// For a collection, each provider's view as heartbeats confirm it
    /// (#978's F2), behind a sequence per owner heartbeat key (#1110).
    views: Mutex<BTreeMap<Addr, Views<Moment>>>,
    /// Heartbeats folded into a view, a group read for the interface
    /// among them, and those heard that could not be: another revision's
    /// tag, a body or a group refused, a sample on a heartbeat key that is
    /// no heartbeat.
    heartbeats: AtomicU64,
    heartbeats_unread: AtomicU64,
    /// Owner heartbeats read on a class key, whatever became of their
    /// groups (`freshness.v2` §2.5).
    owner_heartbeats: AtomicU64,
    /// The catalog each provider names, and the owner heartbeats waiting
    /// for one to be read.
    named: Mutex<Named>,
    /// Reads of its owners' descriptors made for that
    /// ([`crate::answer::owner_catalog`]).
    catalog_reads: AtomicU64,
    /// Owner heartbeats heard past [`OWNER_QUEUE`], their owner's catalog
    /// not known: each read in its turn with none.
    owner_unqueued: AtomicU64,
    /// Owner heartbeats dropped with [`OWNER_HELD`] already held.
    owner_dropped: AtomicU64,
    /// The groups read, waiting for the callback.
    outbox: Mutex<Outbox>,
    /// The providers whose collection a re-read is running for, and the
    /// re-reads that replaced a view (`freshness.v2` §2.5).
    rereading: Mutex<std::collections::BTreeSet<Addr>>,
    rereads: AtomicU64,
    last_reread: Mutex<Option<Instant>>,
    /// The re-reads that replaced nothing (#1263), and per provider when
    /// the last such ended: none is asked again for a re-read's timeout.
    rereads_incomplete: AtomicU64,
    reread_failed: Mutex<BTreeMap<Addr, Instant>>,
    /// For a frame resource, each key's reader (core §7.7).
    frames: Mutex<BTreeMap<String, zenkey_model::frame::Reader>>,
    /// How long a test has this subscription read its host as suspended,
    /// in nanoseconds ([`Subscription::simulate_suspend`]).
    simulated: AtomicU64,
}

impl Seen {
    /// Now, as an age counts from it (`freshness.v1` §2.5): an arrival's
    /// instant, and the instant a member is judged at.
    fn now(&self) -> Moment {
        Moment::now(Duration::from_nanos(self.simulated.load(Ordering::Relaxed)))
    }
}

/// What a follower makes of each heartbeat its subscription hears
/// (`redundancy.v2` §2.10; [`crate::follow`]): a heartbeat covering the
/// interface, and an owner heartbeat, whose group of the interface rides
/// it, read only under one of the incumbent's runs. `read` folds the
/// heartbeat into the subscription's view, in its turn; the gate calls it
/// now, later once a read of the descriptors attributes it, or never.
pub(crate) trait BeatGate: Send + Sync {
    fn beat(
        &self,
        provider: Addr,
        key: String,
        sample: zenkey_model::redundancy::Sample,
        read: Box<dyn FnOnce() + Send>,
    );
}

/// What a heartbeat confirmed of a subscription's collection (#978's F2):
/// the provider, the members it vouched for whose digest was the view's,
/// in key order, and the heartbeat's stamp, arrival and time.
#[derive(Debug, Clone)]
pub struct Confirmation {
    pub provider: Addr,
    /// Base-relative, in key order; empty when its section confirmed none.
    pub keys: Vec<String>,
    /// The heartbeat key's run and seq.
    pub heartbeat: zenkey_model::wire::Stamp,
    /// Read in the subscriber's callback, on this host's monotonic clock.
    pub arrival: Instant,
    /// The owner's word of its clock when it wrote it, as the heartbeat
    /// carries it (core §7.5): an instant, the unknown time, or the ahead
    /// time while its clock guard held (`freshness.v2` §2.10). `None`
    /// where the view has read no time. It takes no part in what the
    /// heartbeat confirms (§2.5), but across a face whose policy states
    /// `clocks_agree = true` ([`Consumer::across`]), where a heartbeat
    /// late by it confirms nothing.
    pub owner_time: Option<zenkey_model::heartbeat::Time>,
}

/// One heartbeat a subscription's view read for its collection
/// (`freshness.v2` §2.5, §5; #990 V6): what its section did, and whether
/// a heartbeat was lost before it. Both are the reader's word: a
/// divergence says the reader's view and the owner's digest differ, no
/// finding about the owner (§5).
///
/// An owner heartbeat is read as one heartbeat per group (#1110): each
/// group read for the subscription's interface is one of these, `group`
/// naming it, `heartbeat` the class key's stamp and `lost` that key's gap.
#[derive(Debug, Clone)]
pub struct HeartbeatRead {
    pub provider: Addr,
    /// For a group of an owner heartbeat, the class its key names and the
    /// group's index in the owner's catalog; `None` for a heartbeat.
    pub group: Option<OwnerGroup>,
    /// The heartbeat key's run and seq: the interface's own key's, or the
    /// owner heartbeat key's.
    pub heartbeat: zenkey_model::wire::Stamp,
    /// Read in the subscriber's callback, on this host's monotonic clock.
    pub arrival: Instant,
    /// The owner's word of its clock when it wrote it, as the heartbeat
    /// carries it (core §7.5): an instant, the unknown time, or the ahead
    /// time while its clock guard held (`freshness.v2` §2.10). `None`
    /// where the view has read no time. It takes no part in what the
    /// heartbeat confirms (§2.5), but across a face whose policy states
    /// `clocks_agree = true` ([`Consumer::across`]), where a heartbeat
    /// late by it confirms nothing.
    pub owner_time: Option<zenkey_model::heartbeat::Time>,
    /// Its key's seqs skipped since the last heartbeat this view read:
    /// one or more were lost.
    pub lost: bool,
    /// What its section did to the collection.
    pub section: HeartbeatSection,
}

/// The group of an owner heartbeat a [`HeartbeatRead`] is (core §7.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnerGroup {
    /// The class of the owner heartbeat key it rode.
    pub class: zenkey_model::heartbeat::Class,
    /// Its covered revision's index in the owner's catalog.
    pub index: u16,
}

/// How many owner heartbeats of one subscription may wait for an owner's
/// descriptor to be read (`freshness.v2` §2.5, "What it holds is
/// bounded"). Past it a put waits for no read: it is read in its turn,
/// behind those held, through the catalog known for its run when it
/// arrived, or with none, every group `unknown_catalog`, and counted
/// ([`Subscription::owner_heartbeats_unqueued`]). So it is never fresh
/// for want of a read, and never read ahead of the puts held on its key,
/// whose sequence it would move (#1146).
pub const OWNER_QUEUE: usize = 64;

/// How many owner heartbeats of one subscription may be held at all while
/// a descriptor's read runs: [`OWNER_QUEUE`] waiting for it, and past
/// them those decided without it, each holding its body until its turn.
/// One more is dropped, never read and counted
/// ([`Subscription::owner_heartbeats_dropped`]), so what a slow read
/// holds stays bounded whatever the put rate and the caller's timeout
/// (review-bot on #1169). Its key then reads a gap at its next put read:
/// the members it would have confirmed go stale, never fresh.
pub const OWNER_HELD: usize = 4 * OWNER_QUEUE;

/// How long a read of an owner's descriptor that failed stands for its
/// run before the next one is made: its owner heartbeats meanwhile read no
/// group (core §8.6, never a guess), one GET a period at most, never one
/// a put.
pub const OWNER_CATALOG_RETRY: Duration = Duration::from_secs(30);

/// What a read of one provider's descriptor said of the catalog it names
/// under a run.
struct Asked {
    run: zenkey_model::wire::Run,
    /// The catalog named; `None` where it names none, and where the read
    /// failed.
    named: Option<zenkey_model::catalog::CatalogId>,
    /// For a read that failed, when the next one may be made.
    retry: Option<Instant>,
}

/// The catalog each bound provider names in its descriptor, as last read
/// for a run, and how many owner heartbeats wait behind such a read.
#[derive(Default)]
struct Named {
    by: BTreeMap<Addr, Asked>,
    pending: usize,
}

impl Named {
    /// What `addr` names under `run`, where a read said: `Some(None)` for
    /// an owner that names no catalog, and for a read that failed until
    /// its retry is due at `now`. `None`: to be read.
    fn of(
        &self,
        addr: &Addr,
        run: zenkey_model::wire::Run,
        now: Instant,
    ) -> Option<Option<zenkey_model::catalog::CatalogId>> {
        let asked = self.by.get(addr).filter(|a| a.run == run)?;
        match asked.retry {
            Some(due) if now >= due => None,
            _ => Some(asked.named),
        }
    }
}

/// The reads of one subscription's owner heartbeats waiting to be handed
/// to its callback, in the order they were made, and whether one is being
/// handed over now: the callback runs under no lock of the subscription's,
/// one read at a time.
#[derive(Default)]
struct Outbox {
    queue: VecDeque<HeartbeatRead>,
    delivering: bool,
}

/// What a heartbeat's section did to a followed collection
/// (`zenkey_model::freshness::SectionRead`, without `not_followed`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeartbeatSection {
    /// Its digest was the view's: these members, vouched for, confirmed,
    /// base-relative in key order (none when it vouches for none).
    Confirmed(Vec<String>),
    /// Its digest or live count was not the view's: nothing confirmed.
    Diverged,
    /// Its map bit was 0: the collection not available, nothing confirmed.
    Absent,
    /// Across a face whose policy states `clocks_agree = true`, the
    /// heartbeat's time was behind this reader's clock by more than the
    /// collection's ttl plus the delta: nothing confirmed, and no
    /// divergence counted (`freshness.v2` §2.5, "A late heartbeat").
    Late,
}

/// A collection a subscription follows by heartbeats: the revision's
/// layout, and the collection's index in it.
struct Followed {
    layout: zenkey_model::heartbeat::Layout,
    index: usize,
    /// Whether it is a per-key resource (core §4.2): only then is a
    /// `reply_del` on its member an owner's answer (#977's E4).
    per_key: bool,
}

impl Followed {
    /// The collection's class: the owner heartbeat key that confirms it
    /// (`freshness.v2` §2.4).
    fn class(&self) -> zenkey_model::heartbeat::Class {
        self.layout.collections[self.index].class
    }

    /// The horizon of a subscription to the heartbeat covering `contract`,
    /// the revision this layout is of (core §8.5):
    /// [`zenkey_model::link::redeclare_heartbeat_horizon`]'s, read from the
    /// layout in hand.
    fn heartbeat_horizon(&self, contract: &Contract) -> Option<Duration> {
        zenkey_model::freshness::uses_v2(contract)
            .then(|| self.layout.horizon())
            .flatten()
    }

    /// The horizon of a subscription to the owner heartbeat key of the
    /// collection's class, as a reader holding `contract` alone can tell
    /// it (core §8.5):
    /// [`zenkey_model::link::redeclare_owner_heartbeat_horizon`]'s, read
    /// from the layout in hand.
    fn owner_heartbeat_horizon(&self, contract: &Contract) -> Option<Duration> {
        zenkey_model::freshness::uses_v2(contract)
            .then(|| self.layout.class_horizon(self.class()))
            .flatten()
    }

    /// One provider's view of the collection, in `views`, made when it is
    /// first heard of.
    fn view_in<'a>(
        &self,
        views: &'a mut BTreeMap<Addr, Views<Moment>>,
        addr: &Addr,
    ) -> &'a mut View<Moment> {
        let vs = views.entry(addr.clone()).or_default();
        if vs.view(&self.layout.iface).is_none() {
            let mut v = View::new(self.layout.clone());
            v.follow(self.index);
            vs.insert(v);
        }
        vs.view_mut(&self.layout.iface).expect("just inserted")
    }
}

/// Whether `r` is one of its revision's collections, as
/// [`zenkey_model::heartbeat::Layout::of`] lists them: a `state` or
/// `@state` resource with a horizon above 0 (core §7.5).
fn is_collection(r: &Resource) -> bool {
    matches!(r.token, KindToken::State | KindToken::ExplicitState)
        && zenkey_model::freshness::horizon_of(r).ttl().is_some()
}

impl Consumer {
    pub(crate) fn new(
        session: &zenoh::Session,
        me: Option<&Addr>,
        role: &str,
        contract: Arc<Contract>,
        providers: &[String],
        params: &BTreeMap<String, String>,
    ) -> Result<Self> {
        let providers = providers
            .iter()
            .map(|p| Provider::parse(p))
            .collect::<Result<Vec<_>>>()?;
        let params = params
            .iter()
            .map(|(k, v)| {
                let v = match (v.as_str(), me) {
                    ("self.system", Some(me)) => me.system.to_string(),
                    ("self.service", Some(me)) => me.service.to_string(),
                    ("self.system" | "self.service", None) => {
                        return Err(Error::Contract(format!(
                            "parameter {k:?} = {v:?} needs a service of its own (R2); a tool has none"
                        )));
                    }
                    (other, _) => other.to_owned(),
                };
                Ok((k.clone(), v))
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            session: session.clone(),
            role: role.to_owned(),
            contract,
            providers,
            params,
            presence: Presence::Observable,
            watch: None,
            epsilon: None,
            declaring: None,
            refused: None,
            reread_timeout: REREAD_TIMEOUT,
            deletions_kept: crate::state::DEFAULT_WINDOW,
            every_arrival: false,
            catalog_timeout: OWNER_CATALOG_TIMEOUT,
            epoch: zenkey_model::catalog::EPOCH_WITHOUT_CATALOG,
            far: None,
            catalogs: Arc::default(),
            redeclaring: Arc::default(),
            clock: ReaderClock::default(),
            #[cfg(test)]
            layouts: Arc::default(),
        })
    }

    /// Reads across a constrained face (core §8.1, §8.5; `link.v2` §2.20,
    /// §2.21), as `far` states it:
    /// - **every GET waits at least the face's `reply_timeout_ms`**: S4's
    ///   GET and a seed ([`Consumer::get`], [`Consumer::get_answer`]), an
    ///   event's replay, a re-read of a diverged collection, and the read
    ///   of an owner's descriptor for the catalog it names, where it is
    ///   read ([`Consumer::with_owner_catalog_timeout`]), and every read of
    ///   presence ([`Consumer::presence`], [`Consumer::present`],
    ///   [`Consumer::wait_for_provider`]'s rounds, [`Consumer::liveness`]),
    ///   each GET of a descriptor it asks among them: a device on a first
    ///   hop holds its instance token alone (§8.1), so a read of its
    ///   presence asks for its descriptor across the face. A reply later
    ///   than the query's timeout is dropped by the router (core Appendix
    ///   B);
    /// - **where the medium repairs no lost frame** (`arq = false`), each
    ///   subscription with a horizon is declared again after two horizons
    ///   of silence while the session's transport stayed up
    ///   ([`crate::redeclare`], [`Subscription::redeclared`]): a resource's
    ///   `freshness.ttl_s`, or a heartbeat's, the shortest of its
    ///   collections' ([`zenkey_model::link::redeclare_horizon`]);
    /// - **where the deployment gave its word on the clocks**
    ///   (`clocks_agree = true`; `link.v2` §2.22), a delivery whose own
    ///   time is behind this reader's clock by more than its resource's
    ///   ttl plus the delta ([`crate::state::HLC_DELTA`]) confirms nothing
    ///   (`freshness.v1` §2.5, `freshness.v2` §2.5): it is delivered,
    ///   marked [`Delivery::late`], it restarts no member's age, and it is
    ///   counted ([`Subscription::deliveries_late`]). A heartbeat is read
    ///   so against each collection's ttl ([`HeartbeatSection::Late`]). A
    ///   delivery that carries no time, or one ahead, confirms by its
    ///   arrival, and so does every one while this reader cannot trust its
    ///   clock ([`Consumer::set_clock_unknown`],
    ///   [`Subscription::deliveries_read_untrusted`]).
    ///
    /// The session is the application's, opened with the face's transport
    /// ([`zenkey_model::link::FarSide::session_keys`]); whether presence is
    /// observable across the face at all is [`Consumer::with_presence`]'s
    /// to say.
    #[must_use]
    pub fn across(mut self, far: &zenkey_model::link::FarSide) -> Self {
        self.reread_timeout = far.at_least(self.reread_timeout);
        self.catalog_timeout = far.at_least(self.catalog_timeout);
        self.far = Some(far.clone());
        self.redeclaring = Arc::default();
        self
    }

    /// The face [`Consumer::across`] named, if any.
    #[must_use]
    pub fn far_side(&self) -> Option<&zenkey_model::link::FarSide> {
        self.far.as_ref()
    }

    /// Reads a delivery's own time against `minter`'s clock, and by its
    /// trust: a service's consumer, whose clock is its service's (core
    /// §5.1's [`zenkey_model::deadline::Clock`]).
    #[must_use]
    pub(crate) fn with_minter(mut self, minter: Arc<Minter>) -> Self {
        self.clock.minter = Some(minter);
        self
    }

    /// Says whether this reader's clock is unknown: a clock its
    /// application does not trust to read the time. While it is, across a
    /// face whose policy states `clocks_agree = true` the consumer and its
    /// clones refuse no delivery as late (`freshness.v1` §2.5, "A clock
    /// it cannot trust"): each confirms by its arrival, and one that
    /// carried a time is counted apart
    /// ([`Subscription::deliveries_read_untrusted`]). It holds for the
    /// subscriptions already made too.
    ///
    /// A service's consumer is unknown as well while its service's minter
    /// is ([`Minter::set_clock_unknown`]), and reads as with an unknown
    /// clock while the clock guard holds it ahead (core §4.3). A tool's
    /// consumer has no minter: its clock is this host's wall clock, and
    /// this is the only word on it.
    pub fn set_clock_unknown(&self, unknown: bool) {
        self.clock.unknown.store(unknown, Ordering::Relaxed);
    }

    /// What its subscriptions read a delivery's own time with: `Some`
    /// only across a face whose policy states `clocks_agree = true`.
    fn late_check(&self) -> Option<LateCheck> {
        self.far
            .as_ref()
            .filter(|f| f.refuses_late())
            .map(|_| LateCheck {
                clock: self.clock.clone(),
                epoch: self.epoch,
            })
    }

    /// `timeout`, at least the face's reply timeout across a face (core
    /// §8.1).
    fn reply_wait(&self, timeout: Duration) -> Duration {
        self.far.as_ref().map_or(timeout, |f| f.at_least(timeout))
    }

    /// Where this consumer's subscriptions re-declare, and are repaired,
    /// after silence: a face whose medium repairs no lost frame. One for
    /// the consumer, so that a subscription with no horizon follows the
    /// others (core §8.5).
    async fn redeclaring(&self) -> Result<Option<Arc<crate::redeclare::Redeclaring>>> {
        match &self.far {
            Some(f) if f.redeclares() => Ok(Some(Arc::clone(
                self.redeclaring
                    .get_or_try_init(|| async {
                        crate::redeclare::Redeclaring::start(&self.session)
                            .await
                            .map(Arc::new)
                    })
                    .await?,
            ))),
            _ => Ok(None),
        }
    }

    /// How long a subscription's re-read of a diverged collection waits
    /// for its replies (`freshness.v2` §2.5): across a slow face, at least
    /// its round trip. [`REREAD_TIMEOUT`] unless set, and at least the
    /// face's reply timeout across one ([`Consumer::across`]).
    #[must_use]
    pub fn with_reread_timeout(mut self, timeout: Duration) -> Self {
        self.reread_timeout = self.reply_wait(timeout);
        self
    }

    /// Hands a state's subscription every arrival, in the order they came,
    /// a value older than the one before it among them: for a tool that
    /// judges the order itself, or shows what arrived (observer §4.1).
    ///
    /// Without it a subscription to a state orders each key's values (core
    /// §4.3's consumer rule): a delivery whose seq is not above the last
    /// one's of its run is dropped, counted
    /// ([`Subscription::deliveries_outdated`]) and confirms nothing. Over
    /// two bearers an older put held on the slow one arrives last. A value
    /// of another run is accepted. A stream and an event are never ordered
    /// so.
    #[must_use]
    pub fn with_every_arrival(mut self) -> Self {
        self.every_arrival = true;
        self
    }

    /// How long a subscription holds a member's deletion after it heard it,
    /// before it forgets the member (`freshness.v1` §2.5, "A delete it
    /// forgot"): [`crate::state::DEFAULT_WINDOW`], S3's window, unless set.
    /// Never less than the resource's ttl, within which a delete is news,
    /// nor than the re-read's timeout ([`Consumer::with_reread_timeout`]),
    /// whose answer is merged with what was heard since it was asked.
    ///
    /// Until then the member reads deleted, and an older put of its run
    /// that arrives late is refused (core §4.3). A deployment whose bearer
    /// may hold a put for longer than this states that time here. It is
    /// forgotten as the resource's next delivery arrives, whatever its key:
    /// a subscription gone quiet holds what it held, and no more.
    #[must_use]
    pub fn with_deletions_kept(mut self, kept: Duration) -> Self {
        self.deletions_kept = kept;
        self
    }

    /// How long a subscription to a resource of `horizon` holds a deletion.
    fn deletions_kept_for(&self, horizon: &Horizon) -> Duration {
        self.deletions_kept
            .max(self.reread_timeout)
            .max(horizon.ttl().unwrap_or_default())
    }

    /// How long a subscription's read of an owner's descriptor waits for
    /// its replies, to learn the catalog the owner names under a run (core
    /// §8.6; `freshness.v2` §2.5): across a slow hop, at least the
    /// descriptor's round trip, which took 5.7 s over RF (#1146).
    /// [`OWNER_CATALOG_TIMEOUT`] unless set, and at least the face's reply
    /// timeout across one ([`Consumer::across`]). The owner heartbeats
    /// heard meanwhile wait for it, at most [`OWNER_QUEUE`] of them, and
    /// a read that fails names no catalog for [`OWNER_CATALOG_RETRY`].
    #[must_use]
    pub fn with_owner_catalog_timeout(mut self, timeout: Duration) -> Self {
        self.catalog_timeout = self.reply_wait(timeout);
        self
    }

    /// Reads packed records' `time` fields under `epoch`, the deployment
    /// epoch in seconds (core §7.6, §8.6). A service's consumer reads under
    /// its catalog's ([`crate::ServiceBuilder::catalog`]), the deployment's
    /// word for every provider it binds.
    #[must_use]
    pub fn with_deployment_epoch(mut self, epoch: i64) -> Self {
        self.epoch = epoch;
        self
    }

    /// Reads under `catalog`'s epoch ([`Consumer::with_deployment_epoch`]),
    /// and an owner heartbeat's indices through it
    /// ([`Consumer::with_catalogs`]): a tool's, given the deployment's
    /// catalog.
    #[must_use]
    pub fn with_catalog(self, catalog: &zenkey_model::catalog::Catalog) -> Self {
        self.with_deployment_epoch(catalog.epoch())
            .with_catalogs([catalog.clone()])
    }

    /// Holds `catalogs` (core §8.6), in place of any held: an owner
    /// heartbeat's group is read through the one its owner's descriptor
    /// names among them, or a successor of it (core §7.5; `freshness.v2`
    /// §2.5). Where no descriptor reaches this consumer, as across a
    /// constrained face, the last one given is the deployment's word; with
    /// presence unavailable ([`Consumer::with_presence`]) no descriptor is
    /// read, and it is the word at once. A
    /// subscription made outside a tokio runtime reads no descriptor, so
    /// it reads no group: an owner that names no catalog writes no index,
    /// and its own catalog would be a guess (core §8.6). With none given,
    /// a subscription declares no owner heartbeat key at all: it could
    /// read no group. The epoch stays
    /// [`Consumer::with_deployment_epoch`]'s.
    #[must_use]
    pub fn with_catalogs(
        mut self,
        catalogs: impl IntoIterator<Item = zenkey_model::catalog::Catalog>,
    ) -> Self {
        self.catalogs = Arc::new(catalogs.into_iter().collect());
        self
    }

    /// The catalogs it reads an owner heartbeat's indices through, and a
    /// provider's compact descriptor (core §3.3).
    #[must_use]
    pub fn catalogs(&self) -> &[zenkey_model::catalog::Catalog] {
        &self.catalogs
    }

    /// What it reads a provider's descriptor through (core §3.3): the
    /// catalogs it holds and its contract, each other revision a compact
    /// descriptor names retrieved (§8.4). Without a catalog, a compact
    /// descriptor is not read (`unknown_catalog`), never guessed (§8.6).
    pub(crate) fn held(&self) -> crate::presence::Held {
        crate::presence::Held::new(Arc::clone(&self.catalogs), vec![Arc::clone(&self.contract)])
            .retrieving()
    }

    /// The deployment epoch its typed reads count `time` fields from.
    #[must_use]
    pub fn deployment_epoch(&self) -> i64 {
        self.epoch
    }

    /// A consumer for a tool, which has no service of its own: `contract`
    /// is typically built from a retrieved bundle
    /// ([`crate::Implementation::from_bundle`]), `providers` are service
    /// addresses, exact or wildcard (R1), and `params` binds template
    /// parameters to values (R2; `self.*` needs a service and is refused).
    /// It appears in no graph: a component that should is a service.
    pub fn for_tool(
        session: &zenoh::Session,
        contract: Arc<Contract>,
        providers: &[&str],
        params: &BTreeMap<String, String>,
    ) -> Result<Self> {
        let providers: Vec<String> = providers.iter().map(|p| (*p).to_owned()).collect();
        Self::new(session, None, "tool", contract, &providers, params)
    }

    /// Marks presence unobservable for this role's providers (R7): set by a
    /// deployment whose providers sit across a constrained face. Its
    /// subscriptions then read no descriptor for an owner heartbeat's
    /// catalog, since none crosses (core §8.5, §8.6): each group is read
    /// at once through the last catalog given, the deployment's word
    /// ([`Consumer::with_catalogs`]; `freshness.v2` §2.5).
    #[must_use]
    pub fn with_presence(mut self, presence: Presence) -> Self {
        self.presence = presence;
        self
    }

    /// Follows its timed subscriptions' owners on `watch`, a session of the
    /// consumer's own that holds their liveliness subscribers (`timing.v1`
    /// §2.5, core §8.1, 0.37): a known member is then waited for from its
    /// owner's presence, and a member ends when its member tokens are gone.
    /// The consumer's own session goes on making every read. Without one, a
    /// member is judged from its first arrival, and ends only forgotten.
    #[must_use]
    pub fn with_watch(mut self, watch: zenoh::Session) -> Self {
        self.watch = Some(watch);
        self
    }

    /// ε (`timing.v1` §2.6): the deployment's stated bound on how far an
    /// owner's stamps and this host's wall clock disagree, under which a
    /// sample older than its lifespan is discarded. A service's consumer
    /// takes it from its binding's `clock_bound_ms`; `None` states none, and
    /// nothing is discarded. Never the HLC's delta.
    #[must_use]
    pub fn with_clock_bound(mut self, epsilon: Option<Duration>) -> Self {
        self.epsilon = epsilon;
        self
    }

    /// Names the contract declaring the role and the role's name, for a
    /// tool's consumer ([`Consumer::for_tool`]), whose role a contract it
    /// holds declares: what [`Consumer::arbitrate`] reads the role's
    /// requirement from. A service's consumer has its own already.
    #[must_use]
    pub fn declared_by(mut self, declaring: Arc<Contract>, role: &str) -> Self {
        self.declaring = Some(declaring);
        role.clone_into(&mut self.role);
        self
    }

    /// Hands `on_refused` each sample this consumer's subscriptions refuse
    /// as undecodable ([`Refused`]), beside its count
    /// ([`Subscription::undecodable`]), from the subscriber's callback, and
    /// each occurrence [`Consumer::replay`] skips as undecodable, from the
    /// replay's task: a replay's count (core §2.6, "It counts it
    /// undecodable"). A tool that shows samples shows such a one, its
    /// refusal named, and never drops it silently (observer §7.3). Without
    /// it a subscription's sample is counted alone, and a replay's logged.
    #[must_use]
    pub fn with_refused(mut self, on_refused: impl Fn(Refused) + Send + Sync + 'static) -> Self {
        self.refused = Some(Arc::new(on_refused));
        self
    }

    pub(crate) fn with_declaring(mut self, declaring: Option<Arc<Contract>>) -> Self {
        self.declaring = declaring;
        self
    }

    /// Follows one provider at a time (`arbitration.v1`, #909,
    /// [`crate::arbitration`]): the role's declaration read from the
    /// contract declaring it and this consumer's, the revision held (§2.2,
    /// §2.3), refused unless arbitrated; its one stream subscribed through
    /// every bound provider, ranked in the binding's order (§2.4); its
    /// withdrawals heard on [`Consumer::with_watch`]'s session, and read
    /// again on this one (§2.7), unless presence is unavailable (R7,
    /// §2.12), when the deadline alone judges; each sample's lifespan on
    /// [`Consumer::with_clock_bound`]'s ε (§2.5). `on_event` is handed, in
    /// decision order and from a task of its own, the `start` switch to
    /// the dead-man, each later switch, and each arrival of the active
    /// provider, nothing else. It returns once the watch's round trip
    /// stood, or ran to its timeout.
    pub async fn arbitrate<C>(&self, on_event: C) -> Result<crate::arbitration::Arbitration>
    where
        C: Fn(crate::arbitration::ArbitrationEvent) + Send + Sync + 'static,
    {
        let watch = match self.presence {
            Presence::Observable => self.watch.clone(),
            Presence::Unavailable => None,
        };
        let mut inputs = crate::arbitration::Inputs {
            session: &self.session,
            watch,
            role: &self.role,
            declaring: self.declaring.as_deref(),
            required: &self.contract,
            providers: &self.providers,
            params: &self.params,
            epsilon: self.epsilon,
            selectors: Vec::new(),
            held: self.held(),
        };
        let declared = crate::arbitration::arbitrated(&inputs)?;
        inputs.selectors = self.selectors(&declared.resource())?;
        crate::arbitration::start(inputs, on_event).await
    }

    /// The ε it judges lifespans under, if one is stated.
    #[must_use]
    pub fn clock_bound(&self) -> Option<Duration> {
        self.epsilon
    }

    #[must_use]
    pub fn role(&self) -> &str {
        &self.role
    }

    #[must_use]
    pub fn interface(&self) -> &IfaceId {
        &self.contract.iface
    }

    /// The bound providers (R1).
    #[must_use]
    pub fn providers(&self) -> &[Provider] {
        &self.providers
    }

    /// The session it reads through: zenoh stays reachable.
    #[must_use]
    pub fn session(&self) -> &zenoh::Session {
        &self.session
    }

    /// The role's parameter bindings (R2), resolved.
    #[must_use]
    pub fn params(&self) -> &BTreeMap<String, String> {
        &self.params
    }

    /// The revision of the required interface it is compiled against (R4).
    #[must_use]
    pub fn contract(&self) -> &Contract {
        &self.contract
    }

    /// Its watch session, if it holds one ([`Consumer::with_watch`]).
    pub(crate) fn watch_session(&self) -> Option<&zenoh::Session> {
        self.watch.as_ref()
    }

    /// The same consumer, bound to `addr` alone: a follower's seed of one
    /// provider (`redundancy.v2` §2.10).
    pub(crate) fn bound_to(&self, addr: &Addr) -> Self {
        let mut c = self.clone();
        c.providers = vec![Provider::exact(addr)];
        c
    }

    /// The lifespan a delivery not judged by a timed subscription carries:
    /// a seed's value (`timing.v1` §2.6's premise for `r`).
    pub(crate) fn premise(&self, r: &Resource) -> LifespanSample {
        timing::Plan::new(
            r,
            &self.contract.iface,
            &self.providers,
            &self.params,
            self.epsilon,
        )
        .premise()
    }

    pub(crate) fn resource(&self, name: &str) -> Result<&Resource> {
        name.split_once('/')
            .and_then(|(t, tpl)| self.contract.resource(t.parse().ok()?, tpl))
            .ok_or_else(|| Error::NoResource {
                iface: self.contract.iface.clone(),
                resource: name.to_owned(),
            })
    }

    /// The key expressions a subscription on `resource` uses: one per
    /// bound provider, with R2's parameter bindings applied and every other
    /// parameter a wildcard. An event's selector ends in `*`, its
    /// occurrence chunk. A
    /// state GET's are [`Consumer::get_selectors`].
    pub fn selectors(&self, resource: &str) -> Result<Vec<OwnedKeyExpr>> {
        let r = self.resource(resource)?;
        let iface = self.contract.iface.to_string();
        let mut tail: Vec<String> = r
            .template
            .segments()
            .iter()
            .map(|seg| match seg {
                Segment::Literal(l) => l.clone(),
                Segment::Param(n) => self
                    .params
                    .get(n)
                    .map_or_else(|| "*".to_owned(), |v| chunk_slug(v)),
                Segment::Rest(n) => self
                    .params
                    .get(n)
                    .map_or_else(|| "**".to_owned(), |v| chunk_slug(v)),
            })
            .collect();
        if r.kind == Kind::Event {
            tail.push("*".to_owned());
        }
        self.providers
            .iter()
            .map(|p| {
                let (sys, svc) = p.chunks();
                let ke = format!("zk2/{sys}/{svc}/{iface}/{}/{}", r.token, tail.join("/"));
                OwnedKeyExpr::try_from(ke).map_err(zenoh)
            })
            .collect()
    }

    /// Subscribes to `resource` across the bound providers. It resolves at
    /// once, without presence (R1, R5). Samples on a non-concrete key are
    /// discarded and counted (R6). A sample on a concrete key that does not
    /// resolve to a member of the resource through a bound provider is
    /// dropped and counted apart ([`Subscription::unresolved`]); every other
    /// one is delivered attributed, but one that arrives expired
    /// (`timing.v1` §2.6), which is counted ([`Subscription::expired`]).
    ///
    /// [`Consumer::subscribe_timed`], its timing events dropped.
    pub async fn subscribe<C>(&self, resource: &str, callback: C) -> Result<Subscription>
    where
        C: Fn(Delivery) + Send + Sync + 'static,
    {
        self.subscribe_timed(resource, callback, |_| {}).await
    }

    /// [`Consumer::subscribe`], handing `on_timing` what the subscription
    /// judges of a timed stream (`timing.v1`, [`crate::timing`]): each
    /// provider's members missed, met, ended, or past its bound (§2.5), and
    /// each sample discarded as expired (§2.6), in the order judged, from a
    /// task of its own. A resource that is not a timed stream has none.
    ///
    /// It returns once its first reads stand: the providers' descriptors
    /// (with a lifespan) and their presence after the watch session's round
    /// trip (with a deadline), each provider's at once. On a session cut
    /// off from every router that is about one [`timing::READ_TIMEOUT`] per
    /// kind of read, beside the round trip's own wait. Samples are
    /// delivered from the data subscribers' declaration on.
    pub async fn subscribe_timed<C, T>(
        &self,
        resource: &str,
        callback: C,
        on_timing: T,
    ) -> Result<Subscription>
    where
        C: Fn(Delivery) + Send + Sync + 'static,
        T: Fn(TimingEvent) + Send + Sync + 'static,
    {
        self.subscribe_inner(resource, callback, on_timing, |_| {}, None)
            .await
    }

    /// [`Consumer::subscribe`], handing `on_confirm` what each heartbeat
    /// confirmed of the collection subscribed (#978's F2): a resource that
    /// is no collection, or one whose template parameters the consumer
    /// binds, hears no heartbeat.
    pub async fn subscribe_confirmed<C, F>(
        &self,
        resource: &str,
        callback: C,
        on_confirm: F,
    ) -> Result<Subscription>
    where
        C: Fn(Delivery) + Send + Sync + 'static,
        F: Fn(Confirmation) + Send + Sync + 'static,
    {
        self.subscribe_inner(
            resource,
            callback,
            |_| {},
            move |h: HeartbeatRead| {
                if let HeartbeatSection::Confirmed(keys) = h.section {
                    on_confirm(Confirmation {
                        provider: h.provider,
                        keys,
                        heartbeat: h.heartbeat,
                        arrival: h.arrival,
                        owner_time: h.owner_time,
                    });
                }
            },
            None,
        )
        .await
    }

    /// [`Consumer::subscribe`], handing `on_heartbeat` every heartbeat its
    /// view read for the collection subscribed (#990 V6): confirmed,
    /// diverged, absent or late, and whether one was lost before it
    /// ([`HeartbeatRead`]). [`Consumer::subscribe_confirmed`] hands over
    /// only the confirmations.
    pub async fn subscribe_heartbeats<C, F>(
        &self,
        resource: &str,
        callback: C,
        on_heartbeat: F,
    ) -> Result<Subscription>
    where
        C: Fn(Delivery) + Send + Sync + 'static,
        F: Fn(HeartbeatRead) + Send + Sync + 'static,
    {
        self.subscribe_inner(resource, callback, |_| {}, on_heartbeat, None)
            .await
    }

    /// Its revision's layout. A layout holds the revision's fingerprint,
    /// the canonical bytes and the hash of the whole contract, which cost
    /// far more than declaring a subscriber does. A subscription computes
    /// it for a collection alone, and once (#1317).
    fn layout(&self) -> zenkey_model::heartbeat::Layout {
        #[cfg(test)]
        self.layouts.fetch_add(1, Ordering::Relaxed);
        zenkey_model::heartbeat::Layout::of(&self.contract)
    }

    /// The collection `r` is, followed by heartbeats: a state with a
    /// horizon above 0 (core §7.5's collections) none of whose template
    /// parameters this consumer binds, so it hears every member of each
    /// bound provider.
    fn followed(&self, r: &Resource) -> Option<Followed> {
        let bound = r
            .template
            .params()
            .any(|(name, _)| self.params.contains_key(name));
        if bound || !is_collection(r) {
            return None;
        }
        let layout = self.layout();
        let index = layout.index_of(&format!("{}/{}", r.token, r.template))?;
        Some(Followed {
            layout,
            index,
            per_key: zenkey_model::collection::per_key(&self.contract, r),
        })
    }

    /// [`Consumer::subscribe_heartbeats`], each heartbeat covering the
    /// interface, and each owner heartbeat, handed to `gate` before its view
    /// reads it: a follower's fence (`redundancy.v2` §2.10, [`BeatGate`]).
    pub(crate) async fn subscribe_gated<C, F>(
        &self,
        resource: &str,
        callback: C,
        on_heartbeat: F,
        gate: Arc<dyn BeatGate>,
    ) -> Result<Subscription>
    where
        C: Fn(Delivery) + Send + Sync + 'static,
        F: Fn(HeartbeatRead) + Send + Sync + 'static,
    {
        self.subscribe_inner(resource, callback, |_| {}, on_heartbeat, Some(gate))
            .await
    }

    async fn subscribe_inner<C, T, F>(
        &self,
        resource: &str,
        callback: C,
        on_timing: T,
        on_confirm: F,
        gate: Option<Arc<dyn BeatGate>>,
    ) -> Result<Subscription>
    where
        C: Fn(Delivery) + Send + Sync + 'static,
        T: Fn(TimingEvent) + Send + Sync + 'static,
        F: Fn(HeartbeatRead) + Send + Sync + 'static,
    {
        let r = self.resource(resource)?.clone();
        let name = format!("{}/{}", r.token, r.template);
        let layout = self.packed_layout(&r)?;
        let frame_layout = self.frame_layout(&r)?;
        // A frame's `time` fields count from the deployment epoch, as a
        // packed record's do (core §7.6, §8.6).
        let epoch = self.epoch;
        let plan = timing::Plan::new(
            &r,
            &self.contract.iface,
            &self.providers,
            &self.params,
            self.epsilon,
        );
        let premise = plan.premise();
        let declared = Moment::now(Duration::ZERO);
        let since = declared.instant();
        let prepared = timing::prepare(plan, since);
        let engine = prepared.as_ref().map(|p| Arc::clone(&p.engine));
        let callback = Arc::new(callback);
        let followed = self.followed(&r).map(Arc::new);
        // `freshness.v1` §2.5, "A late delivery": only across a face whose
        // deployment gave its word on the clocks.
        let late_check = self.late_check();
        let freshness = zenkey_model::freshness::horizon_of(&r);
        let ordered = r.kind == Kind::State && !self.every_arrival;
        let deletions_kept = self.deletions_kept_for(&freshness);
        let seen = Arc::new(Seen {
            ordered,
            deletions_kept,
            ..Seen::default()
        });
        // Core §8.5: across a face whose medium repairs no lost frame, a
        // subscription is declared again, and repaired, after silence: by
        // its horizon, or beside the consumer's others with none.
        // Its slots are forgotten unless the subscription is built: a `?`
        // below would otherwise leave them live in the consumer's
        // `Redeclaring` for its life (#1185's review).
        let redeclaring = self.redeclaring().await?;
        let mut slots = Slots::new(redeclaring.clone());
        let horizon = zenkey_model::link::redeclare_horizon(&self.contract, &r);
        let heartbeats = match &followed {
            Some(f) => {
                let on_confirm = Arc::new(on_confirm);
                let mut subs = self
                    .heartbeat_subscribers(
                        f,
                        &seen,
                        &on_confirm,
                        redeclaring.as_deref(),
                        &mut slots.ids,
                        gate.as_ref(),
                    )
                    .await?;
                subs.extend(
                    self.owner_heartbeat_subscribers(
                        f,
                        &seen,
                        &on_confirm,
                        redeclaring.as_deref(),
                        &mut slots.ids,
                        gate.as_ref(),
                    )
                    .await?,
                );
                subs
            }
            None => Vec::new(),
        };
        let mut subs = Vec::new();
        for ke in self.selectors(resource)? {
            let (seen, callback, r, name, engine, layout, followed, frame_layout) = (
                Arc::clone(&seen),
                Arc::clone(&callback),
                r.clone(),
                name.clone(),
                engine.clone(),
                layout.clone(),
                followed.clone(),
                frame_layout.clone(),
            );
            let (late_check, freshness) = (late_check.clone(), freshness.clone());
            let iface = self.contract.iface.clone();
            let providers = self.providers.clone();
            let on_refused = self.refused.clone();
            let on_sample: crate::redeclare::Callback = Arc::new(move |sample: Sample| {
                // timing.v1 §2.5, §2.6: its arrival, on both clocks,
                // read here, before anything else. `heard` is that instant
                // as an age counts from it (`freshness.v1` §2.5).
                let heard = seen.now();
                let arrival = heard.instant();
                let wall = SystemTime::now();
                let key = sample.key_expr().as_str();
                if key.contains('*') {
                    seen.discarded.fetch_add(1, Ordering::Relaxed);
                    return;
                }
                let Ok(ZkKey::Data {
                    addr,
                    iface: got,
                    resource: mut chunks,
                    ..
                }) = parse(key)
                else {
                    seen.unresolved.fetch_add(1, Ordering::Relaxed);
                    return;
                };
                if got != iface || !providers.iter().any(|p| p.matches(&addr)) {
                    seen.unresolved.fetch_add(1, Ordering::Relaxed);
                    return;
                }
                if r.kind == Kind::Event {
                    chunks.pop();
                }
                let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
                let Some(values) = r.template.matches(&refs) else {
                    seen.unresolved.fetch_add(1, Ordering::Relaxed);
                    return;
                };
                // Core §7.5, §7.6: a refused envelope, or a packed
                // record its layout refuses, is undecodable, never
                // delivered, never an arrival; so is a sample on an
                // events key that carries no event, a delete among them
                // (§2.6).
                let occurred = crate::inband::event_time(&sample);
                let no_event = r.kind == Kind::Event && occurred.is_none();
                let read = crate::inband::read(sample);
                let (inband, tag) = (read.stamp(), read.tag());
                // Core §7.7: a frame resource's put is a frame, read
                // with its layout by the key's reader.
                let admitted = match &frame_layout {
                    Some(fl) => crate::inband::admit_frame(&read, fl).map(|f| {
                        f.zip(inband).map(|(frame, stamp)| {
                            let key = read.sample().key_expr().as_str().to_owned();
                            let applied = seen
                                .frames
                                .lock()
                                .expect("not poisoned")
                                .entry(key)
                                .or_default()
                                .apply(fl, stamp, &frame);
                            FrameRead {
                                layout: Arc::clone(fl),
                                applied,
                                epoch,
                            }
                        })
                    }),
                    None if r.kind == Kind::Event => {
                        crate::inband::admit_event(&read, layout.as_deref(), no_event)
                            .map(|()| None)
                    }
                    None => crate::inband::admit(&read, layout.as_deref()).map(|()| None),
                };
                let frame = match admitted {
                    Ok(frame) => frame,
                    Err(why) => {
                        seen.undecodable.fetch_add(1, Ordering::Relaxed);
                        // A frame its layout refused is never applied:
                        // its key's reader notes it, so the next frame
                        // follows a gap that counts and names it.
                        if let (Some(_), crate::inband::Read::Framed { stamp, .. }) =
                            (&frame_layout, &read)
                        {
                            let key = read.sample().key_expr().as_str().to_owned();
                            seen.frames
                                .lock()
                                .expect("not poisoned")
                                .entry(key)
                                .or_default()
                                .refuse(*stamp);
                        }
                        tracing::debug!(
                            key = %read.sample().key_expr(),
                            reason = %why.reason(),
                            "an undecodable sample"
                        );
                        if let Some(f) = &on_refused {
                            f(Refused {
                                provider: addr,
                                resource: name.clone(),
                                values,
                                read,
                                why,
                                arrival,
                            });
                        }
                        return;
                    }
                };
                let sample = read.into_sample();
                let key = sample.key_expr().as_str();
                let stamp = sample.timestamp().copied();
                let deleted = sample.kind() == zenoh::sample::SampleKind::Delete;
                // Core §4.3's consumer rule: one state delivery at a time,
                // from its order to its place in the queue. A value with no
                // stamp at all, in band or Zenoh's, is ordered by nothing.
                // One the timing engine discards below, expired, has moved
                // the order all the same: it was put after what is older
                // than it, which no reader takes for the state any more.
                let mut turn = ordered.then(|| seen.turn.lock().expect("not poisoned"));
                if let Some(t) = &mut turn
                    && let Some(mark) =
                        Mark::of(inband, stamp.as_ref().map(crate::inband::stamp_of))
                    && !t.accept(key, mark, deleted, arrival, deletions_kept)
                {
                    seen.outdated.fetch_add(1, Ordering::Relaxed);
                    tracing::debug!(
                        key = %key,
                        "a delivery older than the value held within its run is dropped (core §4.3)"
                    );
                    return;
                }
                let lifespan = match &engine {
                    Some(e) => {
                        match timing::lock(e).arrive(&addr, key, &chunks, &sample, arrival, wall) {
                            Some(l) => l,
                            // Expired: discarded, counted, no arrival.
                            None => return,
                        }
                    }
                    None => premise,
                };
                let now = heard;
                // `freshness.v1` §2.5, "A late delivery": across a face on
                // the deployment's word, a put or a sample whose own time
                // is behind this reader's clock by more than ttl plus the
                // delta is delivered, and confirms nothing. A delete is no
                // confirmation, so none is read.
                let read_as = match &late_check {
                    Some(c) if !deleted => {
                        let read = zenkey_model::freshness::evidence(
                            true,
                            &freshness,
                            own_time_ms(&sample, frame.as_ref(), c.epoch),
                            c.clock.trust(),
                            LateCheck::tolerance_ms(),
                        );
                        match read {
                            Evidence::Late => {
                                seen.late.fetch_add(1, Ordering::Relaxed);
                                tracing::debug!(
                                    key = %key,
                                    "a delivery arrived late across the face: it confirms nothing (freshness.v1 §2.5)"
                                );
                            }
                            Evidence::ClockUntrusted => {
                                seen.read_untrusted.fetch_add(1, Ordering::Relaxed);
                            }
                            _ => {}
                        }
                        read
                    }
                    _ => Evidence::NoWord,
                };
                // `freshness.v2` §2.5, "A put with no time": of a member
                // whose heartbeat this subscription follows, such a put is
                // no confirmation either. Its heartbeat is, read by its
                // time.
                let how = if deleted {
                    Arrived::Delete
                } else {
                    Arrived::put(read_as, followed.is_some())
                };
                let (late, unconfirmed) = (how == Arrived::Late, how == Arrived::NoTime);
                if unconfirmed {
                    seen.unconfirmed.fetch_add(1, Ordering::Relaxed);
                }
                // Neither is evidence that its provider is live now
                // (`freshness.v1` §2.9).
                if how.restarts() {
                    seen.last
                        .lock()
                        .expect("not poisoned")
                        .insert(addr.clone(), heard);
                }
                // A heartbeat's confirmation of the value a late put
                // replaces, which the view forgets with that value.
                let vouched = match &followed {
                    Some(f) if !how.restarts() => {
                        let views = seen.views.lock().expect("not poisoned");
                        views
                            .get(&addr)
                            .and_then(|vs| vs.view(&f.layout.iface))
                            .and_then(|v| v.confirmed(key))
                    }
                    _ => None,
                };
                let forgotten = if r.kind == Kind::Event {
                    Vec::new()
                } else {
                    let mut members = seen.members.lock().expect("not poisoned");
                    let held = members.held.get(key).copied();
                    members.insert(&addr, key, Delivered::next(held, how, vouched, now));
                    members.forget(now, deletions_kept)
                };
                if let Some(f) = &followed {
                    let mut views = seen.views.lock().expect("not poisoned");
                    let view = f.view_in(&mut views, &addr);
                    view.take(key, inband, how, now);
                    // A provider with no view held has nothing to forget.
                    for d in &forgotten {
                        if let Some(v) =
                            (views.get_mut(&d.provider)).and_then(|vs| vs.view_mut(&f.layout.iface))
                        {
                            v.forget_deleted(&d.key, d.at);
                        }
                    }
                }
                if let Some(t) = sample.timestamp() {
                    let offset =
                        StampAge::between(t.get_time().to_system_time(), SystemTime::now());
                    seen.clocks
                        .lock()
                        .expect("not poisoned")
                        .entry(t.get_id().to_string())
                        .and_modify(|m| m.record(offset))
                        .or_insert(ClockMeasure::new(offset));
                }
                let delivery = Delivery {
                    provider: addr,
                    resource: name.clone(),
                    values,
                    sample,
                    arrival,
                    stamp,
                    inband,
                    tag,
                    lifespan,
                    frame,
                    occurred,
                    late,
                    unconfirmed,
                };
                match turn {
                    Some(mut t) => {
                        t.queue.push_back(delivery);
                        drop(t);
                        hand_over(&seen.turn, &*callback);
                    }
                    None => callback(delivery),
                }
            });
            match &redeclaring {
                Some(rd) => slots.ids.push(rd.declare(ke, horizon, on_sample).await?),
                None => subs.push(
                    self.session
                        .declare_subscriber(ke)
                        .callback(move |sample: Sample| on_sample(sample))
                        .await
                        .map_err(zenoh)?,
                ),
            }
        }
        let timing = match prepared {
            Some(p) => Some(
                p.run(
                    timing::Sources {
                        session: self.session.clone(),
                        watch: self.watch.clone(),
                        providers: self.providers.clone(),
                        held: self.held(),
                    },
                    on_timing,
                )
                .await,
            ),
            None => None,
        };
        Ok(Subscription {
            _subs: subs,
            _heartbeats: heartbeats,
            redeclaring: slots.built(),
            followed,
            seen,
            since,
            declared,
            timing,
        })
    }

    /// One heartbeat subscriber per bound provider, on the key of its
    /// heartbeat covering this interface: each heartbeat folded into the
    /// provider's view, what it did to the collection handed to
    /// `on_confirm`.
    ///
    /// Through `redeclaring` across a face (core §8.5), each is declared
    /// again after two of the heartbeat's horizons of silence, where the
    /// contract uses `freshness.v2`, and is not among those returned.
    ///
    /// With a `gate` (a follower's, `redundancy.v2` §2.10), each heartbeat
    /// admitted is handed to it before the view reads it, and is read when
    /// the gate says, if ever.
    async fn heartbeat_subscribers<F>(
        &self,
        f: &Arc<Followed>,
        seen: &Arc<Seen>,
        on_confirm: &Arc<F>,
        redeclaring: Option<&crate::redeclare::Redeclaring>,
        slots: &mut Vec<crate::redeclare::SlotId>,
        gate: Option<&Arc<dyn BeatGate>>,
    ) -> Result<Vec<Subscriber<()>>>
    where
        F: Fn(HeartbeatRead) + Send + Sync + 'static,
    {
        let horizon = f.heartbeat_horizon(&self.contract);
        let rt = tokio::runtime::Handle::try_current().ok();
        let mut out = Vec::new();
        for p in &self.providers {
            let (sys, svc) = p.chunks();
            let ke = OwnedKeyExpr::try_from(zenkey_model::heartbeat::key(
                sys,
                svc,
                &self.contract.iface,
            ))
            .map_err(zenoh)?;
            let (f, seen, on_confirm, providers) = (
                Arc::clone(f),
                Arc::clone(seen),
                Arc::clone(on_confirm),
                self.providers.clone(),
            );
            let iface = self.contract.iface.clone();
            let (session, timeout, rt) = (self.session.clone(), self.reread_timeout, rt.clone());
            let gate = gate.cloned();
            let late_check = self.late_check();
            let on_sample: crate::redeclare::Callback = Arc::new(move |sample: Sample| {
                let heard = seen.now();
                let arrival = heard.instant();
                // Its reader's clock at its arrival, where a gate reads it
                // in a later turn (`freshness.v2` §2.5, "A late heartbeat").
                let across = late_check.as_ref().map(LateCheck::across);
                let unread = || seen.heartbeats_unread.fetch_add(1, Ordering::Relaxed);
                let Some((addr, covered)) =
                    zenkey_model::heartbeat::covered(sample.key_expr().as_str())
                else {
                    unread();
                    return;
                };
                if covered != iface || !providers.iter().any(|p| p.matches(&addr)) {
                    unread();
                    return;
                }
                // Core §7.5: another form on a heartbeat's key is refused
                // `form`, before its tag or its body is read.
                let (sample, stamp, tag) = match crate::inband::admit_heartbeat(
                    crate::inband::read(sample),
                ) {
                    Ok(heartbeat) => heartbeat,
                    Err(why) => {
                        tracing::debug!(provider = %addr, covered = %covered, refused = why.token(), "a sample on a heartbeat's key is no heartbeat");
                        unread();
                        return;
                    }
                };
                let body = sample.payload().to_bytes().into_owned();
                let fenced = crate::follow::beat_sample(&sample, stamp);
                let key = sample.key_expr().as_str().to_owned();
                let (f, seen, on_confirm, session, rt) = (
                    Arc::clone(&f),
                    Arc::clone(&seen),
                    Arc::clone(&on_confirm),
                    session.clone(),
                    rt.clone(),
                );
                let read_addr = addr.clone();
                let read = move || {
                    let addr = read_addr;
                    let (applied, owner_time, due) = {
                        let mut views = seen.views.lock().expect("not poisoned");
                        let view = f.view_in(&mut views, &addr);
                        let applied = view.apply_across(tag, stamp, &body, heard, across.as_ref());
                        (
                            applied,
                            view.owner_time(),
                            view.reread_due().contains(&f.index),
                        )
                    };
                    if due {
                        reread_once(rt.as_ref(), &session, &f, &seen, &addr, timeout);
                    }
                    let (lost, sections) = match applied {
                        Applied::Read { gap, sections } => (gap, sections),
                        Applied::Older => return,
                        Applied::Revision | Applied::Refused(_) => {
                            seen.heartbeats_unread.fetch_add(1, Ordering::Relaxed);
                            return;
                        }
                    };
                    seen.heartbeats.fetch_add(1, Ordering::Relaxed);
                    let section = match sections.get(f.index) {
                        Some(SectionRead::Confirmed(keys)) => {
                            HeartbeatSection::Confirmed(keys.clone())
                        }
                        Some(SectionRead::Diverged) => HeartbeatSection::Diverged,
                        Some(SectionRead::Absent) => HeartbeatSection::Absent,
                        Some(SectionRead::Late) => HeartbeatSection::Late,
                        // `OtherClass` is a group's reading alone, never a heartbeat's.
                        Some(SectionRead::NotFollowed | SectionRead::OtherClass) | None => return,
                    };
                    count_heartbeat_time(&seen, &f, across.as_ref(), owner_time, &section);
                    on_confirm(HeartbeatRead {
                        provider: addr,
                        group: None,
                        heartbeat: stamp,
                        arrival,
                        owner_time,
                        lost,
                        section,
                    });
                };
                match &gate {
                    Some(g) => g.beat(addr, key, fenced, Box::new(read)),
                    None => read(),
                }
            });
            match redeclaring {
                Some(rd) => slots.push(rd.declare(ke, horizon, on_sample).await?),
                None => out.push(
                    self.session
                        .declare_subscriber(ke)
                        .callback(move |sample: Sample| on_sample(sample))
                        .await
                        .map_err(zenoh)?,
                ),
            }
        }
        Ok(out)
    }

    /// One subscriber per bound provider on its owner heartbeat key of the
    /// followed collection's class (`freshness.v2` §2.5, "Both forms"): a
    /// provider confirms an interface by its heartbeat or by its owner
    /// heartbeats, and a subscriber cannot tell which before it hears one.
    /// Each owner heartbeat is read through the catalog its owner names
    /// ([`crate::answer::owner_catalog`], read once a run on a task of the
    /// subscription's within [`Consumer::with_owner_catalog_timeout`]'s
    /// timeout, the owner heartbeats heard meanwhile kept in order, at
    /// most [`OWNER_QUEUE`] of them waiting for it and those past it read
    /// in their turn), and each group read for this interface handed to
    /// `on_confirm` as one heartbeat, under no lock of the subscription's.
    ///
    /// **With presence unavailable** ([`Consumer::with_presence`]) no
    /// descriptor crosses to it (core §8.5): each owner heartbeat is read
    /// at once through the last catalog it holds, the deployment's word
    /// (§8.6, R7), and no descriptor is read (#1146).
    ///
    /// **A consumer that holds no catalog declares none.** It could read no
    /// group (core §8.6), so the key would tell it nothing it can use: a
    /// member of an interface its owner confirms by owner heartbeats alone
    /// ages from its last confirmation and goes stale either way, the safe
    /// side (`freshness.v2` §2.4, "Readers first"). Observer §7.5 gives a
    /// tool given no catalog no such scope for the same reason.
    ///
    /// **Outside a tokio runtime** nothing reads a descriptor, so no
    /// catalog is named and no group is read: never a guess.
    ///
    /// Through `redeclaring` across a face (core §8.5), each is declared
    /// again after two of the key's horizons of silence. The horizon is
    /// this consumer's word on it: the shortest among the collections of
    /// the class in the one revision it holds
    /// ([`zenkey_model::link::redeclare_owner_heartbeat_horizon`]). The
    /// key's own is the shortest among every interface its groups cover,
    /// which this consumer cannot see, and which is never longer: so its
    /// re-declaration is never early, and may come later than two of the
    /// key's own horizons.
    ///
    /// With a `gate` (a follower's, `redundancy.v2` §2.10), each owner
    /// heartbeat admitted is handed to it before anything else reads it,
    /// and is read, in its turn, when the gate says, if ever.
    async fn owner_heartbeat_subscribers<F>(
        &self,
        f: &Arc<Followed>,
        seen: &Arc<Seen>,
        on_confirm: &Arc<F>,
        redeclaring: Option<&crate::redeclare::Redeclaring>,
        slots: &mut Vec<crate::redeclare::SlotId>,
        gate: Option<&Arc<dyn BeatGate>>,
    ) -> Result<Vec<Subscriber<()>>>
    where
        F: Fn(HeartbeatRead) + Send + Sync + 'static,
    {
        if self.catalogs.is_empty() {
            return Ok(Vec::new());
        }
        let class = f.class();
        let horizon = f.owner_heartbeat_horizon(&self.contract);
        let late_check = self.late_check();
        let rt = tokio::runtime::Handle::try_current().ok();
        // Core §8.5, §8.6: where presence is unavailable no descriptor
        // crosses, and the last catalog held is the deployment's word.
        let word = (self.presence == Presence::Unavailable)
            .then(|| self.catalogs.last().map(zenkey_model::catalog::Catalog::id));
        let reader = Arc::new(OwnerReader {
            f: Arc::clone(f),
            seen: Arc::clone(seen),
            on_read: Arc::clone(on_confirm),
            held: Arc::clone(&self.catalogs),
            session: self.session.clone(),
            reread_timeout: self.reread_timeout,
            catalog_timeout: self.catalog_timeout,
            rt: rt.clone(),
        });
        // The owner heartbeats that wait for their owner's descriptor, read
        // by one task, so they are applied in the order they arrived.
        let waiting = rt.as_ref().map(|rt| {
            let (tx, rx) = flume::unbounded::<OwnerBeat>();
            rt.spawn(Arc::clone(&reader).wait(rx));
            tx
        });
        let mut out = Vec::new();
        for p in &self.providers {
            let (sys, svc) = p.chunks();
            let ke = OwnedKeyExpr::try_from(zenkey_model::heartbeat::owner_key(sys, svc, class))
                .map_err(zenoh)?;
            let (reader, waiting, providers) =
                (Arc::clone(&reader), waiting.clone(), self.providers.clone());
            let gate = gate.cloned();
            let late_check = late_check.clone();
            let on_sample: crate::redeclare::Callback = Arc::new(move |sample: Sample| {
                let heard = reader.seen.now();
                let arrival = heard.instant();
                let unread = || {
                    reader
                        .seen
                        .heartbeats_unread
                        .fetch_add(1, Ordering::Relaxed)
                };
                // Core §7.5: the key says which layout a put carries.
                let key = sample.key_expr().as_str().to_owned();
                let Some((addr, on)) = zenkey_model::heartbeat::owner_class(&key) else {
                    unread();
                    return;
                };
                if on != class || !providers.iter().any(|p| p.matches(&addr)) {
                    unread();
                    return;
                }
                // Core §7.5: another form on an owner heartbeat's key is
                // refused `form`, before its tag or its body is read, and
                // before its owner's catalog is asked for.
                let (sample, stamp, tag) = match crate::inband::admit_heartbeat(
                    crate::inband::read(sample),
                ) {
                    Ok(heartbeat) => heartbeat,
                    Err(why) => {
                        tracing::debug!(provider = %addr, class = %class, refused = why.token(), "a sample on an owner heartbeat's key is no owner heartbeat");
                        unread();
                        return;
                    }
                };
                let fenced = crate::follow::beat_sample(&sample, stamp);
                let mut beat = OwnerBeat {
                    addr,
                    class,
                    key,
                    stamp,
                    tag,
                    body: sample.payload().to_bytes().into_owned(),
                    arrival: heard,
                    across: late_check.as_ref().map(LateCheck::across),
                    decided: None,
                };
                let (reader, waiting) = (Arc::clone(&reader), waiting.clone());
                let (gate_addr, gate_key) = (beat.addr.clone(), beat.key.clone());
                let read = move || {
                    let mut named = reader.seen.named.lock().expect("not poisoned");
                    let known = word.or_else(|| named.of(&beat.addr, stamp.run, arrival));
                    match (known, named.pending, &waiting) {
                        // Its owner's catalog is known and none waits: read
                        // here, under the lock that keeps the order.
                        (Some(through), 0, _) => reader.apply(&beat, through),
                        // Others wait: it waits its turn behind them, so no
                        // put on its key is read ahead of one held
                        // (`freshness.v2` §2.5). Past the bound it waits
                        // for no read of its own: it is read through the
                        // catalog known now, or with none, and counted.
                        (_, n, Some(_)) if n >= OWNER_HELD => {
                            reader.seen.owner_dropped.fetch_add(1, Ordering::Relaxed);
                        }
                        (known, n, Some(tx)) => {
                            beat.decided = match known {
                                None if n >= OWNER_QUEUE => {
                                    reader.seen.owner_unqueued.fetch_add(1, Ordering::Relaxed);
                                    Some(None)
                                }
                                known => known,
                            };
                            named.pending += 1;
                            if tx.send(beat).is_err() {
                                named.pending -= 1;
                            }
                        }
                        // No runtime reads a descriptor: no catalog is named,
                        // and no group is read (core §8.6, never a guess).
                        (through, _, None) => reader.apply(&beat, through.flatten()),
                    }
                    drop(named);
                    reader.deliver();
                };
                match &gate {
                    Some(g) => g.beat(gate_addr, gate_key, fenced, Box::new(read)),
                    None => read(),
                }
            });
            match redeclaring {
                Some(rd) => slots.push(rd.declare(ke, horizon, on_sample).await?),
                None => out.push(
                    self.session
                        .declare_subscriber(ke)
                        .callback(move |sample: Sample| on_sample(sample))
                        .await
                        .map_err(zenoh)?,
                ),
            }
        }
        Ok(out)
    }

    /// Replays an event's occurrences within `retention` (§2.6): a GET on
    /// every bound provider's selector, bounded by `_time`, then filtered by
    /// each occurrence's time on this side, because a storage backend may
    /// ignore `_time` (spike S5: the memory backend does).
    ///
    /// - **Its time** (core §2.6; #980's C2b, C2c) is its event's (§7.5's
    ///   form 4), counted from this consumer's deployment epoch. An unknown
    ///   time is never judged within the retention or beyond it: the
    ///   storage's `_time` bound alone admitted it.
    /// - **A sample that carries no event** (core §2.6), a mutation, a
    ///   heartbeat, a payload with no envelope or a `reply_del`, is never
    ///   replayed, nor one whose envelope or record is refused: each is
    ///   handed to [`Consumer::with_refused`]'s callback, counted as
    ///   [`crate::inband::admit_event`] counts it.
    /// - **The order**: the occurrences with a time by their times, then
    ///   each of one time by its run's value and its seq; those with none
    ///   after them, by run value, then the seq. So one run's occurrences
    ///   keep their seq's order wherever a time does not decide, and two
    ///   runs at one time a fixed order, which says nothing of which ran
    ///   first: two replays of one storage deliver alike.
    pub async fn replay(
        &self,
        resource: &str,
        retention: Duration,
        timeout: Duration,
    ) -> Result<Vec<Delivery>> {
        let r = self.resource(resource)?.clone();
        if r.kind != Kind::Event {
            return Err(Error::Contract(format!("{resource:?} is not an event")));
        }
        let name = format!("{}/{}", r.token, r.template);
        let layout = self.packed_layout(&r)?;
        let since = std::time::SystemTime::now() - retention;
        // An event has no lifespan (timing.v1 §2.3): one premise for every
        // delivery.
        let premise =
            timing::Plan::new(&r, &self.contract.iface, &[], &self.params, self.epsilon).premise();
        let mut out: Vec<(
            Option<std::time::SystemTime>,
            Option<zenkey_model::wire::Stamp>,
            Delivery,
        )> = Vec::new();
        let timeout = self.reply_wait(timeout);
        // Every provider's storages are asked at once, as a state's owners
        // are (#1266).
        let mut gets = Vec::new();
        for ke in self.selectors(resource)? {
            let rx = self
                .session
                .get(format!("{ke}?_time=[now(-{}s)..]", retention.as_secs()))
                .target(zenoh::query::QueryTarget::All)
                .consolidation(zenoh::query::ConsolidationMode::None)
                .timeout(timeout)
                .with(flume::unbounded::<zenoh::query::Reply>())
                .await
                .map_err(zenoh)?;
            gets.push(Waited::new(rx, timeout));
        }
        for mut rx in gets {
            while let Some(reply) = rx.next().await {
                let Ok(sample) = reply.into_result() else {
                    continue;
                };
                let key = sample.key_expr().as_str();
                if key.contains('*') {
                    continue;
                }
                let Ok(ZkKey::Data {
                    addr,
                    resource: mut chunks,
                    ..
                }) = parse(key)
                else {
                    continue;
                };
                // The occurrence chunk, which the grammar checked; the
                // event's time, `None` where it is unknown.
                if chunks.pop().is_none() {
                    continue;
                }
                let at = crate::inband::event_time(&sample)
                    .and_then(|t| t.unix_ms(self.epoch))
                    .and_then(|ms| u64::try_from(ms).ok())
                    .map(|ms| std::time::UNIX_EPOCH + Duration::from_millis(ms));
                if at.is_some_and(|at| at < since)
                    || !self.providers.iter().any(|p| p.matches(&addr))
                {
                    continue;
                }
                let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
                if let Some(values) = r.template.matches(&refs) {
                    let occurred = crate::inband::event_time(&sample);
                    // Core §2.6: a sample that carries no event, a
                    // mutation, a heartbeat, a sample with no envelope or a
                    // `reply_del`, is never replayed.
                    let read = crate::inband::read(sample);
                    if let Err(why) =
                        crate::inband::admit_event(&read, layout.as_deref(), occurred.is_none())
                    {
                        tracing::warn!(key = %read.sample().key_expr(), reason = %why.reason(), "an undecodable occurrence is not replayed");
                        if let Some(f) = &self.refused {
                            f(Refused {
                                provider: addr,
                                resource: name.clone(),
                                values,
                                read,
                                why,
                                arrival: Instant::now(),
                            });
                        }
                        continue;
                    }
                    let (inband, tag) = (read.stamp(), read.tag());
                    let sample = read.into_sample();
                    let stamp = sample.timestamp().copied();
                    out.push((
                        at,
                        inband,
                        Delivery {
                            provider: addr,
                            resource: name.clone(),
                            values,
                            sample,
                            arrival: Instant::now(),
                            stamp,
                            inband,
                            tag,
                            lifespan: premise,
                            frame: None,
                            occurred,
                            late: false,
                            unconfirmed: false,
                        },
                    ));
                }
            }
        }
        Ok(replay_order(out))
    }

    /// GETs current state from its owners (S4): every bound provider's keys
    /// for `resource`, one member when `values` binds its parameters (R2's
    /// bindings apply either way), with target `All` and consolidation
    /// `None` set explicitly, its replies merged per key. Silence is
    /// [`StateGet::Silent`], never a verdict (S6, O5); a complete snapshot
    /// of no entry is the owner's word, [`StateGet::Answered`] with none.
    pub async fn get(
        &self,
        resource: &str,
        values: Option<&Bindings>,
        timeout: Duration,
    ) -> Result<StateGet> {
        self.get_answer(resource, values, timeout)
            .await
            .map(StateGet::from)
    }

    /// The selectors of S4's GET on `resource` (core §4.2; #977's E3): one
    /// per bound provider, `values` and R2's bindings applied. Where they
    /// bind none of its template's parameters, the collection read, its
    /// snapshot key followed by `/**`, so that the owner answers with its
    /// collection's snapshot; otherwise [`Consumer::selectors`]' member
    /// read, or the one member `values` names.
    pub fn get_selectors(
        &self,
        resource: &str,
        values: Option<&Bindings>,
    ) -> Result<Vec<OwnedKeyExpr>> {
        let r = self.resource(resource)?.clone();
        let Some(v) = values else {
            return self
                .selectors(resource)?
                .into_iter()
                .map(
                    |ke| match crate::answer::collection_read(ke.as_str(), &r.template) {
                        Some(whole) => OwnedKeyExpr::try_from(whole).map_err(zenoh),
                        None => Ok(ke),
                    },
                )
                .collect();
        };
        let mut merged: Bindings = self
            .params
            .iter()
            .map(|(k, v)| (k.clone(), vec![v.clone()]))
            .collect();
        merged.extend(v.clone());
        let chunks = r
            .template
            .build(&merged)
            .map_err(|e| Error::Contract(format!("{resource:?}: {e}")))?;
        self.providers
            .iter()
            .map(|p| {
                let (sys, svc) = p.chunks();
                let ke = format!(
                    "zk2/{sys}/{svc}/{}/{}/{}",
                    self.contract.iface,
                    r.token,
                    chunks.join("/")
                );
                OwnedKeyExpr::try_from(ke).map_err(zenoh)
            })
            .collect()
    }

    /// [`Consumer::get`], with whether every GET ran to its final reply
    /// ([`StateAnswer::complete`]): a reader that counts members needs to
    /// know (§2.7, 0.24). An error reply, the timeout's included, is kept
    /// out of the answer and makes it incomplete.
    ///
    /// **Snapshots** (core §4.2, §7.5; #977's E3): the owner answers a
    /// collection read with its collection's snapshot, in pages, and a
    /// member read with each member's. Each entry is the per-key reply it
    /// stands for, a live entry a value and a tombstone a deletion, each
    /// with its stamp, merged per key with every other reply by §4.3's
    /// consumer rule, and a live entry's confirmation is kept
    /// ([`StateAnswer::confirmations`]). Each page of the resource's
    /// collection is held toward its snapshot ([`StateAnswer::snapshots`]);
    /// an entry or a per-key reply on a key that is no member of the
    /// resource is not this resource's. A complete snapshot applies the
    /// omission rule over what the answer holds then
    /// ([`StateAnswer::omitted`]), once the owner's descriptor names this
    /// consumer's revision (`answer::runs_revision`, F-497). A snapshot held
    /// incomplete drops nothing and makes the answer incomplete; the
    /// entries it brought stand.
    pub async fn get_answer(
        &self,
        resource: &str,
        values: Option<&Bindings>,
        timeout: Duration,
    ) -> Result<StateAnswer> {
        self.read_state(resource, values, &BTreeMap::new(), None, timeout)
            .await
            .map(|c| c.answer)
    }

    /// [`Consumer::get_answer`] of every member, its replies handed to
    /// `gate` per GET, once each GET ended, and only those it admits merged
    /// (`redundancy.v2` §2.10: a follower's seed merges its incumbent's
    /// snapshots alone, [`crate::follow`]).
    pub(crate) async fn get_gated(
        &self,
        resource: &str,
        gate: &dyn ReplyGate,
        timeout: Duration,
    ) -> Result<StateAnswer> {
        self.read_state(resource, None, &BTreeMap::new(), Some(gate), timeout)
            .await
            .map(|c| c.answer)
    }

    /// A conditional read (core 0.110 §4.2, "A conditional read"; #986's
    /// J1): [`Consumer::get_answer`], where each GET on one concrete key
    /// that `held` names carries that key's held stamp (§7.5) as its
    /// payload, under `zenoh/bytes`. An owner whose member is unchanged
    /// answers with the held stamp alone, 6 or 8 bytes, in place of the
    /// member's snapshot.
    ///
    /// `held` maps a member's key, as this consumer's session hears it, to
    /// the in-band stamp of the mutation the caller holds for it: a
    /// previous answer's [`StateAnswer::inband`] is that map, and so is a
    /// subscription's `Delivery::inband` by key. **Never any other
    /// stamp** (§4.2's MUST NOT): not a snapshot's asof, not another key's,
    /// nothing for a value with no envelope
    /// (`zenkey_model::seed::held_stamp`). A key `held` does not name, and
    /// a selector with a wildcard, are read with no payload, so a
    /// collection read is never conditional.
    ///
    /// What comes back ([`ConditionalAnswer`]):
    ///
    /// - **A held stamp that answers the GET** (the one it carried, on its
    ///   one concrete key) puts the key in
    ///   [`ConditionalAnswer::unchanged`]. It merges nothing: the caller
    ///   keeps what it holds, and `answer.current` holds no value for the
    ///   key unless another reply of this GET brought one, which stands.
    /// - **A snapshot in answer** is accepted and merged as any member
    ///   read's: the owner sends one when the member changed, and an owner
    ///   built before core 0.110 sends one always.
    /// - **Any other held stamp** establishes nothing: counted in
    ///   `answer.undecodable`, refused as `held`
    ///   ([`zenkey_model::wire::Refusal::Held`]). [`Consumer::get_answer`]
    ///   counts every held stamp so, since its GETs carry none.
    /// - **The omission rule** reads the mutation each GET named as held by
    ///   the caller: heard before the GET, and heard again once its
    ///   unchanged answer arrives. A complete snapshot that lists no entry
    ///   for it drops it as it drops any member, in `answer.omitted`; an
    ///   unchanged answer that arrives after that finds nothing held, and
    ///   the key is in [`ConditionalAnswer::read_again`].
    ///
    /// A held stamp carries no time and no confirmation: a reader that ages
    /// a member from its GET (`freshness.v2` §2.6) asks with
    /// [`Consumer::get_answer`].
    pub async fn get_conditional(
        &self,
        resource: &str,
        values: Option<&Bindings>,
        held: &BTreeMap<String, zenkey_model::wire::Stamp>,
        timeout: Duration,
    ) -> Result<ConditionalAnswer> {
        self.read_state(resource, values, held, None, timeout).await
    }

    /// [`Consumer::get_answer`] and [`Consumer::get_conditional`]: S4's
    /// GETs, each carrying the held stamp `held` names for its one concrete
    /// key, and their replies merged; with a `gate`, each GET's replies
    /// handed to it once the GET ended, and those it admits merged.
    async fn read_state(
        &self,
        resource: &str,
        values: Option<&Bindings>,
        held: &BTreeMap<String, zenkey_model::wire::Stamp>,
        gate: Option<&dyn ReplyGate>,
        timeout: Duration,
    ) -> Result<ConditionalAnswer> {
        use zenkey_model::collection::{self, Heard, Page};
        use zenkey_model::seed::{self, Asked, HeldRead, Unchanged};
        let r = self.resource(resource)?.clone();
        if !matches!(r.token, KindToken::State | KindToken::ExplicitState) {
            return Err(Error::Contract(format!("{resource:?} is not state")));
        }
        let selectors = self.get_selectors(resource, values)?;
        let layout = self.packed_layout(&r)?;
        let mut out: Vec<Option<Current>> = Vec::new();
        let mut at: BTreeMap<String, usize> = BTreeMap::new();
        let mut inband = BTreeMap::new();
        let mut tags = BTreeMap::new();
        let mut undecodable = BTreeMap::new();
        let mut confirmations = BTreeMap::new();
        let mut snapshots: Vec<Heard> = Vec::new();
        let mut pages: Vec<Vec<Page>> = Vec::new();
        let mut omitted: Vec<Vec<String>> = Vec::new();
        let mut complete = true;
        let timeout = self.reply_wait(timeout);
        // The owner's revision under each run a `reply_del` named.
        let mut owners = BTreeMap::new();
        // The resource's own collection, as this consumer's revision reads
        // a page's index: what its snapshots are held toward.
        let ours = |key: &str, page: &Page| {
            collection::collection_at(&self.contract, key, page.coll)
                .is_some_and(|c| c.token == r.token && c.template == r.template)
        };
        // A conditional read's books (core 0.110 §4.2): the mutation each
        // GET named, which the caller holds from before it; the keys whose
        // owner answered unchanged; those among them whose mutation counts
        // as heard again; and those the answer found nothing held for.
        let mut named: BTreeMap<String, zenkey_model::wire::Stamp> = BTreeMap::new();
        let mut unchanged = std::collections::BTreeSet::new();
        let mut heard_again = std::collections::BTreeSet::new();
        let mut read_again = std::collections::BTreeSet::new();
        // Every provider is asked at once, so one that does not answer holds
        // no other back: the whole read lasts one timeout, not one for each
        // (#1266). Their replies are merged one provider after another, in
        // the bindings' order, as they were when each was asked in turn.
        let mut gets = Vec::with_capacity(selectors.len());
        for ke in selectors {
            // One concrete key alone carries a held stamp: a collection has
            // no single stamp.
            let carried = held
                .get(ke.as_str())
                .copied()
                .filter(|_| seed::is_concrete(ke.as_str()));
            let asked_key = ke.as_str().to_owned();
            let mut get = self
                .session
                .get(ke)
                .target(zenoh::query::QueryTarget::All)
                .consolidation(zenoh::query::ConsolidationMode::None)
                .timeout(timeout);
            if let Some(stamp) = carried {
                named.insert(asked_key.clone(), stamp);
                get = get
                    .payload(zenkey_model::wire::HeldStamp::new(stamp).write())
                    .encoding(zenoh::bytes::Encoding::ZENOH_BYTES);
            }
            let rx = get
                .with(flume::unbounded::<zenoh::query::Reply>())
                .await
                .map_err(zenoh)?;
            gets.push((asked_key, carried, Waited::new(rx, timeout)));
        }
        for (asked_key, carried, mut rx) in gets {
            let asked = Asked {
                key: &asked_key,
                held: carried,
            };
            let mut replies = match gate {
                None => Replies::Stream(rx),
                Some(g) => {
                    let mut all = Vec::new();
                    while let Some(reply) = rx.next().await {
                        match reply.into_result() {
                            Ok(sample) => all.push(sample),
                            Err(_) => complete = false,
                        }
                    }
                    complete &= !rx.cut();
                    Replies::Held(g.admit(all).await.into_iter())
                }
            };
            while let Some(sample) = replies.next(&mut complete).await {
                let key = sample.key_expr().as_str().to_owned();
                if key.contains('*') {
                    continue;
                }
                // A held stamp (core §7.5): the owner's answer only as a
                // reply to the GET that carried the same one, on its one
                // concrete key. Any other establishes nothing, `held`.
                // Either way it merges nothing.
                if let Some(h) = crate::inband::held(&sample) {
                    if asked.read(true, &key, h.stamp) == HeldRead::Refused {
                        undecodable.insert(
                            key,
                            crate::inband::Undecodable::Envelope(
                                zenkey_model::wire::Refusal::Held(h.stamp),
                            ),
                        );
                        continue;
                    }
                    // What the reader holds for the member by now: a value
                    // another reply of this GET brought, else the mutation
                    // it named, unless a snapshot's omission dropped it.
                    let now = match at.get(&key).and_then(|&i| out[i].as_ref()) {
                        Some(c) => match StateAnswer::mark_in(&inband, c) {
                            Some(seed::Mark::InBand(s)) => seed::Held::InBand(s),
                            Some(seed::Mark::Zenoh(z)) => seed::Held::Stamped(z),
                            None => seed::Held::Unstamped,
                        },
                        None => named
                            .get(&key)
                            .map_or(seed::Held::Nothing, |s| seed::Held::InBand(*s)),
                    };
                    match seed::unchanged(now, h.stamp) {
                        Unchanged::HeardAgain => {
                            heard_again.insert(key.clone());
                        }
                        Unchanged::Stands => {}
                        Unchanged::ReadAgain => {
                            read_again.insert(key.clone());
                        }
                    }
                    unchanged.insert(key);
                    continue;
                }
                // A snapshot's page: each entry read as the per-key reply
                // it stands for, and the page held toward its snapshot.
                let mut completed = None;
                let mut entries = BTreeMap::new();
                let from_page = crate::inband::is_snapshot(&sample);
                let reads = match crate::inband::read(sample) {
                    crate::inband::Read::Snapshot { sample, page } => match page {
                        // A page whose body is refused lost its entries: the
                        // answer may miss a member (review-bot on #1078).
                        Err(why) => {
                            complete = false;
                            undecodable
                                .insert(key, crate::inband::Undecodable::Snapshot(Some(why)));
                            continue;
                        }
                        Ok(page) => {
                            if ours(&key, &page) {
                                let (i, done) = collection::hear(&mut snapshots, &key, &page);
                                if i == pages.len() {
                                    pages.push(Vec::new());
                                    omitted.push(Vec::new());
                                }
                                if !pages[i].iter().any(|p| p.index == page.index) {
                                    pages[i].push((*page).clone());
                                }
                                completed = done.then_some(i);
                            }
                            for m in page.members(&key) {
                                entries.insert(
                                    m.key,
                                    crate::state::Confirmed {
                                        confirmation: m.confirmation,
                                        time: page.time,
                                    },
                                );
                            }
                            // freshness.v2 §2.6: an entry's confirmation
                            // is its stamp, a GET reader ages it from it.
                            crate::inband::replies_confirmed(&sample, &page, self.epoch)
                                .into_iter()
                                .map(crate::inband::read)
                                .collect()
                        }
                    },
                    read => vec![read],
                };
                for read in reads {
                    let key = read.sample().key_expr().as_str().to_owned();
                    // A collection read reaches the snapshot key's other
                    // collections too: only this resource's members count.
                    if !collection::is_member(&r, &key) {
                        continue;
                    }
                    if let Err(why) = crate::inband::admit(&read, layout.as_deref()) {
                        undecodable.insert(key, why);
                        continue;
                    }
                    // A `reply_del` where the owner answers by snapshot is
                    // no owner's answer (core §4.2): counted undecodable,
                    // never merged as a deletion. Which resources are per
                    // key is read from the owner's revision under the
                    // deletion's run, never from this consumer's alone
                    // (0.102): an owner on an earlier revision answers its
                    // member per key. A snapshot's tombstone is no
                    // `reply_del` here.
                    if !from_page
                        && read.sample().kind() == zenoh::sample::SampleKind::Delete
                        && let Some(stamp) = read.stamp()
                        && crate::answer::stray_reply_del(
                            &self.session,
                            &key,
                            stamp.run,
                            &self.contract,
                            &self.held(),
                            timeout,
                            &mut owners,
                        )
                        .await
                    {
                        undecodable.insert(
                            key,
                            crate::inband::Undecodable::Envelope(collection::STRAY_REPLY_DEL),
                        );
                        continue;
                    }
                    // One value per key: a key answered twice (a page
                    // heard twice, two instances) keeps what §4.3's
                    // consumer rule accepts.
                    let mark = read.mark();
                    if let Some(held) = at.get(&key).and_then(|&i| out[i].as_ref()) {
                        let held = StateAnswer::mark_in(&inband, held);
                        let newer = match (held, mark) {
                            (_, None) => held.is_none(),
                            (held, Some(m)) => zenkey_model::seed::consumer_accepts(held, m),
                        };
                        if !newer {
                            continue;
                        }
                    }
                    match read.stamp() {
                        Some(stamp) => inband.insert(key.clone(), stamp),
                        None => inband.remove(&key),
                    };
                    match read.tag() {
                        Some(tag) => tags.insert(key.clone(), tag),
                        None => tags.remove(&key),
                    };
                    let sample = read.into_sample();
                    let current = match sample.kind() {
                        zenoh::sample::SampleKind::Delete => {
                            confirmations.remove(&key);
                            Current::Deleted {
                                key: key.clone(),
                                timestamp: sample.timestamp().copied(),
                            }
                        }
                        zenoh::sample::SampleKind::Put => {
                            match entries.get(&key) {
                                Some(c) => confirmations.insert(key.clone(), *c),
                                None => confirmations.remove(&key),
                            };
                            Current::Value {
                                key: key.clone(),
                                sample: Box::new(sample),
                            }
                        }
                    };
                    match at.get(&key) {
                        Some(&i) => out[i] = Some(current),
                        None => {
                            at.insert(key, out.len());
                            out.push(Some(current));
                        }
                    }
                }
                // The omission rule over a snapshot this page completed:
                // every reply of this GET came after it was asked, so only a
                // value of the snapshot's run at or below its asof drops.
                let Some(i) = completed else { continue };
                // And over the mutation a conditional read named, which
                // its caller holds from before the GET: heard after it only
                // once its unchanged answer came (core 0.110 §4.2).
                let held: Vec<(String, Option<zenkey_model::seed::Mark>, bool)> = at
                    .iter()
                    .filter_map(|(k, &j)| {
                        let c = out[j].as_ref()?;
                        Some((k.clone(), StateAnswer::mark_in(&inband, c), true))
                    })
                    .chain(
                        named
                            .iter()
                            .filter(|(k, _)| !at.contains_key(*k))
                            .map(|(k, s)| {
                                let mark = Some(seed::Mark::InBand(*s));
                                (k.clone(), mark, heard_again.contains(k))
                            }),
                    )
                    .collect();
                let drop: Vec<String> = collection::omit(
                    &self.contract,
                    &snapshots[i].key,
                    &pages[i],
                    held.iter()
                        .map(|(k, m, heard_after)| zenkey_model::seed::HeldMember {
                            key: k,
                            mark: *m,
                            heard_after: *heard_after,
                        }),
                )
                .into_iter()
                .map(str::to_owned)
                .collect();
                if drop.is_empty()
                    || !crate::answer::runs_revision(
                        &self.session,
                        &snapshots[i].key,
                        snapshots[i].run,
                        &self.contract,
                        &self.held(),
                        timeout,
                    )
                    .await
                {
                    continue;
                }
                for k in &drop {
                    if let Some(j) = at.remove(k) {
                        out[j] = None;
                    }
                    inband.remove(k);
                    tags.remove(k);
                    confirmations.remove(k);
                    named.remove(k);
                }
                omitted[i].extend(drop);
            }
        }
        // A snapshot held incomplete may lack members: a page lost, or a
        // GET that reached its timeout.
        let complete = complete && snapshots.iter().all(Heard::complete);
        Ok(ConditionalAnswer {
            answer: StateAnswer {
                current: out.into_iter().flatten().collect(),
                complete,
                inband,
                tags,
                undecodable,
                snapshots,
                confirmations,
                omitted,
            },
            unchanged,
            read_again,
        })
    }

    /// The frame layout of `r`, when it is a frame resource (core §7.7):
    /// what reads each frame ([`crate::inband::admit_frame`]). A frame
    /// resource whose layout does not read is refused, [`Error::Contract`].
    fn frame_layout(&self, r: &Resource) -> Result<Option<Arc<zenkey_model::frame::Layout>>> {
        zenkey_model::frame::Layout::of_resource(&self.contract, r)
            .map(|l| l.map(Arc::new))
            .map_err(|e| Error::Contract(format!("{}/{}: {e}", r.token, r.template)))
    }

    /// The layout of `r`'s type, when it is packed (core §7.6): what admits
    /// each record read ([`crate::inband::admit`]). A packed type whose
    /// layout does not read is refused, [`Error::Contract`].
    fn packed_layout(&self, r: &Resource) -> Result<Option<Arc<Layout>>> {
        let Body::Data(d) = &r.body else {
            return Ok(None);
        };
        self.contract
            .packed_layout(&d.type_)
            .map(|l| l.map(Arc::new))
            .map_err(|e| Error::Contract(format!("{}/{}: {e}", r.token, r.template)))
    }

    /// The bound providers serving this interface now (§8.1): each holding
    /// its token, or, for an interface in its tokenless set (U22), an
    /// instance token whose descriptor lists it `"token": false` (#1015).
    /// Sorted. Whether the reads were complete is
    /// [`Consumer::presence`]'s to say.
    pub async fn present(&self, timeout: Duration) -> Result<Vec<Addr>> {
        Ok(self.presence(timeout).await?.providers)
    }

    /// [`Consumer::present`], with whether the reads were complete (§8.1):
    /// a provider missing from a possibly incomplete read is not absent
    /// (observer §3.6). Each GET waits `timeout`, at least the face's reply
    /// timeout across a face ([`Consumer::across`]).
    pub async fn presence(&self, timeout: Duration) -> Result<crate::Present> {
        crate::presence::serving(
            &self.session,
            &self.providers,
            &self.contract.iface,
            &self.held(),
            self.reply_wait(timeout),
            None,
        )
        .await
    }

    /// Waits until a bound provider serves this interface, or `timeout`
    /// passes (R5). Returns the first one a read shows, in address order.
    ///
    /// It reads presence again and again ([`Consumer::presence`]), each
    /// read's GETs waiting 1 s, or the face's reply timeout across a face
    /// where it is longer ([`Consumer::across`]), the next read starting
    /// once the last ended, after a pause backing off from 20 ms to 250 ms.
    /// Across a face a read that asks a first-hop device for its descriptor
    /// so waits for the reply, where a 1 s wait would time out and ask
    /// again about every second (#1264). It declares no liveliness
    /// subscriber: a session that reads presence holds none (core §8.1,
    /// 0.37; #830), and this consumer's session goes on reading it
    /// ([`Consumer::present`], [`Consumer::liveness`]). A tokenless provider is found by its
    /// instance token and descriptor (#1015). A read possibly incomplete
    /// that shows no provider, and a read through a session cut off from
    /// every other zenoh node, which is not made, leave the wait going on.
    /// No read waits past `timeout`, so a round it cuts short still returns
    /// a provider its earlier reads found.
    pub async fn wait_for_provider(&self, timeout: Duration) -> Result<Option<Addr>> {
        let deadline = tokio::time::Instant::now() + timeout;
        let mut pause = Duration::from_millis(20);
        loop {
            let left = deadline.saturating_duration_since(tokio::time::Instant::now());
            if left.is_zero() {
                return Ok(None);
            }
            // Each read waits 1 s, or the face's reply timeout across a
            // face where it is longer, and none past the deadline, so a
            // round the deadline cuts short still returns what it found.
            let held = self.held();
            let read = crate::presence::serving(
                &self.session,
                &self.providers,
                &self.contract.iface,
                &held,
                self.reply_wait(Duration::from_secs(1)),
                Some(deadline),
            );
            match read.await {
                Ok(found) => {
                    if let Some(first) = found.providers.into_iter().next() {
                        return Ok(Some(first));
                    }
                }
                Err(Error::CutOff { .. }) => {}
                Err(e) => return Err(e),
            }
            let left = deadline.saturating_duration_since(tokio::time::Instant::now());
            tokio::time::sleep(pause.min(left)).await;
            pause = (pause * 2).min(Duration::from_millis(250));
        }
    }

    /// The horizon `resource` declares (`freshness.v1` §2.1–§2.3), as the
    /// contract this consumer was compiled against states it.
    pub fn horizon(&self, resource: &str) -> Result<Horizon> {
        Ok(zenkey_model::freshness::horizon_of(
            self.resource(resource)?,
        ))
    }

    /// Whether one member of `resource` is fresh (`freshness.v1` §5), from
    /// the observations made of it: [`Subscription::freshness`], and
    /// [`crate::state::Current::freshness`] for a GET. Combined as §2.7
    /// says.
    pub fn freshness(&self, resource: &str, observations: &[Observation]) -> Result<Judged> {
        Ok(zenkey_model::freshness::judge_all(
            &self.horizon(resource)?,
            observations,
        ))
    }

    /// A provider's liveness (R7): from its presence when presence is
    /// observable, from the freshness of `sub`'s deliveries when not.
    /// `window` is the horizon of what crosses (`freshness.v1` §2.9).
    ///
    /// The time since the provider's last delivery is counted as
    /// [`Subscription::freshness`] counts an age (`freshness.v1` §2.5, "A
    /// suspend"; #1305): the time the host was suspended is in it, where the
    /// host has a clock that tells it. A provider last heard longer ago than
    /// `window`, the sleep counted, is [`Liveness::Unobservable`] until it is
    /// heard again.
    ///
    /// Presence is read at `provider`'s own address, as
    /// [`Consumer::presence`] reads a binding: its interface token, else,
    /// tokenless, its instance tokens and descriptors (#1015). It is
    /// [`Liveness::Absent`] only when that read is complete (§8.1, observer
    /// §3.6); a possibly incomplete read that does not show it is
    /// [`Liveness::Unobservable`]. A read through a session cut off is not
    /// made: [`Error::CutOff`]. Each GET waits `timeout`, at least the
    /// face's reply timeout across a face ([`Consumer::across`]).
    pub async fn liveness(
        &self,
        sub: &Subscription,
        provider: &Addr,
        window: Duration,
        timeout: Duration,
    ) -> Result<Liveness> {
        Ok(match self.presence {
            Presence::Observable => {
                let read = crate::presence::serving(
                    &self.session,
                    &[Provider::exact(provider)],
                    &self.contract.iface,
                    &self.held(),
                    self.reply_wait(timeout),
                    None,
                )
                .await?;
                if read.providers.contains(provider) {
                    Liveness::Present
                } else if read.complete {
                    Liveness::Absent
                } else {
                    Liveness::Unobservable
                }
            }
            Presence::Unavailable => match sub.last_delivery(provider) {
                Some(last) if sub.seen.now().since(last) <= window => Liveness::Fresh,
                _ => Liveness::Unobservable,
            },
        })
    }
}

impl Subscription {
    /// What was done for its subscribers across a face after silence (core
    /// §8.5, [`Consumer::across`]).
    fn redeclare_counts(&self) -> crate::redeclare::Counts {
        self.redeclaring
            .as_ref()
            .map(|(rd, slots)| rd.counts(slots))
            .unwrap_or_default()
    }

    /// How many times one of its subscribers was declared again after two
    /// horizons of silence across a face (core §8.5, [`Consumer::across`]).
    #[must_use]
    pub fn redeclared(&self) -> u64 {
        self.redeclare_counts().redeclared
    }

    /// How many repair subscriptions it declared for its subscribers,
    /// the first of a silence beside its declaration again, each later
    /// one after two more horizons of it (core §8.5, #1185, #1189).
    #[must_use]
    pub fn repaired(&self) -> u64 {
        self.redeclare_counts().repaired
    }

    /// How many times declaring one of its subscribers again, or a repair,
    /// failed, each retried and warned of once a horizon (#1047).
    #[must_use]
    pub fn redeclare_failed(&self) -> u64 {
        self.redeclare_counts().failed
    }

    /// Samples discarded as expired (`timing.v1` §2.6): older than their
    /// lifespan on a stated ε, never delivered, and no arrival.
    #[must_use]
    pub fn expired(&self) -> u64 {
        self.timing
            .as_ref()
            .map_or(0, |t| t.expired.load(Ordering::Relaxed))
    }

    /// The owner of `provider` as this subscription's presence follower last
    /// observed it (`timing.v1` §0): unseen without a watch session.
    #[must_use]
    pub fn owner_state(&self, provider: &Addr) -> OwnerState {
        self.timing.as_ref().map_or(OwnerState::Unseen, |t| {
            timing::lock(&t.engine).owner_state(provider)
        })
    }

    /// Where the member `key` of `provider` stands against its deadline
    /// (`timing.v1` §2.5), if it is held.
    #[must_use]
    pub fn deadline_state(&self, provider: &Addr, key: &str) -> Option<MemberState> {
        timing::lock(&self.timing.as_ref()?.engine).member_state(provider, key)
    }

    /// The `meta.zid`s this subscription holds of `provider`'s instances,
    /// read from their descriptors (`timing.v1` §2.6): empty for a
    /// subscription that judges no lifespan.
    #[must_use]
    pub fn owner_zids(&self, provider: &Addr) -> Vec<u128> {
        self.timing.as_ref().map_or_else(Vec::new, |t| {
            timing::lock(&t.engine)
                .owner_zids(provider)
                .into_iter()
                .collect()
        })
    }

    /// The instant this subscription was declared: its deadlines' origin
    /// (`timing.v1` §2.5). The time elapsed since it is the monotonic
    /// clock's, which a suspend of the host stops on Linux:
    /// [`Subscription::listened`] is how long it has listened.
    #[must_use]
    pub fn since(&self) -> Instant {
        self.since
    }

    /// Samples discarded because their key was not concrete (R6).
    #[must_use]
    pub fn discarded(&self) -> u64 {
        self.seen.discarded.load(Ordering::Relaxed)
    }

    /// Samples dropped as undecodable: a stream, state or event sample
    /// under `zenoh/bytes` whose zk2c envelope was refused (core §7.5),
    /// never read as a payload with no envelope, nor delivered, and a
    /// packed record its type's layout refuses (§7.6). Each is handed to
    /// [`Consumer::with_refused`]'s callback, when it has one.
    #[must_use]
    pub fn undecodable(&self) -> u64 {
        self.seen.undecodable.load(Ordering::Relaxed)
    }

    /// Samples dropped because their concrete key did not resolve: it is
    /// not a zk2 data key, names another interface or an unbound provider,
    /// or fits none of the resource's template positions (#671). These are
    /// a mismatch between the bus and the contract, not R6's rule, and a
    /// tool reports them apart from [`Subscription::discarded`] (the
    /// tooling guide's O6).
    #[must_use]
    pub fn unresolved(&self) -> u64 {
        self.seen.unresolved.load(Ordering::Relaxed)
    }

    /// A state's deliveries dropped because a value of the same key as new,
    /// or newer, had been accepted before them within its run (core §4.3's
    /// consumer rule): an older put held on a slower path, or one put
    /// delivered twice. 0 for a stream, an event, and a consumer
    /// [`with_every_arrival`](Consumer::with_every_arrival).
    #[must_use]
    pub fn deliveries_outdated(&self) -> u64 {
        self.seen.outdated.load(Ordering::Relaxed)
    }

    /// When `provider` last delivered. A delivery that arrived late
    /// ([`Delivery::late`]) is not one: it is no evidence its provider is
    /// live now (`freshness.v1` §2.9).
    ///
    /// The time elapsed since that instant is the monotonic clock's, which
    /// a suspend of the host stops on Linux. It can then be less than the
    /// age [`Subscription::freshness`] reports, which counts the suspend,
    /// and than the time [`Consumer::liveness`] judges its window on.
    #[must_use]
    pub fn last_seen(&self, provider: &Addr) -> Option<Instant> {
        self.last_delivery(provider).map(Moment::instant)
    }

    /// [`Subscription::last_seen`] as an age counts from it: the instant,
    /// with what tells how long the host was suspended since.
    fn last_delivery(&self, provider: &Addr) -> Option<Moment> {
        self.seen
            .last
            .lock()
            .expect("not poisoned")
            .get(provider)
            .copied()
    }

    /// The members it holds, by key: each state member or stream key
    /// delivered so far, one deleted among them until its deletion is
    /// forgotten ([`Consumer::with_deletions_kept`],
    /// [`Subscription::deletions_forgotten`]). An event's occurrences are
    /// never held: none for a subscription to an event.
    #[must_use]
    pub fn members(&self) -> Vec<String> {
        self.seen
            .members
            .lock()
            .expect("not poisoned")
            .held
            .keys()
            .cloned()
            .collect()
    }

    /// The deletions forgotten since it was declared, each heard longer ago
    /// than [`Consumer::with_deletions_kept`]'s time with nothing of its
    /// member delivered since.
    #[must_use]
    pub fn deletions_forgotten(&self) -> u64 {
        self.seen.members.lock().expect("not poisoned").forgotten
    }

    /// How long it has listened: since it was declared, the time its host
    /// was suspended counted where the host has a clock that tells it
    /// (`freshness.v1` §2.5, "A suspend"). It is then more than
    /// [`Subscription::since`]'s time elapsed.
    #[must_use]
    pub fn listened(&self) -> Duration {
        self.seen.now().since(self.declared)
    }

    /// A test's hook (#1305): from now on this subscription reads its host
    /// as suspended for `slept` longer, as the host's boot clock moves on
    /// over a suspend and [`Instant`] does not. No test can suspend its
    /// host; a deployment never calls it. It counts up to `u64::MAX` ns
    /// and stays there, so one more call never takes a sleep back.
    #[doc(hidden)]
    pub fn simulate_suspend(&self, slept: Duration) {
        let ns = u64::try_from(slept.as_nanos()).unwrap_or(u64::MAX);
        let add = |held: u64| Some(held.saturating_add(ns));
        // `add` never refuses, so the update never fails.
        let _ = self
            .seen
            .simulated
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, add);
    }

    /// The member `key` as a `freshness.v1` observation now (§2.5): its last
    /// confirmation's age on this host's monotonic clock, never against its
    /// stamp, and how long the subscription has listened. The callback
    /// receives every delivery, so the observation counts as complete.
    ///
    /// A confirmation is its last delivery, or, for a collection, the last
    /// heartbeat of its provider that vouched for it with the view's digest
    /// (#978's F2): the later stands. A gap in that heartbeat key's seqs
    /// is a heartbeat lost, and leaves the observation incomplete until
    /// one arrives in sequence.
    ///
    /// A delivery that arrived late is no confirmation
    /// ([`Delivery::late`], §2.5): the age runs on from the confirmation
    /// before it, and a member only late deliveries showed is
    /// [`Last::Late`], judged stale. Nor is a put with no time of a member
    /// whose heartbeat the subscription follows ([`Delivery::unconfirmed`],
    /// `freshness.v2` §2.5): with no confirmation before it the member is
    /// [`Last::Unconfirmed`], unobservable for one ttl and stale after,
    /// until a heartbeat in time vouches for it.
    ///
    /// Once the subscription has forgotten a deletion
    /// ([`Subscription::deletions_forgotten`]), a member it holds nothing
    /// of may be one it heard deleted: it is then [`Last::Forgotten`],
    /// unobservable, never stale for its silence nor fresh at ttl 0 (§2.5,
    /// "A delete it forgot").
    ///
    /// **A suspend of the host** (§2.5, "A suspend"; #1305). The monotonic
    /// clock stops while a Linux host is suspended. The age and the time
    /// listened count the time suspended all the same, read from the
    /// host's boot clock.
    /// - A member the host slept on since its last confirmation is a loss.
    ///   The observation is incomplete until the member is confirmed
    ///   again. Past its ttl it is judged unobservable, never stale by the
    ///   sleep.
    /// - A member the subscription has no confirmation of is a loss once
    ///   the host has slept since the declaration.
    /// - A member confirmed after the host woke carries nothing of the
    ///   sleep.
    /// - On a host with no such clock known to this crate, anything but
    ///   Linux and Android, no suspend is seen: the age is the monotonic
    ///   clock's.
    #[must_use]
    pub fn freshness(&self, key: &str) -> Observation {
        let now = self.seen.now();
        let members = self.seen.members.lock().expect("not poisoned");
        let forgot = members.forgotten > 0;
        let held = members.held.get(key).copied();
        drop(members);
        // A heartbeat that vouched for the value held. A read's answer is
        // no delivery: it is judged as a GET's reply is (§2.6).
        let vouched = self.view_of(key, |v| v.confirmed(key));
        let delivered = |now: Moment| {
            held.map(|m| m.last(now))
                .or(forgot.then_some(Last::Forgotten))
        };
        let by_heartbeat = vouched.map(|c| now.since(c));
        let last = zenkey_model::freshness::confirmed_last(delivered(now), by_heartbeat);
        let listened = now.since(self.declared);
        // How long the host slept since the member's last confirmation,
        // the one `last` ages from (§2.5, "It is a loss").
        let slept = match (last, by_heartbeat.zip(vouched)) {
            // The heartbeat's, or the snapshot's that a read brought. Its
            // instant may be earlier than the last delivery's while it was
            // read later: an entry its owner vouched for some time before
            // it built the snapshot, read after the host woke.
            (Some(Last::Put(age)), Some((by, c))) if by <= age => now.slept_since(c),
            // The last delivery's: what its age holds beyond the same
            // instant with no suspend counted. A member with no
            // confirmation is lost once the host has slept since the
            // declaration ("Until it is confirmed again").
            _ => {
                let awake = Moment::of(now.instant());
                match (confirmed_age(last), confirmed_age(delivered(awake))) {
                    (Some(with), Some(without)) => with.saturating_sub(without),
                    _ => now.slept_since(self.declared),
                }
            }
        };
        Observation::Subscribed {
            last,
            listened,
            complete: !self.lost(key) && slept.is_zero(),
        }
    }

    /// The provider whose key `key` is.
    fn provider_of(key: &str) -> Option<Addr> {
        zenkey_model::heartbeat::base_relative(key).and_then(|k| match parse(k) {
            Ok(ZkKey::Data { addr, .. }) => Some(addr),
            _ => None,
        })
    }

    /// `f` over the view of the provider whose key `key` is, or its
    /// defaults with none.
    fn view_of<R: Default>(&self, key: &str, f: impl FnOnce(&View<Moment>) -> R) -> R {
        let views = self.seen.views.lock().expect("not poisoned");
        let iface = self.followed.as_ref().map(|f| &f.layout.iface);
        Self::provider_of(key)
            .zip(iface)
            .and_then(|(a, i)| views.get(&a)?.view(i))
            .map(f)
            .unwrap_or_default()
    }

    /// Whether `key`'s collection is read as a lost delivery
    /// (`freshness.v2` §2.5): the last heartbeat on its provider's
    /// heartbeat key followed a gap in that key's seqs, or the last owner
    /// heartbeat on the provider's key of the collection's class did, and
    /// a group on that key named the interface within the run. Until one
    /// arrives in sequence on that key, or one of another run does.
    #[must_use]
    pub fn lost(&self, key: &str) -> bool {
        let Some(f) = &self.followed else {
            return false;
        };
        let views = self.seen.views.lock().expect("not poisoned");
        Self::provider_of(key)
            .and_then(|a| views.get(&a))
            .is_some_and(|vs| vs.is_lost(&f.layout.iface, f.index))
    }

    /// The class of the collection this subscription follows, the one whose
    /// owner heartbeat key it declares when its consumer holds a catalog
    /// (`freshness.v2` §2.5): `None` for a subscription that follows no
    /// collection, which no heartbeat of either form confirms. A consumer
    /// that holds no catalog declares no class key, so a tool given none
    /// can say what it did not listen to (`freshness.v2` §5).
    #[must_use]
    pub fn followed_class(&self) -> Option<zenkey_model::heartbeat::Class> {
        self.followed.as_ref().map(|f| f.class())
    }

    /// Owner heartbeats read on a bound provider's key of the followed
    /// collection's class, whatever became of their groups
    /// (`freshness.v2` §2.5; #1110). A group read for this interface
    /// counts among [`Subscription::heartbeats`].
    #[must_use]
    pub fn owner_heartbeats(&self) -> u64 {
        self.seen.owner_heartbeats.load(Ordering::Relaxed)
    }

    /// Reads of a provider's descriptor made to learn the catalog it
    /// names (core §8.6): one a run, and after one that failed no other
    /// for [`OWNER_CATALOG_RETRY`].
    #[must_use]
    pub fn owner_catalog_reads(&self) -> u64 {
        self.seen.catalog_reads.load(Ordering::Relaxed)
    }

    /// Owner heartbeats heard past [`OWNER_QUEUE`], while that many waited
    /// for a descriptor's read and their own owner's catalog was not
    /// known: each is read in its turn, behind those held, with no
    /// catalog, every group `unknown_catalog`, and confirms nothing.
    /// Counted as each is heard.
    #[must_use]
    pub fn owner_heartbeats_unqueued(&self) -> u64 {
        self.seen.owner_unqueued.load(Ordering::Relaxed)
    }

    /// Owner heartbeats dropped unread, [`OWNER_HELD`] being held behind a
    /// descriptor's read. Each leaves a gap its key reads at the next put
    /// read, so the members it would have confirmed go stale.
    #[must_use]
    pub fn owner_heartbeats_dropped(&self) -> u64 {
        self.seen.owner_dropped.load(Ordering::Relaxed)
    }

    /// The deliveries this subscription refused as late since it was
    /// declared (`freshness.v1` §2.5, "A late delivery"; `freshness.v2`
    /// §2.5): across a face whose policy states `clocks_agree = true`
    /// ([`Consumer::across`]), each carried a time behind this reader's
    /// clock by more than its resource's ttl plus the delta. It counts a
    /// put, a stream sample and a frame of the subscription's resource,
    /// each still handed to the callback ([`Delivery::late`]), and a
    /// heartbeat, or an owner heartbeat's group, read late for the
    /// collection it follows ([`HeartbeatSection::Late`]). None confirmed
    /// a member. 0 across no such face.
    #[must_use]
    pub fn deliveries_late(&self) -> u64 {
        self.seen.late.load(Ordering::Relaxed)
    }

    /// The deliveries that carried a time and confirmed by their arrival
    /// since this subscription was declared, because this reader could not
    /// trust its clock (`freshness.v1` §2.5, "A clock it cannot trust"):
    /// its application said its clock is unknown
    /// ([`Consumer::set_clock_unknown`], [`Minter::set_clock_unknown`]),
    /// or its service's clock guard held it ahead (core §4.3). Each might
    /// have been late. 0 across no face whose policy states
    /// `clocks_agree = true`.
    #[must_use]
    pub fn deliveries_read_untrusted(&self) -> u64 {
        self.seen.read_untrusted.load(Ordering::Relaxed)
    }

    /// The puts taken as no confirmation for want of a time since this
    /// subscription was declared (`freshness.v2` §2.5, "A put with no
    /// time"): across a face whose policy states `clocks_agree = true`
    /// ([`Consumer::across`]), each carried no time, of a member whose
    /// heartbeat this subscription follows. Each was still handed to the
    /// callback ([`Delivery::unconfirmed`]). 0 across no such face, and
    /// for a subscription that follows no heartbeat.
    #[must_use]
    pub fn deliveries_unconfirmed(&self) -> u64 {
        self.seen.unconfirmed.load(Ordering::Relaxed)
    }

    /// The last heartbeat of `key`'s provider that vouched for it, with
    /// the view's digest (#978's F2).
    ///
    /// The time elapsed since that instant is the monotonic clock's, which
    /// a suspend of the host stops on Linux. It can then be less than the
    /// age [`Subscription::freshness`] reports, which counts the suspend.
    #[must_use]
    pub fn confirmed(&self, key: &str) -> Option<Instant> {
        self.view_of(key, |v| v.confirmed(key)).map(Moment::instant)
    }

    /// Heartbeats folded into a provider's view (#978's F2).
    #[must_use]
    pub fn heartbeats(&self) -> u64 {
        self.seen.heartbeats.load(Ordering::Relaxed)
    }

    /// Heartbeats heard that could not be folded: another revision's tag,
    /// a body refused, or a sample on the heartbeat key that is none.
    #[must_use]
    pub fn heartbeats_unread(&self) -> u64 {
        self.seen.heartbeats_unread.load(Ordering::Relaxed)
    }

    /// Whether `provider`'s collection is due a read: two heartbeats in a
    /// row whose digest was not the view's (#978's design §1.5). Nothing
    /// reads it again yet.
    #[must_use]
    pub fn reread_due(&self, provider: &Addr) -> bool {
        self.seen
            .views
            .lock()
            .expect("not poisoned")
            .get(provider)
            .is_some_and(|vs| vs.iter().any(|v| !v.reread_due().is_empty()))
    }

    /// Per stamping clock (a stamp's id), what this subscription measured
    /// of it, receipt minus stamp, over its lifetime, which is its reading
    /// (`freshness.v1` §2.6, ground 2, 0.2).
    #[must_use]
    pub fn clock_offsets(&self) -> BTreeMap<String, ClockMeasure> {
        self.seen.clocks.lock().expect("not poisoned").clone()
    }

    /// Whether this host's clock is trusted to `delta` against `clock`, a
    /// stamp's id (`freshness.v1` §2.6, ground 2, 0.2): a delivery stamped by
    /// it arrived within `delta` of this host's clock, and none arrived
    /// stamped further ahead than `delta`.
    #[must_use]
    pub fn clock_trust(&self, clock: &str, delta: Duration) -> ClockTrust {
        self.seen
            .clocks
            .lock()
            .expect("not poisoned")
            .get(clock)
            .map_or(ClockTrust::Untrusted, |m| m.trust(delta))
    }
}

impl Subscription {
    /// The re-reads that replaced a provider's view of the collection it
    /// follows (`freshness.v2` §2.5): each after two heartbeats in a row
    /// whose digest was not the view's.
    #[must_use]
    pub fn rereads(&self) -> u64 {
        self.seen.rereads.load(Ordering::Relaxed)
    }

    /// When the last re-read replaced a view, on this host's monotonic
    /// clock.
    #[must_use]
    pub fn last_reread(&self) -> Option<Instant> {
        *self.seen.last_reread.lock().expect("not poisoned")
    }

    /// The re-reads that replaced nothing (`freshness.v2` §2.5, #1263): an
    /// answer possibly incomplete (an error reply, zenoh's `Timeout` at the
    /// re-read's timeout among them, a snapshot page refused or missing,
    /// or the session cut off), or a GET that could not be asked. Each is
    /// logged, and the next re-read of that provider's collection waits a
    /// back-off of the re-read's timeout after it ended
    /// ([`Consumer::with_reread_timeout`]; at least the face's reply
    /// timeout across one).
    #[must_use]
    pub fn rereads_incomplete(&self) -> u64 {
        self.seen.rereads_incomplete.load(Ordering::Relaxed)
    }

    /// Seeds the views of the collection it follows from a late joiner's
    /// own S4 GET, asked at `asked` (core §4.2, `freshness.v2` §2.5): each
    /// provider's answered members replace its view, merged with what the
    /// subscription heard since `asked`, so the next heartbeat whose
    /// digest the owner's is confirms them. A subscription that follows no
    /// collection has no view to seed.
    ///
    /// Each value and deletion answered is ordered with the state's
    /// deliveries too, as the first values received (core §4.3): an older
    /// put of its run delivered after the seed is dropped
    /// ([`Subscription::deliveries_outdated`]).
    pub fn seed(&self, answer: &crate::state::StateAnswer, asked: Instant) {
        if self.seen.ordered {
            let now = Instant::now();
            let mut turn = self.seen.turn.lock().expect("not poisoned");
            for c in &answer.current {
                if let Some(mark) = answer.mark(c) {
                    let deleted = matches!(c, Current::Deleted { .. });
                    turn.accept(c.key(), mark, deleted, now, self.seen.deletions_kept);
                }
            }
        }
        let Some(f) = &self.followed else {
            return;
        };
        // `asked` is the caller's instant: it orders what was heard since,
        // and counts no suspend.
        let (asked, now) = (Moment::of(asked), self.seen.now());
        let mut by: BTreeMap<Addr, Vec<(String, Option<zenkey_model::wire::Stamp>)>> =
            BTreeMap::new();
        for c in &answer.current {
            let crate::state::Current::Value { key, .. } = c else {
                continue;
            };
            let Some(k) = zenkey_model::heartbeat::base_relative(key) else {
                continue;
            };
            if f.layout.collection_of(k) != Some(f.index) {
                continue;
            }
            if let Ok(ZkKey::Data { addr, .. }) = parse(k) {
                by.entry(addr)
                    .or_default()
                    .push((k.to_owned(), answer.inband.get(key).copied()));
            }
        }
        let mut views = self.seen.views.lock().expect("not poisoned");
        for (addr, live) in by {
            let view = f.view_in(&mut views, &addr);
            view.reread(
                f.index,
                live.iter().map(|(k, s)| (k.as_str(), *s)),
                asked,
                now,
            );
            // freshness.v2 §2.6 (text 0.7): an entry's confirmation, aged
            // from when the owner built its snapshot.
            for (k, _) in &live {
                if let Some(at) = answer
                    .confirmations
                    .get(k)
                    .and_then(|c| confirmed_at(c, now))
                {
                    view.confirm(k, at);
                }
            }
        }
    }
}

/// The age of a member's last confirmation, or of its delete. `None` for a
/// member that has neither: one never heard, one that only late puts or
/// puts with no time showed, and one forgotten.
fn confirmed_age(last: Option<Last>) -> Option<Duration> {
    match last? {
        Last::Put(age) | Last::Delete(age) => Some(age),
        Last::Unconfirmed(_) | Last::Late | Last::Forgotten => None,
    }
}

/// When a snapshot's entry says the owner last vouched for its member, on
/// this host's monotonic clock: `arrived`, the page's arrival, less how long
/// before building the snapshot the owner vouched, both on its clock
/// (`freshness.v2` §2.6). `None` for confirmation 0 or a time unknown.
fn confirmed_at(c: &crate::state::Confirmed, arrived: Moment) -> Option<Moment> {
    Some(arrived.earlier(c.before_snapshot()?))
}

/// Starts a re-read of `addr`'s collection after two divergences in a row
/// (`freshness.v2` §2.5), unless one is running for it: one at a time.
/// Nor while the back-off after one that replaced nothing holds (#1263):
/// each heartbeat that diverges asks otherwise, and across a slow face
/// each ask is a GET and a snapshot on the air. Nothing without a runtime
/// to run it on.
fn reread_once(
    rt: Option<&tokio::runtime::Handle>,
    session: &zenoh::Session,
    f: &Arc<Followed>,
    seen: &Arc<Seen>,
    addr: &Addr,
    timeout: Duration,
) {
    let Some(rt) = rt else { return };
    // The back-off is read under the `rereading` lock, once no re-read is
    // running: `reread`'s end sets it before it lets the address go, so a
    // heartbeat that finds the address free also finds the back-off that
    // re-read just set, never the one from before it.
    let claimed = {
        let mut rereading = seen.rereading.lock().expect("not poisoned");
        let mut failed = seen.reread_failed.lock().expect("not poisoned");
        // Measured from the end, never added to: the timeout is the
        // caller's, and an instant that far may not exist. What is over
        // goes, a provider's that left with it.
        failed.retain(|_, ended| ended.elapsed() < timeout);
        !failed.contains_key(addr) && rereading.insert(addr.clone())
    };
    if claimed {
        rt.spawn(reread(
            session.clone(),
            Arc::clone(f),
            Arc::clone(seen),
            addr.clone(),
            timeout,
        ));
    }
}

/// Counts one heartbeat, or one group of an owner heartbeat, read for a
/// followed collection across a face on the deployment's word
/// (`freshness.v2` §2.5): refused as late, or one whose time is an
/// instant this reader could not judge, its clock not trusted.
fn count_heartbeat_time(
    seen: &Seen,
    f: &Followed,
    across: Option<&zenkey_model::freshness::Across>,
    owner_time: Option<zenkey_model::heartbeat::Time>,
    section: &HeartbeatSection,
) {
    let (Some(across), Some(time)) = (across, owner_time) else {
        return;
    };
    if *section == HeartbeatSection::Late {
        seen.late.fetch_add(1, Ordering::Relaxed);
        tracing::debug!(
            iface = %f.layout.iface,
            "a heartbeat arrived late across the face: it confirms nothing (freshness.v2 §2.5)"
        );
    } else if across.evidence(time, f.layout.collections[f.index].ttl) == Evidence::ClockUntrusted {
        seen.read_untrusted.fetch_add(1, Ordering::Relaxed);
    }
}

/// One owner heartbeat as its subscriber heard it (core §7.5): the class
/// key's stamp, CH's tag and the body, with its arrival.
struct OwnerBeat {
    addr: Addr,
    class: zenkey_model::heartbeat::Class,
    /// The key as heard, a namespace in front or none: where its owner's
    /// descriptors are asked.
    key: String,
    stamp: zenkey_model::wire::Stamp,
    tag: zenkey_model::wire::Tag,
    body: Vec<u8>,
    arrival: Moment,
    /// Its reader at its arrival, across a face whose policy states
    /// `clocks_agree = true`: the clock its time is read against, whenever
    /// its turn comes (`freshness.v2` §2.5, "A late heartbeat").
    across: Option<zenkey_model::freshness::Across>,
    /// The catalog it is read through, where its arrival decided it: the
    /// one known for its run then, or none, past [`OWNER_QUEUE`]. `None`:
    /// its turn reads its owner's descriptor where none is known by then.
    decided: Option<Option<zenkey_model::catalog::CatalogId>>,
}

/// What reads a subscription's owner heartbeats (`freshness.v2` §2.5):
/// the views they confirm, the catalogs held, and the callback each group
/// read for the interface is handed to.
struct OwnerReader<F> {
    f: Arc<Followed>,
    seen: Arc<Seen>,
    on_read: Arc<F>,
    held: Arc<Vec<zenkey_model::catalog::Catalog>>,
    session: zenoh::Session,
    /// A re-read's timeout, and a descriptor read's (core §8.1).
    reread_timeout: Duration,
    catalog_timeout: Duration,
    rt: Option<tokio::runtime::Handle>,
}

impl<F> OwnerReader<F>
where
    F: Fn(HeartbeatRead) + Send + Sync + 'static,
{
    /// Reads the owner heartbeats that waited, in order of arrival: each
    /// through the catalog its arrival decided, else the one its owner's
    /// descriptor names under its run, read once a run within the
    /// consumer's [`Consumer::with_owner_catalog_timeout`] (core §8.6).
    /// - **No descriptor reaches the reader**, as across a constrained
    ///   face: the deployment's word, the last catalog this consumer was
    ///   given.
    /// - **A read that failed** names none for its run until
    ///   [`OWNER_CATALOG_RETRY`] has passed, when the next owner heartbeat
    ///   asks again: never a guess, and never a GET a put.
    async fn wait(self: Arc<Self>, rx: flume::Receiver<OwnerBeat>) {
        while let Ok(beat) = rx.recv_async().await {
            let known = beat.decided.or_else(|| {
                self.seen.named.lock().expect("not poisoned").of(
                    &beat.addr,
                    beat.stamp.run,
                    Instant::now(),
                )
            });
            let read = match known {
                Some(_) => None,
                None => {
                    self.seen.catalog_reads.fetch_add(1, Ordering::Relaxed);
                    // A compact descriptor reads through the catalogs held,
                    // each revision it names retrieved (core §3.3).
                    let held =
                        crate::presence::Held::new(Arc::clone(&self.held), Vec::new()).retrieving();
                    Some(
                        crate::answer::owner_catalog_held(
                            &self.session,
                            &beat.key,
                            beat.stamp.run,
                            &held,
                            self.catalog_timeout,
                        )
                        .await,
                    )
                }
            };
            {
                let mut named = self.seen.named.lock().expect("not poisoned");
                let through = match read {
                    None => known.flatten(),
                    Some(said) => {
                        let (through, retry) = match said {
                            crate::answer::OwnerCatalog::Named(c) => (c, None),
                            crate::answer::OwnerCatalog::Unreached => (
                                self.held.last().map(zenkey_model::catalog::Catalog::id),
                                None,
                            ),
                            crate::answer::OwnerCatalog::Unread => {
                                (None, Some(Instant::now() + OWNER_CATALOG_RETRY))
                            }
                        };
                        named.by.insert(
                            beat.addr.clone(),
                            Asked {
                                run: beat.stamp.run,
                                named: through,
                                retry,
                            },
                        );
                        through
                    }
                };
                self.apply(&beat, through);
                named.pending = named.pending.saturating_sub(1);
            }
            self.deliver();
        }
    }

    /// Hands the reads that wait to the callback, in the order they were
    /// made, under no lock of the subscription's: one caller at a time
    /// hands over, and a read made meanwhile is taken by it. So a callback
    /// may call back into its subscription, and a slow one stalls no
    /// owner heartbeat's reading.
    fn deliver(&self) {
        loop {
            let next = {
                let mut out = self.seen.outbox.lock().expect("not poisoned");
                if out.delivering {
                    return;
                }
                match out.queue.pop_front() {
                    Some(read) => {
                        out.delivering = true;
                        read
                    }
                    None => return,
                }
            };
            (self.on_read)(next);
            self.seen.outbox.lock().expect("not poisoned").delivering = false;
        }
    }

    /// One owner heartbeat read into its provider's views, through the
    /// catalog `named` (`None`: its owner names none, or none could be
    /// read, so every group is refused `unknown_catalog`). Each group read
    /// for the subscription's interface is queued for the callback as one
    /// heartbeat ([`OwnerReader::deliver`]). The caller holds the lock
    /// that keeps owner heartbeats in order.
    fn apply(&self, beat: &OwnerBeat, named: Option<zenkey_model::catalog::CatalogId>) {
        use zenkey_model::freshness::{Catalogs, GroupRead, OwnerApplied};
        let (f, seen) = (&self.f, &self.seen);
        let iface = &f.layout.iface;
        let unread = || seen.heartbeats_unread.fetch_add(1, Ordering::Relaxed);
        let (applied, owner_time, due) = {
            let mut views = seen.views.lock().expect("not poisoned");
            f.view_in(&mut views, &beat.addr);
            let vs = views.get_mut(&beat.addr).expect("just made");
            let applied = vs.apply_owner_across(
                beat.class,
                beat.tag,
                beat.stamp,
                &beat.body,
                Catalogs {
                    held: &self.held,
                    named,
                },
                beat.arrival,
                beat.across.as_ref(),
            );
            let view = vs.view(iface);
            (
                applied,
                view.and_then(View::owner_time),
                view.is_some_and(|v| v.reread_due().contains(&f.index)),
            )
        };
        if due {
            reread_once(
                self.rt.as_ref(),
                &self.session,
                f,
                seen,
                &beat.addr,
                self.reread_timeout,
            );
        }
        let (lost, groups) = match applied {
            OwnerApplied::Read { gap, groups } => (gap, groups),
            OwnerApplied::Older => return,
            OwnerApplied::Refused(_) => {
                unread();
                return;
            }
        };
        seen.owner_heartbeats.fetch_add(1, Ordering::Relaxed);
        for g in groups {
            let sections = match (&g.iface, g.read) {
                // Its index was not read: it may have been this
                // interface's, and confirmed nothing.
                (None, _) => {
                    unread();
                    continue;
                }
                (Some(i), _) if i != iface => continue,
                (_, GroupRead::NotFollowed) => continue,
                (_, GroupRead::Revision | GroupRead::Refused(_)) => {
                    unread();
                    continue;
                }
                (_, GroupRead::Read(sections)) => sections,
            };
            seen.heartbeats.fetch_add(1, Ordering::Relaxed);
            let section = match sections.get(f.index) {
                Some(SectionRead::Confirmed(keys)) => HeartbeatSection::Confirmed(keys.clone()),
                Some(SectionRead::Diverged) => HeartbeatSection::Diverged,
                Some(SectionRead::Absent) => HeartbeatSection::Absent,
                Some(SectionRead::Late) => HeartbeatSection::Late,
                // The key is the followed collection's class's, so its
                // section is never `OtherClass`.
                Some(SectionRead::NotFollowed | SectionRead::OtherClass) | None => continue,
            };
            count_heartbeat_time(seen, f, beat.across.as_ref(), owner_time, &section);
            seen.outbox
                .lock()
                .expect("not poisoned")
                .queue
                .push_back(HeartbeatRead {
                    provider: beat.addr.clone(),
                    group: Some(OwnerGroup {
                        class: beat.class,
                        index: g.index,
                    }),
                    heartbeat: beat.stamp,
                    arrival: beat.arrival.instant(),
                    owner_time,
                    lost,
                    section,
                });
        }
    }
}

/// The selector of `addr`'s members of the collection `f` follows: its
/// collection read, its snapshot key followed by `/**` (core §4.2,
/// `freshness.v2` §2.5), where it has one; else its members' template
/// selector ([`zenkey_model::grammar::template_selector`]). Base-relative,
/// so the consumer's session adds its namespace on egress and its replies
/// come back base-relative, as [`zenkey_model::heartbeat::base_relative`]
/// reads them either way.
fn collection_selector(f: &Followed, addr: &Addr) -> Option<OwnedKeyExpr> {
    let c = f.layout.collections.get(f.index)?;
    let members =
        zenkey_model::grammar::template_selector(addr, &f.layout.iface, c.token, &c.template);
    let whole = crate::answer::collection_read(&members, &c.template).unwrap_or(members);
    OwnedKeyExpr::try_from(whole).ok()
}

/// A re-read of `addr`'s collection after two divergences in a row
/// (`freshness.v2` §2.5): S4's GET on the collection. Only a complete
/// answer replaces the view, merged with what the subscription heard since
/// it asked (core §4.2), since a member an answer leaves out leaves the
/// view. An answer is possibly incomplete when the GET got an error reply
/// (zenoh's `Timeout` at the GET's timeout among them), a snapshot page was
/// refused or a page of one is missing, or the GET ended with its session
/// cut off. The session's interests timeout plays no part (#1263): zenoh
/// ends a liveliness GET at it (observer §3.3), never a data GET, which
/// runs to its own timeout, so across a slow face an answer later than the
/// interests timeout is still whole. An incomplete answer replaces
/// nothing, and the collection stays unconfirmed: the safe side. It is
/// counted and logged, and the next divergences ask again once the
/// back-off of `timeout` after it ended has passed ([`reread_once`]).
async fn reread(
    session: zenoh::Session,
    f: Arc<Followed>,
    seen: Arc<Seen>,
    addr: Addr,
    timeout: Duration,
) {
    // Ends the re-read: a complete one lifts the back-off, one that
    // replaced nothing is counted and logged, and starts it.
    let done = |replaced: Option<&str>| {
        let mut failed = seen.reread_failed.lock().expect("not poisoned");
        match replaced {
            None => {
                failed.remove(&addr);
            }
            Some(why) => {
                seen.rereads_incomplete.fetch_add(1, Ordering::Relaxed);
                tracing::info!(
                    provider = %addr,
                    iface = %f.layout.iface,
                    "freshness.v2: a re-read of a diverged collection replaced nothing ({why}); \
                     the next is asked no sooner than {timeout:?} from now"
                );
                failed.insert(addr.clone(), Instant::now());
            }
        }
        // Only now let the address go: [`reread_once`] reads the back-off
        // once it finds the address free, so it reads this one.
        drop(failed);
        seen.rereading.lock().expect("not poisoned").remove(&addr);
    };
    let Some(ke) = collection_selector(&f, &addr) else {
        seen.rereading.lock().expect("not poisoned").remove(&addr);
        return;
    };
    let asked = seen.now();
    let rx = match session
        .get(ke)
        .target(zenoh::query::QueryTarget::All)
        .consolidation(zenoh::query::ConsolidationMode::None)
        .timeout(timeout)
        .with(flume::unbounded::<zenoh::query::Reply>())
        .await
    {
        Ok(rx) => rx,
        Err(e) => {
            done(Some(&format!("it was not asked: {e}")));
            return;
        }
    };
    // One value per key, the newer by §4.3's consumer rule: a key answered
    // twice (two instances) keeps the one it accepts.
    let mut held: BTreeMap<String, (Option<Mark>, bool, Option<crate::state::Confirmed>)> =
        BTreeMap::new();
    let mut errors = 0_usize;
    let mut refused = 0_usize;
    let mut snapshots: Vec<zenkey_model::collection::Heard> = Vec::new();
    let ours = |k: &str| {
        zenkey_model::heartbeat::base_relative(k)
            .is_some_and(|b| f.layout.collection_of(b) == Some(f.index))
    };
    let mut rx = Waited::new(rx, timeout);
    while let Some(reply) = rx.next().await {
        let Ok(sample) = reply.into_result() else {
            errors += 1;
            continue;
        };
        // A snapshot's page: its entries, each the per-key reply it stands
        // for; a page whose body is refused leaves the answer incomplete.
        let mut entries = BTreeMap::new();
        // A `reply_del` of a collection its owner answers by snapshot is no
        // owner's answer (core S2, S3; #977's E4), and replaces nothing.
        if sample.kind() == zenoh::sample::SampleKind::Delete && !f.per_key {
            continue;
        }
        let reads = match crate::inband::read(sample) {
            crate::inband::Read::Snapshot { sample, page } => match page {
                Err(_) => {
                    refused += 1;
                    continue;
                }
                Ok(page) => {
                    let key = sample.key_expr().as_str().to_owned();
                    zenkey_model::collection::hear(&mut snapshots, &key, &page);
                    for m in page.members(&key) {
                        entries.insert(
                            m.key,
                            crate::state::Confirmed {
                                confirmation: m.confirmation,
                                time: page.time,
                            },
                        );
                    }
                    crate::inband::replies(&sample, &page)
                        .into_iter()
                        .map(crate::inband::read)
                        .collect()
                }
            },
            read => vec![read],
        };
        for read in reads {
            let key = read.sample().key_expr().as_str().to_owned();
            // The collection read reaches its snapshot key's other
            // collections too.
            if !ours(&key) {
                continue;
            }
            let mark = read.mark();
            let newer = match (held.get(&key).and_then(|h| h.0), mark) {
                (_, None) => !held.contains_key(&key),
                (h, Some(m)) => zenkey_model::seed::consumer_accepts(h, m),
            };
            if newer {
                let put = read.sample().kind() == zenoh::sample::SampleKind::Put;
                held.insert(key.clone(), (mark, put, entries.get(&key).copied()));
            }
        }
    }
    let arrived = seen.now();
    let live: Vec<(String, Option<zenkey_model::wire::Stamp>)> = held
        .iter()
        .filter(|(_, (_, put, _))| *put)
        .map(|(k, (m, _, _))| {
            let stamp = match m {
                Some(Mark::InBand(s)) => Some(*s),
                _ => None,
            };
            (k.clone(), stamp)
        })
        .collect();
    let why = if rx.cut() {
        Some("the GET did not end at its timeout".to_owned())
    } else if errors > 0 {
        Some(format!("{errors} error replies, such as zenoh's Timeout"))
    } else if refused > 0 {
        Some(format!("{refused} snapshot pages refused"))
    } else if !snapshots
        .iter()
        .all(zenkey_model::collection::Heard::complete)
    {
        Some("a snapshot's pages did not all arrive".to_owned())
    } else if crate::presence::cut_off(&session).await {
        Some("the session was cut off".to_owned())
    } else {
        None
    };
    if why.is_none() {
        let mut views = seen.views.lock().expect("not poisoned");
        if let Some(v) = views
            .get_mut(&addr)
            .and_then(|vs| vs.view_mut(&f.layout.iface))
        {
            // A member the complete snapshot left out leaves the view (core
            // §4.2's omission rule, freshness.v2 §2.5); what the
            // subscription heard since `asked` stands where newer.
            v.reread(
                f.index,
                live.iter().map(|(k, s)| (k.as_str(), *s)),
                asked,
                seen.now(),
            );
            for (k, (_, _, c)) in &held {
                if let Some(at) = c.as_ref().and_then(|c| confirmed_at(c, arrived)) {
                    v.confirm(k, at);
                }
            }
        }
        drop(views);
        *seen.last_reread.lock().expect("not poisoned") = Some(Instant::now());
        seen.rereads.fetch_add(1, Ordering::Relaxed);
    }
    done(why.as_deref());
}

/// Replay's order ([`Consumer::replay`], core 0.101 §2.6): the occurrences
/// with a time by it, then each of one time by its run's value (a 16-bit
/// run before a 32-bit one) and its seq; those whose time is unknown after
/// them, by run value and seq. An occurrence with no in-band stamp ranks
/// after every run. Arrival breaks every other tie: a total order, so the
/// sort is stable and well defined.
fn replay_order(
    items: Vec<(
        Option<std::time::SystemTime>,
        Option<zenkey_model::wire::Stamp>,
        Delivery,
    )>,
) -> Vec<Delivery> {
    // Nothing orders two runs (core §4.3). Between two runs at one time,
    // or among unknown times, the tie is broken by the run's value: a
    // fixed rule, so two replays of one storage deliver alike, where the
    // order the runs were first heard in follows the replies' arrival
    // (review-bot on #1093). It says nothing about which run came first.
    let mut keyed: Vec<_> = items
        .into_iter()
        .enumerate()
        .map(|(i, (at, stamp, d))| {
            let rank: (u8, u32) = match stamp.map(|s| s.run) {
                Some(zenkey_model::wire::Run::U16(r)) => (0, u32::from(r)),
                Some(zenkey_model::wire::Run::U32(r)) => (1, r),
                None => (2, 0),
            };
            let seq = stamp.map_or(0, |s| s.seq.get());
            ((at.is_none(), at, rank, seq, i), d)
        })
        .collect();
    keyed.sort_by_key(|a| a.0);
    keyed.into_iter().map(|(_, d)| d).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #1266: a callback that panics is handed what waits all the same, and
    /// its first panic goes on once nothing waits. Nothing is left marked as
    /// delivering, so the next delivery is handed over too.
    #[test]
    fn a_callback_that_panics_is_handed_what_waits() {
        use std::panic::{AssertUnwindSafe, catch_unwind};
        let delivery = |seq: &str| Delivery {
            provider: "lab/a".parse().unwrap(),
            resource: "state/x".into(),
            values: Bindings::new(),
            sample: zenoh::sample::SampleBuilder::put(
                zenoh::key_expr::KeyExpr::try_from("zk2/lab/a/m.v1/state/x").unwrap(),
                seq.to_owned(),
            )
            .into(),
            arrival: Instant::now(),
            stamp: None,
            inband: None,
            tag: None,
            lifespan: LifespanSample {
                verdict: timing::SampleVerdict::NotAsked,
                reason: timing::Reason::NoLifespan,
            },
            frame: None,
            occurred: None,
            late: false,
            unconfirmed: false,
        };
        let turn = Mutex::new(Turn::default());
        let heard = Mutex::new(Vec::new());
        let callback = |d: Delivery| {
            let seq = d.sample.payload().try_to_string().unwrap().into_owned();
            // Another transport's deliveries, accepted while this one runs.
            if seq == "1" {
                let mut t = turn.lock().unwrap();
                t.queue.push_back(delivery("2"));
                t.queue.push_back(delivery("3"));
            }
            heard.lock().unwrap().push(seq.clone());
            assert!(seq == "3" || seq == "4", "panic on {seq}");
        };
        turn.lock().unwrap().queue.push_back(delivery("1"));
        let panic = catch_unwind(AssertUnwindSafe(|| hand_over(&turn, &callback)))
            .expect_err("the callback's panic goes on");
        assert_eq!(panic.downcast_ref::<String>().unwrap(), "panic on 1");
        assert_eq!(*heard.lock().unwrap(), ["1", "2", "3"]);
        turn.lock().unwrap().queue.push_back(delivery("4"));
        hand_over(&turn, &callback);
        assert_eq!(heard.lock().unwrap().last().unwrap(), "4");
    }

    /// #1266: a deletion's place in the order is kept for its time, a put
    /// older than it refused until then, and forgotten after, unless its
    /// key was accepted again since.
    #[test]
    fn the_order_forgets_a_deletion_after_its_time() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + Duration::from_secs(s);
        let kept = Duration::from_secs(10);
        let mark = |seq| {
            Mark::InBand(zenkey_model::wire::Stamp {
                run: zenkey_model::wire::Run::U16(1),
                seq: zenkey_model::wire::Seq::new(seq).unwrap(),
            })
        };
        let mut t = Turn::default();
        assert!(t.accept("gone", mark(1), false, at(0), kept));
        assert!(t.accept("gone", mark(3), true, at(1), kept));
        assert!(t.accept("back", mark(4), true, at(1), kept));
        assert!(t.accept("back", mark(5), false, at(2), kept));
        assert!(!t.accept("gone", mark(2), false, at(11), kept), "held");
        assert!(t.accept("gone", mark(2), false, at(12), kept), "forgotten");
        assert!(!t.accept("back", mark(4), false, at(12), kept), "live");
        for i in 0..1000 {
            let key = format!("job/{i}");
            assert!(t.accept(&key, mark(10), true, at(20 + i), kept));
        }
        assert_eq!(t.deletions.len(), 11, "the last 10 s of deletions");
    }

    /// #1267: a deletion is forgotten past its time alone, one of a member
    /// delivered since is dropped from the queue and forgets nothing, and
    /// members that come and go leave nothing behind.
    #[test]
    fn deletions_are_forgotten_and_live_members_kept() {
        let t0 = Instant::now();
        let at = |s: u64| Moment::of(t0 + Duration::from_secs(s));
        let kept = Duration::from_secs(10);
        let a: Addr = "lab/x".parse().unwrap();
        let seen = |s, deleted| {
            let how = if deleted {
                Arrived::Delete
            } else {
                Arrived::Put
            };
            Delivered::next(None, how, None, at(s))
        };
        let mut m = Members::default();
        m.insert(&a, "live", seen(0, false));
        m.insert(&a, "gone", seen(1, true));
        m.insert(&a, "back", seen(1, true));
        m.insert(&a, "back", seen(2, false));
        assert!(m.forget(at(11), kept).is_empty(), "10 s old, not older");
        let f = m.forget(at(12), kept);
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].key.as_str(), f[0].at), ("gone", at(1)));
        assert_eq!(m.held.keys().collect::<Vec<_>>(), ["back", "live"]);
        assert_eq!(m.forgotten, 1);
        for i in 0..1000 {
            let key = format!("job/{i}");
            m.insert(&a, &key, seen(20 + i, false));
            m.insert(&a, &key, seen(20 + i, true));
            m.forget(at(20 + i), kept);
        }
        assert_eq!(m.held.len(), 2 + 11, "the last 10 s of deletions");
        assert_eq!(m.deletions.len(), 11);
    }

    /// #1185's review: a subscription whose declarations fail partway, its
    /// first slot declared in the consumer's `Redeclaring` and its second
    /// refused, leaves no slot there: none is declared again or repaired
    /// for the consumer's life.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_subscription_that_fails_partway_leaves_no_slot_behind() {
        let mut c = zenoh::Config::default();
        c.insert_json5("scouting/multicast/enabled", "false")
            .unwrap();
        c.insert_json5("scouting/gossip/enabled", "false").unwrap();
        let session = zenoh::open(c).await.unwrap();
        let text = "[interface]\nname = \"faced\"\nmajor = 1\nminor = 0\nuses = [\"freshness.v1\"]\n\n\
                    [resources.level]\nkind = \"stream\"\ntype = { raw = \"text/plain\" }\n\
                    annotations = { \"freshness.ttl_s\" = 1 }\n";
        let loaded = zenkey_model::contract::load_str(text, std::path::Path::new("."), None);
        let contract = Arc::new(loaded.contract.expect("the contract loads"));
        let far = zenkey_model::link::FarSide {
            face: "radio".into(),
            reply_timeout_ms: 1000,
            arq: false,
            clocks_agree: false,
            transport: zenkey_model::link::Binding::Zenoh1_10_1.defaults(),
            link_protocols: vec!["tcp".into()],
        };
        // Two providers: one selector each, so two slots.
        let consumer = Consumer::for_tool(&session, contract, &["v/a", "v/b"], &BTreeMap::new())
            .unwrap()
            .with_presence(Presence::Unavailable)
            .across(&far);
        let rd = consumer
            .redeclaring()
            .await
            .unwrap()
            .expect("across a face");
        rd.refuse_after(1, 1);
        let refused = consumer.subscribe("stream/level", |_| {}).await;
        assert!(refused.is_err(), "the second declaration is refused");
        assert!(rd.keys().is_empty(), "no slot left: {:?}", rd.keys());
        // Built whole, its slots are its own while it stands.
        let sub = consumer.subscribe("stream/level", |_| {}).await.unwrap();
        assert_eq!(rd.keys().len(), 2);
        drop(sub);
        assert!(rd.keys().is_empty(), "forgotten when it drops");
    }

    /// Collections of both classes, one templated and one explicit
    /// (`@state`), states that are none, a stream with a horizon and an
    /// event, under `uses`.
    fn layout_contract(uses: &str) -> Arc<Contract> {
        let text = format!(
            "[interface]\nname = \"beacon\"\nmajor = 2\nminor = 0\nuses = [{uses}]\n\n\
             [resources.status]\nkind = \"state\"\ntype = {{ raw = \"text/plain\" }}\n\
             annotations = {{ \"freshness.ttl_s\" = 2, \"link.exposure\" = \"link\" }}\n\n\
             [resources.\"peer/{{peer}}\"]\nkind = \"state\"\ntype = {{ raw = \"text/plain\" }}\n\
             params = {{ peer = \"string\" }}\ncardinality = 8\n\
             annotations = {{ \"freshness.ttl_s\" = 4 }}\n\n\
             [resources.intent]\nkind = \"state\"\ntype = {{ raw = \"text/plain\" }}\n\
             annotations = {{ \"freshness.ttl_s\" = 0 }}\n\n\
             [resources.note]\nkind = \"state\"\ntype = {{ raw = \"text/plain\" }}\n\n\
             [resources.mark]\nkind = \"state\"\nexplicit = true\n\
             type = {{ raw = \"text/plain\" }}\nannotations = {{ \"freshness.ttl_s\" = 6 }}\n\n\
             [resources.level]\nkind = \"stream\"\ntype = {{ raw = \"text/plain\" }}\n\
             annotations = {{ \"freshness.ttl_s\" = 1 }}\n\n\
             [resources.fault]\nkind = \"event\"\ntype = {{ raw = \"text/plain\" }}\n\
             rate = \"low\"\nretention = \"1d\"\n"
        );
        let loaded = zenkey_model::contract::load_str(&text, std::path::Path::new("."), None);
        Arc::new(
            loaded
                .contract
                .unwrap_or_else(|| panic!("{}", loaded.report)),
        )
    }

    /// #1317: what a subscription reads without a layout is what the
    /// layout says. A resource is a collection exactly where the layout
    /// lists it, and a collection's two horizons across a face are the
    /// model's, which compute a layout each.
    #[test]
    fn a_collection_and_its_horizons_are_the_layouts() {
        use zenkey_model::heartbeat::Layout;
        use zenkey_model::link::{redeclare_heartbeat_horizon, redeclare_owner_heartbeat_horizon};
        for uses in [
            "\"freshness.v2\", \"link.v1\"",
            "\"freshness.v1\", \"link.v1\"",
        ] {
            let c = layout_contract(uses);
            let layout = Layout::of(&c);
            let mut classes = std::collections::BTreeSet::new();
            for r in &c.resources {
                let name = format!("{}/{}", r.token, r.template);
                let index = layout.index_of(&name);
                assert_eq!(is_collection(r), index.is_some(), "{name} under {uses}");
                let Some(index) = index else { continue };
                let f = Followed {
                    layout: layout.clone(),
                    index,
                    per_key: false,
                };
                classes.insert(f.class());
                assert_eq!(
                    f.heartbeat_horizon(&c),
                    redeclare_heartbeat_horizon(&c),
                    "{name} under {uses}"
                );
                assert_eq!(
                    f.owner_heartbeat_horizon(&c),
                    redeclare_owner_heartbeat_horizon(&c, f.class()),
                    "{name} under {uses}"
                );
            }
            assert_eq!(
                layout.collections.len(),
                3,
                "status, peer/{{peer}} and @state's mark"
            );
            assert_eq!(classes.len(), 2, "one collection of each class");
        }
        // Under `freshness.v2` the horizons are stated, each class its own.
        let c = layout_contract("\"freshness.v2\", \"link.v1\"");
        assert_eq!(
            redeclare_heartbeat_horizon(&c),
            Some(Duration::from_secs(2))
        );
        let host = zenkey_model::heartbeat::Class::Host;
        assert_eq!(
            redeclare_owner_heartbeat_horizon(&c, host),
            Some(Duration::from_secs(4))
        );
    }

    /// #1317: a subscription computes its revision's layout, and with it
    /// the fingerprint of the whole contract, for a collection alone: none
    /// for a stream, an event or a state with no horizon above 0, and one
    /// call of [`Consumer::layout`] for a collection, declared here across
    /// a face with its heartbeat's and owner heartbeat's subscribers.
    ///
    /// The count is of that function's calls. A layout computed inside the
    /// model's horizon helpers is not in it, and
    /// `the_consumer_computes_a_layout_in_one_place` holds this module to
    /// calling neither.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_subscription_computes_its_layout_once_and_for_a_collection_alone() {
        let mut c = zenoh::Config::default();
        c.insert_json5("scouting/multicast/enabled", "false")
            .unwrap();
        c.insert_json5("scouting/gossip/enabled", "false").unwrap();
        let session = zenoh::open(c).await.unwrap();
        let contract = layout_contract("\"freshness.v2\", \"link.v1\"");
        let far = zenkey_model::link::FarSide {
            face: "radio".into(),
            reply_timeout_ms: 1000,
            arq: false,
            clocks_agree: false,
            transport: zenkey_model::link::Binding::Zenoh1_10_1.defaults(),
            link_protocols: vec!["tcp".into()],
        };
        let catalog = zenkey_model::catalog::Catalog::new(0).expect("a catalog");
        let consumer = Consumer::for_tool(&session, contract, &["v/a"], &BTreeMap::new())
            .unwrap()
            .with_presence(Presence::Unavailable)
            .with_catalogs([catalog])
            .across(&far);
        let rd = consumer
            .redeclaring()
            .await
            .unwrap()
            .expect("across a face");
        let layouts = || consumer.layouts.load(Ordering::Relaxed);
        let mut subs = Vec::new();
        for resource in ["stream/level", "events/fault", "state/intent", "state/note"] {
            subs.push(consumer.subscribe(resource, |_| {}).await.unwrap());
            assert_eq!(layouts(), 0, "{resource} is no collection");
        }
        let alone = rd.keys().len();
        assert_eq!(alone, 4, "a subscriber each: {:?}", rd.keys());
        for (n, resource) in ["state/status", "state/peer/{peer}"]
            .into_iter()
            .enumerate()
        {
            subs.push(consumer.subscribe(resource, |_| {}).await.unwrap());
            assert_eq!(layouts(), n as u64 + 1, "{resource}: one layout");
        }
        // Each collection declared its own subscriber, its heartbeat's and
        // its class's owner heartbeat's: the two horizons were read.
        assert_eq!(rd.keys().len(), alone + 6, "{:?}", rd.keys());
    }

    /// #1317: [`Consumer::layout`] is the one place this module computes a
    /// heartbeat layout, so its count misses none of the module's own. The
    /// module's text is read, its tests and comments apart: one call of
    /// `heartbeat::Layout::of`, and none of the model's two horizon
    /// helpers, which compute a layout each where [`Followed`] reads the
    /// one in hand.
    ///
    /// What it reads past: line comments are dropped and white space is
    /// taken out, so a call wrapped over two lines counts, and `Layout::of(`
    /// is looked for bare, so one through an import counts. A call in a
    /// block comment would count too, and the module has none. The tests'
    /// opening line is the one mark it needs: where that mark is not found
    /// once, the test says so and reads nothing.
    #[test]
    fn the_consumer_computes_a_layout_in_one_place() {
        const TESTS: &str = "\n#[cfg(test)]\nmod tests {";
        let text = include_str!("consumer.rs");
        assert_eq!(
            text.matches(TESTS).count(),
            1,
            "the line that opens this module's tests is how the code before \
             them is told apart: it must be there once, as `{TESTS}`"
        );
        let (code, _tests) = text.split_once(TESTS).expect("counted above");
        let code: String = code
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .flat_map(|l| l.chars().filter(|c| !c.is_whitespace()))
            .collect();
        assert_eq!(
            code.matches("Layout::of(").count(),
            1,
            "`Consumer::layout` is the one place a layout is computed"
        );
        for helper in [
            "redeclare_heartbeat_horizon(",
            "redeclare_owner_heartbeat_horizon(",
        ] {
            assert!(
                !code.contains(helper),
                "{helper} is called: it computes a layout the counter does not see"
            );
        }
    }

    /// #1317: [`is_collection`] is the model's rule on every standard
    /// contract this crate embeds, beside the test contract above. It
    /// restates [`zenkey_model::heartbeat::Layout::of`]'s membership so that
    /// a subscription to anything else computes no layout, and a rule that
    /// moved in the model alone would leave a collection unfollowed.
    #[test]
    fn a_collection_is_the_models_on_every_standard_contract() {
        use zenkey_model::heartbeat::Layout;
        let (mut collections, mut others) = (0, 0);
        for i in crate::standard::implementations() {
            let c = i.shared_contract();
            let layout = Layout::of(&c);
            for r in &c.resources {
                let name = format!("{}/{}", r.token, r.template);
                let listed = layout.index_of(&name).is_some();
                assert_eq!(is_collection(r), listed, "{name} of {}", c.iface);
                if listed {
                    collections += 1;
                } else {
                    others += 1;
                }
            }
        }
        assert!(
            collections > 0 && others > 0,
            "the standard contracts hold both: {collections} collections, {others} others"
        );
    }
}
