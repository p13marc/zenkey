//! The profiles' fixtures (`spec/profiles/*/conformance/`, #719).
//!
//! Each fixture holds its inputs and the expected outputs, and this test
//! checks them. Every file under a profile's `conformance/` must be one
//! this crate knows how to run: an unknown one fails
//! [`every_profile_fixture_is_known`], never skipped, so a fixture cannot
//! land unrun (`spec/profiles/README.md`). A `README.md` there is prose.
//!
//! `ZK2_BLESS=1 cargo test -p zenkey-model --test profiles` rewrites the
//! expected outputs from this implementation. Then read the diff: a bless
//! is a claim that every changed expectation is right.

use std::path::{Path, PathBuf};

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::Duration;

use serde_json::{Value, json};
use zenkey_model::alarms;
use zenkey_model::arbitration;
use zenkey_model::authoring::Kind;
use zenkey_model::bundle::Bundle;
use zenkey_model::config::{
    self, Call, ConfigStatus, ControlOp, ControlReply, ControlRequest, DesiredConfig, DeviceResult,
    Facts, GroupDecl, LastFacts, Owner, PendingFacts, Refusal, Schema, SetReply, SetRequest, Start,
    Step, Time,
};
use zenkey_model::desired;
use zenkey_model::freshness::{self, ClockTrust, Horizon, Last, Observation, Reply, StampAge};
use zenkey_model::grammar::KindToken;
use zenkey_model::health::{self, Judged, Level, Listing, Presence, Read, Reading};
use zenkey_model::hostid;
use zenkey_model::link;
use zenkey_model::redundancy;
use zenkey_model::slug::chunk_slug;
use zenkey_model::telemetry::{self, Datum, Declaration, MetricKind, TypeView};
use zenkey_model::template::Template;
use zenkey_model::timing::{self, Mono};

/// `config.v2`'s runners (`config/conformance/v2/`, #985 G1), in a
/// directory of their own so that no test binary is made of them alone.
#[path = "profiles/config_v2.rs"]
mod config_v2;

/// `desired.v2`'s runners (`desired/conformance/v2/`, #986's J2), beside
/// them.
#[path = "profiles/desired_v2.rs"]
mod desired_v2;

/// `health.v2`'s runners (`health/conformance/v2/`, #986's Q1), beside
/// them.
#[path = "profiles/health_v2.rs"]
mod health_v2;

/// `alarms.v2`'s runners (`alarms/conformance/v2/`, #984's S1), beside
/// them.
#[path = "profiles/alarms_v2.rs"]
mod alarms_v2;

/// `redundancy.v2`'s runners (`redundancy/conformance/v2/`, #987's N1),
/// beside them.
#[path = "profiles/redundancy_v2.rs"]
mod redundancy_v2;

/// The fixtures this crate runs, as (profile directory, file name).
const KNOWN: &[(&str, &str)] = &[
    ("hostid", "vectors.json"),
    ("hostid", "shapes.json"),
    ("freshness", "horizons.json"),
    ("freshness", "judgements.json"),
    ("health", "judgements.json"),
    ("health", "rollups.json"),
    ("health", "codes.json"),
    ("freshness", "clock-trust.json"),
    ("freshness", "apply.json"),
    ("freshness", "late.json"),
    ("health", "clock.json"),
    ("health", "v2/schema.json"),
    ("health", "v2/records.json"),
    ("health", "v2/tables.json"),
    ("health", "v2/snapshots.json"),
    ("health", "v2/judgements.json"),
    ("health", "v2/clock.json"),
    ("config", "window.json"),
    ("config", "validation.json"),
    ("config", "desired.json"),
    ("config", "redaction.json"),
    ("config", "lifecycle.json"),
    ("config", "v2/derive.json"),
    ("config", "v2/records.json"),
    ("config", "v2/validation.json"),
    ("config", "v2/window.json"),
    ("config", "v2/lifecycle.json"),
    ("config", "v2/redaction.json"),
    ("config", "contracts/rfcfg.v1.toml"),
    ("config", "contracts/rfcfg.json"),
    ("link", "exposure.json"),
    ("link", "plan.json"),
    ("link", "lints.json"),
    ("link", "v2/lints.json"),
    ("link", "v2/plan.json"),
    ("link", "v2/transport.json"),
    ("link", "v2/exposure.json"),
    ("link", "contracts/sampler.v1.toml"),
    ("link", "contracts/sampler.json"),
    ("link", "contracts/probe.v1.toml"),
    ("link", "contracts/probe.json"),
    ("alarms", "keys.json"),
    ("alarms", "documents.json"),
    ("alarms", "transitions.json"),
    ("alarms", "conclusions.json"),
    ("alarms", "v2/schema.json"),
    ("alarms", "v2/records.json"),
    ("alarms", "v2/tables.json"),
    ("alarms", "v2/keys.json"),
    ("alarms", "v2/slots.json"),
    ("alarms", "v2/words.json"),
    ("alarms", "v2/transitions.json"),
    ("alarms", "v2/confirmations.json"),
    ("alarms", "v2/acks.json"),
    ("alarms", "v2/conclusions.json"),
    ("telemetry", "schema.json"),
    ("telemetry", "declarations.json"),
    ("telemetry", "samples.json"),
    ("telemetry", "continuity.json"),
    ("telemetry", "v2/declarations.json"),
    ("telemetry", "v2/readings.json"),
    ("telemetry", "v2/continuity.json"),
    ("telemetry", "contracts/meterframe.v1.toml"),
    ("telemetry", "contracts/meterframe.json"),
    ("telemetry", "contracts/meter.json"),
    ("desired", "schema.json"),
    ("desired", "declarations.json"),
    ("desired", "bindings.json"),
    ("desired", "order.json"),
    ("desired", "reports.json"),
    ("desired", "conclusions.json"),
    ("desired", "slices.json"),
    ("desired", "v2/schema.json"),
    ("desired", "v2/reports.json"),
    ("desired", "v2/order.json"),
    ("desired", "v2/watch.json"),
    ("desired", "v2/declarations.json"),
    ("desired", "v2/slices.json"),
    ("desired", "v2/conclusions.json"),
    ("redundancy", "declarations.json"),
    ("redundancy", "elections.json"),
    ("redundancy", "heals.json"),
    ("redundancy", "descriptors.json"),
    ("redundancy", "lifecycle.json"),
    ("redundancy", "conclusions.json"),
    ("redundancy", "polls.json"),
    ("redundancy", "v2/declarations.json"),
    ("redundancy", "v2/descriptors.json"),
    ("redundancy", "v2/fences.json"),
    ("timing", "declarations.json"),
    ("timing", "deadlines.json"),
    ("timing", "lifespans.json"),
    ("timing", "periods.json"),
    ("timing", "conclusions.json"),
    ("arbitration", "declarations.json"),
    ("arbitration", "rankings.json"),
    ("arbitration", "arbitrations.json"),
    ("arbitration", "conclusions.json"),
];

fn profiles() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/profiles")
}

fn bless() -> bool {
    std::env::var_os("ZK2_BLESS").is_some()
}

fn read_json(p: &Path) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display())),
    )
    .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn write_json(p: &Path, v: &Value) {
    std::fs::write(p, serde_json::to_string_pretty(v).unwrap() + "\n").unwrap();
}

/// Checks `got` against the case's `expect`, or blesses it.
fn expect(case: &mut Value, got: Value, what: &str) {
    if bless() {
        case["expect"] = got;
    } else {
        assert_eq!(case["expect"], got, "{what}");
    }
}

fn sorted_entries(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    v.sort();
    v
}

/// Every file under `spec/profiles/<profile>/conformance/` is in [`KNOWN`]
/// (or is its `README.md`), and every entry of [`KNOWN`] exists. A later
/// major's fixtures sit one directory down, `conformance/v<N>/`, and are
/// named so in [`KNOWN`] (`v2/lints.json`, `link.v2`).
#[test]
fn every_profile_fixture_is_known() {
    let mut unknown = Vec::new();
    let mut seen = Vec::new();
    for dir in sorted_entries(&profiles()) {
        let profile = dir.file_name().unwrap().to_string_lossy().into_owned();
        // `README.md` is the index; `.history/` holds the published standard
        // contracts (core §9.7), checked by
        // `every_standard_contract_is_published_and_compatible`.
        if !dir.is_dir() || profile == ".history" {
            continue;
        }
        let conformance = dir.join("conformance");
        if !conformance.exists() {
            continue;
        }
        let mut files = Vec::new();
        for entry in sorted_entries(&conformance) {
            let name = entry.file_name().unwrap().to_string_lossy().into_owned();
            let major = name
                .strip_prefix('v')
                .is_some_and(|m| !m.is_empty() && m.bytes().all(|b| b.is_ascii_digit()));
            // A later major's fixtures, and the contracts a fixture loads
            // (link.v1 0.13's `contracts/`), one directory down.
            if entry.is_dir() && (major || name == "contracts") {
                for file in sorted_entries(&entry) {
                    let inner = file.file_name().unwrap().to_string_lossy().into_owned();
                    files.push((file, format!("{name}/{inner}")));
                }
            } else {
                files.push((entry, name));
            }
        }
        for (file, name) in files {
            if name.ends_with("README.md") && file.is_file() {
                continue;
            }
            if file.is_file() && KNOWN.contains(&(profile.as_str(), name.as_str())) {
                seen.push((profile.clone(), name));
            } else {
                unknown.push(file.display().to_string());
            }
        }
    }
    assert!(
        unknown.is_empty(),
        "profile fixtures this crate does not run (add a runner and list them in KNOWN): {unknown:#?}"
    );
    for (profile, name) in KNOWN {
        assert!(
            seen.iter().any(|(p, n)| p == profile && n == name),
            "{profile}/conformance/{name} is listed in KNOWN but missing"
        );
    }
}

/// Every profile's standard contract, `spec/profiles/<name>/<name>.v<N>.toml`
/// (`spec/profiles/README.md`), with its file named by its interface id.
fn standard_contracts() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for dir in sorted_entries(&profiles()) {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        if !dir.is_dir() || name.starts_with('.') {
            continue;
        }
        for file in sorted_entries(&dir) {
            let f = file.file_name().unwrap().to_string_lossy().into_owned();
            if file.is_file() && f.starts_with(&format!("{name}.v")) && f.ends_with(".toml") {
                out.push(file);
            }
        }
    }
    out
}

/// Every standard contract loads with no finding at all, fingerprints and
/// bundles, is named by its interface id, and is published in
/// `spec/profiles/.history` (core §9.7), compatible with every earlier
/// revision of its interface there, as `tests/examples.rs` requires of
/// `examples/zk2/`, or a review its publication accepted: `uses_changed`
/// alone, a standard contract's move to `freshness.v2` (#978's F4). Every interface published there has its contract in the
/// tree. After an intended change, publish the new revision with
/// `zk2 contract bundle <file> --history spec/profiles/.history`.
#[test]
fn every_standard_contract_is_published_and_compatible() {
    use zenkey_model::bundle::Bundle;
    use zenkey_model::canonical::Fingerprint;
    use zenkey_model::compat::{Class, Revision, check_history, same_revision};
    use zenkey_model::contract::load_path;

    let root = profiles().join(".history");
    let problems = zenkey_model::history::check_tagged(&root);
    assert!(problems.is_empty(), "{problems:#?}");
    let files = standard_contracts();
    for standard in ["health/health.v1.toml", "alarms/alarms.v1.toml"] {
        assert!(
            files.iter().any(|p| p.ends_with(standard)),
            "{standard}, a standard contract: {files:?}"
        );
    }
    let mut ifaces = Vec::new();
    for p in &files {
        let rel = p.strip_prefix(profiles()).unwrap().display().to_string();
        let l = load_path(p);
        assert!(l.report.0.is_empty(), "{rel}:\n{}", l.report);
        let c = l.contract.expect("no finding, so a contract");
        assert_eq!(
            p.file_stem().unwrap().to_string_lossy(),
            c.iface.to_string(),
            "{rel}: a standard contract's file is named by its interface id"
        );
        let b = Bundle::build(&c);
        let v = Bundle::verify_expecting(&b.to_bytes(), &Fingerprint::of(&c));
        assert!(v.is_ok(), "{rel}: {:?}", v.err());
        let dir = root.join(c.iface.to_string());
        let mut revs = Vec::new();
        for e in std::fs::read_dir(&dir)
            .unwrap_or_else(|_| panic!("{rel}: no history at {}", dir.display()))
        {
            let bytes = std::fs::read(e.unwrap().path()).unwrap();
            revs.push(Revision::of_bundle(&Bundle::verify(&bytes).unwrap()));
        }
        let new = Revision::of(&c);
        assert!(
            revs.iter().any(|r| same_revision(r, &new)),
            "{rel}: the current revision is not published; run zk2 contract bundle spec/profiles/{rel} --history spec/profiles/.history"
        );
        // A published revision's review findings were accepted when it was
        // published, as zenkey-build reads them: the one a standard contract
        // takes is `uses_changed`, its move to freshness.v2 (#978's F4).
        // Breaking is refused, always.
        let v = check_history(&revs, &new);
        let accepted = v.findings.iter().all(|f| f.rule == "uses_changed");
        assert!(
            v.class() == Class::Compatible || (v.class() == Class::Review && accepted),
            "{rel}: {:#?}",
            v.findings
        );
        ifaces.push(c.iface.to_string());
    }
    for dir in sorted_entries(&root) {
        let iface = dir.file_name().unwrap().to_string_lossy().into_owned();
        assert!(
            ifaces.contains(&iface),
            "spec/profiles/.history/{iface} has no standard contract in the tree"
        );
    }
}

// ── Who uses each profile: the index's "Used by" (#938) ──────────────────

/// The repository's root.
fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The adopter mappings, `examples/zk2/<name>/`, in the column's order.
const ADOPTERS: &[&str] = &["zensight", "zenoh-modem", "tcgui"];

/// The shipped services, after the adopters in the column: each one's
/// name, its contracts' directory and its source's, from the repository's
/// root.
const SERVICES: &[(&str, &str, &str)] = &[("zenwatch", "zenwatch/contracts", "zenwatch/src")];

/// What in a shipped service's source makes it follow a profile that no
/// contract of its own lists: an address whose system `hostid.v1` mints,
/// and the runtime's entry points (`zenkey`'s `ServiceBuilder` and
/// `Consumer::arbitrate`).
const ENTRY_POINTS: &[(&str, &str)] = &[
    ("Address::HostId", "hostid.v1"),
    (".health()", "health.v2"),
    (".health_with(", "health.v2"),
    (".health_v2(", "health.v2"),
    (".health_v2_with(", "health.v2"),
    (".health_v1(", "health.v1"),
    (".health_v1_with(", "health.v1"),
    (".config_v1(", "config.v1"),
    (".alarms(", "alarms.v2"),
    (".alarms_with(", "alarms.v2"),
    (".alarms_v2(", "alarms.v2"),
    (".alarms_v2_with(", "alarms.v2"),
    (".alarms_v1(", "alarms.v1"),
    (".alarms_v1_with(", "alarms.v1"),
    (".desired_author(", "desired.v1"),
    (".desired_target(", "desired.v1"),
    (".desired_config(", "desired.v1"),
    (".redundancy(", "redundancy.v1"),
    (".arbitrate(", "arbitration.v1"),
];

/// The index's second table (`spec/profiles/README.md`).
const EXPERIMENTAL: &str = "### Experimental: no adopter yet";

/// Every profile with a text, `spec/profiles/<name>/v<N>.md`, as
/// `<name>.v<N>`, with that text.
fn profile_texts() -> BTreeMap<String, PathBuf> {
    let mut out = BTreeMap::new();
    for dir in sorted_entries(&profiles()) {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        if !dir.is_dir() || name.starts_with('.') {
            continue;
        }
        for file in sorted_entries(&dir) {
            let f = file.file_name().unwrap().to_string_lossy().into_owned();
            if let Some(major) = f.strip_prefix('v').and_then(|m| m.strip_suffix(".md"))
                && !major.is_empty()
                && major.bytes().all(|b| b.is_ascii_digit())
            {
                out.insert(format!("{name}.v{major}"), file);
            }
        }
    }
    out
}

/// The `uses` of every contract in `dir` or a directory below it (a
/// `*.toml` that is not a deployment file, as `tests/examples.rs` reads
/// them; zenoh-modem's `config/sx1262_config.v1.toml`, #985 G4), and how
/// many contracts there were. A directory whose name starts with `.`, a
/// history, is not read.
fn uses_in(dir: &Path) -> (BTreeSet<String>, usize) {
    let mut uses = BTreeSet::new();
    let mut contracts = 0;
    for p in sorted_entries(dir) {
        let n = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() && !n.starts_with('.') {
            let (more, k) = uses_in(&p);
            uses.extend(more);
            contracts += k;
            continue;
        }
        if !p.is_file()
            || !n.ends_with(".toml")
            || n.ends_with(".bindings.toml")
            || n.ends_with(".enrollment.toml")
            || n.ends_with(".face.toml")
        {
            continue;
        }
        let l = zenkey_model::contract::load_path(&p);
        let c = l
            .contract
            .unwrap_or_else(|| panic!("{}: not a contract:\n{}", p.display(), l.report));
        uses.extend(c.uses.iter().map(|u| u.to_string()));
        contracts += 1;
    }
    (uses, contracts)
}

/// The profile ids `text` names, each one standing alone: `zs.desired.v1`
/// and `modem_desired.v1` name no `desired.v1`, and `health.v1.toml`
/// names `health.v1`.
fn named_in<'a>(text: &str, ids: impl IntoIterator<Item = &'a String>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for id in ids {
        for (at, _) in text.match_indices(id.as_str()) {
            let before = text[..at].chars().next_back();
            let after = text[at + id.len()..].chars().next();
            let joined_before =
                before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '-'));
            let joined_after = after.is_some_and(|c| c.is_alphanumeric() || c == '_');
            if !joined_before && !joined_after {
                out.insert(id.clone());
                break;
            }
        }
    }
    out
}

/// The table rows of a mapping README's `## Shape` section: how its
/// systems are minted and which interfaces its services implement.
fn shape_table(readme: &Path) -> String {
    let text =
        std::fs::read_to_string(readme).unwrap_or_else(|e| panic!("{}: {e}", readme.display()));
    let mut inside = false;
    let mut rows = String::new();
    for line in text.lines() {
        if line.starts_with("## ") {
            inside = line.starts_with("## Shape");
        } else if inside && line.starts_with('|') {
            rows.push_str(line);
            rows.push('\n');
        }
    }
    rows
}

/// `used`, with the `uses` of the standard contract of each profile in it
/// (`health.v1`'s brings `freshness.v1`), to a fixed point: an instance
/// implementing a standard contract lists its `uses` (core §3.3).
fn with_standard_uses(mut used: BTreeSet<String>) -> BTreeSet<String> {
    loop {
        let mut more = BTreeSet::new();
        for id in &used {
            let (name, major) = id.rsplit_once(".v").expect("<name>.v<N>");
            let contract = profiles().join(name).join(format!("{name}.v{major}.toml"));
            if contract.is_file() {
                let l = zenkey_model::contract::load_path(&contract);
                let c = l.contract.expect("a standard contract loads");
                more.extend(c.uses.iter().map(|u| u.to_string()));
            }
        }
        if more.is_subset(&used) {
            return used;
        }
        used.extend(more);
    }
}

/// Every `.rs` file under `dir`.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for p in sorted_entries(dir) {
        if p.is_dir() {
            out.extend(rust_files(&p));
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
    out
}

/// The profiles a service's source follows through [`ENTRY_POINTS`]: each
/// `.rs` file under `dir` read down to its test module (a `#[cfg(test)]`
/// whose next line opens a `mod`, so a `#[cfg(test)]` helper before it
/// cuts nothing), a line starting `//` skipped and string literals blanked.
/// How many files there were.
///
/// **Its limit, by design** (review-bot on PR #945): a marker is a method
/// name, so a method of that name on another type would count. The markers
/// are the runtime's entry points, and a service has no reason to call an
/// unrelated `.health()`; the check is a guard against a column going
/// stale, not a proof of use.
fn entry_points_in(dir: &Path) -> (BTreeSet<String>, usize) {
    let mut out = BTreeSet::new();
    let files = rust_files(dir);
    for p in &files {
        let text = std::fs::read_to_string(p).unwrap();
        for line in code_before_tests(&text)
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
        {
            let line = without_strings(line);
            for (marker, profile) in ENTRY_POINTS {
                if line.contains(marker) {
                    out.insert((*profile).to_string());
                }
            }
        }
    }
    (out, files.len())
}

/// `text` up to its test module: the first `#[cfg(test)]` line whose next
/// non-empty line opens a `mod`.
fn code_before_tests(text: &str) -> &str {
    let mut at = 0;
    let mut lines = text.split_inclusive('\n').peekable();
    while let Some(line) = lines.next() {
        if line.trim() == "#[cfg(test)]"
            && lines
                .clone()
                .find(|l| !l.trim().is_empty())
                .is_some_and(|l| {
                    l.trim_start().starts_with("mod ") || l.trim_start().starts_with("pub mod ")
                })
        {
            return &text[..at];
        }
        at += line.len();
    }
    text
}

/// `line` with each string literal's contents blanked, so a marker quoted
/// in a message counts for nothing.
fn without_strings(line: &str) -> String {
    let (mut out, mut quoted, mut escaped) = (String::new(), false, false);
    for c in line.chars() {
        match (quoted, escaped, c) {
            (true, true, _) => escaped = false,
            (true, false, '\\') => escaped = true,
            (_, _, '"') => {
                quoted = !quoted;
                out.push(c);
            }
            (true, false, _) => {}
            (false, _, _) => out.push(c),
        }
    }
    out
}

/// A table row's cells, trimmed; a `\|` stays in its cell.
fn cells(row: &str) -> Vec<String> {
    let row = row.trim();
    let row = row.strip_prefix('|').unwrap_or(row);
    let row = row.strip_suffix('|').unwrap_or(row);
    let mut out = vec![String::new()];
    let mut escaped = false;
    for c in row.chars() {
        if c == '|' && !escaped {
            out.push(String::new());
        } else {
            out.last_mut().unwrap().push(c);
        }
        escaped = c == '\\';
    }
    out.iter().map(|c| c.trim().to_string()).collect()
}

/// One row of the profiles index: its profile, whether it sits in the
/// experimental table, and its cells by column.
struct IndexRow {
    id: String,
    experimental: bool,
    cells: BTreeMap<String, String>,
}

/// The rows of every table under the index's `## Index`.
fn index_rows() -> Vec<IndexRow> {
    let path = profiles().join("README.md");
    let text = std::fs::read_to_string(&path).unwrap();
    let (mut inside, mut experimental) = (false, false);
    let mut header: Option<Vec<String>> = None;
    let mut out = Vec::new();
    for line in text.lines() {
        if line.starts_with("## ") {
            (inside, experimental) = (line == "## Index", false);
            continue;
        }
        if !inside {
            continue;
        }
        if line.starts_with("### ") {
            experimental = line == EXPERIMENTAL;
        }
        if !line.starts_with('|') {
            header = None;
            continue;
        }
        let row = cells(line);
        let Some(names) = &header else {
            header = Some(row);
            continue;
        };
        if row
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|c| matches!(c, '-' | ':')))
        {
            continue;
        }
        let id = row[0].split('`').nth(1).unwrap_or(&row[0]).to_string();
        let cells = names.iter().cloned().zip(row).collect();
        out.push(IndexRow {
            id,
            experimental,
            cells,
        });
    }
    out
}

/// A field of a profile text's header table (`| **Status** | draft |`).
fn header_field(text: &Path, field: &str) -> String {
    let s = std::fs::read_to_string(text).unwrap();
    let prefix = format!("| **{field}** |");
    let line = s
        .lines()
        .take_while(|l| !l.starts_with("## "))
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("{}: no {field} in its header", text.display()));
    cells(line)[1].clone()
}

/// The **Used by** of one profile: its adopters, then its services after a
/// semicolon, or `none`.
fn used_by(adopters: &[&str], services: &[&str]) -> String {
    match (adopters.is_empty(), services.is_empty()) {
        (true, true) => "none".to_string(),
        (false, true) => adopters.join(", "),
        (true, false) => format!("none; {}", services.join(", ")),
        (false, false) => format!("{}; {}", adopters.join(", "), services.join(", ")),
    }
}

/// The profiles index's **Used by** column, computed from the repository,
/// and the status that follows from it (`spec/profiles/README.md`, "The
/// process"; #938).
///
/// An adopter mapping, `examples/zk2/<name>/` for each of [`ADOPTERS`],
/// uses a profile when:
/// - a contract in the directory lists it in `uses` (every `*.toml` there
///   but the deployment files, read by `contract::load_path`);
/// - its `README.md`'s `## Shape` table names it: the table says how the
///   mapping's systems are minted (`hostid.v1`) and which interfaces its
///   services implement (`health.v1`, `alarms.v1`, `config.v1`);
/// - the standard contract of a profile it uses lists it in `uses`
///   (`spec/profiles/<name>/<name>.v<N>.toml`; `health.v1` brings
///   `freshness.v1`), as a descriptor lists it (core §3.3).
///
/// A shipped service, each of [`SERVICES`], uses a profile when a contract
/// in its contracts' directory lists it in `uses`, when its source
/// (`zenwatch/src`, every `.rs` file down to its `#[cfg(test)]`, `//` lines
/// skipped) holds one of [`ENTRY_POINTS`], and through the standard
/// contracts as above. A profile id is named only standing alone, never
/// inside a longer name (`zs.desired.v1`), and an id with no text under
/// `spec/profiles/` (`media.v1`) is no row's.
///
/// The walkthrough is the design's, not an adopter's, and the tools read
/// every profile, so neither is read. Then each profile with a text has
/// one row in the index, and that row:
/// - reads the computed **Used by**;
/// - sits in the table "Experimental: no adopter yet", its status
///   `experimental`, exactly when that reads `none`;
/// - states the text version, status and core version of its text's
///   header.
#[test]
fn the_index_says_who_uses_each_profile() {
    let texts = profile_texts();
    let mut problems = Vec::new();

    let mut adopters_of: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for adopter in ADOPTERS {
        let dir = repo().join("examples/zk2").join(adopter);
        let (mut used, contracts) = uses_in(&dir);
        if contracts == 0 {
            problems.push(format!("examples/zk2/{adopter}/ holds no contract"));
        }
        let shape = shape_table(&dir.join("README.md"));
        if shape.is_empty() {
            problems.push(format!(
                "examples/zk2/{adopter}/README.md has no table under a `## Shape` heading"
            ));
        }
        used.extend(named_in(&shape, texts.keys()));
        for id in with_standard_uses(used) {
            adopters_of.entry(id).or_default().push(*adopter);
        }
    }
    let mut services_of: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (service, contracts_dir, src) in SERVICES {
        let (mut used, contracts) = uses_in(&repo().join(contracts_dir));
        if contracts == 0 {
            problems.push(format!("{contracts_dir}/ holds no contract"));
        }
        let (declared, files) = entry_points_in(&repo().join(src));
        if files == 0 {
            problems.push(format!("{src}/ holds no Rust source"));
        }
        used.extend(declared);
        for id in with_standard_uses(used) {
            services_of.entry(id).or_default().push(*service);
        }
    }

    let rows = index_rows();
    for id in texts.keys() {
        let n = rows.iter().filter(|r| &r.id == id).count();
        if n != 1 {
            problems.push(format!(
                "spec/profiles/README.md lists `{id}` in {n} rows; it has one"
            ));
        }
    }
    for row in &rows {
        let id = row.id.as_str();
        let Some(text) = texts.get(id) else {
            problems.push(format!(
                "spec/profiles/README.md's index lists `{id}`, which has no text"
            ));
            continue;
        };
        let cell = |column: &str| row.cells.get(column).map(String::as_str).unwrap_or("");
        let should = used_by(
            adopters_of.get(id).map(Vec::as_slice).unwrap_or_default(),
            services_of.get(id).map(Vec::as_slice).unwrap_or_default(),
        );
        if cell("Used by") != should {
            problems.push(format!(
                "spec/profiles/README.md: `{id}`'s Used by reads {:?}; it should read {should:?}",
                cell("Used by")
            ));
        }
        let unused = should == "none";
        if unused && !row.experimental {
            problems.push(format!(
                "`{id}` has no user, so its row belongs in the table {:?}, its status `experimental`",
                EXPERIMENTAL.trim_start_matches("### ")
            ));
        }
        if !unused && row.experimental {
            problems.push(format!(
                "`{id}` is used by {should}, so it leaves experimental: its row belongs in the first table"
            ));
        }
        let status = cell("Status");
        if row.experimental != (status == "experimental") {
            problems.push(format!(
                "spec/profiles/README.md: `{id}`'s status reads {status:?} in the {} table",
                if row.experimental {
                    "experimental"
                } else {
                    "first"
                }
            ));
        }
        let rel = text.strip_prefix(profiles()).unwrap().display().to_string();
        // A header cell's version: its first `N.M` token, whatever follows
        // it (`0.5 ([CHANGELOG.md](…))`, `core 0.56 (…)`), else the cell
        // whole, which then fails the comparison by name (review-bot on PR
        // #945).
        let first_token = |s: &str| {
            s.split_whitespace()
                .find(|w| {
                    w.split_once('.').is_some_and(|(a, b)| {
                        !a.is_empty()
                            && !b.is_empty()
                            && a.bytes().all(|c| c.is_ascii_digit())
                            && b.bytes().all(|c| c.is_ascii_digit())
                    })
                })
                .unwrap_or(s)
                .to_string()
        };
        let header = [
            ("Text", first_token(&header_field(text, "Text version"))),
            ("Status", header_field(text, "Status")),
            (
                "Core",
                first_token(
                    header_field(text, "Written against")
                        .trim_start_matches("core")
                        .trim_start(),
                ),
            ),
        ];
        for (column, said) in header {
            if cell(column) != said {
                problems.push(format!(
                    "spec/profiles/README.md: `{id}`'s {column} reads {:?}; {rel}'s header says {said:?}",
                    cell(column)
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// `hostid/conformance/vectors.json`: a machine id and a salt → the minted
/// system, or `null` when the input is refused (hostid.v1 §2.1).
#[test]
fn hostid_vectors() {
    let path = profiles().join("hostid/conformance/vectors.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let input = case["input"].as_str().expect("input").to_owned();
        let salt = case["salt"].as_str().expect("salt").to_owned();
        let got = hostid::derive(&input, &salt);
        if let Some(s) = &got {
            assert!(hostid::is_minted_shape(s), "{input:?}: {s} is in the shape");
            assert_eq!(chunk_slug(s), *s, "{input:?}: {s} is its own slug");
        }
        if salt == hostid::SALT {
            assert_eq!(
                hostid::system(&input).as_ref().map(|n| n.as_str()),
                got.as_deref(),
                "{input:?}: system() derives with the one salt"
            );
        }
        expect(case, json!(got), &format!("{input:?} with {salt:?}"));
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `hostid/conformance/shapes.json`: a string → whether it is in the minted
/// shape (hostid.v1 §2.11).
#[test]
fn hostid_shapes() {
    let path = profiles().join("hostid/conformance/shapes.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let value = case["value"].as_str().expect("value").to_owned();
        expect(
            case,
            json!(hostid::is_minted_shape(&value)),
            &format!("{value:?}"),
        );
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// A case's kind and merged annotations, as `freshness/conformance/` writes
/// them.
fn resource(case: &Value) -> (Kind, BTreeMap<String, Value>) {
    let kind = match case["kind"].as_str().expect("kind") {
        "stream" => Kind::Stream,
        "state" => Kind::State,
        "event" => Kind::Event,
        "operation" => Kind::Operation,
        other => panic!("kind {other:?}"),
    };
    let annotations = case["annotations"]
        .as_object()
        .expect("annotations")
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    (kind, annotations)
}

fn secs(v: &Value) -> Duration {
    Duration::from_secs_f64(v.as_f64().expect("seconds"))
}

/// `freshness/conformance/horizons.json`: a resource's kind and annotations
/// → its horizon (freshness.v1 §2.1–§2.3), with the owner's bound between
/// two puts (§2.4).
#[test]
fn freshness_horizons() {
    let path = profiles().join("freshness/conformance/horizons.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let (kind, annotations) = resource(case);
        let h = freshness::horizon(kind, &annotations);
        let got = match &h {
            Horizon::Undeclared => json!({"horizon": "none"}),
            Horizon::Ignored => json!({"horizon": "ignored"}),
            Horizon::Invalid(_) => json!({"horizon": "invalid"}),
            Horizon::Never => json!({"horizon": "never"}),
            Horizon::Within(t) => json!({
                "horizon": "within",
                "ttl_s": t.as_secs(),
                "refresh_ms": u64::try_from(h.refresh_bound().expect("a bound").as_millis())
                    .expect("fits"),
            }),
        };
        let what = format!("{} {}", kind.as_str(), case["annotations"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// An observation's `clock`, as `judgements.json` writes it.
fn clock_trust(o: &Value) -> ClockTrust {
    match o.get("clock") {
        Some(c) if c["trusted"] == json!(true) => ClockTrust::Trusted {
            delta: secs(&c["delta_s"]),
        },
        _ => ClockTrust::Untrusted,
    }
}

/// One observation, as `judgements.json` writes it.
fn observation(o: &Value) -> Observation {
    match o["via"].as_str().expect("via") {
        "archive" => Observation::Archived,
        // freshness.v2 0.7 §2.6: a snapshot's entry, judged as a reply.
        "snapshot" => {
            let entry = match &o["entry"] {
                Value::Null => freshness::Entry::Omitted,
                e => match e["kind"].as_str().expect("entry.kind") {
                    "tombstone" => freshness::Entry::Tombstone,
                    "live" => freshness::Entry::Live {
                        stamp_age: match e["confirmation"].as_str().expect("confirmation") {
                            "none" => None,
                            "time" | "conf" => e["age_s"].as_f64().map(StampAge::from_secs_f64),
                            other => panic!("confirmation {other:?}"),
                        },
                    },
                    other => panic!("entry.kind {other:?}"),
                },
            };
            Observation::of_entry(
                o["complete"].as_bool().expect("complete"),
                entry,
                clock_trust(o),
            )
        }
        "subscription" => Observation::Subscribed {
            last: match &o["last"] {
                Value::Null => None,
                // freshness.v1 0.7 §2.5: a value only late deliveries showed
                // has no age.
                l if l["kind"] == json!("late") => Some(Last::Late),
                // freshness.v1 0.9 §2.5: nor has a member nothing is held
                // of, by a subscriber that forgot a delete.
                l if l["kind"] == json!("forgotten") => Some(Last::Forgotten),
                l => {
                    let age = secs(&l["age_s"]);
                    match l["kind"].as_str().expect("last.kind") {
                        "put" => Some(Last::Put(age)),
                        "delete" => Some(Last::Delete(age)),
                        // freshness.v1 0.8 §2.5: a value a put with no
                        // time showed, waiting for its heartbeat.
                        "unconfirmed" => Some(Last::Unconfirmed(age)),
                        other => panic!("last.kind {other:?}"),
                    }
                }
            },
            listened: secs(&o["listened_s"]),
            complete: o["complete"].as_bool().expect("complete"),
        },
        "get" => {
            let clock = clock_trust(o);
            let reply = match &o["reply"] {
                Value::Null => None,
                r => Some(match r["kind"].as_str().expect("reply.kind") {
                    "delete" => Reply::Delete,
                    "put" => Reply::Put {
                        stamp_age: r["stamp_age_s"].as_f64().map(StampAge::from_secs_f64),
                    },
                    other => panic!("reply.kind {other:?}"),
                }),
            };
            Observation::Got { reply, clock }
        }
        other => panic!("via {other:?}"),
    }
}

/// `freshness/conformance/judgements.json`: a horizon and the observations
/// of one member → the combined verdict and its reason class
/// (freshness.v1 §2.3, §2.5–§2.8), a snapshot's entry as `freshness.v2`
/// §2.6 reads it (text 0.7).
#[test]
fn freshness_judgements() {
    let path = profiles().join("freshness/conformance/judgements.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let (kind, annotations) = resource(case);
        let h = freshness::horizon(kind, &annotations);
        let observations: Vec<Observation> = case["observations"]
            .as_array()
            .expect("observations")
            .iter()
            .map(observation)
            .collect();
        let j = freshness::judge_all(&h, &observations);
        let what = format!("{}: {}", case["note"], case["observations"]);
        expect(
            case,
            json!({"verdict": j.verdict.as_str(), "reason": j.reason.as_str()}),
            &what,
        );
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// A level as `health/conformance/` writes it: a token, or an integer the
/// enum does not list.
fn level_read(v: &Value) -> Read {
    match v {
        Value::String(s) => match s.as_str() {
            "ok" => Read::Level(Level::Ok),
            "degraded" => Read::Level(Level::Degraded),
            "failed" => Read::Level(Level::Failed),
            "unspecified" => Read::Unspecified,
            "undecodable" => Read::Undecodable,
            other => panic!("level {other:?}"),
        },
        Value::Number(n) => {
            let n = i32::try_from(n.as_i64().expect("an integer level")).expect("an i32");
            let r = Read::from_wire(n);
            assert!(
                matches!(r, Read::Unlisted(_)),
                "{n}: an integer level is one the enum does not list"
            );
            r
        }
        other => panic!("level {other}"),
    }
}

fn level_token(l: Option<Level>) -> Value {
    l.map_or(Value::Null, |l| json!(l.as_str()))
}

/// A case's presence, descriptor and face, as `health/conformance/` writes
/// them.
fn health_presence(case: &Value) -> Presence {
    match case["presence"].as_str().expect("presence") {
        "present" => Presence::Present(match &case["descriptor"] {
            Value::Null => Listing::Unread,
            d if d["lists"] == json!(false) => Listing::NotListed,
            d => Listing::Listed {
                token: d["token"].as_bool().expect("descriptor.token"),
            },
        }),
        "absent" => Presence::Absent,
        "incomplete" => Presence::Incomplete,
        "across_face" => Presence::AcrossFace {
            status_crosses: case["face"]["status_crosses"]
                .as_bool()
                .expect("face.status_crosses"),
        },
        other => panic!("presence {other:?}"),
    }
}

/// `health/conformance/clock.json`: what one subscriber heard of one service
/// in its window → the answer to "is this service's clock ahead?"
/// (health.v1 §5, §2.5).
#[test]
fn health_clock() {
    let path = profiles().join("health/conformance/clock.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let presence = health_presence(case);
        let heard: Vec<health::Heard> = case["heard"]
            .as_array()
            .expect("heard")
            .iter()
            .map(|h| match h.as_str().expect("a delivery") {
                "heartbeat" => health::Heard::Heartbeat,
                "heartbeat_held" => health::Heard::HeartbeatHeld,
                "status_put" => health::Heard::StatusPut,
                "status_deleted" => health::Heard::StatusDeleted,
                "clock_ahead" => health::Heard::ClockAhead,
                "fault" => health::Heard::Fault,
                other => panic!("heard {other:?}"),
            })
            .collect();
        let c = health::clock_ahead(presence, &heard);
        let what = format!("{}", case["note"]);
        expect(
            case,
            json!({"answer": c.answer.as_str(), "reason": c.reason.as_str()}),
            &what,
        );
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `health/conformance/judgements.json`: one reading of one service → the
/// answer to "is this service healthy?" (health.v1 §2.11).
#[test]
fn health_judgements() {
    let path = profiles().join("health/conformance/judgements.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let presence = health_presence(case);
        let observations: Vec<Observation> = case["status"]["observations"]
            .as_array()
            .expect("status.observations")
            .iter()
            .map(observation)
            .collect();
        let level = match &case["status"]["level"] {
            Value::Null => None,
            v => Some(level_read(v)),
        };
        let checks: Option<Vec<Read>> = match &case["checks"] {
            Value::Null => None,
            v => Some(
                v.as_array()
                    .expect("checks")
                    .iter()
                    .map(|c| level_read(&c["level"]))
                    .collect(),
            ),
        };
        let j = health::judge(&Reading {
            presence,
            status: &observations,
            level,
            checks: checks.as_deref(),
        });
        let what = format!("{}", case["note"]);
        expect(
            case,
            json!({
                "verdict": j.verdict.as_str(),
                "reason": j.reason.as_str(),
                "level": level_token(j.level),
            }),
            &what,
        );
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `health/conformance/rollups.json`: several judged readings → a tool's
/// roll-up (health.v1 §2.2, §5).
#[test]
fn health_rollups() {
    let path = profiles().join("health/conformance/rollups.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let judged: Vec<Judged> = case["judged"]
            .as_array()
            .expect("judged")
            .iter()
            .map(|j| {
                let verdict = match j["verdict"].as_str().expect("verdict") {
                    "healthy" => health::Verdict::Healthy,
                    "unhealthy" => health::Verdict::Unhealthy,
                    "stale" => health::Verdict::Stale,
                    "unobservable" => health::Verdict::Unobservable,
                    "not_asked" => health::Verdict::NotAsked,
                    other => panic!("verdict {other:?}"),
                };
                let level = match &j["level"] {
                    Value::Null => None,
                    v => level_read(v).level(),
                };
                // The reason plays no part in a roll-up.
                Judged {
                    verdict,
                    reason: health::Reason::Ok,
                    level,
                }
            })
            .collect();
        let r = health::rollup(judged);
        let what = format!("{}", case["note"]);
        expect(
            case,
            json!({
                "worst": level_token(r.worst),
                "counts": {
                    "healthy": r.healthy,
                    "unhealthy": r.unhealthy,
                    "stale": r.stale,
                    "unobservable": r.unobservable,
                    "not_asked": r.not_asked,
                },
            }),
            &what,
        );
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `health/conformance/codes.json`: a fault's code → profile, application
/// or malformed (health.v1 §2.10).
#[test]
fn health_codes() {
    let path = profiles().join("health/conformance/codes.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let code = case["code"].as_str().expect("code").to_owned();
        expect(
            case,
            json!(health::code(&code).as_str()),
            &format!("{code:?}"),
        );
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// A reader's clock as `freshness/conformance/late.json` and `apply.json`
/// write it: milliseconds since the Unix epoch, or `unknown` or `ahead`.
fn reader_clock(v: &Value) -> zenkey_model::deadline::Clock {
    use zenkey_model::deadline::Clock;
    match v {
        Value::Number(n) => Clock::At(i128::from(n.as_i64().expect("a clock in ms"))),
        Value::String(s) if s == "unknown" => Clock::Unknown,
        Value::String(s) if s == "ahead" => Clock::Ahead,
        other => panic!("clock {other}"),
    }
}

/// `freshness/conformance/late.json` (`freshness.v1` 0.7 §2.5, "A late
/// delivery"; `freshness.v2` 0.15 §2.5, "A late heartbeat"): whether the
/// deployment gave its word, the resource, the delivery's own time, the
/// reader's clock and the delta → what the time says of the delivery, and
/// whether it confirms. Written by an independent reading of the text,
/// checked by a second, never blessed.
#[test]
fn freshness_late() {
    let doc = read_json(&profiles().join("freshness/conformance/late.json"));
    let cases = doc["cases"].as_array().expect("cases");
    let mut seen = std::collections::BTreeSet::new();
    for case in cases {
        let (kind, annotations) = resource(case);
        let h = freshness::horizon(kind, &annotations);
        let got = freshness::evidence(
            case["word"].as_bool().expect("word"),
            &h,
            case["time_ms"].as_i64().map(i128::from),
            reader_clock(&case["clock"]),
            case["tolerance_ms"].as_u64().expect("tolerance_ms"),
        );
        assert_eq!(
            case["expect"],
            json!({
                "evidence": got.as_str(),
                "confirms": got.confirms(),
                "confirms_followed": got.confirms_vouched(),
            }),
            "{}",
            case["note"]
        );
        seen.insert(got.as_str());
    }
    assert_eq!(cases.len(), 26, "late.json's cases");
    assert_eq!(
        seen.into_iter().collect::<Vec<_>>(),
        [
            "clock_untrusted",
            "in_time",
            "late",
            "no_horizon",
            "no_time",
            "no_word"
        ],
        "every reading has a case"
    );
}

/// `freshness/conformance/clock-trust.json`: a reading's offsets of one
/// stamping clock and a delta → whether the reader trusts its clock
/// (freshness.v1 §2.6, ground 2, 0.2).
#[test]
fn freshness_clock_trust() {
    let path = profiles().join("freshness/conformance/clock-trust.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let offsets: Vec<StampAge> = case["offsets_s"]
            .as_array()
            .expect("offsets_s")
            .iter()
            .map(|o| StampAge::from_secs_f64(o.as_f64().expect("seconds")))
            .collect();
        let delta = std::time::Duration::from_secs_f64(case["delta_s"].as_f64().expect("delta_s"));
        let trusted = matches!(
            ClockTrust::from_offsets(offsets, delta),
            ClockTrust::Trusted { .. }
        );
        let what = format!("{}: {}", case["note"], case["offsets_s"]);
        expect(case, json!({ "trusted": trusted }), &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

// --- config.v1 (#768, CA) -------------------------------------------------------

/// `config.v1`'s standard contract as a bundle: every wire document the
/// model produces below is checked against its own type (core §7.3).
fn config_bundle() -> Bundle {
    let l = zenkey_model::contract::load_path(&profiles().join("config/config.v1.toml"));
    Bundle::build(&l.contract.unwrap_or_else(|| panic!("{}", l.report)))
}

/// Checks `value` against the contract's type of a resource's member.
fn conforms(b: &Bundle, token: &str, template: &str, member: &str, value: &Value, what: &str) {
    let ty = zenkey_model::decode::type_of(b, token, template, member)
        .unwrap_or_else(|| panic!("{token}/{template}: no {member} type"));
    if let Err(v) = zenkey_model::validate::validate(b, ty, value) {
        panic!("{what}: {token}/{template} {member} does not satisfy its type: {v:?}\n{value:#}");
    }
}

fn config_schema(doc: &Value, name: &Value) -> Schema {
    serde_json::from_value(doc["schemas"][name.as_str().expect("schema name")].clone())
        .expect("a schema")
}

/// A case's `encoding`, the query's: under any other than `zenoh/bytes` it
/// carries no request form (core §5.1, "The request"), so the runtime
/// refuses it `invalid_request` before the handler reads a byte. Only an
/// operation not exposed, `unavailable`, comes before it (§5.1, "The order
/// of refusals"). A case with no `encoding` is under `zenoh/bytes`.
fn under_encoding(case: &Value, r: Result<(), Refusal>) -> Result<(), Refusal> {
    let foreign = case["encoding"]
        .as_str()
        .is_some_and(|e| e != "zenoh/bytes");
    match r {
        Err(r) if r.code == config::Code::Unavailable => Err(r),
        _ if foreign => Err(Refusal {
            code: config::Code::InvalidRequest,
            app: None,
            field: None,
            message: "a query under another Encoding carries no request form".into(),
        }),
        r => r,
    }
}

fn refusal_json(r: &Refusal) -> Value {
    let mut o =
        json!({"code": r.code.as_str(), "field": r.field.as_ref().map(config::Field::as_str)});
    if let Some(c) = r.cause() {
        o["cause"] = json!(c);
    }
    if let Some(a) = &r.app {
        o["app"] = json!(a.code.as_str());
    }
    json!({ "refused": o })
}

/// `config/conformance/window.json`: `confirm_s`, the floor and the instant
/// received → the window and the deadline (config.v1 §2.8).
#[test]
fn config_window() {
    let path = profiles().join("config/conformance/window.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let confirm = case["confirm_s"].as_u64().expect("confirm_s");
        let floor = case["floor_s"].as_u64().expect("floor_s");
        let received = Time::parse(case["received"].as_str().expect("received"))
            .unwrap_or_else(|| panic!("{}: received is RFC 3339", case["note"]));
        let w = config::window(confirm, floor);
        let d = config::deadline(received, w);
        assert_eq!(
            Time::parse(&d.rfc3339()),
            Some(d),
            "the owner's spelling reads back"
        );
        let what = format!("{}", case["note"]);
        expect(case, json!({"window_s": w, "deadline": d.rfc3339()}), &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `config/conformance/validation.json`: one request against a schema and
/// the owner's state → accepted or the refusal (config.v1 §2.5, §2.10,
/// §2.13).
#[test]
fn config_validation() {
    let path = profiles().join("config/conformance/validation.json");
    let mut doc = read_json(&path);
    let schemas = doc.clone();
    for case in doc["cases"].as_array_mut().expect("cases") {
        let schema = config_schema(&schemas, &case["schema"]);
        let st = &case["state"];
        let pending_token = st["pending"]["token"].as_str().map(str::to_owned);
        let last_token = st["last_change"]["token"].as_str().map(str::to_owned);
        let got = {
            let facts = Facts {
                revision: st["revision"].as_u64().expect("revision"),
                pending: pending_token.as_deref().map(|token| PendingFacts {
                    token,
                    applied: st["pending"]["applied"].as_bool().expect("applied"),
                    deadline_passed: st["pending"]["deadline_passed"]
                        .as_bool()
                        .expect("deadline_passed"),
                }),
                last_change: last_token.as_deref().map(|token| LastFacts {
                    token,
                    set_sensitive: st["last_change"]["set_sensitive"]
                        .as_bool()
                        .expect("set_sensitive"),
                }),
                persist: st["persist"].as_bool().expect("persist"),
                in_flight: st["in_flight"].as_bool().expect("in_flight"),
            };
            let op = case["op"].as_str().expect("op");
            // The body as it arrived: its own type is checked first, as
            // the decode does (text 0.3, F-115).
            let r = if op == "set" {
                let group = case["group"].as_str().expect("group");
                config::validate_set_json(&schema, &facts, group, &case["request"]).map(|_| ())
            } else {
                let op = match op {
                    "confirm" => ControlOp::Confirm,
                    "cancel" => ControlOp::Cancel,
                    "extend" => ControlOp::Extend,
                    "persist" => ControlOp::Persist,
                    other => panic!("op {other:?}"),
                };
                config::validate_control_json(op, &facts, &case["request"])
            };
            match under_encoding(case, r) {
                Ok(()) => json!({"accepted": true}),
                Err(r) => refusal_json(&r),
            }
        };
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `config/conformance/desired.json`: a desired document against a schema →
/// accepted, or refused whole with the first problem (config.v1 §2.18).
#[test]
fn config_desired() {
    let path = profiles().join("config/conformance/desired.json");
    let mut doc = read_json(&path);
    let schemas = doc.clone();
    for case in doc["cases"].as_array_mut().expect("cases") {
        let schema = config_schema(&schemas, &case["schema"]);
        let d: DesiredConfig =
            serde_json::from_value(case["document"].clone()).expect("a DesiredConfig");
        let got = match config::check_desired(&schema, &d) {
            Ok(()) => json!({"accepted": true}),
            Err(r) => json!({ "refused": r }),
        };
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

type Layer<T> = BTreeMap<String, BTreeMap<String, T>>;

/// Runs a step to its answer: performs each act with the next device
/// result, leaving it in flight on `hold`.
fn drive(owner: &mut Owner, now: Time, mut step: Step, queue: &mut VecDeque<Value>, out: &mut Ran) {
    loop {
        match step {
            Step::Done(d) => {
                if d.reply.is_some() {
                    out.reply = d.reply;
                }
                out.events.extend(d.events);
                return;
            }
            Step::Act(a) => {
                out.acts.push(match a {
                    config::Act::Apply { .. } => "apply",
                    config::Act::Undo { .. } => "undo",
                });
                let r = queue.pop_front().unwrap_or(json!("ok"));
                if r == json!("hold") {
                    return;
                }
                step = owner.finish(now, device_result(&r));
            }
        }
    }
}

/// What one step produced.
#[derive(Default)]
struct Ran {
    acts: Vec<&'static str>,
    events: Vec<config::ConfigChangeEvent>,
    reply: Option<Result<config::Reply, Refusal>>,
}

fn device_result(r: &Value) -> DeviceResult {
    if r == &json!("ok") {
        return DeviceResult::Ok;
    }
    if let Some(w) = r["refused"].as_str() {
        return DeviceResult::Refused(w.to_owned());
    }
    if let Some(w) = r["failed"].as_str() {
        return DeviceResult::Failed {
            words: w.to_owned(),
            readback: serde_json::from_value(r["readback"].clone()).expect("a readback"),
        };
    }
    panic!("device result {r}")
}

/// `config/conformance/redaction.json`: what the view, the status, the
/// event, an envelope and a log line carry of a sensitive value
/// (config.v1 §2.15).
#[test]
fn config_redaction() {
    let path = profiles().join("config/conformance/redaction.json");
    let bundle = config_bundle();
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let what = format!("{}", case["note"]);
        let group: GroupDecl = serde_json::from_value(case["group"].clone()).expect("a group");
        let gname = group.name.clone();
        let schema = Schema {
            groups: vec![group],
        };
        let mut startup: Layer<(config::Value, config::Source)> = BTreeMap::new();
        for (p, h) in case["running"].as_object().expect("running") {
            let v = serde_json::from_value(h["value"].clone()).expect("a value");
            let s = serde_json::from_value(h["source"].clone()).expect("a source");
            assert_eq!(
                case["startup"][p], h["value"],
                "{what}: the cases run from their startup values"
            );
            startup
                .entry(gname.clone())
                .or_default()
                .insert(p.clone(), (v, s));
        }
        let fresh = || {
            Owner::start(Start {
                service: "lab/svc".into(),
                instance: "i1".into(),
                schema: schema.clone(),
                startup: startup.clone(),
                overlay: BTreeMap::new(),
                floor_s: 10,
                apply_after: Duration::from_secs(1),
                persist: true,
                events: Vec::new(),
            })
            .expect("a valid start")
        };
        let req: SetRequest =
            serde_json::from_value(case["request"].clone()).expect("a SetRequest");
        let t0 = Time::from_millis(0);
        let mut owner = fresh();
        let mut ran = Ran::default();
        let step = owner.set(t0, &gname, &req, &Call::default());
        drive(&mut owner, t0, step, &mut VecDeque::new(), &mut ran);
        let got = match ran.reply.expect("a set is answered") {
            Err(r) => {
                let repeats = req.values.values().any(|v| {
                    r.message.contains(&v.to_string())
                        || v.as_str().is_some_and(|s| r.message.contains(s))
                });
                json!({"refused": {
                    "code": r.code.as_str(),
                    "field": r.field.as_ref().map(config::Field::as_str),
                    "message_repeats_value": repeats,
                }})
            }
            Ok(config::Reply::Set(SetReply::Applied(view))) => {
                let vj = serde_json::to_value(&*view).unwrap();
                conforms(&bundle, "state", "view", "type", &vj, &what);
                let g = view
                    .groups
                    .iter()
                    .find(|g| g.name == gname)
                    .expect("the group");
                let device_detail = match case["device_words"].as_str() {
                    None => Value::Null,
                    Some(words) => {
                        let mut o = fresh();
                        let s = o.set(t0, &gname, &req, &Call::default());
                        assert!(matches!(s, Step::Act(_)), "{what}: the device is asked");
                        match o.finish(t0, DeviceResult::Refused(words.into())) {
                            Step::Done(config::Done {
                                reply: Some(Err(r)),
                                ..
                            }) => json!(r.app.and_then(|a| a.detail)),
                            other => panic!("{what}: {other:?}"),
                        }
                    }
                };
                json!({
                    "view": g.parameters,
                    "status": ConfigStatus::of(&view).values.get(&gname),
                    "edits": ran.events.first().map(|e| &e.edits),
                    "log": config::log_request(&schema, &gname, &req),
                    "device_detail": device_detail,
                })
            }
            Ok(other) => panic!("{what}: {other:?}"),
        };
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

fn reply_json(r: &Option<Result<config::Reply, Refusal>>) -> Value {
    match r {
        None => Value::Null,
        Some(Err(r)) => refusal_json(r),
        Some(Ok(config::Reply::Set(SetReply::Applied(v)))) => {
            json!({"applied": ConfigStatus::of(v)})
        }
        Some(Ok(config::Reply::Set(SetReply::Pending(p)))) => json!({ "pending": p }),
        Some(Ok(config::Reply::Control(ControlReply::View(v)))) => {
            json!({"view": ConfigStatus::of(v)})
        }
        Some(Ok(config::Reply::Control(ControlReply::Status(s)))) => json!({ "status": s }),
    }
}

fn config_state(owner: &Owner) -> Value {
    let view = owner.view();
    let mut params = serde_json::Map::new();
    for g in &view.groups {
        let mut ps = serde_json::Map::new();
        for p in &g.parameters {
            let mut o = serde_json::Map::new();
            if let Some(s) = p.source {
                o.insert("source".into(), json!(s));
            }
            if let Some(s) = &p.startup {
                o.insert("startup".into(), json!(s));
            }
            ps.insert(p.name.clone(), Value::Object(o));
        }
        params.insert(g.name.clone(), Value::Object(ps));
    }
    let writable: Vec<&str> = view
        .groups
        .iter()
        .filter(|g| g.writable)
        .map(|g| g.name.as_str())
        .collect();
    json!({"status": owner.status(), "params": params, "writable": writable})
}

fn lifecycle_owner(schemas: &Value, su: &Value) -> Owner {
    let startup: Layer<(config::Value, config::Source)> =
        serde_json::from_value::<Layer<serde_json::Map<String, Value>>>(su["startup"].clone())
            .expect("startup")
            .into_iter()
            .map(|(g, ps)| {
                let ps = ps
                    .into_iter()
                    .map(|(p, h)| {
                        let v = serde_json::from_value(h["value"].clone()).expect("a value");
                        let s = serde_json::from_value(h["source"].clone()).expect("a source");
                        (p, (v, s))
                    })
                    .collect();
                (g, ps)
            })
            .collect();
    let mut events = Vec::new();
    for e in su["events_at"].as_array().expect("events_at") {
        let t = Time::from_secs_f64(e["t"].as_f64().expect("t"));
        for _ in 0..e["count"].as_u64().expect("count") {
            events.push(t);
        }
    }
    Owner::start(Start {
        service: su["service"].as_str().expect("service").into(),
        instance: su["instance"].as_str().expect("instance").into(),
        schema: config_schema(schemas, &su["schema"]),
        startup,
        overlay: serde_json::from_value(su["overlay"].clone()).expect("overlay"),
        floor_s: su["floor_s"].as_u64().expect("floor_s"),
        apply_after: Duration::from_millis(su["apply_after_ms"].as_u64().expect("apply_after_ms")),
        persist: su["persist"].as_bool().expect("persist"),
        events,
    })
    .expect("a valid setup")
}

/// Runs one lifecycle step on `owner`.
fn lifecycle_step(owner: &mut Owner, step: &Value, now: Time) -> Ran {
    let mut queue: VecDeque<Value> = step["device"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into();
    let call = Call {
        actor: step["call"]["actor"].as_str().map(str::to_owned),
        request_id: step["call"]["request_id"].as_str().map(str::to_owned),
    };
    let control = || -> ControlRequest {
        serde_json::from_value(step["request"].clone()).expect("a ControlRequest")
    };
    let mut ran = Ran::default();
    match step["do"].as_str().expect("do") {
        "set" => {
            let req: SetRequest =
                serde_json::from_value(step["request"].clone()).expect("a SetRequest");
            let s = owner.set(now, step["group"].as_str().expect("group"), &req, &call);
            drive(owner, now, s, &mut queue, &mut ran);
        }
        "confirm" => {
            let s = owner.confirm(now, &control(), &call);
            drive(owner, now, s, &mut queue, &mut ran);
        }
        "cancel" => {
            let s = owner.cancel(now, &control(), &call);
            drive(owner, now, s, &mut queue, &mut ran);
        }
        "extend" => {
            let s = owner.extend(now, &control(), &call);
            drive(owner, now, s, &mut queue, &mut ran);
        }
        "persist" => match owner.persist_plan(now, &control()) {
            Ok(plan) => ran.reply = owner.persisted(plan).reply,
            Err(r) => ran.reply = Some(Err(r)),
        },
        "due" => {
            while let Some(s) = owner.due(now) {
                drive(owner, now, s, &mut queue, &mut ran);
                if owner.in_flight() {
                    break;
                }
            }
        }
        "complete" => {
            let r = queue.pop_front().unwrap_or(json!("ok"));
            let s = owner.finish(now, device_result(&r));
            drive(owner, now, s, &mut queue, &mut ran);
        }
        "restart" => {
            *owner = owner.restart(step["instance"].as_str().expect("instance"));
        }
        other => panic!("do {other:?}"),
    }
    ran
}

/// `config/conformance/lifecycle.json`: sequences of calls, device results
/// and instants on one owner → its replies, acts, events and state
/// (config.v1 §2.3, §2.6–§2.14, §2.17, §2.19).
#[test]
fn config_lifecycle() {
    let path = profiles().join("config/conformance/lifecycle.json");
    let bundle = config_bundle();
    let mut doc = read_json(&path);
    let schemas = doc.clone();
    for case in doc["cases"].as_array_mut().expect("cases") {
        let note = case["note"].as_str().expect("note").to_owned();
        let mut owner = lifecycle_owner(&schemas, &case["setup"]);
        let start = config_state(&owner);
        if bless() {
            case["start"] = start;
        } else {
            assert_eq!(case["start"], start, "{note}: the state before any step");
        }
        for (i, step) in case["steps"]
            .as_array_mut()
            .expect("steps")
            .iter_mut()
            .enumerate()
        {
            let what = format!("{note}, step {i} ({} at t={})", step["do"], step["t"]);
            let now = Time::from_secs_f64(step["t"].as_f64().expect("t"));
            let ran = lifecycle_step(&mut owner, step, now);
            // Every document the owner puts or sends is its contract's type.
            let view = serde_json::to_value(owner.view()).unwrap();
            conforms(&bundle, "state", "view", "type", &view, &what);
            let status = serde_json::to_value(owner.status()).unwrap();
            conforms(&bundle, "state", "status", "type", &status, &what);
            for e in &ran.events {
                let e = serde_json::to_value(e).unwrap();
                conforms(&bundle, "events", "change", "type", &e, &what);
            }
            match &ran.reply {
                Some(Ok(r @ config::Reply::Set(_))) => {
                    conforms(
                        &bundle,
                        "@op",
                        "set/{group}",
                        "response",
                        &r.to_json(),
                        &what,
                    );
                }
                Some(Ok(r @ config::Reply::Control(_))) => {
                    conforms(&bundle, "@op", "confirm", "response", &r.to_json(), &what);
                }
                Some(Err(Refusal { app: Some(a), .. })) => {
                    let a = serde_json::to_value(a).unwrap();
                    conforms(&bundle, "@op", "set/{group}", "error", &a, &what);
                }
                _ => {}
            }
            let got = json!({
                "reply": reply_json(&ran.reply),
                "acts": ran.acts,
                "events": ran.events,
                "state": config_state(&owner),
            });
            expect(step, got, &what);
        }
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// The two types no fixture puts on the wire, checked against the contract:
/// a view and a status carrying a desired report (config.v1 §2.18), and a
/// `DesiredConfig`, which no resource of `config.v1` carries.
#[test]
fn config_desired_types_are_the_contracts() {
    let bundle = config_bundle();
    let doc = read_json(&profiles().join("config/conformance/lifecycle.json"));
    let mut owner = lifecycle_owner(&doc, &doc["cases"][0]["setup"]);
    owner.report_desired(Some(config::DesiredReport {
        observed_revision: 2,
        outcome: config::DesiredOutcome::Refused,
        refusal: Some(config::DesiredRefusal {
            code: config::DesiredCode::Sensitive,
            group: "sim".into(),
            parameter: Some("pin".into()),
        }),
    }));
    let view = serde_json::to_value(owner.view()).unwrap();
    conforms(&bundle, "state", "view", "type", &view, "a desired report");
    assert_eq!(
        view["desired"],
        json!({"observed_revision": 2, "outcome": "refused",
               "refusal": {"code": "sensitive", "group": "sim", "parameter": "pin"}})
    );
    let status = serde_json::to_value(owner.status()).unwrap();
    conforms(
        &bundle,
        "state",
        "status",
        "type",
        &status,
        "a desired report",
    );
    let mut ty = zenkey_model::decode::type_of(&bundle, "state", "view", "type")
        .expect("the view's type")
        .clone();
    ty["name"] = json!("DesiredConfig");
    let d = config::DesiredConfig {
        revision: 7,
        values: [(
            "duty".to_owned(),
            [("fraction_ppm".to_owned(), json!(20000))].into(),
        )]
        .into(),
    };
    let dj = serde_json::to_value(&d).unwrap();
    assert!(
        zenkey_model::validate::validate(&bundle, &ty, &dj).is_ok(),
        "{dj}"
    );
    assert!(config::check_desired(owner.schema(), &d).is_ok());
}

// --- link.v1 (#769, LA) ---------------------------------------------------------

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn annotations(v: &Value) -> BTreeMap<String, Value> {
    v.as_object()
        .expect("annotations")
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

fn link_token(v: &Value) -> KindToken {
    v.as_str()
        .expect("token")
        .parse()
        .unwrap_or_else(|e| panic!("token {v}: {e}"))
}

fn findings_json(f: &[link::Finding]) -> Value {
    serde_json::to_value(f).unwrap()
}

/// One revision's resources, as `link/conformance/` writes them.
fn link_resources(rs: &Value) -> Vec<link::Res> {
    rs.as_array()
        .expect("resources")
        .iter()
        .map(|r| {
            // Inline resources hold no `history` and no `frame` table, and
            // no layout: a case about any of them loads a contract. One may
            // state its type's kind, `packed` or another (link.v2 §2.17),
            // the parameter its template declares as its `epoch` (link.v2
            // §2.5, `epoch_on_device`), and a templated one its
            // `cardinality` (link.v2 §2.16, an owner heartbeat's longest
            // put).
            let mut res = link::Res::new(
                Template::parse(r["template"].as_str().expect("template")).expect("a template"),
                link_token(&r["token"]),
                annotations(&r["annotations"]),
            );
            res.packed = r.get("type").and_then(Value::as_str) == Some("packed");
            res.epoch = r
                .get("epoch")
                .map(|e| e.as_str().expect("epoch").to_owned());
            res.cardinality = r
                .get("cardinality")
                .map(|c| c.as_u64().expect("cardinality"));
            // An inline operation may state its `fanout` (link.v2 §2.9,
            // `call_fans_out`): `allowed`, or forbidden where it states
            // none.
            res.fans_out = r.get("fanout").and_then(Value::as_str) == Some("allowed");
            res
        })
        .collect()
}

/// One inline revision: its resources, or `{uses, resources}` (0.11: a
/// revision that uses `freshness.v2` has a heartbeat; link.v2 0.7: one that
/// uses `redundancy.v1` governs its interface, which a device may not
/// implement, and since 0.29 one that uses `redundancy.v2`).
fn link_revision(d: &mut link::Deployment, iface: &str, rev: &Value) {
    match rev.get("resources") {
        Some(rs) => {
            let uses = |p: &str| {
                rev["uses"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|u| u.as_str() == Some(p))
            };
            if uses(zenkey_model::freshness::PROFILE_V2) {
                d.heartbeats.insert(iface.to_owned());
            }
            // link.v2 0.29: either major of redundancy governs it.
            if redundancy::Major::ALL.iter().any(|m| uses(m.profile())) {
                d.governed.insert(iface.to_owned());
            }
            let mut resources = link_resources(rs);
            // A revision that lists link.v2 types what it exposes packed
            // (link.v2 §2.17).
            let link_v2 = uses(link::PROFILE_V2);
            for r in &mut resources {
                r.link_v2 = link_v2;
                // v2 §2.11 (0.9): read with the revision's `uses`.
                r.tombstone_only = link::tombstone_only(r.token, &r.template, &r.annotations, uses);
            }
            d.add_revision(iface.to_owned(), resources);
        }
        None => d.add_revision(iface.to_owned(), link_resources(rev)),
    }
}

/// A case's deployment, as `link/conformance/` writes it: `implements`, and
/// the interfaces inline or loaded from `contracts`. An interface inline is
/// one revision's resources, `{uses, resources}`, or `{revisions: [...]}`
/// of either (0.3, F-119); two contracts of one interface id are two
/// revisions of it.
fn link_deployment(case: &Value) -> Option<link::Deployment> {
    let implements = case.get("implements")?;
    let mut d = link::Deployment {
        implements: serde_json::from_value(implements.clone()).expect("implements"),
        // The principals bound by a user name (link.v2 §2.5).
        users: case
            .get("users")
            .map(|u| serde_json::from_value(u.clone()).expect("users"))
            .unwrap_or_default(),
        // The deployment's namespace (link.v2 §2.24).
        namespace: case
            .get("namespace")
            .map(|n| n.as_str().expect("namespace").to_owned())
            .unwrap_or_default(),
        // The routers' default permission (link.v2 §2.5): `allow` plans a
        // face the near router opens with a user-name far principal, and
        // warns of it.
        default_allow: case.get("default_permission").and_then(Value::as_str) == Some("allow"),
        // The listed services whose owner heartbeats the deployment turns
        // on (link.v1 §2.3, 0.21; #1145).
        owner_heartbeats: case
            .get("owner_heartbeats")
            .map(|u| serde_json::from_value(u.clone()).expect("owner_heartbeats"))
            .unwrap_or_default(),
        ..link::Deployment::default()
    };
    for p in case
        .get("contracts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let path = repo_root().join(p.as_str().expect("a path"));
        let l = zenkey_model::contract::load_path(&path);
        let c = l
            .contract
            .unwrap_or_else(|| panic!("{}: {}", path.display(), l.report));
        d.add_contract(&c);
    }
    for (iface, rs) in case
        .get("interfaces")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        match rs.get("revisions") {
            Some(revs) => {
                for rev in revs.as_array().expect("revisions") {
                    link_revision(&mut d, iface, rev);
                }
            }
            None => link_revision(&mut d, iface, rs),
        }
    }
    Some(d)
}

/// `link/conformance/exposure.json`: one resource and the face's `expose` →
/// its exposure and whether its pushes cross (link.v1 §2.2, §2.7).
#[test]
fn link_exposure() {
    let path = profiles().join("link/conformance/exposure.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let token = link_token(&case["token"]);
        let template =
            Template::parse(case["template"].as_str().expect("template")).expect("a template");
        let e = link::exposure(link::kind_of(token), &annotations(&case["annotations"]));
        let expose = match case["expose"].as_str().expect("expose") {
            "link" => link::Expose::Link,
            "none" => link::Expose::None,
            other => panic!("expose {other:?}"),
        };
        let c = link::crossing(token, template.has_params(), &e, expose);
        let what = format!("{}", case["note"]);
        expect(
            case,
            json!({"exposure": e.as_str(), "pushes": c.pushes.as_str(), "reason": c.reason.as_str()}),
            &what,
        );
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// A plan as a router's block, which [`link::check_block`] must pass: every
/// plan has the whole `@zk` deny and concrete rules that do not intersect
/// (link.v1 §2.6, §2.8; link.v2 §2.24), and a generator writes it enabled
/// (§2.15, 0.7).
fn plan_as_block(p: &link::FacePlan) -> link::Block {
    link::Block {
        namespace: String::new(),
        enabled: Some(true),
        deny: p
            .deny
            .iter()
            .map(|d| link::BlockDeny {
                flows: d.flows.iter().map(|s| (*s).to_owned()).collect(),
                messages: d.messages.iter().map(|s| (*s).to_owned()).collect(),
                key_exprs: d.key_exprs.clone(),
            })
            .collect(),
        downsampling: p
            .downsampling
            .iter()
            .chain(&p.limits)
            .flat_map(|d| &d.rules)
            .map(|r| link::BlockRule {
                key_expr: r.key_expr.clone(),
                freq: r.freq,
                // Written only where true (link.v2 §2.24).
                keep_last: r.keep_last.then_some(true),
            })
            .collect(),
        subjects: None,
    }
}

/// `link/conformance/plan.json`: a face policy and a deployment → each
/// face's plan, or the findings that refuse it (link.v1 §2.3, §2.5–§2.12).
#[test]
fn link_plan() {
    let path = profiles().join("link/conformance/plan.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let what = format!("{}", case["note"]);
        let parsed = link::parse(case["policy"].as_str().expect("policy"));
        let deployment = link_deployment(case).expect("implements");
        let got = match parsed.policy {
            None => json!({"refused": findings_json(&parsed.findings)}),
            Some(policy) => match link::plan(&policy, &deployment) {
                Err(f) => json!({"refused": findings_json(&f)}),
                Ok(plans) => {
                    for p in &plans {
                        for d in &p.deny {
                            for k in &d.key_exprs {
                                assert!(
                                    zenoh_keyexpr::keyexpr::new(k.as_str()).is_ok(),
                                    "{what}: {k} is a canonical key expression"
                                );
                            }
                        }
                        let device = matches!(p.attach, link::AttachPlan::Device { .. });
                        let found = link::check_block(&p.name, device, &plan_as_block(p));
                        assert!(
                            found.is_empty(),
                            "{what}: the plan fails its own checks: {found:?}"
                        );
                    }
                    json!({"faces": serde_json::to_value(&plans).unwrap()})
                }
            },
        };
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// A case's router block, as `lints.json` writes it.
fn link_block(b: &Value) -> (String, link::Block) {
    let strings = |v: &Value| -> Vec<String> {
        v.as_array()
            .expect("strings")
            .iter()
            .map(|s| s.as_str().expect("a string").to_owned())
            .collect()
    };
    let block = link::Block {
        namespace: b["namespace"].as_str().expect("namespace").to_owned(),
        // Optional (0.7, F-124): `false` is the finding, and absent was not
        // read.
        enabled: b.get("enabled").map(|e| e.as_bool().expect("enabled")),
        deny: b["deny"]
            .as_array()
            .expect("deny")
            .iter()
            .map(|d| link::BlockDeny {
                flows: strings(&d["flows"]),
                messages: strings(&d["messages"]),
                key_exprs: strings(&d["key_exprs"]),
            })
            .collect(),
        downsampling: b["downsampling"]
            .as_array()
            .expect("downsampling")
            .iter()
            .map(|r| link::BlockRule {
                key_expr: r["key_expr"].as_str().expect("key_expr").to_owned(),
                freq: r["freq"].as_f64().expect("freq"),
                keep_last: r.get("keep_last").map(|k| k.as_bool().expect("keep_last")),
            })
            .collect(),
        // `default_permission`, `subjects` and `policies`, all three or none
        // (0.3; `policies` since 0.4, F-120).
        subjects: match (
            b.get("default_permission"),
            b.get("subjects"),
            b.get("policies"),
        ) {
            (None, None, None) => None,
            (Some(p), Some(subjects), Some(policies)) => Some(link::BlockSubjects {
                posture: match p.as_str().expect("default_permission") {
                    "deny" => link::Posture::Deny,
                    "allow" => link::Posture::Allow,
                    other => panic!("default_permission {other:?}"),
                },
                subjects: subjects
                    .as_array()
                    .expect("subjects")
                    .iter()
                    .map(|s| {
                        let list = |k: &str| s.get(k).map(&strings).unwrap_or_default();
                        link::BlockSubject {
                            id: s["id"].as_str().expect("a subject's id").to_owned(),
                            usernames: list("usernames"),
                            cert_common_names: list("cert_common_names"),
                            link_protocols: s.get("link_protocols").map(&strings),
                            interfaces: list("interfaces"),
                            zids: list("zids"),
                        }
                    })
                    .collect(),
                policies: policies
                    .as_array()
                    .expect("policies")
                    .iter()
                    .map(|p| link::BlockPolicy {
                        subjects: strings(&p["subjects"]),
                    })
                    .collect(),
            }),
            _ => panic!("block: default_permission, subjects and policies go together"),
        },
    };
    (b["face"].as_str().expect("block.face").to_owned(), block)
}

/// `link/conformance/lints.json`: a face policy, and what comes with it →
/// every finding (link.v1 §2.1, §2.3, §2.11, §2.15).
#[test]
fn link_lints() {
    let path = profiles().join("link/conformance/lints.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let what = format!("{}", case["note"]);
        let deployment = link_deployment(case);
        let windows: Option<BTreeMap<String, u64>> = case
            .get("windows")
            .map(|w| serde_json::from_value(w.clone()).expect("windows"));
        let block = case.get("block").map(link_block);
        let found = link::lint(&link::LintInput {
            text: case["policy"].as_str().expect("policy"),
            deployment: deployment.as_ref(),
            windows: windows.as_ref(),
            block: block.as_ref().map(|(f, b)| (f.as_str(), b)),
        });
        expect(case, findings_json(&found), &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

// --- link.v2 (#988, L1) ---------------------------------------------------------

/// `link/conformance/v2/lints.json`: a face policy, and a router's block
/// or a deployment and its windows where the case gives them → every
/// finding (link.v2 §2.1, §2.4, §2.10, §2.11, §2.15, §2.16), a policy with
/// no `profile` read as link.v1's. A block is
/// read as `link/conformance/lints.json` reads it, `zk_not_denied` on a
/// device face as link.v2 §2.15 says (0.7).
#[test]
fn link_v2_lints() {
    let path = profiles().join("link/conformance/v2/lints.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let what = format!("{}", case["note"]);
        // A deployment and its windows, where the case gives them (v2
        // §2.11, 0.9), as `link/conformance/lints.json` gives them.
        let deployment = link_deployment(case);
        let windows: Option<BTreeMap<String, u64>> = case
            .get("windows")
            .map(|w| serde_json::from_value(w.clone()).expect("windows"));
        let block = case.get("block").map(link_block);
        let found = link::lint(&link::LintInput {
            text: case["policy"].as_str().expect("policy"),
            deployment: deployment.as_ref(),
            windows: windows.as_ref(),
            block: block.as_ref().map(|(f, b)| (f.as_str(), b)),
        });
        expect(case, findings_json(&found), &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `link/conformance/v2/exposure.json`: one resource, its contract's
/// `uses`, its type's kind and the face's `frames` → link.v2's reading of
/// it, and the contract side's finding (link.v2 §2.7, §2.8, §2.17).
#[test]
fn link_v2_exposure() {
    let path = profiles().join("link/conformance/v2/exposure.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let what = format!("{}", case["note"]);
        let token = link_token(&case["token"]);
        let template =
            Template::parse(case["template"].as_str().expect("template")).expect("a template");
        let ann = annotations(&case["annotations"]);
        let e = link::exposure(link::kind_of(token), &ann);
        let expose = match case["expose"].as_str().expect("expose") {
            "link" => link::Expose::Link,
            "none" => link::Expose::None,
            other => panic!("expose {other}"),
        };
        let frame = case["frame"].as_bool().expect("frame");
        let shape = link::Shape::of(token, template.has_params(), frame, &ann);
        let c = link::crossing_v2(token, shape, &e, expose, case["listed"].as_bool());
        let uses_v2 = case["uses"]
            .as_array()
            .expect("uses")
            .iter()
            .any(|u| u.as_str() == Some(link::PROFILE_V2));
        let packed = case["type"].as_str() == Some("packed");
        let finding = link::packed_required(uses_v2, token, &e, packed)
            .then_some(link::Code::PackedRequired.as_str());
        expect(
            case,
            json!({
                "exposure": e.as_str(),
                "pushes": c.pushes.as_str(),
                "reason": c.reason.as_str(),
                "finding": finding,
            }),
            &what,
        );
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `link/conformance/v2/plan.json`: a face policy and a deployment → the
/// plan, with the router's transport, binding and catalog, and the link
/// protocols each principal named in `narrow` keeps (link.v2 §2.4, §2.18).
#[test]
fn link_v2_plan() {
    let path = profiles().join("link/conformance/v2/plan.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let what = format!("{}", case["note"]);
        let parsed = link::parse(case["policy"].as_str().expect("policy"));
        let mut deployment = link_deployment(case).expect("implements");
        // The catalog the far side holds, a core §8.6 document (§2.18).
        if let Some(c) = case.get("catalog") {
            deployment.catalog = Some(
                zenkey_model::catalog::Catalog::parse(&c.to_string())
                    .unwrap_or_else(|r| panic!("{what}: core §8.6 refuses the catalog: {r}")),
            );
        }
        let got = match parsed.policy {
            None => json!({"refused": findings_json(&parsed.findings)}),
            Some(policy) => match link::plan(&policy, &deployment) {
                Err(f) => json!({"refused": findings_json(&f)}),
                Ok(plans) => {
                    for p in &plans {
                        let device = matches!(p.attach, link::AttachPlan::Device { .. });
                        let block = plan_as_block(p);
                        let found = link::check_block(&p.name, device, &block);
                        assert!(found.is_empty(), "{what}: {found:?}");
                        let found = link::check_keep_last(&p.name, policy.binding, &block);
                        assert!(found.is_empty(), "{what}: {found:?}");
                    }
                    let mut got = json!({
                        "binding": policy.binding,
                        "catalog": policy.catalog,
                        "transport": policy.transport,
                        "faces": serde_json::to_value(&plans).unwrap(),
                    });
                    if let Some(names) = case.get("narrow").and_then(Value::as_array) {
                        let mut narrowed = serde_json::Map::new();
                        for n in names {
                            let n = n.as_str().expect("a principal");
                            narrowed.insert(
                                n.to_owned(),
                                json!(link::narrowed(&policy, |f| policy.faces[f].far.holds(n))),
                            );
                        }
                        got["narrowed"] = Value::Object(narrowed);
                    }
                    got
                }
            },
        };
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// A case's stated transport keys, as `transport.json` writes them: zenoh's
/// transport keys, and the mode and `timestamping/enabled` beside them.
fn stated_transport(v: &Value) -> link::StatedTransport {
    link::StatedTransport(
        v.as_object()
            .expect("stated keys")
            .iter()
            .map(|(k, v)| {
                assert!(
                    link::TransportKey::of_path(k).is_some()
                        || link::POSTURE_PATHS.contains(&k.as_str()),
                    "{k} is one of zenoh's transport keys, or the mode or timestamping"
                );
                (k.clone(), v.clone())
            })
            .collect(),
    )
}

/// `link/conformance/v2/transport.json`: a face policy, a router's stated
/// transport, the far end's and the catalog the far side holds → what a
/// generator writes, and every finding (link.v2 §2.18, §2.19).
#[test]
fn link_v2_transport() {
    let path = profiles().join("link/conformance/v2/transport.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let what = format!("{}", case["note"]);
        let parsed = link::parse(case["policy"].as_str().expect("policy"));
        let policy = parsed
            .policy
            .unwrap_or_else(|| panic!("{what}: the policy is refused: {:?}", parsed.findings));
        // The eight keys, then timestamping off for a router and a peer.
        let emit: Vec<Value> = policy
            .transport
            .iter()
            .flat_map(|t| {
                link::TransportKey::ALL
                    .into_iter()
                    .map(move |k| json!({"key": k.at(), "path": k.path(), "value": t.value(k)}))
                    .chain(link::TIMESTAMPING_OFF.into_iter().map(
                        |(path, on)| json!({"key": "timestamping", "path": path, "value": on}),
                    ))
            })
            .collect();
        let router = stated_transport(&case["router"]);
        // What the generator writes reads back as the policy's, stamping
        // nothing, with no finding of either (§2.18).
        if let Some(t) = &policy.transport {
            let mut tree = json!({});
            for e in &emit {
                let mut node = &mut tree;
                for part in e["path"].as_str().unwrap().split('/') {
                    node = node
                        .as_object_mut()
                        .unwrap()
                        .entry(part)
                        .or_insert_with(|| json!({}));
                }
                *node = e["value"].clone();
            }
            let written = link::StatedTransport::read(&tree);
            for k in link::TransportKey::ALL {
                assert_eq!(
                    written.runs(k, &policy.binding.defaults()),
                    t.value(k),
                    "{what}"
                );
            }
            let back: Vec<link::Finding> = link::check_transport(&policy, &written, None)
                .into_iter()
                .filter(|f| {
                    matches!(
                        f.code,
                        link::Code::TransportDiffers | link::Code::FaceTimestamping
                    )
                })
                .collect();
            assert!(back.is_empty(), "{what}: {back:?}");
        }
        let peer = case.get("peer").map(stated_transport);
        let mut findings = link::check_transport(&policy, &router, peer.as_ref());
        if let Some(c) = case.get("catalog") {
            let held = link::catalog_id(&c.to_string())
                .unwrap_or_else(|r| panic!("{what}: core §8.6 refuses the catalog: {r}"));
            findings.extend(link::check_catalog(&policy, &held));
        }
        link::sort_findings(&mut findings);
        expect(
            case,
            json!({"emit": emit, "findings": findings_json(&findings)}),
            &what,
        );
    }
    if bless() {
        write_json(&path, &doc);
    }
}

// --- alarms.v1 (#800, AA) -------------------------------------------------------

/// `alarms.v1`'s standard contract as a bundle: every document of
/// `documents.json` is checked against its own type too (core §7.3).
fn alarms_bundle() -> Bundle {
    let l = zenkey_model::contract::load_path(&profiles().join("alarms/alarms.v1.toml"));
    Bundle::build(&l.contract.unwrap_or_else(|| panic!("{}", l.report)))
}

fn labels(v: &Value) -> Vec<(&str, &str)> {
    v.as_object()
        .expect("labels")
        .iter()
        .map(|(n, v)| (n.as_str(), v.as_str().expect("a string value")))
        .collect()
}

/// `alarms/conformance/keys.json`: a rule and its labels → the alert key a
/// reader derives, its input and whether it is framed; a label name →
/// whether it is host-scoped; a reference → its key, and back (alarms.v1
/// §2.2, §2.3, §2.12).
#[test]
fn alarms_keys() {
    let path = profiles().join("alarms/conformance/keys.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let what = format!("{}: {}", case["op"], case["note"]);
        let got = match case["op"].as_str().expect("op") {
            "derive" => {
                let rule = case["rule"].as_str().expect("rule");
                let labels = labels(&case["labels"]);
                let d = alarms::derive(rule, labels.iter().copied());
                let strict = alarms::alert_key(rule, labels.iter().copied());
                // On framed input the strict recipe and the reader's agree.
                assert_eq!(strict.is_ok(), d.framed, "{what}");
                if let Ok(k) = &strict {
                    assert_eq!(*k, d.key, "{what}");
                }
                assert!(
                    d.key.len() == 16
                        && d.key
                            .bytes()
                            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
                    "{what}: {}",
                    d.key
                );
                assert_eq!(chunk_slug(&d.key), d.key, "{what}: its own slug");
                json!({"key": d.key, "input": d.input, "framed": d.framed})
            }
            "host_scoped" => json!(alarms::is_host_scoped(case["name"].as_str().expect("name"))),
            "ref" => {
                let r: alarms::AlarmRef = serde_json::from_value(case["ref"].clone()).expect("ref");
                match r.key() {
                    Ok(k) => {
                        assert_eq!(
                            alarms::AlarmRef::from_key(k.as_str()).as_ref(),
                            Some(&r),
                            "{what}: back"
                        );
                        json!(k.as_str())
                    }
                    Err(_) => Value::Null,
                }
            }
            "parse" => json!(alarms::AlarmRef::from_key(
                case["key"].as_str().expect("key")
            )),
            other => panic!("op {other:?}"),
        };
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `alarms/conformance/documents.json`: a payload → whether it reads, and
/// the owner's errors and warnings (alarms.v1 §2.4, §2.3). The model's
/// reading of the schema agrees with the schema's own validation. A case
/// with `text` gives the payload as its text, read as strict JSON first
/// (text 0.2, F-126).
#[test]
fn alarms_documents() {
    let path = profiles().join("alarms/conformance/documents.json");
    let b = alarms_bundle();
    let ty = zenkey_model::decode::type_of(&b, "state", alarms::ALARMS, "type").expect("its type");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let what = format!("{}", case["note"]);
        let read = if let Some(text) = case.get("text") {
            alarms::decode(text.as_str().expect("text").as_bytes())
        } else {
            let v = &case["document"];
            let read = alarms::Alarm::from_json(v);
            let schema_ok = zenkey_model::validate::validate(&b, ty, v).is_ok();
            assert_eq!(
                schema_ok,
                !matches!(read, Err(alarms::Invalid::Schema(_))),
                "{what}: the model reads the schema as validate does: {read:?}"
            );
            read
        };
        let got = match &read {
            Err(e) => json!({"readable": false, "errors": [e.as_str()], "warnings": []}),
            Ok(a) => {
                let p = a.check();
                let of = |g| {
                    p.iter()
                        .filter(|x| x.gravity() == g)
                        .map(alarms::Problem::as_str)
                        .collect::<Vec<_>>()
                };
                // A readable document serializes back into its type.
                let back = serde_json::to_value(a).expect("serializes");
                assert!(
                    zenkey_model::validate::validate(&b, ty, &back).is_ok(),
                    "{what}: {back}"
                );
                json!({
                    "readable": true,
                    "errors": of(alarms::Gravity::Error),
                    "warnings": of(alarms::Gravity::Warning),
                })
            }
        };
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `alarms/conformance/transitions.json`: one key's samples in the owner's
/// stamp order → the transition each makes (alarms.v1 §2.6).
#[test]
fn alarms_transitions() {
    let path = profiles().join("alarms/conformance/transitions.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let what = format!("{}", case["note"]);
        let mut track = alarms::Track::default();
        let got: Vec<Value> = case["samples"]
            .as_array()
            .expect("samples")
            .iter()
            .map(|s| {
                let t = if s == "delete" {
                    track.apply(alarms::Sample::Delete)
                } else {
                    match alarms::Alarm::from_json(&s["put"]) {
                        Ok(a) => track.apply(alarms::Sample::Put(&a)),
                        Err(_) => track.apply(alarms::Sample::Unreadable),
                    }
                };
                json!(t.as_str())
            })
            .collect();
        expect(case, json!(got), &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// A case's presence, descriptor and face, as `alarms/conformance/` writes
/// them.
fn alarms_presence(case: &Value) -> alarms::Presence {
    match case["presence"].as_str().expect("presence") {
        "present" => alarms::Presence::Present(match &case["descriptor"] {
            Value::Null => alarms::Listing::Unread,
            d if d["lists"] == json!(false) => alarms::Listing::NotListed,
            d => alarms::Listing::Listed {
                token: d["token"].as_bool().expect("descriptor.token"),
            },
        }),
        "absent" => alarms::Presence::Absent,
        "incomplete" => alarms::Presence::Incomplete,
        "across_face" => alarms::Presence::AcrossFace {
            reachable: case["face"]["reachable"].as_bool().expect("face.reachable"),
        },
        other => panic!("presence {other:?}"),
    }
}

fn alarms_judged(j: alarms::Judged) -> Value {
    json!({"answer": j.answer.as_str(), "reason": j.reason.as_str()})
}

fn alarms_answer(v: &Value) -> alarms::Answer {
    match v.as_str().expect("answer") {
        "yes" => alarms::Answer::Yes,
        "no" => alarms::Answer::No,
        "unobservable" => alarms::Answer::Unobservable,
        "not_asked" => alarms::Answer::NotAsked,
        other => panic!("answer {other:?}"),
    }
}

/// One alarm of a scope, as `any_firing` reads it: an answer and a
/// severity.
type AlarmRead = (alarms::Judged, Option<alarms::Severity>);

fn alarms_severity(v: &Value) -> Option<alarms::Severity> {
    v.as_str()
        .map(|s| alarms::Severity::parse(s).unwrap_or_else(|| panic!("severity {s:?}")))
}

/// `alarms/conformance/conclusions.json`: §5's questions, from one reading,
/// an owner's GET and window, a scope, or a key and its payload (alarms.v1
/// §2.14, §2.15, §5).
#[test]
fn alarms_conclusions() {
    let path = profiles().join("alarms/conformance/conclusions.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let what = format!("{}: {}", case["question"], case["note"]);
        let got = match case["question"].as_str().expect("question") {
            "reading" => {
                let observations: Vec<Observation> = case["observations"]
                    .as_array()
                    .expect("observations")
                    .iter()
                    .map(observation)
                    .collect();
                let latest = match &case["latest"] {
                    Value::Null => None,
                    l => Some(match l.as_str().expect("latest") {
                        "firing" => alarms::Latest::Firing,
                        "resolved" => alarms::Latest::Resolved,
                        "deleted" => alarms::Latest::Deleted,
                        "undecodable" => alarms::Latest::Undecodable,
                        other => panic!("latest {other:?}"),
                    }),
                };
                let r = alarms::Reading {
                    presence: alarms_presence(case),
                    observations: &observations,
                    latest,
                    previous_instance: case["previous_instance"]
                        .as_bool()
                        .expect("previous_instance"),
                    held_whole: case["held_whole"].as_bool().expect("held_whole"),
                    left_out: case["left_out"].as_bool().expect("left_out"),
                };
                json!({
                    "firing": alarms_judged(alarms::firing(&r)),
                    "stale_firing": alarms_judged(alarms::stale_firing(&r)),
                })
            }
            "owner_set" => {
                let seed = match &case["seed"] {
                    Value::Null => None,
                    s if s["complete"] == json!(true) => Some(alarms::Seed::Complete {
                        members: usize::try_from(s["members"].as_u64().expect("members"))
                            .expect("fits"),
                    }),
                    _ => Some(alarms::Seed::Incomplete),
                };
                let window = match &case["window"] {
                    Value::Null => None,
                    w => Some(alarms::Window {
                        listened: secs(&w["listened_s"]),
                        lossless: w["lossless"].as_bool().expect("lossless"),
                        present_throughout: w["present_throughout"]
                            .as_bool()
                            .expect("present_throughout"),
                        in_step: w.get("in_step").map(|v| v.as_bool().expect("in_step")),
                    }),
                };
                let s = alarms::owner_set(alarms_presence(case), seed, window);
                json!({"verdict": s.verdict.as_str(), "reason": s.reason.as_str()})
            }
            "any_firing" => {
                let at_least = alarms_severity(&case["at_least"]).expect("at_least");
                let owners: Vec<(alarms::SetJudged, Vec<AlarmRead>)> = case["owners"]
                    .as_array()
                    .expect("owners")
                    .iter()
                    .map(|o| {
                        let verdict = match o["set"]["verdict"].as_str().expect("verdict") {
                            "established" => alarms::SetVerdict::Established,
                            "unobservable" => alarms::SetVerdict::Unobservable,
                            "not_asked" => alarms::SetVerdict::NotAsked,
                            other => panic!("verdict {other:?}"),
                        };
                        // The set's reason plays no part in the answer.
                        let set = alarms::SetJudged {
                            verdict,
                            reason: alarms::Reason::Answered,
                        };
                        let alarms_read = o["alarms"]
                            .as_array()
                            .expect("alarms")
                            .iter()
                            .map(|a| {
                                (
                                    alarms::Judged {
                                        answer: alarms_answer(&a["answer"]),
                                        // Nor does an alarm's.
                                        reason: alarms::Reason::Firing,
                                    },
                                    alarms_severity(&a["severity"]),
                                )
                            })
                            .collect();
                        (set, alarms_read)
                    })
                    .collect();
                let scope: Vec<alarms::OwnerAlarms<'_>> = owners
                    .iter()
                    .map(|(set, a)| alarms::OwnerAlarms {
                        set: *set,
                        alarms: a,
                    })
                    .collect();
                let read = if case["scope_whole"].as_bool().expect("scope_whole") {
                    alarms::ScopeRead::Whole
                } else {
                    alarms::ScopeRead::NotWhole
                };
                let a = alarms::any_firing(at_least, &scope, read);
                json!({
                    "answer": a.answer.as_str(),
                    "reason": a.reason.as_str(),
                    "firing": a.firing,
                    "owners": {
                        "established": a.established,
                        "unobservable": a.unobservable,
                        "not_asked": a.not_asked,
                    },
                })
            }
            "rederives" => {
                let key = case["alert_key"].as_str().expect("alert_key");
                let read = (case["payload"] != "delete")
                    .then(|| alarms::Alarm::from_json(&case["payload"]));
                let payload = match &read {
                    None => alarms::Payload::Deleted,
                    Some(Ok(a)) => alarms::Payload::Alarm(a),
                    Some(Err(_)) => alarms::Payload::Unreadable,
                };
                alarms_judged(alarms::rederives(key, payload))
            }
            other => panic!("question {other:?}"),
        };
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

// --- telemetry.v1 (#819, TA) ------------------------------------------------------

/// The JCS id of a JSON document (core §9.4).
fn jcs_id(v: &Value) -> String {
    zenkey_model::schema::sha256_id(&zenkey_model::schema::jcs(v))
}

/// `telemetry/conformance/schema.json`: the standard schema's published ids
/// (telemetry.v1 §2.3, §3). The profile's file is the current revision, the
/// published list is the one `telemetry::PUBLISHED` holds, every type is
/// defined where it says, and each case's document has the id it says.
#[test]
fn telemetry_schema() {
    let path = profiles().join("telemetry/conformance/schema.json");
    let mut doc = read_json(&path);
    let file = read_json(
        &profiles()
            .join("telemetry")
            .join(doc["file"].as_str().expect("file")),
    );
    assert_eq!(
        json!(jcs_id(&file)),
        doc["current"],
        "the profile's file is the current revision; after an intended change, publish its id in v1.md §3, telemetry::PUBLISHED and this fixture"
    );
    let published: Vec<&str> = doc["published"]
        .as_array()
        .expect("published")
        .iter()
        .map(|p| p["id"].as_str().expect("id"))
        .collect();
    assert_eq!(published, telemetry::PUBLISHED, "telemetry::PUBLISHED");
    assert_eq!(
        published.last(),
        doc["current"].as_str().as_ref(),
        "the current id is the latest"
    );
    let defs = file["$defs"].as_object().expect("$defs");
    let types: Vec<&str> = doc["types"]
        .as_array()
        .expect("types")
        .iter()
        .map(|t| t["name"].as_str().expect("name"))
        .collect();
    assert_eq!(
        types,
        [
            telemetry::POINT,
            telemetry::VALUE,
            telemetry::HISTOGRAM,
            telemetry::EPOCH
        ]
    );
    for t in &types {
        assert!(defs.contains_key(*t), "{t} is defined in the current file");
    }
    let root = repo_root();
    for case in doc["cases"].as_array_mut().expect("cases") {
        let document = if let Some(p) = case["path"].as_str() {
            read_json(&root.join(p))
        } else if let Some(p) = case["bundle"].as_str() {
            let bytes = std::fs::read(root.join(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
            let b = Bundle::verify(&bytes).unwrap_or_else(|e| panic!("{p}: {e:?}"));
            let id = b.contract["schemas"]
                .as_array()
                .expect("schemas")
                .iter()
                .find(|s| s["name"] == telemetry::SCHEMA_STEM)
                .and_then(|s| s["id"].as_str())
                .unwrap_or_else(|| panic!("{p}: no artifact named telemetry.v1"))
                .to_owned();
            b.schemas[&id]["data"].clone()
        } else {
            case["document"].clone()
        };
        let id = jcs_id(&document);
        let got = json!({"id": id, "published": telemetry::is_published(&id)});
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// A type as `telemetry/conformance/` writes it.
fn telemetry_type(v: &Value) -> Option<TypeView<'_>> {
    match v["kind"].as_str()? {
        "jsonschema" => Some(TypeView::Json {
            name: v["name"].as_str().expect("name"),
            schema: v["schema"].as_str().expect("schema"),
            root: v.get("root").filter(|r| !r.is_null()),
        }),
        "raw" => Some(TypeView::Raw),
        "protobuf" => Some(TypeView::Protobuf),
        other => panic!("type kind {other:?}"),
    }
}

/// A resolved resource as `telemetry/conformance/` writes it → its
/// declaration: its annotations given, or merged from its layers (core
/// §9.3).
fn telemetry_declaration(r: &Value) -> Declaration {
    let kind = match r["kind"].as_str().expect("kind") {
        "stream" => Kind::Stream,
        "state" => Kind::State,
        "event" => Kind::Event,
        "operation" => Kind::Operation,
        other => panic!("kind {other:?}"),
    };
    let annotations = match r.get("layers") {
        Some(l) => {
            let mut m = BTreeMap::new();
            for layer in ["defaults", "kind_defaults", "resource"] {
                m.extend(annotations(&l[layer]));
            }
            m
        }
        None => annotations(&r["annotations"]),
    };
    let ty = telemetry_type(&r["type"]);
    let att = telemetry_type(&r["attachment"]);
    telemetry::declaration(kind, &annotations, ty.as_ref(), att.as_ref())
}

fn telemetry_declaration_json(d: &Declaration) -> Value {
    match d {
        Declaration::Declared(x) => json!({
            "declaration": d.as_str(),
            "carrier": x.carrier.as_str(),
            "kind": x.kind.map(MetricKind::as_str),
            "unit": x.unit,
            "buckets": x.buckets,
            "semantic": x.semantic.map(telemetry::Semantic::as_str),
            "epoch": x.epoch.map(telemetry::EpochIn::as_str),
        }),
        Declaration::Invalid(r) => json!({
            "declaration": d.as_str(),
            "reasons": r.iter().map(|r| r.as_str()).collect::<Vec<_>>(),
        }),
        Declaration::Ignored | Declaration::NotThisProfiles => json!({"declaration": d.as_str()}),
    }
}

/// `telemetry/conformance/declarations.json`: a resolved resource → its
/// declaration (telemetry.v1 §2.1, §2.2, §2.4).
#[test]
fn telemetry_declarations() {
    let path = profiles().join("telemetry/conformance/declarations.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let got = telemetry_declaration_json(&telemetry_declaration(&case["resource"]));
        let what = format!("{}: {}", case["note"], case["resource"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// Bytes from their hex.
fn unhex(h: &str) -> Vec<u8> {
    assert!(h.len().is_multiple_of(2), "hex of whole bytes: {h}");
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).expect("hex"))
        .collect()
}

/// A data item as `telemetry/conformance/` writes it: JSON, with
/// `{"$int"}`, `{"$float"}` and `{"$bytes"}` for what JSON cannot hold.
fn telemetry_datum(v: &Value) -> Datum {
    if let Some(m) = v.as_object()
        && m.len() == 1
    {
        let (k, x) = m.iter().next().expect("one member");
        let text = x.as_str();
        match (k.as_str(), text) {
            ("$int", Some(t)) => return Datum::Int(t.parse().expect("an integer within i128")),
            ("$float", Some("NaN")) => return Datum::Float(f64::NAN),
            ("$float", Some("Infinity")) => return Datum::Float(f64::INFINITY),
            ("$float", Some("-Infinity")) => return Datum::Float(f64::NEG_INFINITY),
            ("$bytes", Some(t)) => {
                use base64::Engine as _;
                return Datum::Bytes(
                    base64::engine::general_purpose::STANDARD
                        .decode(t)
                        .expect("base64"),
                );
            }
            _ => {}
        }
    }
    match v {
        Value::Array(a) => Datum::Array(a.iter().map(telemetry_datum).collect()),
        Value::Object(m) => Datum::Map(
            m.iter()
                .map(|(k, v)| (k.clone(), telemetry_datum(v)))
                .collect(),
        ),
        other => Datum::from_json(other),
    }
}

/// `telemetry/conformance/samples.json`: a resolved resource and one
/// sample → its conformance, and the member's kind and unit as it gives
/// them (telemetry.v1 §2.5, §2.6).
#[test]
fn telemetry_samples() {
    let path = profiles().join("telemetry/conformance/samples.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let decl = telemetry_declaration(&case["resource"]);
        let sample = &case["sample"];
        // The bytes as they came (0.2): JSON text, read strictly; CBOR in
        // hex; an attachment's bytes as text, read as JSON. A payload that
        // does not decode is undecodable; an attachment that does not is
        // its bytes, no string.
        let value = match (sample.get("json_text"), sample.get("cbor_hex")) {
            (Some(t), _) => Datum::from_json_bytes(t.as_str().expect("text").as_bytes()),
            (_, Some(h)) => Datum::from_cbor_bytes(&unhex(h.as_str().expect("hex"))),
            _ => sample.get("value").map(telemetry_datum),
        };
        let attachment = match sample.get("attachment_text") {
            Some(t) => Some(Datum::attachment(
                t.as_str().expect("text").as_bytes(),
                None,
            )),
            None => sample.get("attachment").map(telemetry_datum),
        };
        let payload = match &value {
            Some(value) if sample["undecodable"] != json!(true) => telemetry::Payload::Decoded {
                value,
                attachment: attachment.as_ref(),
            },
            _ => telemetry::Payload::Undecodable,
        };
        let c = telemetry::check(&decl, &payload);
        let reasons: Vec<&str> = match &c.conformance {
            telemetry::Conformance::Conforms => Vec::new(),
            telemetry::Conformance::DoesNot(p) => p.iter().map(|p| p.as_str()).collect(),
            telemetry::Conformance::Unobservable(u) | telemetry::Conformance::NotAsked(u) => {
                vec![u.as_str()]
            }
        };
        if let telemetry::Conformance::Conforms = c.conformance {
            assert!(
                c.reading.is_some(),
                "{}: a conforming sample is read",
                case["note"]
            );
        }
        let got = json!({
            "conformance": c.conformance.as_str(),
            "reasons": reasons,
            "kind": c.kind.map(|(k, _)| k.as_str()),
            "kind_from": c.kind.map(|(_, f)| f.as_str()),
            "unit": c.unit.as_ref().map(|(u, _)| u.clone()),
            "unit_from": c.unit.as_ref().map(|(_, f)| f.as_str()),
        });
        let what = format!("{}: {}", case["note"], case["sample"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// A sample's value as `continuity.json` writes it, by its kind.
fn telemetry_measure(kind: &str, v: &Value) -> telemetry::Measure {
    use telemetry::Measure as M;
    let f = |v: &Value| v.as_f64().expect("a number");
    match MetricKind::parse(kind).expect("kind") {
        MetricKind::Counter => M::counter(v.as_u64().expect("a counter")),
        MetricKind::Gauge => M::Gauge(f(v)),
        MetricKind::Text => M::Text(v.as_str().expect("text").to_owned()),
        MetricKind::Boolean => M::Boolean(v.as_bool().expect("a boolean")),
        MetricKind::Binary => M::Binary(Vec::new()),
        MetricKind::Histogram => M::Histogram(telemetry::Histogram {
            bounds: v["buckets"]
                .as_array()
                .expect("buckets")
                .iter()
                .map(f)
                .collect(),
            counts: v["counts"]
                .as_array()
                .expect("counts")
                .iter()
                .map(|c| c.as_u64().expect("a count"))
                .collect(),
            count: v["count"].as_u64().expect("count"),
            sum: f(&v["sum"]),
        }),
    }
}

/// `telemetry/conformance/continuity.json`: two conforming samples of one
/// member, their unit and the presence seen → the pair's continuity, how
/// its epoch was had, and its rate (telemetry.v1 §2.9–§2.11).
#[test]
fn telemetry_continuity() {
    let path = profiles().join("telemetry/conformance/continuity.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let measures: Vec<telemetry::Measure> = ["earlier", "later"]
            .iter()
            .map(|w| {
                telemetry_measure(case[*w]["kind"].as_str().expect("kind"), &case[*w]["value"])
            })
            .collect();
        let sampled = |w: &str, m| {
            let s = &case[w];
            let int = |v: &Value| -> Option<i128> {
                v.as_i64()
                    .map(i128::from)
                    .or_else(|| v.as_u64().map(i128::from))
            };
            // A stamp as zenoh carries it, its NTP64 value (0.2), or
            // already in nanoseconds.
            let stamp = s["stamp_ntp64"]
                .as_u64()
                .map(telemetry::stamp_ns)
                .or_else(|| int(&s["stamp_ns"]));
            telemetry::Sampled {
                value: m,
                epoch: s["epoch"].as_str(),
                timestamp_ms: s["timestamp_ms"].as_i64(),
                stamp_ns: stamp,
                arrival_ns: int(&s["arrival_ns"]).expect("arrival_ns"),
                record: None,
            }
        };
        let (a, b) = (
            sampled("earlier", &measures[0]),
            sampled("later", &measures[1]),
        );
        let presence = case["presence"].as_object().map(|p| telemetry::Presence {
            alone_throughout: p["alone_throughout"].as_bool().expect("alone_throughout"),
            earlier: p["earlier"].as_str(),
            later: p["later"].as_str(),
        });
        let p = telemetry::pair(&a, &b, case["unit"].as_str(), presence.as_ref());
        let (epoch, via) = match p.basis {
            None => (None, None),
            Some(telemetry::Basis::Assumed) => (Some("assumed"), None),
            Some(telemetry::Basis::Established(v)) => (Some("established"), Some(v.as_str())),
        };
        let got = json!({
            "continuity": p.continuity.as_str(),
            "epoch": epoch,
            "via": via,
            "rate": p.rate.as_ref().ok().map(|r| r.per_s),
            "rate_unit": p.rate.as_ref().ok().and_then(|r| r.unit.clone()),
            "no_rate": p.rate.as_ref().err().map(|n| n.as_str()),
        });
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

// --- telemetry.v2 (#983 T1) ---------------------------------------------------------

/// `telemetry/conformance/v2/*.json`'s shared packed document: each record
/// type its `schema` declares, by name, as its fields.
fn telemetry_v2_records(doc: &Value) -> BTreeMap<String, Vec<zenkey_model::packed::Field>> {
    let read = zenkey_model::packed::PackedDoc::read(&doc["schema"]);
    assert!(read.findings.is_empty(), "{:?}", read.findings);
    read.types
        .into_iter()
        .map(|(name, l)| {
            let l = l.unwrap_or_else(|| panic!("{name}: no layout"));
            (name, l.fields().cloned().collect())
        })
        .collect()
}

/// What a mirror names among a fixture's `resources` (telemetry.v2 §2.16):
/// the one resource of that template, when it is no frame resource and
/// has no parameter, read by `telemetry.v1`'s declaration.
fn telemetry_v2_mirror(resources: &Value, name: &str) -> Option<Declaration> {
    let named: Vec<&Value> = resources
        .as_array()
        .expect("resources")
        .iter()
        .filter(|r| r["template"] == name)
        .collect();
    let [r] = named.as_slice() else {
        return None;
    };
    if r["frame"] == json!(true) || name.contains('{') {
        return None;
    }
    Some(telemetry_declaration(r))
}

/// A frame resource's series as `telemetry/conformance/v2/` spells them.
fn telemetry_series_json(s: &telemetry::frames::Series) -> Value {
    use telemetry::frames::Series;
    match s {
        Series::Declared(series) => json!({
            "declaration": s.as_str(),
            "series": series.iter().map(|f| json!({
                "field": f.field,
                "kind": f.kind.as_str(),
                "unit": f.unit,
                "semantic": f.semantic.map(telemetry::Semantic::as_str),
                "mirror": f.mirror,
                "width": f.width,
            })).collect::<Vec<_>>(),
        }),
        Series::Invalid(p) => json!({
            "declaration": s.as_str(),
            "reasons": p.iter().map(|p| json!({"entry": p.entry, "reason": p.reason.as_str()})).collect::<Vec<_>>(),
        }),
        Series::Ignored | Series::NotThisProfiles => json!({"declaration": s.as_str()}),
    }
}

/// A fixture resource's resolved annotations: given, or merged from its
/// layers (core §9.3), as `telemetry_declaration` merges them.
fn telemetry_v2_annotations(r: &Value) -> BTreeMap<String, Value> {
    match r.get("layers") {
        Some(l) => {
            let mut m = BTreeMap::new();
            for layer in ["defaults", "kind_defaults", "resource"] {
                m.extend(annotations(&l[layer]));
            }
            m
        }
        None => annotations(&r["annotations"]),
    }
}

/// `telemetry/conformance/v2/declarations.json`: a resource of an
/// interface whose other resources the file lists → what a
/// `telemetry.v2` reader reads of it (v2 §2.1 to §2.16): a frame
/// resource's series, or `telemetry.v1`'s declaration of any other. Then
/// each resource of the scenarios' contract, read from its TOML.
#[test]
fn telemetry_v2_declarations() {
    let path = profiles().join("telemetry/conformance/v2/declarations.json");
    let mut doc = read_json(&path);
    let records = telemetry_v2_records(&doc);
    let resources = doc["resources"].clone();
    let mut tokens = BTreeSet::new();
    for case in doc["cases"].as_array_mut().expect("cases") {
        let r = &case["resource"];
        let got = if r["frame"] == json!(true) {
            let fields = &records[r["record"].as_str().expect("record")];
            let s = telemetry::frames::series(fields, &telemetry_v2_annotations(r), &|name| {
                telemetry_v2_mirror(&resources, name)
            });
            if let telemetry::frames::Series::Invalid(p) = &s {
                tokens.extend(p.iter().map(|p| p.reason.as_str()));
            }
            telemetry_series_json(&s)
        } else {
            telemetry_declaration_json(&telemetry_declaration(r))
        };
        let what = format!("{}: {}", case["note"], case["resource"]);
        expect(case, got, &what);
    }
    for token in [
        "series_value",
        "series_field",
        "kind_value",
        "unit_value",
        "semantic_value",
        "mirror_missing",
        "mirror_invalid",
        "kind_missing",
        "not_a_carrier",
    ] {
        assert!(tokens.contains(token), "no case is invalid by {token}");
    }
    let dir = profiles().join("telemetry/conformance");
    for case in doc["contracts"].as_array_mut().expect("contracts") {
        let file = case["contract"].as_str().expect("contract").to_owned();
        let l = zenkey_model::contract::load_path(&dir.join(&file));
        assert!(
            l.report.0.is_empty(),
            "{file}: no finding at all:\n{}",
            l.report
        );
        let c = l
            .contract
            .unwrap_or_else(|| panic!("{file}:\n{}", l.report));
        assert!(telemetry::uses_v2(&c), "{file} uses telemetry.v2");
        let got: serde_json::Map<String, Value> = c
            .resources
            .iter()
            .map(|r| {
                let read = match telemetry::frames::series_of(&c, r) {
                    Some(s) => telemetry_series_json(&s),
                    None => telemetry_declaration_json(&telemetry::declaration_of(&c, r)),
                };
                (r.template.as_str().to_owned(), read)
            })
            .collect();
        expect(case, Value::Object(got), &file);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// A layout of `telemetry/conformance/v2/`: its record type, its `frame`
/// table resolved as a contract's is, and its `series` read against the
/// file's `resources`, which must be declared.
fn telemetry_v2_layouts(
    doc: &Value,
) -> BTreeMap<
    String,
    (
        zenkey_model::frame::Layout,
        Vec<telemetry::frames::FieldSeries>,
    ),
> {
    use zenkey_model::authoring::FrameSpec;
    use zenkey_model::frame::{FrameParams, Layout};
    let read = zenkey_model::packed::PackedDoc::read(&doc["schema"]);
    assert!(read.findings.is_empty(), "{:?}", read.findings);
    let mut out = BTreeMap::new();
    for l in doc["layouts"].as_array().expect("layouts") {
        let name = l["name"].as_str().expect("name").to_owned();
        let record = read.types[l["record"].as_str().expect("record")]
            .as_ref()
            .unwrap_or_else(|| panic!("{name}: no record layout"));
        let spec: FrameSpec = serde_json::from_value(l["frame"].clone()).expect("a frame table");
        let params = FrameParams::resolve(&spec).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let layout = Layout::of(record, &params).unwrap_or_else(|e| panic!("{name}: {e}"));
        let ann = BTreeMap::from([(telemetry::SERIES.to_owned(), l["series"].clone())]);
        let s = telemetry::frames::series(layout.fields(), &ann, &|m| {
            telemetry_v2_mirror(&doc["resources"], m)
        });
        let series = s
            .declared()
            .unwrap_or_else(|| panic!("{name}: its series are declared: {s:?}"))
            .to_vec();
        assert!(
            out.insert(name, (layout, series)).is_none(),
            "a layout's name once"
        );
    }
    out
}

/// A frame of `telemetry/conformance/v2/`: its stamp and its body, read
/// from `hex` and checked against its `value` (core §7.7's
/// `frame/bodies.json` spelling). A bless writes `hex` from `value`.
fn telemetry_v2_frame(
    f: &mut Value,
    l: &zenkey_model::frame::Layout,
    what: &str,
) -> (zenkey_model::wire::Stamp, zenkey_model::frame::Frame) {
    use zenkey_model::frame::Frame;
    use zenkey_model::packed::DEFAULT_EPOCH;
    use zenkey_model::wire::{Run, Seq, Stamp};
    let epoch = Some(DEFAULT_EPOCH);
    let run = Run::from_hex(f["run"].as_str().expect("run")).expect("a run");
    let seq = Seq::new(u32::try_from(f["seq"].as_u64().expect("seq")).unwrap()).expect("a seq");
    if bless() {
        let written = Frame::from_json(&f["value"], l, epoch)
            .and_then(|x| x.write(l))
            .unwrap_or_else(|e| panic!("{what}: {e}"));
        f["hex"] = written
            .bytes
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
            .into();
    }
    let body = unhex(f["hex"].as_str().expect("hex"));
    let frame = Frame::parse(l.tag(), &body, l).unwrap_or_else(|e| panic!("{what}: {e}"));
    assert_eq!(
        frame.read_json(l, epoch).unwrap(),
        f["value"],
        "{what}: its value"
    );
    (Stamp { run, seq }, frame)
}

/// A reading as `telemetry/conformance/v2/readings.json` spells it.
fn telemetry_reading_json(r: &telemetry::frames::FieldReading) -> Value {
    use telemetry::frames::FieldReading as R;
    match r {
        R::Sample(v) => {
            json!({"reading": r.as_str(), "kind": v.measure.kind().as_str(), "value": v.json})
        }
        R::Held { value, within } => json!({
            "reading": r.as_str(),
            "state": if *within { "within" } else { "known" },
            "value": value.json,
        }),
        R::Unknown(why) => json!({"reading": r.as_str(), "why": why.token()}),
        R::Absent | R::OwnerError | R::BeyondRange | R::Unnamed => json!({"reading": r.as_str()}),
    }
}

/// `telemetry/conformance/v2/readings.json`: a layout and one key's frames
/// → each record's reading of each series field, by one `frames::Fold`
/// that held nothing before the first (telemetry.v2 §2.18).
#[test]
fn telemetry_v2_readings() {
    let path = profiles().join("telemetry/conformance/v2/readings.json");
    let mut doc = read_json(&path);
    let layouts = telemetry_v2_layouts(&doc);
    let mut tokens = BTreeSet::new();
    for case in doc["cases"].as_array_mut().expect("cases") {
        let note = case["note"].to_string();
        let (l, series) = &layouts[case["layout"].as_str().expect("layout")];
        let mut fold = telemetry::frames::Fold::new();
        for (i, f) in case["frames"]
            .as_array_mut()
            .expect("frames")
            .iter_mut()
            .enumerate()
        {
            let what = format!("{note}, frame {i}");
            let (stamp, frame) = telemetry_v2_frame(f, l, &what);
            let folded = fold.apply(l, series, stamp, &frame, 0);
            let records: Vec<Value> = folded
                .records
                .iter()
                .map(|r| {
                    let fields: serde_json::Map<String, Value> = r
                        .fields
                        .iter()
                        .map(|s| {
                            tokens.insert(s.reading.as_str());
                            (
                                series[s.series].field.clone(),
                                telemetry_reading_json(&s.reading),
                            )
                        })
                        .collect();
                    json!({"seq": r.seq.get(), "fields": fields})
                })
                .collect();
            let mut got = json!({"follows": folded.applied.follows.token(), "records": records});
            if let zenkey_model::frame::Follows::Gap { lost } = folded.applied.follows {
                got["lost"] = lost.into();
            }
            expect(f, got, &what);
        }
    }
    for token in [
        "sample",
        "held",
        "absent",
        "owner_error",
        "beyond_range",
        "unnamed",
        "unknown",
    ] {
        assert!(tokens.contains(token), "no field reads {token}");
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `telemetry/conformance/v2/continuity.json`: a layout and one key's
/// frames, each with its arrival → every pair its counter series form, in
/// order: the two samples, the pair's continuity, how its epoch was had,
/// and its rate with its time basis (telemetry.v2 §2.19 to §2.21). A frame
/// that names its own layout is read under it, as a tool holding two
/// revisions of the resource reads it, its series the same field's.
#[test]
fn telemetry_v2_continuity() {
    let path = profiles().join("telemetry/conformance/v2/continuity.json");
    let mut doc = read_json(&path);
    let layouts = telemetry_v2_layouts(&doc);
    let mut seen = BTreeSet::new();
    for case in doc["cases"].as_array_mut().expect("cases") {
        let note = case["note"].to_string();
        let named = case["layout"].as_str().expect("layout").to_owned();
        let mut fold = telemetry::frames::Fold::new();
        let mut pairs = Vec::new();
        for (i, f) in case["frames"]
            .as_array_mut()
            .expect("frames")
            .iter_mut()
            .enumerate()
        {
            let what = format!("{note}, frame {i}");
            let own = f["layout"].as_str().map_or(named.clone(), str::to_owned);
            let (l, series) = &layouts[&own];
            let (stamp, frame) = telemetry_v2_frame(f, l, &what);
            let arrival = f["arrival_ns"].as_i64().map_or(0, i128::from);
            let folded = fold.apply(l, series, stamp, &frame, arrival);
            for (j, r) in folded.records.iter().enumerate() {
                for s in &r.fields {
                    let Some((at, p)) = &s.pair else { continue };
                    let (epoch, via) = match p.basis {
                        None => (None, None),
                        Some(telemetry::Basis::Assumed) => (Some("assumed"), None),
                        Some(telemetry::Basis::Established(v)) => {
                            (Some("established"), Some(v.as_str()))
                        }
                    };
                    let rate = p.rate.as_ref().ok();
                    seen.insert(p.continuity.as_str());
                    seen.extend(p.unobservable());
                    seen.extend(rate.and_then(|r| r.basis).map(|b| b.as_str()));
                    seen.extend(p.rate.as_ref().err().map(|n| n.as_str()));
                    pairs.push(json!({
                        "field": series[s.series].field,
                        "earlier": {"frame": at.frame, "record": at.record},
                        "later": {"frame": i, "record": j},
                        "continuity": p.continuity.as_str(),
                        "why": p.unobservable(),
                        "epoch": epoch,
                        "via": via,
                        "rate": rate.map(|r| r.per_s),
                        "rate_unit": rate.and_then(|r| r.unit.clone()),
                        "elapsed_ns": rate.map(|r| i64::try_from(r.elapsed_ns).expect("an i64")),
                        "time_basis": rate.and_then(|r| r.basis).map(|b| b.as_str()),
                        "jitter_ms": rate.and_then(|r| match r.basis {
                            Some(telemetry::TimeBasis::Scheduled { jitter_ms }) => Some(jitter_ms),
                            _ => None,
                        }),
                        "no_rate": p.rate.as_ref().err().map(|n| n.as_str()),
                    }));
                }
            }
        }
        expect(case, Value::Array(pairs), &note);
    }
    for token in [
        "same_epoch",
        "reset",
        "decreased",
        "unobservable",
        "measured",
        "scheduled",
        "arrival",
        "wrap_or_decrease",
        "incomparable",
        "kind",
        "elapsed",
    ] {
        assert!(seen.contains(token), "no pair reads {token}");
    }
    if bless() {
        write_json(&path, &doc);
    }
}

// --- desired.v1 ----------------------------------------------------------------

/// `desired/conformance/schema.json`: the standard schema's published ids
/// (desired.v1 §2.10, §3), as `telemetry_schema` reads telemetry.v1's.
#[test]
fn desired_schema() {
    let path = profiles().join("desired/conformance/schema.json");
    let mut doc = read_json(&path);
    let file = read_json(
        &profiles()
            .join("desired")
            .join(doc["file"].as_str().expect("file")),
    );
    assert_eq!(
        json!(jcs_id(&file)),
        doc["current"],
        "the profile's file is the current revision; after an intended change, publish its id in v1.md §3, desired::PUBLISHED and this fixture"
    );
    let published: Vec<&str> = doc["published"]
        .as_array()
        .expect("published")
        .iter()
        .map(|p| p["id"].as_str().expect("id"))
        .collect();
    assert_eq!(published, desired::PUBLISHED, "desired::PUBLISHED");
    assert_eq!(
        published.last(),
        doc["current"].as_str().as_ref(),
        "the current id is the latest"
    );
    let defs = file["$defs"].as_object().expect("$defs");
    let types: Vec<&str> = doc["types"]
        .as_array()
        .expect("types")
        .iter()
        .map(|t| t["name"].as_str().expect("name"))
        .collect();
    assert_eq!(types, [desired::REPORT, desired::VERSION, desired::REFUSAL]);
    for t in &types {
        assert!(defs.contains_key(*t), "{t} is defined in the current file");
    }
    let root = repo_root();
    for case in doc["cases"].as_array_mut().expect("cases") {
        let document = match case["path"].as_str() {
            Some(p) => read_json(&root.join(p)),
            None => case["document"].clone(),
        };
        let id = jcs_id(&document);
        let got = json!({"id": id, "published": desired::is_published(&id)});
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// A resource as `desired/conformance/` writes it: its kind, template,
/// parameter types (text 0.2, F-170) and resolved annotations.
fn desired_resource(
    r: &Value,
) -> (
    Kind,
    Template,
    BTreeMap<String, zenkey_model::authoring::ParamType>,
    BTreeMap<String, Value>,
) {
    let kind = match r["kind"].as_str().expect("kind") {
        "stream" => Kind::Stream,
        "state" => Kind::State,
        "event" => Kind::Event,
        "operation" => Kind::Operation,
        other => panic!("kind {other:?}"),
    };
    let template = Template::parse(r["template"].as_str().expect("template")).expect("a template");
    let params = serde_json::from_value(r["params"].clone()).expect("params, by name");
    (kind, template, params, annotations(&r["annotations"]))
}

fn desired_declaration_json(d: &desired::Declaration) -> Value {
    match d {
        desired::Declaration::Declared(t) => json!({
            "declaration": d.as_str(),
            "targets": t
                .iter()
                .map(|t| json!({"param": t.param, "binds": t.binds.as_str()}))
                .collect::<Vec<_>>(),
        }),
        desired::Declaration::Invalid(r) => json!({
            "declaration": d.as_str(),
            "reasons": r.iter().map(|r| r.as_str()).collect::<Vec<_>>(),
        }),
        desired::Declaration::NotThisProfiles => json!({"declaration": d.as_str()}),
    }
}

/// `desired/conformance/declarations.json`: a resolved resource → its
/// declaration (desired.v1 §2.2).
#[test]
fn desired_declarations() {
    let path = profiles().join("desired/conformance/declarations.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let (kind, template, params, ann) = desired_resource(&case["resource"]);
        let got = desired_declaration_json(&desired::declaration(kind, &template, &params, &ann));
        let what = format!("{}: {}", case["note"], case["resource"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `desired/conformance/slices.json` (desired.v1 text 0.5): a tool's
/// reading of a role before §2.17 answers. Which reply is the report is
/// the tool's (the reference runs every case in `zenkey_fleet`'s
/// `model::desired`); here, every case's shape, and the slice of each case
/// whose author's contract is in hand, by the model's declaration (§2.2)
/// and binding (§2.3).
#[test]
fn desired_slices() {
    use zenkey_model::grammar::{Addr, IfaceId};
    let path = profiles().join("desired/conformance/slices.json");
    let doc = read_json(&path);
    let cases = doc["cases"].as_array().expect("cases");
    assert!(!cases.is_empty());
    for case in cases {
        let what = format!("{}", case["note"]);
        let r = &case["reading"];
        let e = &case["expect"];
        let from = e["from"].as_str();
        assert!(
            matches!(
                from,
                None | Some("author_contract" | "offline_contract" | "requirement")
            ),
            "{what}"
        );
        let found = e["report"]["found"].as_str().expect("found");
        assert!(
            matches!(
                found,
                "one" | "unreadable" | "none" | "no_slice" | "not_a_target" | "requirement_unread"
            ),
            "{what}"
        );
        let slice: Vec<&str> = e["slice"]
            .as_array()
            .expect("slice")
            .iter()
            .map(|s| s.as_str().expect("a key"))
            .collect();
        assert_eq!(
            matches!(found, "no_slice" | "not_a_target" | "requirement_unread"),
            slice.is_empty(),
            "{what}"
        );
        if found == "one" {
            assert!(
                slice.contains(&e["report"]["claims"].as_str().expect("claims")),
                "{what}"
            );
        }
        if found == "unreadable" {
            assert!(
                matches!(
                    e["report"]["why"].as_str(),
                    Some("two_differ" | "unreadable_reply")
                ),
                "{what}"
            );
        }
        for x in r["replies"].as_array().expect("replies") {
            assert!(x["key"].is_string() && x["text"].is_string(), "{what}");
        }
        // The author's contract in hand: the slice is the model's.
        let named = &r["author"]["named"];
        let held = r["author"]["held"].as_array().expect("held");
        let names: Option<Vec<&str>> = r["requirement"]["resources"]
            .as_array()
            .map(|a| a.iter().map(|t| t.as_str().expect("a template")).collect());
        let desired_of = |resources: &Value| -> Vec<Value> {
            resources
                .as_array()
                .expect("resources")
                .iter()
                .filter(|x| {
                    x["annotations"].get(desired::TARGET_PARAM).is_some()
                        && names
                            .as_ref()
                            .is_none_or(|n| n.contains(&x["template"].as_str().unwrap_or("")))
                })
                .cloned()
                .collect()
        };
        // The revision the slice is read by: the named one, else the first
        // held one declaring a desired resource the requirement names; a
        // revision in hand declaring none is no target's (0.6, F-217).
        let documents = if named.is_null() {
            held.iter()
                .map(|h| desired_of(&h["resources"]))
                .find(|d| !d.is_empty())
                .unwrap_or_default()
        } else {
            desired_of(&named["resources"])
        };
        let in_hand = !named.is_null() || !held.is_empty();
        // A requirement unread (0.8, F-225): no binding problem is read
        // from it, and never every resource. A revision in hand declaring
        // no desired resource at all shows the role no target's whatever it
        // names; else it is unread.
        if r["requirement"]["unread"] == json!(true) {
            assert!(r["requirement"]["resources"].is_null(), "{what}");
            let any_desired = |resources: &Value| {
                resources
                    .as_array()
                    .expect("resources")
                    .iter()
                    .any(|x| x["annotations"].get(desired::TARGET_PARAM).is_some())
            };
            let none_desired = if named.is_null() {
                !held.is_empty() && !held.iter().any(|h| any_desired(&h["resources"]))
            } else {
                !any_desired(&named["resources"])
            };
            let want = if none_desired {
                "not_a_target"
            } else {
                "requirement_unread"
            };
            assert_eq!(found, want, "{what}");
            assert_eq!(e["binding"], json!([]), "{what}: no binding problem read");
            assert_eq!(e["declaration"], json!([]), "{what}");
            continue;
        }
        let Some(resource) = documents.first().cloned() else {
            if in_hand {
                assert_eq!(
                    e["report"]["found"], "not_a_target",
                    "{what}: a revision in hand declares no desired resource"
                );
            } else {
                assert!(matches!(from, None | Some("requirement")), "{what}");
            }
            continue;
        };
        if documents.len() > 1
            && !r["requirement"]["bindings"]
                .as_array()
                .is_none_or(Vec::is_empty)
        {
            // One role per document type (0.6, F-218).
            assert_eq!(e["binding"], json!(["two_documents"]), "{what}");
            assert!(slice.is_empty(), "{what}");
            continue;
        }
        let (kind, template, params, ann) = desired_resource(&resource);
        let decl = desired::declaration(kind, &template, &params, &ann);
        let Some(targets) = decl.targets() else {
            let reasons: Vec<&str> = match &decl {
                desired::Declaration::Invalid(r) => r.iter().map(|r| r.as_str()).collect(),
                _ => vec![],
            };
            assert_eq!(e["declaration"], json!(reasons), "{what}");
            assert!(slice.is_empty(), "{what}");
            continue;
        };
        let iface: IfaceId = r["iface"]
            .as_str()
            .expect("iface")
            .parse()
            .expect("an iface");
        let token = if resource["explicit"] == json!(true) {
            KindToken::ExplicitState
        } else {
            KindToken::State
        };
        let own: Addr = r["target"]
            .as_str()
            .expect("target")
            .parse()
            .expect("an address");
        let req = &r["requirement"];
        let bindings: Vec<String> = req["bindings"]
            .as_array()
            .expect("bindings")
            .iter()
            .map(|b| b.as_str().expect("a binding").to_owned())
            .collect();
        let params: BTreeMap<String, String> = req["params"]
            .as_object()
            .expect("params")
            .iter()
            .map(|(k, v)| (k.clone(), v.as_str().expect("a binding").to_owned()))
            .collect();
        let got = desired::binding(
            &desired::Slice {
                iface: &iface,
                token,
                template: &template,
                targets,
            },
            &desired::Requirement {
                bindings: &bindings,
                params: &params,
                optional: req["optional"] == json!(true),
                documents: documents.len(),
            },
            &own,
        );
        match got {
            desired::Binding::Bound { key } => {
                assert_eq!(slice, [key.to_string().as_str()], "{what}");
            }
            desired::Binding::Invalid(why) => {
                let why: Vec<&str> = why.iter().map(|w| w.as_str()).collect();
                assert_eq!(e["binding"], json!(why), "{what}");
                assert!(slice.is_empty(), "{what}");
            }
            desired::Binding::Unbound => panic!("{what}: unbound"),
        }
    }
}

/// `desired/conformance/bindings.json`: a desired resource, its author's
/// interface, the target's address and its requirement → the binding
/// (desired.v1 §2.3).
#[test]
fn desired_bindings() {
    use zenkey_model::grammar::{Addr, IfaceId};
    let path = profiles().join("desired/conformance/bindings.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let (kind, template, params, ann) = desired_resource(&case["resource"]);
        let decl = desired::declaration(kind, &template, &params, &ann);
        let targets = decl.targets().expect("a declared resource");
        let iface: IfaceId = case["iface"]
            .as_str()
            .expect("iface")
            .parse()
            .expect("an interface id");
        let token = if case["resource"]["explicit"] == json!(true) {
            KindToken::ExplicitState
        } else {
            KindToken::State
        };
        let own: Addr = case["target"]
            .as_str()
            .expect("target")
            .parse()
            .expect("an address");
        let req = &case["requirement"];
        let bindings: Vec<String> = req["bindings"]
            .as_array()
            .expect("bindings")
            .iter()
            .map(|b| b.as_str().expect("a binding").to_owned())
            .collect();
        let params: BTreeMap<String, String> = req["params"]
            .as_object()
            .expect("params")
            .iter()
            .map(|(k, v)| {
                (
                    k.clone(),
                    v.as_str().expect("a parameter binding").to_owned(),
                )
            })
            .collect();
        let slice = desired::Slice {
            iface: &iface,
            token,
            template: &template,
            targets,
        };
        // The other desired resources of the author's declaration the
        // requirement names (text 0.6, F-218).
        let also = case["also"].as_array().map_or(0, |a| {
            a.iter()
                .filter(|r| {
                    let (kind, template, params, ann) = desired_resource(r);
                    desired::declaration(kind, &template, &params, &ann)
                        != desired::Declaration::NotThisProfiles
                })
                .count()
        });
        let requirement = desired::Requirement {
            bindings: &bindings,
            params: &params,
            optional: req["optional"] == json!(true),
            documents: 1 + also,
        };
        let b = desired::binding(&slice, &requirement, &own);
        let got = match &b {
            desired::Binding::Unbound => json!({"binding": b.as_str()}),
            desired::Binding::Invalid(p) => json!({
                "binding": b.as_str(),
                "reasons": p.iter().map(|p| p.as_str()).collect::<Vec<_>>(),
            }),
            desired::Binding::Bound { key } => json!({"binding": b.as_str(), "key": key.as_str()}),
        };
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

fn desired_stamp(v: &Value) -> Option<zenkey_model::seed::Stamp> {
    if v.is_null() {
        return None;
    }
    Some(
        zenkey_model::seed::Stamp::parse(
            v["time"].as_u64().expect("time"),
            v["id"].as_str().expect("id"),
        )
        .expect("a stamp"),
    )
}

fn desired_refusal(v: &Value) -> desired::Refusal {
    serde_json::from_value(v.clone()).expect("a refusal")
}

/// The fixture's document type as a bundle (desired.v1 §2.7, text 0.4,
/// F-193): `order.json`'s top-level `schema`, its `$defs.Task` the type a
/// `{"finish": "check"}` judges a document by (core §7.3).
fn desired_check_bundle(schema: &Value) -> (Bundle, Value) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NTH: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "zk2-desired-check-{}-{}",
        std::process::id(),
        NTH.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("a directory");
    std::fs::write(dir.join("check.json"), schema.to_string()).expect("the schema");
    let l = zenkey_model::contract::load_str(
        "[interface]\nname = \"check\"\nmajor = 1\nminor = 0\n\
         [schemas]\njsonschema = [\"check.json\"]\n\
         [resources.doc]\nkind = \"state\"\ntype = \"json:Task\"\n",
        &dir,
        None,
    );
    let b = Bundle::build(&l.contract.unwrap_or_else(|| panic!("{}", l.report)));
    let _ = std::fs::remove_dir_all(&dir);
    let ty = zenkey_model::decode::type_of(&b, "state", "doc", "type")
        .expect("the document's type")
        .clone();
    (b, ty)
}

/// `{"finish": "check"}` (text 0.4, F-193): the running act's document
/// checked against the fixture's type, refused `invalid` at the first
/// violation's pointer, with no detail.
fn desired_checked(check: &(Bundle, Value), document: Option<&Value>) -> desired::Ended {
    let document = document.expect("a check finishes a put whose document the case gives");
    match zenkey_model::validate::validate(&check.0, &check.1, document) {
        Ok(()) => desired::Ended::Done,
        Err(violations) => {
            let mut r = desired::Refusal::new(desired::INVALID);
            r.pointer = Some(violations[0].at.clone());
            desired::Ended::Refused(r)
        }
    }
}

/// `desired/conformance/order.json`: one target's steps → what each does,
/// and its report after the last (desired.v1 §2.6 to §2.10).
#[test]
fn desired_order() {
    let path = profiles().join("desired/conformance/order.json");
    let mut doc = read_json(&path);
    let check = desired_check_bundle(&doc["schema"]);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let key = case["key"].as_str().map(str::to_owned);
        let mut t = desired::Target::new(key.clone());
        let mut steps = Vec::new();
        // The documents of the running act and of the one held waiting,
        // for a `check` finish.
        let (mut running, mut waiting): (Option<Value>, Option<Value>) = (None, None);
        for step in case["steps"].as_array().expect("steps") {
            let token = if let Some(s) = step.get("sample") {
                let sample = desired::Sample {
                    via: match s["from"].as_str().expect("from") {
                        "owner" => desired::Via::Owner,
                        "archive" => desired::Via::Archive,
                        other => panic!("from {other:?}"),
                    },
                    mutation: match s["kind"].as_str().expect("kind") {
                        "put" => desired::Mutation::Put,
                        "delete" => desired::Mutation::Delete,
                        other => panic!("kind {other:?}"),
                    },
                    stamp: desired_stamp(&s["stamp"]),
                    revision: s.get("revision").and_then(Value::as_u64),
                    content: match (
                        s.get("document"),
                        s.get("text").and_then(Value::as_str),
                        s.get("bytes").and_then(Value::as_str),
                    ) {
                        (Some(d), _, _) => Some(desired::Content::of_json(d)),
                        (None, Some(t), _) => {
                            Some(desired::Content::of_payload(t.as_bytes(), true))
                        }
                        (None, None, Some(h)) => Some(desired::Content::of_bytes(&unhex(h))),
                        (None, None, None) => None,
                    },
                };
                let token = t.observe(sample).as_str();
                match token {
                    "act" => running = s.get("document").cloned(),
                    "held" => waiting = s.get("document").cloned(),
                    _ => {}
                }
                token
            } else if let Some(f) = step.get("finish") {
                let ended = if f == "done" {
                    desired::Ended::Done
                } else if f == "check" {
                    desired_checked(&check, running.as_ref())
                } else if let Some(r) = f.get("refused") {
                    desired::Ended::Refused(desired_refusal(r))
                } else if let Some(r) = f.get("failed") {
                    desired::Ended::Failed(desired_refusal(r))
                } else {
                    panic!("finish {f}")
                };
                let token = t.finish(ended).as_str();
                if token == "act" {
                    running = waiting.take();
                }
                token
            } else if step.get("call").is_some() {
                t.call();
                "called"
            } else if step.get("restart").is_some() {
                t = desired::Target::new(key.clone());
                "restarted"
            } else {
                panic!("step {step}")
            };
            steps.push(token);
        }
        let got = json!({"steps": steps, "report": t.report().to_json()});
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// A report as a reader reads one: from its text, or from its decoded
/// JSON.
fn desired_report(case: &Value) -> Result<desired::Report, desired::Unreadable> {
    match case.get("text").and_then(Value::as_str) {
        Some(t) => desired::decode(t.as_bytes()),
        None => desired::Report::from_json(&case["document"]),
    }
}

/// `desired/conformance/reports.json`: a report → whether it reads, and
/// its findings (desired.v1 §2.4, §2.10).
#[test]
fn desired_reports() {
    let path = profiles().join("desired/conformance/reports.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let got = match desired_report(case) {
            Ok(r) => json!({
                "readable": true,
                "errors": r.check().iter().map(|f| f.as_str()).collect::<Vec<_>>(),
            }),
            Err(u) => json!({"readable": false, "errors": [u.as_str()]}),
        };
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

fn desired_seen(v: &Value) -> desired::Seen {
    match v.as_str().expect("presence") {
        "present" => desired::Seen::Present,
        "absent" => desired::Seen::Absent,
        "incomplete" => desired::Seen::Incomplete,
        "across_face" => desired::Seen::AcrossFace,
        other => panic!("presence {other:?}"),
    }
}

fn desired_judged(j: desired::Judged) -> Value {
    json!({"answer": j.answer.as_str(), "reason": j.reason.as_str()})
}

/// `desired/conformance/conclusions.json`: one reading of a target's role
/// and its author's document → §5's four questions (desired.v1 §2.17).
#[test]
fn desired_conclusions() {
    let path = profiles().join("desired/conformance/conclusions.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let t = &case["reading"]["target"];
        let a = &case["reading"]["author"];
        let report = match &t["report"] {
            Value::Null => None,
            Value::String(s) if s == "undecodable" => Some(Err(())),
            r => Some(desired::Report::from_json(&r["document"]).map_err(|_| ())),
        };
        let listing = |d: &Value| match d {
            Value::Null => None,
            d if d["lists"] == json!(false) => Some(desired::Listing::NotListed),
            d => Some(desired::Listing::Listed {
                bound: d["bound"] == json!(true),
            }),
        };
        let target = desired::TargetReading {
            presence: desired_seen(&t["presence"]),
            descriptor: listing(&t["descriptor"]),
            deployment: listing(&t["deployment"]),
            report: match &report {
                None => desired::ReportRead::NotRead,
                Some(Err(())) => desired::ReportRead::Unreadable,
                Some(Ok(r)) => desired::ReportRead::Read(r),
            },
            freshness: match t["report_freshness"].as_str().expect("report_freshness") {
                "fresh" => freshness::Verdict::Fresh,
                "stale" => freshness::Verdict::Stale,
                "unobservable" => freshness::Verdict::Unobservable,
                "not_asked" => freshness::Verdict::NotAsked,
                other => panic!("report_freshness {other:?}"),
            },
        };
        let author = desired::AuthorReading {
            presence: desired_seen(&a["presence"]),
            current: match &a["current"] {
                Value::Null => desired::Current::NotRead,
                Value::String(s) if s == "incomplete" => desired::Current::Incomplete,
                Value::String(s) if s == "silent" => desired::Current::Silent,
                c => match (c.get("put"), c.get("delete")) {
                    (Some(s), _) => desired::Current::Put(desired_stamp(s).expect("a stamp")),
                    (_, Some(s)) => desired::Current::Delete(desired_stamp(s).expect("a stamp")),
                    _ => panic!("current {c}"),
                },
            },
        };
        let got = json!({
            "converged": desired_judged(desired::converged(&target, &author)),
            "refused": desired_judged(desired::refused(&target)),
            "last_known": desired_judged(desired::last_known(&target)),
            "in_force": desired_judged(desired::in_force(&target)),
        });
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

// --- redundancy.v1 (#841, RA) ----------------------------------------------------
//
// The expectations were written by an independent transcription of the text
// (the RA chunk's), so these runners check them; a bless claims the reference
// and the text agree.

fn rd_id(v: &Value) -> zenkey_model::grammar::InstanceId {
    v.as_str()
        .expect("an id")
        .parse()
        .expect("16 lowercase hex digits")
}

fn rd_read(v: &Value) -> redundancy::Read {
    redundancy::Read {
        complete: v["complete"].as_bool().expect("complete"),
        instances: v["instances"]
            .as_array()
            .expect("instances")
            .iter()
            .map(|i| redundancy::Seen {
                id: rd_id(&i["id"]),
                token: i["token"].as_bool().expect("token"),
                descriptor: match i["descriptor"].as_str().expect("descriptor") {
                    "unread" => redundancy::Listing::Unread,
                    "not_listed" => redundancy::Listing::NotListed,
                    "standby" => redundancy::Listing::Listed { standby: true },
                    "serving" => redundancy::Listing::Listed { standby: false },
                    other => panic!("descriptor {other:?}"),
                },
            })
            .collect(),
    }
}

fn rd_election(v: &Value) -> redundancy::Election {
    match v.as_str().unwrap_or("claim") {
        "claim" => redundancy::Election::Claim,
        "external" => redundancy::Election::External,
        other => panic!("election {other:?}"),
    }
}

fn rd_why(why: &redundancy::Why, mut out: Value) -> Value {
    out["why"] = json!(why.as_str());
    if let Some(i) = why.instance() {
        out["instance"] = json!(i.as_str());
    }
    out
}

/// `redundancy/conformance/declarations.json`: a contract's `uses`, its
/// own annotations and its resources', and the tokenless set → the
/// declaration (redundancy.v1 §2.2).
#[test]
fn redundancy_declarations() {
    let path = profiles().join("redundancy/conformance/declarations.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let uses: Vec<zenkey_model::grammar::IfaceId> = case["contract"]["uses"]
            .as_array()
            .expect("uses")
            .iter()
            .map(|u| {
                u.as_str()
                    .expect("a profile")
                    .parse()
                    .expect("a profile id")
            })
            .collect();
        let anns: Vec<BTreeMap<String, Value>> = case["contract"]["resources"]
            .as_array()
            .expect("resources")
            .iter()
            .map(|r| annotations(&r["annotations"]))
            .collect();
        let own = case["contract"]
            .get("annotations")
            .and_then(|a| a.get(redundancy::ELECTION));
        let d = redundancy::declaration(&uses, own, &anns, case["tokenless"] == json!(true));
        let got = match &d {
            redundancy::Declaration::Governed(e) => {
                json!({"declaration": d.as_str(), "election": e.as_str()})
            }
            redundancy::Declaration::Invalid(r) => json!({
                "declaration": d.as_str(),
                "reasons": r.iter().map(|r| r.as_str()).collect::<Vec<_>>(),
            }),
            redundancy::Declaration::NotGoverned => json!({"declaration": d.as_str()}),
        };
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `redundancy/conformance/elections.json`: one read of the address, from
/// one instance's view → what it does (redundancy.v1 §2.5, §2.11).
#[test]
fn redundancy_elections() {
    let path = profiles().join("redundancy/conformance/elections.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let own = rd_id(&case["own"]);
        let read = rd_read(&case["read"]);
        let decision = match rd_election(&case["election"]) {
            redundancy::Election::Claim => redundancy::elect(&own, &read),
            redundancy::Election::External => redundancy::elect_external(&own, &read),
        };
        let got = match &decision {
            redundancy::Decision::TakeOver => json!({"decision": decision.as_str()}),
            redundancy::Decision::StandBy(why) => {
                rd_why(why, json!({"decision": decision.as_str()}))
            }
        };
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `redundancy/conformance/heals.json`: an incumbent and the holders of two
/// reads a grace apart → whether it steps down (redundancy.v1 §2.9).
#[test]
fn redundancy_heals() {
    let path = profiles().join("redundancy/conformance/heals.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let holders = |v: &Value| -> Vec<zenkey_model::grammar::InstanceId> {
            v["holders"]
                .as_array()
                .expect("holders")
                .iter()
                .map(rd_id)
                .collect()
        };
        let got = match redundancy::heal(
            &rd_id(&case["own"]),
            rd_election(&case["election"]),
            &holders(&case["first"]),
            &holders(&case["second"]),
        ) {
            redundancy::Heal::StepDown(low) => json!({"step_down": true, "lower": low.as_str()}),
            redundancy::Heal::Stay(why) => json!({"step_down": false, "why": why.as_str()}),
        };
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `redundancy/conformance/polls.json`: a poll's reads in order, each
/// compared with the last's → its appearances and withdrawals
/// (redundancy.v1 §2.7; text 0.3, F-215).
#[test]
fn redundancy_polls() {
    let path = profiles().join("redundancy/conformance/polls.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let mut last = BTreeSet::new();
        let mut got = Vec::new();
        for read in case["reads"].as_array().expect("reads") {
            let holders: BTreeSet<zenkey_model::grammar::InstanceId> = read["holders"]
                .as_array()
                .expect("holders")
                .iter()
                .map(rd_id)
                .collect();
            let p = redundancy::poll(&last, read["complete"] == json!(true), &holders);
            let ids = |v: &[zenkey_model::grammar::InstanceId]| -> Vec<String> {
                v.iter().map(|i| i.as_str().to_owned()).collect()
            };
            got.push(json!({"appeared": ids(&p.appeared), "withdrawn": ids(&p.withdrawn)}));
            last = p.next;
        }
        let what = format!("{}", case["note"]);
        expect(case, json!(got), &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `redundancy/conformance/descriptors.json`: one interface entry and the
/// interface's governance → its mark and the findings (redundancy.v1 §2.4,
/// §2.14; core §3.3).
#[test]
fn redundancy_descriptors() {
    let path = profiles().join("redundancy/conformance/descriptors.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let governance =
            redundancy::Governance::parse(case["governance"].as_str().expect("governance"))
                .expect("a governance");
        let m = redundancy::read_mark(&case["entry"], governance);
        let got = json!({
            "mark": m.mark.map(redundancy::Mark::as_str),
            "findings": m.findings.iter().map(|f| f.as_str()).collect::<Vec<_>>(),
        });
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

fn rd_step(step: &redundancy::Step) -> Value {
    let base = json!({"step": step.as_str()});
    match step {
        redundancy::Step::StandBy { why, retry } => {
            let mut v = rd_why(why, base);
            v["retry"] = json!(retry);
            v
        }
        redundancy::Step::StepDown(why) => {
            let mut v = base;
            v["why"] = json!(why.as_str());
            if let redundancy::StepDownWhy::LowerHolder(i) = why {
                v["instance"] = json!(i.as_str());
            }
            v
        }
        _ => base,
    }
}

/// `redundancy/conformance/lifecycle.json`: one candidate's events → the
/// step each returns, and its role after the last (redundancy.v1 §2.5 to
/// §2.11).
#[test]
fn redundancy_lifecycle() {
    let path = profiles().join("redundancy/conformance/lifecycle.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let mut e = redundancy::Elector::new(rd_id(&case["own"]), rd_election(&case["election"]));
        let mut steps = Vec::new();
        for event in case["events"].as_array().expect("events") {
            let step = match event {
                Value::String(s) if s == "start" => e.start(),
                Value::String(s) if s == "finish" => e.finish(),
                Value::String(s) if s == "withdrawn" => e.observe(redundancy::Event::Withdrawn),
                Value::String(s) if s == "timer" => e.observe(redundancy::Event::Timer),
                ev if ev.get("read").is_some() => {
                    e.observe(redundancy::Event::Read(rd_read(&ev["read"])))
                }
                ev if ev.get("appeared").is_some() => {
                    e.observe(redundancy::Event::Appeared(rd_id(&ev["appeared"])))
                }
                ev if ev.get("lock").is_some() => e.observe(redundancy::Event::Lock(
                    ev["lock"].as_bool().expect("a lock"),
                )),
                ev if ev.get("reminted").is_some() => {
                    e.observe(redundancy::Event::Reminted(rd_id(&ev["reminted"])))
                }
                other => panic!("event {other}"),
            };
            steps.push(rd_step(&step));
        }
        let got = json!({"steps": steps, "role": e.role().as_str()});
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

fn rd_judged(j: redundancy::Judged) -> Value {
    json!({"answer": j.answer.as_str(), "reason": j.reason.as_str()})
}

/// `redundancy/conformance/conclusions.json`: a tool's two reads of an
/// address → §5's four questions (redundancy.v1 §2.15).
#[test]
fn redundancy_conclusions() {
    let path = profiles().join("redundancy/conformance/conclusions.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let r = &case["reading"];
        let reading = redundancy::Reading {
            across_face: r["across_face"] == json!(true),
            governance: redundancy::Governance::parse(
                r["governance"].as_str().expect("governance"),
            )
            .expect("a governance"),
            first: rd_read(&r["first"]),
            second: rd_read(&r["second"]),
        };
        let ids: std::collections::BTreeSet<String> = reading
            .first
            .instances
            .iter()
            .chain(&reading.second.instances)
            .map(|s| s.id.as_str().to_owned())
            .collect();
        let twins: serde_json::Map<String, Value> = ids
            .iter()
            .map(|id| {
                let x = rd_id(&json!(id));
                (id.clone(), rd_judged(redundancy::twin(&reading, &x)))
            })
            .collect();
        let (sb, count) = redundancy::standbys(&reading);
        let mut standbys = rd_judged(sb);
        standbys["count"] = json!(count.count);
        standbys["exact"] = json!(count.exact);
        let got = json!({
            "one_incumbent": rd_judged(redundancy::one_incumbent(&reading)),
            "vacancy": rd_judged(redundancy::vacancy(&reading)),
            "standbys": standbys,
            "twins": twins,
        });
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// The adopters' singletons read as governed under `claim`, and the
/// scenarios' contracts as `claim` and `external` (redundancy.v1 §2.2,
/// Appendix B; #841's "done when").
#[test]
fn redundancy_examples_are_governed() {
    use zenkey_model::contract::load_path;
    let root = repo_root();
    for (file, election) in [
        (
            "examples/zk2/zensight/zs.catalog.v1.toml",
            redundancy::Election::Claim,
        ),
        (
            "examples/zk2/zensight/zs.desired.v1.toml",
            redundancy::Election::Claim,
        ),
        (
            "zenkey/tests/contracts/ledger.v1.toml",
            redundancy::Election::Claim,
        ),
        (
            "zenkey/tests/contracts/valve.v1.toml",
            redundancy::Election::External,
        ),
    ] {
        let l = load_path(&root.join(file));
        assert!(l.report.0.is_empty(), "{file}:\n{}", l.report);
        let c = l.contract.expect("a contract");
        assert!(redundancy::is_governed(&c), "{file}");
        assert_eq!(
            redundancy::declaration_of(&c, false),
            redundancy::Declaration::Governed(election),
            "{file}"
        );
        assert_eq!(
            redundancy::declaration_of(&c, true),
            redundancy::Declaration::Invalid(vec![redundancy::Invalid::Tokenless]),
            "{file}: a governed interface is never tokenless"
        );
    }
    // A contract that is not governed is not this profile's.
    let l = load_path(&root.join("examples/zk2/tcgui/tc.netif.v1.toml"));
    let c = l.contract.expect("a contract");
    assert!(!redundancy::is_governed(&c));
    assert_eq!(
        redundancy::declaration_of(&c, true),
        redundancy::Declaration::NotGoverned
    );
}

// --- timing.v1 ---------------------------------------------------------------------

/// Milliseconds, exact to the nanosecond, as `timing/conformance/` writes
/// them.
fn ms_nanos(v: &Value) -> i128 {
    (v.as_f64().expect("milliseconds") * 1e6).round() as i128
}

fn tm_mono(v: &Value) -> Mono {
    Mono::from_nanos(u64::try_from(ms_nanos(v)).expect("an instant"))
}

fn tm_duration(v: &Value) -> Duration {
    Duration::from_nanos(u64::try_from(ms_nanos(v)).expect("a duration"))
}

/// A duration as the fixtures write it: whole milliseconds as an integer.
fn tm_ms(d: Duration) -> Value {
    let ns = d.as_nanos();
    if ns.is_multiple_of(1_000_000) {
        json!(u64::try_from(ns / 1_000_000).expect("fits"))
    } else {
        json!(ns as f64 / 1e6)
    }
}

/// A resource as `timing/conformance/` writes it: its kind, and its
/// annotations, given or merged from its layers (core §9.3).
fn tm_resource(r: &Value) -> (Kind, BTreeMap<String, Value>) {
    let kind = match r["kind"].as_str().expect("kind") {
        "stream" => Kind::Stream,
        "state" => Kind::State,
        "event" => Kind::Event,
        "operation" => Kind::Operation,
        other => panic!("kind {other:?}"),
    };
    let annotations = match r.get("layers") {
        Some(l) => {
            let mut m = BTreeMap::new();
            for layer in ["defaults", "kind_defaults", "resource"] {
                m.extend(annotations(&l[layer]));
            }
            m
        }
        None => annotations(&r["annotations"]),
    };
    (kind, annotations)
}

fn tm_declaration_json(d: &timing::Declaration) -> Value {
    match d {
        timing::Declaration::Declared(x) => json!({
            "declaration": d.as_str(),
            "period_ms": x.period.map(tm_ms),
            "deadline_ms": x.deadline.map(tm_ms),
            "lifespan_ms": x.lifespan.map(tm_ms),
            "below_period": x.below_period(),
        }),
        timing::Declaration::Invalid(r) => json!({
            "declaration": d.as_str(),
            "reasons": r.iter().map(|r| r.as_str()).collect::<Vec<_>>(),
        }),
        timing::Declaration::Ignored | timing::Declaration::NotThisProfiles => {
            json!({"declaration": d.as_str()})
        }
    }
}

/// `timing/conformance/declarations.json`: a resolved resource, or a
/// requirement, → its declaration (timing.v1 §2.2, §2.3, §2.5).
#[test]
fn timing_declarations() {
    let path = profiles().join("timing/conformance/declarations.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let d = if let Some(req) = case.get("requirement") {
            timing::requirement_declaration(&annotations(&req["annotations"]))
        } else {
            let (kind, ann) = tm_resource(&case["resource"]);
            timing::declaration(kind, &ann)
        };
        let what = format!("{}", case["note"]);
        expect(case, tm_declaration_json(&d), &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

fn tm_report_json(r: &timing::Report) -> Value {
    let at = tm_ms(r.at().since_origin());
    match r {
        timing::Report::Missed {
            member,
            due,
            by,
            owner,
            ..
        } => json!({
            "at_ms": at, "event": r.as_str(), "member": member,
            "due_ms": tm_ms(due.since_origin()), "by_ms": tm_ms(by.since_origin()),
            "owner": owner.as_str(),
        }),
        timing::Report::Ended { member, reason, .. } => json!({
            "at_ms": at, "event": r.as_str(), "member": member, "reason": reason.as_str(),
        }),
        timing::Report::Met { member, .. } | timing::Report::BeyondBound { member, .. } => {
            json!({"at_ms": at, "event": r.as_str(), "member": member})
        }
    }
}

/// `timing/conformance/deadlines.json`: one reader's deadline tracker over a
/// timeline of events → its reports, the members it holds, and when a miss
/// is next due (timing.v1 §2.5).
#[test]
fn timing_deadlines() {
    let path = profiles().join("timing/conformance/deadlines.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let known: Vec<String> = case["known"]
            .as_array()
            .expect("known")
            .iter()
            .map(|m| m.as_str().expect("a member").to_owned())
            .collect();
        let bound = case["bound"].as_u64();
        // A resource in place of a deadline: its tracker, or none (text 0.2,
        // F-259).
        let tracker = match case.get("resource") {
            Some(r) => {
                let (kind, ann) = tm_resource(r);
                timing::tracker_for(kind, &timing::declaration(kind, &ann), bound, known)
            }
            None => Some(timing::Tracker::new(
                tm_duration(&case["deadline_ms"]),
                bound,
                known,
            )),
        };
        let epoch = case["epoch"] == json!(true);
        let Some(mut t) = tracker.map(|t| if epoch { t.with_epoch() } else { t }) else {
            let got = json!({
                "transitions": [],
                "held": [],
                "next_due_ms": null,
                "tracker": false,
            });
            let what = format!("{}", case["note"]);
            expect(case, got, &what);
            continue;
        };
        let mut reports = Vec::new();
        // A tool's window, when the case ends one (text 0.5, F-278, F-280):
        // how long each member was held in it.
        let mut holding = timing::Holding::new();
        let mut window_end = None;
        let events = case["events"].as_array().expect("events");
        for (n, e) in events.iter().enumerate() {
            let at = tm_mono(&e["at_ms"]);
            let member = e["member"].as_str().unwrap_or_default();
            let event = match e["event"].as_str().expect("event") {
                "end" => {
                    assert_eq!(
                        n + 1,
                        events.len(),
                        "end is the last event: {}",
                        case["note"]
                    );
                    window_end = Some(at);
                    timing::Event::Tick
                }
                "start" => timing::Event::Start,
                "arrival" => timing::Event::Arrival {
                    member,
                    expired: e["expired"] == json!(true),
                },
                "owner" => timing::Event::Owner(
                    timing::OwnerState::parse(e["state"].as_str().expect("state"))
                        .expect("a state"),
                ),
                "member_seen" => timing::Event::MemberSeen(member),
                "member_gone" => timing::Event::MemberGone(member),
                "tick" => timing::Event::Tick,
                other => panic!("event {other:?}"),
            };
            let made = t.observe(at, event);
            holding.observe(&t, event, &made, at);
            reports.extend(made);
        }
        let mut got = json!({
            "transitions": reports.iter().map(tm_report_json).collect::<Vec<_>>(),
            "held": t.held().collect::<Vec<_>>(),
            "next_due_ms": t.next_due().map(|m| tm_ms(m.since_origin())),
        });
        if case.get("resource").is_some() {
            got["tracker"] = json!(true);
        }
        if let Some(end) = window_end {
            holding.close(end);
            got["held_ms"] = holding
                .spans()
                .map(|(m, s)| (m.to_owned(), tm_ms(s.held_to(end))))
                .collect::<serde_json::Map<_, _>>()
                .into();
        }
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

fn tm_sample_json(s: timing::Sample) -> Value {
    json!({"verdict": s.verdict.as_str(), "reason": s.reason.as_str()})
}

/// `timing/conformance/lifespans.json`: one reader's samples of a member in
/// one reading → each sample's lifespan (timing.v1 §2.6).
#[test]
fn timing_lifespans() {
    let path = profiles().join("timing/conformance/lifespans.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let (kind, ann) = tm_resource(&case["resource"]);
        let d = timing::declaration(kind, &ann);
        let epsilon = case["epsilon_ms"]
            .as_f64()
            .map(|_| tm_duration(&case["epsilon_ms"]));
        let owners: Vec<u128> = case["owners"]
            .as_array()
            .expect("owners")
            .iter()
            .filter_map(|o| timing::zid_value(o.as_str().expect("a zid")))
            .collect();
        let mut r = timing::LifespanReader::new(kind, &d, epsilon, owners);
        let got: Vec<Value> = case["samples"]
            .as_array()
            .expect("samples")
            .iter()
            .map(|s| {
                let stamp = match &s["stamp"] {
                    Value::Null => None,
                    st => {
                        let ns = ms_nanos(&st["age_ms"]);
                        let d = Duration::from_nanos(u64::try_from(ns.unsigned_abs()).unwrap());
                        Some(timing::Stamped {
                            age: if ns < 0 {
                                StampAge::ahead(d)
                            } else {
                                StampAge::behind(d)
                            },
                            id: timing::zid_value(st["id"].as_str().expect("an id"))
                                .expect("a zid"),
                        })
                    }
                };
                tm_sample_json(r.judge(stamp))
            })
            .collect();
        let what = format!("{}", case["note"]);
        expect(case, json!(got), &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `timing/conformance/periods.json`: one member's arrivals over a window →
/// its period (timing.v1 §2.7).
#[test]
fn timing_periods() {
    let path = profiles().join("timing/conformance/periods.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let arrivals: Vec<Mono> = case["arrivals_ms"]
            .as_array()
            .expect("arrivals_ms")
            .iter()
            .map(tm_mono)
            .collect();
        let ended = (!case["ended_ms"].is_null()).then(|| tm_mono(&case["ended_ms"]));
        let p = timing::period_window(
            tm_duration(&case["period_ms"]),
            tm_mono(&case["window"]["from_ms"]),
            tm_mono(&case["window"]["to_ms"]),
            case["known"] == json!(true),
            ended,
            &arrivals,
        );
        let got = json!({
            "verdict": p.verdict.as_str(),
            "arrivals": p.arrivals,
            "span_ms": p.span.map(tm_ms),
        });
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

fn tm_answer(s: &str) -> timing::Answer {
    match s {
        "yes" => timing::Answer::Yes,
        "no" => timing::Answer::No,
        "unobservable" => timing::Answer::Unobservable,
        "not_asked" => timing::Answer::NotAsked,
        "not_this_profiles" => timing::Answer::NotThisProfiles,
        other => panic!("answer {other:?}"),
    }
}

fn tm_judged(j: timing::Judged) -> Value {
    json!({"answer": j.answer.as_str(), "reason": j.reason.as_str()})
}

/// `timing/conformance/conclusions.json`: a tool's reading of one member
/// over one window → §5's three questions (timing.v1 §2.7, §5).
#[test]
fn timing_conclusions() {
    let path = profiles().join("timing/conformance/conclusions.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        // §5's roll-up, read by the question's finding (text 0.2, F-264);
        // with each member's key and reason, its first member's reason
        // (text 0.5, F-279).
        if let Some(r) = case.get("rollup") {
            let q = timing::Question::parse(r["question"].as_str().expect("question"))
                .expect("a question");
            let got = if let Some(members) = r.get("members") {
                let members: Vec<(String, timing::Answer, timing::Reason)> = members
                    .as_array()
                    .expect("members")
                    .iter()
                    .map(|m| {
                        (
                            m["key"].as_str().expect("a key").to_owned(),
                            tm_answer(m["answer"].as_str().expect("an answer")),
                            timing::Reason::parse(m["reason"].as_str().expect("a reason"))
                                .expect("a reason"),
                        )
                    })
                    .collect();
                let (answer, first) = timing::roll_up_first(q, members);
                json!({
                    "answer": answer.as_str(),
                    "reason": first.map(|(_, r)| r.as_str()),
                })
            } else {
                let answers: Vec<timing::Answer> = r["answers"]
                    .as_array()
                    .expect("answers")
                    .iter()
                    .map(|a| tm_answer(a.as_str().expect("an answer")))
                    .collect();
                json!({"answer": timing::roll_up(q, answers).as_str()})
            };
            let what = format!("{}", case["note"]);
            expect(case, got, &what);
            continue;
        }
        let (kind, ann) = tm_resource(&case["resource"]);
        let d = timing::declaration(kind, &ann);
        let r = &case["reading"];
        let w = timing::Window {
            across_face: r["across_face"] == json!(true),
            lost: r["lost"] == json!(true),
            owner_present: r["owner_present"] == json!(true),
        };
        let dl = &r["deadline"];
        let count = |v: &Value| u32::try_from(v.as_u64().expect("a count")).expect("fits");
        let account = timing::DeadlineAccount {
            held: tm_duration(&dl["held_ms"]),
            missed_present: count(&dl["missed_present"]),
            missed_not_present: count(&dl["missed_not_present"]),
            ended: dl["ended"] == json!(true),
        };
        let period =
            timing::PeriodVerdict::parse(r["period"].as_str().expect("period")).expect("a verdict");
        let samples: Vec<timing::Sample> = r["lifespan"]
            .as_array()
            .expect("lifespan")
            .iter()
            .map(|s| timing::Sample {
                verdict: timing::SampleVerdict::parse(s["verdict"].as_str().expect("verdict"))
                    .expect("a verdict"),
                reason: timing::Reason::parse(s["reason"].as_str().expect("reason"))
                    .expect("a reason"),
            })
            .collect();
        let got = json!({
            "deadline": tm_judged(timing::deadline_met(kind, &d, &w, &account)),
            "period": tm_judged(timing::period_kept(kind, &d, &w, period)),
            "lifespan": tm_judged(timing::lifespan_expired(kind, &d, &samples)),
        });
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

// --- arbitration.v1 (#909, BA) ----------------------------------------------------
//
// The expectations were written by an independent transcription of the text
// (the BA chunk's, before this module ran), so these runners check them; a
// bless claims the reference and the text agree.

/// One resource of a revision, as `declarations.json` writes it.
type AbOffer = (KindToken, Template, BTreeMap<String, Value>, bool);

fn ab_ifaces(v: &Value) -> Vec<zenkey_model::grammar::IfaceId> {
    v.as_array()
        .expect("uses")
        .iter()
        .map(|u| {
            u.as_str()
                .expect("a profile")
                .parse()
                .expect("a profile id")
        })
        .collect()
}

fn ab_params(v: &Value) -> BTreeMap<String, String> {
    v.as_object()
        .expect("params")
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().expect("a value").to_owned()))
        .collect()
}

fn ab_addr(v: &Value) -> zenkey_model::grammar::Addr {
    v.as_str()
        .expect("an address")
        .parse()
        .expect("<system>/<service>")
}

fn ab_addr_json(a: Option<&zenkey_model::grammar::Addr>) -> Value {
    a.map_or(Value::Null, |a| json!(a.to_string()))
}

fn ab_invalid(s: &str) -> arbitration::Invalid {
    use arbitration::Invalid as I;
    match s {
        "not_used" => I::NotUsed,
        "manifest_role" => I::ManifestRole,
        "policy_unsupported" => I::PolicyUnsupported,
        "value" => I::Value,
        "cardinality" => I::Cardinality,
        "resource" => I::Resource,
        "no_deadline" => I::NoDeadline,
        "params_unbound" => I::ParamsUnbound,
        other => panic!("reason {other:?}"),
    }
}

fn ab_declaration_json(d: &arbitration::Declaration) -> Value {
    match d {
        arbitration::Declaration::Arbitrated(a) => json!({
            "declaration": d.as_str(),
            "policy": a.policy.as_str(),
            "resource": a.resource(),
            "deadline_ms": u64::try_from(a.deadline.as_millis()).unwrap(),
            "period_ms": a.period.map(|p| u64::try_from(p.as_millis()).unwrap()),
        }),
        arbitration::Declaration::Invalid(why) => json!({
            "declaration": d.as_str(),
            "reasons": why.iter().map(|r| r.as_str()).collect::<Vec<_>>(),
        }),
        _ => json!({"declaration": d.as_str()}),
    }
}

/// `arbitration/conformance/declarations.json`: one role and the revision
/// of its required interface held → its declaration (arbitration.v1 §2.2,
/// §2.3).
#[test]
fn arbitration_declarations() {
    use zenkey_model::authoring::RequireCardinality;
    let path = profiles().join("arbitration/conformance/declarations.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let role = &case["role"];
        let uses =
            (!role["declared_by"].is_null()).then(|| ab_ifaces(&role["declared_by"]["uses"]));
        let resources: Option<Vec<String>> = role["resources"].as_array().map(|a| {
            a.iter()
                .map(|r| r.as_str().expect("a template").to_owned())
                .collect()
        });
        let anns = annotations(&role["annotations"]);
        let r = arbitration::Role {
            declared_by: uses.as_deref(),
            resources: resources.as_deref(),
            cardinality: match role["cardinality"].as_str().expect("cardinality") {
                "many" => RequireCardinality::Many,
                "one" => RequireCardinality::One,
                other => panic!("cardinality {other:?}"),
            },
            annotations: &anns,
        };
        let p = &case["provider"];
        let iface: Option<zenkey_model::grammar::IfaceId> = (!p.is_null()).then(|| {
            p["interface"]
                .as_str()
                .expect("interface")
                .parse()
                .expect("an id")
        });
        let offered: Vec<AbOffer> = p["resources"]
            .as_array()
            .map(|rs| {
                rs.iter()
                    .map(|r| {
                        (
                            link_token(&r["token"]),
                            Template::parse(r["template"].as_str().expect("template"))
                                .expect("a template"),
                            annotations(&r["annotations"]),
                            r.get("frame").and_then(Value::as_bool).unwrap_or(false),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        let rev = iface.as_ref().map(|iface| arbitration::Revision {
            iface,
            resources: offered
                .iter()
                .map(
                    |(token, template, annotations, frame)| arbitration::Offered {
                        token: *token,
                        template,
                        annotations,
                        frame: *frame,
                    },
                )
                .collect(),
        });
        let d = arbitration::declaration(&r, rev.as_ref(), &ab_params(&case["params"]));
        let what = format!("{}", case["note"]);
        expect(case, ab_declaration_json(&d), &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

/// `arbitration/conformance/rankings.json`: a binding and the addresses
/// heard → the providers in rank order (arbitration.v1 §2.4).
#[test]
fn arbitration_rankings() {
    let path = profiles().join("arbitration/conformance/rankings.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let entries: Vec<String> = case["bindings"]
            .as_array()
            .expect("bindings")
            .iter()
            .map(|e| e.as_str().expect("an entry").to_owned())
            .collect();
        let b = arbitration::Binding::parse(&entries).expect("a binding");
        let heard: Vec<zenkey_model::grammar::Addr> = case["heard"]
            .as_array()
            .expect("heard")
            .iter()
            .map(ab_addr)
            .collect();
        let names = |v: Vec<zenkey_model::grammar::Addr>| -> Vec<String> {
            v.iter().map(ToString::to_string).collect()
        };
        let got = json!({
            "ranked": names(b.ranked(&heard)),
            "unbound": names(b.unbound(&heard)),
            "wildcards": b.wildcards(),
            "shadowed": b.shadowed(),
        });
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

fn ab_step(a: &arbitration::Arbiter, s: &arbitration::Step) -> Value {
    let switches: Vec<Value> = s
        .switches
        .iter()
        .map(|w| {
            json!({
                "from": ab_addr_json(w.from.as_ref()),
                "to": ab_addr_json(w.to.as_ref()),
                "cause": w.cause.as_str(),
            })
        })
        .collect();
    let mut v = json!({
        "switches": switches,
        "active": ab_addr_json(a.active()),
        "due": a
            .due()
            .map(|d| u64::try_from(d.since_origin().as_millis()).unwrap()),
    });
    if let Some(o) = s.outcome {
        v["outcome"] = json!(o.as_str());
    }
    if !s.reread.is_empty() {
        v["reread"] = json!(s.reread.iter().map(ToString::to_string).collect::<Vec<_>>());
    }
    v
}

/// `arbitration/conformance/arbitrations.json`: one role's events in order
/// → after each, its switches, its active provider, its due instant, a
/// sample's outcome and the reads again it asks (arbitration.v1 §2.5 to
/// §2.11).
#[test]
fn arbitration_arbitrations() {
    let path = profiles().join("arbitration/conformance/arbitrations.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let r = &case["resource"];
        let declared = arbitration::Arbitrated {
            policy: arbitration::Policy::Priority,
            iface: case["interface"]
                .as_str()
                .expect("interface")
                .parse()
                .expect("an id"),
            token: link_token(&r["token"]),
            template: Template::parse(r["template"].as_str().expect("template"))
                .expect("a template"),
            deadline: Duration::from_millis(case["deadline_ms"].as_u64().expect("deadline_ms")),
            period: None,
        };
        let entries: Vec<String> = case["bindings"]
            .as_array()
            .expect("bindings")
            .iter()
            .map(|e| e.as_str().expect("an entry").to_owned())
            .collect();
        let mut a = arbitration::Arbiter::new(
            &declared,
            arbitration::Binding::parse(&entries).expect("a binding"),
            ab_params(&case["params"]),
        );
        let mut got = Vec::new();
        for e in case["events"].as_array().expect("events") {
            let at = zenkey_model::timing::Mono::after(Duration::from_millis(
                e["at"].as_u64().expect("at"),
            ));
            let step = match e["event"].as_str().expect("event") {
                "start" => a.start(at),
                "sample" => a.observe(
                    at,
                    arbitration::Event::Sample(arbitration::Sample {
                        key: e["key"].as_str().expect("key"),
                        delete: e["delete"] == json!(true),
                        expired: e["expired"] == json!(true),
                        not_incumbent: e["incumbent"] == json!(false),
                    }),
                ),
                "declared" => a.observe(
                    at,
                    arbitration::Event::Declared(e["token"].as_str().expect("token")),
                ),
                "withdrawn" => a.observe(
                    at,
                    arbitration::Event::Withdrawn(e["token"].as_str().expect("token")),
                ),
                // A fixture's read is asked as it is told: no token is
                // heard between the two (observer §3.6).
                "read" => a.observe(
                    at,
                    arbitration::Event::Read {
                        address: ab_addr(&e["address"]),
                        asked: a.ask(),
                        complete: e["complete"].as_bool().expect("complete"),
                        held: e["held"]
                            .as_array()
                            .expect("held")
                            .iter()
                            .map(rd_id)
                            .collect(),
                    },
                ),
                "moved" => a.observe(at, arbitration::Event::Moved),
                "stood" => a.observe(at, arbitration::Event::Stood),
                "tick" => a.observe(at, arbitration::Event::Tick),
                other => panic!("event {other:?}"),
            };
            got.push(ab_step(&a, &step));
        }
        let what = format!("{}", case["note"]);
        expect(case, json!(got), &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

fn ab_held(d: &Value) -> arbitration::Held {
    use arbitration::{Declaration, Held};
    match d["declaration"].as_str().expect("declaration") {
        "no_contract" => Held::NoContract,
        "revisions_disagree" => Held::RevisionsDisagree,
        "not_arbitrated" => Held::Read(Declaration::NotArbitrated),
        "unread" => Held::Read(Declaration::Unread),
        "invalid" => Held::Read(Declaration::Invalid(
            d["reasons"]
                .as_array()
                .expect("reasons")
                .iter()
                .map(|r| ab_invalid(r.as_str().expect("a reason")))
                .collect(),
        )),
        "arbitrated" => {
            let (token, template) = d["resource"]
                .as_str()
                .expect("resource")
                .split_once('/')
                .expect("<token>/<template>");
            Held::Read(Declaration::Arbitrated(arbitration::Arbitrated {
                policy: arbitration::Policy::Priority,
                iface: "steer.v1".parse().expect("an id"),
                token: token.parse().expect("a token"),
                template: Template::parse(template).expect("a template"),
                deadline: Duration::from_millis(d["deadline_ms"].as_u64().expect("deadline_ms")),
                period: d["period_ms"].as_u64().map(Duration::from_millis),
            }))
        }
        other => panic!("declaration {other:?}"),
    }
}

fn ab_judged(j: arbitration::Judged) -> Value {
    json!({"answer": j.answer.as_str(), "reason": j.reason.as_str()})
}

/// `arbitration/conformance/conclusions.json`: a tool's reading of one
/// consumer's role → §5's three questions (arbitration.v1 §2.14).
#[test]
fn arbitration_conclusions() {
    let path = profiles().join("arbitration/conformance/conclusions.json");
    let mut doc = read_json(&path);
    for case in doc["cases"].as_array_mut().expect("cases") {
        let r = &case["reading"];
        // `bindings` null: the tool read no consumer's descriptor (text
        // 0.2, F-272).
        let binding = r["bindings"].as_array().map(|entries| {
            let entries: Vec<&str> = entries
                .iter()
                .map(|e| e.as_str().expect("an entry"))
                .collect();
            arbitration::Binding::parse(&entries).expect("a binding")
        });
        let view = r.get("view").map(|v| arbitration::View {
            listened: Duration::from_millis(v["listened_ms"].as_u64().expect("listened_ms")),
            lost: v["lost"].as_bool().expect("lost"),
            active: (!v["active"].is_null()).then(|| ab_addr(&v["active"])),
        });
        let reading = arbitration::Reading {
            declaration: ab_held(&r["declaration"]),
            binding,
            view,
        };
        let (dj, why) = arbitration::judge_declaration(&reading);
        let mut declaration = ab_judged(dj);
        if !why.is_empty() {
            declaration["reasons"] = json!(why.iter().map(|r| r.as_str()).collect::<Vec<_>>());
        }
        let (sj, provider) = arbitration::judge_selection(&reading);
        let mut selection = ab_judged(sj);
        if let Some(p) = provider {
            selection["provider"] = json!(p.to_string());
        }
        let (bj, wildcards, shadowed) = arbitration::judge_binding(&reading);
        let mut binding = ab_judged(bj);
        binding["wildcards"] = json!(wildcards);
        binding["shadowed"] = json!(shadowed);
        let got = json!({
            "declaration": declaration,
            "selection": selection,
            "binding": binding,
        });
        let what = format!("{}", case["note"]);
        expect(case, got, &what);
    }
    if bless() {
        write_json(&path, &doc);
    }
}

// --- freshness.v2 ---------------------------------------------------------

/// A stamp as `freshness/conformance/apply.json` writes it, `null` none.
fn apply_stamp(v: &Value) -> Option<zenkey_model::wire::Stamp> {
    if v.is_null() {
        return None;
    }
    let run = v["run"].as_u64().expect("run");
    let run = match v["run_width"].as_u64().expect("run_width") {
        16 => zenkey_model::wire::Run::U16(run as u16),
        32 => zenkey_model::wire::Run::U32(run as u32),
        w => panic!("run_width {w}"),
    };
    Some(zenkey_model::wire::Stamp {
        run,
        seq: zenkey_model::wire::Seq::new(v["seq"].as_u64().expect("seq") as u32).expect("a seq"),
    })
}

/// `freshness/conformance/apply.json` (`freshness.v2` §2.5, #978's F3): a
/// subscriber's view over the core's heartbeat layouts, its puts, deletes,
/// reads and heartbeats in order → what each heartbeat confirmed, and the
/// collections due a read, the gap and each key's last confirmation.
/// Since text 0.9 (#1110's H2a) a case with a `catalog` is one provider's
/// views of several interfaces behind its owner heartbeat keys
/// (`freshness::Views`): each owner heartbeat → refused whole, older, or
/// each group's reading, then by layout the collections due a read and
/// those read as lost deliveries, and each key's gap.
/// Written by an independent reading of the text, checked, never blessed.
#[test]
fn freshness_v2_apply() {
    use zenkey_model::freshness::{
        Across, Applied, Catalogs, GroupRead, Last, OwnerApplied, SectionRead, View, Views,
    };
    use zenkey_model::heartbeat::Class;
    let layouts: BTreeMap<String, zenkey_model::heartbeat::Layout> = {
        let doc = read_json(&repo_root().join("spec/conformance/heartbeat/layouts.json"));
        doc["contracts"]
            .as_object()
            .expect("contracts")
            .iter()
            .map(|(name, text)| {
                let loaded = zenkey_model::contract::load_str(
                    text.as_str().expect("text"),
                    &repo_root().join("spec"),
                    None,
                );
                let c = loaded
                    .contract
                    .unwrap_or_else(|| panic!("{name}: {:?}", loaded.report));
                (name.clone(), zenkey_model::heartbeat::Layout::of(&c))
            })
            .collect()
    };
    let doc = read_json(&profiles().join("freshness/conformance/apply.json"));
    let ms = |v: &Value| Mono::after(Duration::from_millis(v.as_u64().expect("at")));
    let hex = |text: &str| -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).expect("hex"))
            .collect()
    };
    let section = |s: SectionRead| match s {
        SectionRead::Confirmed(keys) => json!({"confirmed": keys}),
        other => json!(other.as_str()),
    };
    let sections = |l: &zenkey_model::heartbeat::Layout, read: Vec<SectionRead>| -> Value {
        assert_eq!(l.collections.len(), read.len(), "a reading per collection");
        Value::Object(
            l.collections
                .iter()
                .zip(read)
                .map(|(c, s)| (c.resource(), section(s)))
                .collect(),
        )
    };
    let heartbeat = |l: &zenkey_model::heartbeat::Layout, applied: Applied| match applied {
        Applied::Revision => json!({"revision": true}),
        Applied::Refused(r) => json!({"refused": r.token()}),
        Applied::Older => json!({"older": true}),
        Applied::Read { gap, sections: s } => {
            json!({"read": {"gap": gap, "sections": sections(l, s)}})
        }
    };
    let live_of = |r: &Value| -> Vec<(String, Option<zenkey_model::wire::Stamp>)> {
        r["live"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| {
                (
                    m["key"].as_str().unwrap().to_owned(),
                    apply_stamp(&m["stamp"]),
                )
            })
            .collect()
    };
    // A case's reader across a face whose policy states `clocks_agree =
    // true` (0.15, §2.5 "A late heartbeat"), at one heartbeat's arrival: the
    // step's clock, the deployment epoch 0, the case's delta. `None` for a
    // case with no `across`, whose clocks take no part.
    let across_at = |case: &Value, h: &Value| -> Option<Across> {
        case.get("across").map(|a| Across {
            clock: reader_clock(&h["clock"]),
            epoch: 0,
            tolerance_ms: a["tolerance_ms"].as_u64().expect("tolerance_ms"),
        })
    };
    // A check's `last`: what §2.5's judgement takes as each key's last
    // delivery, read long after every step.
    let far = Mono::after(Duration::from_secs(1_000_000));
    let last_json = |last: Option<Last>| -> Value {
        let at = |age: Duration| (far.since_origin() - age).as_millis() as u64;
        match last {
            None => Value::Null,
            Some(Last::Late) => json!("late"),
            Some(Last::Forgotten) => json!("forgotten"),
            Some(Last::Unconfirmed(age)) => json!({"unconfirmed": at(age)}),
            Some(Last::Put(age)) => json!({"put": at(age)}),
            Some(Last::Delete(age)) => json!({"delete": at(age)}),
        }
    };
    let late_put = |p: &Value| p.get("late").and_then(Value::as_bool).unwrap_or(false);
    let no_time = |p: &Value| {
        p.get("unconfirmed")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    };
    let (mut late_sections, mut late_puts, mut unconfirmed_puts) = (0, 0, 0);
    let count_late = |v: &Value| -> usize {
        fn walk(v: &Value, n: &mut usize) {
            match v {
                Value::String(s) if s == "late" => *n += 1,
                Value::Array(a) => a.iter().for_each(|x| walk(x, n)),
                Value::Object(o) => o.values().for_each(|x| walk(x, n)),
                _ => {}
            }
        }
        let mut n = 0;
        walk(v, &mut n);
        n
    };
    let (mut heartbeats, mut owner_heartbeats) = (0, 0);
    // The heartbeats and the owner heartbeats applied whose time is the
    // ahead time (`freshness.v2` 0.12 §2.5: the time takes no part).
    let (mut ahead, mut owner_ahead) = (0, 0);
    let is_ahead = |v: &View<Mono>| v.owner_time() == Some(zenkey_model::heartbeat::Time::Ahead);
    let cases = doc["cases"].as_array().expect("cases");
    for case in cases {
        let note = case["note"].as_str().expect("note");
        if case.get("catalog").is_some() {
            continue;
        }
        let layout = layouts[case["layout"].as_str().expect("layout")].clone();
        let mut view: View<Mono> = View::new(layout.clone());
        for f in case["follows"].as_array().expect("follows") {
            assert!(view.follow_resource(f.as_str().unwrap()), "{note}: {f}");
        }
        for (i, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let what = format!("{note}, step {i}");
            if let Some(p) = step.get("put") {
                let (key, stamp, at) = (
                    p["key"].as_str().unwrap(),
                    apply_stamp(&p["stamp"]),
                    ms(&step["at"]),
                );
                if late_put(p) {
                    assert!(case.get("across").is_some(), "{what}: late only across");
                    view.put_late(key, stamp, at);
                    late_puts += 1;
                } else if no_time(p) {
                    assert!(case.get("across").is_some(), "{what}: only across");
                    view.put_unconfirmed(key, stamp, at);
                    unconfirmed_puts += 1;
                } else {
                    view.put(key, stamp, at);
                }
            } else if let Some(d) = step.get("delete") {
                view.delete(
                    d["key"].as_str().unwrap(),
                    apply_stamp(&d["stamp"]),
                    ms(&step["at"]),
                );
            } else if let Some(r) = step.get("read") {
                let index = layout
                    .index_of(r["collection"].as_str().unwrap())
                    .expect("a collection");
                let live = live_of(r);
                view.reread(
                    index,
                    live.iter().map(|(k, s)| (k.as_str(), *s)),
                    ms(&r["asked"]),
                    ms(&step["at"]),
                );
            } else if let Some(h) = step.get("heartbeat") {
                let tag = zenkey_model::wire::Tag::new(h["tag"].as_u64().unwrap() as u8).unwrap();
                let stamp = apply_stamp(&h["stamp"]).expect("a heartbeat's stamp");
                let body = hex(h["body"].as_str().unwrap());
                let across = across_at(case, h);
                let got = heartbeat(
                    &layout,
                    view.apply_across(tag, stamp, &body, ms(&step["at"]), across.as_ref()),
                );
                assert_eq!(step["expect"], got, "{what}");
                late_sections += count_late(&got);
                heartbeats += 1;
                ahead += usize::from(is_ahead(&view));
            } else if let Some(c) = step.get("check") {
                let due: Vec<String> = view
                    .reread_due()
                    .into_iter()
                    .map(|i| layout.collections[i].resource())
                    .collect();
                assert_eq!(c["reread_due"], json!(due), "{what}: reread_due");
                assert_eq!(c["gap"], json!(view.gap()), "{what}: gap");
                for (k, at) in c["confirmed"].as_object().unwrap() {
                    let got = view
                        .confirmed(k)
                        .map(|m| m.since_origin().as_millis() as u64);
                    assert_eq!(*at, json!(got), "{what}: {k}'s confirmation");
                }
                for (k, want) in c
                    .get("last")
                    .and_then(Value::as_object)
                    .into_iter()
                    .flatten()
                {
                    assert_eq!(
                        *want,
                        last_json(view.last(k, far)),
                        "{what}: {k}'s last delivery"
                    );
                }
            } else {
                panic!("{what}: an unknown step {step}");
            }
        }
    }
    // §2.5's rule for an owner heartbeat: one provider's views behind its
    // owner heartbeat keys.
    for case in cases {
        let note = case["note"].as_str().expect("note");
        let Some(catalog) = case.get("catalog") else {
            continue;
        };
        // The catalog the owner names, which the subscriber holds: each
        // entry a layout's revision, or a revision that is no layout's.
        let held: Vec<zenkey_model::catalog::Catalog> = catalog
            .as_array()
            .map(|entries| {
                let entries: Vec<Value> = entries
                    .iter()
                    .enumerate()
                    .map(|(i, e)| match e.as_str() {
                        Some(name) => json!({
                            "index": i,
                            "iface": layouts[name].iface.to_string(),
                            "contract": layouts[name].fingerprint.to_string(),
                        }),
                        None => json!({
                            "index": i, "iface": e["iface"], "contract": e["contract"],
                        }),
                    })
                    .collect();
                let text = json!({"format": "zk2-catalog/1", "epoch": 0, "entries": entries});
                zenkey_model::catalog::Catalog::parse(&text.to_string())
                    .unwrap_or_else(|e| panic!("{note}: its catalog: {e}"))
            })
            .into_iter()
            .collect();
        let named = held.first().map(zenkey_model::catalog::Catalog::id);
        assert_eq!(
            catalog.is_null(),
            named.is_none(),
            "{note}: a catalog or null"
        );
        // It holds the revisions of the layouts it follows, and those alone.
        let mut views: Views<Mono> = Views::new();
        for (name, follows) in case["follows"].as_object().expect("follows by layout") {
            let mut view = View::new(layouts[name].clone());
            for f in follows.as_array().expect("follows") {
                assert!(view.follow_resource(f.as_str().unwrap()), "{note}: {f}");
            }
            assert!(views.insert(view).is_none(), "{note}: {name} twice");
        }
        let by_iface: BTreeMap<String, &str> = layouts
            .iter()
            .map(|(name, l)| (l.iface.to_string(), name.as_str()))
            .collect();
        for (i, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let what = format!("{note}, step {i}");
            if let Some(p) = step.get("put") {
                let key = p["key"].as_str().unwrap();
                views.view_of_mut(key).expect("a view").put(
                    key,
                    apply_stamp(&p["stamp"]),
                    ms(&step["at"]),
                );
            } else if let Some(d) = step.get("delete") {
                let key = d["key"].as_str().unwrap();
                views.view_of_mut(key).expect("a view").delete(
                    key,
                    apply_stamp(&d["stamp"]),
                    ms(&step["at"]),
                );
            } else if let Some(r) = step.get("read") {
                let layout = &layouts[r["layout"].as_str().expect("a read's layout")];
                let index = layout
                    .index_of(r["collection"].as_str().unwrap())
                    .expect("a collection");
                let live = live_of(r);
                views.view_mut(&layout.iface).expect("a view").reread(
                    index,
                    live.iter().map(|(k, s)| (k.as_str(), *s)),
                    ms(&r["asked"]),
                    ms(&step["at"]),
                );
            } else if let Some(h) = step.get("heartbeat") {
                let layout = &layouts[h["layout"].as_str().expect("a heartbeat's layout")];
                let tag = zenkey_model::wire::Tag::new(h["tag"].as_u64().unwrap() as u8).unwrap();
                let stamp = apply_stamp(&h["stamp"]).expect("a heartbeat's stamp");
                let body = hex(h["body"].as_str().unwrap());
                let across = across_at(case, h);
                let applied = views.view_mut(&layout.iface).expect("a view").apply_across(
                    tag,
                    stamp,
                    &body,
                    ms(&step["at"]),
                    across.as_ref(),
                );
                assert_eq!(step["expect"], heartbeat(layout, applied), "{what}");
                heartbeats += 1;
            } else if let Some(h) = step.get("owner_heartbeat") {
                let class = Class::from_chunk(h["class"].as_str().unwrap()).expect("a class");
                let tag = zenkey_model::wire::Tag::new(h["tag"].as_u64().unwrap() as u8).unwrap();
                let stamp = apply_stamp(&h["stamp"]).expect("an owner heartbeat's stamp");
                let body = hex(h["body"].as_str().unwrap());
                let across = across_at(case, h);
                let got = match views.apply_owner_across(
                    class,
                    tag,
                    stamp,
                    &body,
                    Catalogs { held: &held, named },
                    ms(&step["at"]),
                    across.as_ref(),
                ) {
                    OwnerApplied::Refused(r) => json!({"refused": r.token()}),
                    OwnerApplied::Older => json!({"older": true}),
                    OwnerApplied::Read { gap, groups } => {
                        let groups: Vec<Value> = groups
                            .into_iter()
                            .map(|g| match g.read {
                                GroupRead::Refused(r) => {
                                    json!({"index": g.index, "refused": r.token()})
                                }
                                GroupRead::NotFollowed => {
                                    json!({"index": g.index, "not_followed": true})
                                }
                                GroupRead::Revision => json!({"index": g.index, "revision": true}),
                                GroupRead::Read(s) => {
                                    let iface = g.iface.expect("a read group's interface");
                                    let l = &layouts[by_iface[&iface.to_string()]];
                                    json!({"index": g.index, "sections": sections(l, s)})
                                }
                            })
                            .collect();
                        json!({"read": {"gap": gap, "groups": groups}})
                    }
                };
                assert_eq!(step["expect"], got, "{what}");
                late_sections += count_late(&got);
                owner_heartbeats += 1;
                owner_ahead += usize::from(views.iter().any(is_ahead));
            } else if let Some(c) = step.get("check") {
                // By layout, a layout with none left out.
                let mut due = serde_json::Map::new();
                let mut gap = serde_json::Map::new();
                for v in views.iter() {
                    let name = by_iface[&v.layout().iface.to_string()];
                    let d: Vec<String> = v
                        .reread_due()
                        .into_iter()
                        .map(|i| v.layout().collections[i].resource())
                        .collect();
                    if !d.is_empty() {
                        due.insert(name.to_owned(), json!(d));
                    }
                    // A key one has been read on: the interface's own.
                    if v.last_heartbeat().is_some() {
                        gap.insert(name.to_owned(), json!(v.gap()));
                    }
                }
                for class in Class::ALL {
                    if let Some(g) = views.gap(class) {
                        gap.insert(class.as_str().to_owned(), json!(g));
                    }
                }
                let mut lost: BTreeMap<&str, Vec<String>> = BTreeMap::new();
                for (iface, i) in views.lost() {
                    let name = by_iface[&iface.to_string()];
                    lost.entry(name)
                        .or_default()
                        .push(layouts[name].collections[i].resource());
                }
                assert_eq!(c["reread_due"], Value::Object(due), "{what}: reread_due");
                assert_eq!(c["gap"], Value::Object(gap), "{what}: gap");
                assert_eq!(c["lost"], json!(lost), "{what}: lost");
                for (k, at) in c["confirmed"].as_object().unwrap() {
                    let got = views
                        .view_of(k)
                        .and_then(|v| v.confirmed(k))
                        .map(|m| m.since_origin().as_millis() as u64);
                    assert_eq!(*at, json!(got), "{what}: {k}'s confirmation");
                }
            } else {
                panic!("{what}: an unknown step {step}");
            }
        }
    }
    // A count that moves is a fixture that moved: the text's 16 cases for a
    // heartbeat and its 23 for an owner heartbeat, five written by hand
    // over bodies the file held (`freshness.v2` 0.11), and the last two an
    // earlier case's first heartbeat with its time alone changed to the
    // ahead time (0.12, #986 Q0): one heartbeat and one owner heartbeat,
    // each read as its source is.
    // Since 0.15 (#1213), 16 more: each an earlier case read by a
    // subscriber across a face whose clocks agree (15 of them), or with a
    // clock that takes no part (1), 6 of them an owner heartbeat's.
    // Since 0.16 (#1213), 3 more across such a face: puts with no time.
    assert_eq!(cases.len(), 58, "apply.json's cases");
    assert_eq!(
        cases.iter().filter(|c| c.get("catalog").is_some()).count(),
        29,
        "the owner heartbeat's cases"
    );
    assert_eq!(
        cases.iter().filter(|c| c.get("across").is_some()).count(),
        18,
        "the cases across a face whose clocks agree"
    );
    assert!(
        late_sections >= 15 && late_puts == 4 && unconfirmed_puts == 7,
        "{late_sections} {late_puts} {unconfirmed_puts}"
    );
    assert!(heartbeats > 0 && owner_heartbeats > 0);
    // One of each since 0.12, and one more of each since 0.15: the same
    // read across a face whose clocks agree, where the ahead time is no
    // instant and so never late.
    assert_eq!(
        (ahead, owner_ahead),
        (2, 2),
        "the heartbeats applied whose time is ahead"
    );
}
