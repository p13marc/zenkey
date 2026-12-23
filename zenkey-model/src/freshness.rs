//! `freshness.v1`: how long a value stays current
//! (`spec/profiles/freshness/v1.md`, #720).
//!
//! The profile's session-free half: the horizon read from a resource's
//! annotations (§2.1–§2.3), and the pure judgement of one observation of a
//! member (§2.5–§2.8), three states and a reason, with the rule that
//! combines several observations (§2.7).
//!
//! ```text
//! horizon(kind, annotations) ─▶ Undeclared │ Ignored │ Invalid │ Never │ Within(ttl)
//! judge(horizon, observation) ─▶ fresh │ stale │ unobservable │ not_asked, + reason
//! combine(judged…)            ─▶ fresh > stale > unobservable > not_asked
//! ```
//!
//! There is no I/O and no clock here. A reader measures what an observation
//! holds (a delivery's age on its monotonic clock, a reply's stamp age
//! against its wall clock, whether that clock is trusted to the delta) and
//! hands it over as values. The owner's re-puts (§2.4) are the runtime's.
//!
//! **A reader's view** ([`View`], #978's F2): the members of one owner's
//! collections for one interface as a reader heard them, and what that
//! owner's heartbeats (core §7.5, [`crate::heartbeat`]) confirmed. A
//! heartbeat whose section's digest is the view's confirms each member it
//! vouches for at its arrival, so [`View::observation`] ages a member from
//! the later of its last put and its last confirmation. `freshness.v2`
//! (`spec/profiles/freshness/v2.md`, #978's F3) adopts the heartbeat: a
//! contract that uses it is confirmed by its owner's heartbeats, never by
//! re-puts ([`uses_v2`]), and its reader's rule is [`View::apply`]'s
//! (`conformance/apply.json`). The judgement is §2.5's, unchanged.
//!
//! **A late delivery** ([`evidence`], #1213; v1 §2.5, v2 §2.5): across a
//! face whose deployment gave its word on the clocks (`link.v2`'s
//! `clocks_agree`), a delivery whose own time is behind the reader's clock
//! by more than ttl plus the delta confirms nothing. The check is
//! one-sided: with no time, a time ahead, or a reader's clock it cannot
//! trust, the delivery confirms by its arrival, as it does with no word.
//! A late put gives a member its value and no confirmation
//! ([`Last::Late`], [`View::put_late`]), and a late heartbeat's section
//! reads [`SectionRead::Late`] ([`View::apply_across`]).
//! `conformance/late.json` pins the check.
//!
//! **A put with no time** (#1213; v2 §2.5): across such a face, a put
//! with no time of a member a heartbeat vouches for is no confirmation
//! either ([`Evidence::confirms_vouched`], [`View::put_unconfirmed`]).
//! Its heartbeat confirms it, read by its time. Until one does, a member
//! with no earlier confirmation is [`Last::Unconfirmed`]: unobservable
//! for one ttl, then stale.

use std::collections::BTreeMap;
use std::fmt;
use std::time::{Duration, SystemTime};

use serde_json::Value;

use crate::authoring::Kind;
use crate::contract::Resource;
use crate::wire::Stamp;

/// The profile's id, as a contract lists it in `uses`.
pub const PROFILE: &str = "freshness.v1";

/// `freshness.v2`'s id (#978's F3): a contract that lists it in `uses` is
/// confirmed by its owner's heartbeats (core §7.5's form 6), one per
/// interface, and its owner re-puts nothing to confirm it (v2 §2.4).
pub const PROFILE_V2: &str = crate::heartbeat::PROFILE;

/// Whether `c` uses `freshness.v2` (v2 §1): its owner confirms its
/// collections by heartbeats, re-puts none of them, and puts them without
/// a Zenoh timestamp, its replies carrying each member's last confirmation
/// (core §4.3's table, row 1). A contract listing both texts is read
/// under v2.
#[must_use]
pub fn uses_v2(c: &crate::contract::Contract) -> bool {
    c.uses.iter().any(|u| u.to_string() == PROFILE_V2)
}

/// The profile's name, as an annotation key's prefix carries it.
pub const NAME: &str = "freshness";

/// The one annotation key (§4).
pub const TTL_S: &str = "freshness.ttl_s";

/// The published vocabulary (§4): the keys under `freshness.`, which W105
/// reads in place of core Appendix D's interim row (core 0.21).
pub const VOCABULARY: &[&str] = &["ttl_s"];

/// The largest horizon, in seconds: 2^53−1, the canonical domain's bound
/// (§2.1, core §9.5).
pub const MAX_TTL_S: u64 = (1 << 53) - 1;

/// The HLC's maximum delta unless the deployment configures another (core
/// §4.1): what a GET reader's trusted clock is trusted to (§2.6).
pub const DEFAULT_DELTA: Duration = Duration::from_millis(500);

/// A resource's staleness horizon, read from its resolved annotations
/// (§2.1–§2.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Horizon {
    /// No `freshness.ttl_s`: freshness is not asked (§2.3).
    Undeclared,
    /// A horizon on an event or an operation, which have no freshness
    /// (§2.2): ignored.
    Ignored,
    /// A `freshness.ttl_s` that is not a horizon (§2.1), as JSON text: the
    /// resource's freshness is unobservable.
    Invalid(String),
    /// `0`: never stale (§2.3).
    Never,
    /// A horizon above 0.
    Within(Duration),
}

impl Horizon {
    /// The horizon, when it is one above 0.
    #[must_use]
    pub fn ttl(&self) -> Option<Duration> {
        match self {
            Self::Within(t) => Some(*t),
            _ => None,
        }
    }

    /// The owner's bound between two puts of a member (§2.4): ttl/2, when
    /// the horizon is above 0.
    #[must_use]
    pub fn refresh_bound(&self) -> Option<Duration> {
        self.ttl().map(|t| t / 2)
    }
}

impl fmt::Display for Horizon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Undeclared => f.write_str("no horizon"),
            Self::Ignored => f.write_str("a horizon this kind ignores"),
            Self::Invalid(v) => write!(f, "{v}, not a horizon"),
            Self::Never => f.write_str("ttl_s = 0, never stale"),
            Self::Within(t) => write!(f, "ttl_s = {}", t.as_secs()),
        }
    }
}

/// Reads the horizon of a resource of `kind` from its resolved annotations
/// (§2.1, §2.2): `[defaults]`, then `[defaults.<kind>]`, then its own, as
/// the contract model merges them (core §9.3).
#[must_use]
pub fn horizon(kind: Kind, annotations: &BTreeMap<String, Value>) -> Horizon {
    let Some(v) = annotations.get(TTL_S) else {
        return Horizon::Undeclared;
    };
    if matches!(kind, Kind::Event | Kind::Operation) {
        return Horizon::Ignored;
    }
    match seconds(v) {
        Some(0) => Horizon::Never,
        Some(n) => Horizon::Within(Duration::from_secs(n)),
        None => Horizon::Invalid(v.to_string()),
    }
}

/// [`horizon`] of a resource of a contract.
#[must_use]
pub fn horizon_of(r: &Resource) -> Horizon {
    horizon(r.kind, &r.annotations)
}

/// A whole number of seconds from 0 to 2^53−1, or `None` (§2.1). An
/// integral float is that integer, as the canonical form writes it: `60.0`
/// is 60, and `-0.0` is 0.
fn seconds(v: &Value) -> Option<u64> {
    let n = v.as_number()?;
    if let Some(u) = n.as_u64() {
        return (u <= MAX_TTL_S).then_some(u);
    }
    if n.is_i64() {
        return None;
    }
    let f = n.as_f64()?;
    // `-0.0 >= 0.0` holds: JCS writes it `0`.
    let max = MAX_TTL_S as f64;
    (f.is_finite() && f.fract() == 0.0 && f >= 0.0 && f <= max).then_some(f as u64)
}

/// A reply stamp's age at the instant a reader judges it: its clock minus
/// the stamp's time, negative when the stamp is ahead of the reader's clock
/// (§2.6). Nanoseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StampAge(i128);

impl StampAge {
    /// The age at `now` of a stamp whose time is `stamp`.
    #[must_use]
    pub fn between(stamp: SystemTime, now: SystemTime) -> Self {
        match now.duration_since(stamp) {
            Ok(d) => Self::behind(d),
            Err(e) => Self::ahead(e.duration()),
        }
    }

    /// A stamp `d` before the reader's clock.
    #[must_use]
    pub fn behind(d: Duration) -> Self {
        Self(d.as_nanos() as i128)
    }

    /// A stamp `d` ahead of the reader's clock.
    #[must_use]
    pub fn ahead(d: Duration) -> Self {
        Self(-(d.as_nanos() as i128))
    }

    /// Seconds, rounded to the nanosecond: how the fixtures write it.
    #[must_use]
    pub fn from_secs_f64(s: f64) -> Self {
        Self((s * 1e9).round() as i128)
    }

    #[must_use]
    pub fn as_secs_f64(self) -> f64 {
        self.0 as f64 / 1e9
    }

    /// Nanoseconds, negative when the stamp is ahead.
    #[must_use]
    pub fn nanos(self) -> i128 {
        self.0
    }
}

/// Whether a GET reader trusts its clock against the clock that stamped a
/// reply (§2.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockTrust {
    /// The two agree within `delta`: on the deployment's word, or measured.
    Trusted { delta: Duration },
    /// No ground to trust them: a reply's age is unobservable.
    Untrusted,
}

/// What a reader measured of one stamping clock during a reading (§2.6,
/// ground 2, 0.2): the offset closest to its own clock, since transit only
/// adds to an offset, and the offset furthest ahead, since a stamp ahead of
/// the reader's clock by more than the delta proves the clocks disagree
/// whatever the transit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockMeasure {
    closest: StampAge,
    most_ahead: StampAge,
}

impl ClockMeasure {
    /// A first measurement.
    #[must_use]
    pub fn new(offset: StampAge) -> Self {
        Self {
            closest: offset,
            most_ahead: offset,
        }
    }

    /// Another live put's offset, in the same reading.
    pub fn record(&mut self, offset: StampAge) {
        if offset.nanos().unsigned_abs() < self.closest.nanos().unsigned_abs() {
            self.closest = offset;
        }
        if offset < self.most_ahead {
            self.most_ahead = offset;
        }
    }

    /// Two readers' measurements of one clock, as one reading's.
    #[must_use]
    pub fn merge(mut self, other: Self) -> Self {
        self.record(other.closest);
        self.record(other.most_ahead);
        self
    }

    /// The offset closest to the reader's clock.
    #[must_use]
    pub fn closest(&self) -> StampAge {
        self.closest
    }

    /// The offset furthest ahead (the most negative).
    #[must_use]
    pub fn most_ahead(&self) -> StampAge {
        self.most_ahead
    }

    /// §2.6, ground 2 (0.2): trusted when the closest offset is within
    /// `delta`, and no stamp was ahead by more than `delta`.
    #[must_use]
    pub fn trust(&self, delta: Duration) -> ClockTrust {
        let d = delta.as_nanos() as i128;
        if self.closest.nanos().unsigned_abs() <= delta.as_nanos() && self.most_ahead.nanos() >= -d
        {
            ClockTrust::Trusted { delta }
        } else {
            ClockTrust::Untrusted
        }
    }
}

impl ClockTrust {
    /// §2.6, ground 2 (0.2), over a reading's measurements of one clock:
    /// untrusted when there are none.
    #[must_use]
    pub fn from_offsets(offsets: impl IntoIterator<Item = StampAge>, delta: Duration) -> Self {
        let mut it = offsets.into_iter();
        let Some(first) = it.next() else {
            return Self::Untrusted;
        };
        let mut m = ClockMeasure::new(first);
        it.for_each(|o| m.record(o));
        m.trust(delta)
    }

    /// §2.6, ground 2: a live put whose stamp was `offset` from the reader's
    /// clock at receipt (the receipt minus the stamp) shows the clocks agree
    /// within `delta` when the offset is within it, either way.
    #[must_use]
    pub fn measured(offset: StampAge, delta: Duration) -> Self {
        if offset.0.unsigned_abs() <= delta.as_nanos() {
            Self::Trusted { delta }
        } else {
            Self::Untrusted
        }
    }
}

/// A subscription's last delivery of a member, and how long ago it arrived
/// on the subscriber's monotonic clock (§2.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Last {
    /// A put (a change or a re-put), or a stream sample: how long ago the
    /// member's last confirmation arrived.
    Put(Duration),
    /// A delete: the member has no value.
    Delete(Duration),
    /// A value, and no confirmation: every delivery of the member was
    /// late, across a face whose deployment gave its word on the clocks
    /// (§2.5, "A late delivery"). It is read as a last delivery older than
    /// ttl: rule 4, stale.
    Late,
    /// A value, and no confirmation yet: across such a face, a put with
    /// no time showed a member that a heartbeat vouches for, and no
    /// heartbeat in time has vouched for it since (`freshness.v2` §2.5,
    /// "A put with no time"). How long ago the first such put arrived. It
    /// is unobservable for one ttl, the wait for a heartbeat, and stale
    /// after.
    Unconfirmed(Duration),
    /// Nothing held of the member, by a subscriber that has forgotten a
    /// delete to bound what it holds (§2.5, "A delete it forgot"): it may
    /// be this member's, so its silence says nothing. Unobservable, at
    /// ttl 0 too.
    Forgotten,
}

/// What a delivery's own time says of it (§2.5, "A late delivery";
/// `freshness.v2` §2.5), the first of these that answers. Only
/// [`Evidence::Late`] refuses the delivery as a confirmation: under every
/// other it confirms by its arrival, as it did before the rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Evidence {
    /// The reader reads across no face whose policy states
    /// `clocks_agree = true`: the time takes no part.
    NoWord,
    /// The resource has no horizon above 0: nothing is late at ttl 0, and
    /// nothing is judged with none.
    NoHorizon,
    /// The delivery carries no instant: no time, the unknown time, or the
    /// ahead time.
    NoTime,
    /// The reader cannot trust its own clock, unknown or held ahead: it
    /// refuses nothing, and counts the delivery apart.
    ClockUntrusted,
    /// Its time is behind the reader's clock by more than ttl plus the
    /// tolerance: it confirms nothing.
    Late,
    /// Its time is behind by that much or less, or ahead.
    InTime,
}

impl Evidence {
    /// `conformance/late.json`'s token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NoWord => "no_word",
            Self::NoHorizon => "no_horizon",
            Self::NoTime => "no_time",
            Self::ClockUntrusted => "clock_untrusted",
            Self::Late => "late",
            Self::InTime => "in_time",
        }
    }

    /// Whether the delivery confirms by its arrival: every reading but
    /// [`Evidence::Late`].
    #[must_use]
    pub const fn confirms(self) -> bool {
        !matches!(self, Self::Late)
    }

    /// Whether the delivery confirms a member that a heartbeat vouches
    /// for, one of a collection its reader follows (`freshness.v2` §2.5,
    /// "A put with no time"): not [`Evidence::Late`], and not
    /// [`Evidence::NoTime`] either. Across a face that holds traffic, a
    /// put with no time says nothing of when it was written, and the
    /// member's heartbeat does.
    #[must_use]
    pub const fn confirms_vouched(self) -> bool {
        !matches!(self, Self::Late | Self::NoTime)
    }
}

impl fmt::Display for Evidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Reads a delivery's own time (§2.5, "A late delivery").
/// - `word`: whether the reader reads across a face whose policy states
///   `clocks_agree = true` (`link.v2` §2.22).
/// - `h`: the horizon of the resource the delivery would confirm a member
///   of.
/// - `time_ms`: the instant the delivery carries, in milliseconds since
///   the Unix epoch; `None` for none, the unknown time or the ahead time.
/// - `clock`: the reader's clock at the delivery's arrival, as
///   [`crate::deadline::Clock`] reads an owner's (core §5.1).
/// - `tolerance_ms`: the delta ([`crate::deadline::TOLERANCE_MS`]).
///
/// Late is `clock − time > ttl + tolerance`, in whole milliseconds. A
/// time ahead of the clock is never late.
#[must_use]
pub fn evidence(
    word: bool,
    h: &Horizon,
    time_ms: Option<i128>,
    clock: crate::deadline::Clock,
    tolerance_ms: u64,
) -> Evidence {
    if !word {
        return Evidence::NoWord;
    }
    let Some(ttl) = h.ttl() else {
        return Evidence::NoHorizon;
    };
    let Some(time) = time_ms else {
        return Evidence::NoTime;
    };
    let crate::deadline::Clock::At(now) = clock else {
        return Evidence::ClockUntrusted;
    };
    let bound = i128::try_from(ttl.as_millis())
        .unwrap_or(i128::MAX)
        .saturating_add(i128::from(tolerance_ms));
    if now.saturating_sub(time) > bound {
        Evidence::Late
    } else {
        Evidence::InTime
    }
}

/// A reader across a face whose policy states `clocks_agree = true`
/// (`link.v2` §2.22), as it reads the time of one heartbeat, or of one put
/// (`freshness.v2` §2.5, "A late heartbeat" and "A put with no time").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Across {
    /// The reader's clock at the arrival of what it reads.
    pub clock: crate::deadline::Clock,
    /// The deployment epoch the reader counts a heartbeat's time from, in
    /// seconds (core §8.6): its catalog's, or 0 with none.
    pub epoch: i64,
    /// The clock tolerance in milliseconds: the delta.
    pub tolerance_ms: u64,
}

impl Across {
    /// A reader whose clock reads `clock`, times counted from `epoch`, at
    /// the default tolerance, [`DEFAULT_DELTA`]. A put's Zenoh timestamp
    /// counts from the Unix epoch, 0, whatever its owner's catalog says.
    #[must_use]
    pub fn at(clock: crate::deadline::Clock, epoch: i64) -> Self {
        Self {
            clock,
            epoch,
            tolerance_ms: u64::try_from(DEFAULT_DELTA.as_millis()).unwrap_or(u64::MAX),
        }
    }

    /// What a heartbeat's `time` says of a collection whose horizon is
    /// `ttl`.
    ///
    /// A layout's collections each have a horizon above 0
    /// ([`crate::heartbeat::Layout::of`] takes no other), so the views
    /// never pass a zero `ttl`. One passed all the same is read as ttl 0
    /// is: nothing is late (v1 §2.5, "Where nothing is late").
    #[must_use]
    pub fn evidence(&self, time: crate::heartbeat::Time, ttl: Duration) -> Evidence {
        self.of_time(time.unix_ms(self.epoch), ttl)
    }

    /// What a put's own time says of a member whose horizon is `ttl`: its
    /// Zenoh timestamp, in milliseconds since the Unix epoch, `None` for a
    /// put that carries none.
    #[must_use]
    pub fn of_time(&self, time_ms: Option<i128>, ttl: Duration) -> Evidence {
        let horizon = if ttl.is_zero() {
            Horizon::Never
        } else {
            Horizon::Within(ttl)
        };
        evidence(true, &horizon, time_ms, self.clock, self.tolerance_ms)
    }
}

/// The owner's reply for a member (§2.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    /// A value, with its stamp's age at the instant of judgement, or `None`
    /// when the reply carries no stamp (which breaks core S2).
    Put { stamp_age: Option<StampAge> },
    /// A `reply_del`: the member is deleted.
    Delete,
}

/// One observation of one member, as a reader made it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Observation {
    /// A subscription (§2.5): its last delivery of the member, how long it
    /// has listened since it was declared, and whether it lost deliveries
    /// (`complete` is false when it did).
    Subscribed {
        last: Option<Last>,
        listened: Duration,
        complete: bool,
    },
    /// A GET to the owner (§2.6): its reply for the member, or `None` when
    /// none came within the timeout, and the reader's trust in its clock
    /// against the reply's stamp.
    Got {
        reply: Option<Reply>,
        clock: ClockTrust,
    },
    /// An archive's answer: last-known, never current (§2.8).
    Archived,
}

/// What a GET reader read of one member from its collection's snapshot
/// (`freshness.v2` §2.6, text 0.7; core §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// The snapshot lists the member neither live nor as a tombstone.
    Omitted,
    /// A tombstone: a `reply_del`.
    Tombstone,
    /// A live entry, with its confirmation's age at the instant of
    /// judgement: the snapshot's time for confirmation 1, the entry's conf
    /// for 2. `None` for confirmation 0, or a time that is unknown: no
    /// stamp.
    Live { stamp_age: Option<StampAge> },
}

impl Observation {
    /// A snapshot's `entry` of one member as a GET's observation (v2 §2.6):
    /// an entry is judged as a reply, its confirmation's time as the stamp,
    /// under the reader's trust in the owner's `clock`, which built the
    /// snapshot. A member a `complete` snapshot omits is deleted, by core
    /// §4.2's omission rule, and one an incomplete snapshot omits is
    /// silent.
    #[must_use]
    pub fn of_entry(complete: bool, entry: Entry, clock: ClockTrust) -> Observation {
        let reply = match entry {
            Entry::Omitted if !complete => None,
            Entry::Omitted | Entry::Tombstone => Some(Reply::Delete),
            Entry::Live { stamp_age } => Some(Reply::Put { stamp_age }),
        };
        Observation::Got { reply, clock }
    }
}

/// The answer to "is this member's value fresh?" (§5). Stale is the
/// finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Verdict {
    Fresh,
    Stale,
    /// The question was put, and the observation could not answer it.
    Unobservable,
    /// Nobody put the question, or its premise does not hold (the reason
    /// says which).
    NotAsked,
}

impl Verdict {
    /// The fixture's token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::Stale => "stale",
            Self::Unobservable => "unobservable",
            Self::NotAsked => "not_asked",
        }
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a verdict is what it is: the fixture's reason class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reason {
    /// Fresh: confirmed within the horizon (§2.5, §2.6).
    WithinHorizon,
    /// Fresh: ttl 0 (§2.3).
    NeverStale,
    /// Stale: the last confirmation is older than the horizon.
    BeyondHorizon,
    /// Stale: nothing delivered while listening longer than the horizon.
    NoDelivery,
    /// Unobservable: the `freshness.ttl_s` is not a horizon (§2.1).
    NotAHorizon,
    /// Unobservable: nothing delivered, and listened the horizon or less.
    ListenedTooShort,
    /// Unobservable: deliveries were lost, and none fresh arrived, or the
    /// subscriber forgot a delete that may be the member's
    /// ([`Last::Forgotten`]).
    Incomplete,
    /// Unobservable: the GET drew no reply for the member.
    Silent,
    /// Unobservable: the reply carries no stamp.
    NoStamp,
    /// Unobservable: the reader's clock is not trusted to the delta.
    ClockUntrusted,
    /// Unobservable: the stamp is ahead of the reader's clock beyond the
    /// delta.
    ClockDisagrees,
    /// Unobservable: the age is within the delta of the horizon.
    NearHorizon,
    /// Unobservable: no observation to judge.
    NoObservation,
    /// Unobservable: a value no confirmation has followed yet, within one
    /// ttl of its arrival ([`Last::Unconfirmed`]).
    Unconfirmed,
    /// Not asked: no horizon (§2.3).
    NoHorizon,
    /// Not this profile's: an event or an operation (§2.2).
    Kind,
    /// Not asked: an archive's last-known value (§2.8).
    LastKnown,
    /// Not this profile's: the member is deleted.
    Deleted,
}

impl Reason {
    /// The fixture's token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WithinHorizon => "within_horizon",
            Self::NeverStale => "never_stale",
            Self::BeyondHorizon => "beyond_horizon",
            Self::NoDelivery => "no_delivery",
            Self::NotAHorizon => "not_a_horizon",
            Self::ListenedTooShort => "listened_too_short",
            Self::Incomplete => "incomplete",
            Self::Silent => "silent",
            Self::NoStamp => "no_stamp",
            Self::ClockUntrusted => "clock_untrusted",
            Self::ClockDisagrees => "clock_disagrees",
            Self::NearHorizon => "near_horizon",
            Self::NoObservation => "no_observation",
            Self::Unconfirmed => "unconfirmed",
            Self::NoHorizon => "no_horizon",
            Self::Kind => "kind",
            Self::LastKnown => "last_known",
            Self::Deleted => "deleted",
        }
    }

    /// The reason in words, for a tool's message.
    #[must_use]
    pub fn says(self) -> &'static str {
        match self {
            Self::WithinHorizon => "confirmed within its horizon",
            Self::NeverStale => "ttl_s = 0, never stale",
            Self::BeyondHorizon => "not confirmed within its horizon",
            Self::NoDelivery => "nothing delivered for longer than its horizon",
            Self::NotAHorizon => "its freshness.ttl_s is not a horizon",
            Self::ListenedTooShort => {
                "nothing delivered, and not listened to for longer than its horizon"
            }
            Self::Incomplete => "deliveries were lost, and none within the horizon arrived",
            Self::Silent => "no value was read",
            Self::NoStamp => "the reply carries no stamp",
            Self::ClockUntrusted => {
                "this reader's clock is not trusted to the HLC delta against the stamping clock"
            }
            Self::ClockDisagrees => "the stamp is ahead of this reader's clock beyond the delta",
            Self::NearHorizon => "the age is within the delta of the horizon",
            Self::NoObservation => "nothing was observed",
            Self::Unconfirmed => {
                "its value arrived with no time across a face that holds traffic, and no \
                 heartbeat has vouched for it yet"
            }
            Self::NoHorizon => "no freshness.ttl_s, so freshness is not asked",
            Self::Kind => "an event or an operation has no freshness",
            Self::LastKnown => "an archive's last-known value is never current",
            Self::Deleted => "deleted, so no value",
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A verdict and its reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Judged {
    pub verdict: Verdict,
    pub reason: Reason,
}

impl Judged {
    const fn new(verdict: Verdict, reason: Reason) -> Self {
        Self { verdict, reason }
    }
}

/// Judges one observation of a member of a resource whose horizon is `h`,
/// by the order of §2.7: the horizon (§2.3, §2.2), an archive (§2.8), a
/// value that is no horizon (§2.1), then the observation (§2.5, §2.6).
#[must_use]
pub fn judge(h: &Horizon, o: &Observation) -> Judged {
    use Reason as R;
    use Verdict as V;
    match h {
        Horizon::Undeclared => return Judged::new(V::NotAsked, R::NoHorizon),
        Horizon::Ignored => return Judged::new(V::NotAsked, R::Kind),
        _ => {}
    }
    if matches!(o, Observation::Archived) {
        return Judged::new(V::NotAsked, R::LastKnown);
    }
    let ttl = match h {
        Horizon::Invalid(_) => return Judged::new(V::Unobservable, R::NotAHorizon),
        Horizon::Never => None,
        Horizon::Within(t) => Some(*t),
        Horizon::Undeclared | Horizon::Ignored => unreachable!("returned above"),
    };
    match (*o, ttl) {
        (Observation::Archived, _) => unreachable!("returned above"),
        // §2.5.
        (
            Observation::Subscribed {
                last: Some(Last::Delete(_)),
                ..
            },
            _,
        ) => Judged::new(V::NotAsked, R::Deleted),
        // Before the ttl-0 line: the member may be a deleted one.
        (
            Observation::Subscribed {
                last: Some(Last::Forgotten),
                ..
            },
            _,
        ) => Judged::new(V::Unobservable, R::Incomplete),
        (Observation::Subscribed { .. }, None) => Judged::new(V::Fresh, R::NeverStale),
        (
            Observation::Subscribed {
                last,
                listened,
                complete,
            },
            Some(ttl),
        ) => match last {
            Some(Last::Put(a)) if a <= ttl => Judged::new(V::Fresh, R::WithinHorizon),
            _ if !complete => Judged::new(V::Unobservable, R::Incomplete),
            // v2 §2.5, "A put with no time": the wait for a heartbeat.
            Some(Last::Unconfirmed(a)) if a <= ttl => Judged::new(V::Unobservable, R::Unconfirmed),
            Some(_) => Judged::new(V::Stale, R::BeyondHorizon),
            None if listened > ttl => Judged::new(V::Stale, R::NoDelivery),
            None => Judged::new(V::Unobservable, R::ListenedTooShort),
        },
        // §2.6.
        (Observation::Got { reply: None, .. }, _) => Judged::new(V::Unobservable, R::Silent),
        (
            Observation::Got {
                reply: Some(Reply::Delete),
                ..
            },
            _,
        ) => Judged::new(V::NotAsked, R::Deleted),
        (Observation::Got { .. }, None) => Judged::new(V::Fresh, R::NeverStale),
        (
            Observation::Got {
                reply: Some(Reply::Put { stamp_age }),
                clock,
            },
            Some(ttl),
        ) => {
            let Some(age) = stamp_age else {
                return Judged::new(V::Unobservable, R::NoStamp);
            };
            let ClockTrust::Trusted { delta } = clock else {
                return Judged::new(V::Unobservable, R::ClockUntrusted);
            };
            let (a, t, d) = (age.0, ttl.as_nanos() as i128, delta.as_nanos() as i128);
            if a < -d {
                Judged::new(V::Unobservable, R::ClockDisagrees)
            } else if a + d <= t {
                Judged::new(V::Fresh, R::WithinHorizon)
            } else if a - d > t {
                Judged::new(V::Stale, R::BeyondHorizon)
            } else {
                Judged::new(V::Unobservable, R::NearHorizon)
            }
        }
    }
}

/// Combines the verdicts of several observations of one member (§2.7):
/// fresh when any is fresh, else stale when any is, else unobservable when
/// any is, else not asked. Among equal verdicts the first one's reason
/// stands. No observation at all is unobservable.
#[must_use]
pub fn combine(judged: impl IntoIterator<Item = Judged>) -> Judged {
    let rank = |v: Verdict| match v {
        Verdict::Fresh => 0,
        Verdict::Stale => 1,
        Verdict::Unobservable => 2,
        Verdict::NotAsked => 3,
    };
    judged
        .into_iter()
        .fold(None, |best: Option<Judged>, j| match best {
            Some(b) if rank(b.verdict) <= rank(j.verdict) => Some(b),
            _ => Some(j),
        })
        .unwrap_or(Judged::new(Verdict::Unobservable, Reason::NoObservation))
}

/// [`judge`] each observation, then [`combine`] them. With no observation,
/// §2.7's steps that need none still answer (0.2): no horizon is not
/// asked, an event or operation is not this profile's, a value that is no
/// horizon is unobservable; only a member with a horizon is unobservable
/// for want of an observation.
#[must_use]
pub fn judge_all(h: &Horizon, observations: &[Observation]) -> Judged {
    if observations.is_empty() {
        return match h {
            Horizon::Undeclared => Judged::new(Verdict::NotAsked, Reason::NoHorizon),
            Horizon::Ignored => Judged::new(Verdict::NotAsked, Reason::Kind),
            Horizon::Invalid(_) => Judged::new(Verdict::Unobservable, Reason::NotAHorizon),
            Horizon::Never | Horizon::Within(_) => {
                Judged::new(Verdict::Unobservable, Reason::NoObservation)
            }
        };
    }
    combine(observations.iter().map(|o| judge(h, o)))
}

// --- #978's F2: a reader's view, as heartbeats confirm it ----------------------

/// An instant on a reader's monotonic clock, as a [`View`] keeps it: a
/// delivery's or a heartbeat's arrival.
pub trait Arrival: Copy + Ord {
    /// The time from `earlier` to this instant, zero when `earlier` is
    /// later.
    fn since(self, earlier: Self) -> Duration;
}

impl Arrival for std::time::Instant {
    fn since(self, earlier: Self) -> Duration {
        self.saturating_duration_since(earlier)
    }
}

impl Arrival for crate::timing::Mono {
    fn since(self, earlier: Self) -> Duration {
        self.saturating_since(earlier)
    }
}

/// How a delivery reached its reader, as it counts for the member's age
/// (§2.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrived {
    /// A put in time, or one read under no face's word: a confirmation.
    Put,
    /// A put that arrived late (v1 §2.5): no confirmation.
    Late,
    /// A put that carried no time, across a face on the deployment's word,
    /// of a member whose heartbeat its reader follows (v2 §2.5): no
    /// confirmation either.
    NoTime,
    Delete,
}

impl Arrived {
    /// A put whose own time was read as `read`, of a member whose
    /// heartbeat the reader follows when `followed`: a put with no time is
    /// refused only there, since no heartbeat vouches for another (v2 §2.5,
    /// "A collection it does not follow").
    #[must_use]
    pub const fn put(read: Evidence, followed: bool) -> Self {
        match read {
            Evidence::Late => Self::Late,
            Evidence::NoTime if followed => Self::NoTime,
            _ => Self::Put,
        }
    }

    /// Whether the member's age restarts at its arrival.
    #[must_use]
    pub const fn restarts(self) -> bool {
        matches!(self, Self::Put | Self::Delete)
    }
}

/// One member's deliveries, as its reader ages them (§2.5): what its last
/// delivery was, and where its age runs from. The rule of a late put and
/// of a put with no time lives here alone, for a [`View`], a subscription
/// and a tool's book alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delivered<T> {
    at: T,
    deleted: bool,
    confirmed: Option<T>,
    waiting: Option<T>,
}

impl<T: Arrival> Delivered<T> {
    /// The member's deliveries once one more arrived, `how` at `at`, after
    /// those of `held`.
    ///
    /// A put that is no confirmation restarts no age: the last confirmation
    /// of the value held live before it stands, a delivery's or `vouched`,
    /// the last heartbeat that vouched for that value. With none, a put
    /// with no time starts the wait for a heartbeat, from the first such
    /// put, and a late one changes nothing of it.
    #[must_use]
    pub fn next(held: Option<Self>, how: Arrived, vouched: Option<T>, at: T) -> Self {
        let live = held.filter(|h| !h.deleted);
        let confirmed = if how.restarts() {
            Some(at)
        } else {
            later(live.and_then(|h| h.confirmed), vouched)
        };
        let waiting = match how {
            _ if confirmed.is_some() => None,
            Arrived::NoTime => live.and_then(|h| h.waiting).or(Some(at)),
            _ => live.and_then(|h| h.waiting),
        };
        Self {
            at,
            deleted: how == Arrived::Delete,
            confirmed,
            waiting,
        }
    }

    /// The last delivery's arrival.
    #[must_use]
    pub fn at(&self) -> T {
        self.at
    }

    /// Whether the last delivery was a delete.
    #[must_use]
    pub fn deleted(&self) -> bool {
        self.deleted
    }

    /// What the deliveries alone say at `now`, no heartbeat counted.
    #[must_use]
    pub fn last(&self, now: T) -> Last {
        self.last_with(None, now)
    }

    /// [`Delivered::last`], the last heartbeat that vouched for the value
    /// since its last delivery counted.
    fn last_with(&self, vouched: Option<T>, now: T) -> Last {
        if self.deleted {
            return Last::Delete(now.since(self.at));
        }
        match (later(self.confirmed, vouched), self.waiting) {
            (Some(c), _) => Last::Put(now.since(c)),
            // A put with no time showed its value, and nothing has
            // confirmed it yet (v2 §2.5).
            (None, Some(w)) => Last::Unconfirmed(now.since(w)),
            // Only late deliveries showed its value (v1 §2.5).
            (None, None) => Last::Late,
        }
    }
}

/// The later of two instants, either of which may be missing.
fn later<T: Ord>(a: Option<T>, b: Option<T>) -> Option<T> {
    a.max(b)
}

/// One member as a [`View`] holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Held<T> {
    collection: usize,
    /// The last mutation's in-band stamp; `None` for a put that carried
    /// none, which no digest can count, and for a delete.
    stamp: Option<Stamp>,
    /// Its mutations, as they age it.
    seen: Delivered<T>,
    /// The last heartbeat that vouched for it, since its last mutation.
    confirmed: Option<T>,
}

impl<T: Arrival> Held<T> {
    /// Its last confirmation: the later of where its age runs from and
    /// the last heartbeat that vouched for it.
    fn last_confirmation(&self) -> Option<T> {
        later(self.seen.confirmed, self.confirmed)
    }
}

/// What one section of a heartbeat did to the [`View`] (#978's design
/// §1.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SectionRead {
    /// The view does not follow the collection: nothing read.
    NotFollowed,
    /// In a group of an owner heartbeat, a followed collection that is not
    /// of the key's class: not read, whatever its map bit says (v2 §2.5).
    /// A heartbeat's own section is never this.
    OtherClass,
    /// Across a face whose deployment gave its word on the clocks, the
    /// heartbeat's time is behind the reader's clock by more than the
    /// collection's ttl plus the delta: nothing confirmed there, and no
    /// count of divergences moved (v2 §2.5, "A late heartbeat").
    Late,
    /// Its map bit is 0: nothing confirmed there.
    Absent,
    /// The digest, or the live count, is not the view's: nothing
    /// confirmed in the collection.
    Diverged,
    /// The digest is the view's: each member vouched for is confirmed at
    /// the heartbeat's arrival, these keys in key order.
    Confirmed(Vec<String>),
}

impl SectionRead {
    /// `not_followed`, `other_class`, `late`, `absent`, `diverged` or
    /// `confirmed`.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NotFollowed => "not_followed",
            Self::OtherClass => "other_class",
            Self::Late => "late",
            Self::Absent => "absent",
            Self::Diverged => "diverged",
            Self::Confirmed(_) => "confirmed",
        }
    }
}

/// What a heartbeat did to the [`View`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Applied {
    /// CH's tag is not the revision the view holds: nothing confirmed.
    Revision,
    /// The body was refused (core §7.5): nothing confirmed.
    Refused(crate::heartbeat::BodyRefusal),
    /// Its key's seq is not after the last heartbeat's, within one run:
    /// nothing confirmed, nothing counted.
    Older,
    /// Read, each collection's section in map order. `gap` says the key's
    /// seqs skipped since the last heartbeat: one or more were lost.
    Read {
        gap: bool,
        sections: Vec<SectionRead>,
    },
}

/// One heartbeat key's sequence, as a reader counts it (v2 §2.5): the
/// stamp of the last heartbeat read on the key, and whether that one
/// followed a lost one. A heartbeat key has one, and so has each owner
/// heartbeat key, whatever its groups cover: older and lost are the
/// key's, never an interface's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sequence {
    last: Option<Stamp>,
    gap: bool,
}

/// What [`Sequence::read`] says of a heartbeat that is not older.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sequenced {
    /// Within one run, its seq is not the last read one's plus 1: one or
    /// more were lost.
    pub gap: bool,
    /// It is of another run than the last read one: the sequence starts
    /// again. `false` for the first one read.
    pub run: bool,
}

impl Sequence {
    /// A heartbeat about to be read on the key, one core §7.5 did not
    /// refuse: `None` when, within one run, its seq is not after the last
    /// read one's by core §4.3's serial order (`older`), which moves
    /// nothing; else the sequence moves to it.
    pub fn read(&mut self, stamp: Stamp) -> Option<Sequenced> {
        let read = match self.last {
            Some(l) if l.run == stamp.run => {
                match crate::seed::Order::Serial.seqs(l.seq, stamp.seq) {
                    Some(std::cmp::Ordering::Greater) => Sequenced {
                        gap: stamp.seq.get().wrapping_sub(l.seq.get())
                            & crate::wire::Seq::MAX.get()
                            != 1,
                        run: false,
                    },
                    _ => return None,
                }
            }
            Some(_) => Sequenced {
                gap: false,
                run: true,
            },
            None => Sequenced {
                gap: false,
                run: false,
            },
        };
        self.last = Some(stamp);
        self.gap = read.gap;
        Some(read)
    }

    /// The last heartbeat read on the key: its stamp.
    #[must_use]
    pub fn last(&self) -> Option<Stamp> {
        self.last
    }

    /// Whether the last heartbeat read on the key followed a lost one.
    #[must_use]
    pub fn gap(&self) -> bool {
        self.gap
    }
}

/// What one group of an owner heartbeat did to a reader's views (v2
/// §2.5's "An owner heartbeat", step 3), the first of these that answers.
/// Only [`GroupRead::Read`] counts toward a collection's divergences in a
/// row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupRead {
    /// Core §8.6 refuses its index (`unknown_catalog`, `unknown_index`),
    /// or, after the two readings below, core §7.5 its sections (`short`,
    /// `code`, `trailing`): the group confirms nothing.
    Refused(crate::heartbeat::GroupRefusal),
    /// The reader follows no collection of the interface its index names:
    /// skipped.
    NotFollowed,
    /// The revision its index names is not the one the reader holds, or
    /// its tag is not that revision's: the group confirms nothing.
    Revision,
    /// Read, each collection of its interface in map order.
    Read(Vec<SectionRead>),
}

/// One group of a read owner heartbeat: its index, the interface the
/// index names where core §8.6 resolved it, and what it did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupApplied {
    pub index: u16,
    pub iface: Option<crate::grammar::IfaceId>,
    pub read: GroupRead,
}

/// What an owner heartbeat did to a reader's [`Views`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnerApplied {
    /// Core §7.5 refuses it whole, before any group's sections are read:
    /// nothing confirmed, nothing counted.
    Refused(crate::heartbeat::OwnerRefusal),
    /// Its key's seq is not after the last read owner heartbeat's on that
    /// key, within one run: nothing confirmed, nothing counted.
    Older,
    /// Read, each group alone, in order. `gap` says the key's seqs skipped
    /// since the last one read on it: one or more were lost, for every
    /// collection the key covers.
    Read {
        gap: bool,
        groups: Vec<GroupApplied>,
    },
}

/// A reader's view of one owner's state for one interface, as its
/// deliveries, its reads and that owner's heartbeats make it (core §7.5's
/// heartbeat; #978's F2). No rule adopts the heartbeat yet, so nothing
/// here changes a [`judge`]: a heartbeat that confirms a member is a
/// confirmation of it, as a put is (§2.5), and [`View::observation`] ages
/// the member from the later of the two.
///
/// - **The members** are each collection's that the reader heard: a put
///   with its in-band stamp, a delete, or a read's answer
///   ([`View::replace`]). A put older than the one held, within one run,
///   is not taken.
/// - **A heartbeat** ([`View::apply`]) confirms, in each collection the
///   view follows ([`View::follow`]), each member vouched for, when the
///   section's digest is the view's and its live count is too. A reader
///   follows only a collection it hears whole: one whose template it
///   subscribes with no parameter bound.
/// - **A divergence** confirms nothing in its collection. After two in a
///   row the collection is due a read ([`View::reread_due`]), whose answer
///   replaces what the view holds.
/// - **A gap** in the heartbeat key's seqs is a heartbeat lost: the
///   view's members are incomplete until one arrives in sequence.
#[derive(Debug, Clone)]
pub struct View<T> {
    layout: crate::heartbeat::Layout,
    follows: Vec<bool>,
    members: BTreeMap<String, Held<T>>,
    diverged: Vec<u32>,
    /// Its heartbeat key's sequence. An owner heartbeat key's is
    /// [`Views`]'s.
    seq: Sequence,
    time: Option<crate::heartbeat::Time>,
    heartbeats: u64,
}

impl<T: Arrival> View<T> {
    /// An empty view of a revision's collections, following none.
    #[must_use]
    pub fn new(layout: crate::heartbeat::Layout) -> Self {
        let n = layout.collections.len();
        Self {
            layout,
            follows: vec![false; n],
            members: BTreeMap::new(),
            diverged: vec![0; n],
            seq: Sequence::default(),
            time: None,
            heartbeats: 0,
        }
    }

    /// The revision's layout.
    #[must_use]
    pub fn layout(&self) -> &crate::heartbeat::Layout {
        &self.layout
    }

    /// Follows the collection at `index`; `false` when there is none.
    pub fn follow(&mut self, index: usize) -> bool {
        match self.follows.get_mut(index) {
            Some(f) => {
                *f = true;
                true
            }
            None => false,
        }
    }

    /// Follows the collection named `<kind token>/<template>`; `false`
    /// when it is none.
    pub fn follow_resource(&mut self, resource: &str) -> bool {
        self.layout
            .index_of(resource)
            .is_some_and(|i| self.follow(i))
    }

    /// Whether it follows any collection.
    #[must_use]
    pub fn follows_any(&self) -> bool {
        self.follows.iter().any(|f| *f)
    }

    /// A put of `key` heard at `at`, with its in-band stamp (`None` when it
    /// carried none). A key of no collection is not held, and a put older
    /// than the one held within one run is not taken.
    pub fn put(&mut self, key: &str, stamp: Option<Stamp>, at: T) {
        self.take(key, stamp, Arrived::Put, at);
    }

    /// A put of `key` heard at `at` that arrived late (v1 §2.5, "A late
    /// delivery"): the view takes its value and its stamp as
    /// [`View::put`] does, so a digest counts it, and it is no
    /// confirmation. The member's age runs on from the confirmation that
    /// stood before it; with none, the member is [`Last::Late`] until a
    /// heartbeat confirms it or a put arrives in time.
    pub fn put_late(&mut self, key: &str, stamp: Option<Stamp>, at: T) {
        self.take(key, stamp, Arrived::Late, at);
    }

    /// A put of `key` heard at `at` that carried no time, by a reader
    /// across a face on the deployment's word (v2 §2.5, "A put with no
    /// time"): the view takes its value and its stamp as [`View::put`]
    /// does, so a digest counts it, and it is no confirmation. The
    /// member's age runs on from the confirmation that stood before it;
    /// with none, the member is [`Last::Unconfirmed`], its wait counted
    /// from the first such put, until a heartbeat in time vouches for it
    /// or a put arrives in time.
    pub fn put_unconfirmed(&mut self, key: &str, stamp: Option<Stamp>, at: T) {
        self.take(key, stamp, Arrived::NoTime, at);
    }

    /// A delete of `key` heard at `at`, with its in-band stamp where its
    /// attachment carried one.
    pub fn delete(&mut self, key: &str, stamp: Option<Stamp>, at: T) {
        self.take(key, stamp, Arrived::Delete, at);
    }

    /// A put or a delete of `key` heard at `at`, `how` it arrived said:
    /// what [`View::put`], [`View::put_late`], [`View::put_unconfirmed`]
    /// and [`View::delete`] each do for one.
    pub fn take(&mut self, key: &str, stamp: Option<Stamp>, how: Arrived, at: T) {
        let Some(k) = crate::heartbeat::base_relative(key) else {
            return;
        };
        let Some(collection) = self.layout.collection_of(k) else {
            return;
        };
        let held = self.members.get(k);
        if let (Some(h), Some(s)) = (held.and_then(|h| h.stamp), stamp)
            && h.run == s.run
            && s.seq <= h.seq
        {
            return;
        }
        let seen = Delivered::next(
            held.map(|h| h.seen),
            how,
            held.and_then(|h| h.confirmed),
            at,
        );
        self.members.insert(
            k.to_owned(),
            Held {
                collection,
                stamp,
                seen,
                confirmed: None,
            },
        );
    }

    /// How a put of `key` arrives, whose own time is `time_ms`
    /// ([`Across::of_time`]), by a reader `across` a face on the
    /// deployment's word: late for its collection's horizon, with no time
    /// where the view follows it (v2 §2.5, "A put with no time"), or in
    /// time. With no `across`, and for a key of no collection, no time is
    /// read.
    #[must_use]
    pub fn arrived(&self, key: &str, time_ms: Option<i128>, across: Option<&Across>) -> Arrived {
        let index = crate::heartbeat::base_relative(key).and_then(|k| self.layout.collection_of(k));
        match (across, index) {
            (Some(a), Some(i)) => Arrived::put(
                a.of_time(time_ms, self.layout.collections[i].ttl),
                self.follows(i),
            ),
            _ => Arrived::Put,
        }
    }

    /// The live members nothing has confirmed: only late puts showed them,
    /// or puts with no time, and no heartbeat has vouched for them since.
    /// None by a reader across no face on the deployment's word.
    pub fn unconfirmed(&self) -> impl Iterator<Item = &str> {
        self.members
            .iter()
            .filter(|(_, h)| !h.seen.deleted && h.last_confirmation().is_none())
            .map(|(k, _)| k.as_str())
    }

    /// Forgets the deletion of `key` heard at `at`, to bound what a reader
    /// holds (v1 §2.5, "A delete it forgot"); `false` where the view holds
    /// another mutation of it, or none. No digest counts a deleted member,
    /// so the view's stands. A put of the same run older than the deletion
    /// is taken once it is forgotten: the digest then diverges, and the
    /// re-read after two divergences drops the member again.
    pub fn forget_deleted(&mut self, key: &str, at: T) -> bool {
        let Some(k) = crate::heartbeat::base_relative(key) else {
            return false;
        };
        let held = (self.members.get(k)).is_some_and(|h| h.seen.deleted && h.seen.at == at);
        if held {
            self.members.remove(k);
        }
        held
    }

    /// A complete read of the collection at `index` (S4's answer, or a
    /// snapshot once #977 lands), at `at`: its live members replace the
    /// view's, a member it left out leaving the view, and the collection
    /// is no longer due a read. A put heard after the read was asked is
    /// the caller's to apply again after it (core §4.2).
    pub fn replace<'k>(
        &mut self,
        index: usize,
        live: impl IntoIterator<Item = (&'k str, Option<Stamp>)>,
        at: T,
    ) {
        self.members.retain(|_, h| h.collection != index);
        for (key, stamp) in live {
            let Some(k) = crate::heartbeat::base_relative(key) else {
                continue;
            };
            if self.layout.collection_of(k) == Some(index) {
                self.members.insert(
                    k.to_owned(),
                    Held {
                        collection: index,
                        stamp,
                        seen: Delivered::next(None, Arrived::Put, None, at),
                        confirmed: None,
                    },
                );
            }
        }
        if let Some(d) = self.diverged.get_mut(index) {
            *d = 0;
        }
    }

    /// A re-read of the collection at `index` (`freshness.v2` §2.5): its
    /// answer, asked at `asked` and arrived at `at`, merged with what the
    /// view heard of the collection from `asked` on, as core §4.2 merges a
    /// late joiner's seed. The answer replaces the collection
    /// ([`View::replace`]); then each member heard live since `asked` is
    /// kept where the answer has none of it, or holds a lower seq of its
    /// run. Across two runs the answer's stands, as core §4.3's consumer
    /// rule accepts another run.
    pub fn reread<'k>(
        &mut self,
        index: usize,
        live: impl IntoIterator<Item = (&'k str, Option<Stamp>)>,
        asked: T,
        at: T,
    ) {
        let heard: Vec<(String, Held<T>)> = self
            .members
            .iter()
            .filter(|(_, h)| h.collection == index && h.seen.at >= asked)
            .map(|(k, h)| (k.clone(), *h))
            .collect();
        self.replace(index, live, at);
        for (k, h) in heard {
            let keep = match self.members.get(&k) {
                None => true,
                Some(answered) => match (h.stamp, answered.stamp) {
                    (Some(mine), Some(theirs)) => mine.run == theirs.run && mine.seq > theirs.seq,
                    _ => false,
                },
            };
            if keep {
                self.members.insert(k, h);
            }
        }
    }

    /// The live members of a collection the view holds, in key order.
    fn live(&self, index: usize) -> impl Iterator<Item = (&String, &Held<T>)> {
        self.members
            .iter()
            .filter(move |(_, h)| h.collection == index && !h.seen.deleted)
    }

    /// The view's digest of a collection: `None` while it holds a live
    /// member whose put carried no in-band stamp, which no digest counts.
    #[must_use]
    pub fn digest(&self, index: usize) -> Option<crate::heartbeat::Digest> {
        let mut d = crate::heartbeat::Digest::EMPTY;
        for (k, h) in self.live(index) {
            d.toggle(k, h.stamp?);
        }
        Some(d)
    }

    /// A heartbeat heard at `at`: CH's tag, its stamp and its body. See
    /// [`View`]'s doc for what it confirms. Its time takes no part: a
    /// reader across no face whose deployment gave its word on the clocks
    /// ([`View::apply_across`] with `None`).
    pub fn apply(&mut self, tag: crate::wire::Tag, stamp: Stamp, body: &[u8], at: T) -> Applied {
        self.apply_across(tag, stamp, body, at, None)
    }

    /// [`View::apply`] by a reader `across` a face whose policy states
    /// `clocks_agree = true` (`link.v2` §2.22; v2 §2.5, "A late
    /// heartbeat"): a followed collection whose ttl plus the delta the
    /// heartbeat's time is behind the reader's clock by more than reads
    /// [`SectionRead::Late`], confirms nothing and moves no count of
    /// divergences. The heartbeat is still a read one: it moves its key's
    /// sequence. With `None` it is [`View::apply`].
    pub fn apply_across(
        &mut self,
        tag: crate::wire::Tag,
        stamp: Stamp,
        body: &[u8],
        at: T,
        across: Option<&Across>,
    ) -> Applied {
        use crate::heartbeat::Heartbeat;
        if tag != self.layout.tag {
            return Applied::Revision;
        }
        let hb = match Heartbeat::parse(body, &self.layout) {
            Ok(hb) => hb,
            Err(r) => return Applied::Refused(r),
        };
        let Some(read) = self.seq.read(stamp) else {
            return Applied::Older;
        };
        self.time = Some(hb.time);
        self.heartbeats += 1;
        let mut sections = Vec::with_capacity(hb.sections.len());
        for (i, section) in hb.sections.iter().enumerate() {
            sections.push(if !self.follows[i] {
                SectionRead::NotFollowed
            } else if self.is_late(i, hb.time, across) {
                SectionRead::Late
            } else {
                self.read_section(i, section.as_ref(), at)
            });
        }
        Applied::Read {
            gap: read.gap,
            sections,
        }
    }

    /// Whether a heartbeat's `time` is late for the collection at `i`, to
    /// a reader `across` a face on the deployment's word (v2 §2.5).
    fn is_late(&self, i: usize, time: crate::heartbeat::Time, across: Option<&Across>) -> bool {
        across.is_some_and(|a| a.evidence(time, self.layout.collections[i].ttl) == Evidence::Late)
    }

    /// One followed collection's section, read against the view (v2 §2.5,
    /// step 4): a map bit of 0 ends a row of divergences, a digest or a
    /// live count that is not the view's adds one, and a section in step
    /// confirms each member it vouches for at `at`.
    fn read_section(
        &mut self,
        i: usize,
        section: Option<&crate::heartbeat::Section>,
        at: T,
    ) -> SectionRead {
        use crate::heartbeat::Members;
        let Some(s) = section else {
            self.diverged[i] = 0;
            return SectionRead::Absent;
        };
        let keys: Vec<String> = self.live(i).map(|(k, _)| k.clone()).collect();
        let same_count = match &s.members {
            Members::One { .. } => keys.len() <= 1,
            m => m.live() == Some(keys.len() as u64),
        };
        if self.digest(i) != Some(s.digest) || !same_count {
            self.diverged[i] = self.diverged[i].saturating_add(1);
            return SectionRead::Diverged;
        }
        self.diverged[i] = 0;
        let vouched: Vec<String> = s
            .members
            .vouched()
            .into_iter()
            .filter_map(|r| keys.get(usize::try_from(r).ok()?).cloned())
            .collect();
        for k in &vouched {
            if let Some(h) = self.members.get_mut(k) {
                h.confirmed = Some(at);
            }
        }
        SectionRead::Confirmed(vouched)
    }

    /// One group of a read owner heartbeat of `class`, heard at `at` (v2
    /// §2.5's "An owner heartbeat", step 3 from "Not followed" on): `entry`
    /// is what core §8.6 read its index as ([`crate::heartbeat::Group::entry`]),
    /// and `time` the owner heartbeat's. The caller has read the owner
    /// heartbeat on its key first ([`Views::apply_owner`] does both): this
    /// moves no sequence.
    ///
    /// - **Not followed:** the entry names another interface, or the view
    ///   follows no collection.
    /// - **Another revision:** the entry's revision is not the view's, or
    ///   the group's tag is not that revision's.
    /// - **Refused:** core §7.5 refuses its sections, parsed whole, the
    ///   other class's too.
    /// - **Read:** each followed collection of `class` as a heartbeat's
    ///   section is read, on the collection's one count of divergences in
    ///   a row; a followed one of the other class is
    ///   [`SectionRead::OtherClass`], unread and uncounted. The group is a
    ///   heartbeat applied ([`View::heartbeats`], [`View::owner_time`])
    ///   only when a section was read: one on the other class's key reads
    ///   none.
    pub fn apply_group(
        &mut self,
        class: crate::heartbeat::Class,
        entry: &crate::catalog::Entry,
        group: &crate::heartbeat::Group,
        time: crate::heartbeat::Time,
        at: T,
    ) -> GroupRead {
        self.apply_group_across(class, entry, group, time, at, None)
    }

    /// [`View::apply_group`] by a reader `across` a face whose policy
    /// states `clocks_agree = true`: a followed collection of `class` for
    /// which the owner heartbeat's time is late reads
    /// [`SectionRead::Late`], as [`View::apply_across`] reads a
    /// heartbeat's. A group whose every section read is late is still a
    /// heartbeat applied.
    pub fn apply_group_across(
        &mut self,
        class: crate::heartbeat::Class,
        entry: &crate::catalog::Entry,
        group: &crate::heartbeat::Group,
        time: crate::heartbeat::Time,
        at: T,
        across: Option<&Across>,
    ) -> GroupRead {
        if entry.iface != self.layout.iface || !self.follows_any() {
            return GroupRead::NotFollowed;
        }
        if entry.contract != self.layout.fingerprint || !group.tag_is(&self.layout) {
            return GroupRead::Revision;
        }
        let read = match group.read(&self.layout) {
            Ok(s) => s,
            Err(r) => return GroupRead::Refused(r),
        };
        let mut sections = Vec::with_capacity(read.len());
        for (i, section) in read.iter().enumerate() {
            sections.push(if !self.follows[i] {
                SectionRead::NotFollowed
            } else if self.layout.collections[i].class != class {
                SectionRead::OtherClass
            } else if self.is_late(i, time, across) {
                SectionRead::Late
            } else {
                self.read_section(i, section.as_ref(), at)
            });
        }
        // v2 §2.5: what counts for a collection is "the groups whose
        // sections were read for its interface, on its own class's key". A
        // group on the other class's key reads no section of the view, so
        // it is no heartbeat applied to it: neither its count nor the
        // owner's time moves (review of #1137).
        if sections
            .iter()
            .any(|s| !matches!(s, SectionRead::NotFollowed | SectionRead::OtherClass))
        {
            self.time = Some(time);
            self.heartbeats += 1;
        }
        GroupRead::Read(sections)
    }

    /// A GET's snapshot vouched for `key`'s live value at `at` (v2 §2.6,
    /// text 0.7; core §7.5's confirmation): kept as a heartbeat's would be,
    /// when it is later than what the view held. A deleted member, or one
    /// the view does not hold, is left as it is.
    pub fn confirm(&mut self, key: &str, at: T) {
        let Some(k) = crate::heartbeat::base_relative(key) else {
            return;
        };
        if let Some(h) = self.members.get_mut(k)
            && !h.seen.deleted
            && h.confirmed.is_none_or(|c| c < at)
        {
            h.confirmed = Some(at);
        }
    }

    /// The last heartbeat that vouched for `key` since its last mutation.
    #[must_use]
    pub fn confirmed(&self, key: &str) -> Option<T> {
        let k = crate::heartbeat::base_relative(key)?;
        self.members.get(k).and_then(|h| h.confirmed)
    }

    /// Where the age of the live member `key` runs from (v1 §2.5): the
    /// later of its last put that arrived in time and the last heartbeat
    /// that vouched for it, a late put keeping the confirmation that stood
    /// before it. `None` for a member the view does not hold, a deleted
    /// one, and one only late puts showed.
    #[must_use]
    pub fn last_confirmation(&self, key: &str) -> Option<T> {
        let k = crate::heartbeat::base_relative(key)?;
        self.members
            .get(k)
            .filter(|h| !h.seen.deleted)
            .and_then(Held::last_confirmation)
    }

    /// The collections due a read: two heartbeats in a row diverged there.
    #[must_use]
    pub fn reread_due(&self) -> Vec<usize> {
        (0..self.diverged.len())
            .filter(|i| self.follows[*i] && self.diverged[*i] >= 2)
            .collect()
    }

    /// Whether the last heartbeat came after a gap in its key's seqs: the
    /// interface's own heartbeat key's. A gap on an owner heartbeat key is
    /// [`Views::gap`]'s.
    #[must_use]
    pub fn gap(&self) -> bool {
        self.seq.gap()
    }

    /// Whether it follows the collection at `index`.
    #[must_use]
    pub fn follows(&self, index: usize) -> bool {
        self.follows.get(index).copied().unwrap_or(false)
    }

    /// The classes of the collections it follows, `link` first: the
    /// provider's owner heartbeat keys a subscriber subscribes to beside
    /// its heartbeat key (v2 §2.5, "Both forms").
    #[must_use]
    pub fn classes(&self) -> Vec<crate::heartbeat::Class> {
        crate::heartbeat::Class::ALL
            .into_iter()
            .filter(|c| {
                self.layout
                    .collections
                    .iter()
                    .zip(&self.follows)
                    .any(|(x, f)| *f && x.class == *c)
            })
            .collect()
    }

    /// The owner's time in the last heartbeat applied, or in the last
    /// owner heartbeat a group of which read a section of a followed
    /// collection.
    #[must_use]
    pub fn owner_time(&self) -> Option<crate::heartbeat::Time> {
        self.time
    }

    /// The last heartbeat applied on the interface's own heartbeat key:
    /// its stamp. An owner heartbeat's is its key's ([`Views::last`]).
    #[must_use]
    pub fn last_heartbeat(&self) -> Option<Stamp> {
        self.seq.last()
    }

    /// How many heartbeats it applied, each group among them that read a
    /// section of a followed collection, on its class's key.
    #[must_use]
    pub fn heartbeats(&self) -> u64 {
        self.heartbeats
    }

    /// `key`'s last confirmation at `now` (§2.5): the later of its last
    /// mutation and the last heartbeat that vouched for it, as a [`Last`];
    /// `None` for a member the view does not hold.
    #[must_use]
    pub fn last(&self, key: &str, now: T) -> Option<Last> {
        let k = crate::heartbeat::base_relative(key)?;
        let h = self.members.get(k)?;
        Some(h.seen.last_with(h.confirmed, now))
    }

    /// `key` as a subscription's observation at `now` (§2.5), the view
    /// standing in for its deliveries: its last confirmation, how long the
    /// subscription has `listened`, and complete when the subscription
    /// lost nothing (`complete`) and no heartbeat was lost.
    #[must_use]
    pub fn observation(
        &self,
        key: &str,
        now: T,
        listened: Duration,
        complete: bool,
    ) -> Observation {
        Observation::Subscribed {
            last: self.last(key, now),
            listened,
            complete: complete && !self.seq.gap(),
        }
    }
}

/// What a reader reads a group's index through (core §8.6): the catalogs
/// it holds, and the one the owner names in its descriptor, `None` where
/// it names none, which refuses every index (`unknown_catalog`).
#[derive(Debug, Clone, Copy)]
pub struct Catalogs<'a> {
    pub held: &'a [crate::catalog::Catalog],
    pub named: Option<crate::catalog::CatalogId>,
}

/// One owner heartbeat key's state, as a reader holds it.
#[derive(Debug, Clone, Default)]
struct ClassKey {
    seq: Sequence,
    /// The interfaces a group on the key has named within the run: whose
    /// collections of the key's class it covers, to this reader.
    named: std::collections::BTreeSet<crate::grammar::IfaceId>,
    read: u64,
}

/// One provider's views as one reader holds them, an interface each, with
/// a [`Sequence`] per owner heartbeat key in front of them (`freshness.v2`
/// §2.5, text 0.9; #1110's H2a). A heartbeat is still its interface's
/// view's ([`Views::view_mut`], [`View::apply`]); an owner heartbeat is
/// read here ([`Views::apply_owner`]), since its sequence is its key's and
/// its groups are several views'.
///
/// - **Older and lost are per key.** Each class's key has one sequence. A
///   gap on it is one owner heartbeat lost for every collection the key
///   covers: those of the key's class, in each interface a group on the
///   key has named within the run ([`Views::lost`]). It says nothing of
///   the other class's key, nor of an interface confirmed by its own
///   heartbeat.
/// - **Divergences are per collection.** A collection has one count, its
///   view's, which a heartbeat's section and a read group's move alike.
/// - **A reader bound to one interface** holds one view here, and reads
///   the other groups as not followed, by their sizes.
#[derive(Debug, Clone)]
pub struct Views<T> {
    views: BTreeMap<crate::grammar::IfaceId, View<T>>,
    keys: BTreeMap<crate::heartbeat::Class, ClassKey>,
}

impl<T> Default for Views<T> {
    fn default() -> Self {
        Self {
            views: BTreeMap::new(),
            keys: BTreeMap::new(),
        }
    }
}

impl<T: Arrival> Views<T> {
    /// No view, and no owner heartbeat read.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Holds `view` as its interface's, in place of any view held for it.
    pub fn insert(&mut self, view: View<T>) -> Option<View<T>> {
        self.views.insert(view.layout().iface.clone(), view)
    }

    /// The view of an interface.
    #[must_use]
    pub fn view(&self, iface: &crate::grammar::IfaceId) -> Option<&View<T>> {
        self.views.get(iface)
    }

    /// The view of an interface, to hear a mutation, a read's answer or
    /// the interface's own heartbeat with.
    pub fn view_mut(&mut self, iface: &crate::grammar::IfaceId) -> Option<&mut View<T>> {
        self.views.get_mut(iface)
    }

    /// The view of the interface a state key is of, namespace in front or
    /// none.
    #[must_use]
    pub fn view_of(&self, key: &str) -> Option<&View<T>> {
        self.views.get(&iface_of(key)?)
    }

    /// As [`Views::view_of`], to change it.
    pub fn view_of_mut(&mut self, key: &str) -> Option<&mut View<T>> {
        self.views.get_mut(&iface_of(key)?)
    }

    /// Every view, in order of its interface.
    pub fn iter(&self) -> impl Iterator<Item = &View<T>> {
        self.views.values()
    }

    /// The classes of the collections the views follow, `link` first: the
    /// provider's owner heartbeat keys to subscribe to (v2 §2.5, "Both
    /// forms").
    #[must_use]
    pub fn classes(&self) -> Vec<crate::heartbeat::Class> {
        crate::heartbeat::Class::ALL
            .into_iter()
            .filter(|c| self.views.values().any(|v| v.classes().contains(c)))
            .collect()
    }

    /// The horizon of the provider's owner heartbeat key of `class`, as
    /// this reader can tell it (core §8.5): the shortest among the
    /// collections of that class in the revisions it holds a view of,
    /// `None` with none. A reader across a face declares the key's
    /// subscription again after two of them of silence.
    #[must_use]
    pub fn class_horizon(&self, class: crate::heartbeat::Class) -> Option<Duration> {
        self.views
            .values()
            .filter_map(|v| v.layout().class_horizon(class))
            .min()
    }

    /// An owner heartbeat heard at `at` on the key of `class`: CH's tag,
    /// its stamp and its body, read through the catalog its owner names
    /// among those the reader holds (`through`), by v2 §2.5's steps.
    ///
    /// 1. **Refused:** core §7.5 refuses it whole.
    /// 2. **Older:** within one run, its seq is not after the last read
    ///    one's on this key.
    /// 3. **Read:** each group alone, in order: no index
    ///    ([`GroupRead::Refused`]), then as its interface's view reads it
    ///    ([`View::apply_group`]), not followed where no view is held for
    ///    the interface. A group that confirms nothing takes nothing from
    ///    the groups beside it.
    ///
    /// One stopped at step 1 or 2 moves neither the key's sequence nor a
    /// count of divergences, and names no interface.
    pub fn apply_owner(
        &mut self,
        class: crate::heartbeat::Class,
        tag: crate::wire::Tag,
        stamp: Stamp,
        body: &[u8],
        through: Catalogs<'_>,
        at: T,
    ) -> OwnerApplied {
        self.apply_owner_across(class, tag, stamp, body, through, at, None)
    }

    /// [`Views::apply_owner`] by a reader `across` a face whose policy
    /// states `clocks_agree = true` (`link.v2` §2.22): each group's
    /// sections read as [`View::apply_group_across`] reads them, a
    /// collection the owner heartbeat's time is late for reading
    /// [`SectionRead::Late`]. The owner heartbeat is still a read one, on
    /// its key's sequence.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_owner_across(
        &mut self,
        class: crate::heartbeat::Class,
        tag: crate::wire::Tag,
        stamp: Stamp,
        body: &[u8],
        through: Catalogs<'_>,
        at: T,
        across: Option<&Across>,
    ) -> OwnerApplied {
        let hb = match crate::heartbeat::OwnerHeartbeat::parse(tag, body) {
            Ok(hb) => hb,
            Err(r) => return OwnerApplied::Refused(r),
        };
        let key = self.keys.entry(class).or_default();
        let Some(read) = key.seq.read(stamp) else {
            return OwnerApplied::Older;
        };
        if read.run {
            // Another run starts the sequence again, and its covered
            // collections with it.
            key.named.clear();
        }
        key.read += 1;
        let mut groups = Vec::with_capacity(hb.groups.len());
        for g in &hb.groups {
            let entry = match g.entry(through.held, through.named) {
                Ok(e) => e,
                Err(r) => {
                    groups.push(GroupApplied {
                        index: g.index,
                        iface: None,
                        read: GroupRead::Refused(r),
                    });
                    continue;
                }
            };
            // A group names an interface once its index is read, whatever
            // becomes of it after.
            key.named.insert(entry.iface.clone());
            let read = match self.views.get_mut(&entry.iface) {
                Some(v) => v.apply_group_across(class, entry, g, hb.time, at, across),
                None => GroupRead::NotFollowed,
            };
            groups.push(GroupApplied {
                index: g.index,
                iface: Some(entry.iface.clone()),
                read,
            });
        }
        OwnerApplied::Read {
            gap: read.gap,
            groups,
        }
    }

    /// Whether the last owner heartbeat read on the key of `class`
    /// followed a gap in that key's seqs; `None` while none was read on
    /// it.
    #[must_use]
    pub fn gap(&self, class: crate::heartbeat::Class) -> Option<bool> {
        let k = self.keys.get(&class)?;
        k.seq.last().map(|_| k.seq.gap())
    }

    /// The last owner heartbeat read on the key of `class`: its stamp.
    #[must_use]
    pub fn last(&self, class: crate::heartbeat::Class) -> Option<Stamp> {
        self.keys.get(&class)?.seq.last()
    }

    /// How many owner heartbeats were read on the key of `class`, whatever
    /// became of their groups.
    #[must_use]
    pub fn owner_heartbeats(&self, class: crate::heartbeat::Class) -> u64 {
        self.keys.get(&class).map_or(0, |k| k.read)
    }

    /// Whether the followed collection at `index` of `iface` is read as a
    /// lost delivery (v1 §2.5 rule 3): its interface's heartbeat key's
    /// last heartbeat followed a gap, or its class's owner heartbeat key's
    /// did and a group on that key has named the interface within the
    /// run. Until one arrives in sequence on that key, or one of another
    /// run does.
    #[must_use]
    pub fn is_lost(&self, iface: &crate::grammar::IfaceId, index: usize) -> bool {
        let Some(v) = self.views.get(iface) else {
            return false;
        };
        if !v.follows(index) {
            return false;
        }
        v.gap()
            || self
                .keys
                .get(&v.layout().collections[index].class)
                .is_some_and(|k| k.seq.gap() && k.named.contains(iface))
    }

    /// Every followed collection read as a lost delivery
    /// ([`Views::is_lost`]), by interface, then in map order.
    #[must_use]
    pub fn lost(&self) -> Vec<(crate::grammar::IfaceId, usize)> {
        self.views
            .iter()
            .flat_map(|(iface, v)| {
                (0..v.layout().collections.len())
                    .filter(|i| self.is_lost(iface, *i))
                    .map(|i| (iface.clone(), i))
            })
            .collect()
    }

    /// `key` as a subscription's observation at `now` (§2.5), as
    /// [`View::observation`], complete only while its collection is read
    /// as no lost delivery on either key that confirms it
    /// ([`Views::is_lost`]). `None` for a key of no view held.
    #[must_use]
    pub fn observation(
        &self,
        key: &str,
        now: T,
        listened: Duration,
        complete: bool,
    ) -> Option<Observation> {
        let v = self.view_of(key)?;
        let lost = crate::heartbeat::base_relative(key)
            .and_then(|k| v.layout().collection_of(k))
            .is_some_and(|i| self.is_lost(&v.layout().iface, i));
        Some(v.observation(key, now, listened, complete && !lost))
    }
}

/// The interface a data key is of, namespace in front or none.
fn iface_of(key: &str) -> Option<crate::grammar::IfaceId> {
    match crate::grammar::parse(crate::heartbeat::base_relative(key)?) {
        Ok(crate::grammar::ZkKey::Data { iface, .. }) => Some(iface),
        _ => None,
    }
}

/// A subscription's last delivery of a member and, where a [`View`]
/// holds it, the last heartbeat that vouched for it: the later is its
/// last confirmation (§2.5). `delivered` is the subscription's own
/// [`Last`]; a delete stays a delete. A member never delivered that a
/// heartbeat confirmed, one a late joiner's read seeded (`freshness.v2`
/// §2.5), is confirmed then.
#[must_use]
pub fn confirmed_last(delivered: Option<Last>, heartbeat: Option<Duration>) -> Option<Last> {
    match (delivered, heartbeat) {
        (Some(Last::Put(a)), Some(h)) => Some(Last::Put(a.min(h))),
        // A value that only late deliveries showed, or puts with no time,
        // is confirmed by the heartbeat that vouches for it.
        (None | Some(Last::Late | Last::Unconfirmed(_) | Last::Forgotten), Some(h)) => {
            Some(Last::Put(h))
        }
        (d, _) => d,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ann(v: Value) -> BTreeMap<String, Value> {
        BTreeMap::from([(TTL_S.to_owned(), v)])
    }

    #[test]
    fn the_horizon_is_a_whole_number_of_seconds() {
        let h = |v: Value| horizon(Kind::State, &ann(v));
        assert_eq!(h(json!(60)), Horizon::Within(Duration::from_secs(60)));
        assert_eq!(h(json!(60.0)), Horizon::Within(Duration::from_secs(60)));
        assert_eq!(h(json!(-0.0)), Horizon::Never);
        assert_eq!(h(json!(0)), Horizon::Never);
        assert!(matches!(h(json!(1.5)), Horizon::Invalid(_)));
        assert!(matches!(h(json!(-1)), Horizon::Invalid(_)));
        assert!(matches!(h(json!(MAX_TTL_S + 1)), Horizon::Invalid(_)));
        assert_eq!(
            horizon(Kind::Event, &ann(json!("x"))),
            Horizon::Ignored,
            "the kind first"
        );
        assert_eq!(horizon(Kind::State, &BTreeMap::new()), Horizon::Undeclared);
        assert_eq!(
            h(json!(61)).refresh_bound(),
            Some(Duration::from_millis(30_500))
        );
    }

    /// v1 §2.5, "A delete it forgot": judged before the ttl-0 line, after
    /// the horizon, and answered by a heartbeat that vouched for the member.
    #[test]
    fn a_forgotten_delete_is_unobservable() {
        let o = Observation::Subscribed {
            last: Some(Last::Forgotten),
            listened: Duration::from_secs(1000),
            complete: true,
        };
        for h in [Horizon::Never, Horizon::Within(Duration::from_secs(1))] {
            let j = judge(&h, &o);
            assert_eq!(
                (j.verdict, j.reason),
                (Verdict::Unobservable, Reason::Incomplete)
            );
        }
        assert_eq!(judge(&Horizon::Undeclared, &o).verdict, Verdict::NotAsked);
        let ago = Duration::from_secs(3);
        assert_eq!(
            confirmed_last(Some(Last::Forgotten), Some(ago)),
            Some(Last::Put(ago))
        );
    }

    /// §2.5, "A late delivery": the readings in the order they answer, and
    /// the bound to the millisecond.
    #[test]
    fn a_deliverys_own_time_is_read_one_sided() {
        use crate::deadline::Clock;
        let h = Horizon::Within(Duration::from_secs(60));
        let now = 1_800_000_000_000_i128;
        let read =
            |word, h: &Horizon, time: Option<i128>, clock| evidence(word, h, time, clock, 500);
        assert_eq!(
            read(false, &Horizon::Undeclared, None, Clock::Unknown),
            Evidence::NoWord
        );
        for none in [Horizon::Undeclared, Horizon::Ignored, Horizon::Never] {
            assert_eq!(
                read(true, &none, Some(0), Clock::At(now)),
                Evidence::NoHorizon,
                "nothing is late at ttl 0 or with no horizon"
            );
        }
        assert_eq!(read(true, &h, None, Clock::Unknown), Evidence::NoTime);
        for untrusted in [Clock::Unknown, Clock::Ahead] {
            let got = read(true, &h, Some(0), untrusted);
            assert_eq!(got, Evidence::ClockUntrusted);
            assert!(got.confirms(), "it refuses nothing");
        }
        let at = |behind: i128| read(true, &h, Some(now - behind), Clock::At(now));
        assert_eq!(at(60_500), Evidence::InTime, "ttl + δ exactly");
        assert_eq!(at(60_501), Evidence::Late);
        assert!(!at(60_501).confirms());
        assert_eq!(at(-3_600_000), Evidence::InTime, "ahead is never late");
        assert_eq!(
            read(true, &h, Some(i128::MIN), Clock::At(i128::MAX)),
            Evidence::Late,
            "no overflow"
        );
        // A heartbeat's time, read for a collection: a zero ttl is ttl 0,
        // where nothing is late, though no layout holds such a collection.
        let across = Across {
            clock: Clock::At(now),
            epoch: 0,
            tolerance_ms: 500,
        };
        let old = crate::heartbeat::Time::At { secs: 1, ms: 0 };
        assert_eq!(across.evidence(old, Duration::ZERO), Evidence::NoHorizon);
        assert_eq!(
            across.evidence(old, Duration::from_secs(60)),
            Evidence::Late
        );
        assert_eq!(
            across.evidence(crate::heartbeat::Time::Ahead, Duration::from_secs(60)),
            Evidence::NoTime
        );
    }

    #[test]
    fn a_trusted_reply_is_judged_in_the_band() {
        let h = Horizon::Within(Duration::from_secs(2));
        let got = |s: f64| Observation::Got {
            reply: Some(Reply::Put {
                stamp_age: Some(StampAge::from_secs_f64(s)),
            }),
            clock: ClockTrust::Trusted {
                delta: DEFAULT_DELTA,
            },
        };
        let v = |s: f64| judge(&h, &got(s)).reason;
        assert_eq!(v(1.5), Reason::WithinHorizon);
        assert_eq!(v(1.6), Reason::NearHorizon);
        assert_eq!(v(2.5), Reason::NearHorizon);
        assert_eq!(v(2.6), Reason::BeyondHorizon);
        assert_eq!(v(-0.5), Reason::WithinHorizon);
        assert_eq!(v(-0.6), Reason::ClockDisagrees);
    }

    #[test]
    fn fresh_wins_then_stale_then_unobservable() {
        let j = |v, r| Judged::new(v, r);
        assert_eq!(
            combine([
                j(Verdict::Stale, Reason::NoDelivery),
                j(Verdict::Fresh, Reason::WithinHorizon)
            ])
            .verdict,
            Verdict::Fresh
        );
        assert_eq!(
            combine([
                j(Verdict::Unobservable, Reason::ClockUntrusted),
                j(Verdict::Stale, Reason::NoDelivery)
            ])
            .reason,
            Reason::NoDelivery
        );
        assert_eq!(combine([]).reason, Reason::NoObservation);
    }

    mod view {
        use super::super::*;
        use crate::contract::load_str;
        use crate::heartbeat::{Digest, Heartbeat, Layout, Members, Section, Time};
        use crate::timing::Mono;
        use crate::wire::{Run, Seq, Tag};

        const HB: &str = r#"
[interface]
name = "hb"
major = 1
minor = 0
uses = ["freshness.v1"]
[resources.link]
kind = "state"
type = { raw = "text/plain" }
annotations = { "freshness.ttl_s" = 2 }
[resources."peer/{peer}"]
kind = "state"
type = { raw = "text/plain" }
params = { peer = "string" }
cardinality = 5
annotations = { "freshness.ttl_s" = 2 }
"#;
        const LINK: &str = "zk2/lab/n1/hb.v1/state/link";
        const A: &str = "zk2/lab/n1/hb.v1/state/peer/a";
        const B: &str = "zk2/lab/n1/hb.v1/state/peer/b";

        fn layout() -> Layout {
            let c = load_str(HB, std::path::Path::new("."), None)
                .contract
                .unwrap();
            Layout::of(&c)
        }
        fn st(run: u16, seq: u32) -> Stamp {
            Stamp {
                run: Run::U16(run),
                seq: Seq::new(seq).unwrap(),
            }
        }
        fn ms(n: u64) -> Mono {
            Mono::after(Duration::from_millis(n))
        }
        /// A heartbeat over (link, peer/*), its sections given.
        fn body(l: &Layout, link: Option<Section>, peers: Option<Section>) -> Vec<u8> {
            Heartbeat {
                time: Time::Unknown,
                sections: vec![link, peers],
            }
            .write(l)
            .unwrap()
        }
        fn view() -> View<Mono> {
            let mut v = View::new(layout());
            assert!(v.follow_resource("state/link"));
            assert!(v.follow_resource("state/peer/{peer}"));
            assert!(!v.follow_resource("state/nothing"));
            v
        }

        #[test]
        fn a_heartbeat_whose_digest_is_the_views_confirms_what_it_vouches_for() {
            let l = layout();
            let mut v = view();
            v.put(LINK, Some(st(1, 1)), ms(0));
            v.put(A, Some(st(1, 2)), ms(0));
            v.put(B, Some(st(1, 3)), ms(0));
            let link = Section {
                digest: Digest::of([(LINK, st(1, 1))]),
                members: Members::One { vouched: true },
            };
            let peers = Section {
                digest: Digest::of([(A, st(1, 2)), (B, st(1, 3))]),
                members: Members::templated(2, [1]),
            };
            let got = v.apply(
                l.tag,
                st(9, 0),
                &body(&l, Some(link), Some(peers)),
                ms(1500),
            );
            assert_eq!(
                got,
                Applied::Read {
                    gap: false,
                    sections: vec![
                        SectionRead::Confirmed(vec![LINK.into()]),
                        SectionRead::Confirmed(vec![B.into()]),
                    ]
                }
            );
            assert_eq!(v.confirmed(B), Some(ms(1500)));
            assert_eq!(v.confirmed(A), None, "not vouched for");
            // At 3 s: the link put at 0 is 3 s old, confirmed 1.5 s ago.
            let h = Horizon::Within(Duration::from_secs(2));
            let j = |k: &str| {
                judge(
                    &h,
                    &v.observation(k, ms(3000), Duration::from_secs(3), true),
                )
            };
            assert_eq!(j(LINK).verdict, Verdict::Fresh);
            assert_eq!(j(B).verdict, Verdict::Fresh);
            assert_eq!(
                j(A).verdict,
                Verdict::Stale,
                "a cleared bit is no confirmation"
            );
            // A namespace in front reads as the base-relative key.
            assert_eq!(v.confirmed(&format!("prod/{LINK}")), Some(ms(1500)));
        }

        /// v2 §2.5, "A late heartbeat": across a face whose clocks agree, a
        /// heartbeat behind the reader's clock by more than ttl + δ
        /// confirms nothing and is still a read heartbeat; one in time, one
        /// read with a clock the reader cannot trust, and one read with no
        /// word each confirm as [`View::apply`] has them.
        #[test]
        fn a_late_heartbeat_confirms_nothing_across_a_face_whose_clocks_agree() {
            use crate::deadline::Clock;
            let l = layout();
            // Both of the layout's collections have a horizon of 2 s.
            let ttl_ms = 2000;
            let behind = |by_ms: u64, seq: u32, v: &mut View<Mono>, clock: Option<Clock>| {
                let now_ms = 1_800_000_000_000_i128;
                let at = now_ms - i128::from(by_ms);
                let time = Time::At {
                    secs: u32::try_from(at / 1000).unwrap(),
                    ms: u16::try_from(at % 1000).unwrap(),
                };
                let link = Section {
                    digest: Digest::of([(LINK, st(1, 1))]),
                    members: Members::One { vouched: true },
                };
                let peers = Section {
                    digest: Digest::of([(A, st(1, 2))]),
                    members: Members::templated(1, [0]),
                };
                let body = Heartbeat {
                    time,
                    sections: vec![Some(link), Some(peers)],
                }
                .write(&l)
                .unwrap();
                let across = clock.map(|clock| Across {
                    clock,
                    epoch: 0,
                    tolerance_ms: 500,
                });
                v.apply_across(l.tag, st(9, seq), &body, ms(1000), across.as_ref())
            };
            let held = || {
                let mut v = view();
                v.put(LINK, Some(st(1, 1)), ms(0));
                v.put(A, Some(st(1, 2)), ms(0));
                v
            };
            let now = Clock::At(1_800_000_000_000);
            let confirmed = |a: &str, b: &str| Applied::Read {
                gap: false,
                sections: vec![
                    SectionRead::Confirmed(vec![a.into()]),
                    SectionRead::Confirmed(vec![b.into()]),
                ],
            };
            // A millisecond past ttl + δ is late, twice running; the bound
            // itself is in time.
            let mut v = held();
            let late = Applied::Read {
                gap: false,
                sections: vec![SectionRead::Late, SectionRead::Late],
            };
            assert_eq!(behind(ttl_ms + 501, 0, &mut v, Some(now)), late);
            assert_eq!(v.confirmed(LINK), None);
            assert_eq!(
                behind(ttl_ms + 501, 1, &mut v, Some(now)),
                late,
                "still a read heartbeat: no gap follows the late one"
            );
            assert!(v.reread_due().is_empty(), "late is no divergence");
            assert_eq!(
                behind(ttl_ms + 500, 2, &mut v, Some(now)),
                confirmed(LINK, A)
            );
            assert_eq!(v.confirmed(LINK), Some(ms(1000)));
            // One-sided: a clock the reader cannot trust refuses nothing,
            // and without the word the time takes no part.
            for clock in [Some(Clock::Unknown), Some(Clock::Ahead), None] {
                let mut v = held();
                assert_eq!(
                    behind(3_600_000, 0, &mut v, clock),
                    confirmed(LINK, A),
                    "{clock:?}"
                );
            }
        }

        /// v1 §2.5, "What a late delivery still does": a late put gives the
        /// view its value and its stamp, and no confirmation.
        #[test]
        fn a_late_put_is_taken_and_restarts_no_age() {
            let mut v = view();
            v.put_late(A, Some(st(1, 1)), ms(100));
            assert_eq!(v.last(A, ms(200)), Some(Last::Late), "a value, no age");
            assert_eq!(v.last_confirmation(A), None);
            let h = Horizon::Within(Duration::from_secs(4));
            let judged = |v: &View<Mono>, at: u64| {
                judge(&h, &v.observation(A, ms(at), Duration::from_secs(1), true)).verdict
            };
            assert_eq!(judged(&v, 200), Verdict::Stale, "rule 4, whatever its age");
            // A put in time confirms, and a later late put keeps that age.
            v.put(A, Some(st(1, 2)), ms(1000));
            assert_eq!(judged(&v, 1200), Verdict::Fresh);
            v.put_late(A, Some(st(1, 3)), ms(3000));
            assert_eq!(v.last_confirmation(A), Some(ms(1000)));
            assert_eq!(
                v.last(A, ms(3500)),
                Some(Last::Put(Duration::from_millis(2500)))
            );
            assert_eq!(
                judged(&v, 5001),
                Verdict::Stale,
                "4 s after the put in time"
            );
            // A late delete is a delete.
            v.delete(A, Some(st(1, 4)), ms(6000));
            assert_eq!(v.last(A, ms(6000)), Some(Last::Delete(Duration::ZERO)));
            v.put_late(A, Some(st(1, 5)), ms(7000));
            assert_eq!(
                v.last(A, ms(7000)),
                Some(Last::Late),
                "a deleted member's confirmation does not stand for the next value"
            );
        }

        #[test]
        fn a_missed_change_diverges_and_two_in_a_row_are_due_a_read() {
            let l = layout();
            let mut v = view();
            v.put(A, Some(st(1, 2)), ms(0));
            // The owner holds a's seq 5 and b: the view missed both.
            let owner = Digest::of([(A, st(1, 5)), (B, st(1, 6))]);
            let sec = || Section {
                digest: owner,
                members: Members::templated(2, [0, 1]),
            };
            for (seq, due) in [(0, false), (1, true)] {
                let got = v.apply(l.tag, st(9, seq), &body(&l, None, Some(sec())), ms(1000));
                assert_eq!(
                    got,
                    Applied::Read {
                        gap: false,
                        sections: vec![SectionRead::Absent, SectionRead::Diverged]
                    }
                );
                assert_eq!(v.reread_due() == vec![1], due);
            }
            assert_eq!(v.confirmed(A), None);
            // The read's answer replaces the view, and the next heartbeat confirms.
            v.replace(1, [(A, Some(st(1, 5))), (B, Some(st(1, 6)))], ms(1100));
            assert!(v.reread_due().is_empty());
            let got = v.apply(l.tag, st(9, 2), &body(&l, None, Some(sec())), ms(1200));
            assert_eq!(
                got,
                Applied::Read {
                    gap: false,
                    sections: vec![
                        SectionRead::Absent,
                        SectionRead::Confirmed(vec![A.into(), B.into()])
                    ]
                }
            );
        }

        #[test]
        fn a_deleted_member_leaves_the_digest_and_a_stale_put_is_not_taken() {
            let mut v = view();
            v.put(A, Some(st(1, 4)), ms(0));
            v.put(A, Some(st(1, 3)), ms(10));
            assert_eq!(v.digest(1), Some(Digest::of([(A, st(1, 4))])));
            v.delete(A, Some(st(1, 5)), ms(20));
            assert_eq!(v.digest(1), Some(Digest::EMPTY));
            assert_eq!(
                v.last(A, ms(30)),
                Some(Last::Delete(Duration::from_millis(10)))
            );
            // Another run's put is taken whatever its seq.
            v.put(A, Some(st(2, 0)), ms(40));
            assert_eq!(v.digest(1), Some(Digest::of([(A, st(2, 0))])));
            // A put with no envelope leaves the collection with no digest.
            v.put(B, None, ms(50));
            assert_eq!(v.digest(1), None);
            // A key of no collection is not held.
            v.put("zk2/lab/n1/hb.v1/state/other", Some(st(1, 1)), ms(60));
            assert_eq!(v.last("zk2/lab/n1/hb.v1/state/other", ms(70)), None);
        }

        #[test]
        fn a_gap_is_a_heartbeat_lost_and_the_tag_and_the_order_guard() {
            let l = layout();
            let mut v = view();
            v.put(LINK, Some(st(1, 1)), ms(0));
            let link = || {
                Some(Section {
                    digest: Digest::of([(LINK, st(1, 1))]),
                    members: Members::One { vouched: true },
                })
            };
            let b = body(&l, link(), None);
            let other = Tag::new((l.tag.get() + 1) % 16).unwrap();
            assert_eq!(v.apply(other, st(9, 0), &b, ms(100)), Applied::Revision);
            assert!(matches!(
                v.apply(l.tag, st(9, 0), &b, ms(100)),
                Applied::Read { gap: false, .. }
            ));
            assert!(matches!(
                v.apply(l.tag, st(9, 3), &b, ms(200)),
                Applied::Read { gap: true, .. }
            ));
            assert!(v.gap());
            let o = v.observation(LINK, ms(5000), Duration::from_secs(5), true);
            assert_eq!(
                judge(&Horizon::Within(Duration::from_secs(2)), &o).reason,
                Reason::Incomplete
            );
            assert_eq!(v.apply(l.tag, st(9, 3), &b, ms(300)), Applied::Older);
            assert_eq!(v.apply(l.tag, st(9, 1), &b, ms(300)), Applied::Older);
            assert!(matches!(
                v.apply(l.tag, st(9, 4), &b, ms(400)),
                Applied::Read { gap: false, .. }
            ));
            assert!(!v.gap());
            // A new run of the key is no gap, and its seq starts anew.
            assert!(matches!(
                v.apply(l.tag, st(10, 0), &b, ms(500)),
                Applied::Read { gap: false, .. }
            ));
            // A body cut short is refused, and counts as no heartbeat.
            assert!(matches!(
                v.apply(l.tag, st(10, 1), &b[..2], ms(600)),
                Applied::Refused(_)
            ));
            assert_eq!(v.heartbeats(), 4);
        }
    }

    /// `freshness.v2` §2.5's owner heartbeat, where `apply.json` leaves a
    /// reading unpinned: what a key covers, and a group's steps one by one.
    mod views {
        use super::super::*;
        use crate::catalog::Catalog;
        use crate::contract::load_str;
        use crate::heartbeat::{
            Class, Digest, Group, GroupRefusal, Layout, Members, OwnerHeartbeat, Section, Time,
        };
        use crate::timing::Mono;
        use crate::wire::{Run, Seq, Tag};

        const MIXED: &str = r#"
[interface]
name = "mixed"
major = 1
minor = 0
uses = ["freshness.v2", "link.v1"]
[resources."peer/{peer}"]
kind = "state"
type = { raw = "text/plain" }
params = { peer = "string" }
cardinality = 8
annotations = { "freshness.ttl_s" = 120 }
[resources.status]
kind = "state"
type = { raw = "text/plain" }
annotations = { "freshness.ttl_s" = 60, "link.exposure" = "link" }
"#;
        const VITAL: &str = r#"
[interface]
name = "vital"
major = 1
minor = 0
uses = ["freshness.v2"]
[resources.status]
kind = "state"
type = { raw = "text/plain" }
annotations = { "freshness.ttl_s" = 60 }
"#;
        const PEER: &str = "zk2/lab/n1/mixed.v1/state/peer/p1";
        const STATUS: &str = "zk2/lab/n1/mixed.v1/state/status";
        const VITALS: &str = "zk2/lab/n1/vital.v1/state/status";

        fn layout(text: &str) -> Layout {
            Layout::of(
                &load_str(text, std::path::Path::new("."), None)
                    .contract
                    .unwrap(),
            )
        }
        fn st(run: u16, seq: u32) -> Stamp {
            Stamp {
                run: Run::U16(run),
                seq: Seq::new(seq).unwrap(),
            }
        }
        fn ms(n: u64) -> Mono {
            Mono::after(Duration::from_millis(n))
        }
        /// mixed.v1 at index 0 and vital.v1 at index 1.
        fn catalog(mixed: &Layout, vital: &Layout) -> Catalog {
            let mut c = Catalog::new(0).unwrap();
            c.push(mixed.iface.clone(), mixed.fingerprint.clone())
                .unwrap();
            c.push(vital.iface.clone(), vital.fingerprint.clone())
                .unwrap();
            c
        }
        fn one(key: &str, stamp: Stamp) -> Option<Section> {
            Some(Section {
                digest: Digest::of([(key, stamp)]),
                members: Members::One { vouched: true },
            })
        }
        /// mixed.v1's group on the `host` key: `peer/p1` vouched for, and
        /// no bit for `status`, a `link` collection.
        fn mixed_host(l: &Layout) -> Group {
            let peers = Section {
                digest: Digest::of([(PEER, st(1, 1))]),
                members: Members::templated(1, [0]),
            };
            Group::of(0, l, &[Some(peers), None]).unwrap()
        }
        fn vital_host(l: &Layout) -> Group {
            Group::of(1, l, &[one(VITALS, st(1, 3))]).unwrap()
        }
        fn body(groups: Vec<Group>) -> Vec<u8> {
            OwnerHeartbeat {
                time: Time::Unknown,
                groups,
            }
            .write()
            .unwrap()
        }
        /// Both views, every collection followed, a member in each.
        fn views(mixed: &Layout, vital: &Layout) -> Views<Mono> {
            let mut vs = Views::new();
            for l in [mixed, vital] {
                let mut v = View::new(l.clone());
                for i in 0..l.collections.len() {
                    assert!(v.follow(i));
                }
                assert!(vs.insert(v).is_none());
            }
            vs.view_of_mut(PEER)
                .unwrap()
                .put(PEER, Some(st(1, 1)), ms(0));
            vs.view_of_mut(STATUS)
                .unwrap()
                .put(STATUS, Some(st(1, 2)), ms(0));
            vs.view_of_mut(VITALS)
                .unwrap()
                .put(VITALS, Some(st(1, 3)), ms(0));
            vs
        }

        #[test]
        fn a_class_is_the_exposure_and_a_key_is_one_classs() {
            let (mixed, vital) = (layout(MIXED), layout(VITAL));
            assert_eq!(
                mixed
                    .collections
                    .iter()
                    .map(|c| c.class)
                    .collect::<Vec<_>>(),
                vec![Class::Host, Class::Link]
            );
            assert_eq!(mixed.classes(), vec![Class::Link, Class::Host]);
            assert_eq!(vital.classes(), vec![Class::Host]);
            assert_eq!(
                mixed.class_horizon(Class::Link),
                Some(Duration::from_secs(60))
            );
            assert_eq!(
                mixed.class_horizon(Class::Host),
                Some(Duration::from_secs(120))
            );
            assert_eq!(vital.class_horizon(Class::Link), None);
            // A subscriber subscribes to the keys of the classes it follows.
            let mut v = View::<Mono>::new(mixed.clone());
            assert!(v.classes().is_empty());
            assert!(v.follow_resource("state/status"));
            assert_eq!(v.classes(), vec![Class::Link]);
            let vs = views(&mixed, &vital);
            assert_eq!(vs.classes(), vec![Class::Link, Class::Host]);
        }

        /// A group on the other class's key reads no section of the view,
        /// so it is no heartbeat applied to it: v2 §2.5 counts "the groups
        /// whose sections were read for its interface, on its own class's
        /// key" (review of #1137). The owner heartbeat itself is read and
        /// counted on its key.
        #[test]
        fn a_group_on_the_other_classs_key_is_no_heartbeat_applied() {
            let (mixed, vital) = (layout(MIXED), layout(VITAL));
            let cat = catalog(&mixed, &vital);
            let through = Catalogs {
                held: std::slice::from_ref(&cat),
                named: Some(cat.id()),
            };
            // A reader of mixed.v1's `status` alone, its `link` collection.
            let mut v = View::new(mixed.clone());
            assert!(v.follow_resource("state/status"));
            v.put(STATUS, Some(st(1, 2)), ms(0));
            let mut vs = Views::new();
            vs.insert(v);
            let known = Time::At { secs: 7, ms: 0 };
            let put = |g: Group| {
                OwnerHeartbeat {
                    time: known,
                    groups: vec![g],
                }
                .write()
                .unwrap()
            };
            // On the `host` key, mixed.v1's group holds `peer` alone.
            let host = vs.apply_owner(
                Class::Host,
                Tag::new(0).unwrap(),
                st(9, 0),
                &put(mixed_host(&mixed)),
                through,
                ms(10),
            );
            let OwnerApplied::Read { groups, .. } = host else {
                panic!("read: {host:?}");
            };
            assert_eq!(
                groups[0].read,
                GroupRead::Read(vec![SectionRead::NotFollowed, SectionRead::OtherClass])
            );
            let view = vs.view(&mixed.iface).unwrap();
            assert_eq!(view.heartbeats(), 0, "no section read, none applied");
            assert_eq!(view.owner_time(), None);
            assert_eq!(vs.owner_heartbeats(Class::Host), 1, "read on its key");
            // On the `link` key, its group reads `status`: one applied.
            let link = Group::of(0, &mixed, &[None, one(STATUS, st(1, 2))]).unwrap();
            let applied = vs.apply_owner(
                Class::Link,
                Tag::new(0).unwrap(),
                st(9, 0),
                &put(link),
                through,
                ms(20),
            );
            let OwnerApplied::Read { groups, .. } = applied else {
                panic!("read: {applied:?}");
            };
            assert_eq!(
                groups[0].read,
                GroupRead::Read(vec![
                    SectionRead::NotFollowed,
                    SectionRead::Confirmed(vec![STATUS.to_owned()])
                ])
            );
            let view = vs.view(&mixed.iface).unwrap();
            assert_eq!(view.heartbeats(), 1);
            assert_eq!(view.owner_time(), Some(known));
            // A map bit of 0 on the collection's own key is a section read
            // (`absent`), so its group is applied.
            let absent = Group::of(0, &mixed, &[None, None]).unwrap();
            vs.apply_owner(
                Class::Link,
                Tag::new(0).unwrap(),
                st(9, 1),
                &put(absent),
                through,
                ms(30),
            );
            assert_eq!(vs.view(&mixed.iface).unwrap().heartbeats(), 2);
        }

        #[test]
        fn a_sequence_is_its_keys_alone() {
            let mut s = Sequence::default();
            let first = s.read(st(9, 5)).unwrap();
            assert!(!first.gap && !first.run);
            assert_eq!(s.read(st(9, 5)), None, "the same seq");
            assert_eq!(s.read(st(9, 4)), None, "an earlier one");
            assert_eq!(s.read(st(9, 5 + (1 << 23))), None, "2^23 ahead, unordered");
            assert_eq!(s.last(), Some(st(9, 5)), "an older one moves nothing");
            assert!(!s.read(st(9, 6)).unwrap().gap);
            assert!(s.read(st(9, 8)).unwrap().gap);
            assert!(s.gap());
            let other = s.read(st(10, 3)).unwrap();
            assert!(other.run && !other.gap, "another run starts it again");
            assert!(!s.gap());
            // The seq wraps in serial order.
            let mut s = Sequence::default();
            s.read(st(9, Seq::MAX.get())).unwrap();
            assert!(!s.read(st(9, 0)).unwrap().gap);
        }

        #[test]
        fn a_gap_loses_what_a_group_on_the_key_named_within_the_run() {
            let (mixed, vital) = (layout(MIXED), layout(VITAL));
            let held = [catalog(&mixed, &vital)];
            let named = Some(held[0].id());
            let mut vs = views(&mixed, &vital);
            let alone = body(vec![mixed_host(&mixed)]);
            let both = body(vec![mixed_host(&mixed), vital_host(&vital)]);
            let through = Catalogs { held: &held, named };
            let host = |vs: &mut Views<Mono>, stamp, body: &[u8], at| match vs.apply_owner(
                Class::Host,
                Tag::NONE,
                stamp,
                body,
                through,
                ms(at),
            ) {
                OwnerApplied::Read { gap, .. } => gap,
                other => panic!("{other:?}"),
            };
            let lost = |vs: &Views<Mono>| -> Vec<(String, usize)> {
                vs.lost()
                    .into_iter()
                    .map(|(i, c)| (i.to_string(), c))
                    .collect()
            };
            // mixed.v1's group alone, then a gap: vital.v1 was never named
            // on the key, so its collection is no lost delivery.
            assert!(!host(&mut vs, st(9, 0), &alone, 100));
            assert!(host(&mut vs, st(9, 2), &alone, 200));
            assert_eq!(lost(&vs), vec![("mixed.v1".to_owned(), 0)]);
            assert!(vs.is_lost(&mixed.iface, 0));
            assert!(!vs.is_lost(&mixed.iface, 1), "a `link` collection");
            assert!(!vs.is_lost(&vital.iface, 0), "not named on the key");
            // The member is read as a lost delivery: incomplete.
            let o = |vs: &Views<Mono>, key| {
                let o = vs
                    .observation(key, ms(250), Duration::from_secs(1), true)
                    .unwrap();
                matches!(o, Observation::Subscribed { complete: true, .. })
            };
            assert!(!o(&vs, PEER));
            assert!(o(&vs, STATUS));
            assert!(o(&vs, VITALS));
            assert_eq!(vs.gap(Class::Host), Some(true));
            assert_eq!(vs.gap(Class::Link), None, "nothing read on the `link` key");
            // One in sequence ends it, and names vital.v1.
            assert!(!host(&mut vs, st(9, 3), &both, 300));
            assert!(lost(&vs).is_empty());
            // The next gap on the key covers both, though the owner
            // heartbeat after it holds mixed.v1's group alone.
            assert!(host(&mut vs, st(9, 5), &alone, 400));
            assert_eq!(
                lost(&vs),
                vec![("mixed.v1".to_owned(), 0), ("vital.v1".to_owned(), 0)]
            );
            // Another run starts the sequence again, and what the key
            // covers with it.
            assert!(!host(&mut vs, st(10, 0), &alone, 500));
            assert!(lost(&vs).is_empty());
            assert!(host(&mut vs, st(10, 2), &alone, 600));
            assert_eq!(lost(&vs), vec![("mixed.v1".to_owned(), 0)]);
            assert_eq!(vs.owner_heartbeats(Class::Host), 6);
            assert_eq!(vs.last(Class::Host), Some(st(10, 2)));
            // A key of no view held has no observation.
            assert!(
                vs.observation(
                    "zk2/lab/n1/other.v1/state/x",
                    ms(700),
                    Duration::from_secs(1),
                    true
                )
                .is_none()
            );
        }

        #[test]
        fn a_group_stops_at_the_first_step_that_answers() {
            let (mixed, vital) = (layout(MIXED), layout(VITAL));
            let cat = catalog(&mixed, &vital);
            let (e_mixed, e_vital) = (cat.entry(0).unwrap(), cat.entry(1).unwrap());
            let mut v = View::<Mono>::new(vital.clone());
            let g = vital_host(&vital);
            // Not followed: the view follows no collection yet, or the
            // index names another interface.
            assert_eq!(
                v.apply_group(Class::Host, e_vital, &g, Time::Unknown, ms(1)),
                GroupRead::NotFollowed
            );
            assert!(v.follow(0));
            v.put(VITALS, Some(st(1, 3)), ms(0));
            assert_eq!(
                v.apply_group(Class::Host, e_mixed, &g, Time::Unknown, ms(1)),
                GroupRead::NotFollowed
            );
            // Another revision: by the catalog's word, or by the tag.
            let elsewhere = crate::catalog::Entry {
                iface: vital.iface.clone(),
                contract: mixed.fingerprint.clone(),
            };
            assert_eq!(
                v.apply_group(Class::Host, &elsewhere, &g, Time::Unknown, ms(1)),
                GroupRead::Revision
            );
            let mut retagged = g.clone();
            retagged.tag = Tag::new((vital.tag.get() + 1) % 16).unwrap();
            assert_eq!(
                v.apply_group(Class::Host, e_vital, &retagged, Time::Unknown, ms(1)),
                GroupRead::Revision
            );
            // Refused: its sections, here cut one bit short. Counted for
            // nothing: the divergence before it and the one after are two
            // in a row.
            let diverged = Group::of(1, &vital, &[one(VITALS, st(1, 4))]).unwrap();
            assert_eq!(
                v.apply_group(Class::Host, e_vital, &diverged, Time::Unknown, ms(2)),
                GroupRead::Read(vec![SectionRead::Diverged])
            );
            let mut short = g.clone();
            short.sections.bits -= 1;
            assert_eq!(
                v.apply_group(Class::Host, e_vital, &short, Time::Unknown, ms(3)),
                GroupRead::Refused(GroupRefusal::Short)
            );
            assert!(v.reread_due().is_empty());
            assert_eq!(
                v.apply_group(Class::Host, e_vital, &diverged, Time::Unknown, ms(4)),
                GroupRead::Read(vec![SectionRead::Diverged])
            );
            assert_eq!(v.reread_due(), vec![0]);
            // Read, and on the other class's key not read at all: the
            // count of divergences stands.
            assert_eq!(
                v.apply_group(Class::Link, e_vital, &g, Time::Unknown, ms(5)),
                GroupRead::Read(vec![SectionRead::OtherClass])
            );
            assert_eq!(v.reread_due(), vec![0]);
            assert_eq!(v.confirmed(VITALS), None);
            assert_eq!(
                v.apply_group(Class::Host, e_vital, &g, Time::Unknown, ms(6)),
                GroupRead::Read(vec![SectionRead::Confirmed(vec![VITALS.to_owned()])])
            );
            assert_eq!(v.confirmed(VITALS), Some(ms(6)));
            assert!(v.reread_due().is_empty());
            // Its own heartbeat key heard nothing through all this.
            assert_eq!(v.last_heartbeat(), None);
            assert!(!v.gap());
        }

        #[test]
        fn an_owner_heartbeat_key_names_its_class() {
            use crate::heartbeat::{covered, owner_class, owner_key};
            let k = owner_key("lab", "n1", Class::Link);
            assert_eq!(k, "zk2/lab/n1/freshness.v2/stream/heartbeats/link");
            let (addr, class) = owner_class(&format!("ns/{k}")).unwrap();
            assert_eq!((addr.to_string().as_str(), class), ("lab/n1", Class::Link));
            assert_eq!(
                owner_class("zk2/lab/n1/freshness.v2/stream/heartbeats/host").map(|x| x.1),
                Some(Class::Host)
            );
            // No other chunk is a class, and neither key reads as the other.
            assert!(owner_class("zk2/lab/n1/freshness.v2/stream/heartbeats/near").is_none());
            assert!(owner_class("zk2/lab/n1/freshness.v2/stream/heartbeat/link.v1").is_none());
            assert!(covered(&k).is_none());
        }
    }

    #[test]
    fn a_measured_offset_trusts_within_the_delta_either_way() {
        let d = DEFAULT_DELTA;
        assert!(matches!(
            ClockTrust::measured(StampAge::ahead(d), d),
            ClockTrust::Trusted { .. }
        ));
        assert_eq!(
            ClockTrust::measured(StampAge::behind(Duration::from_millis(501)), d),
            ClockTrust::Untrusted
        );
    }
}
