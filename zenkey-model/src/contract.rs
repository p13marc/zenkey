//! The contract model: an authoring file, resolved and linted.
//!
//! - **Defaults are expanded first (r3.3 D2):** a field comes from the
//!   resource, else `[defaults.<kind>]`, else `[defaults]`, else the
//!   built-in default of r3 §3.3. A default applies only where its field is
//!   legal, so `[defaults] priority = …` reaches streams and operations
//!   alike while `[defaults] history = true` skips an `@stream`.
//! - **Types are resolved** against the contract's [`SchemaSet`].
//! - **Every lint runs** ([`crate::diag::CODES`]), and the model exists only
//!   when no error was found.
//!
//! Set-level checks (two files, one interface; a requirement naming a
//! resource its interface lacks) are [`check_set`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::str::FromStr;

use serde_json::Value;

use crate::authoring::{
    self as a, ContractFile, DefaultsBlock, DefaultsSection, Encoding, Kind, ParamType,
    ResourceSpec, TypeRef,
};
use crate::chunk::is_ident;
use crate::diag::{Diagnostic, Report};
use crate::grammar::{IfaceId, KindToken};
use crate::schema::{Artifact, SchemaSet, TypeId};
use crate::template::{Segment, Template};
use crate::words::Lint;

pub use crate::authoring::{
    Congestion, Fanout, HistoryParams, Priority, Reliability, Replies, RequireCardinality, Serving,
};

/// A valid contract, every default expanded.
#[derive(Debug, Clone)]
pub struct Contract {
    pub iface: IfaceId,
    /// Informative; not in the fingerprint.
    pub minor: Option<u32>,
    /// Documentation; not in the fingerprint.
    pub summary: Option<String>,
    /// The profiles used, sorted.
    pub uses: Vec<IfaceId>,
    /// The contract's own annotations (core §9.1, §9.5): what
    /// `[annotations]` writes, as written. No default resolves one onto a
    /// resource, and the canonical form holds them once, at the
    /// contract's level, only when there is at least one.
    pub annotations: BTreeMap<String, Value>,
    /// Sorted by (kind token, template).
    pub resources: Vec<Resource>,
    pub requires: BTreeMap<String, Requirement>,
    /// Every schema artifact the contract lists or references, by id.
    pub artifacts: BTreeMap<String, Artifact>,
}

impl Contract {
    /// The resource declared under `token` with this exact template.
    #[must_use]
    pub fn resource(&self, token: KindToken, template: &str) -> Option<&Resource> {
        self.resources
            .iter()
            .find(|r| r.token == token && r.template.as_str() == template)
    }

    /// The layout of a packed type this contract references (core §7.6),
    /// read from its artifact: `None` for a type of another kind, `Err`
    /// naming why a packed one has none (an artifact missing, as a bundle
    /// read without its schemas would leave it, or a declaration with a
    /// finding).
    ///
    /// # Errors
    /// The reason, in words.
    pub fn packed_layout(&self, ty: &TypeId) -> Result<Option<crate::packed::Layout>, String> {
        let TypeId::Packed { name, schema } = ty else {
            return Ok(None);
        };
        match self.artifacts.get(schema).map(|a| &a.data) {
            Some(crate::schema::ArtifactData::Json(doc)) => {
                crate::packed::layout_in(doc, name).map(Some)
            }
            _ => Err(format!(
                "packed:{name}: the contract carries no packed artifact {schema}"
            )),
        }
    }
}

/// One resource, fully explicit.
#[derive(Debug, Clone)]
pub struct Resource {
    pub template: Template,
    pub kind: Kind,
    pub token: KindToken,
    /// Documentation; not in the fingerprint.
    pub doc: Option<String>,
    pub params: BTreeMap<String, ParamType>,
    pub cardinality: Option<u64>,
    pub epoch: Option<String>,
    pub optional: bool,
    /// Sorted, deduplicated (a gate list is an AND).
    pub gate: Vec<String>,
    pub deprecated: Option<a::Deprecated>,
    /// `[defaults]`, then `[defaults.<kind>]`, then the resource's own.
    pub annotations: BTreeMap<String, Value>,
    pub body: Body,
}

#[derive(Debug, Clone)]
pub enum Body {
    Data(Data),
    Operation(Operation),
}

/// A stream, state or event resource.
#[derive(Debug, Clone)]
pub struct Data {
    pub type_: TypeId,
    pub attachment: Option<TypeId>,
    /// Set exactly when the type is a JSON Schema type.
    pub encoding: Option<Encoding>,
    /// Set exactly when the attachment is a JSON Schema type.
    pub attachment_encoding: Option<Encoding>,
    pub reliability: Reliability,
    pub congestion: Congestion,
    pub priority: Priority,
    pub express: bool,
    pub history: Option<HistoryParams>,
    /// A frame resource's `frame` table (core §7.7, 0.83): a plain stream
    /// with no parameter alone; `None` for every other resource.
    pub frame: Option<crate::frame::FrameParams>,
    /// Events only.
    pub rate: Option<Rate>,
    /// Events only: how far back a replay GET may reach.
    pub retention_s: Option<u64>,
}

/// An operation.
#[derive(Debug, Clone)]
pub struct Operation {
    pub request: TypeId,
    pub response: TypeId,
    pub error: Option<TypeId>,
    pub summary: Option<TypeId>,
    /// Set exactly when one of the operation's types is a JSON Schema type.
    pub encoding: Option<Encoding>,
    pub idempotent: bool,
    pub fanout: Fanout,
    pub serving: Serving,
    pub replies: Replies,
    pub timeout_ms: Option<u64>,
    /// An expiring operation's (core §5.1, O8): its calls are void this
    /// many milliseconds after they are made. `None` for any other, whose
    /// calls carry a deadline only where their caller states one.
    pub expires_ms: Option<u64>,
    /// A recommendation: replies inherit the caller's QoS.
    pub priority: Priority,
}

/// The greatest `expires_ms` an operation declares (core §5.1, E052).
pub const EXPIRES_MS_MAX: u64 = u32::MAX as u64;

/// An event's declared rate (r3.3 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rate {
    /// At most one per hour.
    Rare,
    /// At most one per minute.
    Low,
    /// At most n per hour.
    Burst(u32),
}

impl Rate {
    /// Reads a rate as the authoring format spells it (§2.6): `rare`,
    /// `low` or `burst(<n>/h)`, `<n>` from 1 without a leading zero.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "rare" => Some(Self::Rare),
            "low" => Some(Self::Low),
            _ => {
                let n = s.strip_prefix("burst(")?.strip_suffix("/h)")?;
                if n.is_empty()
                    || !n.bytes().all(|b| b.is_ascii_digit())
                    || (n.len() > 1 && n.starts_with('0'))
                {
                    return None;
                }
                n.parse().ok().filter(|n| *n > 0).map(Self::Burst)
            }
        }
    }
}

impl std::fmt::Display for Rate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rare => f.write_str("rare"),
            Self::Low => f.write_str("low"),
            Self::Burst(n) => write!(f, "burst({n}/h)"),
        }
    }
}

/// `"7d"` → seconds. Units: `s`, `m`, `h`, `d`, `w`.
fn parse_duration_s(s: &str) -> Option<u64> {
    let unit = s.chars().last()?;
    let n = &s[..s.len() - 1];
    if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mul = match unit {
        's' => 1,
        'm' => 60,
        'h' => 3600,
        'd' => 86_400,
        'w' => 604_800,
        _ => return None,
    };
    n.parse::<u64>().ok()?.checked_mul(mul).filter(|v| *v > 0)
}

/// A requirement, resolved.
#[derive(Debug, Clone)]
pub struct Requirement {
    pub interface: IfaceId,
    /// Sorted; `None` is everything.
    pub resources: Option<Vec<String>>,
    pub cardinality: RequireCardinality,
    pub optional: bool,
    /// Documentation; not in the fingerprint.
    pub doc: Option<String>,
    pub annotations: BTreeMap<String, Value>,
}

/// The outcome of loading one contract file.
#[derive(Debug)]
pub struct Loaded {
    /// `Some` exactly when the report has no error.
    pub contract: Option<Contract>,
    pub report: Report,
}

/// Loads, resolves and lints one contract file. Schema paths are relative
/// to the file's directory.
#[must_use]
pub fn load_path(path: &Path) -> Loaded {
    let mut report = Report::default();
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            report.push(Diagnostic::error(
                "E000",
                "file",
                format!("cannot be read: {e}"),
            ));
            return Loaded {
                contract: None,
                report,
            };
        }
    };
    let dir = path.parent().unwrap_or(Path::new("."));
    let name = path.file_name().and_then(|n| n.to_str());
    load_str(&text, dir, name)
}

/// Loads, resolves and lints contract text. `dir` anchors schema paths;
/// `file_name`, when given, is checked against `<name>.v<major>.toml`.
#[must_use]
pub fn load_str(text: &str, dir: &Path, file_name: Option<&str>) -> Loaded {
    let mut report = Report::default();
    let parsed = toml::from_str(text).map(|f| (f, crate::toml10::first_beyond_toml10(text)));
    let file: ContractFile = match parsed {
        Ok((_, Some((line, what)))) => {
            report.push(Diagnostic::error(
                "E000",
                "file",
                format!("line {line}: {what} is not TOML 1.0, which a contract is (spec §9.1)"),
            ));
            return Loaded {
                contract: None,
                report,
            };
        }
        Ok((f, None)) => f,
        Err(e) => {
            let msg = e.to_string().trim().replace('\n', " ");
            report.push(Diagnostic::error("E000", "file", msg));
            return Loaded {
                contract: None,
                report,
            };
        }
    };
    let contract = resolve(&file, dir, file_name, &mut report);
    let contract = if report.has_errors() { None } else { contract };
    if let Some(c) = &contract {
        crate::canonical::check_contract_restrictions(&crate::canonical::canonical(c), &mut report);
    }
    let contract = if report.has_errors() { None } else { contract };
    Loaded { contract, report }
}

struct Ctx<'a> {
    report: &'a mut Report,
    schemas: SchemaSet,
    defaults: DefaultsSection,
    base: DefaultsBlock,
    /// Each profile `uses` lists, by name, and its major.
    profiles: BTreeMap<String, u32>,
    minor: Option<u32>,
}

fn resolve(
    file: &ContractFile,
    dir: &Path,
    file_name: Option<&str>,
    report: &mut Report,
) -> Option<Contract> {
    let i = &file.interface;
    let iface = match IfaceId::new(&i.name, i.major) {
        Ok(id) => Some(id),
        Err(e) => {
            report.push(Diagnostic::error("E001", "interface", e.to_string()));
            None
        }
    };
    if i.minor.is_none() {
        report.push(Diagnostic::warning(
            "W104",
            "interface",
            "`minor` is missing",
        ));
    }
    if let (Some(id), Some(f)) = (&iface, file_name) {
        let want = format!("{id}.toml");
        if f != want {
            report.push(Diagnostic::warning(
                "W107",
                "file",
                format!("the file is named {f:?}; the convention is {want:?}"),
            ));
        }
    }
    let mut uses = BTreeSet::new();
    for u in &i.uses {
        match IfaceId::from_str(u) {
            Ok(p) => {
                uses.insert(p);
            }
            Err(_) => report.push(Diagnostic::error(
                "E002",
                "interface.uses",
                format!("{u:?} is not a profile id <name>.v<major>"),
            )),
        }
    }
    // §9.1 E002 (0.22): an annotation key names its profile without a
    // major, so one contract cannot use two majors of one profile.
    let mut majors: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for p in &uses {
        majors.entry(p.name()).or_default().push(p.to_string());
    }
    for (name, ids) in majors.iter().filter(|(_, ids)| ids.len() > 1) {
        report.push(Diagnostic::error(
            "E002",
            "interface.uses",
            format!(
                "profile {name:?} is listed at more than one major ({}): an annotation key \
                 names its profile without a major, so a contract uses one major of it",
                ids.join(", ")
            ),
        ));
    }
    let profiles = uses
        .iter()
        .map(|p| (p.name().to_owned(), p.major()))
        .collect();
    let schemas = SchemaSet::load(dir, &file.schemas, report);
    let defaults = file.defaults.clone().unwrap_or_default();
    let mut cx = Ctx {
        report,
        schemas,
        base: defaults.base(),
        defaults,
        profiles,
        minor: i.minor,
    };
    // Core §9.1: the contract's own annotations are checked as any
    // other's (E020, W105), at the place `annotations`.
    check_annotations(&file.annotations, "annotations", &cx.profiles, cx.report);
    check_defaults(&mut cx);
    // Core §9.3, E054: a key has one place. The contract's own keys are
    // read on the file as written, in every table that is not theirs: the
    // defaults tables here, each resource in `resolve_resource`. Any
    // other key of a vocabulary is a resource's, or a requirement's, and
    // in `[annotations]` it would reach none.
    for key in file.annotations.keys().filter(|k| is_elsewhere_key(k)) {
        cx.report.push(Diagnostic::error(
            "E054",
            Lint::CONTRACT,
            format!(
                "annotation {key:?} is not the contract's own: {}",
                if key.starts_with("arbitration.") {
                    "write it on the requirement it is of"
                } else {
                    "write it on the resource it is of, on `[defaults]` or on `[defaults.<kind>]`"
                }
            ),
        ));
    }
    let defaults_tables = |cx: &Ctx<'_>| {
        let base = std::iter::once(("defaults".to_owned(), cx.base.annotations.clone()));
        let kinds = [Kind::Stream, Kind::State, Kind::Event, Kind::Operation]
            .into_iter()
            .filter_map(|kind| {
                let block = cx.defaults.for_kind(kind)?;
                Some((
                    format!("defaults.{}", kind.as_str()),
                    block.annotations.clone(),
                ))
            });
        base.chain(kinds).collect::<Vec<_>>()
    };
    for (at, annotations) in defaults_tables(&cx) {
        misplaced_contract_keys(&annotations, &at, cx.report);
    }
    // Core §9.3, E053: a default is resolved onto resources, and this
    // contract declares none, so an annotation it writes on a defaults
    // table reaches nothing. Read on the file as written, whatever its
    // resources would resolve to. A key that draws E054 is aside: its
    // place is `[annotations]`, whatever the contract declares.
    if file.resources.is_empty() {
        for (at, annotations) in defaults_tables(&cx) {
            for key in annotations.keys().filter(|k| !is_contract_key(k)) {
                cx.report.push(Diagnostic::error(
                    "E053",
                    at.clone(),
                    format!(
                        "annotation {key:?} reaches nothing: a default is resolved onto each \
                         resource, and this contract declares none. Declare a resource to \
                         carry it, or remove the key"
                    ),
                ));
            }
        }
    }

    let mut resources = Vec::new();
    for (raw, spec) in &file.resources {
        if let Some(r) = resolve_resource(raw, spec, &mut cx) {
            resources.push(r);
        }
    }
    resources.sort_by(|x: &Resource, y: &Resource| {
        (x.token.as_str(), x.template.as_str()).cmp(&(y.token.as_str(), y.template.as_str()))
    });
    // E051 (core §9.2, cascade 7): every type at the tag 0 the schemas
    // found, "but a type a profile derives (§7.6)", which only the
    // resources tell: config.v2's, by §3's comparison.
    if cx.schemas.has_tag_zero() {
        let uses: Vec<IfaceId> = uses.iter().cloned().collect();
        let derived = crate::config::v2::derived_types(&crate::config::v2::Resources::of_parts(
            &uses,
            &resources,
            cx.schemas.artifacts(),
        ));
        cx.schemas.report_tag_zero(&derived, cx.report);
    }
    check_shapes(file, cx.report);
    check_overlaps(&resources, cx.report);
    // Member keys carry no template (r3.3 D9b), so one interface has at most
    // one `epoch` template: a second would share its member keys.
    let mut epochs = file.resources.iter().filter(|(_, s)| s.epoch.is_some());
    if epochs.next().is_some() {
        for (raw, _) in epochs {
            cx.report.push(Diagnostic::error(
                "E022",
                at_res(raw),
                "a second `epoch` template in one interface: member keys carry no template",
            ));
        }
    }
    for (raw, spec) in &file.resources {
        if let Some(d) = &spec.deprecated
            && let Some(to) = &d.replaced_by
            && (to == raw || !file.resources.contains_key(to))
        {
            cx.report.push(Diagnostic::error(
                "E031",
                at_res(raw),
                format!(
                    "`deprecated.replaced_by` {to:?} names no other template of this interface"
                ),
            ));
        }
    }

    let mut requires = BTreeMap::new();
    for (role, req) in &file.requires {
        if let Some(r) = resolve_requirement(role, req, &mut cx) {
            requires.insert(role.clone(), r);
        }
    }

    Some(Contract {
        iface: iface?,
        minor: i.minor,
        summary: i.summary.clone(),
        uses: uses.into_iter().collect(),
        annotations: file.annotations.clone(),
        resources,
        requires,
        artifacts: cx.schemas.artifacts().clone(),
    })
}

/// The key's kind chunk for a resource (r3.3 D3).
#[must_use]
pub fn token_of(kind: Kind, explicit: bool) -> KindToken {
    match (kind, explicit) {
        (Kind::Stream, false) => KindToken::Stream,
        (Kind::Stream, true) => KindToken::ExplicitStream,
        (Kind::State, false) => KindToken::State,
        (Kind::State, true) => KindToken::ExplicitState,
        (Kind::Event, _) => KindToken::Events,
        (Kind::Operation, _) => KindToken::Op,
    }
}

fn at_res(raw: &str) -> String {
    format!("resources.{raw:?}")
}

const DATA_FIELDS: &[&str] = &[
    "type",
    "attachment",
    "encoding",
    "attachment_encoding",
    "reliability",
    "congestion",
    "priority",
    "express",
];
const OP_FIELDS: &[&str] = &[
    "request",
    "response",
    "error",
    "summary",
    "encoding",
    "idempotent",
    "fanout",
    "serving",
    "replies",
    "timeout_ms",
    "expires_ms",
    "priority",
];

/// `None` when `field` is legal for the kind; otherwise the code to report.
fn illegal(kind: Kind, explicit: bool, field: &str) -> Option<&'static str> {
    let ok = match field {
        "history" => {
            return (!(matches!(kind, Kind::Stream | Kind::State) && !explicit)).then_some("E019");
        }
        // §7.7 (0.83): a plain stream's, and only one with no parameter,
        // which `resolve_resource` checks with the template in hand.
        "frame" => return (!(kind == Kind::Stream && !explicit)).then_some("E046"),
        "explicit" => matches!(kind, Kind::Stream | Kind::State),
        "rate" | "retention" => kind == Kind::Event,
        f if kind == Kind::Operation => OP_FIELDS.contains(&f),
        f => DATA_FIELDS.contains(&f),
    };
    (!ok).then_some("E014")
}

fn block_fields(b: &DefaultsBlock) -> Vec<&'static str> {
    let mut v = Vec::new();
    let mut p = |set: bool, n: &'static str| {
        if set {
            v.push(n);
        }
    };
    p(b.encoding.is_some(), "encoding");
    p(b.attachment_encoding.is_some(), "attachment_encoding");
    p(b.reliability.is_some(), "reliability");
    p(b.congestion.is_some(), "congestion");
    p(b.priority.is_some(), "priority");
    p(b.express.is_some(), "express");
    p(b.history.is_some(), "history");
    p(b.idempotent.is_some(), "idempotent");
    p(b.fanout.is_some(), "fanout");
    p(b.serving.is_some(), "serving");
    p(b.replies.is_some(), "replies");
    p(b.timeout_ms.is_some(), "timeout_ms");
    v
}

fn spec_fields(s: &ResourceSpec) -> Vec<&'static str> {
    let mut v = Vec::new();
    let mut p = |set: bool, n: &'static str| {
        if set {
            v.push(n);
        }
    };
    p(s.type_.is_some(), "type");
    p(s.attachment.is_some(), "attachment");
    p(s.encoding.is_some(), "encoding");
    p(s.attachment_encoding.is_some(), "attachment_encoding");
    p(s.explicit.is_some(), "explicit");
    p(s.reliability.is_some(), "reliability");
    p(s.congestion.is_some(), "congestion");
    p(s.priority.is_some(), "priority");
    p(s.express.is_some(), "express");
    p(s.history.is_some(), "history");
    p(s.frame.is_some(), "frame");
    p(s.rate.is_some(), "rate");
    p(s.retention.is_some(), "retention");
    p(s.request.is_some(), "request");
    p(s.response.is_some(), "response");
    p(s.error.is_some(), "error");
    p(s.idempotent.is_some(), "idempotent");
    p(s.fanout.is_some(), "fanout");
    p(s.serving.is_some(), "serving");
    p(s.replies.is_some(), "replies");
    p(s.summary.is_some(), "summary");
    p(s.timeout_ms.is_some(), "timeout_ms");
    p(s.expires_ms.is_some(), "expires_ms");
    v
}

fn check_defaults(cx: &mut Ctx<'_>) {
    check_annotations(&cx.base.annotations, "defaults", &cx.profiles, cx.report);
    check_history(cx.base.history.as_ref(), "defaults", cx.report);
    for kind in [Kind::Stream, Kind::State, Kind::Event, Kind::Operation] {
        let Some(b) = cx.defaults.for_kind(kind) else {
            continue;
        };
        let at = format!("defaults.{}", kind.as_str());
        for f in block_fields(b) {
            if let Some(code) = illegal(kind, false, f) {
                cx.report.push(Diagnostic::error(
                    code,
                    at.clone(),
                    format!("`{f}` is not a field of kind = {:?}", kind.as_str()),
                ));
            }
        }
        check_annotations(&b.annotations, &at, &cx.profiles, cx.report);
        check_history(b.history.as_ref(), &at, cx.report);
    }
}

fn check_history(h: Option<&a::History>, at: &str, report: &mut Report) {
    if let Some(a::History::Params(p)) = h
        && p.depth == 0
    {
        report.push(Diagnostic::error(
            "E034",
            at,
            "`history.depth` must be at least 1",
        ));
    }
}

/// The annotation vocabularies W105 reads (core §10 point 2, Appendix D):
/// a profile's published table where it has one, else the interim table
/// of draft 1 (r3.3 D19), until each profile ships its own (#613).
/// `freshness.v1` publishes its own (`freshness::VOCABULARY`, core 0.21),
/// and so does `link.v1` (`link::VOCABULARY`, core 0.29, which drops the
/// interim `downsample_ms`), `alarms.v1` an empty one
/// (`alarms::VOCABULARY`, core 0.34, which drops the interim
/// `severity_default`), `telemetry.v1` the interim row's four keys
/// (`telemetry::VOCABULARY`, core 0.35), `desired.v1` `target_param`
/// alone (`desired::VOCABULARY`, core 0.36, which retires the interim
/// `target`), `redundancy.v1` the interim row's `election`
/// (`redundancy::VOCABULARY`, core 0.39), `timing.v1` the interim row's
/// three keys (`timing::VOCABULARY`, core 0.53), and `arbitration.v1` the
/// interim row's `policy`, read on a requirement (`arbitration::VOCABULARY`,
/// core 0.54). A later major's own is [`vocabulary`]'s: `telemetry.v2`
/// adds `series` (`telemetry::VOCABULARY_V2`, #983 T1), `desired.v2`
/// `report`, `pointers` and `details` (`desired::v2::VOCABULARY`, core
/// 0.112, #986 J2), and `health.v2` publishes `reasons`, `details` and
/// `codes` (`health::v2::VOCABULARY`, core 0.113's Appendix D, #986 Q1);
/// `health.v1` publishes none, so a contract that lists it draws no W105
/// for a `health.<key>`. `alarms.v2` publishes `rules`
/// (`alarms::v2::VOCABULARY`, core 0.115's Appendix D, #984 S1), beside
/// `alarms.v1`'s empty table.
const VOCABULARIES: &[(&str, &[&str])] = &[
    (crate::freshness::NAME, crate::freshness::VOCABULARY),
    (crate::timing::NAME, crate::timing::VOCABULARY),
    (crate::telemetry::NAME, crate::telemetry::VOCABULARY),
    (crate::link::NAME, crate::link::VOCABULARY),
    (crate::arbitration::NAME, crate::arbitration::VOCABULARY),
    (crate::desired::NAME, crate::desired::VOCABULARY),
    (crate::alarms::NAME, crate::alarms::VOCABULARY),
    (
        "media",
        &[
            "tiers",
            "tier_param",
            "frame_clock",
            "control",
            "receiver_report",
        ],
    ),
    ("views", &["document"]),
    (crate::redundancy::NAME, crate::redundancy::VOCABULARY),
];

/// The vocabulary W105 reads for the profile `name` at `major`: a later
/// major's where it publishes its own, else [`VOCABULARIES`]' row.
fn vocabulary(name: &str, major: u32) -> Option<&'static [&'static str]> {
    if name == crate::telemetry::NAME && major == 2 {
        return Some(crate::telemetry::VOCABULARY_V2);
    }
    if name == crate::desired::NAME && major == 2 {
        return Some(crate::desired::v2::VOCABULARY);
    }
    if name == crate::health::NAME && major == 2 {
        return Some(crate::health::v2::VOCABULARY);
    }
    if name == crate::alarms::NAME && major == 2 {
        return Some(crate::alarms::v2::VOCABULARY);
    }
    VOCABULARIES
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, keys)| *keys)
}

/// The annotation keys that are the contract's own (core §9.3, Appendix
/// D): each profile's list. A key is the contract's by its name,
/// whichever major of its profile `uses` lists: under a major with no
/// table, a key left on `[defaults]` would otherwise load with no word.
const CONTRACT_KEYS: &[&[&str]] = &[
    crate::alarms::v2::CONTRACT_KEYS,
    crate::health::v2::CONTRACT_KEYS,
    crate::redundancy::CONTRACT_KEYS,
];

/// Whether `key` is one a profile gives the contract ([`CONTRACT_KEYS`]).
fn is_contract_key(key: &str) -> bool {
    CONTRACT_KEYS.iter().any(|keys| keys.contains(&key))
}

/// Whether `key` is one a published or interim vocabulary gives a
/// resource, or a requirement: a key of [`VOCABULARIES`] or of a later
/// major's table, whichever major `uses` lists, that is not the
/// contract's. A key of a profile with no vocabulary is neither.
fn is_elsewhere_key(key: &str) -> bool {
    let Some((profile, name)) = key.rsplit_once('.') else {
        return false;
    };
    let later: [(&str, &[&str]); 4] = [
        (crate::telemetry::NAME, crate::telemetry::VOCABULARY_V2),
        (crate::desired::NAME, crate::desired::v2::VOCABULARY),
        (crate::health::NAME, crate::health::v2::VOCABULARY),
        (crate::alarms::NAME, crate::alarms::v2::VOCABULARY),
    ];
    let listed = VOCABULARIES
        .iter()
        .copied()
        .chain(later)
        .any(|(p, keys)| p == profile && keys.contains(&name));
    listed && !is_contract_key(key)
}

/// Core §9.3, E054: one of the contract's own keys in a table that is
/// not `[annotations]`, per key.
fn misplaced_contract_keys(map: &BTreeMap<String, Value>, at: &str, report: &mut Report) {
    for key in map.keys().filter(|k| is_contract_key(k)) {
        report.push(Diagnostic::error(
            "E054",
            at,
            format!(
                "annotation {key:?} is the contract's own, and no default or resource carries \
                 it: write it once, in `[annotations]`"
            ),
        ));
    }
}

fn check_annotations(
    map: &BTreeMap<String, Value>,
    at: &str,
    profiles: &BTreeMap<String, u32>,
    report: &mut Report,
) {
    for (k, v) in map {
        if has_datetime(v) {
            report.push(Diagnostic::error(
                "E020",
                at,
                format!("annotation {k:?}: a TOML datetime has no JSON value"),
            ));
        }
        let Some((p, key)) = k.rsplit_once('.') else {
            report.push(Diagnostic::error(
                "E020",
                at,
                format!("annotation {k:?} is not <profile>.<key>"),
            ));
            continue;
        };
        if IfaceId::new(p, 1).is_err() || !is_ident(key) {
            report.push(Diagnostic::error(
                "E020",
                at,
                format!("annotation {k:?} is not <profile>.<key>"),
            ));
        } else if !profiles.contains_key(p) {
            report.push(Diagnostic::error(
                "E020",
                at,
                format!("annotation {k:?}: profile {p:?} is not listed in `uses`"),
            ));
        } else if let Some(keys) = vocabulary(p, profiles[p])
            && !keys.contains(&key)
        {
            report.push(Diagnostic::warning(
                "W105",
                at,
                format!("annotation {k:?} is not in {p}'s vocabulary {keys:?}"),
            ));
        }
    }
}

/// A TOML datetime reaches serde as an object with this private key.
fn has_datetime(v: &Value) -> bool {
    match v {
        Value::Object(m) => m.contains_key(a::DATETIME) || m.values().any(has_datetime),
        Value::Array(a) => a.iter().any(has_datetime),
        _ => false,
    }
}

fn check_gate(g: &str) -> bool {
    let Some((kind, name)) = g.split_once(':') else {
        return false;
    };
    let mut cs = name.chars();
    matches!(kind, "build" | "config" | "capability")
        && cs
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && cs.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_.-".contains(c))
}

/// resource > `[defaults.<kind>]` > `[defaults]`.
fn pick<T: Clone>(
    own: Option<&T>,
    kind: Option<&DefaultsBlock>,
    base: &DefaultsBlock,
    f: impl Fn(&DefaultsBlock) -> Option<&T>,
) -> Option<T> {
    own.or_else(|| kind.and_then(&f))
        .or_else(|| f(base))
        .cloned()
}

/// What E013 says to write (core §2.2, 0.57; #937): both spellings, so a
/// newcomer who meets the error needs no further reading.
const E013_SPELLINGS: &str =
    "write a number, the most members one instance will hold, or \"unbounded\"";

#[allow(clippy::too_many_lines)]
fn resolve_resource(raw: &str, spec: &ResourceSpec, cx: &mut Ctx<'_>) -> Option<Resource> {
    let at = at_res(raw);
    let template = match Template::parse(raw) {
        Ok(t) => t,
        Err(e) => {
            cx.report.push(Diagnostic::error("E010", at, e.to_string()));
            return None;
        }
    };
    let kind = spec.kind;
    let explicit = spec.explicit.unwrap_or(false);
    let token = token_of(kind, explicit);
    let errors_before = cx.report.errors().count();
    for f in spec_fields(spec) {
        if let Some(code) = illegal(kind, explicit, f) {
            let why = match code {
                "E019" => "`history` is for plain (non-explicit) stream and state resources only"
                    .to_owned(),
                "E046" => "`frame` is for a plain (non-explicit) stream resource only".to_owned(),
                _ => format!("`{f}` is not a field of kind = {:?}", kind.as_str()),
            };
            cx.report.push(Diagnostic::error(code, at.clone(), why));
        } else if f == "frame" && template.has_params() {
            cx.report.push(Diagnostic::error(
                "E046",
                at.clone(),
                "`frame` on a template with a parameter: a frame resource's fields are concrete",
            ));
        }
    }

    // Parameters.
    let tparams: Vec<(&str, bool)> = template.params().collect();
    for (name, rest) in &tparams {
        match spec.params.get(*name) {
            None => cx.report.push(Diagnostic::error(
                "E011",
                at.clone(),
                format!("template parameter {name:?} has no entry in `params`"),
            )),
            Some(t) => {
                if (*t == ParamType::Path) != *rest {
                    cx.report.push(Diagnostic::error(
                        "E012",
                        at.clone(),
                        format!("parameter {name:?}: `path` is the type of a rest parameter {{x...}}, and only of one"),
                    ));
                }
            }
        }
    }
    for name in spec.params.keys() {
        if !tparams.iter().any(|(n, _)| n == name) {
            cx.report.push(Diagnostic::error(
                "E011",
                at.clone(),
                format!("`params` declares {name:?}, which the template does not have"),
            ));
        }
    }
    // `"unbounded"` is 4294967295 from here on (§2.2, 0.57): the contract
    // carries one integer whichever spelling wrote it.
    let cardinality = spec.cardinality.map(a::Cardinality::value);
    match (template.has_params(), cardinality) {
        (true, None) => cx.report.push(Diagnostic::error(
            "E013",
            at.clone(),
            format!("a templated resource declares its `cardinality`; {E013_SPELLINGS}"),
        )),
        (true, Some(0)) => cx.report.push(Diagnostic::error(
            "E013",
            at.clone(),
            format!("`cardinality` is at least 1; {E013_SPELLINGS}"),
        )),
        (false, Some(_)) => cx.report.push(Diagnostic::error(
            "E014",
            at.clone(),
            "`cardinality` on a template without parameters",
        )),
        _ => {}
    }
    let single = |n: &str| {
        template
            .segments()
            .iter()
            .any(|s| matches!(s, Segment::Param(p) if p == n))
    };
    if let Some(e) = &spec.epoch
        && !single(e)
    {
        cx.report.push(Diagnostic::error(
            "E022",
            at.clone(),
            format!("`epoch` {e:?} is not a single-chunk parameter of the template"),
        ));
    }

    // Gates.
    let mut gate: Vec<String> = spec
        .gate
        .as_ref()
        .map(|g| g.items().into_iter().map(str::to_owned).collect())
        .unwrap_or_default();
    gate.sort();
    gate.dedup();
    if !gate.is_empty() && !spec.optional {
        cx.report.push(Diagnostic::error(
            "E016",
            at.clone(),
            "`gate` without `optional = true`",
        ));
    }
    for g in &gate {
        if !check_gate(g) {
            let hint = if g.starts_with("feature:") {
                " (draft 0's `feature:` is `build:` in draft 1)"
            } else {
                ""
            };
            cx.report.push(Diagnostic::error(
                "E017",
                at.clone(),
                format!(
                    "gate {g:?} is not build:|config:|capability: plus [a-z0-9][a-z0-9_.-]*{hint}"
                ),
            ));
        }
    }
    if let Some(d) = &spec.deprecated
        && let Some(m) = cx.minor
        && d.since > m
    {
        cx.report.push(Diagnostic::error(
            "E031",
            at.clone(),
            format!(
                "`deprecated.since` = {} is later than the interface minor {m}",
                d.since
            ),
        ));
    }

    // Annotations: defaults, then the kind's defaults, then the resource's own.
    check_annotations(&spec.annotations, &at, &cx.profiles, cx.report);
    misplaced_contract_keys(&spec.annotations, &at, cx.report);
    let kd = cx.defaults.for_kind(kind).cloned();
    let kd = kd.as_ref();
    let mut annotations = cx.base.annotations.clone();
    if let Some(k) = kd {
        annotations.extend(k.annotations.clone());
    }
    annotations.extend(spec.annotations.clone());

    let body = if kind == Kind::Operation {
        resolve_op(&at, spec, kd, &tparams, cx)
    } else {
        resolve_data(&at, spec, kind, explicit, kd, &template, &annotations, cx)
    };
    if cx.report.errors().count() > errors_before {
        return None;
    }
    Some(Resource {
        template,
        kind,
        token,
        doc: spec.doc.clone(),
        params: spec.params.clone(),
        cardinality,
        epoch: spec.epoch.clone(),
        optional: spec.optional,
        gate,
        deprecated: spec.deprecated.clone(),
        annotations,
        body: body?,
    })
}

fn resolve_type(
    r: Option<&TypeRef>,
    what: &str,
    at: &str,
    template: Option<&Template>,
    cx: &mut Ctx<'_>,
) -> Option<TypeId> {
    let t = cx.schemas.resolve(r?, &format!("{at} {what}"), cx.report)?;
    if let (
        TypeId::Raw {
            media_param: Some(p),
            ..
        },
        Some(tpl),
    ) = (&t, template)
    {
        let ok = tpl
            .segments()
            .iter()
            .any(|s| matches!(s, Segment::Param(n) if n == p));
        if !ok {
            cx.report.push(Diagnostic::error(
                "E025",
                at,
                format!(
                    "{what}: `media_param` {p:?} is not a single-chunk parameter of the template"
                ),
            ));
        }
    }
    Some(t)
}

#[allow(clippy::too_many_arguments)]
fn resolve_data(
    at: &str,
    spec: &ResourceSpec,
    kind: Kind,
    explicit: bool,
    kd: Option<&DefaultsBlock>,
    template: &Template,
    annotations: &BTreeMap<String, Value>,
    cx: &mut Ctx<'_>,
) -> Option<Body> {
    if spec.type_.is_none() {
        cx.report.push(Diagnostic::error(
            "E015",
            at,
            format!("kind = {:?} requires `type`", kind.as_str()),
        ));
    }
    let type_ = resolve_type(spec.type_.as_ref(), "type", at, Some(template), cx);
    let attachment = resolve_type(
        spec.attachment.as_ref(),
        "attachment",
        at,
        Some(template),
        cx,
    );
    // §7.1 (0.75, narrowed by 0.92): a packed record needs CH's tag, which
    // an explicit stream's samples and an attachment never carry.
    if kind == Kind::Stream && explicit && type_.as_ref().is_some_and(TypeId::is_packed) {
        cx.report.push(Diagnostic::error(
            "E044",
            at,
            "type: a packed type on an explicit stream, whose samples carry no CH for its tag",
        ));
    }
    if attachment.as_ref().is_some_and(TypeId::is_packed) {
        cx.report.push(Diagnostic::error(
            "E044",
            at,
            "attachment: a packed type as an attachment, which carries no CH for its tag",
        ));
    }
    let base = cx.base.clone();
    // W103 is judged on resolved types only: a type that is missing (E015)
    // or does not resolve (E023, E024) says nothing about its kind.
    let encoding = match &type_ {
        Some(t) if t.is_json() => Some(
            pick(spec.encoding.as_ref(), kd, &base, |b| b.encoding.as_ref())
                .unwrap_or(Encoding::Json),
        ),
        Some(_) => {
            if spec.encoding.is_some() {
                cx.report.push(Diagnostic::warning(
                    "W103",
                    at,
                    "`encoding` on a protobuf or raw type is ignored",
                ));
            }
            None
        }
        None => None,
    };
    let attachment_encoding = match &attachment {
        Some(t) if t.is_json() => Some(
            pick(spec.attachment_encoding.as_ref(), kd, &base, |b| {
                b.attachment_encoding.as_ref()
            })
            .unwrap_or(Encoding::Json),
        ),
        None if spec.attachment.is_some() => None,
        _ => {
            if spec.attachment_encoding.is_some() {
                cx.report.push(Diagnostic::warning(
                    "W103",
                    at,
                    "`attachment_encoding` without a JSON Schema attachment is ignored",
                ));
            }
            None
        }
    };
    let (rel, cong, prio) = match (kind, explicit) {
        (Kind::Stream, false) => (Reliability::BestEffort, Congestion::Drop, Priority::Data),
        (Kind::Stream, true) => (Reliability::BestEffort, Congestion::Drop, Priority::DataLow),
        _ => (Reliability::Reliable, Congestion::Block, Priority::Data),
    };
    let history = if illegal(kind, explicit, "history").is_none() {
        let h = pick(spec.history.as_ref(), kd, &base, |b| b.history.as_ref());
        check_history(spec.history.as_ref(), at, cx.report);
        match h {
            None | Some(a::History::Flag(false)) => None,
            Some(a::History::Flag(true)) => Some(HistoryParams {
                depth: 1,
                miss_detection_ms: None,
            }),
            Some(a::History::Params(p)) => Some(p),
        }
    } else {
        None
    };
    let frame = match &spec.frame {
        Some(f) if kind == Kind::Stream && !explicit && !template.has_params() => {
            resolve_frame(at, f, type_.as_ref(), annotations, cx)
        }
        _ => None,
    };
    let (mut rate, mut retention_s) = (None, None);
    if kind == Kind::Event {
        match &spec.rate {
            None => cx.report.push(Diagnostic::error(
                "E015",
                at,
                "kind = \"event\" requires `rate`",
            )),
            Some(s) => {
                rate = Rate::parse(s);
                if rate.is_none() {
                    cx.report.push(Diagnostic::error(
                        "E026",
                        at,
                        format!("`rate` {s:?} is not \"rare\", \"low\" or \"burst(<n>/h)\""),
                    ));
                }
            }
        }
        match &spec.retention {
            None => cx.report.push(Diagnostic::error(
                "E015",
                at,
                "kind = \"event\" requires `retention`",
            )),
            Some(s) => {
                retention_s = parse_duration_s(s);
                if retention_s.is_none() {
                    cx.report.push(Diagnostic::error(
                        "E026",
                        at,
                        format!("`retention` {s:?} is not a positive duration <n>s|m|h|d|w"),
                    ));
                }
            }
        }
    }
    Some(Body::Data(Data {
        type_: type_?,
        attachment,
        encoding,
        attachment_encoding,
        reliability: pick(spec.reliability.as_ref(), kd, &base, |b| {
            b.reliability.as_ref()
        })
        .unwrap_or(rel),
        congestion: pick(spec.congestion.as_ref(), kd, &base, |b| {
            b.congestion.as_ref()
        })
        .unwrap_or(cong),
        priority: pick(spec.priority.as_ref(), kd, &base, |b| b.priority.as_ref()).unwrap_or(prio),
        express: pick(spec.express.as_ref(), kd, &base, |b| b.express.as_ref()).unwrap_or(false),
        history,
        frame,
        rate,
        retention_s,
    }))
}

/// A frame resource's `frame` table (core §7.7, §9.2 cascade 8): E048 for
/// each value outside §7.7's table; E047 for a type that resolved and is
/// not packed, or whose packed declaration has an extension marker; E049
/// for a deadband its record type's layout does not take; E050 for the
/// timing it cannot keep, once its values are E048's none. `None` on any
/// E048, so the resource carries no table.
fn resolve_frame(
    at: &str,
    spec: &a::FrameSpec,
    type_: Option<&TypeId>,
    annotations: &BTreeMap<String, Value>,
    cx: &mut Ctx<'_>,
) -> Option<crate::frame::FrameParams> {
    let params = match crate::frame::FrameParams::resolve(spec) {
        Ok(p) => Some(p),
        Err(why) => {
            for w in why {
                cx.report.push(Diagnostic::error("E048", at, w));
            }
            None
        }
    };
    // E047 and E049 read the record type: they wait for one that resolves.
    match type_ {
        Some(t) if !t.is_packed() => cx.report.push(Diagnostic::error(
            "E047",
            at,
            format!("a frame resource's type is {}, not packed", t.kind_str()),
        )),
        Some(t) => {
            if let Some(layout) = cx.schemas.packed_layout(t).cloned() {
                // Once per resource, whichever halves it meets: the marker
                // is named first.
                let text = layout
                    .fields()
                    .find(|f| matches!(f.kind, crate::packed::FieldKind::Text { .. }));
                if layout
                    .items
                    .iter()
                    .any(|i| matches!(i, crate::packed::Item::Marker))
                {
                    cx.report.push(Diagnostic::error(
                        "E047",
                        at,
                        "a frame resource's packed type has an extension marker: a delta \
                         record's bitmap has one width for every reader",
                    ));
                } else if let Some(f) = text {
                    cx.report.push(Diagnostic::error(
                        "E047",
                        at,
                        format!(
                            "a frame resource's packed type has a text field, {:?}: a frame's \
                             fields are sampled measurements",
                            f.name
                        ),
                    ));
                }
                for name in spec.deadband.keys() {
                    match layout.fields().find(|f| &f.name == name) {
                        None => cx.report.push(Diagnostic::error(
                            "E049",
                            at,
                            format!("the deadband names {name:?}, no field of the record type"),
                        )),
                        Some(f) if !crate::frame::takes_deadband(f) => {
                            cx.report.push(Diagnostic::error(
                                "E049",
                                at,
                                format!(
                                    "the deadband names {name:?}, a {} field: only an int, \
                                     fixed or counter takes one",
                                    f.kind.as_str()
                                ),
                            ));
                        }
                        Some(_) => {}
                    }
                }
            }
        }
        None => {}
    }
    let params = params?;
    check_frame_timing(at, &params, annotations, cx.report);
    check_frame_horizon(at, &params, annotations, cx.report);
    Some(params)
}

/// W108 (core §7.7, `freshness.v1` §2.4): a frame resource whose interval
/// is above half its horizon. Its owner puts a frame at least every
/// ttl/2, so a cadence it states above that is one it cannot keep. An
/// unstated interval, and a horizon that does not read, give none.
fn check_frame_horizon(
    at: &str,
    params: &crate::frame::FrameParams,
    annotations: &BTreeMap<String, Value>,
    report: &mut Report,
) {
    let (Some(ttl), Some(interval)) = (
        crate::freshness::horizon(Kind::Stream, annotations).ttl(),
        params.interval_ms(annotations),
    ) else {
        return;
    };
    if u128::from(interval) * 2 > ttl.as_millis() {
        report.push(Diagnostic::warning(
            "W108",
            at,
            format!(
                "the frame's interval, {interval} ms, is above half its `freshness.ttl_s` = {}: \
                 its owner puts a frame at least every ttl/2",
                ttl.as_secs()
            ),
        ));
    }
}

/// E050 (core §7.7, `timing.v1` §2.3): a deadline below the span, each
/// deadband whose `max_records` × the frame's interval passes the
/// deadline (an unstated interval always), and a lifespan. The `timing.*`
/// values are read as `timing.v1` §2.2 reads them: one that does not read
/// gives none.
fn check_frame_timing(
    at: &str,
    params: &crate::frame::FrameParams,
    annotations: &BTreeMap<String, Value>,
    report: &mut Report,
) {
    let crate::timing::Declaration::Declared(d) =
        crate::timing::declaration(Kind::Stream, annotations)
    else {
        return;
    };
    let ms = |x: std::time::Duration| u64::try_from(x.as_millis()).unwrap_or(u64::MAX);
    if let Some(deadline) = d.deadline.map(ms) {
        if let Some(span) = params.span_ms()
            && deadline < span
        {
            report.push(Diagnostic::error(
                "E050",
                at,
                format!(
                    "`timing.deadline_ms` = {deadline} is below the frame's span, {span} ms: \
                     every frame that keeps its cadence would miss it"
                ),
            ));
        }
        let interval = params.interval_ms(annotations);
        for (name, db) in &params.deadband {
            let fits =
                interval.is_some_and(|i| u64::from(db.max_records).saturating_mul(i) <= deadline);
            if !fits {
                report.push(Diagnostic::error(
                    "E050",
                    at,
                    match interval {
                        Some(i) => format!(
                            "the deadband on {name:?}: {} records of {i} ms pass \
                             `timing.deadline_ms` = {deadline}",
                            db.max_records
                        ),
                        None => format!(
                            "the deadband on {name:?} beside `timing.deadline_ms`, and no \
                             interval stated: neither a step nor `timing.period_ms`"
                        ),
                    },
                ));
            }
        }
    }
    if d.lifespan.is_some() {
        report.push(Diagnostic::error(
            "E050",
            at,
            "`timing.lifespan_ms` on a frame resource: a lifespan reads each sample's Zenoh \
             timestamp, and a frame's records carry none of their own",
        ));
    }
}

fn resolve_op(
    at: &str,
    spec: &ResourceSpec,
    kd: Option<&DefaultsBlock>,
    tparams: &[(&str, bool)],
    cx: &mut Ctx<'_>,
) -> Option<Body> {
    for (f, set) in [
        ("request", spec.request.is_some()),
        ("response", spec.response.is_some()),
    ] {
        if !set {
            cx.report.push(Diagnostic::error(
                "E015",
                at,
                format!("kind = \"operation\" requires `{f}`"),
            ));
        }
    }
    let request = resolve_type(spec.request.as_ref(), "request", at, None, cx);
    let response = resolve_type(spec.response.as_ref(), "response", at, None, cx);
    let error = resolve_type(spec.error.as_ref(), "error", at, None, cx);
    let summary = resolve_type(spec.summary.as_ref(), "summary", at, None, cx);
    // §7.1 (0.92): an operation's request, response, error and summary may
    // each be packed, since §7.5's forms carry the tag in their CH.
    let base = cx.base.clone();
    let replies =
        pick(spec.replies.as_ref(), kd, &base, |b| b.replies.as_ref()).unwrap_or(Replies::One);
    if spec.summary.is_some() && replies != Replies::Many {
        cx.report.push(Diagnostic::error(
            "E033",
            at,
            "`summary` without `replies = \"many\"`",
        ));
    }
    let idempotent = pick(spec.idempotent.as_ref(), kd, &base, |b| {
        b.idempotent.as_ref()
    })
    .unwrap_or(false);
    let serving = pick(spec.serving.as_ref(), kd, &base, |b| b.serving.as_ref())
        .unwrap_or(Serving::Exclusive);
    if serving == Serving::Replicated && !idempotent {
        cx.report.push(Diagnostic::error(
            "E018",
            at,
            "`serving = \"replicated\"` requires `idempotent = true`",
        ));
    }
    if let Some(req) = &request
        && let Some(fields) = cx.schemas.field_names(req)
    {
        let rep: Vec<&str> = tparams
            .iter()
            .map(|(n, _)| *n)
            .filter(|n| fields.iter().any(|f| f == n))
            .collect();
        if !rep.is_empty() {
            cx.report.push(Diagnostic::warning(
                "W102",
                at,
                format!("the request type repeats template parameter(s) {rep:?} (D21)"),
            ));
        }
    }
    let any_json = [&request, &response, &error, &summary]
        .into_iter()
        .any(|t| t.as_ref().is_some_and(TypeId::is_json));
    // As for data, W103 waits for every type to resolve.
    let unresolved = [
        (&spec.request, &request),
        (&spec.response, &response),
        (&spec.error, &error),
        (&spec.summary, &summary),
    ]
    .iter()
    .any(|(written, resolved)| written.is_some() && resolved.is_none())
        || request.is_none()
        || response.is_none();
    let encoding = if any_json {
        Some(
            pick(spec.encoding.as_ref(), kd, &base, |b| b.encoding.as_ref())
                .unwrap_or(Encoding::Json),
        )
    } else {
        if spec.encoding.is_some() && !unresolved {
            cx.report.push(Diagnostic::warning(
                "W103",
                at,
                "`encoding` on an operation without JSON Schema types is ignored",
            ));
        }
        None
    };
    // Core §5.1 (O8), E052: an expiring operation's `expires_ms`, the
    // resource's own, never defaulted.
    if let Some(ms) = spec.expires_ms
        && !(1..=EXPIRES_MS_MAX).contains(&ms)
    {
        cx.report.push(Diagnostic::error(
            "E052",
            at,
            format!("`expires_ms` is {ms}, not from 1 to {EXPIRES_MS_MAX} (core §5.1)"),
        ));
    }
    Some(Body::Operation(Operation {
        request: request?,
        response: response?,
        error,
        summary,
        encoding,
        idempotent,
        fanout: pick(spec.fanout.as_ref(), kd, &base, |b| b.fanout.as_ref())
            .unwrap_or(Fanout::Forbidden),
        serving,
        replies,
        timeout_ms: pick(spec.timeout_ms.as_ref(), kd, &base, |b| {
            b.timeout_ms.as_ref()
        }),
        expires_ms: spec.expires_ms,
        priority: pick(spec.priority.as_ref(), kd, &base, |b| b.priority.as_ref())
            .unwrap_or(Priority::InteractiveHigh),
    }))
}

/// The type a resource is read as, for the overlap lint (W101).
fn read_type(r: &Resource) -> (Option<&TypeId>, Option<&TypeId>) {
    match &r.body {
        Body::Data(d) => (Some(&d.type_), None),
        Body::Operation(o) => (Some(&o.request), Some(&o.response)),
    }
}

/// D1: one shape per kind token. Checked over every template that parses,
/// whatever else is wrong with its resource, so the codes reported do not
/// depend on the order lints run in.
fn check_shapes(file: &ContractFile, report: &mut Report) {
    let mut shapes: BTreeMap<(KindToken, String), &str> = BTreeMap::new();
    for (raw, spec) in &file.resources {
        let Ok(t) = Template::parse(raw) else {
            continue;
        };
        let token = token_of(spec.kind, spec.explicit.unwrap_or(false));
        let k = (token, t.shape());
        if let Some(first) = shapes.get(&k) {
            report.push(Diagnostic::error(
                "E021",
                at_res(raw),
                format!(
                    "same shape {:?} as {first:?} under the `{}` token",
                    t.shape(),
                    token.as_str()
                ),
            ));
        } else {
            shapes.insert(k, raw);
        }
    }
}

/// D1: overlapping templates under one token with different types are
/// flagged (W101). Only resolved resources have a type to compare.
fn check_overlaps(resources: &[Resource], report: &mut Report) {
    for (i, x) in resources.iter().enumerate() {
        for y in &resources[i + 1..] {
            if x.token == y.token
                && x.template.overlaps(&y.template)
                && read_type(x) != read_type(y)
            {
                report.push(Diagnostic::warning(
                    "W101",
                    at_res(y.template.as_str()),
                    format!(
                        "overlaps {:?} under `{}` with a different type; a key resolves most-literal-first",
                        x.template.as_str(),
                        x.token.as_str()
                    ),
                ));
            }
        }
    }
}

fn resolve_requirement(role: &str, req: &a::Requirement, cx: &mut Ctx<'_>) -> Option<Requirement> {
    let at = format!("requires.{role}");
    let before = cx.report.errors().count();
    if !is_ident(role) {
        cx.report.push(Diagnostic::error(
            "E030",
            at.clone(),
            format!("role {role:?} is not [a-z][a-z0-9_]*"),
        ));
    }
    let iface = IfaceId::from_str(&req.interface);
    if iface.is_err() {
        cx.report.push(Diagnostic::error(
            "E030",
            at.clone(),
            format!("interface {:?} is not <name>.v<major>", req.interface),
        ));
    }
    let resources = req.resources.as_ref().map(|v| {
        let mut v = v.clone();
        v.sort();
        v.dedup();
        v
    });
    for r in resources.iter().flatten() {
        if Template::parse(r).is_err() {
            cx.report.push(Diagnostic::error(
                "E030",
                at.clone(),
                format!("resource {r:?} is not a template"),
            ));
        }
    }
    if resources.as_ref().is_some_and(Vec::is_empty) {
        cx.report.push(Diagnostic::error(
            "E030",
            at.clone(),
            "`resources = []` consumes nothing; omit it to consume everything",
        ));
    }
    check_annotations(&req.annotations, &at, &cx.profiles, cx.report);
    if cx.report.errors().count() > before {
        return None;
    }
    Some(Requirement {
        interface: iface.ok()?,
        resources,
        cardinality: req.cardinality.unwrap_or(RequireCardinality::One),
        optional: req.optional,
        doc: req.doc.clone(),
        annotations: req.annotations.clone(),
    })
}

/// Checks across a set of contracts: one file per interface id (E036), and
/// every requirement naming resources its interface declares, when that
/// interface is in the set (E035). The set is taken in the order given (a
/// directory's files in name order): E036 falls on each later declaration,
/// and E035 checks against the first (spec §9.2).
#[must_use]
pub fn check_set(contracts: &[&Contract]) -> Report {
    let mut report = Report::default();
    let mut by_id: BTreeMap<String, &Contract> = BTreeMap::new();
    for c in contracts {
        match by_id.entry(c.iface.to_string()) {
            std::collections::btree_map::Entry::Occupied(e) => {
                report.push(Diagnostic::error(
                    "E036",
                    "interface",
                    format!("{} is declared twice", e.key()),
                ));
            }
            std::collections::btree_map::Entry::Vacant(e) => {
                e.insert(c);
            }
        }
    }
    for c in contracts {
        for (role, req) in &c.requires {
            let Some(target) = by_id.get(&req.interface.to_string()) else {
                continue;
            };
            for r in req.resources.iter().flatten() {
                if !target.resources.iter().any(|x| x.template.as_str() == r) {
                    report.push(Diagnostic::error(
                        "E035",
                        format!("{}: requires.{role}", c.iface),
                        format!("{} declares no resource {r:?}", req.interface),
                    ));
                }
            }
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(src: &str) -> Vec<&'static str> {
        load_str(src, Path::new("."), None).report.codes()
    }

    const HEAD: &str = "[interface]\nname = \"t\"\nmajor = 1\nminor = 0\n";

    /// W105 reads the vocabulary of the major a contract uses:
    /// `telemetry.v2` adds `series` to `telemetry.v1`'s four keys (#983 T1).
    #[test]
    fn a_later_major_reads_its_own_vocabulary() {
        let src = |major: u32| {
            format!(
                "[interface]\nname = \"t\"\nmajor = 1\nminor = 0\nuses = [\"telemetry.v{major}\"]\n\
                 [resources.\"a\"]\nkind = \"stream\"\ntype = {{ raw = \"image/jpeg\" }}\n\
                 annotations = {{ \"telemetry.series\" = {{ n = {{ kind = \"counter\" }} }} }}\n"
            )
        };
        assert_eq!(codes(&src(1)), ["W105"]);
        assert!(codes(&src(2)).is_empty(), "{:?}", codes(&src(2)));
    }

    /// `alarms.v2` publishes `rules`, and `alarms.v1`'s table stays empty
    /// (core Appendix D, #984 S1).
    #[test]
    fn alarms_v2_reads_its_own_vocabulary() {
        // `alarms.rules` is the contract's (§9.3), so it is written in
        // `[annotations]`; a key of no vocabulary is read where it is.
        let src = |major: u32, key: &str| {
            format!(
                "[interface]\nname = \"t\"\nmajor = 1\nminor = 0\nuses = [\"alarms.v{major}\"]\n\
                 [annotations]\n\"alarms.{key}\" = []\n\
                 [resources.\"a\"]\nkind = \"stream\"\ntype = {{ raw = \"image/jpeg\" }}\n"
            )
        };
        assert_eq!(codes(&src(1, "rules")), ["W105"]);
        assert!(
            codes(&src(2, "rules")).is_empty(),
            "{:?}",
            codes(&src(2, "rules"))
        );
        assert_eq!(codes(&src(2, "severity_default")), ["W105"]);
    }

    /// Core §9.3, E054: a key has one place. The contract's five keys on a
    /// defaults table or a resource, by name whichever major `uses` lists;
    /// any other key of a vocabulary in `[annotations]`; per key, in each
    /// table that writes it. A key of no vocabulary draws none, and E053
    /// does not fall on a key that draws E054.
    #[test]
    fn a_key_in_the_wrong_table_is_e054() {
        let head = |uses: &str| {
            format!("[interface]\nname = \"t\"\nmajor = 1\nminor = 0\nuses = [{uses}]\n")
        };
        let res = "[resources.\"a\"]\nkind = \"state\"\ntype = { raw = \"image/jpeg\" }\n";
        let own = [
            ("alarms.v2", "alarms.rules", "[]"),
            ("alarms.v1", "alarms.rules", "[]"),
            ("health.v2", "health.reasons", "[]"),
            ("health.v2", "health.details", "[]"),
            ("health.v2", "health.codes", "[]"),
            ("health.v1", "health.reasons", "[]"),
            ("redundancy.v1", "redundancy.election", "\"claim\""),
            ("redundancy.v2", "redundancy.election", "\"claim\""),
        ];
        for (uses, key, value) in own {
            let head = head(&format!("{uses:?}"));
            let line = format!("{key:?} = {value}\n");
            // In `[annotations]`: no E054 (alarms.v1's key is W105 there).
            let ok = codes(&format!("{head}[annotations]\n{line}{res}"));
            assert!(!ok.contains(&"E054"), "{uses} {key}: {ok:?}");
            // On each table that is not the contract's.
            for table in ["defaults.annotations", "defaults.state.annotations"] {
                let got = codes(&format!("{head}[{table}]\n{line}{res}"));
                assert!(
                    got.iter().filter(|c| **c == "E054").count() == 1,
                    "{uses} {key} {table}: {got:?}"
                );
            }
            let got = codes(&format!(
                "{head}{res}annotations = {{ {key:?} = {value} }}\n"
            ));
            assert!(
                got.iter().filter(|c| **c == "E054").count() == 1,
                "{uses} {key} on a resource: {got:?}"
            );
            // With no resource: E054 alone, never E053 beside it.
            let got = codes(&format!("{head}[defaults.annotations]\n{line}"));
            assert!(!got.contains(&"E053"), "{uses} {key}: {got:?}");
            assert_eq!(got.iter().filter(|c| **c == "E054").count(), 1, "{got:?}");
        }
        // A key of a vocabulary that is no contract's, in `[annotations]`.
        for (uses, key, value) in [
            ("freshness.v1", "freshness.ttl_s", "30"),
            ("freshness.v2", "freshness.ttl_s", "30"),
            ("telemetry.v2", "telemetry.series", "\"a\""),
            ("arbitration.v1", "arbitration.policy", "\"exclusive\""),
            ("views.v1", "views.document", "true"),
        ] {
            let text = format!(
                "{}[annotations]\n{key:?} = {value}\n{res}",
                head(&format!("{uses:?}"))
            );
            let l = load_str(&text, Path::new("."), None);
            let at: Vec<_> = l
                .report
                .0
                .iter()
                .filter(|d| d.code == "E054")
                .map(|d| d.at.as_str())
                .collect();
            assert_eq!(at, ["annotations"], "{uses} {key}:\n{}", l.report);
        }
        // A key of a profile with no vocabulary is neither's.
        let free = format!(
            "{}[annotations]\n\"tc.owner\" = \"a\"\n{res}",
            head("\"tc.v1\"")
        );
        assert!(codes(&free).is_empty(), "{:?}", codes(&free));
        // The message names the table the key goes in.
        let l = load_str(
            &format!(
                "{}[defaults.annotations]\n\"alarms.rules\" = []\n{res}",
                head("\"alarms.v2\"")
            ),
            Path::new("."),
            None,
        );
        assert!(l.contract.is_none());
        let d = l.report.0.iter().find(|d| d.code == "E054").expect("E054");
        assert_eq!(d.at, "defaults");
        assert!(d.message.ends_with("in `[annotations]`"), "{}", d.message);
    }

    #[test]
    fn rates_and_durations() {
        assert_eq!(Rate::parse("burst(12/h)"), Some(Rate::Burst(12)));
        for bad in ["burst(0/h)", "burst(012/h)", "burst(/h)", "often"] {
            assert_eq!(Rate::parse(bad), None, "{bad}");
        }
        assert_eq!(parse_duration_s("7d"), Some(604_800));
        assert_eq!(parse_duration_s("0s"), None);
        assert_eq!(parse_duration_s("7"), None);
    }

    #[test]
    fn defaults_expand_before_resolution() {
        let src = format!(
            "{HEAD}[defaults.stream]\npriority = \"data_low\"\n\
             [resources.\"a\"]\nkind = \"stream\"\ntype = {{ raw = \"image/jpeg\" }}\n\
             [resources.\"b\"]\nkind = \"stream\"\ntype = {{ raw = \"image/jpeg\" }}\npriority = \"data_high\"\n"
        );
        let l = load_str(&src, Path::new("."), None);
        let c = l.contract.expect("valid");
        let prio = |t: &str| match &c.resource(KindToken::Stream, t).unwrap().body {
            Body::Data(d) => d.priority,
            Body::Operation(_) => unreachable!(),
        };
        assert_eq!(prio("a"), Priority::DataLow);
        assert_eq!(prio("b"), Priority::DataHigh);
    }

    #[test]
    fn kind_tokens() {
        let src = format!(
            "{HEAD}[resources.\"a\"]\nkind = \"state\"\nexplicit = true\ntype = {{ raw = \"text/plain\" }}\n\
             [resources.\"b\"]\nkind = \"event\"\nrate = \"low\"\nretention = \"7d\"\ntype = {{ raw = \"text/plain\" }}\n"
        );
        let c = load_str(&src, Path::new("."), None)
            .contract
            .expect("valid");
        assert!(c.resource(KindToken::ExplicitState, "a").is_some());
        assert!(c.resource(KindToken::Events, "b").is_some());
    }

    #[test]
    fn lints_have_stable_codes() {
        let raw = "type = { raw = \"text/plain\" }";
        assert_eq!(
            codes(&format!(
                "{HEAD}[resources.\"a/{{x}}\"]\nkind = \"stream\"\n{raw}\n"
            )),
            ["E011", "E013"]
        );
        assert_eq!(
            codes(&format!(
                "{HEAD}[resources.\"a\"]\nkind = \"stream\"\n{raw}\ngate = \"feature:x\"\n"
            )),
            ["E016", "E017"]
        );
        assert_eq!(
            codes(&format!(
                "{HEAD}[resources.\"a\"]\nkind = \"stream\"\nexplicit = true\nhistory = true\n{raw}\n"
            )),
            ["E019"]
        );
        assert_eq!(
            codes(&format!(
                "{HEAD}[resources.\"a\"]\nkind = \"event\"\n{raw}\n"
            )),
            ["E015", "E015"]
        );
        assert_eq!(
            codes(&format!(
                "{HEAD}[resources.\"a/{{x}}\"]\nkind = \"stream\"\nparams = {{ x = \"string\" }}\ncardinality = 4\n{raw}\n\
                 [resources.\"a/{{y}}\"]\nkind = \"stream\"\nparams = {{ y = \"string\" }}\ncardinality = 4\n{raw}\n"
            )),
            ["E021"]
        );
        assert_eq!(
            codes(&format!(
                "{HEAD}[resources.\"a\"]\nkind = \"stream\"\n{raw}\nannotations = {{ \"freshness.ttl_s\" = 1 }}\n"
            )),
            ["E020"]
        );
        assert_eq!(
            codes(&format!(
                "{HEAD}[resources.\"a\"]\nkind = \"stream\"\ntype = \"json:Nope\"\n"
            )),
            ["E023"]
        );
        assert_eq!(codes("[interface]\nname = \"t\"\nmajor = 1\n"), ["W104"]);
        assert_eq!(codes("[interface]\nname = \"t\"\n"), ["E000"]);
    }

    /// `cardinality = "unbounded"` (core §2.2, 0.57; #937): the contract
    /// carries 4294967295, so both spellings have one fingerprint; any other
    /// string, a negative number or a float is not the format's shape; and
    /// E013 says what to write.
    #[test]
    fn cardinality_unbounded_is_the_no_ceiling_value() {
        let src = |card: &str| {
            format!(
                "{HEAD}[resources.\"a/{{x}}\"]\nkind = \"stream\"\nparams = {{ x = \"string\" }}\n\
                 {card}type = {{ raw = \"text/plain\" }}\n"
            )
        };
        let load = |card: &str| load_str(&src(card), Path::new("."), None);
        let named = load("cardinality = \"unbounded\"\n")
            .contract
            .expect("valid");
        let number = load("cardinality = 4294967295\n").contract.expect("valid");
        let r = named.resource(KindToken::Stream, "a/{x}").unwrap();
        assert_eq!(r.cardinality, Some(crate::budget::NO_CEILING));
        assert_eq!(
            crate::canonical::canonical_bytes(&named),
            crate::canonical::canonical_bytes(&number)
        );
        assert_eq!(
            crate::canonical::Fingerprint::of(&named),
            crate::canonical::Fingerprint::of(&number)
        );
        for bad in [
            "cardinality = \"Unbounded\"\n",
            "cardinality = \"many\"\n",
            "cardinality = \"4\"\n",
            "cardinality = -1\n",
            "cardinality = 4.0\n",
        ] {
            assert_eq!(codes(&src(bad)), ["E000"], "{bad}");
        }
        let at_least_one = load("cardinality = 0\n");
        for l in [load(""), at_least_one] {
            let d = &l.report.0;
            assert_eq!(d.len(), 1, "{}", l.report);
            assert_eq!(d[0].code, "E013");
            assert!(
                d[0].message.ends_with(
                    "write a number, the most members one instance will hold, or \"unbounded\""
                ),
                "{}",
                d[0].message
            );
        }
        let untemplated = format!(
            "{HEAD}[resources.\"a\"]\nkind = \"stream\"\ncardinality = \"unbounded\"\n\
             type = {{ raw = \"text/plain\" }}\n"
        );
        assert_eq!(codes(&untemplated), ["E014"]);
    }

    /// W103 is judged on resolved types: an unresolved one (E023) says
    /// nothing about whether a JSON Schema type takes the encoding.
    #[test]
    fn w103_waits_for_the_types() {
        let op = |types: &str| {
            codes(&format!(
                "{HEAD}[resources.\"a\"]\nkind = \"operation\"\n{types}\nencoding = \"cbor\"\n"
            ))
        };
        assert_eq!(
            codes(&format!(
                "{HEAD}[resources.\"a\"]\nkind = \"stream\"\ntype = \"json:Nope\"\nencoding = \"cbor\"\n"
            )),
            ["E023"]
        );
        assert_eq!(
            codes(&format!(
                "{HEAD}[resources.\"a\"]\nkind = \"stream\"\ntype = {{ raw = \"a/b\" }}\nattachment = \"json:Nope\"\nattachment_encoding = \"cbor\"\n"
            )),
            ["E023"]
        );
        assert_eq!(
            codes(&format!(
                "{HEAD}[resources.\"a\"]\nkind = \"stream\"\ntype = {{ raw = \"a/b\" }}\nattachment_encoding = \"cbor\"\n"
            )),
            ["W103"]
        );
        let raw = "{ raw = \"a/b\" }";
        assert_eq!(op(&format!("request = {raw}\nresponse = {raw}")), ["W103"]);
        assert_eq!(
            op(&format!(
                "request = {raw}\nresponse = {raw}\nerror = \"json:Nope\""
            )),
            ["E023"]
        );
    }

    /// Under E036, E035 checks a requirement against the first declaration
    /// in the order given; the later ones are the duplicates.
    #[test]
    fn a_set_checks_against_the_first_declaration() {
        let load = |src: String| load_str(&src, Path::new("."), None).contract.unwrap();
        let decl = |res: &str| {
            load(format!(
                "[interface]\nname = \"d\"\nmajor = 1\nminor = 0\n\
                 [resources.{res}]\nkind = \"stream\"\ntype = {{ raw = \"a/b\" }}\n"
            ))
        };
        let (first, second) = (decl("x"), decl("y"));
        let user = load(format!(
            "{HEAD}[requires.r]\ninterface = \"d.v1\"\nresources = [\"x\"]\n"
        ));
        assert_eq!(check_set(&[&first, &second, &user]).codes(), ["E036"]);
        assert_eq!(
            check_set(&[&second, &first, &user]).codes(),
            ["E035", "E036"]
        );
    }

    #[test]
    fn same_shape_under_different_tokens_is_fine() {
        let raw = "type = { raw = \"text/plain\" }";
        let src = format!(
            "{HEAD}[resources.\"a/{{x}}\"]\nkind = \"stream\"\nparams = {{ x = \"string\" }}\ncardinality = 2\n{raw}\n\
             [resources.\"a/{{y}}\"]\nkind = \"state\"\nparams = {{ y = \"string\" }}\ncardinality = 2\n{raw}\n"
        );
        assert!(codes(&src).is_empty());
    }
}
