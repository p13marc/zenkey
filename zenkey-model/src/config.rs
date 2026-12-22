//! `config.v1`: changing a running service's configuration
//! (`spec/profiles/config/v1.md`, #768).
//!
//! The profile's session-free half: the wire types of its standard contract
//! (§3), the validators every owner refuses with (§2.5, §2.10, §2.13,
//! §2.18), the window (§2.8), redaction (§2.15), and [`Owner`], a pure
//! state machine of one owner's configuration (§2.6 to §2.17), driven by
//! explicit calls, device results and instants, which the runtime wraps.
//!
//! ```text
//! validate_set(schema, facts, group, req)  ─▶ Admitted │ Refusal{code, field, app}      §2.5 rows 0, 1, 3–11
//! validate_control(op, facts, req)         ─▶ ()       │ Refusal                        §2.10, §2.13
//! decode_set(body), decode_control(body)   ─▶ the request │ Refusal: outside its type, before row 1 (0.3)
//! check_desired(schema, doc)               ─▶ ()       │ DesiredRefusal{code, group, parameter}   §2.18
//! window(confirm_s, floor_s), deadline(t, w)                                            §2.8
//! log_request, device_detail                                                            §2.15
//!
//! Owner::set / confirm / cancel / extend ─▶ Step::Done{reply, events} │ Step::Act(Apply │ Undo)
//! Owner::due(now)                        ─▶ the act owed at now: the deadline's undo, or a reach apply
//! Owner::finish(now, DeviceResult)       ─▶ the act's outcome: the reply it owed, the events, or a next act
//! Owner::persist_plan / persisted        ─▶ the last change into the persisted layer
//! Owner::view / status                   ─▶ ConfigView │ ConfigStatus, its projection (§2.19)
//! Owner::converge(doc)                   ─▶ Wait │ Refused │ Set{group, request} │ Converged   §2.18
//! Owner::published(now)                  ─▶ the change events of the last hour, for the next instance §2.17
//! device_words(schema, act, words)       ─▶ the device's words as a log line may carry them    §2.15
//! ```
//!
//! There is no I/O and no clock here. The runtime receives calls, performs
//! each [`Act`] on its device, writes the persisted layer, keeps the timers
//! [`Owner::next_due`] names, and puts what [`Owner::view`],
//! [`Owner::status`] and the events say.
//!
//! [`v2`] is `config.v2`'s half: the schema declared in each adopter's
//! contract, one packed record, and an owner that runs this one.

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::packed::{self, Decimal};

pub mod v2;

/// The profile's id, which is also its standard contract's interface id.
pub const PROFILE: &str = "config.v1";

/// The standard contract's interface id (§3).
pub const IFACE: &str = "config.v1";

/// The read-back's template (§2.3): `state/view`.
pub const VIEW: &str = "view";
/// The compact status's template (§2.19): `state/status`.
pub const STATUS: &str = "status";
/// The set operation's template (§2.5): `@op/set/{group}`.
pub const SET: &str = "set/{group}";
/// `@op/confirm` (§2.10).
pub const CONFIRM: &str = "confirm";
/// `@op/cancel` (§2.10).
pub const CANCEL: &str = "cancel";
/// `@op/extend` (§2.10).
pub const EXTEND: &str = "extend";
/// `@op/persist` (§2.13), optional.
pub const PERSIST: &str = "persist";
/// The change event's template (§2.17): `events/change/<occurrence>`.
pub const CHANGE: &str = "change";

/// The view's and the status's horizon, their `freshness.ttl_s` (§2.3).
pub const TTL: Duration = Duration::from_secs(60);
/// The owner's bound between two confirmations of either (`freshness.v1`
/// §2.4).
pub const REFRESH: Duration = Duration::from_secs(30);
/// The contract's bound on a schema's groups, `set/{group}`'s cardinality
/// (§2.2).
pub const MAX_GROUPS: usize = 16;
/// How long an owner keeps an idempotency key's first answer (§2.14).
pub const KEY_HELD: Duration = Duration::from_secs(300);
/// The change event's rate, per [`RATE_PERIOD`] (§2.17).
pub const RATE: usize = 600;
/// The change event's rate period, an hour (§2.17, core §2.7).
pub const RATE_PERIOD: Duration = Duration::from_secs(3600);
/// What a log line writes for a sensitive value (§2.15).
pub const REDACTED: &str = "<redacted>";
/// A token's longest form, in characters (§2.6).
pub const MAX_TOKEN: usize = 64;
/// An idempotency key's longest form, in characters (§2.14).
pub const MAX_KEY: usize = 128;

// --- vocabulary (§4) ----------------------------------------------------------

/// A group's class (§2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    /// Takes effect at once; a `set` answers the read-back after the apply.
    Hot,
    /// Decides whether the owner reaches the bus: a window or a join is
    /// required, and the reply goes before the apply.
    Reach,
    /// What the owner's transport was started against: refused at runtime.
    Contract,
}

impl Class {
    /// The wire's token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hot => "hot",
            Self::Reach => "reach",
            Self::Contract => "contract",
        }
    }
}

/// Where a running value came from (§2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// The owner's built-in default.
    Default,
    /// Its startup file.
    File,
    /// Its persisted layer (§2.13).
    Overlay,
    /// A change in this instance.
    Runtime,
}

impl Source {
    /// The wire's token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::File => "file",
            Self::Overlay => "overlay",
            Self::Runtime => "runtime",
        }
    }
}

/// How a change ended (§2.17).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    /// Applied without a window, and permanent at once.
    Applied,
    /// A pending change kept by `confirm`.
    Confirmed,
    /// Undone: by `cancel`, at its deadline, or after its apply failed.
    RolledBack,
    /// Its undo failed: the read-back is the truth.
    Partial,
}

impl Outcome {
    /// The wire's token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Applied => "applied",
            Self::Confirmed => "confirmed",
            Self::RolledBack => "rolled-back",
            Self::Partial => "partial",
        }
    }
}

/// `ConfigError`'s code, the `app` detail of every operation (§2.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorCode {
    /// A contract group: set it in the startup configuration and restart.
    RestartRequired,
    /// The device refused; its words, when they may be carried, in `detail`.
    DeviceRefused,
}

impl ErrorCode {
    /// The wire's token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RestartRequired => "restart-required",
            Self::DeviceRefused => "device-refused",
        }
    }
}

/// Which document a control operation's reply carries (§2.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Answer {
    /// The read-back, the default.
    #[default]
    View,
    /// The compact status (§2.19).
    Status,
}

/// What an owner did with the last desired document it acted on (§2.18).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DesiredOutcome {
    /// Every value it names is the running value.
    Converged,
    /// Refused whole, before anything applied.
    Refused,
    /// A `set` made to converge it was refused.
    Failed,
}

/// Why a desired document was not converged (§2.18).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DesiredCode {
    /// It names a reach group.
    #[serde(rename = "reach")]
    Reach,
    /// It names a contract group.
    #[serde(rename = "contract")]
    Contract,
    /// It names a sensitive parameter.
    #[serde(rename = "sensitive")]
    Sensitive,
    /// A group or a parameter the schema does not declare.
    #[serde(rename = "not_found")]
    NotFound,
    /// A value of the wrong kind or out of bounds.
    #[serde(rename = "invalid_request")]
    InvalidRequest,
    /// A group outside the allowlist.
    #[serde(rename = "unavailable")]
    Unavailable,
    /// For `failed`: the event's rate was spent.
    #[serde(rename = "busy")]
    Busy,
    /// For `failed`: the device refused.
    #[serde(rename = "device-refused")]
    DeviceRefused,
}

impl DesiredCode {
    /// The wire's token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Reach => "reach",
            Self::Contract => "contract",
            Self::Sensitive => "sensitive",
            Self::NotFound => "not_found",
            Self::InvalidRequest => "invalid_request",
            Self::Unavailable => "unavailable",
            Self::Busy => "busy",
            Self::DeviceRefused => "device-refused",
        }
    }
}

// --- the schema (§2.2) ----------------------------------------------------------

/// A parameter's kind, tagged by `kind` on the wire (§2.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Kind {
    /// `true` or `false`.
    Bool,
    /// A signed 64-bit integer, with optional inclusive bounds and a unit.
    Integer {
        /// The smallest value accepted, inclusive.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<i64>,
        /// The largest value accepted, inclusive.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<i64>,
        /// A word for a person: `s`, `By`, `Hz`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unit: Option<String>,
    },
    /// A string. `config.v1`'s text is any string, and its wire names no
    /// bound.
    Text {
        /// The most bytes its UTF-8 may hold: `config.v2`'s `text`
        /// parameter, a packed field of that width (its §2.2, core §7.6).
        /// `None` is any string. Never on `config.v1`'s wire, written or
        /// read, and a `config.v1` owner does not serve a bounded text.
        #[serde(skip)]
        max_bytes: Option<u32>,
    },
    /// One of `values`, by its name: `config.v2`'s `enum` parameter (its
    /// §2.2). `config.v1`'s wire names no such kind, so none is read from
    /// it, and a `config.v1` owner does not serve one.
    #[serde(skip_deserializing)]
    Enum {
        /// The names, in the order of their codes.
        values: Vec<String>,
    },
    /// A decimal on a grid, `min` plus a whole number of `resolution`, up
    /// to `max`: `config.v2`'s `fixed` parameter (its §2.2). Never read
    /// from `config.v1`'s wire, as [`Kind::Enum`].
    #[serde(skip_deserializing)]
    Fixed {
        /// The smallest value.
        min: Decimal,
        /// The largest value.
        max: Decimal,
        /// The grid's step, above 0, dividing `max − min`.
        resolution: Decimal,
        /// A word for a person: `dBm`, `MHz`.
        #[serde(skip_serializing_if = "Option::is_none")]
        unit: Option<String>,
    },
}

/// Why a JSON value is not one of a kind's (§2.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Misfit {
    /// Not a value of the kind: `1` for a bool, `2.0` for an integer,
    /// `null`, a name an enum does not declare, a string that is no JSON
    /// number's text for a fixed-point value.
    Kind,
    /// An integer below the declared minimum.
    Below(i64),
    /// An integer above the declared maximum.
    Above(i64),
    /// An integer beyond the signed 64-bit range.
    Range,
    /// A decimal that rounds to no code of a fixed-point kind: past half a
    /// resolution beyond a bound (core §7.6).
    NoCode,
    /// A text whose UTF-8 holds more bytes than the bound, which is given
    /// (`config.v2` §2.2). It is never shortened.
    TooLong(u32),
}

impl Kind {
    /// `config.v1`'s text: any string.
    #[must_use]
    pub fn text() -> Self {
        Self::Text { max_bytes: None }
    }

    /// `config.v2`'s text: a string of at most `max_bytes` bytes of UTF-8.
    #[must_use]
    pub fn bounded_text(max_bytes: u32) -> Self {
        Self::Text {
            max_bytes: Some(max_bytes),
        }
    }

    /// The kind's name on the wire.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::Integer { .. } => "integer",
            Self::Text { .. } => "text",
            Self::Enum { .. } => "enum",
            Self::Fixed { .. } => "fixed",
        }
    }

    /// Whether the kind declares values at all: an integer's bounds do not
    /// cross, an enum names a value and none twice, a fixed-point kind's
    /// resolution is above 0 and divides its bounds' difference, a text's
    /// bound is one a packed field holds (core §7.6).
    #[must_use]
    pub fn declared(&self) -> bool {
        match self {
            Self::Bool => true,
            Self::Text { max_bytes } => {
                max_bytes.is_none_or(|n| (1..=packed::TEXT_MAX_BYTES).contains(&n))
            }
            Self::Integer { min, max, .. } => !matches!((min, max), (Some(a), Some(b)) if a > b),
            Self::Enum { values } => {
                !values.is_empty()
                    && values
                        .iter()
                        .enumerate()
                        .all(|(i, v)| !values[..i].contains(v))
            }
            Self::Fixed {
                min,
                max,
                resolution,
                ..
            } => packed::fixed_values(min, max, resolution).is_some(),
        }
    }

    /// Reads `v` as a value of this kind, within its bounds (§2.5). An
    /// integer is a JSON number written without a fraction or an exponent.
    ///
    /// An enum's value is one of its names. A fixed-point value is a JSON
    /// number or a string holding one's text, as core §7.6's writer takes
    /// it: it is rounded to its code, a tie to the even one, and read back,
    /// so the value returned is the one the code spells, a decimal string
    /// in its shortest form (`config.v2` §2.2). Two values are equal when
    /// what this returns for them is.
    ///
    /// A text is a JSON string, taken as given: nothing normalises it. One
    /// longer than its bound, in bytes of UTF-8, is refused, never
    /// shortened.
    ///
    /// # Errors
    ///
    /// The [`Misfit`].
    pub fn check(&self, v: &Json) -> Result<Value, Misfit> {
        match (self, v) {
            (Self::Bool, Json::Bool(b)) => Ok(Value::Bool(*b)),
            (Self::Text { max_bytes }, Json::String(s)) => match max_bytes {
                Some(n) if s.len() > *n as usize => Err(Misfit::TooLong(*n)),
                _ => Ok(Value::Text(s.clone())),
            },
            (Self::Enum { values }, Json::String(s)) if values.contains(s) => {
                Ok(Value::Text(s.clone()))
            }
            (
                Self::Fixed {
                    min,
                    max,
                    resolution,
                    ..
                },
                Json::String(_) | Json::Number(_),
            ) => {
                let x = packed::json_decimal(v).map_err(|_| Misfit::Kind)?;
                let values = packed::fixed_values(min, max, resolution).ok_or(Misfit::Kind)?;
                let code =
                    packed::fixed_code(&x, min, resolution, values).map_err(|_| Misfit::NoCode)?;
                packed::fixed_value(code, min, resolution, values)
                    .map(|x| Value::Text(x.to_string()))
                    .map_err(|_| Misfit::NoCode)
            }
            (Self::Integer { min, max, .. }, Json::Number(n)) => {
                let Some(i) = n.as_i64() else {
                    return Err(if n.is_u64() {
                        Misfit::Range
                    } else {
                        Misfit::Kind
                    });
                };
                if let Some(m) = min
                    && i < *m
                {
                    return Err(Misfit::Below(*m));
                }
                if let Some(m) = max
                    && i > *m
                {
                    return Err(Misfit::Above(*m));
                }
                Ok(Value::Integer(i))
            }
            _ => Err(Misfit::Kind),
        }
    }
}

/// One parameter a group declares (§2.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParamDecl {
    /// Its name, unique in its group.
    pub name: String,
    /// Its kind.
    #[serde(flatten)]
    pub kind: Kind,
    /// One line for a person.
    pub description: String,
    /// Write-only (§2.15).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sensitive: bool,
}

/// One group a schema declares (§2.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupDecl {
    /// Its name, the `{group}` of `@op/set/{group}`.
    pub name: String,
    /// Its class (§2.4).
    pub class: Class,
    /// One line for a person.
    pub description: String,
    /// Whether the startup allowlist lets a `set` reach it (§2.16).
    pub writable: bool,
    /// Its parameters, in the owner's order.
    pub parameters: Vec<ParamDecl>,
}

impl GroupDecl {
    /// The parameter by name, if declared.
    #[must_use]
    pub fn parameter(&self, name: &str) -> Option<&ParamDecl> {
        self.parameters.iter().find(|p| p.name == name)
    }

    fn is_sensitive(&self, name: &str) -> bool {
        self.parameter(name).is_none_or(|p| p.sensitive)
    }
}

/// An owner's schema: its groups, as the view serves them (§2.2).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Schema {
    /// The groups, in the owner's order.
    pub groups: Vec<GroupDecl>,
}

impl Schema {
    /// The group by name, if declared. Names compare exactly.
    #[must_use]
    pub fn group(&self, name: &str) -> Option<&GroupDecl> {
        self.groups.iter().find(|g| g.name == name)
    }

    /// The schema a view serves, without its values: what a tool checks a
    /// change against before it sends it (§2.5).
    #[must_use]
    pub fn of_view(view: &ConfigView) -> Self {
        Self {
            groups: view
                .groups
                .iter()
                .map(|g| GroupDecl {
                    name: g.name.clone(),
                    class: g.class,
                    description: g.description.clone(),
                    writable: g.writable,
                    parameters: g
                        .parameters
                        .iter()
                        .map(|p| ParamDecl {
                            name: p.name.clone(),
                            kind: p.kind.clone(),
                            description: p.description.clone(),
                            sensitive: p.sensitive,
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

// --- values and time ------------------------------------------------------------------

/// One parameter's value, untagged on the wire: the kind says which (§3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    /// A `bool`'s.
    Bool(bool),
    /// An `integer`'s.
    Integer(i64),
    /// A `text`'s; an `enum`'s, its name; a `fixed`'s, its decimal string
    /// in its shortest form (`config.v2` §2.2).
    Text(String),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool(b) => write!(f, "{b}"),
            Self::Integer(i) => write!(f, "{i}"),
            Self::Text(t) => write!(f, "{t:?}"),
        }
    }
}

/// An instant on the owner's clock, in milliseconds since the Unix epoch
/// (§2.8). Negative before 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time(i64);

impl Time {
    /// The instant `ms` milliseconds after the Unix epoch.
    #[must_use]
    pub const fn from_millis(ms: i64) -> Self {
        Self(ms)
    }

    /// Milliseconds since the Unix epoch.
    #[must_use]
    pub const fn millis(self) -> i64 {
        self.0
    }

    /// The instant `secs` seconds after the epoch, to the millisecond.
    #[must_use]
    pub fn from_secs_f64(secs: f64) -> Self {
        Self((secs * 1000.0).round() as i64)
    }

    /// This instant plus `d`, saturating.
    #[must_use]
    pub fn plus(self, d: Duration) -> Self {
        Self(
            self.0
                .saturating_add(i64::try_from(d.as_millis()).unwrap_or(i64::MAX)),
        )
    }

    /// This instant plus `ms` milliseconds (negative: earlier),
    /// saturating.
    #[must_use]
    pub fn shifted(self, ms: i64) -> Self {
        Self(self.0.saturating_add(ms))
    }

    /// This instant plus `secs` seconds, saturating.
    #[must_use]
    pub fn plus_secs(self, secs: u64) -> Self {
        self.plus(Duration::from_secs(secs))
    }

    /// The first whole second at or after this instant: itself on a whole
    /// second, else the next one (`config.v2` §2.8, which rounds a deadline
    /// and an `apply_at` up so that a window is never shorter than asked).
    #[must_use]
    pub fn ceil_second(self) -> Self {
        let r = self.0.rem_euclid(1000);
        if r == 0 {
            self
        } else {
            Self(self.0.saturating_add(1000 - r))
        }
    }

    /// Whether `self` is less than `d` after `earlier`.
    fn within(self, earlier: Self, d: Duration) -> bool {
        i128::from(self.0) - i128::from(earlier.0)
            < i128::try_from(d.as_millis()).unwrap_or(i128::MAX)
    }

    /// The owner's spelling (§2.8): RFC 3339 in UTC,
    /// `YYYY-MM-DDTHH:MM:SS.sssZ`, always three fraction digits.
    #[must_use]
    pub fn rfc3339(self) -> String {
        let days = self.0.div_euclid(86_400_000);
        let ms = self.0.rem_euclid(86_400_000);
        let (y, m, d) = civil_from_days(days);
        let (h, rest) = (ms / 3_600_000, ms % 3_600_000);
        let (mi, rest) = (rest / 60_000, rest % 60_000);
        let (s, frac) = (rest / 1000, rest % 1000);
        format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{frac:03}Z")
    }

    /// Reads any RFC 3339 date-time (§2.8): `Z` or an offset, a fraction of
    /// any length, kept to the millisecond (truncated). `None` when it is
    /// not one.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        let b = s.as_bytes();
        let num = |r: std::ops::Range<usize>| -> Option<i64> {
            let t = s.get(r)?;
            if t.is_empty() || !t.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            t.parse().ok()
        };
        if b.len() < 20
            || b[4] != b'-'
            || b[7] != b'-'
            || !matches!(b[10], b'T' | b't')
            || b[13] != b':'
            || b[16] != b':'
        {
            return None;
        }
        let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
        let (h, mi, sec) = (num(11..13)?, num(14..16)?, num(17..19)?);
        if !(1..=12).contains(&mo)
            || d < 1
            || d > days_in_month(y, mo)
            || h > 23
            || mi > 59
            || sec > 60
        {
            return None;
        }
        let mut i = 19;
        let mut ms = 0;
        if b.get(i) == Some(&b'.') {
            let start = i + 1;
            i = start;
            while b.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
            if i == start {
                return None;
            }
            let digits = &s[start..i];
            let three: String = digits.chars().chain("000".chars()).take(3).collect();
            ms = three.parse::<i64>().ok()?;
        }
        let offset_min = match b.get(i)? {
            b'Z' | b'z' if i + 1 == b.len() => 0,
            sign @ (b'+' | b'-') if i + 6 == b.len() && b[i + 3] == b':' => {
                let (oh, om) = (num(i + 1..i + 3)?, num(i + 4..i + 6)?);
                if oh > 23 || om > 59 {
                    return None;
                }
                let o = oh * 60 + om;
                if *sign == b'-' { -o } else { o }
            }
            _ => return None,
        };
        let days = days_from_civil(y, mo, d);
        let secs = days * 86_400 + h * 3600 + mi * 60 + sec - offset_min * 60;
        Some(Self(secs * 1000 + ms))
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.rfc3339())
    }
}

fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        _ => 28,
    }
}

/// Days since 1970-01-01 of a proleptic Gregorian date (H. Hinnant's
/// `days_from_civil`).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The date of a day count since 1970-01-01 (`civil_from_days`).
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

/// The window of a `confirm_s`, raised to the floor: `max(confirm_s,
/// floor_s)` seconds (§2.8).
#[must_use]
pub fn window(confirm_s: u64, floor_s: u64) -> u64 {
    confirm_s.max(floor_s)
}

/// The deadline of a window counted from `received` (§2.8).
#[must_use]
pub fn deadline(received: Time, window_s: u64) -> Time {
    received.plus_secs(window_s)
}

// --- the wire types (§3) --------------------------------------------------------------

/// One parameter as the view shows it (§2.3): its declaration, and what the
/// owner runs with. A sensitive parameter never carries `value` or
/// `startup`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parameter {
    /// Its name.
    pub name: String,
    /// Its kind, with an integer's bounds and unit.
    #[serde(flatten)]
    pub kind: Kind,
    /// One line for a person.
    pub description: String,
    /// Write-only (§2.15).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sensitive: bool,
    /// The running value; absent when sensitive or unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    /// Where the running value came from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    /// What a restart would run with, when it differs from a known running
    /// value; never for a sensitive parameter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub startup: Option<Value>,
}

/// One group as the view shows it (§2.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupView {
    /// Its name.
    pub name: String,
    /// Its class.
    pub class: Class,
    /// One line for a person.
    pub description: String,
    /// Whether the allowlist lets a `set` reach it (§2.16).
    pub writable: bool,
    /// Its parameters, in the owner's order.
    pub parameters: Vec<Parameter>,
}

/// The pending change, as the view and the status show it (§2.7, §2.9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pending {
    /// Its token.
    pub token: String,
    /// Its groups, in the order they first joined.
    pub groups: Vec<String>,
    /// When its undo runs, on the owner's clock (§2.8).
    pub deadline: String,
    /// Whether every group of it is applied.
    pub applied: bool,
}

/// The last change made permanent in this instance (§2.6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastChange {
    /// Its token.
    pub token: String,
    /// Its groups.
    pub groups: Vec<String>,
}

/// Why a desired document was not converged, and where (§2.18).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesiredRefusal {
    /// The code.
    pub code: DesiredCode,
    /// The group.
    pub group: String,
    /// The parameter, for a parameter's check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
}

/// What the owner did with the last desired document it acted on (§2.18).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesiredReport {
    /// The document's revision.
    pub observed_revision: u64,
    /// Converged, refused or failed.
    pub outcome: DesiredOutcome,
    /// Why, for refused and failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal: Option<DesiredRefusal>,
}

/// The read-back, `state/view` (§2.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigView {
    /// The owner's address, `<system>/<service>`.
    pub service: String,
    /// Its instance id.
    pub instance: String,
    /// The count of acts that moved its running values.
    pub revision: u64,
    /// Its floor, in seconds (§2.8).
    pub confirm_floor_s: u64,
    /// The pending change, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<Pending>,
    /// The last change, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_change: Option<LastChange>,
    /// The desired report, for an owner that converges desired state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desired: Option<DesiredReport>,
    /// The groups.
    pub groups: Vec<GroupView>,
}

/// The compact status, `state/status`: the view's projection (§2.19).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigStatus {
    /// The instance id.
    pub instance: String,
    /// The revision.
    pub revision: u64,
    /// The floor, in seconds.
    pub confirm_floor_s: u64,
    /// The pending change, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<Pending>,
    /// The last change, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_change: Option<LastChange>,
    /// The desired report, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desired: Option<DesiredReport>,
    /// The values by group and name: no sensitive or unknown value, and no
    /// group left without one.
    pub values: BTreeMap<String, BTreeMap<String, Value>>,
}

impl ConfigStatus {
    /// The status a view projects to (§2.19).
    #[must_use]
    pub fn of(view: &ConfigView) -> Self {
        let mut values = BTreeMap::new();
        for g in &view.groups {
            let shown: BTreeMap<String, Value> = g
                .parameters
                .iter()
                .filter(|p| !p.sensitive)
                .filter_map(|p| p.value.clone().map(|v| (p.name.clone(), v)))
                .collect();
            if !shown.is_empty() {
                values.insert(g.name.clone(), shown);
            }
        }
        Self {
            instance: view.instance.clone(),
            revision: view.revision,
            confirm_floor_s: view.confirm_floor_s,
            pending: view.pending.clone(),
            last_change: view.last_change.clone(),
            desired: view.desired.clone(),
            values,
        }
    }
}

/// The body of `@op/set/{group}` (§2.5). Its values stay JSON until the
/// validator reads them against the schema, so a value of the wrong kind is
/// row 11's refusal, naming its parameter.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SetRequest {
    /// Values for some parameters of the group.
    pub values: BTreeMap<String, Json>,
    /// The window, in seconds, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm_s: Option<u64>,
    /// The pending change's token, to join it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// The revision the caller read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_revision: Option<u64>,
    /// A key that makes a retry return the first answer (§2.14).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// Check, and answer the would-be view, touching nothing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dry_run: bool,
}

/// A reach `set`'s reply, before the apply (§2.9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingReply {
    /// The change's token.
    pub token: String,
    /// When the group applies, on the owner's clock.
    pub apply_at: String,
    /// When the change rolls back unless confirmed.
    pub deadline: String,
}

/// The reply to a `set` (§2.9, §3): `{applied: ConfigView}` or `{pending:
/// PendingReply}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SetReply {
    /// The read-back after the apply, or a dry run's would-be read-back.
    Applied(Box<ConfigView>),
    /// A reach group's pending reply.
    Pending(PendingReply),
}

/// The body of `confirm`, `cancel`, `extend` and `persist` (§2.10).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ControlRequest {
    /// The change's token.
    pub token: String,
    /// For `extend` alone: the new window from now, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm_s: Option<u64>,
    /// The document the reply carries, the view by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
}

/// The reply to a control operation (§2.10): `{view: ConfigView}` or
/// `{status: ConfigStatus}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ControlReply {
    /// The read-back after the act.
    View(Box<ConfigView>),
    /// The compact status after the act.
    Status(Box<ConfigStatus>),
}

/// One parameter a change set, in its event (§2.17).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edit {
    /// Its group.
    pub group: String,
    /// Its name.
    pub parameter: String,
    /// Its value before the change; absent when unknown or redacted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub old: Option<Value>,
    /// The value the change set; absent when redacted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new: Option<Value>,
    /// A sensitive parameter's edit, with neither value.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub redacted: bool,
}

/// One change as it ended, `events/change/<occurrence>` (§2.17).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigChangeEvent {
    /// The owner's address.
    pub service: String,
    /// Its instance id.
    pub instance: String,
    /// The revision after the act that ended the change.
    pub revision: u64,
    /// The change's token.
    pub token: String,
    /// How it ended.
    pub outcome: Outcome,
    /// Its edits.
    pub edits: Vec<Edit>,
    /// The actor the `set` that started it claimed (core O7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<String>,
    /// The request id it claimed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Where the call came from, best effort, unauthenticated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claimed_source: Option<String>,
}

/// The `app` detail of every operation (§2.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigError {
    /// `restart-required` or `device-refused`.
    pub code: ErrorCode,
    /// For a person: the device's own words, when they may be carried.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// A desired document for a `config.v1` owner (§2.18). Its values stay JSON
/// until [`check_desired`] reads them.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DesiredConfig {
    /// The author's revision.
    pub revision: u64,
    /// Values by group and parameter.
    pub values: BTreeMap<String, BTreeMap<String, Json>>,
}

// --- refusals ---------------------------------------------------------------------------

/// The core §5.2 code of a refusal this profile makes. `fanout_forbidden`,
/// `expired` and `internal` are the runtime's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Code {
    /// `invalid_request`.
    InvalidRequest,
    /// `not_found`.
    NotFound,
    /// `unavailable`, always with cause `config` here.
    Unavailable,
    /// `forbidden`.
    Forbidden,
    /// `busy`.
    Busy,
    /// `app`, with a [`ConfigError`].
    App,
}

impl Code {
    /// The error's code.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidRequest => "invalid_request",
            Self::NotFound => "not_found",
            Self::Unavailable => "unavailable",
            Self::Forbidden => "forbidden",
            Self::Busy => "busy",
            Self::App => "app",
        }
    }
}

/// What a refusal is about, as the fixtures name it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Field {
    /// The key's `{group}`.
    Group,
    /// A member of the request, as a JSON pointer (RFC 6901).
    Member(String),
}

impl Field {
    /// `"group"`, or the pointer.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Group => "group",
            Self::Member(p) => p,
        }
    }

    fn member(name: &str) -> Self {
        Self::Member(format!("/{name}"))
    }

    fn value(name: &str) -> Self {
        Self::Member(format!(
            "/values/{}",
            name.replace('~', "~0").replace('/', "~1")
        ))
    }
}

/// A refusal, before or after an act: the error's code, its `app`
/// detail, what it is about, and a message for a person that never carries
/// a sensitive value (§2.15).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The code.
    pub code: Code,
    /// The `ConfigError`, with [`Code::App`] alone.
    pub app: Option<ConfigError>,
    /// What the refusal is about: `None` for the owner's state or the
    /// operation.
    pub field: Option<Field>,
    /// For a person, never parsed.
    pub message: String,
}

impl Refusal {
    fn new(code: Code, field: Option<Field>, message: impl Into<String>) -> Self {
        Self {
            code,
            app: None,
            field,
            message: message.into(),
        }
    }

    fn app(code: ErrorCode, detail: Option<String>, message: impl Into<String>) -> Self {
        Self {
            code: Code::App,
            app: Some(ConfigError { code, detail }),
            field: Some(Field::Group),
            message: message.into(),
        }
    }

    fn busy(message: impl Into<String>) -> Self {
        Self::new(Code::Busy, None, message)
    }

    /// The error's cause: `config` for `unavailable`, else none.
    #[must_use]
    pub fn cause(&self) -> Option<&'static str> {
        (self.code == Code::Unavailable).then_some("config")
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for Refusal {}

// --- the validators (§2.5, §2.10, §2.13, §2.18) ----------------------------------------

/// What a validator needs of the owner's state.
#[derive(Debug, Clone, Copy, Default)]
pub struct Facts<'a> {
    /// The revision.
    pub revision: u64,
    /// The pending change, if any.
    pub pending: Option<PendingFacts<'a>>,
    /// The last change, if any.
    pub last_change: Option<LastFacts<'a>>,
    /// Whether the owner has a persisted layer.
    pub persist: bool,
    /// Whether an act is in flight.
    pub in_flight: bool,
}

/// The pending change, as a validator reads it.
#[derive(Debug, Clone, Copy)]
pub struct PendingFacts<'a> {
    /// Its token.
    pub token: &'a str,
    /// Whether every group of it is applied.
    pub applied: bool,
    /// Whether its deadline has passed with its undo not yet run.
    pub deadline_passed: bool,
}

/// The last change, as `persist` reads it.
#[derive(Debug, Clone, Copy)]
pub struct LastFacts<'a> {
    /// Its token.
    pub token: &'a str,
    /// Whether it set a sensitive parameter.
    pub set_sensitive: bool,
}

/// A `set` that passed §2.5's rows 0, 1 and 3 to 11.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Admitted {
    /// The group's class.
    pub class: Class,
    /// The values, read against their kinds.
    pub values: BTreeMap<String, Value>,
    /// Whether it joins the pending change.
    pub joins: bool,
    /// Whether it is a dry run.
    pub dry_run: bool,
}

/// A control operation (§2.10, §2.13).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ControlOp {
    /// `confirm`.
    Confirm,
    /// `cancel`.
    Cancel,
    /// `extend`.
    Extend,
    /// `persist`.
    Persist,
}

impl ControlOp {
    /// The operation's template.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Confirm => CONFIRM,
            Self::Cancel => CANCEL,
            Self::Extend => EXTEND,
            Self::Persist => PERSIST,
        }
    }
}

fn too_long(s: &str, max: usize) -> bool {
    s.is_empty() || s.chars().count() > max
}

/// Whether `v` is a `ParamValue`, the type of `SetRequest`'s values (§3):
/// a boolean, a string, or an integer as JSON Schema reads one, a number
/// with no fractional part. `2.0` and an integer beyond 64 bits are; row 11
/// then refuses them against the parameter's kind (§2.5, text 0.2, F-107).
fn is_param_value(v: &Json) -> bool {
    match v {
        Json::Bool(_) | Json::String(_) => true,
        Json::Number(n) => {
            n.is_i64()
                || n.is_u64()
                || n.as_f64()
                    .is_some_and(|f| f.is_finite() && f.fract() == 0.0)
        }
        _ => false,
    }
}

/// The request's own type, before row 1 (§2.5): its members in the
/// bytewise order of their names, `values` last, and in it the first value
/// outside `ParamValue` by name (text 0.2, F-107).
fn check_set_shape(req: &SetRequest) -> Result<(), Refusal> {
    if req.confirm_s == Some(0) {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::member("confirm_s")),
            "confirm_s is a window of at least 1 s",
        ));
    }
    if let Some(k) = &req.idempotency_key
        && too_long(k, MAX_KEY)
    {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::member("idempotency_key")),
            format!("an idempotency key is 1 to {MAX_KEY} characters"),
        ));
    }
    if let Some(t) = &req.token
        && too_long(t, MAX_TOKEN)
    {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::member("token")),
            format!("a token is 1 to {MAX_TOKEN} characters"),
        ));
    }
    if let Some((name, _)) = req.values.iter().find(|(_, v)| !is_param_value(v)) {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::value(name)),
            format!(
                "{name}: not a boolean, an integer or a string, so outside the request's type \
                 (SetRequest's ParamValue)"
            ),
        ));
    }
    Ok(())
}

/// A control request's own type, in the bytewise order of its members'
/// names, as §2.5 takes a set's (§2.10; text 0.3): `confirm_s` before
/// `token`. `answer` is its decode's.
fn check_control_shape(req: &ControlRequest) -> Result<(), Refusal> {
    if req.confirm_s == Some(0) {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::member("confirm_s")),
            "confirm_s is a window of at least 1 s",
        ));
    }
    if too_long(&req.token, MAX_TOKEN) {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::member("token")),
            format!("a token is 1 to {MAX_TOKEN} characters"),
        ));
    }
    Ok(())
}

/// Whether `v` is an unsigned integer as core §3.3 reads one: a JSON number
/// written without a fraction or an exponent, within the unsigned 64-bit
/// range. `30.0`, `3e1` and `2^64` are integers to JSON Schema, and not
/// this (text 0.3, F-115).
fn is_u64(v: &Json) -> bool {
    v.as_number().is_some_and(serde_json::Number::is_u64)
}

/// A request member's own check, before row 1 (§2.5, "A request outside its
/// type"; text 0.3, F-115): the member's JSON form against its type.
fn member_fits(name: &str, v: &Json) -> Result<(), Refusal> {
    let refuse = |why: String| {
        Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::member(name)),
            why,
        ))
    };
    match name {
        "confirm_s" if !(is_u64(v) && v.as_u64() != Some(0)) => refuse(
            "confirm_s is a window of at least 1 s, an integer written without a fraction or an \
             exponent"
                .to_owned(),
        ),
        "expected_revision" if !is_u64(v) => refuse(
            "expected_revision is a revision, an unsigned integer written without a fraction or \
             an exponent"
                .to_owned(),
        ),
        "dry_run" if !v.is_boolean() => refuse("dry_run is true or false".to_owned()),
        "idempotency_key" if !v.as_str().is_some_and(|k| !too_long(k, MAX_KEY)) => {
            refuse(format!("an idempotency key is 1 to {MAX_KEY} characters"))
        }
        "token" if !v.as_str().is_some_and(|t| !too_long(t, MAX_TOKEN)) => {
            refuse(format!("a token is 1 to {MAX_TOKEN} characters"))
        }
        "answer" if !matches!(v.as_str(), Some("view" | "status")) => {
            refuse("answer is view or status".to_owned())
        }
        _ => Ok(()),
    }
}

/// Decodes a `set`'s body as a `SetRequest`, refusing a request outside its
/// type as §2.5 orders it, before row 1: its members in the bytewise order
/// of their names, `values` last, and in `values` the first value outside
/// `ParamValue` by name. A member it does not know is ignored (§3: each
/// type is an open object). `confirm_s` and `expected_revision` are read as
/// core §3.3 reads an integer, so `30.0` is outside the type, though a
/// `2.0` in `values` is a `ParamValue` row 11 refuses (text 0.3, F-115).
///
/// # Errors
///
/// The first [`Refusal`], `invalid_request` naming the member.
pub fn decode_set(body: &Json) -> Result<SetRequest, Refusal> {
    let Some(members) = body.as_object() else {
        return Err(Refusal::new(
            Code::InvalidRequest,
            None,
            "a SetRequest is a JSON object",
        ));
    };
    let mut names: Vec<&String> = members.keys().filter(|k| *k != "values").collect();
    names.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    for name in names {
        member_fits(name, &members[name])?;
    }
    let Some(values) = members.get("values").and_then(Json::as_object) else {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::member("values")),
            "values is an object of parameter values",
        ));
    };
    let mut names: Vec<&String> = values.keys().collect();
    names.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    if let Some(name) = names.into_iter().find(|n| !is_param_value(&values[*n])) {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::value(name)),
            format!(
                "{name}: not a boolean, an integer or a string, so outside the request's type \
                 (SetRequest's ParamValue)"
            ),
        ));
    }
    // Without serde's words: they quote what they met, which may be a
    // sensitive value (§2.15). Every member was read above, so none is lost.
    serde_json::from_value(body.clone())
        .map_err(|_| Refusal::new(Code::InvalidRequest, None, "not a SetRequest"))
}

/// Decodes a control operation's body as a `ControlRequest`, refusing one
/// outside its type in the bytewise order of its members' names (§2.10,
/// "as §2.5 says of a set"; text 0.3).
///
/// # Errors
///
/// The first [`Refusal`], `invalid_request` naming the member.
pub fn decode_control(body: &Json) -> Result<ControlRequest, Refusal> {
    let Some(members) = body.as_object() else {
        return Err(Refusal::new(
            Code::InvalidRequest,
            None,
            "a ControlRequest is a JSON object",
        ));
    };
    if !members.contains_key("token") {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::member("token")),
            format!("a token is 1 to {MAX_TOKEN} characters"),
        ));
    }
    let mut names: Vec<&String> = members.keys().collect();
    names.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    for name in names {
        member_fits(name, &members[name])?;
    }
    serde_json::from_value(body.clone())
        .map_err(|_| Refusal::new(Code::InvalidRequest, None, "not a ControlRequest"))
}

/// [`validate_set`] over a body as it arrived: [`decode_set`], then the
/// rows.
///
/// # Errors
///
/// The first [`Refusal`] that applies.
pub fn validate_set_json(
    schema: &Schema,
    facts: &Facts<'_>,
    group: &str,
    body: &Json,
) -> Result<Admitted, Refusal> {
    let req = decode_set(body)?;
    validate_set(schema, facts, group, &req)
}

/// [`validate_control`] over a body as it arrived: `persist`'s missing
/// persisted layer first (§2.13, row 1: before the request's type), then
/// [`decode_control`], then the rest.
///
/// # Errors
///
/// The first [`Refusal`] that applies.
pub fn validate_control_json(op: ControlOp, facts: &Facts<'_>, body: &Json) -> Result<(), Refusal> {
    if op == ControlOp::Persist && !facts.persist {
        return validate_control(op, facts, &ControlRequest::default());
    }
    let req = decode_control(body)?;
    validate_control(op, facts, &req)
}

fn in_flight() -> Refusal {
    Refusal::busy("an act is in flight on this service's device; call again once it ends")
}

fn misfit_message(p: &ParamDecl, why: Misfit, v: &Json) -> String {
    let unit = match &p.kind {
        Kind::Integer { unit: Some(u), .. } | Kind::Fixed { unit: Some(u), .. } => format!(" {u}"),
        _ => String::new(),
    };
    let shown = if p.sensitive {
        String::new()
    } else {
        format!(", got {v}")
    };
    match why {
        Misfit::Kind => format!(
            "{}: expected a value of kind {}{shown}",
            p.name,
            p.kind.as_str()
        ),
        Misfit::Below(m) => format!("{}: below the minimum of {m}{unit}{shown}", p.name),
        Misfit::Above(m) => format!("{}: above the maximum of {m}{unit}{shown}", p.name),
        Misfit::Range => format!("{}: beyond the signed 64-bit range{shown}", p.name),
        // A text's length is not said for a sensitive one.
        Misfit::TooLong(n) => format!(
            "{}: longer than its {n} bytes of UTF-8, and a text is never shortened{shown}",
            p.name
        ),
        Misfit::NoCode => match &p.kind {
            Kind::Fixed {
                min,
                max,
                resolution,
                ..
            } => format!(
                "{}: no value from {min} to {max}{unit} by {resolution} is within half a step of it{shown}",
                p.name
            ),
            _ => format!("{}: outside its bounds{shown}", p.name),
        },
    }
}

/// §2.5's rows 3 to 11: what a `set` is refused for by the schema and the
/// state, before the rate, a reach join's deadline and the device.
fn check_rows(
    schema: &Schema,
    facts: &Facts<'_>,
    group: &str,
    req: &SetRequest,
) -> Result<Admitted, Refusal> {
    let Some(g) = schema.group(group) else {
        return Err(Refusal::new(
            Code::NotFound,
            Some(Field::Group),
            format!("no group {group:?}: the view names every group this service accepts"),
        ));
    };
    if !g.writable {
        return Err(Refusal::new(
            Code::Unavailable,
            Some(Field::Group),
            format!("group {group:?} is outside this service's startup allowlist"),
        ));
    }
    if let Some(p) = &facts.pending
        && (req.token.as_deref() != Some(p.token) || p.deadline_passed)
    {
        return Err(Refusal::busy(format!(
            "a change is pending on this service (token {}); confirm, cancel or extend it, or carry its token",
            p.token
        )));
    }
    if req.token.is_some() && facts.pending.is_none() {
        return Err(Refusal::new(
            Code::NotFound,
            Some(Field::member("token")),
            "no change is pending: the token names nothing",
        ));
    }
    if let Some(e) = req.expected_revision
        && e != facts.revision
    {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::member("expected_revision")),
            format!(
                "the change expects revision {e} and the view is at {}; read it back and decide again",
                facts.revision
            ),
        ));
    }
    if g.class == Class::Contract {
        return Err(Refusal::app(
            ErrorCode::RestartRequired,
            None,
            format!(
                "group {group:?} is part of what this service was started against; set it in its startup \
                 configuration and restart"
            ),
        ));
    }
    if req.token.is_some() && req.confirm_s.is_some() {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::member("confirm_s")),
            "a change joining a pending one takes its window; drop confirm_s (extend moves the deadline)",
        ));
    }
    if g.class == Class::Reach && req.confirm_s.is_none() && req.token.is_none() && !req.dry_run {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::member("confirm_s")),
            format!(
                "group {group:?} can cut the link this reply travels on; send it with a window (confirm_s) and \
                 confirm over the new link"
            ),
        ));
    }
    let mut values = BTreeMap::new();
    for (name, v) in &req.values {
        let Some(p) = g.parameter(name) else {
            return Err(Refusal::new(
                Code::NotFound,
                Some(Field::value(name)),
                format!("group {group:?} declares no parameter {name:?}"),
            ));
        };
        match p.kind.check(v) {
            Ok(value) => {
                values.insert(name.clone(), value);
            }
            Err(why) => {
                return Err(Refusal::new(
                    Code::InvalidRequest,
                    Some(Field::value(name)),
                    misfit_message(p, why, v),
                ));
            }
        }
    }
    Ok(Admitted {
        class: g.class,
        values,
        joins: req.token.is_some(),
        dry_run: req.dry_run,
    })
}

/// Checks a `set` as §2.5 orders it: the request's own type (row 0), an act
/// in flight (row 1), then rows 3 to 11. Row 2, an idempotency key the owner
/// holds, needs the keys, and rows 12 to 14 the rate, the deadline and the
/// device, and `config.v2`'s row 15, before 14, the owner's clock (a time
/// with no code, under [`Owner::coded_from`]): [`Owner::set`] adds them. A tool runs this against a view before
/// it sends (§2.5, "A caller that checks first").
///
/// # Errors
///
/// The first [`Refusal`] that applies.
pub fn validate_set(
    schema: &Schema,
    facts: &Facts<'_>,
    group: &str,
    req: &SetRequest,
) -> Result<Admitted, Refusal> {
    check_set_shape(req)?;
    if facts.in_flight {
        return Err(in_flight());
    }
    check_rows(schema, facts, group, req)
}

/// Checks a control operation as §2.10 and §2.13 order it.
///
/// # Errors
///
/// The first [`Refusal`] that applies.
pub fn validate_control(
    op: ControlOp,
    facts: &Facts<'_>,
    req: &ControlRequest,
) -> Result<(), Refusal> {
    if op == ControlOp::Persist && !facts.persist {
        return Err(Refusal::new(
            Code::Unavailable,
            None,
            "this service has no persisted layer: persist is unavailable here",
        ));
    }
    check_control_shape(req)?;
    if facts.in_flight {
        return Err(in_flight());
    }
    let window_wrong = match op {
        ControlOp::Extend => req.confirm_s.is_none(),
        _ => req.confirm_s.is_some(),
    };
    if window_wrong {
        return Err(Refusal::new(
            Code::InvalidRequest,
            Some(Field::member("confirm_s")),
            if op == ControlOp::Extend {
                "extend carries confirm_s, the new window from now".to_owned()
            } else {
                format!("{} carries no confirm_s", op.as_str())
            },
        ));
    }
    if op == ControlOp::Persist {
        if let Some(p) = &facts.pending
            && p.token == req.token
        {
            return Err(Refusal::busy(format!(
                "change {} is still pending; confirm it first",
                p.token
            )));
        }
        let Some(last) = facts.last_change.filter(|l| l.token == req.token) else {
            return Err(Refusal::new(
                Code::NotFound,
                Some(Field::member("token")),
                "persist takes the last change's token, and nothing older",
            ));
        };
        if last.set_sensitive {
            return Err(Refusal::new(
                Code::Forbidden,
                Some(Field::member("token")),
                "the last change set a sensitive value, which is never written to the persisted layer",
            ));
        }
        return Ok(());
    }
    let Some(p) = facts.pending.filter(|p| p.token == req.token) else {
        return Err(Refusal::new(
            Code::NotFound,
            Some(Field::member("token")),
            "no pending change by this token",
        ));
    };
    if p.deadline_passed {
        return Err(Refusal::busy(
            "the change's deadline has passed and its undo is running; it can no longer be kept",
        ));
    }
    if op == ControlOp::Confirm && !p.applied {
        return Err(Refusal::busy(
            "the change is not applied yet; confirm it once the view shows it applied",
        ));
    }
    Ok(())
}

/// Checks a desired document (§2.18): `Ok` when the owner may converge it,
/// else the first problem, in the profile's order.
///
/// # Errors
///
/// The [`DesiredRefusal`].
pub fn check_desired(schema: &Schema, doc: &DesiredConfig) -> Result<(), DesiredRefusal> {
    let refuse = |code, group: &str, parameter: Option<&str>| DesiredRefusal {
        code,
        group: group.to_owned(),
        parameter: parameter.map(str::to_owned),
    };
    for (gname, params) in &doc.values {
        let Some(g) = schema.group(gname) else {
            return Err(refuse(DesiredCode::NotFound, gname, None));
        };
        match g.class {
            Class::Contract => return Err(refuse(DesiredCode::Contract, gname, None)),
            Class::Reach => return Err(refuse(DesiredCode::Reach, gname, None)),
            Class::Hot => {}
        }
        if !g.writable {
            return Err(refuse(DesiredCode::Unavailable, gname, None));
        }
        for (pname, v) in params {
            let Some(p) = g.parameter(pname) else {
                return Err(refuse(DesiredCode::NotFound, gname, Some(pname)));
            };
            if p.sensitive {
                return Err(refuse(DesiredCode::Sensitive, gname, Some(pname)));
            }
            if p.kind.check(v).is_err() {
                return Err(refuse(DesiredCode::InvalidRequest, gname, Some(pname)));
            }
        }
    }
    Ok(())
}

// --- redaction (§2.15) -------------------------------------------------------------------

/// A `set` request as a log line may carry it (§2.15): every value whose
/// parameter is sensitive, or that the owner cannot tell is not (an unknown
/// group or parameter), written [`REDACTED`].
#[must_use]
pub fn log_request(schema: &Schema, group: &str, req: &SetRequest) -> Json {
    let g = schema.group(group);
    let mut out = serde_json::to_value(req).unwrap_or(Json::Null);
    if let Some(values) = out.get_mut("values").and_then(Json::as_object_mut) {
        for (name, v) in values.iter_mut() {
            if g.is_none_or(|g| g.is_sensitive(name)) {
                *v = Json::String(REDACTED.to_owned());
            }
        }
    }
    out
}

/// Whether a `set` carries a value whose parameter is sensitive, or one the
/// owner cannot tell is not.
#[must_use]
pub fn carries_sensitive(schema: &Schema, group: &str, req: &SetRequest) -> bool {
    let g = schema.group(group);
    req.values
        .keys()
        .any(|n| g.is_none_or(|g| g.is_sensitive(n)))
}

/// The `detail` of a `device-refused` envelope (§2.15): the device's
/// words, left out when the change carries a sensitive value, since they
/// may repeat it.
#[must_use]
pub fn device_detail(
    schema: &Schema,
    group: &str,
    req: &SetRequest,
    words: Option<&str>,
) -> Option<String> {
    if carries_sensitive(schema, group, req) {
        None
    } else {
        words.map(str::to_owned)
    }
}

// --- the owner (§2.6 to §2.17) -----------------------------------------------------------

/// The call metadata a call claimed (core O7): never authentication.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Call {
    /// The claimed actor.
    pub actor: Option<String>,
    /// The claimed request id.
    pub request_id: Option<String>,
}

/// What an owner starts from: its address, schema, startup layers and
/// device facts.
#[derive(Debug, Clone)]
pub struct Start {
    /// The owner's address, `<system>/<service>`.
    pub service: String,
    /// The instance id; tokens are minted `<instance>-<n>`.
    pub instance: String,
    /// The schema.
    pub schema: Schema,
    /// The startup file's and the defaults' values, `{group: {parameter:
    /// (value, source)}}`, each source `file` or `default`. A parameter
    /// absent here starts unknown.
    pub startup: BTreeMap<String, BTreeMap<String, (Value, Source)>>,
    /// The persisted layer, `{group: {parameter: value}}`.
    pub overlay: BTreeMap<String, BTreeMap<String, Value>>,
    /// The floor, in seconds, at least 1 (§2.8).
    pub floor_s: u64,
    /// How long after receiving a reach `set` the device applies it: the
    /// `apply_at` it states (§2.9). Less than the floor, so that a new
    /// reach change applies before its deadline.
    pub apply_after: Duration,
    /// Whether the owner has a persisted layer (§2.13).
    pub persist: bool,
    /// The change events already published, for the rate (§2.17).
    pub events: Vec<Time>,
}

/// Why [`Owner::start`] refused a [`Start`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartError(pub String);

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for StartError {}

/// A device act the runtime performs, then reports with
/// [`Owner::finish`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// Apply these values of one group.
    Apply {
        /// The group.
        group: String,
        /// The values, by parameter.
        values: BTreeMap<String, Value>,
    },
    /// The undo, once: restore each parameter to its value before the
    /// change (§2.11).
    Undo {
        /// What to restore.
        restore: Vec<Restore>,
    },
}

/// One parameter an undo restores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restore {
    /// Its group.
    pub group: String,
    /// Its name.
    pub parameter: String,
    /// Its value before the change.
    pub value: Value,
}

/// What the device said of an act. An apply reported `Failed` reads as
/// refused, and an undo reported `Refused` as failed with nothing read
/// back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceResult {
    /// Done.
    Ok,
    /// An apply refused, in the device's words.
    Refused(String),
    /// An undo failed, in the device's words, with what the owner read
    /// back: `{group: {parameter: value}}`, a parameter not in it unknown.
    Failed {
        /// The device's words.
        words: String,
        /// What was read back.
        readback: BTreeMap<String, BTreeMap<String, Value>>,
    },
}

impl Act {
    /// Whether the act sets a value whose parameter is sensitive, or one
    /// the owner cannot tell is not (an unknown group or parameter): an
    /// apply of such a value, or an undo restoring one (§2.15).
    #[must_use]
    pub fn carries_sensitive(&self, schema: &Schema) -> bool {
        let sensitive = |g: &str, p: &str| schema.group(g).is_none_or(|g| g.is_sensitive(p));
        match self {
            Self::Apply { group, values } => values.keys().any(|p| sensitive(group, p)),
            Self::Undo { restore } => restore.iter().any(|r| sensitive(&r.group, &r.parameter)),
        }
    }
}

/// The device's words about `act` as a log line may carry them (§2.15):
/// left out when the act sets a sensitive value, since they may repeat it.
#[must_use]
pub fn device_words<'w>(schema: &Schema, act: &Act, words: &'w str) -> Option<&'w str> {
    (!act.carries_sensitive(schema)).then_some(words)
}

/// What converging a desired document asks of the owner next (§2.18),
/// from [`Owner::converge`].
#[derive(Debug, Clone, PartialEq)]
pub enum Converge {
    /// A change is pending, or an act is in flight: wait until it ends.
    Wait,
    /// Refused whole, before anything applied: the report to carry.
    Refused(DesiredReport),
    /// One `set` without a window, on the first group by bytewise name
    /// whose values differ from the document: its own change, `applied`.
    /// A refusal of it is the report [`desired_failed`] makes.
    Set {
        /// The group.
        group: String,
        /// The request: the values that differ, and nothing else.
        request: SetRequest,
    },
    /// Every value the document names is the running value.
    Converged(DesiredReport),
}

/// The report of a document whose converging `set` on `group` was refused
/// (§2.18): `failed`, with that refusal's code (`busy` for the rate,
/// `device-refused`) and group.
#[must_use]
pub fn desired_failed(revision: u64, group: &str, refusal: &Refusal) -> DesiredReport {
    let code = match refusal.code {
        Code::Busy => DesiredCode::Busy,
        Code::App => DesiredCode::DeviceRefused,
        Code::InvalidRequest => DesiredCode::InvalidRequest,
        Code::NotFound => DesiredCode::NotFound,
        // A set never answers `forbidden`; and `unavailable` is the
        // allowlist's, which check_desired refused first.
        Code::Unavailable | Code::Forbidden => DesiredCode::Unavailable,
    };
    DesiredReport {
        observed_revision: revision,
        outcome: DesiredOutcome::Failed,
        refusal: Some(DesiredRefusal {
            code,
            group: group.to_owned(),
            parameter: None,
        }),
    }
}

/// A reply an owner sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    /// To a `set`.
    Set(SetReply),
    /// To a control operation.
    Control(ControlReply),
}

impl Reply {
    /// The reply's JSON.
    #[must_use]
    pub fn to_json(&self) -> Json {
        match self {
            Self::Set(r) => serde_json::to_value(r),
            Self::Control(r) => serde_json::to_value(r),
        }
        .unwrap_or(Json::Null)
    }
}

/// An answered step: the reply owed to the call, if any, and the change
/// events to publish, in order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Done {
    /// The reply, or the refusal, owed to the call; `None` when no call is
    /// answered (a deadline, a reach apply).
    pub reply: Option<Result<Reply, Refusal>>,
    /// The events to publish.
    pub events: Vec<ConfigChangeEvent>,
}

/// What the owner does next: answer, or have the runtime act on the device
/// and report back with [`Owner::finish`]. A call answered with an act
/// gets its reply from the act's finish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Answered now.
    Done(Done),
    /// An act to perform first.
    Act(Act),
}

/// A `persist` the owner admitted: the entries the runtime writes, then
/// commits with [`Owner::persisted`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistPlan {
    /// The last change's token.
    pub token: String,
    /// The values to write, `{group: {parameter: value}}`.
    pub entries: BTreeMap<String, BTreeMap<String, Value>>,
    answer: Answer,
}

type Key = (String, String);

#[derive(Debug, Clone)]
struct Slot {
    value: Option<Value>,
    source: Option<Source>,
}

#[derive(Debug, Clone)]
struct EditRec {
    old: Option<Value>,
    old_source: Option<Source>,
    new: Value,
    applied: bool,
    sensitive: bool,
}

#[derive(Debug, Clone)]
struct Wait {
    group: String,
    values: BTreeMap<String, Value>,
    /// On the clock `now` reads, which counts the wait.
    apply_at: Time,
    /// On the change's clock ([`Change::offset`]), as stated.
    stated: Time,
}

#[derive(Debug, Clone)]
struct Change {
    token: String,
    groups: Vec<String>,
    /// On the clock `now` reads, which counts the window.
    deadline: Time,
    /// On the change's clock ([`Change::offset`]), as stated.
    stated: Time,
    /// The wall offset when the change started ([`Owner::set_wall_offset`]):
    /// every instant of the change is stated under it, a join's `apply_at`
    /// and an extend's deadline too, so one reply states all of them on
    /// one clock, and a step while it is pending moves none (§2.8).
    offset: i64,
    call: Call,
    edits: BTreeMap<Key, EditRec>,
    waiting: Vec<Wait>,
}

#[derive(Debug, Clone)]
struct Last {
    token: String,
    groups: Vec<String>,
    /// The values the change set, as it set them: what `persist` writes,
    /// whatever a pending change runs since (§2.13, text 0.2, F-111).
    values: BTreeMap<Key, Value>,
    sensitive: bool,
}

impl Last {
    fn of(token: String, groups: Vec<String>, edits: &BTreeMap<Key, EditRec>) -> Self {
        Self {
            token,
            groups,
            values: edits
                .iter()
                .map(|(k, r)| (k.clone(), r.new.clone()))
                .collect(),
            sensitive: edits.values().any(|r| r.sensitive),
        }
    }
}

#[derive(Debug, Clone)]
struct Held {
    key: String,
    group: String,
    request: SetRequest,
    answer: Result<Reply, Refusal>,
    at: Time,
}

#[derive(Debug, Clone, Copy)]
enum UndoWhy {
    Deadline,
    Cancel(Answer),
    Failed,
}

#[derive(Debug, Clone)]
enum Flight {
    Set {
        group: String,
        request: SetRequest,
        call: Call,
        values: BTreeMap<String, Value>,
        received: Time,
    },
    Apply(Wait),
    Undo {
        why: UndoWhy,
        plan: Vec<Key>,
    },
}

/// One owner's configuration, as a pure state machine (§2.6 to §2.17).
///
/// Every method takes the instant it acts at. A call is answered by a
/// [`Step`]: [`Step::Done`] now, or [`Step::Act`], an act the runtime
/// performs on the device before it calls [`Owner::finish`] with the
/// result. While an act is in flight, every call is `busy` (§2.7). The
/// runtime calls [`Owner::due`] at [`Owner::next_due`], for the deadline's
/// undo and each reach apply.
#[derive(Debug, Clone)]
pub struct Owner {
    service: String,
    instance: String,
    schema: Schema,
    floor_s: u64,
    apply_after: Duration,
    persist: bool,
    file: BTreeMap<Key, (Value, Source)>,
    overlay: BTreeMap<Key, Value>,
    slots: BTreeMap<Key, Slot>,
    revision: u64,
    minted: u64,
    pending: Option<Change>,
    last: Option<Last>,
    keys: Vec<Held>,
    events: Vec<Time>,
    flight: Option<Flight>,
    desired: Option<DesiredReport>,
    whole_seconds: bool,
    /// The deployment epoch, in seconds, under which every deadline and
    /// `apply_at` this owner states must have a code ([`Owner::coded_from`]).
    coded_from: Option<i64>,
    wall_offset: i64,
}

fn key(g: &str, p: &str) -> Key {
    (g.to_owned(), p.to_owned())
}

fn flat<T: Clone>(m: &BTreeMap<String, BTreeMap<String, T>>) -> BTreeMap<Key, T> {
    m.iter()
        .flat_map(|(g, ps)| ps.iter().map(move |(p, v)| (key(g, p), v.clone())))
        .collect()
}

impl Owner {
    /// Starts an owner from its startup values and its persisted layer,
    /// never from a runtime change (§2.12): revision 0, nothing pending.
    ///
    /// # Errors
    ///
    /// A [`StartError`] for a floor of 0, an `apply_after` not below the
    /// floor, more than 16 groups, a name declared twice, bounds that cross,
    /// a startup source other than `file` or `default`, or a layer naming a
    /// parameter the schema does not declare, or a sensitive one in the
    /// persisted layer.
    pub fn start(s: Start) -> Result<Self, StartError> {
        let fail = |m: String| Err(StartError(m));
        if s.floor_s == 0 {
            return fail("the floor is at least 1 s".into());
        }
        if s.apply_after >= Duration::from_secs(s.floor_s) {
            return fail("apply_after must be below the floor, so that a reach change applies before its deadline".into());
        }
        if s.schema.groups.len() > MAX_GROUPS {
            return fail(format!(
                "{} groups, above the contract's {MAX_GROUPS}",
                s.schema.groups.len()
            ));
        }
        for (i, g) in s.schema.groups.iter().enumerate() {
            if g.name.is_empty() || s.schema.groups[..i].iter().any(|h| h.name == g.name) {
                return fail(format!("group {:?} is empty or declared twice", g.name));
            }
            for (j, p) in g.parameters.iter().enumerate() {
                if p.name.is_empty() || g.parameters[..j].iter().any(|q| q.name == p.name) {
                    return fail(format!(
                        "parameter {:?} of {:?} is empty or declared twice",
                        p.name, g.name
                    ));
                }
                if let Kind::Integer {
                    min: Some(a),
                    max: Some(b),
                    ..
                } = p.kind
                    && a > b
                {
                    return fail(format!("{}.{}: min above max", g.name, p.name));
                }
                if !p.kind.declared() {
                    return fail(format!(
                        "{}.{}: its {} kind declares no value",
                        g.name,
                        p.name,
                        p.kind.as_str()
                    ));
                }
            }
        }
        // Each value is kept as its kind reads it: a fixed-point one as the
        // decimal its code spells, so that values compare by their codes
        // (config.v2 §2.2). Every other kind reads a value as it is.
        let mut file = flat(&s.startup);
        let mut overlay = flat(&s.overlay);
        for ((g, p), (v, src)) in &mut file {
            let Some(d) = s.schema.group(g).and_then(|gd| gd.parameter(p)) else {
                return fail(format!(
                    "the startup layer names {g}.{p}, which the schema does not declare"
                ));
            };
            if !matches!(src, Source::File | Source::Default) {
                return fail(format!(
                    "{g}.{p}: a startup value comes from the file or a default"
                ));
            }
            match d
                .kind
                .check(&serde_json::to_value(&*v).unwrap_or(Json::Null))
            {
                Ok(read) => *v = read,
                Err(_) => {
                    return fail(format!(
                        "{g}.{p}: its startup value is not of its kind or bounds"
                    ));
                }
            }
        }
        for ((g, p), v) in &mut overlay {
            match s.schema.group(g).and_then(|gd| gd.parameter(p)) {
                None => {
                    return fail(format!(
                        "the persisted layer names {g}.{p}, which the schema does not declare"
                    ));
                }
                Some(d) if d.sensitive => {
                    return fail(format!("{g}.{p} is sensitive, never persisted"));
                }
                Some(d) => match d
                    .kind
                    .check(&serde_json::to_value(&*v).unwrap_or(Json::Null))
                {
                    Ok(read) => *v = read,
                    Err(_) => {
                        return fail(format!(
                            "{g}.{p}: its persisted value is not of its kind or bounds"
                        ));
                    }
                },
            }
        }
        let mut slots = BTreeMap::new();
        for g in &s.schema.groups {
            for p in &g.parameters {
                let k = key(&g.name, &p.name);
                let slot = match (overlay.get(&k), file.get(&k)) {
                    (Some(v), _) => Slot {
                        value: Some(v.clone()),
                        source: Some(Source::Overlay),
                    },
                    (None, Some((v, src))) => Slot {
                        value: Some(v.clone()),
                        source: Some(*src),
                    },
                    (None, None) => Slot {
                        value: None,
                        source: None,
                    },
                };
                slots.insert(k, slot);
            }
        }
        Ok(Self {
            service: s.service,
            instance: s.instance,
            schema: s.schema,
            floor_s: s.floor_s,
            apply_after: s.apply_after,
            persist: s.persist,
            file,
            overlay,
            slots,
            revision: 0,
            minted: 0,
            pending: None,
            last: None,
            keys: Vec::new(),
            events: s.events,
            flight: None,
            desired: None,
            whole_seconds: false,
            coded_from: None,
            wall_offset: 0,
        })
    }

    /// The owner with every deadline and `apply_at` it states rounded up
    /// to the next whole second, acted on at that instant: `config.v2`'s
    /// times (its §2.8), which [`v2::Owner`] runs this owner under.
    /// `config.v1` keeps milliseconds.
    #[must_use]
    pub fn whole_seconds(mut self) -> Self {
        self.whole_seconds = true;
        self
    }

    /// The owner refusing a change whose deadline or `apply_at` would have
    /// no code under the deployment epoch `epoch`, in seconds (core §7.6:
    /// before the epoch, or 2^32 s or more after it): `unavailable`, cause
    /// `config`, before the device sees anything and with nothing taken
    /// (`config.v2` §2.8, "A time with no code", and §2.5's row 15). A
    /// `set` without a window states no time, and is taken, unless it
    /// joins a change on a `reach` group: a join states its `apply_at`.
    /// [`v2::Owner`] runs this owner under its epoch. `config.v1`'s times are
    /// RFC 3339 text, which bounds none.
    #[must_use]
    pub fn coded_from(mut self, epoch: i64) -> Self {
        self.coded_from = Some(epoch);
        self
    }

    /// `unavailable` for a time `t` this owner would state as `what`, when
    /// it has no code under [`Owner::coded_from`]'s epoch.
    fn uncoded(&self, t: Time, what: &str) -> Option<Refusal> {
        let epoch = self.coded_from?;
        (!v2::coded(t, epoch)).then(|| {
            Refusal::new(
                Code::Unavailable,
                None,
                format!(
                    "the owner's clock leaves this change's {what} ({} ms since the Unix \
                     epoch) with no code under the deployment epoch {epoch} s: a change with a \
                     window, or a join on a reach group, is refused until the clock is set",
                    t.millis()
                ),
            )
        })
    }

    /// An instant this owner states: rounded up under
    /// [`Owner::whole_seconds`].
    fn stated(&self, t: Time) -> Time {
        if self.whole_seconds {
            t.ceil_second()
        } else {
            t
        }
    }

    /// The instant `t` on the clock `now` reads, as this owner acts on it
    /// and as it states it: the stated one is `t` on the wall clock
    /// ([`Owner::set_wall_offset`]), rounded up under
    /// [`Owner::whole_seconds`], and the one acted on is the stated one
    /// back on `now`'s clock, so the wait is never shorter than asked.
    fn instant(&self, t: Time) -> (Time, Time) {
        self.instant_under(t, self.wall_offset)
    }

    /// [`Owner::instant`] under the wall offset `offset`: a pending
    /// change's ([`Change::offset`]).
    fn instant_under(&self, t: Time, offset: i64) -> (Time, Time) {
        let stated = self.stated(t.shifted(offset));
        (stated.shifted(-offset), stated)
    }

    /// Sets how far the wall clock reads ahead of the clock the instants
    /// given to this owner read (`now`), in milliseconds; negative when
    /// behind. 0 at the start: the two are one clock.
    ///
    /// Every window is counted on `now`'s clock: a pending change's
    /// deadline, a reach `apply_at`, the 300 s a key is held (§2.14) and
    /// the hour of the event's rate (§2.17). Only the instants this owner
    /// states are on the wall clock: a deadline and an `apply_at` are
    /// stated at `now` plus their wait, plus the offset at that call. A
    /// runtime counts `now` on a clock that a step of the wall clock does
    /// not move, and sets the offset before each call, so a step moves no
    /// window. A pending change states every instant under the offset it
    /// started with, a join's `apply_at` and an extend's deadline too, so
    /// each is off by a step since, and one reply never mixes two clocks
    /// (§2.8).
    pub fn set_wall_offset(&mut self, ms: i64) {
        self.wall_offset = ms;
    }

    /// How far the wall clock reads ahead of `now`'s, in milliseconds
    /// ([`Owner::set_wall_offset`]).
    #[must_use]
    pub fn wall_offset(&self) -> i64 {
        self.wall_offset
    }

    /// The owner after a restart, as a new instance (§2.12): its startup
    /// values and persisted layer, revision 0, nothing pending, no last
    /// change, no key held. The persisted layer and the published events
    /// survive it.
    #[must_use]
    pub fn restart(&self, instance: impl Into<String>) -> Self {
        let unflat = |m: &BTreeMap<Key, (Value, Source)>| {
            let mut out: BTreeMap<String, BTreeMap<String, (Value, Source)>> = BTreeMap::new();
            for ((g, p), v) in m {
                out.entry(g.clone())
                    .or_default()
                    .insert(p.clone(), v.clone());
            }
            out
        };
        let mut overlay: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
        for ((g, p), v) in &self.overlay {
            overlay
                .entry(g.clone())
                .or_default()
                .insert(p.clone(), v.clone());
        }
        let mut next = Self::start(Start {
            service: self.service.clone(),
            instance: instance.into(),
            schema: self.schema.clone(),
            startup: unflat(&self.file),
            overlay,
            floor_s: self.floor_s,
            apply_after: self.apply_after,
            persist: self.persist,
            events: self.events.clone(),
        })
        .expect("a start that succeeded once succeeds again");
        next.whole_seconds = self.whole_seconds;
        next.coded_from = self.coded_from;
        next.wall_offset = self.wall_offset;
        next
    }

    /// The schema.
    #[must_use]
    pub fn schema(&self) -> &Schema {
        &self.schema
    }

    /// The instance id.
    #[must_use]
    pub fn instance(&self) -> &str {
        &self.instance
    }

    /// The revision.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Whether an act is in flight.
    #[must_use]
    pub fn in_flight(&self) -> bool {
        self.flight.is_some()
    }

    /// The next instant [`Owner::due`] has something to do: the earliest
    /// reach `apply_at`, or the deadline, on the clock `now` reads.
    #[must_use]
    pub fn next_due(&self) -> Option<Time> {
        let ch = self.pending.as_ref()?;
        let apply = ch.waiting.iter().map(|w| w.apply_at).min();
        Some(apply.map_or(ch.deadline, |a| a.min(ch.deadline)))
    }

    /// The pending change's deadline as it was stated, on the wall clock
    /// as it read when the change started, if a change is pending.
    #[must_use]
    pub fn deadline(&self) -> Option<Time> {
        self.pending.as_ref().map(|c| c.stated)
    }

    /// The instant the pending change's undo is due, on the clock `now`
    /// reads, if a change is pending: [`Owner::deadline`] less the wall
    /// offset it was stated under.
    #[must_use]
    pub fn undo_due(&self) -> Option<Time> {
        self.pending.as_ref().map(|c| c.deadline)
    }

    /// The `apply_at` of the last reach group to join the pending change
    /// that has not applied yet, as it was stated, if one waits: `None`
    /// when the change is applied, or when none is pending (`config.v2`
    /// §2.9).
    #[must_use]
    pub fn apply_at(&self) -> Option<Time> {
        self.pending.as_ref()?.waiting.last().map(|w| w.stated)
    }

    /// Sets the desired report the view and the status carry (§2.18).
    pub fn report_desired(&mut self, report: Option<DesiredReport>) {
        self.desired = report;
    }

    /// The desired report the view and the status carry (§2.18).
    #[must_use]
    pub fn desired(&self) -> Option<&DesiredReport> {
        self.desired.as_ref()
    }

    /// The instants of the change events published within the last hour
    /// at `now`, oldest first (§2.17): what the next instance starts from
    /// ([`Start::events`]), so that the event's rate, which a re-mint does
    /// not reset (core §2.7), holds across a restart.
    #[must_use]
    pub fn published(&self, now: Time) -> Vec<Time> {
        let mut out: Vec<Time> = self
            .events
            .iter()
            .copied()
            .filter(|e| now.within(*e, RATE_PERIOD))
            .collect();
        out.sort();
        out
    }

    /// What converging `doc` asks next (§2.18): wait while a change is
    /// pending or an act is in flight; the document refused whole
    /// ([`check_desired`]); one `set` without a window on the first group,
    /// in the bytewise order of the group names, whose values differ from
    /// the running ones; or converged. Called again after each `set`, it
    /// moves to the next group, since the one applied no longer differs.
    #[must_use]
    pub fn converge(&self, doc: &DesiredConfig) -> Converge {
        if self.pending.is_some() || self.flight.is_some() {
            return Converge::Wait;
        }
        if let Err(refusal) = check_desired(&self.schema, doc) {
            return Converge::Refused(DesiredReport {
                observed_revision: doc.revision,
                outcome: DesiredOutcome::Refused,
                refusal: Some(refusal),
            });
        }
        for (g, params) in &doc.values {
            let Some(decl) = self.schema.group(g) else {
                continue;
            };
            let differ: BTreeMap<String, Json> = params
                .iter()
                .filter(|(p, v)| {
                    let wanted = decl.parameter(p).and_then(|d| d.kind.check(v).ok());
                    let running = self.slots.get(&key(g, p)).and_then(|s| s.value.as_ref());
                    wanted.as_ref() != running
                })
                .map(|(p, v)| (p.clone(), v.clone()))
                .collect();
            if !differ.is_empty() {
                return Converge::Set {
                    group: g.clone(),
                    request: SetRequest {
                        values: differ,
                        ..SetRequest::default()
                    },
                };
            }
        }
        Converge::Converged(DesiredReport {
            observed_revision: doc.revision,
            outcome: DesiredOutcome::Converged,
            refusal: None,
        })
    }

    /// What the validators read of the owner's state at `now`.
    #[must_use]
    pub fn facts(&self, now: Time) -> Facts<'_> {
        Facts {
            revision: self.revision,
            pending: self.pending.as_ref().map(|c| PendingFacts {
                token: &c.token,
                applied: c.waiting.is_empty(),
                deadline_passed: now >= c.deadline,
            }),
            last_change: self.last.as_ref().map(|l| LastFacts {
                token: &l.token,
                set_sensitive: l.sensitive,
            }),
            persist: self.persist,
            in_flight: self.flight.is_some(),
        }
    }

    /// A value the device read back, as its parameter's kind reads it
    /// (`config.v2` §2.2, "Equal values"): a fixed-point value as the
    /// decimal its code spells. A value the kind does not read, or one of a
    /// parameter the schema does not declare, is kept as the device gave it.
    fn spelt(&self, k: &Key, v: &Value) -> Value {
        self.schema
            .group(&k.0)
            .and_then(|g| g.parameter(&k.1))
            .and_then(|d| {
                d.kind
                    .check(&serde_json::to_value(v).unwrap_or(Json::Null))
                    .ok()
            })
            .unwrap_or_else(|| v.clone())
    }

    fn startup_value(&self, k: &Key) -> Option<(Value, Source)> {
        self.overlay
            .get(k)
            .map(|v| (v.clone(), Source::Overlay))
            .or_else(|| self.file.get(k).cloned())
    }

    /// A parameter's startup value and its source (§2.12): the persisted
    /// layer's, else the startup file's or the default. `None` for a
    /// parameter that starts unknown, or that the schema does not declare.
    #[must_use]
    pub fn startup(&self, group: &str, parameter: &str) -> Option<(Value, Source)> {
        self.startup_value(&key(group, parameter))
    }

    /// The document a delete reverts the owner to, when `desired.v1` feeds
    /// it (`desired.v1` §2.16, text 0.3): each parameter of `named` (the
    /// ones the documents it acted on named) at its startup value, the
    /// persisted layer's, else the startup file's or the default; one that
    /// starts unknown is left out, and keeps its running value. Converged
    /// as any document is ([`Owner::converge`]): one `set` without a window
    /// per group whose running values differ, nothing for one that already
    /// runs its startup values.
    #[must_use]
    pub fn baseline_document<'n>(
        &self,
        named: impl IntoIterator<Item = (&'n str, &'n str)>,
    ) -> DesiredConfig {
        let mut values: BTreeMap<String, BTreeMap<String, Json>> = BTreeMap::new();
        for (g, p) in named {
            if let Some((v, _)) = self.startup(g, p) {
                values
                    .entry(g.to_owned())
                    .or_default()
                    .insert(p.to_owned(), serde_json::to_value(&v).unwrap_or(Json::Null));
            }
        }
        DesiredConfig {
            revision: 0,
            values,
        }
    }

    /// What a re-mint returns the device to first (§2.12, "A re-mint is a
    /// restart"): each parameter whose running value is not its startup
    /// value, unknown included, at its startup value (the persisted
    /// layer's, else the startup file's or the default), in the schema's
    /// order. Empty when the device runs its startup values. `Err` names
    /// the first parameter that runs a value but starts unknown, which
    /// nothing returns it to. Read with nothing pending: a pending change
    /// is cancelled first.
    ///
    /// # Errors
    ///
    /// `(group, parameter)` of a parameter with a running value and no
    /// startup value.
    pub fn restart_plan(&self) -> Result<Vec<Restore>, (String, String)> {
        let mut plan = Vec::new();
        for g in &self.schema.groups {
            for p in &g.parameters {
                let k = key(&g.name, &p.name);
                let running = self.slots.get(&k).and_then(|s| s.value.as_ref());
                match (running, self.startup_value(&k)) {
                    (r, Some((v, _))) if r != Some(&v) => plan.push(Restore {
                        group: g.name.clone(),
                        parameter: p.name.clone(),
                        value: v,
                    }),
                    (Some(_), None) => return Err(k),
                    _ => {}
                }
            }
        }
        Ok(plan)
    }

    fn render(&self, slots: &BTreeMap<Key, Slot>) -> ConfigView {
        let groups = self
            .schema
            .groups
            .iter()
            .map(|g| GroupView {
                name: g.name.clone(),
                class: g.class,
                description: g.description.clone(),
                writable: g.writable,
                parameters: g
                    .parameters
                    .iter()
                    .map(|d| {
                        let k = key(&g.name, &d.name);
                        let slot = slots.get(&k);
                        let value = slot.and_then(|s| s.value.clone());
                        let startup = self.startup_value(&k).map(|(v, _)| v);
                        Parameter {
                            name: d.name.clone(),
                            kind: d.kind.clone(),
                            description: d.description.clone(),
                            sensitive: d.sensitive,
                            value: if d.sensitive { None } else { value.clone() },
                            source: slot.and_then(|s| s.source),
                            startup: match (d.sensitive, value, startup) {
                                (false, Some(v), Some(s)) if v != s => Some(s),
                                _ => None,
                            },
                        }
                    })
                    .collect(),
            })
            .collect();
        ConfigView {
            service: self.service.clone(),
            instance: self.instance.clone(),
            revision: self.revision,
            confirm_floor_s: self.floor_s,
            pending: self.pending.as_ref().map(|c| Pending {
                token: c.token.clone(),
                groups: c.groups.clone(),
                deadline: c.stated.rfc3339(),
                applied: c.waiting.is_empty(),
            }),
            last_change: self.last.as_ref().map(|l| LastChange {
                token: l.token.clone(),
                groups: l.groups.clone(),
            }),
            desired: self.desired.clone(),
            groups,
        }
    }

    /// The read-back (§2.3).
    #[must_use]
    pub fn view(&self) -> ConfigView {
        self.render(&self.slots)
    }

    /// The compact status, the view's projection (§2.19).
    #[must_use]
    pub fn status(&self) -> ConfigStatus {
        ConfigStatus::of(&self.view())
    }

    fn control_reply(&self, answer: Answer) -> Reply {
        let view = self.view();
        Reply::Control(match answer {
            Answer::View => ControlReply::View(Box::new(view)),
            Answer::Status => ControlReply::Status(Box::new(ConfigStatus::of(&view))),
        })
    }

    fn mint(&mut self) -> String {
        self.minted += 1;
        format!("{}-{}", self.instance, self.minted)
    }

    fn rate_spent(&self, now: Time) -> bool {
        self.events
            .iter()
            .filter(|e| now.within(**e, RATE_PERIOD))
            .count()
            >= RATE
    }

    fn edits(&self, groups: &[String], edits: &BTreeMap<Key, EditRec>) -> Vec<Edit> {
        groups
            .iter()
            .flat_map(|g| {
                edits
                    .iter()
                    .filter(move |((eg, _), _)| eg == g)
                    .map(|((eg, ep), r)| {
                        if r.sensitive {
                            Edit {
                                group: eg.clone(),
                                parameter: ep.clone(),
                                old: None,
                                new: None,
                                redacted: true,
                            }
                        } else {
                            Edit {
                                group: eg.clone(),
                                parameter: ep.clone(),
                                old: r.old.clone(),
                                new: Some(r.new.clone()),
                                redacted: false,
                            }
                        }
                    })
            })
            .collect()
    }

    fn event(
        &mut self,
        now: Time,
        token: &str,
        outcome: Outcome,
        edits: Vec<Edit>,
        call: &Call,
    ) -> ConfigChangeEvent {
        self.events.retain(|e| now.within(*e, RATE_PERIOD));
        self.events.push(now);
        ConfigChangeEvent {
            service: self.service.clone(),
            instance: self.instance.clone(),
            revision: self.revision,
            token: token.to_owned(),
            outcome,
            edits,
            actor: call.actor.clone(),
            request_id: call.request_id.clone(),
            claimed_source: None,
        }
    }

    fn is_sensitive(&self, k: &Key) -> bool {
        self.schema
            .group(&k.0)
            .is_some_and(|g| g.is_sensitive(&k.1))
    }

    /// Records the values a change sets, keeping each parameter's value
    /// before the change from its first set.
    fn record(
        &self,
        edits: &mut BTreeMap<Key, EditRec>,
        group: &str,
        values: &BTreeMap<String, Value>,
        applied: bool,
    ) {
        for (p, v) in values {
            let k = key(group, p);
            let sensitive = self.is_sensitive(&k);
            match edits.get_mut(&k) {
                Some(r) => {
                    r.new = v.clone();
                    r.applied |= applied;
                }
                None => {
                    let slot = self.slots.get(&k);
                    edits.insert(
                        k,
                        EditRec {
                            old: slot.and_then(|s| s.value.clone()),
                            old_source: slot.and_then(|s| s.source),
                            new: v.clone(),
                            applied,
                            sensitive,
                        },
                    );
                }
            }
        }
    }

    fn write(&mut self, group: &str, values: &BTreeMap<String, Value>) {
        for (p, v) in values {
            self.slots.insert(
                key(group, p),
                Slot {
                    value: Some(v.clone()),
                    source: Some(Source::Runtime),
                },
            );
        }
        self.revision += 1;
    }

    fn forget_keys(&mut self, now: Time) {
        self.keys.retain(|h| now.within(h.at, KEY_HELD));
    }

    fn hold(&mut self, now: Time, group: &str, req: &SetRequest, answer: &Result<Reply, Refusal>) {
        if let Some(k) = &req.idempotency_key
            && !self.keys.iter().any(|h| &h.key == k)
        {
            self.keys.push(Held {
                key: k.clone(),
                group: group.to_owned(),
                request: req.clone(),
                answer: answer.clone(),
                at: now,
            });
        }
    }

    /// Whether a `set` of `group` with `req` would be answered now with the
    /// first answer its idempotency key holds (§2.14): what [`Owner::set`]
    /// replays, read without a change. A runtime that keeps the bytes it
    /// sent then sends them again, the first answer's as-of mark included
    /// (core §5.1, "An answer sent again").
    #[must_use]
    pub fn replays(&self, now: Time, group: &str, req: &SetRequest) -> bool {
        if check_set_shape(req).is_err() || self.flight.is_some() {
            return false;
        }
        req.idempotency_key.as_ref().is_some_and(|k| {
            self.held(now, k)
                .is_some_and(|h| h.group == group && h.request == *req)
        })
    }

    /// Whether the owner holds a first answer for idempotency key `key` at
    /// `now` (§2.14): within 300 s of it.
    #[must_use]
    pub fn holds_key(&self, now: Time, key: &str) -> bool {
        self.held(now, key).is_some()
    }

    fn held(&self, now: Time, key: &str) -> Option<&Held> {
        self.keys
            .iter()
            .find(|h| h.key == key && now.within(h.at, KEY_HELD))
    }

    /// A `set` (§2.5, §2.9): answered now, or an [`Act::Apply`] for a hot
    /// group, whose reply comes with [`Owner::finish`].
    pub fn set(&mut self, now: Time, group: &str, req: &SetRequest, call: &Call) -> Step {
        let refuse = |r: Refusal| {
            Step::Done(Done {
                reply: Some(Err(r)),
                events: Vec::new(),
            })
        };
        if let Err(r) = check_set_shape(req) {
            return refuse(r);
        }
        if self.flight.is_some() {
            return refuse(in_flight());
        }
        self.forget_keys(now);
        if let Some(k) = &req.idempotency_key
            && let Some(h) = self.keys.iter().find(|h| &h.key == k)
        {
            return if h.group == group && h.request == *req {
                Step::Done(Done {
                    reply: Some(h.answer.clone()),
                    events: Vec::new(),
                })
            } else {
                refuse(Refusal::new(
                    Code::InvalidRequest,
                    Some(Field::member("idempotency_key")),
                    "this idempotency key was used for another request within 300 s",
                ))
            };
        }
        let step = self.admit(now, group, req, call);
        if let Step::Done(Done {
            reply: Some(answer),
            ..
        }) = &step
        {
            self.hold(now, group, req, answer);
        }
        step
    }

    fn admit(&mut self, now: Time, group: &str, req: &SetRequest, call: &Call) -> Step {
        let refuse = |r: Refusal| {
            Step::Done(Done {
                reply: Some(Err(r)),
                events: Vec::new(),
            })
        };
        let facts = self.facts(now);
        let a = match check_rows(&self.schema, &facts, group, req) {
            Ok(a) => a,
            Err(r) => return refuse(r),
        };
        if a.dry_run {
            let mut slots = self.slots.clone();
            for (p, v) in &a.values {
                slots.insert(
                    key(group, p),
                    Slot {
                        value: Some(v.clone()),
                        source: Some(Source::Runtime),
                    },
                );
            }
            return Step::Done(Done {
                reply: Some(Ok(Reply::Set(SetReply::Applied(Box::new(
                    self.render(&slots),
                ))))),
                events: Vec::new(),
            });
        }
        if !a.joins && self.rate_spent(now) {
            return refuse(Refusal::busy(format!(
                "{RATE} change events within the last hour: the event's rate is spent; call again later"
            )));
        }
        match a.class {
            Class::Hot => {
                if let Some(cs) = req.confirm_s
                    && let Some(r) = self.uncoded(
                        self.instant(deadline(now, window(cs, self.floor_s))).1,
                        "deadline",
                    )
                {
                    return refuse(r);
                }
                self.flight = Some(Flight::Set {
                    group: group.to_owned(),
                    request: req.clone(),
                    call: call.clone(),
                    values: a.values.clone(),
                    received: now,
                });
                Step::Act(Act::Apply {
                    group: group.to_owned(),
                    values: a.values,
                })
            }
            Class::Reach => {
                if a.joins {
                    // On the change's clock, as its deadline is (§2.8).
                    let (deadline, offset) = self
                        .pending
                        .as_ref()
                        .map_or((now, self.wall_offset), |c| (c.deadline, c.offset));
                    let (apply_at, apply_stated) =
                        self.instant_under(now.plus(self.apply_after), offset);
                    if apply_at >= deadline {
                        return refuse(Refusal::busy(
                            "this group could not apply before the pending change's deadline; extend the change first",
                        ));
                    }
                    if let Some(r) = self.uncoded(apply_stated, "apply_at") {
                        return refuse(r);
                    }
                    let mut ch = self.pending.take().expect("a join has a pending change");
                    self.record(&mut ch.edits, group, &a.values, false);
                    if !ch.groups.iter().any(|g| g == group) {
                        ch.groups.push(group.to_owned());
                    }
                    ch.waiting.push(Wait {
                        group: group.to_owned(),
                        values: a.values,
                        apply_at,
                        stated: apply_stated,
                    });
                    let reply = PendingReply {
                        token: ch.token.clone(),
                        apply_at: apply_stated.rfc3339(),
                        deadline: ch.stated.rfc3339(),
                    };
                    self.pending = Some(ch);
                    Step::Done(Done {
                        reply: Some(Ok(Reply::Set(SetReply::Pending(reply)))),
                        events: Vec::new(),
                    })
                } else {
                    let (apply_at, apply_stated) = self.instant(now.plus(self.apply_after));
                    let w = window(req.confirm_s.expect("row 10: a window"), self.floor_s);
                    let (deadline, stated) = self.instant(deadline(now, w));
                    if let Some(r) = self
                        .uncoded(apply_stated, "apply_at")
                        .or_else(|| self.uncoded(stated, "deadline"))
                    {
                        return refuse(r);
                    }
                    let token = self.mint();
                    let mut edits = BTreeMap::new();
                    self.record(&mut edits, group, &a.values, false);
                    self.pending = Some(Change {
                        token: token.clone(),
                        groups: vec![group.to_owned()],
                        deadline,
                        stated,
                        offset: self.wall_offset,
                        call: call.clone(),
                        edits,
                        waiting: vec![Wait {
                            group: group.to_owned(),
                            values: a.values,
                            apply_at,
                            stated: apply_stated,
                        }],
                    });
                    Step::Done(Done {
                        reply: Some(Ok(Reply::Set(SetReply::Pending(PendingReply {
                            token,
                            apply_at: apply_stated.rfc3339(),
                            deadline: stated.rfc3339(),
                        })))),
                        events: Vec::new(),
                    })
                }
            }
            Class::Contract => unreachable!("row 8 refuses a contract group"),
        }
    }

    /// `confirm` (§2.10): always answered now.
    pub fn confirm(&mut self, now: Time, req: &ControlRequest, _call: &Call) -> Step {
        if let Err(r) = validate_control(ControlOp::Confirm, &self.facts(now), req) {
            return Step::Done(Done {
                reply: Some(Err(r)),
                events: Vec::new(),
            });
        }
        let ch = self.pending.take().expect("validated: a change is pending");
        let edits = self.edits(&ch.groups, &ch.edits);
        let ev = self.event(now, &ch.token, Outcome::Confirmed, edits, &ch.call);
        self.last = Some(Last::of(ch.token.clone(), ch.groups.clone(), &ch.edits));
        Step::Done(Done {
            reply: Some(Ok(self.control_reply(req.answer.unwrap_or_default()))),
            events: vec![ev],
        })
    }

    /// `extend` (§2.10): always answered now; the deadline moves to `now`
    /// plus the window, earlier or later.
    pub fn extend(&mut self, now: Time, req: &ControlRequest, _call: &Call) -> Step {
        if let Err(r) = validate_control(ControlOp::Extend, &self.facts(now), req) {
            return Step::Done(Done {
                reply: Some(Err(r)),
                events: Vec::new(),
            });
        }
        let w = window(req.confirm_s.expect("validated: a window"), self.floor_s);
        if let Some(offset) = self.pending.as_ref().map(|c| c.offset) {
            let (at, stated) = self.instant_under(deadline(now, w), offset);
            if let Some(r) = self.uncoded(stated, "deadline") {
                return Step::Done(Done {
                    reply: Some(Err(r)),
                    events: Vec::new(),
                });
            }
            let ch = self.pending.as_mut().expect("a change is pending");
            ch.deadline = at;
            ch.stated = stated;
        }
        Step::Done(Done {
            reply: Some(Ok(self.control_reply(req.answer.unwrap_or_default()))),
            events: Vec::new(),
        })
    }

    /// `cancel` (§2.10): the undo now, an [`Act::Undo`] when something of
    /// the change is applied, else answered now.
    pub fn cancel(&mut self, now: Time, req: &ControlRequest, _call: &Call) -> Step {
        if let Err(r) = validate_control(ControlOp::Cancel, &self.facts(now), req) {
            return Step::Done(Done {
                reply: Some(Err(r)),
                events: Vec::new(),
            });
        }
        self.end_by_undo(now, UndoWhy::Cancel(req.answer.unwrap_or_default()))
    }

    /// Admits a `persist` (§2.13): the entries to write. Nothing changes
    /// until [`Owner::persisted`]; a write that fails is the runtime's
    /// `internal`.
    ///
    /// # Errors
    ///
    /// The [`Refusal`].
    pub fn persist_plan(&self, now: Time, req: &ControlRequest) -> Result<PersistPlan, Refusal> {
        validate_control(ControlOp::Persist, &self.facts(now), req)?;
        let last = self.last.as_ref().expect("validated: a last change");
        // The values the last change set, never the running ones: a pending
        // change may run another since (§2.13, text 0.2, F-111).
        let mut entries: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
        for ((g, p), v) in &last.values {
            entries
                .entry(g.clone())
                .or_default()
                .insert(p.clone(), v.clone());
        }
        Ok(PersistPlan {
            token: last.token.clone(),
            entries,
            answer: req.answer.unwrap_or_default(),
        })
    }

    /// Commits a `persist` whose entries the runtime wrote (§2.13): a
    /// parameter that runs the value persisted reads `source: overlay`,
    /// unless an applied group of a pending change holds it, which keeps
    /// its value and source and shows the persisted value as `startup`;
    /// and a pending change's value before it, when it is the value
    /// persisted, restores at `source: overlay` (text 0.2, F-111). No
    /// revision, no event.
    pub fn persisted(&mut self, plan: PersistPlan) -> Done {
        for (g, ps) in &plan.entries {
            for (p, v) in ps {
                let k = key(g, p);
                self.overlay.insert(k.clone(), v.clone());
                let pending = self.pending.as_mut().and_then(|c| c.edits.get_mut(&k));
                let held = pending.as_ref().is_some_and(|r| r.applied);
                if let Some(r) = pending
                    && r.old.as_ref() == Some(v)
                {
                    r.old_source = Some(Source::Overlay);
                }
                if !held
                    && let Some(s) = self.slots.get_mut(&k)
                    && s.value.as_ref() == Some(v)
                {
                    s.source = Some(Source::Overlay);
                }
            }
        }
        Done {
            reply: Some(Ok(self.control_reply(plan.answer))),
            events: Vec::new(),
        }
    }

    /// The act owed at `now`, if any (§2.9, §2.11): the deadline's undo,
    /// or else the earliest reach apply whose `apply_at` has come. A change
    /// with nothing applied ends at its deadline without an act. `None`
    /// while an act is in flight, or when nothing is owed.
    pub fn due(&mut self, now: Time) -> Option<Step> {
        if self.flight.is_some() {
            return None;
        }
        if now >= self.pending.as_ref()?.deadline {
            return Some(self.end_by_undo(now, UndoWhy::Deadline));
        }
        let ch = self.pending.as_mut()?;
        let i = ch
            .waiting
            .iter()
            .enumerate()
            .filter(|(_, w)| w.apply_at <= now)
            .min_by_key(|(i, w)| (w.apply_at, *i))
            .map(|(i, _)| i)?;
        let w = ch.waiting.remove(i);
        let act = Act::Apply {
            group: w.group.clone(),
            values: w.values.clone(),
        };
        self.flight = Some(Flight::Apply(w));
        Some(Step::Act(act))
    }

    /// Ends the pending change by its undo: an act over its applied groups,
    /// or, with none applied, `rolled-back` at once (§2.11).
    fn end_by_undo(&mut self, now: Time, why: UndoWhy) -> Step {
        let Some(ch) = self.pending.as_mut() else {
            return Step::Done(Done::default());
        };
        ch.waiting.clear();
        let plan: Vec<Key> = ch
            .edits
            .iter()
            .filter(|(_, r)| r.applied)
            .map(|(k, _)| k.clone())
            .collect();
        if plan.is_empty() {
            let ch = self.pending.take().expect("checked above");
            let edits = self.edits(&ch.groups, &ch.edits);
            let ev = self.event(now, &ch.token, Outcome::RolledBack, edits, &ch.call);
            let reply = match why {
                UndoWhy::Cancel(answer) => Some(Ok(self.control_reply(answer))),
                _ => None,
            };
            return Step::Done(Done {
                reply,
                events: vec![ev],
            });
        }
        let ch = self.pending.as_ref().expect("checked above");
        let restore = plan
            .iter()
            .filter_map(|k| {
                let r = &ch.edits[k];
                let value = r
                    .old
                    .clone()
                    .or_else(|| self.startup_value(k).map(|(v, _)| v))?;
                Some(Restore {
                    group: k.0.clone(),
                    parameter: k.1.clone(),
                    value,
                })
            })
            .collect();
        self.flight = Some(Flight::Undo { why, plan });
        Step::Act(Act::Undo { restore })
    }

    /// Reports the device's result for the act in flight, and answers what
    /// it owed: a `set`'s reply, a `cancel`'s, the events of a change it
    /// ended, or a next act (the undo after a reach apply that failed).
    pub fn finish(&mut self, now: Time, result: DeviceResult) -> Step {
        let Some(flight) = self.flight.take() else {
            return Step::Done(Done::default());
        };
        match flight {
            Flight::Set {
                group,
                request,
                call,
                values,
                received,
            } => {
                let done = match result {
                    DeviceResult::Ok => {
                        self.applied_hot(now, &group, &request, &call, &values, received)
                    }
                    DeviceResult::Refused(words) | DeviceResult::Failed { words, .. } => {
                        let detail = device_detail(&self.schema, &group, &request, Some(&words));
                        Done {
                            reply: Some(Err(Refusal::app(
                                ErrorCode::DeviceRefused,
                                detail,
                                format!("the device refused group {group:?}"),
                            ))),
                            events: Vec::new(),
                        }
                    }
                };
                if let Some(answer) = &done.reply {
                    self.hold(now, &group, &request, answer);
                }
                Step::Done(done)
            }
            Flight::Apply(w) => match result {
                DeviceResult::Ok => {
                    self.write(&w.group, &w.values);
                    if let Some(ch) = self.pending.as_mut() {
                        for p in w.values.keys() {
                            if let Some(r) = ch.edits.get_mut(&key(&w.group, p)) {
                                r.applied = true;
                            }
                        }
                    }
                    Step::Done(Done::default())
                }
                DeviceResult::Refused(_) | DeviceResult::Failed { .. } => {
                    self.end_by_undo(now, UndoWhy::Failed)
                }
            },
            Flight::Undo { why, plan } => {
                let ch = self
                    .pending
                    .take()
                    .expect("an undo ends the pending change");
                let outcome = match &result {
                    DeviceResult::Ok => {
                        for k in &plan {
                            let r = &ch.edits[k];
                            let (value, source) = match &r.old {
                                Some(v) => (Some(v.clone()), r.old_source),
                                None => match self.startup_value(k) {
                                    Some((v, s)) => (Some(v), Some(s)),
                                    None => (None, None),
                                },
                            };
                            self.slots.insert(k.clone(), Slot { value, source });
                        }
                        Outcome::RolledBack
                    }
                    DeviceResult::Refused(_) | DeviceResult::Failed { .. } => {
                        let empty = BTreeMap::new();
                        let readback = match &result {
                            DeviceResult::Failed { readback, .. } => readback,
                            _ => &empty,
                        };
                        for k in &plan {
                            let r = &ch.edits[k];
                            // The read-back is held as its kind reads it,
                            // as a startup value is: a fixed-point `14.50`
                            // is the `14.5` held before the change.
                            let read = readback
                                .get(&k.0)
                                .and_then(|ps| ps.get(&k.1))
                                .map(|v| self.spelt(k, v));
                            let slot = match read {
                                Some(v) => {
                                    let source = if Some(&v) == r.old.as_ref() {
                                        r.old_source
                                    } else {
                                        Some(Source::Runtime)
                                    };
                                    Slot {
                                        value: Some(v),
                                        source,
                                    }
                                }
                                None => Slot {
                                    value: None,
                                    source: None,
                                },
                            };
                            self.slots.insert(k.clone(), slot);
                        }
                        Outcome::Partial
                    }
                };
                self.revision += 1;
                let edits = self.edits(&ch.groups, &ch.edits);
                let ev = self.event(now, &ch.token, outcome, edits, &ch.call);
                let reply = match why {
                    UndoWhy::Cancel(answer) => Some(Ok(self.control_reply(answer))),
                    UndoWhy::Deadline | UndoWhy::Failed => None,
                };
                Step::Done(Done {
                    reply,
                    events: vec![ev],
                })
            }
        }
    }

    fn applied_hot(
        &mut self,
        now: Time,
        group: &str,
        request: &SetRequest,
        call: &Call,
        values: &BTreeMap<String, Value>,
        received: Time,
    ) -> Done {
        let mut events = Vec::new();
        if let Some(mut ch) = self.pending.take() {
            self.record(&mut ch.edits, group, values, true);
            if !ch.groups.iter().any(|g| g == group) {
                ch.groups.push(group.to_owned());
            }
            self.pending = Some(ch);
            self.write(group, values);
        } else {
            let mut edits = BTreeMap::new();
            self.record(&mut edits, group, values, true);
            self.write(group, values);
            let token = self.mint();
            let groups = vec![group.to_owned()];
            if let Some(cs) = request.confirm_s {
                let (deadline, stated) = self.instant(deadline(received, window(cs, self.floor_s)));
                self.pending = Some(Change {
                    token,
                    groups,
                    deadline,
                    stated,
                    offset: self.wall_offset,
                    call: call.clone(),
                    edits,
                    waiting: Vec::new(),
                });
            } else {
                let list = self.edits(&groups, &edits);
                events.push(self.event(now, &token, Outcome::Applied, list, call));
                self.last = Some(Last::of(token, groups, &edits));
            }
        }
        Done {
            reply: Some(Ok(Reply::Set(SetReply::Applied(Box::new(self.view()))))),
            events,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_spells_and_reads_rfc3339() {
        assert_eq!(Time::from_millis(0).rfc3339(), "1970-01-01T00:00:00.000Z");
        assert_eq!(Time::from_millis(-1).rfc3339(), "1969-12-31T23:59:59.999Z");
        let t = Time::parse("2028-02-29T12:34:56.789Z").unwrap();
        assert_eq!(t.rfc3339(), "2028-02-29T12:34:56.789Z");
        assert_eq!(
            Time::parse("2026-10-18T14:00:00+02:00"),
            Time::parse("2026-10-18T12:00:00Z")
        );
        assert_eq!(
            Time::parse("2026-10-18t12:00:00.1234z").map(Time::millis),
            Time::parse("2026-10-18T12:00:00.123Z").map(Time::millis)
        );
        for bad in [
            "2027-02-29T00:00:00Z",
            "2026-13-01T00:00:00Z",
            "2026-10-18 12:00:00Z",
            "2026-10-18T12:00:00",
            "2026-10-18T12:00:00.Z",
            "2026-10-18T24:00:00Z",
            "",
        ] {
            assert_eq!(Time::parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_kind_reads_json_as_the_profile_does() {
        let int = Kind::Integer {
            min: Some(0),
            max: Some(10),
            unit: None,
        };
        assert_eq!(int.check(&serde_json::json!(10)), Ok(Value::Integer(10)));
        assert_eq!(int.check(&serde_json::json!(11)), Err(Misfit::Above(10)));
        assert_eq!(int.check(&serde_json::json!(2.0)), Err(Misfit::Kind));
        assert_eq!(int.check(&serde_json::json!(u64::MAX)), Err(Misfit::Range));
        assert_eq!(Kind::Bool.check(&serde_json::json!(1)), Err(Misfit::Kind));
        assert_eq!(Kind::text().check(&Json::Null), Err(Misfit::Kind));
        // A bound counts bytes of UTF-8, and is never on config.v1's wire.
        let name = Kind::bounded_text(8);
        assert_eq!(
            name.check(&serde_json::json!("Zürichs")),
            Ok(Value::Text("Zürichs".into()))
        );
        assert_eq!(
            name.check(&serde_json::json!("Zürichse")),
            Err(Misfit::TooLong(8))
        );
        assert_eq!(
            name.check(&serde_json::json!("")),
            Ok(Value::Text(String::new()))
        );
        assert_eq!(name.check(&serde_json::json!(7)), Err(Misfit::Kind));
        assert_eq!(
            serde_json::to_value(&name).unwrap(),
            serde_json::json!({"kind": "text"})
        );
        assert_eq!(
            serde_json::from_value::<Kind>(serde_json::json!({"kind": "text", "max_bytes": 8}))
                .unwrap(),
            Kind::text()
        );
        assert!(name.declared() && Kind::text().declared());
        assert!(!Kind::bounded_text(0).declared() && !Kind::bounded_text(256).declared());
    }

    /// config.v2 §2.2, "What a writer takes": an enum's value is one of
    /// its names, and a fixed-point value is rounded to its code and read
    /// back, so two spellings of one value are one value.
    #[test]
    fn an_enum_and_a_fixed_kind_read_a_value_as_its_code_spells_it() {
        use serde_json::json;
        let mode = Kind::Enum {
            values: vec!["lora".into(), "fsk".into()],
        };
        assert_eq!(mode.check(&json!("fsk")), Ok(Value::Text("fsk".into())));
        for bad in [json!("LoRa"), json!(1), Json::Null, json!(true)] {
            assert_eq!(mode.check(&bad), Err(Misfit::Kind), "{bad}");
        }
        let d = |s: &str| Decimal::parse(s).expect("a decimal");
        let power = Kind::Fixed {
            min: d("-9"),
            max: d("22"),
            resolution: d("0.5"),
            unit: Some("dBm".into()),
        };
        let text = |s: &str| Ok(Value::Text(s.into()));
        for same in [json!("14.5"), json!("14.50"), json!(14.5), json!("1.45e1")] {
            assert_eq!(power.check(&same), text("14.5"), "{same}");
        }
        assert_eq!(power.check(&json!("14.26")), text("14.5"));
        assert_eq!(power.check(&json!(14)), text("14"));
        // A tie goes to the even code: 0 below the minimum, 62 above the maximum.
        assert_eq!(power.check(&json!("-9.25")), text("-9"));
        assert_eq!(power.check(&json!("22.25")), text("22"));
        assert_eq!(power.check(&json!("-9.26")), Err(Misfit::NoCode));
        assert_eq!(power.check(&json!(22.26)), Err(Misfit::NoCode));
        for bad in [json!("+14.5"), json!("error"), json!(true), Json::Null] {
            assert_eq!(power.check(&bad), Err(Misfit::Kind), "{bad}");
        }
        // Neither kind is config.v1's: its wire writes one, and reads none.
        assert_eq!(
            serde_json::to_value(&power).expect("written"),
            json!({"kind": "fixed", "min": "-9", "max": "22", "resolution": "0.5", "unit": "dBm"})
        );
        assert!(serde_json::from_value::<Kind>(json!({"kind": "enum", "values": ["a"]})).is_err());
        assert!(serde_json::from_value::<Kind>(json!({"kind": "text"})).is_ok());
        // A kind that declares no value starts no owner.
        assert!(!Kind::Enum { values: vec![] }.declared());
        assert!(
            !Kind::Fixed {
                min: d("0"),
                max: d("1"),
                resolution: d("0.3"),
                unit: None
            }
            .declared()
        );
        assert!(power.declared() && mode.declared());
    }

    #[test]
    fn the_wire_shapes_are_the_contracts() {
        let reply = SetReply::Pending(PendingReply {
            token: "i1-1".into(),
            apply_at: "1970-01-01T00:00:01.000Z".into(),
            deadline: "1970-01-01T00:02:00.000Z".into(),
        });
        assert_eq!(
            serde_json::to_value(&reply).unwrap(),
            serde_json::json!({"pending": {"token": "i1-1", "apply_at": "1970-01-01T00:00:01.000Z", "deadline": "1970-01-01T00:02:00.000Z"}})
        );
        let p = Parameter {
            name: "mtu".into(),
            kind: Kind::Integer {
                min: Some(68),
                max: None,
                unit: Some("By".into()),
            },
            description: String::new(),
            sensitive: false,
            value: Some(Value::Integer(1500)),
            source: Some(Source::File),
            startup: None,
        };
        let j = serde_json::to_value(&p).unwrap();
        assert_eq!(
            j,
            serde_json::json!({"name": "mtu", "kind": "integer", "min": 68, "unit": "By", "description": "", "value": 1500, "source": "file"})
        );
        assert_eq!(serde_json::from_value::<Parameter>(j).unwrap(), p);
        let decl: ParamDecl = serde_json::from_value(serde_json::json!({"name": "pin", "kind": "text", "description": "", "sensitive": true, "value": "x"})).unwrap();
        assert!(decl.sensitive);
        assert_eq!(decl.kind, Kind::text());
    }

    /// scenarios.md's `rf`, reduced: `duty` and `sim` hot, `radio` reach.
    fn rf() -> Owner {
        let int = |min, max| Kind::Integer {
            min: Some(min),
            max: Some(max),
            unit: None,
        };
        let group = |name: &str, class, p: ParamDecl| GroupDecl {
            name: name.into(),
            class,
            description: String::new(),
            writable: true,
            parameters: vec![p],
        };
        let param = |name: &str, kind, sensitive| ParamDecl {
            name: name.into(),
            kind,
            description: String::new(),
            sensitive,
        };
        let schema = Schema {
            groups: vec![
                group(
                    "duty",
                    Class::Hot,
                    param("fraction_ppm", int(0, 1_000_000), false),
                ),
                group(
                    "radio",
                    Class::Reach,
                    param("frequency_hz", int(0, 1_000_000_000), false),
                ),
                group("sim", Class::Hot, param("pin", Kind::text(), true)),
                group("tx", Class::Hot, param("power", int(0, 30), false)),
            ],
        };
        let startup = [
            ("duty", "fraction_ppm", Value::Integer(10_000)),
            ("radio", "frequency_hz", Value::Integer(868_100_000)),
            ("tx", "power", Value::Integer(14)),
        ]
        .into_iter()
        .map(|(g, p, v)| {
            (
                g.to_owned(),
                BTreeMap::from([(p.to_owned(), (v, Source::File))]),
            )
        })
        .collect();
        Owner::start(Start {
            service: "lab/rf0".into(),
            instance: "i1".into(),
            schema,
            startup,
            overlay: BTreeMap::new(),
            floor_s: 10,
            apply_after: Duration::from_secs(1),
            persist: true,
            events: vec![Time::from_millis(0)],
        })
        .unwrap()
    }

    fn doc(revision: u64, values: Json) -> DesiredConfig {
        serde_json::from_value(serde_json::json!({"revision": revision, "values": values})).unwrap()
    }

    /// §2.18 "Converging": one set per differing group, bytewise; a group
    /// already at its values is skipped; a pending change is waited out;
    /// a reach group refuses the document whole, applying nothing.
    #[test]
    fn converging_a_desired_document() {
        let mut o = rf();
        let t = Time::from_millis(10_000);
        let d = doc(
            1,
            serde_json::json!({"tx": {"power": 20}, "duty": {"fraction_ppm": 10000}}),
        );
        let Converge::Set { group, request } = o.converge(&d) else {
            panic!("a set")
        };
        assert_eq!(group, "tx", "duty already runs its value");
        assert_eq!(
            request.values,
            BTreeMap::from([("power".into(), 20.into())])
        );
        assert_eq!((request.confirm_s, request.token.as_ref()), (None, None));
        let Step::Act(_) = o.set(t, &group, &request, &Call::default()) else {
            panic!("a hot apply")
        };
        let Step::Done(done) = o.finish(t, DeviceResult::Ok) else {
            panic!("done")
        };
        assert_eq!(done.events[0].outcome, Outcome::Applied);
        let Converge::Converged(r) = o.converge(&d) else {
            panic!("converged")
        };
        assert_eq!(
            (r.observed_revision, r.outcome),
            (1, DesiredOutcome::Converged)
        );

        // A pending change is waited out.
        let reach = SetRequest {
            values: BTreeMap::from([("frequency_hz".into(), 869_525_000.into())]),
            confirm_s: Some(60),
            ..SetRequest::default()
        };
        let _ = o.set(t, "radio", &reach, &Call::default());
        assert_eq!(
            o.converge(&doc(2, serde_json::json!({"tx": {"power": 1}}))),
            Converge::Wait
        );

        // Refused whole: the reach group, though tx is legal on its own.
        let mut o = rf();
        let d = doc(
            3,
            serde_json::json!({"tx": {"power": 1}, "radio": {"frequency_hz": 1}}),
        );
        let Converge::Refused(r) = o.converge(&d) else {
            panic!("refused")
        };
        assert_eq!(r.outcome, DesiredOutcome::Refused);
        assert_eq!(
            r.refusal,
            Some(DesiredRefusal {
                code: DesiredCode::Reach,
                group: "radio".into(),
                parameter: None
            })
        );
        o.report_desired(Some(r.clone()));
        assert_eq!(o.desired(), Some(&r));
        assert_eq!(o.view().desired, Some(r));
    }

    /// §2.18: a converging set refused is `failed`, with its code and group.
    #[test]
    fn a_converging_set_refused_is_failed() {
        let busy = Refusal::busy("the rate");
        let r = desired_failed(4, "tx", &busy);
        assert_eq!(
            (r.observed_revision, r.outcome),
            (4, DesiredOutcome::Failed)
        );
        assert_eq!(r.refusal.as_ref().map(|r| r.code), Some(DesiredCode::Busy));
        let refused = Refusal::app(ErrorCode::DeviceRefused, None, "no");
        let r = desired_failed(4, "tx", &refused);
        assert_eq!(
            r.refusal,
            Some(DesiredRefusal {
                code: DesiredCode::DeviceRefused,
                group: "tx".into(),
                parameter: None
            })
        );
    }

    /// §2.17, core §2.7: the events of the last hour carry to the next
    /// instance, and the restart keeps them.
    #[test]
    fn the_published_events_carry_to_the_next_instance() {
        let mut o = rf();
        let t = Time::from_millis(3_000_000);
        let req = SetRequest {
            values: BTreeMap::from([("power".into(), 3.into())]),
            ..SetRequest::default()
        };
        let _ = o.set(t, "tx", &req, &Call::default());
        let _ = o.finish(t, DeviceResult::Ok);
        assert_eq!(o.published(t), vec![Time::from_millis(0), t]);
        let later = Time::from_millis(3_600_000);
        assert_eq!(o.published(later), vec![t], "an hour on, the first is out");
        assert_eq!(o.restart("i2").published(later), vec![t]);
    }

    /// §2.8, #1278: a window is counted on the clock `now` reads, and the
    /// instants the owner states are on the wall clock, `now`'s plus the
    /// offset set before the call. A step of the wall clock after a change
    /// is stated moves neither its apply, its undo nor a key held, and the
    /// instants it stated stay, off by the step.
    #[test]
    fn a_step_of_the_wall_clock_moves_no_window() {
        let t = Time::from_millis;
        let reach = SetRequest {
            values: BTreeMap::from([("frequency_hz".into(), 869_525_000.into())]),
            confirm_s: Some(30),
            idempotency_key: Some("k".into()),
            ..SetRequest::default()
        };
        let pending = |s: Step| match s {
            Step::Done(Done {
                reply: Some(Ok(Reply::Set(SetReply::Pending(p)))),
                ..
            }) => p,
            other => panic!("a pending reply, not {other:?}"),
        };
        let mut o = rf();
        o.set_wall_offset(500);
        let p = pending(o.set(t(10_000), "radio", &reach, &Call::default()));
        assert_eq!(
            (p.apply_at.as_str(), p.deadline.as_str()),
            (t(11_500).rfc3339().as_str(), t(40_500).rfc3339().as_str()),
            "on the wall clock"
        );

        // An hour forward: the apply at 11 s and the undo at 40 s on now's.
        o.set_wall_offset(3_600_000);
        assert_eq!(
            (o.deadline(), o.apply_at()),
            (Some(t(40_500)), Some(t(11_500)))
        );
        assert_eq!(o.view().pending.map(|p| p.deadline), Some(p.deadline));
        assert_eq!(
            (o.next_due(), o.undo_due()),
            (Some(t(11_000)), Some(t(40_000)))
        );
        assert!(o.replays(t(12_000), "radio", &reach), "the key is held");
        assert!(o.due(t(10_999)).is_none());
        assert!(matches!(
            o.due(t(11_000)),
            Some(Step::Act(Act::Apply { .. }))
        ));
        let _ = o.finish(t(11_100), DeviceResult::Ok);
        assert!(o.due(t(39_999)).is_none(), "the window keeps its length");
        assert!(!o.facts(t(39_999)).pending.unwrap().deadline_passed);

        // An extend after the step states its deadline on the change's
        // clock, as the change's other instants are.
        let extend = ControlRequest {
            token: p.token.clone(),
            confirm_s: Some(20),
            answer: None,
        };
        let _ = o.extend(t(20_000), &extend, &Call::default());
        assert_eq!(
            (o.deadline(), o.undo_due()),
            (Some(t(40_500)), Some(t(40_000)))
        );

        // An hour back: the undo still at 40 s on now's clock.
        o.set_wall_offset(-3_600_000);
        assert!(o.due(t(39_999)).is_none());
        assert!(matches!(
            o.due(t(40_000)),
            Some(Step::Act(Act::Undo { .. }))
        ));

        // config.v2's whole seconds: rounded up on the wall clock, acted on
        // at that instant on now's.
        let mut o = rf().whole_seconds();
        o.set_wall_offset(300);
        let p = pending(o.set(t(10_000), "radio", &reach, &Call::default()));
        assert_eq!(p.deadline, t(41_000).rfc3339());
        assert_eq!(
            (o.undo_due(), o.next_due()),
            (Some(t(40_700)), Some(t(11_700)))
        );
        assert_eq!(
            o.restart("i2").wall_offset(),
            300,
            "a restart keeps the offset"
        );
    }

    /// §2.8, §2.9, #1278: every instant of a pending change is stated on
    /// the wall clock as it read when the change started. A reach join
    /// after a step states its `apply_at` before the deadline beside it
    /// (§2.9), and an extend states its deadline after the `apply_at` of a
    /// group still waiting; a jitter of the offset moves nothing, and a
    /// change started after the step is stated on the stepped clock.
    #[test]
    fn a_change_states_every_instant_on_one_clock() {
        let t = Time::from_millis;
        let reach = |token: Option<String>| SetRequest {
            values: BTreeMap::from([("frequency_hz".into(), 869_525_000.into())]),
            confirm_s: token.is_none().then_some(60),
            token,
            ..SetRequest::default()
        };
        let pending = |s: Step| match s {
            Step::Done(Done {
                reply: Some(Ok(Reply::Set(SetReply::Pending(p)))),
                ..
            }) => p,
            other => panic!("a pending reply, not {other:?}"),
        };
        let finish = |o: &mut Owner, at: Time| {
            assert!(matches!(o.due(at), Some(Step::Act(_))), "due at {at:?}");
            let _ = o.finish(at, DeviceResult::Ok);
        };

        // An hour forward between a change and a reach join.
        let mut o = rf();
        let p = pending(o.set(t(10_000), "radio", &reach(None), &Call::default()));
        assert_eq!(p.deadline, t(70_000).rfc3339());
        finish(&mut o, t(11_000));
        o.set_wall_offset(3_600_000);
        let j = pending(o.set(t(20_000), "radio", &reach(Some(p.token)), &Call::default()));
        assert_eq!(
            (j.apply_at.as_str(), j.deadline.as_str()),
            (t(21_000).rfc3339().as_str(), t(70_000).rfc3339().as_str()),
            "the join's apply_at on the change's clock, before its deadline"
        );
        assert_eq!(
            (o.apply_at(), o.deadline()),
            (Some(t(21_000)), Some(t(70_000)))
        );
        assert_eq!(
            (o.next_due(), o.undo_due()),
            (Some(t(21_000)), Some(t(70_000)))
        );
        finish(&mut o, t(21_000));
        finish(&mut o, t(70_000));

        // A change started after the step is on the stepped clock.
        let p = pending(o.set(t(80_000), "radio", &reach(None), &Call::default()));
        assert_eq!(
            (p.apply_at.as_str(), p.deadline.as_str()),
            (
                t(3_681_000).rfc3339().as_str(),
                t(3_740_000).rfc3339().as_str()
            )
        );

        // config.v2's whole seconds, a step off the second: the join's
        // apply_at rounded up on the change's clock, acted on there.
        let mut o = rf().whole_seconds();
        o.set_wall_offset(300);
        let p = pending(o.set(t(10_000), "radio", &reach(None), &Call::default()));
        assert_eq!(o.undo_due(), Some(t(70_700)));
        finish(&mut o, t(11_700));
        o.set_wall_offset(3_600_250);
        let j = pending(o.set(t(20_000), "radio", &reach(Some(p.token)), &Call::default()));
        assert_eq!(
            (j.apply_at.as_str(), j.deadline.as_str()),
            (t(22_000).rfc3339().as_str(), p.deadline.as_str())
        );
        assert_eq!(
            (o.next_due(), o.undo_due()),
            (Some(t(21_700)), Some(t(70_700)))
        );

        // An hour back between a change and an extend, a group waiting.
        let mut o = rf();
        o.set_wall_offset(7_200_000);
        let p = pending(o.set(t(10_000), "radio", &reach(None), &Call::default()));
        o.set_wall_offset(3_600_000);
        let extend = ControlRequest {
            token: p.token,
            confirm_s: Some(20),
            answer: None,
        };
        let _ = o.extend(t(10_500), &extend, &Call::default());
        assert_eq!(
            (o.apply_at(), o.deadline()),
            (Some(t(7_211_000)), Some(t(7_230_500))),
            "the extend's deadline on the change's clock, after the apply"
        );
        assert_eq!(
            (o.next_due(), o.undo_due()),
            (Some(t(11_000)), Some(t(30_500)))
        );

        // A jitter of the offset, as a runtime reads it: a join keeps the
        // deadline as it was stated, to the millisecond.
        let mut o = rf();
        o.set_wall_offset(300);
        let p = pending(o.set(t(10_000), "radio", &reach(None), &Call::default()));
        finish(&mut o, t(11_000));
        o.set_wall_offset(301);
        let j = pending(o.set(t(20_000), "radio", &reach(Some(p.token)), &Call::default()));
        assert_eq!(j.deadline, p.deadline);
    }

    /// §2.12: a re-mint returns the device to its startup values first,
    /// each parameter whose running value is not one; a parameter set at
    /// runtime that starts unknown cannot be.
    #[test]
    fn a_restart_plan_returns_what_runs_off_its_startup_value() {
        let mut o = rf();
        let t = Time::from_millis(3_000_000);
        assert_eq!(o.restart_plan(), Ok(Vec::new()), "the startup values run");
        let set = |p: &str, v: Json| SetRequest {
            values: BTreeMap::from([(p.to_owned(), v)]),
            ..SetRequest::default()
        };
        let _ = o.set(t, "tx", &set("power", 3.into()), &Call::default());
        let _ = o.finish(t, DeviceResult::Ok);
        assert_eq!(
            o.restart_plan(),
            Ok(vec![Restore {
                group: "tx".into(),
                parameter: "power".into(),
                value: Value::Integer(14),
            }])
        );
        let _ = o.set(t, "sim", &set("pin", "1234".into()), &Call::default());
        let _ = o.finish(t, DeviceResult::Ok);
        assert_eq!(
            o.restart_plan(),
            Err(key("sim", "pin")),
            "pin starts unknown"
        );
        assert_eq!(o.restart("i2").restart_plan(), Ok(Vec::new()));
    }

    /// §2.15, for the refusals (#1285): no row's words repeat the value of a
    /// sensitive parameter, whatever the row. `config.v2`'s owner logs them
    /// ([`v2::Reply::note`]), and `config.v1`'s sends them.
    #[test]
    fn no_refusal_repeats_a_sensitive_value() {
        const SECRET: &str = "4711-SECRET";
        let owner = |f: &dyn Fn(&mut Schema)| {
            let mut o = rf();
            f(&mut o.schema);
            o
        };
        let pin = |o: &mut Schema, f: &dyn Fn(&mut GroupDecl)| {
            f(o.groups.iter_mut().find(|g| g.name == "sim").expect("sim"));
        };
        let t = Time::from_millis(10_000);
        // An owner with a change pending, a set of `sim` with the pin.
        let pending = |o: &mut Owner| {
            let set = SetRequest {
                values: BTreeMap::from([("pin".into(), "0000".into())]),
                confirm_s: Some(60),
                ..SetRequest::default()
            };
            let Step::Act(_) = o.set(t, "sim", &set, &Call::default()) else {
                panic!("a hot apply")
            };
        };
        let body = |more: Json| {
            let mut b = serde_json::json!({"values": {"pin": SECRET}});
            for (k, v) in more.as_object().expect("members") {
                b[k] = v.clone();
            }
            b
        };
        type Case<'a> = (&'a str, Owner, &'a str, Json, &'a str);
        let mut cases: Vec<Case<'_>> = Vec::new();
        for (member, wrong) in [
            ("confirm_s", serde_json::json!(0)),
            ("dry_run", serde_json::json!("yes")),
            ("expected_revision", serde_json::json!(1.5)),
            ("idempotency_key", serde_json::json!("")),
            ("token", serde_json::json!("")),
        ] {
            let words = member.split('_').next().expect("a word");
            cases.push((
                "a member outside its type",
                rf(),
                "sim",
                body(serde_json::json!({ member: wrong })),
                words,
            ));
        }
        cases.push((
            "a value outside ParamValue",
            rf(),
            "sim",
            serde_json::json!({"values": {"pin": [SECRET]}}),
            "ParamValue",
        ));
        cases.push((
            "no group",
            rf(),
            "nope",
            body(serde_json::json!({})),
            "no group",
        ));
        cases.push((
            "outside the allowlist",
            owner(&|s| pin(s, &|g| g.writable = false)),
            "sim",
            body(serde_json::json!({})),
            "allowlist",
        ));
        cases.push((
            "a contract group",
            owner(&|s| pin(s, &|g| g.class = Class::Contract)),
            "sim",
            body(serde_json::json!({})),
            "started against",
        ));
        cases.push((
            "a reach group without a window",
            owner(&|s| pin(s, &|g| g.class = Class::Reach)),
            "sim",
            body(serde_json::json!({})),
            "confirm_s",
        ));
        cases.push((
            "a token that names nothing",
            rf(),
            "sim",
            body(serde_json::json!({"token": "t"})),
            "names nothing",
        ));
        cases.push((
            "a stale revision",
            rf(),
            "sim",
            body(serde_json::json!({"expected_revision": 9})),
            "expects revision 9",
        ));
        cases.push((
            "an undeclared parameter",
            rf(),
            "sim",
            serde_json::json!({"values": {"pni": SECRET}}),
            "declares no parameter",
        ));
        cases.push((
            "too long",
            owner(&|s| {
                pin(s, &|g| g.parameters[0].kind = Kind::bounded_text(4));
            }),
            "sim",
            body(serde_json::json!({})),
            "longer than",
        ));
        for (row, value, (min, max), words) in [
            (
                "another kind",
                SECRET.into(),
                (0, 9999),
                "expected a value of kind",
            ),
            (
                "above its bounds",
                4711.into(),
                (0, 99),
                "above the maximum",
            ),
            (
                "below its bounds",
                4711.into(),
                (5000, 9999),
                "below the minimum",
            ),
            (
                "beyond 64 bits",
                10_004_711_000_000_000_000_u64.into(),
                (0, 9999),
                "beyond the signed 64-bit range",
            ),
        ] {
            let value: Json = value;
            cases.push((
                row,
                owner(&|s| {
                    pin(s, &|g| {
                        g.parameters[0].kind = Kind::Integer {
                            min: Some(min),
                            max: Some(max),
                            unit: None,
                        };
                    });
                }),
                "sim",
                serde_json::json!({ "values": { "pin": value } }),
                words,
            ));
        }
        let mut busy = rf();
        pending(&mut busy);
        cases.push((
            "an act in flight",
            busy,
            "sim",
            body(serde_json::json!({})),
            "in flight",
        ));
        let mut windowed = rf();
        pending(&mut windowed);
        let Step::Done(_) = windowed.finish(t, DeviceResult::Ok) else {
            panic!("applied")
        };
        cases.push((
            "a change pending",
            windowed,
            "sim",
            body(serde_json::json!({})),
            "is pending",
        ));

        for (row, mut o, group, body, words) in cases {
            let refused = match decode_set(&body) {
                Err(r) => r,
                Ok(req) => match o.set(t, group, &req, &Call::default()) {
                    Step::Done(done) => done.reply.expect("answered").expect_err(row),
                    Step::Act(_) => panic!("{row}: taken"),
                },
            };
            assert!(
                refused.message.contains(words),
                "{row}: another row refused it: {refused:?}"
            );
            // The whole refusal: its field and its error form too.
            let said = format!("{refused:?}");
            assert!(
                !said.contains("4711") && !said.contains("SECRET"),
                "{row}: {said}"
            );
        }
    }

    /// §2.15: the device's words about an act that sets a sensitive value,
    /// or restores one, are not logged.
    #[test]
    fn device_words_leave_a_sensitive_act_out() {
        let o = rf();
        let apply = |g: &str, p: &str, v: Value| Act::Apply {
            group: g.into(),
            values: BTreeMap::from([(p.into(), v)]),
        };
        let schema = o.schema();
        assert_eq!(
            device_words(schema, &apply("tx", "power", Value::Integer(1)), "no"),
            Some("no")
        );
        assert_eq!(
            device_words(
                schema,
                &apply("sim", "pin", Value::Text("1234".into())),
                "1234?"
            ),
            None
        );
        assert_eq!(
            device_words(schema, &apply("nope", "x", Value::Bool(true)), "x"),
            None,
            "unknown: it cannot tell"
        );
        let undo = Act::Undo {
            restore: vec![Restore {
                group: "sim".into(),
                parameter: "pin".into(),
                value: Value::Text("0000".into()),
            }],
        };
        assert!(undo.carries_sensitive(schema));
        assert_eq!(device_words(schema, &undo, "0000"), None);
    }
}
