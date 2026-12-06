//! A call's deadline and the attachment that carries it (core §5.1, O7 and
//! O8; core 0.122, #1212).
//!
//! A request's attachment says three things of its call, each optional:
//! who claims to make it, the caller's id for it ([`Claim`]), and its
//! deadline, the instant after which the call is void. It has two forms,
//! told apart by their first byte:
//!
//! ```text
//! JSON      {"actor": …, "request_id": …, "not_after": <seconds since the Unix epoch>}
//! compact   0x00 · t32, whole seconds since the deployment epoch, big-endian
//! ```
//!
//! - **A caller** states a deadline ([`state`]), rounded up to the second,
//!   and writes it ([`write()`]): the compact form only where it was given a
//!   catalog and the call carries no claim.
//! - **An owner** reads both forms ([`read`]), the deadline first and
//!   alone, then judges the call before any handler runs ([`judge`]):
//!   `invalid_request` for a deadline it cannot read and for none on an
//!   expiring operation, `expired` for one passed by more than the clock
//!   tolerance, and the call run while it cannot trust its clock.
//!
//! `spec/conformance/calls/attachments.json` and `deadlines.json` pin them.

use serde_json::{Map, Value};
use thiserror::Error;

use crate::canonical::MAX_SAFE_INTEGER;

/// The compact form's first byte, which begins no JSON text (RFC 8259).
pub const COMPACT_LEAD: u8 = 0x00;

/// The compact form's length: its first byte, then a 32-bit deadline.
pub const COMPACT_BYTES: usize = 5;

/// The greatest `not_after` the JSON form states: 2^53 − 1.
pub const NOT_AFTER_MAX: u64 = MAX_SAFE_INTEGER;

/// The clock tolerance, in milliseconds: the HLC's delta (core §4.1), 500
/// ms unless the deployment's routers run with another.
pub const TOLERANCE_MS: u64 = 500;

/// An attachment's form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Json,
    Compact,
}

impl Form {
    /// The fixtures' word.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Form::Json => "json",
            Form::Compact => "compact",
        }
    }
}

/// Who claims to make a call, and the caller's id for it (O7): claimed,
/// never authentication, and never a reason to refuse a call.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Claim {
    pub actor: Option<String>,
    pub request_id: Option<String>,
}

impl Claim {
    /// Whether it states neither member: a call that carries such a claim
    /// carries no `actor` and no `request_id`.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.actor.is_none() && self.request_id.is_none()
    }
}

/// What a request's attachment says of its call, as its owner reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attachment {
    /// The claim: `Some` for a JSON object whose `actor` and `request_id`,
    /// when present, are strings; `None` for any other attachment, the
    /// compact form included.
    pub claim: Option<Claim>,
    /// The deadline, in whole seconds since the Unix epoch, where the
    /// attachment states one.
    pub not_after: Option<u64>,
}

/// A deadline an owner cannot read (core §5.1, "The deadline is read
/// first"): its call is refused `invalid_request`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum Refusal {
    /// A first byte of `0x00` on any length but 5.
    #[error("length: a compact deadline is 5 bytes, and this attachment is {0}")]
    Length(usize),
    /// A JSON object's `not_after` that is no integer from 0 to 2^53 − 1
    /// written as digits alone.
    #[error("not_after: no integer from 0 to 2^53 - 1 written as digits alone")]
    NotAfter,
}

impl Refusal {
    /// The fixtures' token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Refusal::Length(_) => "length",
            Refusal::NotAfter => "not_after",
        }
    }
}

/// An integer as core §8.6 defines one: a JSON number written as digits
/// alone. `serde_json` keeps such a number as a `u64`, and `-0`, a fraction,
/// an exponent and an integer past `u64` as a negative or a float.
fn digits(v: &Value) -> Option<u64> {
    v.as_u64().filter(|n| *n <= NOT_AFTER_MAX)
}

/// A request's attachment as its owner reads it (core §5.1, "Call
/// metadata"), a compact deadline counted from `epoch`, the owner's
/// deployment epoch: its catalog's, or 0 with none. A request with no
/// attachment reads as `Attachment::default()`, and so do bytes that state
/// no deadline and make no claim.
///
/// # Errors
///
/// A deadline the attachment states and the owner cannot read.
pub fn read(attachment: &[u8], epoch: i64) -> Result<Attachment, Refusal> {
    if attachment.first() == Some(&COMPACT_LEAD) {
        let Ok([_, a, b, c, d]) = <[u8; COMPACT_BYTES]>::try_from(attachment) else {
            return Err(Refusal::Length(attachment.len()));
        };
        let seconds = i128::from(u32::from_be_bytes([a, b, c, d]));
        // An epoch is at least 0 (§8.6), so the sum is too, and fits.
        let at = u64::try_from(i128::from(epoch) + seconds).unwrap_or(0);
        return Ok(Attachment {
            claim: None,
            not_after: Some(at),
        });
    }
    let Ok(Value::Object(m)) = serde_json::from_slice::<Value>(attachment) else {
        return Ok(Attachment::default());
    };
    let not_after = match m.get("not_after") {
        None => None,
        Some(v) => Some(digits(v).ok_or(Refusal::NotAfter)?),
    };
    Ok(Attachment {
        claim: claim(&m),
        not_after,
    })
}

/// The claim of a JSON object: read only where `actor` and `request_id`,
/// each when present, are strings. Other members are ignored.
fn claim(m: &Map<String, Value>) -> Option<Claim> {
    let text = |k: &str| match m.get(k) {
        None => Some(None),
        Some(Value::String(s)) => Some(Some(s.clone())),
        Some(_) => None,
    };
    Some(Claim {
        actor: text("actor")?,
        request_id: text("request_id")?,
    })
}

/// The compact form of `not_after` under `epoch`, where it has one: a
/// deadline at or after the deployment epoch and less than 2^32 seconds
/// after it.
#[must_use]
pub fn compact(not_after: u64, epoch: i64) -> Option<[u8; COMPACT_BYTES]> {
    let seconds = u32::try_from(i128::from(not_after) - i128::from(epoch)).ok()?;
    let [a, b, c, d] = seconds.to_be_bytes();
    Some([COMPACT_LEAD, a, b, c, d])
}

/// The attachment a caller writes (core §5.1, "Writing"), or `None` for a
/// call that carries no claim and no deadline. `catalog_epoch` is the
/// deployment epoch of the catalog the caller was given, `None` with no
/// catalog.
/// - The compact form, for a deadline alone, by a caller given a catalog,
///   where the deadline has one ([`compact`]).
/// - The JSON form for every other: a claim that states a member, a
///   caller given no catalog, a deadline with no compact form.
///
/// A claim that states neither member carries none, so it is written only
/// where there is no deadline, as `{}`.
#[must_use]
pub fn write(
    claim: Option<&Claim>,
    not_after: Option<u64>,
    catalog_epoch: Option<i64>,
) -> Option<(Form, Vec<u8>)> {
    let stated = claim.filter(|c| !c.is_empty());
    if stated.is_none()
        && let Some(at) = not_after
        && let Some(bytes) = catalog_epoch.and_then(|e| compact(at, e))
    {
        return Some((Form::Compact, bytes.to_vec()));
    }
    if claim.is_none() && not_after.is_none() {
        return None;
    }
    let mut m = Map::new();
    if let Some(c) = claim {
        if let Some(a) = &c.actor {
            m.insert("actor".into(), Value::from(a.as_str()));
        }
        if let Some(r) = &c.request_id {
            m.insert("request_id".into(), Value::from(r.as_str()));
        }
    }
    if let Some(at) = not_after {
        m.insert("not_after".into(), Value::from(at));
    }
    let bytes = serde_json::to_vec(&Value::Object(m)).expect("strings and an integer serialize");
    Some((Form::Json, bytes))
}

/// What a caller asks of one call's deadline, beside its operation's
/// `expires_ms`: void `within_ms` after it is made, void after the instant
/// `at_ms` (milliseconds since the Unix epoch), both or neither.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Asked {
    pub within_ms: Option<u64>,
    pub at_ms: Option<u64>,
}

/// The deadline a caller states on a call it makes at `made_ms`
/// (milliseconds since the Unix epoch, by its own clock), in whole seconds
/// since the Unix epoch (core §5.1, O8): the soonest of the operation's
/// `expires_ms` after `made_ms` and what the caller asks, rounded up to
/// the second. `None` where the operation does not expire and the caller
/// asks nothing.
#[must_use]
pub fn state(made_ms: u64, expires_ms: Option<u64>, asked: Asked) -> Option<u64> {
    [
        expires_ms.map(|e| made_ms.saturating_add(e)),
        asked.within_ms.map(|w| made_ms.saturating_add(w)),
        asked.at_ms,
    ]
    .into_iter()
    .flatten()
    .min()
    .map(|ms| ms.div_ceil(1000))
}

/// Whether `not_after` has passed by a clock that reads `now_ms`
/// (milliseconds since the Unix epoch): a caller sends no call, a retry
/// included, once its own clock says so (core §5.1, "A retry").
#[must_use]
pub fn passed(now_ms: i128, not_after: u64) -> bool {
    now_ms > i128::from(not_after) * 1000
}

/// An owner's clock, as it judges a deadline by it (core §5.1, "A clock it
/// cannot trust").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clock {
    /// A clock it trusts: milliseconds since the Unix epoch.
    At(i128),
    /// A clock that reads no instant it trusts.
    Unknown,
    /// A clock its clock guard holds ahead (core §4.3, "Ahead").
    Ahead,
}

/// What an owner does with a call, by its deadline, before any handler
/// runs (core §5.1, "The order of refusals", step 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The call runs: it states no deadline, or one that has not passed by
    /// more than the tolerance.
    Run,
    /// The call runs, with a deadline the owner did not judge: it cannot
    /// trust its clock. Counted apart.
    RunUntrusted,
    /// Refused `expired`: the owner's clock reads later than the deadline
    /// plus the tolerance.
    Expired,
    /// Refused `invalid_request`: a deadline the owner cannot read, or none
    /// on an expiring operation.
    InvalidRequest(Unjudged),
}

/// Why a call is refused `invalid_request` for its deadline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unjudged {
    /// The attachment states a deadline the owner cannot read.
    Unreadable(Refusal),
    /// The operation declares `expires_ms`, and the call states none.
    Missing,
}

impl Verdict {
    /// The fixtures' token: `run`, `run_untrusted`, `expired` or
    /// `invalid_request`.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Verdict::Run => "run",
            Verdict::RunUntrusted => "run_untrusted",
            Verdict::Expired => "expired",
            Verdict::InvalidRequest(_) => "invalid_request",
        }
    }
}

/// An owner's judgement of a call's deadline (core §5.1, O8): `deadline`
/// as [`read`] gave it, `expiring` whether the operation declares
/// `expires_ms`, and `tolerance_ms` the clock tolerance ([`TOLERANCE_MS`]).
/// A deadline it cannot read and a missing one are refused whatever its
/// clock; a clock it cannot trust refuses no call `expired`.
#[must_use]
pub fn judge(
    clock: Clock,
    deadline: Result<Option<u64>, Refusal>,
    expiring: bool,
    tolerance_ms: u64,
) -> Verdict {
    let not_after = match deadline {
        Err(r) => return Verdict::InvalidRequest(Unjudged::Unreadable(r)),
        Ok(None) if expiring => return Verdict::InvalidRequest(Unjudged::Missing),
        Ok(None) => return Verdict::Run,
        Ok(Some(at)) => at,
    };
    match clock {
        Clock::Unknown | Clock::Ahead => Verdict::RunUntrusted,
        Clock::At(now) if now > i128::from(not_after) * 1000 + i128::from(tolerance_ms) => {
            Verdict::Expired
        }
        Clock::At(_) => Verdict::Run,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both forms of one instant read alike, the compact one from the
    /// owner's epoch.
    #[test]
    fn the_two_forms_of_one_instant_read_alike() {
        let epoch = 1_767_225_600;
        let at = epoch as u64 + 3_600;
        let (form, bytes) = write(None, Some(at), Some(epoch)).unwrap();
        assert_eq!(form, Form::Compact);
        assert_eq!(bytes, [0x00, 0x00, 0x00, 0x0e, 0x10]);
        assert_eq!(read(&bytes, epoch).unwrap().not_after, Some(at));
        let (form, json) = write(None, Some(at), None).unwrap();
        assert_eq!(form, Form::Json);
        assert_eq!(json, br#"{"not_after":1767229200}"#);
        assert_eq!(read(&json, epoch).unwrap().not_after, Some(at));
        // A caller given no catalog writes JSON, whatever the deadline.
        assert_eq!(write(None, Some(5), None).unwrap().0, Form::Json);
    }

    /// A claim that states a member is JSON's alone, and a deadline with
    /// no compact form too.
    #[test]
    fn a_claim_and_a_far_deadline_are_json() {
        let claim = Claim {
            actor: Some("ops".into()),
            request_id: None,
        };
        let (form, bytes) = write(Some(&claim), Some(10), Some(0)).unwrap();
        assert_eq!(form, Form::Json);
        assert_eq!(bytes, br#"{"actor":"ops","not_after":10}"#);
        let got = read(&bytes, 0).unwrap();
        assert_eq!((got.claim, got.not_after), (Some(claim), Some(10)));
        // Before the epoch, and 2^32 seconds after it.
        assert_eq!(write(None, Some(9), Some(10)).unwrap().0, Form::Json);
        assert_eq!(
            write(None, Some(10 + (1 << 32)), Some(10)).unwrap().0,
            Form::Json
        );
        assert_eq!(
            write(None, Some(10 + u64::from(u32::MAX)), Some(10))
                .unwrap()
                .0,
            Form::Compact
        );
        // An empty claim carries no member: `{}` alone, compact with a
        // deadline.
        let empty = Claim::default();
        assert_eq!(write(Some(&empty), None, Some(0)).unwrap().1, b"{}");
        assert_eq!(
            write(Some(&empty), Some(1), Some(0)).unwrap().0,
            Form::Compact
        );
        assert_eq!(write(None, None, Some(0)), None);
    }

    /// The deadline is read first, and alone: a claim of another type
    /// leaves the claim unread and the deadline read.
    #[test]
    fn the_deadline_is_read_before_the_claim() {
        let got = read(br#"{"actor": 1, "not_after": 7}"#, 0).unwrap();
        assert_eq!((got.claim, got.not_after), (None, Some(7)));
        for bad in [
            &br#"{"not_after": "7"}"#[..],
            br#"{"not_after": null}"#,
            br#"{"not_after": -1}"#,
            br#"{"not_after": -0}"#,
            br#"{"not_after": 1.0}"#,
            br#"{"not_after": 1e3}"#,
            br#"{"not_after": 9007199254740992}"#,
            br#"{"actor": "a", "not_after": [7]}"#,
        ] {
            assert_eq!(read(bad, 0), Err(Refusal::NotAfter), "{bad:?}");
        }
        assert_eq!(
            read(br#"{"not_after": 9007199254740991}"#, 0)
                .unwrap()
                .not_after,
            Some(NOT_AFTER_MAX)
        );
        for n in [1, 2, 4, 6, 9] {
            assert_eq!(read(&vec![0; n], 0), Err(Refusal::Length(n)));
        }
        // No metadata: no bytes, bytes of neither form, no object.
        for none in [&b""[..], b"\x01\x00\x00\x00\x05", b"summary", b"[1]", b"7"] {
            assert_eq!(read(none, 0), Ok(Attachment::default()), "{none:?}");
        }
    }

    /// A caller states the soonest instant, rounded up to the second.
    #[test]
    fn a_deadline_is_rounded_up_to_the_second() {
        let none = Asked::default();
        assert_eq!(state(1_000, None, none), None);
        assert_eq!(state(1_000, Some(1), none), Some(2));
        assert_eq!(state(1_000, Some(1_000), none), Some(2));
        assert_eq!(state(1_001, Some(1_000), none), Some(3));
        let sooner = Asked {
            within_ms: Some(500),
            at_ms: Some(9_000),
        };
        assert_eq!(state(1_000, Some(60_000), sooner), Some(2));
        let at = Asked {
            within_ms: None,
            at_ms: Some(4_000),
        };
        assert_eq!(state(1_000, None, at), Some(4));
        assert!(!passed(4_000, 4));
        assert!(passed(4_001, 4));
    }

    /// An owner refuses only past the tolerance, never by a clock it
    /// cannot trust, and always what it cannot judge.
    #[test]
    fn an_owner_judges_by_a_clock_it_trusts() {
        let t = TOLERANCE_MS;
        assert_eq!(
            judge(Clock::At(10_500), Ok(Some(10)), true, t),
            Verdict::Run
        );
        assert_eq!(
            judge(Clock::At(10_501), Ok(Some(10)), false, t),
            Verdict::Expired
        );
        assert_eq!(judge(Clock::At(-5), Ok(Some(0)), false, t), Verdict::Run);
        for clock in [Clock::Unknown, Clock::Ahead] {
            assert_eq!(judge(clock, Ok(Some(10)), true, t), Verdict::RunUntrusted);
            assert_eq!(judge(clock, Ok(None), false, t), Verdict::Run);
            assert_eq!(
                judge(clock, Ok(None), true, t),
                Verdict::InvalidRequest(Unjudged::Missing)
            );
            assert_eq!(
                judge(clock, Err(Refusal::NotAfter), false, t),
                Verdict::InvalidRequest(Unjudged::Unreadable(Refusal::NotAfter))
            );
        }
        assert_eq!(
            judge(Clock::At(i128::MAX / 2), Ok(None), false, t),
            Verdict::Run
        );
    }
}
