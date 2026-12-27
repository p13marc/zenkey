//! How each report is drawn (#201, layer 1).
//!
//! Pure: no process, no bus, no network. A report value goes in, two strings
//! come out, and both are pinned — the table because a regression there is
//! otherwise invisible to CI, and the ndjson because it is the half users
//! script against.
//!
//! ## The values come from `zenkey-report-fixtures`
//!
//! The same constructors `zenkey-fleet/tests/report_contract.rs` uses. That
//! corpus pins what a report *serializes to*; this one pins how it is *drawn*.
//! Sharing the values is what keeps the two from drifting about what a report
//! is: add a field, and one function breaks, and both corpora re-run against
//! the same thing.
//!
//! ## Two kinds of assertion, and the split is deliberate
//!
//! **Snapshots for layout.** `snapbox`'s inline `str![[…]]`, accepted with
//! `just snapshots`. Captured at a fixed width so they are terminal-
//! independent. A snapshot review is the tax #201 accepted, and layout is what
//! it should be paid for.
//!
//! **Claims for the honesty invariants**, in `emit.rs` and below — the things
//! that must never be waved through by someone hitting "accept" on a diff:
//! that `—` is not an empty cell, that an unasked field is absent rather than
//! null, that a bounded report says what it dropped.

use snapbox::assert_data_eq;
use snapbox::str;
use zenctl::render::{Format, Render, Width, to_string};
use zenkey_report_fixtures as fx;

/// Unbounded, which is both terminal-independent *and* what a real piped
/// table gets: `term_width()` returns `Unbounded` when stdout is not a tty,
/// deliberately, so that `--format table | cat` is byte-stable. A snapshot
/// captured at a guessed column count would be a fact about the guess.
///
/// The squeeze has its own tests in `table.rs`, against a synthetic report,
/// where a fixture's real column widths cannot make them incidental.
const W: Width = Width::Unbounded;

fn table<R: Render>(r: &R) -> String {
    to_string(r, Format::Table, W).expect("render").0
}

fn notes<R: Render>(r: &R) -> String {
    to_string(r, Format::Table, W).expect("render").1
}

fn ndjson<R: Render>(r: &R) -> String {
    to_string(r, Format::Ndjson, W).expect("render").0
}

/// One row kind on the stream, tagged like every family's, and the field an
/// admin document omitted drawn as `—`, never as an agreeing value.
#[test]
fn a_storage_list_tags_its_rows() {
    let out = ndjson(&fx::storage_list());
    let kinds: Vec<String> = out
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| v.get("row").and_then(|r| r.as_str()).map(str::to_string))
        .collect();
    assert_eq!(kinds, ["storage", "storage"]);
    assert_data_eq!(
        table(&fx::storage_list()),
        str![[r#"
configured storages:

  events  @aabbccdd  acme/zk2/*/*/*/events/**
    strip —  ·  volume memory
  plant   @aabbccdd  acme/plant/**
    strip acme/plant  ·  volume fs

"#]]
    );
}

/// zk2's doctor (#612, FJ6): one row per check, every verdict pole spelled
/// apart in every medium — a word and a mark in the table, an `answer` in
/// the row — and the scope it read reaching the machine formats as notes.
/// The fixture has every pole and every count non-zero (tooling guide §7):
/// a renderer that summed two counts, or drew not asked as clean, fails here.
#[test]
fn a_doctor_run_spells_every_verdict_pole_apart_in_every_medium() {
    let report = fx::doctor_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
✗  split-brain (§6)                                finding — 1 subject(s)
    ✗ error: host-a/tc tc.netif.v1 — 2 instances hold its interface token in two presence reads 2.0s apart (3fa9c2d41b7e0012, 3fa9c2d41b7e0013), and at least two expose an exclusive resource
⚠  binding-unsatisfied (§3.2 R5)                   finding — 1 subject(s)
    ⚠ warning: ws-01/tcgui-frontend scenario — its bindings (*/tc) select no provider of tc.scenario.v1 visible to this reader
?  contract-drift (§9.8)                           unobservable — 1 subject(s) unjudged
    ? unjudged tc.netem.v1 eeeeeeeeeeeeeeee 5d1c0a9b2e3f4a6b: not classified: tc.netem.v1 sha256:eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee is unavailable
✗  contract-unavailable (§8.4)                     finding — 1 subject(s)
    ✗ error: tc.netem.v1 sha256:eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee — named by host-b/tc@3fa9c2d41b7e0014; no holder served a bundle that verified (no reply)
✓  descriptor-invalid (§3.3)                       clean — 3 descriptor(s) pass the descriptor check against the contracts they name
✓  token-missing (§8.1)                            clean — 3 instance(s): every token agrees with its descriptor
✓  presence-over-budget (§8.3)                     clean — 9 token(s) visible to this reader in the presence domain; within the budget 10000
✓  storage-on-state (§4.2 S4)                      clean — 1 storage(s) on 2 router(s), none answering on an owner's state keys
✓  archive-unaligned (§4.4)                        clean — no archive.v1 provider visible to this reader: nothing to align
—  state-stamp-foreign (§4.2 S1–S2)                not asked
·  shm-memlock-low (§7.4)                          finding — 1 subject(s)
    · info: this host — RLIMIT_MEMLOCK is 64 KiB, below the 8 MiB floor
✓  admin-unreachable (§4.2)                        clean — 2 router(s) answered `@/*/router`
✓  router-version-skew (App. B)                    clean — 2 router(s), all at 1.10.1
✗  health-failed (health.v1 §2.1)                  finding — 1 subject(s)
    ✗ error: host-b/tc — its status is FAILED, fresh: present, and unable to do its primary job, as its owner says (health.v1 §2.1) — its reason: "netns gone"
✓  health-degraded (health.v1 §2.1)                clean — 1 service(s) implementing health.v1, none at DEGRADED: each fresh status, and the checks it vouches for, read better
?  health-stale (health.v1 §2.4)                   unobservable — 1 subject(s) unjudged
    ? unjudged host-a/tc: its status's freshness could not be read: this reader's clock is not trusted to the HLC delta against the stamping clock (clock_untrusted)
✓  health-inconsistent (health.v1 §2.2)            clean — 1 service(s) implementing health.v1, each fresh status no better than its current checks
⚠  hostid-duplicate (hostid.v1 §2.12)              finding — 1 subject(s)
    ⚠ warning: h-bbd1aa1db10b/sysinfo — in both presence reads 2.0s apart, instances of h-bbd1aa1db10b/sysinfo on a system their descriptors declare minted state 2 session zids: the cause is undecided
—  population-over-bound (§2.7)                    not asked
✗  config-projection (config.v1 §2.19)             finding — 1 subject(s)
    ✗ error: lab/rf0 — in both of two readings 2.0s apart, its status is not its view's projection: an owner keeps the status equal to the view's projection (config.v1 §2.19)
✓  config-overdue (config.v1 §2.11)                clean — 1 service(s) implementing config.v1, none listing a change pending past its deadline by its own clock; 3 present service(s) do not list config.v1, and are not asked
?  config-unpersisted (config.v1 §5)               unobservable — 1 subject(s) unjudged
    ? unjudged lab/rf0: no fresh view: the status carries no class, no writable and no startup value — the view this reader's clock is not trusted to the HLC delta against the stamping clock (unobservable) — the doctor measures no clock: pass --clocks-synced on the deployment's word that this host's clock and the owners' agree (freshness.v1 §2.6)
—  config-desired (config.v1 §2.18)                not asked
✗  alarm-key (alarms.v1 §2.2)                      finding — 1 subject(s)
    ✗ error: zk2/lab/liar/alarms.v1/state/alarms/0000000000000001 — the key is not its document's: the document derives a659f813308ad1da — a phantom of another derivation, of a renamed rule, or an owner that hashed a host-scoped label (alarms.v1 §2.2, §2.9)
?  alarm-stale (alarms.v1 §2.7)                    unobservable — 1 subject(s) unjudged
    ? unjudged zk2/lab/svc/alarms.v1/state/alarms/a659f813308ad1da: this reader's clock is not trusted to the HLC delta against the stamping clock (clock_untrusted); a reply is aged only on the operator's word that the clocks agree (--clocks-synced, freshness.v1 §2.6)
⚠  telemetry-declaration (telemetry.v1 §2.2)       finding — 1 subject(s)
    ⚠ warning: meter.v1 sha256:5d1c stream/level — implemented by lab/meter; its declaration is invalid: the type cannot carry the declared kind (not_a_carrier) — no reader reads its members' kind, conformance or continuity (telemetry.v1 §2.2)
—  telemetry-sample (telemetry.v1 §2.6)            not asked
⚠  desired-refused (desired.v1 §2.7)               finding — 1 subject(s)
    ⚠ warning: lab/worker task — its last act, on 200/a1, was refused: code reach at "/endpoint" (desired.v1 §2.7)
?  desired-behind (desired.v1 §2.17)               unobservable — 1 subject(s) unjudged
    ? unjudged lab/w3 task: its report's observed 100/a1 is earlier than its author lab/author's current version, its put 300/a1, the same id: not yet — how long it has been so cannot be told from one reading without a trusted clock: pass --clocks-synced
✓  desired-last-known (desired.v1 §2.9)            clean — 2 desired.v1 role(s), none running a document read from an archive
✓  redundancy-vacancy (redundancy.v1 §2.15)        clean — 1 interface(s) redundancy.v1 governs, none without an incumbent in both reads 2.0s apart
✓  timing-declaration (timing.v1 §2.2)             clean — 2 timed resource(s) in 1 revision(s) named by descriptors, each declaration one a reader judges
✓  arbitration-declaration (arbitration.v1 §2.14)  clean — 1 arbitrated role(s) of running consumers, each declaration valid and each binding of exact entries, none shadowed
✓  catalog-missing (§8.6)                          clean — 3 running revision(s), each in the catalog it is judged against (catalog 0a90fd61)
✓  first-hop-token (§8.1)                          clean — 1 device(s) the face policy lists, 1 instance(s) of them present, none holding an interface token or a contract queryable that reached this reader (a device face's carve denies both on ingress, link.v2 §2.6)
✓  packed-refused (§7.6)                           clean — 4 packed state value(s) from 1 owner interface(s), each read by its layout under CH's tag
—  state-unconfirmed (freshness.v2 §2.6)           not asked

"#]]
    );

    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let envelope = &lines[0];
    assert_eq!(envelope["report"], "doctor");
    assert_eq!(envelope["scope"]["namespace"], "acme");
    assert!(
        !envelope.as_object().unwrap().contains_key("checks"),
        "checks are rows, not an envelope field"
    );
    let rows = &lines[1..];
    assert_eq!(rows.len(), zenkey_fleet::report::CheckId::ALL.len());
    assert!(rows.iter().all(|r| r["row"] == "check"));
    let answers: std::collections::BTreeSet<&str> = rows
        .iter()
        .map(|r| r["verdict"]["answer"].as_str().expect("an answer"))
        .collect();
    assert_eq!(
        answers,
        [
            "established",
            "not_asked",
            "not_established",
            "unobservable"
        ]
        .into(),
        "four poles, four spellings"
    );
    let not_asked = rows
        .iter()
        .find(|r| r["verdict"]["answer"] == "not_asked")
        .expect("a check not asked");
    assert!(
        not_asked.get("findings").is_none() && not_asked.get("unjudged").is_none(),
        "not asked carries no lists, never empty ones: {not_asked}"
    );
    let said = notes(&report);
    assert!(
        said.contains("3 service(s), 4 instance(s), 9 token(s)"),
        "{said}"
    );
    assert!(
        said.contains("not asked: state-stamp-foreign (pass --deep)"),
        "{said}"
    );
    assert!(
        said.contains("10 finding(s): 5 error(s), 4 warning(s), 1 info"),
        "{said}"
    );
    // The config.v1 checks' scope (#768, CC): what they read, and the cure
    // for the clock.
    assert!(
        said.contains("read config.v1 through `zk2/*/*/config.v1/state/**`, 2 reading(s)"),
        "{said}"
    );

    // The empty scope: a silence note naming it, and no verdict in the
    // summary — never a clean bill.
    let empty = zenkey_fleet::report::DoctorReport {
        unobservable: Some("no zk2 token visible to this reader in namespace \"x\"".into()),
        ..fx::doctor_report()
    };
    let n = notes(&empty);
    assert!(n.contains("no zk2 token visible"), "{n}");
    assert!(n.contains("no verdict on the deployment"), "{n}");
    let envelope: serde_json::Value =
        serde_json::from_str(ndjson(&empty).lines().next().unwrap()).unwrap();
    assert!(
        envelope["notes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|note| note["text"]
                .as_str()
                .unwrap()
                .contains("no zk2 token visible")),
        "the empty scope reaches a script too: {envelope}"
    );
}

/// zk2's `why` (#702): one row per rung, every pole spelled apart in every
/// medium — a mark and a word in the table, an `answer` in the row, the
/// cause only on the rung that established it — and the stop, the verdict
/// and what was asked on the envelope. Between the two fixtures every pole
/// appears; an archive's value is said to be last-known, never current.
#[test]
fn a_why_ladder_spells_every_rung_pole_apart_in_every_medium() {
    let cause = fx::why_report_cause();
    assert_data_eq!(
        table(&cause),
        str![[r#"
why acme/zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0 — a cause, at descriptor
✓  namespace (§1.6)      healthy — the key sits under namespace "acme"
✓  key (§1.1)            healthy — a stream key of host-a/tc, interface tc.netif.v1
✓  presence (§8.1)       healthy — 1 instance(s) of host-a/tc hold their token; 1 hold tc.netif.v1's interface token
✗  descriptor (§3.3)     cause — stream/bandwidth/{ns}/{iface} is unavailable at host-a/tc@3fa9c2d41b7e0012 (config: no bandwidth probe)
—  contract (§8.4)       not asked
—  answer (§2.1)         not asked
—  last-known (§4.2 S6)  not asked

"#]]
    );
    let silent = fx::why_report_silent();
    let mut answers = std::collections::BTreeSet::new();
    for report in [&cause, &silent] {
        let lines: Vec<serde_json::Value> = ndjson(report)
            .lines()
            .map(|l| serde_json::from_str(l).expect("one object per line"))
            .collect();
        let envelope = &lines[0];
        assert_eq!(envelope["report"], "why");
        assert!(envelope.get("rungs").is_none(), "rungs are rows");
        assert!(envelope.get("verdict").is_some() && envelope.get("stopped_at").is_some());
        let rows = &lines[1..];
        assert_eq!(rows.len(), 7, "every rung, asked or not");
        for r in rows {
            assert_eq!(r["row"], "rung");
            let answer = r["verdict"]["answer"].as_str().expect("an answer");
            answers.insert(answer.to_owned());
            assert_eq!(
                r.get("cause").is_some(),
                answer == "established",
                "a cause rides only the rung that established it: {r}"
            );
        }
    }
    assert_eq!(
        answers,
        [
            "established",
            "not_asked",
            "not_established",
            "unobservable"
        ]
        .map(str::to_owned)
        .into(),
        "four poles, four spellings"
    );
    let said = notes(&silent);
    assert!(said.contains("last-known, never current"), "{said}");
    assert!(said.contains("no verdict"), "{said}");
    assert!(notes(&cause).contains("a cause at descriptor"));
}

/// zk2's `check conform` (#703): one row per case, every pole spelled apart
/// in every medium — a mark and a word in the table, an `answer` in the
/// row, `detail` on a violation and on a case not asked — and the run's
/// own judgement on the envelope. The fixture has every pole non-empty.
#[test]
fn a_conform_suite_spells_every_case_pole_apart_in_every_medium() {
    let report = fx::conform_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
conform host-a/tc tc.netif.v1 at sha256:5d1c0a9b2e3f4a6b5d1c0a9b2e3f4a6b5d1c0a9b2e3f4a6b5d1c0a9b2e3f4a6b
✓  contract-served (§8.4)       tc.netif.v1 sha256:5d1c0a9b2e3f4a6b5d1c0a9b2e3f4a6b5d1c0a9b2e3f4a6b5d1c0a9b2e3f4a6b  passed — a holder served the bundle the descriptor names, and it verified
✓  resource-served (§8.2)       stream/bandwidth/{ns}/{iface}                                                        passed — 12 sample(s) in the 5s window
✗  payload-type (§7.2)          stream/bandwidth/{ns}/{iface}                                                        violation — 1 of 12 value(s) do not conform to the declared type; the first, zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0: /stats: not an object
?  resource-served (§8.2)       state/namespaces                                                                     unobservable — nothing heard in the 5s window, and the state GET drew no reply
✗  operation (§5.1)             @op/diagnostics                                                                      violation — host-a/tc holds its tokens, and the call drew neither a value nor an envelope within 1s: never silence (O3)
—  operation (§5.1)             @op/interfaces/{ns}/{iface}/set                                                      not asked — not idempotent: each call is a write, which this suite makes only under --i-know
✗  freshness (freshness.v1)     state/interfaces/{ns}/{iface}                                                        violation — 1 of 2 member(s) stale against its horizon of 60 s: zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth1: not confirmed within its horizon
—  freshness (freshness.v1)     stream/bandwidth/{ns}/{iface}                                                        not asked — it declares no freshness.ttl_s
✗  budget (§2.7)                state/interfaces/{ns}/{iface}                                                        violation — 3 member(s) answered with a value by the owner's GET, above its bound of 2 (its descriptor's; the contract's is 1024): an owner MUST NOT hold more live members than its bound (§2.7)
?  budget-window (§2.7 window)  stream/bandwidth/{ns}/{iface}                                                        unobservable — 2 member(s) heard within one hour in the 5.0s window, within its bound of 1024 (the contract's), and the window is not shown to have lost no delivery: best-effort: a dropped sample leaves no trace, so no window of it is lossless — a member it did not hear may be live (§2.7)

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let envelope = &lines[0];
    assert_eq!(envelope["report"], "conform");
    assert_eq!(envelope["judgement"]["answer"], "established");
    assert!(envelope.get("cases").is_none(), "cases are rows");
    let rows = &lines[1..];
    assert_eq!(rows.len(), report.cases.len());
    let answers: std::collections::BTreeSet<&str> = rows
        .iter()
        .map(|r| r["verdict"]["answer"].as_str().expect("an answer"))
        .collect();
    assert_eq!(
        answers,
        [
            "established",
            "not_asked",
            "not_established",
            "unobservable"
        ]
        .into(),
        "four poles, four spellings"
    );
    for r in rows {
        let answer = r["verdict"]["answer"].as_str().unwrap();
        assert_eq!(
            r.get("detail").is_some(),
            answer == "established" || answer == "not_asked",
            "{r}"
        );
    }
    let said = notes(&report);
    assert!(said.contains("pass --i-know"), "{said}");
    assert!(
        said.contains("1 budget-window case(s) unobservable")
            && said.contains("over a whole liveness span")
            && said.contains("--skip budget-window"),
        "{said}"
    );
    assert!(
        said.contains("10 case(s): 4 violation(s), 2 passed, 2 unobservable, 2 not asked."),
        "{said}"
    );
}

/// `zenctl health` (#721, PF): one row per service, every verdict of "is
/// this service healthy?" spelled apart in every medium — a mark and a word
/// in the table, the profile's own `verdict` token in a `service` row — with
/// §5's other answers beside it, stale never drawn as a level, an archive's
/// status last-known and never current, and the run's judgement leading the
/// envelope. The fixture has every verdict, every answer and every roll-up
/// count non-zero (tooling guide §7).
#[test]
fn a_health_reading_spells_every_verdict_apart_in_every_medium() {
    let report = fx::health_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
health in namespace "acme" — worst FAILED: 1 healthy, 1 unhealthy, 1 stale, 1 unobservable, 1 not asked
✗  lab/liar   unhealthy (inconsistent, FAILED) — a check is worse than its status, which health.v1 §2.2 forbids
    status OK "serving" — its owner's reply, stamped 2026-10-10T08:00:00.000000000Z by a1
    checks disk FAILED "full"
    agrees with its checks: no — a current check is worse than its fresh status in each of 2 readings: its owner breaks health.v1 §2.2
    clock ahead: no — its last heartbeat had its time known, after its last clock_ahead fault or with none heard
✓  lab/ok     healthy (ok, OK) — its status is OK and confirmed, and no check is worse
    status OK "serving" — the last put heard, stamped 2026-10-10T08:00:00.000000000Z by a2
    agrees with its checks: yes — its status is fresh at a level, and no current check is worse
    clock ahead: no — its last heartbeat had its time known, after its last clock_ahead fault or with none heard
⚠  lab/ahead  stale (beyond_horizon) — not confirmed within its horizon
    agrees with its checks: unobservable — not confirmed within its horizon
    clock ahead: yes — a clock_ahead fault was heard, and no heartbeat with its time known since
    2 fault(s) heard, the last clock_ahead (profile) FAILED "2000 ms ahead"
?  lab/new    unobservable (unknown_level) — its status's level is unknown
    status UNSPECIFIED "starting" — its owner's reply, stamped 2026-10-10T08:00:00.000000000Z by a3
    agrees with its checks: unobservable — its status's level is unknown
    clock ahead: no — its last heartbeat had its time known, after its last clock_ahead fault or with none heard
—  lab/svc    not asked (absent) — it is absent: presence's word, not a level
    agrees with its checks: not asked — it is absent: presence's word, not a level
    clock ahead: not asked — it is absent: presence's word
    last-known at lab/archive (confirmed by alignment): DEGRADED "upstream lost" — last-known, never current

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let envelope = &lines[0];
    assert_eq!(envelope["report"], "health");
    assert_eq!(envelope["judgement"]["answer"], "established");
    assert_eq!(envelope["rollup"]["worst"], "failed");
    assert!(envelope.get("services").is_none(), "services are rows");
    let rows = &lines[1..];
    assert_eq!(rows.len(), report.services.len());
    assert!(rows.iter().all(|r| r["row"] == "service"));
    let verdicts: std::collections::BTreeSet<&str> = rows
        .iter()
        .map(|r| r["verdict"].as_str().expect("a verdict"))
        .collect();
    assert_eq!(
        verdicts,
        ["healthy", "not_asked", "stale", "unhealthy", "unobservable"].into(),
        "five verdicts, five spellings"
    );
    for r in rows {
        let established = r["verdict"] == "healthy" || r["verdict"] == "unhealthy";
        assert_eq!(
            r.get("level").is_some(),
            established,
            "a level rides only an established verdict, never stale: {r}"
        );
    }
    let gone = rows.iter().find(|r| r["verdict"] == "not_asked").unwrap();
    assert_eq!(gone["last_known"]["archive"], "lab/archive");
    let said = notes(&report);
    assert!(said.contains("never by its interface token"), "{said}");
    assert!(
        said.contains("stale is its own finding, never a level"),
        "{said}"
    );
    assert!(
        said.contains("5 service(s): 1 healthy, 1 unhealthy, 1 stale, 1 unobservable, 1 not asked"),
        "{said}"
    );
}

/// `zenctl health` over `health.v2` owners (#986's Q2): each row names the
/// major it was read by, a word by its name with its number where a table
/// in hand names it, by its number where none does, and a word no table
/// names as that — never a name, never no word (health.v2 §2.10, §5); a
/// break reported from one reading that is one instant; and a clock ahead
/// from the last read heartbeat, the `clock_ahead` fault an occurrence
/// beside it.
#[test]
fn a_health_v2_reading_shows_its_words_by_the_tables_in_hand() {
    let report = fx::health_v2_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
health in namespace "acme" — worst FAILED: 2 healthy, 3 unhealthy, 0 stale, 0 unobservable, 0 not asked
✗  lab/tc     unhealthy (degraded, DEGRADED) — its status is DEGRADED
    read under health.v2
    status DEGRADED tc_netns_gone (32) — its owner's reply, stamped 2026-11-22T15:25:59.000000000Z by 6c61622f7463
    checks qdisc DEGRADED timeout (3)
    agrees with its checks: yes — its status is fresh at a level, and no current check is worse
    clock ahead: no — its last read heartbeat's time was an instant: its clock guard did not hold when it wrote it
    1 fault(s) heard, the last tc_netns_restarted (32) DEGRADED, argument 3 — an occurrence
✗  lab/plain  unhealthy (degraded, DEGRADED) — its status is DEGRADED
    read under health.v2
    status DEGRADED (a word no table names) — its owner's reply, stamped 2026-11-22T15:25:59.000000000Z by 6c61622f7463
    agrees with its checks: yes — its status is fresh at a level, and no current check is worse
    clock ahead: no — its last read heartbeat's time was an instant: its clock guard did not hold when it wrote it
✓  lab/old    healthy (ok, OK) — its status is OK and confirmed, and no check is worse
    read under health.v2
    status OK (#33) — its owner's reply, stamped 2026-11-22T15:25:59.000000000Z by 6c61622f7463
    agrees with its checks: yes — its status is fresh at a level, and no current check is worse
    clock ahead: no — its last read heartbeat's time was an instant: its clock guard did not hold when it wrote it
✗  lab/liar   unhealthy (inconsistent, FAILED) — a check is worse than its status, which health.v2 §2.2 forbids
    read under health.v2
    status OK serving (2) — its owner's reply, stamped 2026-11-22T15:25:59.000000000Z by 6c61622f7463
    checks disk FAILED
    agrees with its checks: no — a current check is worse than its fresh status in one reading that is one instant, its two snapshots under one run and one asof with no entry above it: its owner breaks health.v2 §2.2
    clock ahead: no — its last read heartbeat's time was an instant: its clock guard did not hold when it wrote it
✓  lab/ahead  healthy (ok, OK) — its status is OK and confirmed, and no check is worse
    read under health.v2
    status OK fallback (6) — its owner's reply, stamped 2026-11-22T15:25:59.000000000Z by 6c61622f7463
    agrees with its checks: yes — its status is fresh at a level, and no current check is worse
    clock ahead: yes — its last heartbeat's time was ahead: its clock guard held
    1 fault(s) heard, the last clock_ahead (1) FAILED, argument 3 — an occurrence

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let rows = &lines[1..];
    assert!(rows.iter().all(|r| r["profile"] == "health.v2"));
    let tc = rows.iter().find(|r| r["address"] == "lab/tc").unwrap();
    assert_eq!(
        tc["status"]["word"],
        serde_json::json!({"number": 32, "read": "service", "name": "tc_netns_gone"})
    );
    assert!(tc["status"].get("since_ns").is_none(), "{tc}");
    assert_eq!(tc["last_fault"]["argument"], 3);
    let plain = rows.iter().find(|r| r["address"] == "lab/plain").unwrap();
    assert_eq!(plain["status"]["word"]["read"], "out_of_range");
    assert!(plain["status"]["word"].get("name").is_none());
    let liar = rows.iter().find(|r| r["address"] == "lab/liar").unwrap();
    assert_eq!(liar["readings"][0]["one_instant"], true);
}

/// `zenctl timing` (#908, MC): one row per timed resource and per member,
/// §5's three answers in the fixtures' tokens in every medium — a miss with
/// its owner's state and its due, the period's span and arrivals, the
/// lifespans counted by verdict — and the run's judgement, a finding,
/// leading the envelope with the questions rolled up.
#[test]
fn a_timing_window_spells_every_answer_apart_in_every_medium() {
    let report = fx::timing_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
timing under every timed stream in namespace "acme" — 2 timed resource(s), 2 member(s) held over 5.0s: deadline no (missed, zk2/lab/pace/pace.v1/stream/cmd), period no (not_kept, zk2/lab/pace/pace.v1/stream/cmd), lifespan unobservable (unstamped, zk2/lab/pace/pace.v1/stream/cmd)
✓  lab/pace pace.v1 stream/cmd          period 100 ms, deadline 500 ms, seen within 510 ms, lifespan 300 ms; the owner present throughout; 1 member(s) held
✓  lab/pace pace.v1 stream/axis/{axis}  period 100 ms, deadline 500 ms, seen within 510 ms; the owner present throughout; 1 member(s) held
·  zk2/lab/pace/pace.v1/stream/axis/x  deadline yes (met), period yes (kept), lifespan not_asked (no_lifespan)
    held 4895 ms, 49 arrival(s) over a 4895 ms span
✗  zk2/lab/pace/pace.v1/stream/cmd     deadline no (missed), period no (not_kept), lifespan unobservable (unstamped)
    held 5000 ms, 39 arrival(s) over a 5000 ms span
    missed at 2401.0 ms, due 2400.0 ms (by 2410.0 ms), its owner present
    lifespans: 0 live, 0 expired, 39 unobservable (unstamped ×39)

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let envelope = &lines[0];
    assert_eq!(envelope["report"], "timing");
    assert_eq!(envelope["judgement"]["answer"], "established");
    assert_eq!(envelope["run"]["deadline"]["answer"], "no");
    assert_eq!(envelope["run"]["lifespan"]["answer"], "unobservable");
    assert!(envelope.get("members").is_none(), "members are rows");
    let rows = &lines[1..];
    assert_eq!(rows.len(), report.resources.len() + report.members.len());
    let cmd = rows
        .iter()
        .find(|r| r["key"] == "zk2/lab/pace/pace.v1/stream/cmd")
        .expect("cmd");
    assert_eq!(cmd["deadline"]["reason"], "missed");
    assert_eq!(cmd["misses"][0]["owner"], "present");
    assert_eq!(cmd["lifespan"]["reason"], "unstamped");
    let said = notes(&report);
    assert!(said.contains("a miss is never \"down\""), "{said}");
    assert!(said.contains("ε = 100 ms"), "{said}");
}

/// `zenctl arbitration` (#909, BC): one row per consumer's role, §5's three
/// answers in the fixtures' tokens in every medium — the declaration with
/// its reasons, the selection always labelled the tool's own view, the
/// binding naming its wildcard and shadowed entries, the view's switches
/// and counts — and the run's judgement, a finding (the wildcard's
/// warning, the offline copy's invalid declaration), leading the envelope.
#[test]
fn an_arbitration_reading_spells_every_answer_apart_in_every_medium() {
    let report = fx::arbitration_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
arbitration of every consumer in namespace "acme" — 2 role(s) read, each view listening up to 2.0s
!  lab/rudder-l cmd → steer.v1             declaration yes (valid); selection yes (selected, lab/autopilot, the tool's own view); binding yes (wildcard lab/*)
    arbitrated, priority over stream/cmd, deadline 300 ms, period 50 ms
    bound, in order: [lab/safety, lab/*]
    the tool's own view over 2000 ms: follows lab/autopilot, its watch's round trips 1
    switch at 0.0 ms: none → none, start
    switch at 12.5 ms: none → lab/teleop, sample
    switch at 31.0 ms: lab/teleop → lab/autopilot, sample
    lab/safety: delivered 0, not_active 0, deleted 0, expired 0, not_incumbent 0
    lab/autopilot: delivered 40, not_active 0, deleted 0, expired 0, not_incumbent 0
    lab/teleop: delivered 1, not_active 39, deleted 0, expired 0, not_incumbent 0
✗  rudder.v1 cmd (no consumer) → steer.v1  declaration no (invalid); selection not_asked (no_descriptor); binding not_asked (no_descriptor)
    invalid: freshest and lease are reserved; arbitration.v1 1.0 defines priority only (policy_unsupported)
    no consumer's descriptor: no binding read

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let envelope = &lines[0];
    assert_eq!(envelope["report"], "arbitration");
    assert_eq!(envelope["judgement"]["answer"], "established");
    assert!(envelope.get("roles").is_none(), "roles are rows");
    let rows = &lines[1..];
    assert_eq!(rows.len(), report.roles.len());
    assert_eq!(rows[0]["selection"]["whose"], "the tool's own view");
    assert_eq!(rows[0]["selection"]["provider"], "lab/autopilot");
    assert_eq!(rows[0]["binding"]["wildcard_entries"][0], "lab/*");
    assert_eq!(rows[0]["view"]["switches"][2]["cause"], "sample");
    assert_eq!(rows[1]["bindings"], serde_json::Value::Null);
    assert_eq!(rows[1]["declaration"]["reasons"][0], "policy_unsupported");
    assert_eq!(rows[1]["selection"]["reason"], "no_descriptor");
    let said = notes(&report);
    assert!(said.contains("the tool's own view"), "{said}");
    assert!(said.contains("a priority nobody chose"), "{said}");
}

/// `zenctl telemetry` (#819, TC): one row per metric resource and per
/// member, §5's answers spelled apart in every medium — a mark and words in
/// the table, the fixtures' tokens in `resource` and `member` rows — each
/// pair's epoch said as established in-band, by presence, or assumed, a
/// unit unknown never shown as `1`, and the run's judgement leading the
/// envelope.
#[test]
fn a_telemetry_reading_spells_every_answer_apart_in_every_medium() {
    let report = fx::telemetry_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
telemetry under every metric resource in namespace "acme" — 4 metric resource(s), 3 member(s): 10 sample(s), 8 conform, 2 do not; 5 pair(s), 1 decreased (4 established, 0 assumed)
✓  lab/meter meter.v1 stream/drops   declared: a bare counter, unit unknown; no in-band epoch: presence is its epoch's evidence; 1 member(s) heard
✓  lab/meter meter.v1 stream/frames  declared: a Point declared counter, unit 1; its epoch in-band, in the Point; 1 member(s) heard
✓  lab/meter meter.v1 stream/level   declared: a bare gauge, unit dBm; no epoch: a gauge, text, boolean or binary has none; 1 member(s) heard
!  lab/meter meter.v1 stream/odd     invalid: the type cannot carry the declared kind (not_a_carrier) — its members' kind, conformance and continuity are unobservable (telemetry.v1 §2.2); 0 member(s) heard
✗  zk2/lab/meter/meter.v1/stream/drops   counter, unit unknown; 3 sample(s), 3 conform; latest 7; rate 5 /s (unit unknown)
    2 pair(s): 1 same_epoch, 0 reset, 1 decreased, 0 incomparable, 0 not asked — epochs 0 in-band, 2 by presence, 0 assumed
    5 → 10  same_epoch, established by presence; 5 /s (unit unknown) by arrival over 1.000s
    10 → 7  decreased, established by presence; no rate (decreased)
✗  zk2/lab/meter/meter.v1/stream/frames  counter, unit 1; 4 sample(s), 3 conform, 1 do not (tag_disagrees ×1); latest 3; rate 10 1/s
    2 pair(s): 1 same_epoch, 1 reset, 0 decreased, 0 incomparable, 0 not asked — epochs 2 in-band, 0 by presence, 0 assumed
    10 → 20  same_epoch, established in-band; 10 1/s by timestamp over 1.000s
    20 → 3  reset, established in-band; no rate (reset)
    the latest that did not conform: tag_disagrees
✗  zk2/lab/meter/meter.v1/stream/level   gauge, unit dBm; 3 sample(s), 2 conform, 1 do not (wrong_type ×1); latest -70.5
    1 pair(s): 0 same_epoch, 0 reset, 0 decreased, 0 incomparable, 1 not asked — epochs 0 in-band, 0 by presence, 0 assumed
    -71.0 → -70.5  not asked
    the latest that did not conform: wrong_type

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let envelope = &lines[0];
    assert_eq!(envelope["report"], "telemetry");
    assert_eq!(envelope["judgement"]["answer"], "established");
    assert!(envelope.get("members").is_none(), "members are rows");
    let rows = &lines[1..];
    assert_eq!(rows.len(), report.resources.len() + report.members.len());
    let continuity: std::collections::BTreeSet<&str> = rows
        .iter()
        .filter(|r| r["row"] == "member")
        .flat_map(|r| r["pairs"].as_array().expect("pairs").iter())
        .map(|p| p["continuity"].as_str().expect("a token"))
        .collect();
    assert_eq!(
        continuity,
        ["decreased", "not_asked", "reset", "same_epoch"].into()
    );
    let drops = rows
        .iter()
        .find(|r| r["key"] == "zk2/lab/meter/meter.v1/stream/drops")
        .expect("drops");
    assert!(drops.get("unit").is_none(), "unknown, never dimensionless");
    let said = notes(&report);
    assert!(said.contains("a decrease judged by presence"), "{said}");
    // TE (zk2py round 47's F-152, F-155): a counter that could not tell is
    // `?`, with why, the header counts it, and a list cut to its tail says
    // so.
    let mut cut = report.clone();
    cut.totals.unanswered = 1;
    let drops = &mut cut.members[0];
    drops.continuity.decreased = 0;
    drops.continuity.pairs = 24;
    drops.continuity.answer = zenkey_fleet::Judgement::Unobservable {
        reason: "every one of its 24 pair(s) had its epoch assumed: no in-band epoch, and \
                 presence established none"
            .into(),
    };
    let drawn = table(&cut);
    for line in [
        "(4 established, 0 assumed); 1 member(s) could not tell whether they went backwards\n",
        "?  zk2/lab/meter/meter.v1/stream/drops ",
        "    could not tell whether it went backwards within one epoch: every one of its 24 \
         pair(s) had its epoch assumed: no in-band epoch, and presence established none\n",
        "    the latest 2 of its 24 pair(s):\n",
    ] {
        assert!(drawn.contains(line), "{line:?} in:\n{drawn}");
    }
}

/// `zenctl telemetry` over `telemetry.v2`'s frames (#983 T2): each series a
/// member of its own, its key and its field, the mirror said beside it; a
/// narrow counter's step outside its serial window `unobservable
/// (wrap_or_decrease)`, never `(incomparable)`, so the member could not
/// tell; a gauge's records with no sample counted by their reading; and a
/// scheduled rate with its bound, never shown as measured.
#[test]
fn a_telemetry_reading_of_frames_names_each_series() {
    let report = fx::telemetry_frames_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
telemetry under zk2/lab/meterframe/** in namespace "acme" — 2 metric resource(s), 3 member(s): 8 sample(s), 8 conform, 0 do not; 4 pair(s), 0 decreased (4 established, 0 assumed); 1 member(s) could not tell whether they went backwards
✓  lab/meterframe meterframe.v1 stream/frames/bytes  declared (telemetry.v2): a frame's 1 series, rx a counter of 24 bits in By; each epoch its run, in band; 1 member(s) heard
✓  lab/meterframe meterframe.v1 stream/frames/link   declared (telemetry.v2): a frame's 2 series, dropped a counter of 32 bits in 1, mirroring sdu/dropped_total; queue_depth a gauge in 1; each epoch its run, in band; 2 member(s) heard
·  zk2/lab/meterframe/meterframe.v1/stream/frames/bytes field rx          counter, unit By; 3 sample(s), 3 conform; latest 700; rate 300 By/s (scheduled ±200 ms, never a measured rate), between 250 and 375
    2 pair(s): 2 same_epoch, 0 reset, 0 decreased, 0 incomparable, 0 not asked — epochs 2 in-band, 0 by presence, 0 assumed
    100 → 400  same_epoch, established in-band; 300 By/s by record (scheduled ±100 ms, never a measured rate) over 1.000s
    400 → 700  same_epoch, established in-band; 300 By/s by record (scheduled ±200 ms, never a measured rate) over 1.000s
?  zk2/lab/meterframe/meterframe.v1/stream/frames/link field dropped      counter, unit 1; 3 sample(s), 3 conform; latest 15; rate 10 1/s (measured); mirrors sdu/dropped_total, a series apart: a sum over both counts it twice
    2 pair(s): 1 same_epoch, 0 reset, 0 decreased, 0 incomparable, 1 wrap_or_decrease, 0 not asked — epochs 2 in-band, 0 by presence, 0 assumed
    could not tell whether it went backwards within one epoch: 1 of its 2 pair(s) wrap_or_decrease: the 32-bit counter's change lay outside its serial window, a wrap or a decrease its values cannot tell apart, and none decreased (telemetry.v2 §2.20)
    10 → 20  same_epoch, established in-band; 10 1/s by record (measured) over 1.000s
    20 → 15  unobservable (wrap_or_decrease), established in-band; no rate (wrap_or_decrease)
·  zk2/lab/meterframe/meterframe.v1/stream/frames/link field queue_depth  gauge, unit 1; 2 sample(s), 2 conform; records with no sample: beyond_range ×1; latest 6

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let rows = &lines[1..];
    let dropped = rows
        .iter()
        .find(|r| r["field"] == "dropped")
        .expect("dropped");
    assert_eq!(dropped["mirrors"], "sdu/dropped_total");
    assert_eq!(dropped["continuity"]["wrap_or_decrease"], 1);
    assert_eq!(dropped["pairs"][1]["no_rate"], "wrap_or_decrease");
    let rx = rows.iter().find(|r| r["field"] == "rx").expect("rx");
    assert_eq!(rx["rate"]["time_basis"], "scheduled");
    assert_eq!(rx["rate"]["bound"]["low"], 250.0);
    let link = rows
        .iter()
        .find(|r| r["row"] == "resource" && r["resource"] == "stream/frames/link")
        .expect("frames/link");
    assert_eq!(link["declaration"]["carrier"], "frame");
    assert_eq!(link["declaration"]["series"][0]["width"], 32);
    let said = notes(&report);
    assert!(said.contains("never a measured rate"), "{said}");
    assert!(said.contains("a series apart"), "{said}");
}

/// `zenctl alarms` (#800, AC): one row per owner and per alarm key, every
/// answer of §5's questions spelled apart in every medium — a mark and a
/// word in the table, the profile's own tokens in `owner` and `alarm` rows
/// — an archive's document last-known and never current, and the scope's
/// answer leading the envelope as the run's judgement.
#[test]
fn an_alarms_reading_spells_every_answer_apart_in_every_medium() {
    let report = fx::alarms_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
alarms under zk2/lab/*/alarms.v1/state/alarms/* in namespace "acme" — anything at or above warning: yes (any_firing), 2 firing; owners 2 established, 1 unobservable, 1 not asked
✓  lab/a     established (answered) — its owner answered a complete GET; 2 alarm(s); known by presence
✓  lab/hung  established (answered) — its owner answered a complete GET; 1 alarm(s); known by presence
?  lab/liar  unobservable (seed_incomplete) — the GET of its alarms ended at its timeout, or with an error; 1 alarm(s); known by presence
—  lab/svc   not asked (absent) — its owner is absent: presence's word, and its alarms are last-known; 0 alarm(s); known by an archive's keys
·  lab/a 19e64a7aaf8fc7b6     firing: no (resolved, info) — its owner put it resolved
    latest resolved fan_failed "fan 2 back" — the last put heard, stamped 2026-10-20T08:00:00.000000000Z by a1
    past its horizon: not asked (not_firing) — it is not firing
    key re-derives: yes (strict) — the key is the document's, by the strict recipe
✗  lab/a a659f813308ad1da     firing: yes (firing, warning) — its owner says it fires, and confirmed it within 900 s
    latest firing link_down "link to r2 down on eth0" — its owner's reply, stamped 2026-10-20T08:00:00.000000000Z by a1
    past its horizon: no (fresh) — its owner confirmed it within 900 s
    key re-derives: yes (strict) — the key is the document's, by the strict recipe
?  lab/hung 719d159937e54eb8  firing: unobservable (stale, critical) — its owner has not confirmed it within 900 s
    latest firing disk_full "/var is 97% full" — its owner's reply, stamped 2026-10-20T08:00:00.000000000Z by c3
    past its horizon: yes (stale) — its owner has not confirmed it within 900 s
    key re-derives: yes (strict) — the key is the document's, by the strict recipe
✗  lab/liar 0000000000000001  firing: yes (firing, warning) — its owner says it fires, and confirmed it within 900 s
    latest firing link_down "link to r2 down on eth0" — the last put heard, stamped 2026-10-20T08:00:00.000000000Z by b2
    past its horizon: no (fresh) — its owner confirmed it within 900 s
    key re-derives: no (mismatch) — the key is not the one its document derives
—  lab/svc a659f813308ad1da   firing: not asked (absent) — its owner is absent: presence's word, and its alarms are last-known
    past its horizon: not asked (absent) — its owner is absent: presence's word, and its alarms are last-known
    key re-derives: not asked (absent) — its owner is absent: presence's word, and its alarms are last-known
    last-known at lab/archive (confirmed by alignment): firing link_down "link to r2 down on eth0" — last-known, never current

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let envelope = &lines[0];
    assert_eq!(envelope["report"], "alarms");
    assert_eq!(envelope["judgement"]["answer"], "established");
    assert_eq!(envelope["any_firing"]["answer"], "yes");
    assert!(envelope.get("alarms").is_none(), "alarms are rows");
    let rows = &lines[1..];
    assert_eq!(rows.len(), report.owners.len() + report.alarms.len());
    let firing: std::collections::BTreeSet<&str> = rows
        .iter()
        .filter(|r| r["row"] == "alarm")
        .map(|r| r["firing"]["answer"].as_str().expect("an answer"))
        .collect();
    assert_eq!(
        firing,
        ["no", "not_asked", "unobservable", "yes"].into(),
        "four answers, four spellings"
    );
    let said = notes(&report);
    assert!(said.contains("never by interface token"), "{said}");
    assert!(said.contains("neither firing now nor resolved"), "{said}");

    // A presence read that ran to its timeout (alarms.v1 text 0.5, F-137):
    // the note says an owner it missed may fire, and the scope's answer,
    // the fleet's, is no "nothing fires".
    let mut partial = fx::alarms_report();
    partial.presence.as_mut().expect("presence read").complete = false;
    partial.any_firing.answer = zenkey_fleet::report::AlarmAnswerToken::Unobservable;
    partial.any_firing.reason = "scope_incomplete".into();
    let said = notes(&partial);
    assert!(said.contains("one it missed may fire"), "{said}");
    assert!(said.contains("(scope_incomplete)"), "{said}");
}

/// `zenctl alarms` over both majors (#984's S3, `alarms.v2` §5): an
/// `alarms.v2` row says its profile, its slot and its words — a table's, a
/// slot's words, its alert key alone with why its words were not taken, or
/// its numbers for an unnamed alarm — its `at` to the second, and an alarm
/// `rebound` off its slot; its owner row says its profile and "one slot
/// each"; the `alarms.v1` row is drawn as it always was.
#[test]
fn an_alarms_v2_reading_names_each_slot_by_its_words() {
    let report = fx::alarms_v2_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
alarms under zk2/lab/*/alarms.v1/state/alarms/* in namespace "acme" — anything at or above warning: yes (any_firing), 4 firing; owners 2 established, 0 unobservable, 0 not asked
✓  lab/old  established (answered) — its owner answered a complete GET; 1 alarm(s); known by presence
✓  lab/svc  alarms.v2: established (snapshot) — its owner answered one complete snapshot of its alarms; 5 alarm(s); known by presence; one slot each: yes (one_slot_each) — no two slots of its present run name one alert key
✗  lab/old a659f813308ad1da                       firing: yes (firing, info) — its owner says it fires, and confirmed it within 900 s
    past its horizon: no (fresh) — its owner confirmed it within 900 s
    key re-derives: yes (strict) — the key is the document's, by the strict recipe
✗  lab/svc slot 0 · link_down peer=r2 port=eth0   firing: yes (firing, warning) — its owner says it fires, and confirmed it within 900 s
    alarms.v2: named by its owner's table — "Link to r2 on eth0 is down"; reference lab svc a659f813308ad1da
    latest firing, at 2026-11-07T14:45:59Z — its owner's reply
    past its horizon: no (fresh) — its owner confirmed it within 900 s
    its words derive its key: not asked (table) — the slot's record names a table's rule, which its table names
✗  lab/svc slot 1 · disk_full mount=/var          firing: yes (firing, warning) — its owner says it fires, and confirmed it within 900 s
    alarms.v2: named by its slot's words — "/var is 97% full"; reference lab svc 719d159937e54eb8
    latest firing, at 2026-11-07T14:45:59Z — its owner's reply
    past its horizon: no (fresh) — its owner confirmed it within 900 s
    its words derive its key: yes (strict) — the key is the document's, by the strict recipe
✗  lab/svc slot 2 · 16991d91fb818ca6              firing: yes (firing, warning) — its owner says it fires, and confirmed it within 900 s
    alarms.v2: by words, shown by its alert key: its words not taken (no_words); reference lab svc 16991d91fb818ca6
    latest firing, at 2026-11-07T14:45:59Z — its owner's reply
    past its horizon: no (fresh) — its owner confirmed it within 900 s
    its words derive its key: not asked (no_words) — no words were read on the slot
✗  lab/svc slot 3 · rule 9, labels 4              firing: yes (firing, warning) — its owner says it fires, and confirmed it within 900 s
    alarms.v2: unnamed (rule), shown by its numbers: it matches no reference
    latest firing, at 2026-11-07T14:45:59Z — its owner's reply
    past its horizon: no (fresh) — its owner confirmed it within 900 s
    its words derive its key: not asked (table) — the slot's record names a table's rule, which its table names
·  lab/svc no slot · link_down peer=r3 port=eth1  firing: no (rebound, warning) — another alarm's record is on its slot under its run, so it resolved
    alarms.v2: named by its owner's table — "Link to r3 on eth1 is down"; reference lab svc f3ba0819e7b57762
    displaced from its slot: rebound — another identity's record took it (alarms.v2 §2.6)
    past its horizon: not asked (not_firing) — it is not firing
    its words derive its key: not asked (no_record) — no record is held on the slot

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let unnamed = lines
        .iter()
        .find(|r| r["row"] == "alarm" && r["slot"] == 3)
        .expect("slot 3's row");
    assert!(unnamed.get("alarm").is_none(), "no reference: {unnamed}");
    assert_eq!(unnamed["words"]["by"], "numbers");
    let old = lines
        .iter()
        .find(|r| r["row"] == "alarm" && r["key"].as_str().is_some_and(|k| k.contains("lab/old")))
        .expect("lab/old's row");
    assert!(
        old.get("profile").is_none() && old.get("slot").is_none(),
        "{old}"
    );
}

/// `zenctl desired` over both majors (#986's J4, `desired.v2` §2.18, §5):
/// a `desired.v2` author's targets beside a `desired.v1` role. A
/// `desired.v2` row says its major, shows every version as `<run>/<seq>`,
/// never a time, a refusal's place and line as its target's contract's
/// words and an index no table names as its number; a report core §7.6
/// refuses is unreadable with its token; a snapshot with no entry is shown
/// as the author's answer, behind under the observed run and unreadable to
/// a tool under another; a role with no revision of its author's in hand
/// has no slice; and the `desired.v1` row is drawn as it always was.
#[test]
fn a_desired_reading_of_both_majors_is_drawn_by_each_roles_major() {
    let report = fx::desired_v2_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
desired.v1 and desired.v2 in namespace "acme" — 8 role(s), 1 reading(s)
✓  lab/worker task  converged: yes (converged) — its report's observed 0007/12 is its author lab/author's current version, converged
    role bound, requiring tasking.v2 (desired.v2), its author lab/author
    slice zk2/lab/author/tasking.v2/state/tasks/lab/worker (from the author contract)
    report zk2/lab/worker/worker.v2/state/desired/task {"source":"desired","outcome":"converged","last_known":false,"observed":{"version":"0007/12","revision":2},"in_force":{"version":"0007/12","revision":2}}
    its author's current version: put 0007/12
    refused: no (converged) — its last act, on 0007/12, converged
    last-known: no (current) — what it acted on, 0007/12, is its author's own
    in force: yes (desired) — 0007/12 is wholly in force
✗  lab/w2 task      converged: no (refused) — its author lab/author's current version, 0007/13, was refused by the target: code reach at "/endpoint": names how the worker reaches the bus
    role bound, requiring tasking.v2 (desired.v2), its author lab/author
    slice zk2/lab/author/tasking.v2/state/tasks/lab/w2 (from the author contract)
    report zk2/lab/w2/worker.v2/state/desired/task {"source":"desired","outcome":"refused","last_known":false,"observed":{"version":"0007/13","revision":3},"in_force":{"version":"0007/12","revision":2},"refusal":{"code":"reach","pointer":3,"detail":1}} — at "/endpoint": "names how the worker reaches the bus"
    its author's current version: put 0007/13
    refused: yes (refused) — its last act, on 0007/13, was refused: code reach at "/endpoint": names how the worker reaches the bus
    last-known: no (current) — what it acted on, 0007/13, is its author's own
    in force: yes (desired) — 0007/12 is wholly in force
✗  lab/w3 task      converged: no (refused) — its author lab/author's current version, 0007/13, was refused by the target: code the type's own at place 9, which no table in hand names: a line its table does not hold (out_of_range)
    role bound, requiring tasking.v2 (desired.v2), its author lab/author
    slice zk2/lab/author/tasking.v2/state/tasks/lab/w3 (from the author contract)
    report zk2/lab/w3/worker.v2/state/desired/task {"source":"desired","outcome":"refused","last_known":false,"observed":{"version":"0007/13","revision":3},"in_force":{"version":"0007/12","revision":2},"refusal":{"code":null,"pointer":9,"detail":"out_of_range"}}
    its author's current version: put 0007/13
    refused: yes (refused) — its last act, on 0007/13, was refused: code the type's own at place 9, which no table in hand names: a line its table does not hold (out_of_range)
    last-known: no (current) — what it acted on, 0007/13, is its author's own
    in force: yes (desired) — 0007/12 is wholly in force
?  lab/w4 task      converged: unobservable (report_invalid) — its report is unreadable (tag): the envelope's tag is not the type's (desired.v2 §2.10, core §7.6)
    role bound, requiring tasking.v2 (desired.v2), its author lab/author
    slice zk2/lab/author/tasking.v2/state/tasks/lab/w4 (from the author contract)
    report zk2/lab/w4/worker.v2/state/desired/task unreadable: tag: the envelope's tag is not the type's
    its author's current version: put 0007/12
    refused: unobservable (report_invalid) — its report is unreadable (tag): the envelope's tag is not the type's (desired.v2 §2.10, core §7.6)
    last-known: unobservable (report_invalid) — its report is unreadable (tag): the envelope's tag is not the type's (desired.v2 §2.10, core §7.6)
    in force: unobservable (report_invalid) — its report is unreadable (tag): the envelope's tag is not the type's (desired.v2 §2.10, core §7.6)
…  lab/w5 task      converged: not yet (behind) — its author lab/author answers a snapshot with no entry under run 0007, the run of its report's observed 0007/12: it holds no document, deleted beyond its window, and the target has not reverted: not yet (desired.v2 §2.17)
    role bound, requiring tasking.v2 (desired.v2), its author lab/author
    slice zk2/lab/author/tasking.v2/state/tasks/lab/w5 (from the author contract)
    report zk2/lab/w5/worker.v2/state/desired/task {"source":"desired","outcome":"converged","last_known":false,"observed":{"version":"0007/12","revision":2},"in_force":{"version":"0007/12","revision":2}}
    its author's answer: a snapshot with no entry, under run 0007
    refused: no (converged) — its last act, on 0007/12, converged
    last-known: no (current) — what it acted on, 0007/12, is its author's own
    in force: yes (desired) — 0007/12 is wholly in force
?  lab/w6 task      converged: unobservable (author_silent) — its author lab/author answers a snapshot with no entry under run 0008, a run its report's observed 0007/12 does not name: it restarted, is pacing, or deleted the document, and a tool cannot tell (desired.v2 §2.17)
    role bound, requiring tasking.v2 (desired.v2), its author lab/author
    slice zk2/lab/author/tasking.v2/state/tasks/lab/w6 (from the author contract)
    report zk2/lab/w6/worker.v2/state/desired/task {"source":"desired","outcome":"converged","last_known":false,"observed":{"version":"0007/12","revision":2},"in_force":{"version":"0007/12","revision":2}}
    its author's answer: a snapshot with no entry, under run 0008
    refused: no (converged) — its last act, on 0007/12, converged
    last-known: no (current) — what it acted on, 0007/12, is its author's own
    in force: yes (desired) — 0007/12 is wholly in force
—  lab/w7 task      converged: not asked (author_absent) — its author lab/author is absent by a complete presence read: whether the target converged on a current document is not asked (§2.17 step 6); with no revision of its interface in hand the role has no slice, so no archive's last-known is read (desired.v2 §2.17)
    role bound, requiring tasking.v2 (desired.v2), its author lab/author
    report zk2/lab/w7/worker.v2/state/desired/task {"source":"desired","outcome":"converged","last_known":false,"observed":{"version":"0007/12","revision":2},"in_force":{"version":"0007/12","revision":2}}
    refused: no (converged) — its last act, on 0007/12, converged
    last-known: no (current) — what it acted on, 0007/12, is its author's own
    in force: yes (desired) — 0007/12 is wholly in force
✓  lab/old task     converged: yes (converged) — its report's observed 100/a1 is its author lab/planner's current version, converged
    role bound, requiring tasking.v1, its author lab/planner
    slice zk2/lab/planner/tasking.v1/state/tasks/lab/old (from the author contract)
    report zk2/lab/old/worker.v1/state/desired/task {"key":"zk2/lab/planner/tasking.v1/state/tasks/lab/old","source":"desired","in_force":{"stamp":"100/a1","revision":1},"observed":{"stamp":"100/a1","revision":1},"outcome":"converged"}
    its author's current version: put 100/a1
    refused: no (converged) — its last act, on 100/a1, converged
    last-known: no (current) — what it acted on, 100/a1, is its author's own
    in force: yes (desired) — 100/a1 is wholly in force

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let rows = &lines[1..];
    assert_eq!(rows.len(), report.rows.len());
    let row = |target: &str| {
        rows.iter()
            .find(|r| r["target"] == target)
            .unwrap_or_else(|| panic!("no row of {target}"))
    };
    let profiles: Vec<&str> = rows
        .iter()
        .map(|r| r["profile"].as_str().expect("a profile"))
        .collect();
    assert_eq!(profiles.iter().filter(|p| **p == "desired.v2").count(), 7);
    assert_eq!(row("lab/old")["profile"], "desired.v1");
    // A desired.v2 report is the profile's reading, a version its run and
    // seq; the contract's words stand beside the indices.
    let w2 = &row("lab/w2")["report"];
    assert_eq!(w2["document"]["observed"]["version"], "0007/13");
    assert_eq!(w2["document"]["in_force"]["version"], "0007/12");
    assert_eq!(w2["document"]["refusal"]["pointer"], 3);
    assert_eq!(w2["place"], "/endpoint");
    assert_eq!(w2["line"], "names how the worker reaches the bus");
    assert_eq!(
        w2["inband"], "0031/4",
        "the target's own run, never its author's"
    );
    let w3 = &row("lab/w3")["report"];
    assert_eq!(w3["document"]["refusal"]["code"], serde_json::Value::Null);
    assert_eq!(w3["document"]["refusal"]["pointer"], 9);
    assert_eq!(w3["document"]["refusal"]["detail"], "out_of_range");
    assert!(
        w3.get("place").is_none() && w3.get("line").is_none(),
        "{w3}"
    );
    let w4 = &row("lab/w4")["report"];
    assert!(w4.get("document").is_none(), "{w4}");
    assert!(
        w4["unreadable"].as_str().expect("why").starts_with("tag: "),
        "{w4}"
    );
    // A snapshot with no entry: the author's answer, its run beside.
    let w5 = row("lab/w5");
    assert_eq!(w5["author"]["current"], "no_entry");
    assert_eq!(w5["author"]["run"], "0007");
    assert!(w5["author"].get("stamp").is_none(), "{w5}");
    assert_eq!(w5["answers"]["converged"]["reason"], "behind");
    assert_eq!(
        row("lab/w6")["answers"]["converged"]["reason"],
        "author_silent"
    );
    // No revision of the author's in hand: no slice from the target alone.
    let w7 = row("lab/w7");
    assert!(
        w7.get("slice").is_none() && w7.get("slice_from").is_none(),
        "{w7}"
    );
    assert_eq!(w7["answers"]["converged"]["reason"], "author_absent");
    assert_eq!(w7["answers"]["in_force"]["answer"], "yes");
    // A desired.v2 version has no time: one reading finds no target
    // behind, whatever clock is trusted.
    assert!(rows.iter().all(|r| r.get("behind").is_none()));
    let said = notes(&report);
    assert!(said.contains("found by `desired.report`"), "{said}");
    assert!(said.contains("never a clock"), "{said}");
}

/// `zenctl desired` (#840, DD): one row per target's role, §5's four
/// answers spelled apart in every medium — "has it converged?" as a mark
/// and a word in the table, the other three as lines, the fixture's tokens
/// in each `desired` row — an archive's last-known shown and never current,
/// a target behind past the window named with how it was found, and the
/// run's judgement leading the envelope.
#[test]
fn a_desired_reading_spells_every_answer_apart_in_every_medium() {
    let report = fx::desired_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
desired.v1 in namespace "acme" — 5 role(s), 1 reading(s)
✓  lab/worker task  converged: yes (converged) — its report's observed 100/a1 is its author lab/author's current version, converged
    role bound, requiring tasking.v1, its author lab/author
    slice zk2/lab/author/tasking.v1/state/tasks/lab/worker (from the author contract)
    report zk2/lab/worker/worker.v1/state/desired/task {"key":"zk2/lab/author/tasking.v1/state/tasks/lab/worker","source":"desired","in_force":{"stamp":"100/a1","revision":1},"observed":{"stamp":"100/a1","revision":1},"outcome":"converged"}
    its author's current version: put 100/a1
    refused: no (converged) — its last act, on 100/a1, converged
    last-known: no (current) — what it acted on, 100/a1, is its author's own
    in force: yes (desired) — 100/a1 is wholly in force
✗  lab/w2 task      converged: no (refused) — its author lab/author's current version, 200/a1, was refused by the target: code reach at "/endpoint": the worker's endpoint is what it reaches the bus by
    role bound, requiring tasking.v1, its author lab/author
    slice zk2/lab/author/tasking.v1/state/tasks/lab/w2 (from the author contract)
    report zk2/lab/w2/worker.v1/state/desired/task {"key":"zk2/lab/author/tasking.v1/state/tasks/lab/w2","source":"desired","in_force":{"stamp":"100/a1","revision":1},"observed":{"stamp":"200/a1","revision":2},"outcome":"refused","refusal":{"code":"reach","pointer":"/endpoint","detail":"the worker's endpoint is what it reaches the bus by"}}
    its author's current version: put 200/a1
    refused: yes (refused) — its last act, on 200/a1, was refused: code reach at "/endpoint": the worker's endpoint is what it reaches the bus by
    last-known: no (current) — what it acted on, 200/a1, is its author's own
    in force: yes (desired) — 100/a1 is wholly in force
✗  lab/w3 task      converged: not yet (behind) — its report's observed 100/a1 is earlier than its author lab/author's current version, its put 300/a1, the same id: not yet
    role bound, requiring tasking.v1, its author lab/author
    slice zk2/lab/author/tasking.v1/state/tasks/lab/w3 (from the author contract)
    report zk2/lab/w3/worker.v1/state/desired/task {"key":"zk2/lab/author/tasking.v1/state/tasks/lab/w3","source":"desired","in_force":{"stamp":"100/a1","revision":1},"observed":{"stamp":"100/a1","revision":1},"outcome":"converged"}
    its author's current version: put 300/a1
    refused: no (converged) — its last act, on 100/a1, converged
    last-known: no (current) — what it acted on, 100/a1, is its author's own
    in force: yes (desired) — 100/a1 is wholly in force
    behind 300/a1 for at least 60.0s, by a clock trusted to the HLC delta (text 0.4)
—  lab/w4 task      converged: not asked (author_absent) — its author lab/author is absent by a complete presence read: whether the target converged on a current document is not asked (§2.17 step 6); an archive's last-known is shown beside, never current
    role bound, requiring tasking.v1, its author lab/author
    slice zk2/lab/author/tasking.v1/state/tasks/lab/w4 (from the author contract)
    report zk2/lab/w4/worker.v1/state/desired/task {"key":"zk2/lab/author/tasking.v1/state/tasks/lab/w4","source":"desired","in_force":{"stamp":"100/a1","revision":1},"observed":{"stamp":"100/a1","revision":1},"outcome":"converged","last_known":true}
    last-known at lab/archive: 100/a1 (confirmed by alignment) — last-known, never current
    refused: no (converged) — its last act, on 100/a1, converged
    last-known: yes (last_known) — what it acted on, 100/a1, came from an archive: last-known, its author did not answer for it (§2.9)
    in force: yes (desired) — 100/a1 is wholly in force
—  lab/spare task   converged: not asked (unbound) — its descriptor lists role task with no binding: the kill switch, its baseline in force (§2.12)
    role unbound: the kill switch, requiring tasking.v1
    refused: not asked (unbound) — its descriptor lists role task with no binding: the kill switch, its baseline in force (§2.12)
    last-known: not asked (unbound) — its descriptor lists role task with no binding: the kill switch, its baseline in force (§2.12)
    in force: no (unbound) — its descriptor lists role task with no binding: the kill switch, its baseline in force (§2.12)

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let envelope = &lines[0];
    assert_eq!(envelope["report"], "desired");
    assert_eq!(envelope["judgement"]["answer"], "established");
    assert!(envelope.get("rows").is_none(), "roles are rows");
    let rows = &lines[1..];
    assert_eq!(rows.len(), report.rows.len());
    let converged: std::collections::BTreeSet<&str> = rows
        .iter()
        .map(|r| {
            r["answers"]["converged"]["answer"]
                .as_str()
                .expect("an answer")
        })
        .collect();
    assert_eq!(
        converged,
        ["no", "not_asked", "not_yet", "yes"].into(),
        "four answers, four spellings"
    );
    let said = notes(&report);
    assert!(
        said.contains("never as its author's current document"),
        "{said}"
    );
    assert!(said.contains("is behind"), "{said}");
}

/// `zenctl redundancy` (#841, RC): one row per governed interface, §5's
/// four answers spelled apart — "served by exactly one incumbent?" as the
/// mark and the word, the rest as lines — each instance's role, read off its
/// fourth answer, and the run's judgement leading the envelope.
#[test]
fn a_redundancy_reading_spells_every_answer_apart_in_every_medium() {
    let report = fx::redundancy_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
redundancy in namespace "acme" — 5 interface(s), two reads 2.0s apart
✓  lab/ledger ledger.v1  exactly one incumbent: yes (one) — one holder of its token, the read complete
    governance claim — ledger.v1's revision(s) sha256:5264221038c6b85ca22e7e67c26ffa08499944a3c8635558ee8863900d7da865 use redundancy.v1, election claim
    vacancy: no (held) — a holder of its token in the second read
    standbys: yes (standing_by, 1 exact) — marked standby, holding none of its tokens
    3fa9c2d41b7e0012 (run 8b030000, zid 3fa9c2d41b7e00120) the incumbent: no (incumbent) — the sole incumbent, unmarked, the read complete
    3fa9c2d41b7e0013 (run 8b030001, zid 3fa9c2d41b7e00130) a standby: no (standby) — marked standby, no token, the read complete
✓  lab/mixed ledger.v1   exactly one incumbent: yes (one) — one holder of its token, the read complete
    governance claim — ledger.v1's revisions sha256:5264221038c6b85ca22e7e67c26ffa08499944a3c8635558ee8863900d7da865, sha256:d921d6f04a3e81771145e43b7f66fa7e74e1c154d90e675094f64108af0f8c4d use redundancy.v1 and redundancy.v2, one election, claim (redundancy.v2 §2.17)
    vacancy: no (held) — a holder of its token in the second read
    standbys: yes (standing_by, 1 exact) — marked standby, holding none of its tokens
    3fa9c2d41b7e0012 (run 8b030008, zid 3fa9c2d41b7e00120) the incumbent: no (incumbent) — the sole incumbent, unmarked, the read complete
    3fa9c2d41b7e0013 (run 8b030009, zid 3fa9c2d41b7e00130) a standby: no (standby) — marked standby, no token, the read complete
✗  lab/split ledger.v1   exactly one incumbent: no (split) — two or more holders of its token in both reads a grace apart (core §6)
    governance claim — ledger.v1's revision(s) sha256:5264221038c6b85ca22e7e67c26ffa08499944a3c8635558ee8863900d7da865 use redundancy.v1, election claim
    vacancy: no (held) — a holder of its token in the second read
    standbys: no (none, 0 exact) — no instance marked standby and holding none of its tokens
    3fa9c2d41b7e0012 (run 8b030002, zid 3fa9c2d41b7e00120) a TWIN: yes (split_lowest) — a holder of a split, the lowest, which the heal keeps
    3fa9c2d41b7e0013 (run 8b030003, zid 3fa9c2d41b7e00130) a TWIN: yes (split) — two or more holders of its token in both reads a grace apart (core §6)
✗  lab/twin ledger.v1    exactly one incumbent: yes (one) — one holder of its token, the read complete
    governance claim — ledger.v1's revision(s) sha256:5264221038c6b85ca22e7e67c26ffa08499944a3c8635558ee8863900d7da865 use redundancy.v1, election claim
    vacancy: no (held) — a holder of its token in the second read
    standbys: no (none, 0 exact) — no instance marked standby and holding none of its tokens
    3fa9c2d41b7e0012 (run 8b030006, zid 3fa9c2d41b7e00120) the incumbent: no (incumbent) — the sole incumbent, unmarked, the read complete
    3fa9c2d41b7e0013 (run 8b030007, zid 3fa9c2d41b7e00130) a TWIN: yes (unmarked) — it lists the interface unmarked and holds no token, in both reads: an exposure no token covers
✗  lab/vacant ledger.v1  exactly one incumbent: no (vacant) — no holder, a candidate present
    governance claim — ledger.v1's revision(s) sha256:5264221038c6b85ca22e7e67c26ffa08499944a3c8635558ee8863900d7da865 use redundancy.v1, election claim
    vacancy: yes (lasting) — no holder in either read, both complete, a candidate present: the election did not end, or no instance holds the lock
    standbys: yes (standing_by, 2 exact) — marked standby, holding none of its tokens
    3fa9c2d41b7e0012 (run 8b030004, zid 3fa9c2d41b7e00120) a standby: no (standby) — marked standby, no token, the read complete
    3fa9c2d41b7e0013 (run 8b030005, zid 3fa9c2d41b7e00130) a standby: no (standby) — marked standby, no token, the read complete

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let envelope = &lines[0];
    assert_eq!(envelope["report"], "redundancy");
    assert_eq!(envelope["judgement"]["answer"], "established");
    assert!(envelope.get("interfaces").is_none(), "interfaces are rows");
    let rows = &lines[1..];
    assert_eq!(rows.len(), report.interfaces.len());
    let first: std::collections::BTreeSet<&str> = rows
        .iter()
        .map(|r| r["one_incumbent"]["reason"].as_str().expect("a reason"))
        .collect();
    assert_eq!(first, ["one", "split", "vacant"].into());
}

/// Every family renders a table that is byte-stable at a fixed width, with no
/// trailing whitespace anywhere — the property that makes the snapshots above
/// reviewable at all.
#[test]
fn no_family_emits_trailing_whitespace() {
    let catalog = zk2fx::catalog();
    let renderings = [
        table(&fx::storage_list()),
        table(&fx::doctor_report()),
        table(&catalog.services()),
        table(&catalog.service(&"host-a/tc".parse().expect("an address"))),
        table(&catalog.ifaces()),
        table(&zk2fx::iface_view()),
        table(&catalog.graph()),
        table(&zk2fx::schema_view()),
        table(&zk2fx::compat_report()),
        table(&zk2fx::namespace_listing()),
        table(&zenctl::render::TopologyView {
            report: &fx::topology_with_instances(),
        }),
        table(&fx::why_report_cause()),
        table(&fx::why_report_silent()),
        table(&fx::conform_report()),
        table(&fx::health_report()),
        table(&fx::health_v2_report()),
        table(&fx::alarms_report()),
        table(&fx::desired_report()),
        table(&fx::desired_v2_report()),
        table(&fx::redundancy_report()),
    ];
    for r in &renderings {
        for line in r.lines() {
            assert_eq!(line, line.trim_end(), "trailing padding on {line:?}");
        }
    }
}

// ── Every remaining family ────────────────────────────────────────────────
//
// #201 asks for a table snapshot and an ndjson snapshot per `Render` impl, and
// this is the rest of them. They read as a wall of captured output, which is
// the point: a table regression was invisible to CI, and the only way it stops
// being invisible is for somebody to have written down what the table is.
//
// The families whose report type is zenctl-local or feature-gated build their
// fixtures here rather than in `zenkey-report-fixtures` — that crate cannot
// see a `KeyRelation`, and it must not enable the `decode` feature `GenReport`
// lives behind (#204).

/// Every non-answer population stays apart, in both media (#612, FJ8a): the
/// latency rows are value replies by replier key, and refusals, malformed
/// envelopes, transport errors, silent calls, R6's discards and panicked
/// calls are counted beside them. The fixture has every count non-zero, so
/// a renderer that summed two of them would show it.
#[test]
fn a_bench_report_right_aligns_its_numbers_and_counts_non_answers_apart() {
    assert_data_eq!(
        table(&fx::bench_report()),
        str![[r#"
bench */tc tc.netif.v1@sha256:4f4f4f4f4f4f4f4f… @op/diagnostics  (fan-out, 2s per call)
98 call(s), concurrency 8, 2.50s — 39.2 calls/s
  2 of 100 calls did not complete

replier    replies  min ms  p50 ms  p95 ms  p99 ms  max ms
host-a/tc       64    0.80    1.90   12.40   40.10  123.46
host-b/tc       34    1.10    2.20    9.90   11.00   12.50
refused 2 time(s), unattributed: busy ×2 (p50 0.50 ms)
host-a/tc holds the interface's token and sent no value in 34 call(s): refused or silent, which a caller cannot tell apart
host-c/tc holds the interface's token and sent no value in 98 call(s): refused or silent, which a caller cannot tell apart

"#]]
    );
    let n = notes(&fx::bench_report());
    for each in [
        "2 refusal(s)",
        "3 transport error(s)",
        "1 silent call(s)",
        "4 discarded value(s)",
        "1 call(s) that panicked",
    ] {
        assert!(n.contains(each), "{each}: {n}");
    }
    assert!(n.contains("round trip"), "whose clock (O7): {n}");
    let lines: Vec<serde_json::Value> = ndjson(&fx::bench_report())
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines[0]["report"], "bench");
    assert!(lines[0].get("repliers").is_none(), "the repliers are rows");
    assert_eq!(lines[0]["silent"], 1);
    assert_eq!(lines[0]["refusals"]["count"], 2);
    assert_eq!(lines[1]["row"], "replier");
}

/// `check probe` over zk2 (#612, FJ8b): a consumer-shaped read of one
/// resource, no longer a call. The three verdicts each have their own
/// word, the presence read that attributes a silence is drawn only when it
/// was made, and an up-and-silent owner is told apart from no token at all.
#[test]
fn a_probe_names_its_verdict_and_attributes_its_silence() {
    use zenkey_fleet::Judgement;
    use zenkey_fleet::report::{ExpectPresence, ProbeReport};

    let silent = fx::probe_report();
    let t = table(&silent);
    assert!(
        t.starts_with(
            "probe host-a/tc tc.netif.v1 state/interfaces/{ns}/{iface}: 0 value(s) in 5.0s \
             (0 conforming, 0 not); current state: 0 key(s), 0 conforming\n"
        ),
        "{t}"
    );
    assert!(
        t.contains("presence: held by host-a/tc — up, and silent"),
        "{t}"
    );
    assert!(t.contains("NOTHING USABLE ARRIVED — the finding"), "{t}");
    assert_eq!(silent.verdict, Judgement::Established);
    let n = notes(&silent);
    assert!(
        n.contains("2 sample(s) on a wildcard key discarded by rule"),
        "{n}"
    );
    assert!(n.contains("resolved to no member of the resource"), "{n}");

    // No token, with a read that completed: the access-control caveat.
    let nobody = ProbeReport {
        presence: Some(ExpectPresence {
            holders: vec![],
            ..silent.presence.clone().unwrap()
        }),
        ..silent.clone()
    };
    assert!(table(&nobody).contains("presence: no token visible to this reader"));
    assert!(notes(&nobody).contains("a read access control refused"));
    // No token, and the read ran to its timeout: never "absent".
    let short = ProbeReport {
        presence: Some(ExpectPresence {
            holders: vec![],
            complete: false,
            cut_off_during: false,
            ..silent.presence.clone().unwrap()
        }),
        ..silent.clone()
    };
    assert!(table(&short).contains("the read ended at its timeout"));

    // A value arrived: the presence read was not made, so it is not drawn.
    let arrived = ProbeReport {
        received: 1,
        conforming: 1,
        keys_seen: 1,
        presence: None,
        current: None,
        verdict: Judgement::NotEstablished {
            reason: "a value arrived".into(),
        },
        ..silent.clone()
    };
    let t = table(&arrived);
    assert!(t.contains("ARRIVED") && !t.contains("NOTHING"), "{t}");
    assert!(!t.contains("presence:"), "not asked is not drawn:\n{t}");
    assert!(
        !t.contains("current state"),
        "a stream has none to read:\n{t}"
    );

    let unobservable = ProbeReport {
        verdict: Judgement::Unobservable {
            reason: "the presence read failed".into(),
        },
        ..silent.clone()
    };
    let t = table(&unobservable);
    assert!(
        t.contains("UNOBSERVABLE — the silence cannot be attributed"),
        "{t}"
    );
    assert!(t.contains("  ! the presence read failed"), "{t}");

    // The verdict rides the envelope, and the exits are 1, 0, 2.
    let envelope: serde_json::Value =
        serde_json::from_str(ndjson(&silent).lines().next().unwrap()).unwrap();
    assert_eq!(envelope["discarded"], 2);
    assert_eq!(envelope["unresolved"], 1);
    for (report, code) in [(&silent, 1), (&arrived, 0), (&unobservable, 2)] {
        assert_eq!(
            zenkey_fleet::judgement_exit_code(&report.verdict),
            code,
            "{:?}",
            report.verdict
        );
    }
}

/// The field window (#223): per-path stats beside their findings, the path
/// table's bound stated in every format. Over zk2 (#612, FJ8b) a path is
/// declared by the contract's type or not, and field-stuck is *not asked*
/// until freshness has a profile (#613) — said, never silently dropped.
#[test]
fn a_field_report_states_its_bound_and_what_it_did_not_ask() {
    assert_data_eq!(
        table(&fx::field_report()),
        str![[r#"
40/40  zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0 · mtu          number  declared  unchanged  min 1500 max 1500 last 1500  values {1500}
40/40  zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0 · driver_hint  string  NOT declared by its type  1 change(s), last at 12.0s  values {"e1000", "virtio"}

⚠  field-new: zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0 · driver_hint — present in 40 of 40 document sample(s) but never declared by the contract's type json:NetworkInterface — drift at field granularity

"#]]
    );
    let stderr = notes(&fx::field_report());
    // Deliberately reworded by the bounds() migration (tooling guide O6):
    // the cost is now an auto-appended bound note — count first, wording
    // from the declared BoundCost; `max_paths` and the refused examples
    // ride the document.
    assert!(
        stderr.contains("3 path observation(s) refused at the path-table bound"),
        "the bound's cost is stated (O6): {stderr}"
    );
    assert!(
        stderr.contains("2 sample(s) carried no document"),
        "undocumented is counted apart from absence (O5): {stderr}"
    );
    assert!(
        stderr.contains("3 sample(s) on keys no contract resolved"),
        "unresolved is unjudgeable, not clean (O4): {stderr}"
    );
    assert!(
        stderr.contains("field-stuck was not asked"),
        "not asked is stated, never read as clean (O4): {stderr}"
    );

    // The envelope leads the ndjson with the bound claim; rows and findings
    // ride behind it, tagged apart.
    let out = ndjson(&fx::field_report());
    let envelope: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
    assert_eq!(envelope["report"], "field");
    assert_eq!(envelope["paths_dropped"], 3);
    assert!(
        !envelope.as_object().unwrap().contains_key("rows"),
        "rows are rows, not an envelope field"
    );
    let kinds: Vec<&str> = out
        .lines()
        .skip(1)
        .map(|l| {
            serde_json::from_str::<serde_json::Value>(l).unwrap()["row"]
                .as_str()
                .unwrap()
                .to_string()
                .leak() as &str
        })
        .collect();
    assert_eq!(kinds, ["path", "path", "finding"]);
}

/// `IMPAIRED` is the absence of a verdict, and the note says so in every
/// format. The expectation names a zk2 resource of an address, and a QoS
/// violation names the axis that differs, declared beside observed (§2.4).
#[test]
fn an_impaired_expectation_says_it_is_not_a_verdict_either_way() {
    assert_data_eq!(
        table(&fx::expect_report()),
        str![[r#"
*/tc tc.netif.v1 stream/bandwidth/{ns}/{iface}: 120 sample(s) on 4 key(s) over 5.0s, 24.00 Hz over the full window
violations (1 shown of 9):
  ✗  zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0: priority declared data, observed real_time
IMPAIRED — the observation cannot carry the claim:
  !  17 sample(s) were dropped while behind

"#]]
    );
    assert!(notes(&fx::expect_report()).contains("not a verdict either way"));
}

/// The fleet timeline (#216), arrival axis: lanes per zk2 resource of one
/// address (#612, FJ8b) with the stamper in the heading and whose clock it
/// is, the unstamped lane beside them, `pos` from the merged ordering, and
/// the drop as a break at its arrival position.
#[test]
fn a_timeline_on_arrival_groups_lanes_and_places_the_break() {
    assert_data_eq!(
        table(&fx::timeline_report_arrival()),
        str![[r#"
host-a/tc tc.netif.v1 stream/bandwidth/{ns}/{iface} · arrival · stamper 33 (2 on the owner's clock)
0  +1.000ms  200/33      acme/zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0
1  +2.000ms  100/33      acme/zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth1

unstamped (arrival axis only) · arrival · no stamper
3  +3.000ms              plain/key

breaks · arrival positions
2            dropped ×3

"#]]
    );
    let out = ndjson(&fx::timeline_report_arrival());
    let lines: Vec<serde_json::Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let envelope = &lines[0];
    assert_eq!(envelope["report"], "timeline");
    assert_eq!(envelope["order_by"], "arrival");
    assert_eq!(
        envelope["lens"]["presence"]["complete"], true,
        "the lens the lanes were resolved with rides the envelope"
    );
    assert_eq!(
        envelope["lanes"][0]["provenance"],
        serde_json::json!({"owner": 2, "other": 0, "unattributable": 0})
    );
    let rows: Vec<&str> = lines[1..]
        .iter()
        .map(|r| r["row"].as_str().unwrap())
        .collect();
    assert_eq!(rows, ["sample", "sample", "break", "sample"]);
    assert_eq!(lines[1]["provenance"], "owner", "whose clock, per row (O7)");
    assert!(
        lines[4].get("provenance").is_none(),
        "an unstamped row names no stamper: {}",
        lines[4]
    );
    let n = notes(&fx::timeline_report_arrival());
    assert!(n.contains("ordered by arrival"), "{n}");
    assert!(n.contains("sequence-number lane is unavailable"), "{n}");
    assert!(n.contains("deliberately no edges"), "{n}");
}

/// The same window on the HLC axis: the reorder shows as a non-monotonic
/// `t` column, the claim names the one stamper, the unstamped sample is a
/// count and a note rather than a row, and the drop is a total with no
/// break row (it has no position on this clock).
#[test]
fn a_timeline_on_hlc_states_its_claim_and_excludes_the_unstamped() {
    assert_data_eq!(
        table(&fx::timeline_report_hlc()),
        str![[r#"
host-a/tc tc.netif.v1 stream/bandwidth/{ns}/{iface} · hlc · stamper 33 (2 on the owner's clock)
0  +2.000ms  100/33  acme/zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth1
1  +1.000ms  200/33  acme/zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0

"#]]
    );
    let out = ndjson(&fx::timeline_report_hlc());
    let envelope: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
    assert_eq!(envelope["claim"], "happens_before");
    assert_eq!(envelope["stamper"], "33");
    assert_eq!(envelope["unstamped_excluded"], 1);
    assert_eq!(
        out.lines()
            .filter(|l| l.contains("\"row\":\"break\""))
            .count(),
        0,
        "a drop has no position on this clock"
    );
    let n = notes(&fx::timeline_report_hlc());
    assert!(n.contains("happened-before"), "{n}");
    assert!(
        n.contains("1 sample(s) with no HLC are not on this axis"),
        "{n}"
    );
    assert!(n.contains("have no position on the HLC axis"), "{n}");
}

/// Under core 0.73's wire (#976 A4) a sample stamped in band keeps its
/// resource's lane, its run and seq beside its HLC where a router set one,
/// alone where none did — never in the HLC's place, and never "unstamped".
#[test]
fn a_timeline_row_shows_its_in_band_stamp_beside_its_hlc() {
    assert_data_eq!(
        table(&fx::timeline_report_inband()),
        str![[r#"
host-a/tc tc.netif.v1 stream/bandwidth/{ns}/{iface} · arrival · stamper 44 (1 on another clock); 2 stamped in band
0  +1.000ms  200/44 · in band run 0003, seq 41  acme/zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0
1  +2.000ms  in band run 0003, seq 42           acme/zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0

"#]]
    );
    let out = ndjson(&fx::timeline_report_inband());
    let lines: Vec<serde_json::Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines[0]["lanes"][0]["inband"], 2);
    assert_eq!(
        lines[2]["inband"],
        serde_json::json!({"run": "0003", "seq": 42})
    );
    assert!(lines[2].get("hlc").is_none(), "{}", lines[2]);
}

/// The claim, not the layout: an HLC table never draws an unstamped row.
/// The report has none to give it (`Placed<HlcAxis>` refused them in the
/// engine), and this pins that the renderer does not invent one from the
/// lane summaries or the exclusion count.
#[test]
fn an_hlc_timeline_never_draws_an_unstamped_row() {
    let report = fx::timeline_report_hlc();
    assert!(report.rows.iter().all(|r| !matches!(
        r,
        zenkey_fleet::report::TimelineEntry::Sample { hlc: None, .. }
    )));
    let drawn = table(&report);
    assert!(!drawn.contains("plain/key"), "{drawn}");
    assert!(!drawn.contains("unstamped ("), "{drawn}");
    // Every emitted row says which axis its position is on.
    for line in ndjson(&report).lines().filter(|l| l.contains("\"row\"")) {
        assert!(line.contains("\"order_by\":\"hlc\""), "{line}");
    }
    for line in ndjson(&fx::timeline_report_arrival())
        .lines()
        .filter(|l| l.contains("\"row\""))
    {
        assert!(line.contains("\"order_by\":\"arrival\""), "{line}");
    }
}

#[test]
fn a_record_and_a_replay_carry_their_drop_ledgers() {
    assert_data_eq!(
        table(&fx::record_report()),
        str![[r#"
recorded 4820 sample(s) in 10.0s to bus.zrec

"#]]
    );
    assert!(notes(&fx::record_report()).contains("dropped while behind"));
    assert_data_eq!(
        table(&fx::replay_report()),
        str![[r#"
would replay 4800 put(s) and 20 tombstone(s) from acme/v1/** (captured 2026-08-21T00:00:00Z)
  line 41: unknown QoS profile "data/drop/reliable"
  line 88: refused delete on a telemetry key

"#]]
    );
    assert!(notes(&fx::replay_report()).contains("partial view of a partial view"));
}

/// #924: a capture names the verbatim chunks its selectors name beside
/// those none names, in every medium, so `--explicit`'s `@stream` and
/// `@state` read as captured; the default scope's capture still says all
/// five are excluded, and names none. A timeline window says the same.
#[test]
fn a_capture_names_the_explicit_kinds_it_opted_into() {
    let three: Vec<String> = [
        "acme/zk2/**",
        "acme/zk2/*/*/*/@stream/**",
        "acme/zk2/*/*/*/@state/**",
    ]
    .map(String::from)
    .to_vec();
    let mut report = fx::record_report();
    report.header = zenkey_fleet::ZrecHeader::capture(three.clone(), "acme");
    let named = "@stream, @state named by a watched selector, so captured; @op, @zk, @adv \
                 excluded: no watched selector names them";
    let n = notes(&report);
    assert!(n.contains(named), "{n}");
    assert!(ndjson(&report).contains(named), "the machine form too");

    report.header = zenkey_fleet::ZrecHeader::capture(vec!["acme/zk2/**".into()], "acme");
    let n = notes(&report);
    assert!(
        n.contains("@stream, @state, @op, @zk, @adv excluded: no watched selector"),
        "{n}"
    );
    assert!(!n.contains("named by"), "{n}");

    let mut window = fx::timeline_report_arrival();
    window.scopes = three;
    let n = notes(&window);
    assert!(
        n.contains(
            "@stream, @state named by a selector, so watched; @op, @zk, @adv excluded from \
             this window, not empty"
        ),
        "{n}"
    );
}

/// A snapshot states its span in every format (tooling guide §5, #219): the
/// table's second line, and a caveat note the machine formats carry. Its
/// holders are zk2's (#612, FJ8b): live owners, addresses no instance held,
/// and the payloads that failed their type, each counted apart.
#[test]
fn a_snapshot_states_its_span_and_its_holders() {
    assert_data_eq!(
        table(&fx::snapshot_report()),
        str![[r#"
snapshot of acme/zk2/*/*/*/state/**: 4 key(s) — 3 live, 1 with no instance, 0 unattributed; 1 not conforming to their type → deployment.zsnap
collected over 1.25s from 2026-10-09T00:00:00Z (1 asked, 5 answered)

"#]]
    );
    let n = notes(&fx::snapshot_report());
    assert!(n.contains("not at an instant"), "{n}");
    assert!(n.contains("lost to a newer one"), "{n}");
    assert!(
        n.contains("no instance visible to this reader") && n.contains("S4 forbids"),
        "an answer for an address nobody holds is named, never counted live: {n}"
    );
    assert!(n.contains("@state keys are excluded, not empty"), "{n}");
    assert!(
        !n.contains("presence not read"),
        "the fixture asked presence: {n}"
    );
    assert_data_eq!(
        ndjson(&fx::snapshot_report()),
        str![[r#"
{"header":{"answered":5,"asked":1,"base":"acme","collected_at":"2026-10-09T00:00:00Z","collection_span_s":1.25,"presence":{"complete":true,"selector":"zk2/*/*/@zk/**","services":2},"selectors":["acme/zk2/*/*/*/state/**"],"superseded":1,"zsnap":2},"live":3,"no_instance":1,"nonconforming":1,"notes":[{"cite":"tooling guide §5","text":"collected over 1.25s, not at an instant — a fan-in GET has no single moment"},{"cite":"tooling guide O5","text":"@state keys are excluded, not empty: no selector names `@state`, and `*`/`**` never match a verbatim chunk"},{"cite":"spec §4.2 S4","text":"1 value(s) answered for an address with no instance visible to this reader: an owner gone, or a store answering on its keys, which S4 forbids"},{"cite":"tooling guide O6","text":"1 answer(s) for one key lost to a newer one from another selector"}],"out":"deployment.zsnap","report":"snapshot","unattributed":0}

"#]]
    );
}

/// A diff states both spans, keeps the facets apart in its rows — value,
/// conformance, holder — and its human verdict word is the exit code's
/// carrier (#219). Keys compare by their zk2 key (#612, FJ8b).
#[test]
fn a_snapshot_diff_states_both_spans_and_tags_every_row() {
    assert_data_eq!(
        table(&fx::snapshot_diff()),
        str![[r#"
a: 4 key(s), span 1.25s at 2026-10-09T00:00:00Z in namespace "acme" (acme/zk2/*/*/*/state/**)
b: 4 key(s), span 0.80s at 2026-10-09T00:05:00Z in namespace "acme" (acme/zk2/*/*/*/state/**)
1 added, 1 removed, 2 changed, 1 unchanged
  +  zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth1
  -  zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth9
  ~  zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0  value: 1 change(s) (is_up: "yes" → true); conformance: invalid(1) → valid
  ~  zk2/host-b/tc/tc.netif.v1/state/namespaces               holder: no_instance → live(owner)
DIFFERENT

"#]]
    );
    let n = notes(&fx::snapshot_diff());
    assert!(n.contains("a: span 1.25s"), "{n}");
    assert!(n.contains("b: span 0.80s"), "{n}");
    assert_data_eq!(
        ndjson(&fx::snapshot_diff()),
        str![[r#"
{"a":{"answered":5,"asked":1,"base":"acme","collected_at":"2026-10-09T00:00:00Z","collection_span_s":1.25,"presence":{"complete":true,"selector":"zk2/*/*/@zk/**","services":2},"selectors":["acme/zk2/*/*/*/state/**"],"superseded":1,"zsnap":2},"b":{"answered":4,"asked":1,"base":"acme","collected_at":"2026-10-09T00:05:00Z","collection_span_s":0.8,"presence":{"complete":true,"selector":"zk2/*/*/@zk/**","services":2},"selectors":["acme/zk2/*/*/*/state/**"],"zsnap":2},"notes":[{"cite":"tooling guide §5","text":"a: span 1.25s at 2026-10-09T00:00:00Z, b: span 0.80s at 2026-10-09T00:05:00Z — each side was collected over its span, not at an instant"}],"report":"snapshot-diff","unchanged":1}
{"key":"zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth1","row":"added"}
{"key":"zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth9","row":"removed"}
{"conformance":[{"state":"invalid","violations":["/is_up: expected boolean"]},{"state":"valid"}],"key":"zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0","row":"changed","timestamp":["7f3b2a1c00000001/ab12","7f3b2a1c00000002/ab12"],"value":{"changes":[{"new":true,"old":"yes","op":"changed","path":"is_up"}],"truncated":0}}
{"holder":[{"address":"host-b/tc","kind":"no_instance"},{"address":"host-b/tc","answered_by":"owner","kind":"live"}],"key":"zk2/host-b/tc/tc.netif.v1/state/namespaces","row":"changed","timestamp":["7f3b2a1c00000001/cd34","7f3b2a1c00000001/cd34"]}

"#]]
    );
    // Identity: the clean word, and nothing listed.
    let same = table(&fx::snapshot_diff_identity());
    assert!(same.contains("IDENTICAL"), "{same}");
    assert!(!same.contains("  ~"), "{same}");
}

/// Under core 0.73's wire (#976 A4) a diff compares records, never
/// envelopes: a record that moved is a value change read as the record, a
/// re-put of the same record is a re-stamp named by its run and seq, and a
/// tombstone whose stamp did not move is unchanged.
#[test]
fn an_enveloped_snapshot_diff_compares_records() {
    assert_data_eq!(
        table(&fx::snapshot_diff_inband()),
        str![[r#"
a: 3 key(s), span 0.50s at 2026-11-01T00:00:00Z in namespace "acme" (acme/zk2/*/*/*/state/**)
b: 3 key(s), span 0.50s at 2026-11-01T00:01:00Z in namespace "acme" (acme/zk2/*/*/*/state/**)
0 added, 0 removed, 2 changed, 1 unchanged
  ~  zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0  value: 1 change(s) (is_up: true → false)
  ~  zk2/host-a/tc/tc.netif.v1/state/namespaces               re-stamped in band (run 0003, seq 4 → run 0003, seq 9), same value
DIFFERENT

"#]]
    );
    assert_data_eq!(
        ndjson(&fx::snapshot_diff_inband()),
        str![[r#"
{"a":{"answered":3,"asked":1,"base":"acme","collected_at":"2026-11-01T00:00:00Z","collection_span_s":0.5,"presence":{"complete":true,"selector":"zk2/*/*/@zk/**","services":2},"selectors":["acme/zk2/*/*/*/state/**"],"zsnap":2},"b":{"answered":3,"asked":1,"base":"acme","collected_at":"2026-11-01T00:01:00Z","collection_span_s":0.5,"presence":{"complete":true,"selector":"zk2/*/*/@zk/**","services":2},"selectors":["acme/zk2/*/*/*/state/**"],"zsnap":2},"notes":[{"cite":"tooling guide §5","text":"a: span 0.50s at 2026-11-01T00:00:00Z, b: span 0.50s at 2026-11-01T00:01:00Z — each side was collected over its span, not at an instant"}],"report":"snapshot-diff","unchanged":1}
{"inband":[{"run":"0003","seq":5},{"run":"0003","seq":10}],"key":"zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0","row":"changed","timestamp":["7f3b2a1c00000001/ab12","7f3b2a1c00000002/ab12"],"value":{"changes":[{"new":false,"old":true,"op":"changed","path":"is_up"}],"truncated":0}}
{"inband":[{"run":"0003","seq":4},{"run":"0003","seq":9}],"key":"zk2/host-a/tc/tc.netif.v1/state/namespaces","row":"changed","timestamp":[null,null]}

"#]]
    );
}

/// Two namespaces line up on their zk2 keys — what v1 needed an origin
/// alignment for, zk2's key carries — and the two deployments' clocks are
/// not compared: a stamp that moved alone is not a change.
#[test]
fn two_namespaces_diff_by_zk2_key_and_say_so() {
    let d = fx::snapshot_diff_namespaces();
    let t = table(&d);
    assert!(t.contains("(acme/zk2/*/*/*/state/**)"), "{t}");
    assert!(t.contains("(staging/zk2/*/*/*/state/**)"), "{t}");
    assert!(t.contains("IDENTICAL"), "{t}");
    assert!(
        !t.contains("  ~") && !t.contains("  +") && !t.contains("  -"),
        "{t}"
    );
    let n = notes(&d);
    assert!(n.contains("clocks are not compared"), "{n}");
}

/// The `.zsnap` files the CLI corpus diffs (`tests/cmd/snapshot-diff.trycmd`)
/// are the shared fixtures, written through the engine's own writer — so a
/// change to the fixture or the dialect moves both corpora together.
/// `SNAPSHOTS=overwrite` (`just snapshots`) rewrites them; otherwise they
/// must already match.
#[test]
fn the_zsnap_corpus_fixtures_are_the_shared_fixtures() {
    for (name, snapshot) in [
        ("a.zsnap", fx::snapshot()),
        ("b.zsnap", fx::snapshot_b()),
        // The two-namespace diff (`snapshot-diff.trycmd`).
        ("staging.zsnap", fx::snapshot_staging()),
        // Core 0.73's wire, every reply in its envelope (#976 A4).
        ("inband-a.zsnap", fx::snapshot_inband()),
        ("inband-b.zsnap", fx::snapshot_inband_b()),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/cmd/fixtures")
            .join(name);
        let mut bytes = Vec::new();
        let mut w = zenkey_fleet::ZsnapWriter::new(&mut bytes, &snapshot.header).unwrap();
        for row in &snapshot.rows {
            w.write_row(row).unwrap();
        }
        w.finish().unwrap();
        if std::env::var("SNAPSHOTS").as_deref() == Ok("overwrite") {
            std::fs::write(&path, &bytes).unwrap();
        }
        let on_disk = std::fs::read(&path)
            .unwrap_or_else(|e| panic!("{}: {e} — run `just snapshots`", path.display()));
        assert_eq!(
            String::from_utf8(on_disk).unwrap(),
            String::from_utf8(bytes).unwrap(),
            "{name} drifted from the shared fixture — run `just snapshots`"
        );
    }
}

/// The O6 eviction count leads, so `| head -5` cannot lose it. Keys group
/// by zk2 address and resource (#612, FJ8b) ahead of the per-key lines, and
/// a key that is not zk2 data is its own group, never folded into one.
#[test]
fn a_rate_reports_bound_leads_its_ndjson() {
    let view = zenctl::render::RateView {
        report: &fx::rate_report(),
        bandwidth: false,
    };
    let first = ndjson(&view).lines().next().unwrap().to_string();
    let envelope: serde_json::Value = serde_json::from_str(&first).unwrap();
    assert_eq!(envelope["evicted"], 912);
    assert_data_eq!(
        table(&view),
        str![[r#"
10.00 Hz  host-a/tc tc.netif.v1 stream/bandwidth/{ns}/{iface}  (2 key(s))
 2.00 Hz  not a zk2 key  (1 key(s))

5.00 Hz  zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0  (0 sn gap(s))  lat — (50 unstamped: no HLC, no latency — not zero)
2.00 Hz  rt/chatter  (0 sn gap(s))
total: 960.00 Hz over 50000 key(s) (9600 samples / 10s)

"#]]
    );

    let bw = zenctl::render::RateView {
        report: &fx::rate_report(),
        bandwidth: true,
    };
    assert_data_eq!(
        table(&bw),
        str![[r#"
405.0 B/s  host-a/tc tc.netif.v1 stream/bandwidth/{ns}/{iface}  (2 key(s))
  8.0 B/s  not a zk2 key  (1 key(s))

225.0 B/s  zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0
  8.0 B/s  rt/chatter
total: 52800.0 B/s over 50000 key(s) (528000 bytes / 10s)

"#]]
    );
}

/// An empty scout heard a boundary, and says so in the document — not as
/// prose on stdout, which is what it used to do (#236).
#[test]
fn an_empty_scout_and_an_empty_router_list_are_boundaries_not_absences() {
    assert_eq!(table(&fx::scout_report_empty()), "");
    assert!(notes(&fx::scout_report_empty()).contains("boundary"));
    assert_data_eq!(
        table(&fx::scout_report()),
        str![[r#"
aabbccdd  router  tcp/10.0.0.1:7447

"#]]
    );

    assert_eq!(table(&fx::router_list_empty()), "");
    assert!(notes(&fx::router_list_empty()).contains("peer-only mesh"));
    assert_data_eq!(
        table(&fx::router_list()),
        str![[r#"
aabbccdd  1.9.0  tcp/10.0.0.1:7447

"#]]
    );
}

/// Two row kinds on one stream, told apart by a tag rather than by probing
/// for fields. v1's origin attachments (`--origins`) left at FJ9 (#612).
#[test]
fn an_admin_graph_tags_its_row_kinds() {
    let report = fx::topology();
    let view = zenctl::render::TopologyView { report: &report };
    let kinds: Vec<String> = ndjson(&view)
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| v.get("row").and_then(|r| r.as_str()).map(str::to_string))
        .collect();
    assert_eq!(
        kinds,
        ["node", "node", "edge"],
        "nodes and edges used to be one untagged stream"
    );
    assert_data_eq!(
        table(&view),
        str![[r#"
aabbccdd  router  1.9.0  tcp/10.0.0.1:7447
eeff0011  peer    —      (heard of, not queryable)
  aabbccdd —— eeff0011  [tcp]

"#]]
    );
}

/// zk2's instances on the mesh (#705): each of the three attachments is
/// spelled apart in every medium — a mark and a word in the table, an
/// `attachment` tag on its row — a missing zid is `—`, never an empty
/// one, and what the join read (namespace, verified routers, the answers
/// that count for nothing) reaches a script as notes and an envelope.
/// Every count in the fixture is non-zero, so a renderer that merged two
/// attachments fails here (tooling guide §7).
#[test]
fn an_admin_graph_spells_each_instance_attachment_apart() {
    let report = fx::topology_with_instances();
    let view = zenctl::render::TopologyView { report: &report };
    assert_data_eq!(
        table(&view),
        str![[r#"
aabbccdd  router  1.9.0  tcp/10.0.0.1:7447
eeff0011  peer    —      (heard of, not queryable)
  aabbccdd —— eeff0011  [tcp]

zk2 instances:
host-a/tc@3fa9c2d41b7e0012             eeff0011  → aabbccdd (as peer)
host-b/tc@3fa9c2d41b7e0013             c0ffee    ✗ unattached: no verified router (aabbccdd) lists zid c0ffee among its sessions, compared by value
ws-01/tcgui-frontend@3fa9c2d41b7e0014  —         ? unattributable: its descriptor names no session zid (`meta.zid`)

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&view)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let envelope = &lines[0];
    assert_eq!(envelope["report"], "admin-graph");
    assert_eq!(envelope["instances"]["namespace"], "acme");
    assert_eq!(
        envelope["instances"]["verified"],
        serde_json::json!(["aabbccdd"])
    );
    assert!(
        envelope["instances"].get("instances").is_none(),
        "instances are rows, not an envelope field"
    );
    let attachments: Vec<&str> = lines
        .iter()
        .filter(|r| r["row"] == "instance")
        .map(|r| r["attachment"].as_str().expect("a tag"))
        .collect();
    assert_eq!(attachments, ["attached", "unattached", "unattributable"]);
    let unattributable = lines
        .iter()
        .find(|r| r["attachment"] == "unattributable")
        .expect("one");
    assert!(
        unattributable.get("zid").is_none(),
        "no zid is absence: {unattributable}"
    );
    let said = notes(&view);
    assert!(
        said.contains("3 zk2 instance(s) read in namespace \"acme\""),
        "{said}"
    );
    assert!(
        said.contains("1 attached, 1 unattached, 1 unattributable"),
        "{said}"
    );
    assert!(said.contains("attach nothing"), "{said}");
}

/// The ACL plan draws its three lists as two tables (principals with what
/// they run and their rules, rules with their grant and key expressions)
/// and tags its row kinds on the stream.
#[test]
fn an_acl_plan_draws_principals_then_rules_and_tags_its_row_kinds() {
    let plan = fx::acl_plan();
    let out = ndjson(&plan);
    let mut kinds: Vec<String> = out
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| v.get("row").and_then(|r| r.as_str()).map(str::to_string))
        .collect();
    kinds.dedup();
    assert_eq!(kinds, ["rule", "subject", "policy"]);
    let envelope: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
    assert_eq!(envelope["report"], "acl-plan");
    assert_eq!(envelope["default_permission"], "deny");
    assert_eq!(envelope["contracts"].as_array().unwrap().len(), 1);
    assert!(envelope.get("face").is_none(), "no face is absent");
    assert!(envelope.get("rules").is_none(), "the lists are rows");
    assert_data_eq!(
        table(&plan),
        str![[r#"
principals under namespace "" (default deny):

  subject   bound by         runs          rules
  tc-h1     user tc-h1       h1/tc         own-in:h1/tc, own-out:h1/tc, fan-in-presence:h1/tc, fan-in:h1/tc, fan-in-reply:h1/tc, contracts-in, contracts-out
  tc-h2     user tc-h2       h2/tc         own-in:h2/tc, own-out:h2/tc, fan-in-presence:h2/tc, fan-in:h2/tc, fan-in-reply:h2/tc, contracts-in, contracts-out
  frontend  cn frontend.ops  ops/frontend  own-in:ops/frontend, own-out:ops/frontend, consume-in:ops/frontend, consume-out:ops/frontend, presence-in:ops/frontend, presence-out:ops/frontend, call-in:ops/frontend, call-out:ops/frontend, contracts-in, contracts-out

rules:

  rule                       grant         flows    messages
  own-in:h1/tc               own           ingress  put, delete, declare_queryable, reply, liveliness_token
      zk2/h1/tc/**
      zk2/h1/tc/*/@stream/**
      zk2/h1/tc/*/@state/**
      zk2/h1/tc/*/@op/**
      zk2/h1/tc/@zk/**
  own-out:h1/tc              own           egress   query, declare_subscriber
      zk2/h1/tc/**
      zk2/h1/tc/*/@stream/**
      zk2/h1/tc/*/@state/**
      zk2/h1/tc/*/@op/**
      zk2/h1/tc/@zk/**
  fan-in-presence:h1/tc      fan_in        egress   query, declare_subscriber
      zk2/*/tc/@zk/**
  fan-in:h1/tc               fan_in        egress   query, declare_subscriber
      zk2/*/tc/tc.netif.v1/state/**
      zk2/*/tc/tc.netif.v1/@op/interfaces/*/set
  fan-in-reply:h1/tc         fan_in_reply  ingress  reply
      zk2/*/tc/tc.netif.v1/state/**
      zk2/*/tc/tc.netif.v1/@op/interfaces/*/set
  own-in:h2/tc               own           ingress  put, delete, declare_queryable, reply, liveliness_token
      zk2/h2/tc/**
      zk2/h2/tc/*/@stream/**
      zk2/h2/tc/*/@state/**
      zk2/h2/tc/*/@op/**
      zk2/h2/tc/@zk/**
  own-out:h2/tc              own           egress   query, declare_subscriber
      zk2/h2/tc/**
      zk2/h2/tc/*/@stream/**
      zk2/h2/tc/*/@state/**
      zk2/h2/tc/*/@op/**
      zk2/h2/tc/@zk/**
  fan-in-presence:h2/tc      fan_in        egress   query, declare_subscriber
      zk2/*/tc/@zk/**
  fan-in:h2/tc               fan_in        egress   query, declare_subscriber
      zk2/*/tc/tc.netif.v1/state/**
      zk2/*/tc/tc.netif.v1/@op/interfaces/*/set
  fan-in-reply:h2/tc         fan_in_reply  ingress  reply
      zk2/*/tc/tc.netif.v1/state/**
      zk2/*/tc/tc.netif.v1/@op/interfaces/*/set
  own-in:ops/frontend        own           ingress  put, delete, declare_queryable, reply, liveliness_token
      zk2/ops/frontend/**
      zk2/ops/frontend/*/@stream/**
      zk2/ops/frontend/*/@state/**
      zk2/ops/frontend/*/@op/**
      zk2/ops/frontend/@zk/**
  own-out:ops/frontend       own           egress   query, declare_subscriber
      zk2/ops/frontend/**
      zk2/ops/frontend/*/@stream/**
      zk2/ops/frontend/*/@state/**
      zk2/ops/frontend/*/@op/**
      zk2/ops/frontend/@zk/**
  consume-in:ops/frontend    consume       ingress  declare_subscriber, query
      zk2/*/tc/tc.netif.v1/state/**
  consume-out:ops/frontend   consume       egress   put, delete, reply
      zk2/*/tc/tc.netif.v1/state/**
  presence-in:ops/frontend   presence      ingress  declare_liveliness_subscriber, liveliness_query, query, declare_subscriber
      zk2/*/tc/@zk/**
  presence-out:ops/frontend  presence      egress   liveliness_token, reply, put
      zk2/*/tc/@zk/**
  call-in:ops/frontend       call          ingress  query
      zk2/*/tc/tc.netif.v1/@op/interfaces/*/set
  call-out:ops/frontend      call          egress   reply
      zk2/*/tc/tc.netif.v1/@op/interfaces/*/set
  contracts-in               contracts     ingress  declare_queryable, reply, query
      zk2/@zk/contract/**
  contracts-out              contracts     egress   query, reply
      zk2/@zk/contract/**

"#]]
    );
    assert_data_eq!(
        notes(&plan),
        str![[r#"
20 rule(s), 3 subject(s), 3 polic(y/ies), compiled from 1 contract revision(s)
write the fragment: `zenctl acl gen --enrollment … --contracts … --json5 > router-acl.json5`, merge it at the router config's top level, restart the router, and regenerate on every contract revision (spec §11.2)

"#]]
    );
    // A refusal is a note in every format, and a row in the machine ones.
    let refused = fx::acl_plan_refused();
    assert!(notes(&refused).contains("REFUSED bench-rig"));
    assert!(ndjson(&refused).contains(r#""row":"refusal""#));
}

/// The check puts the verdict word beside its findings, and states what it
/// could not see: the running block.
#[test]
fn an_acl_check_names_its_findings_and_what_it_could_not_observe() {
    assert_data_eq!(
        table(&fx::acl_check()),
        str![[r#"
router.json5: 17 rule(s) and 4 subject(s) configured; 18 and 3 planned
  ✗ rule_missing      fan-in:h1/tc   planned allow egress declare_subscriber,query zk2/*/tc/tc.netif.v1/state/**
  ✗ unknown_identity  user stranger  configured bound by subject "stranger"
FAIL

"#]]
    );
    assert_data_eq!(
        table(&fx::acl_check_clean()),
        str![[r#"
router.json5: 18 rule(s) and 3 subject(s) configured; 18 and 3 planned
PASS

"#]]
    );
    let n = notes(&fx::acl_check());
    assert!(n.contains("not observable on the bus"));
    let out = ndjson(&fx::acl_check());
    let envelope: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
    assert_eq!(envelope["judgement"]["answer"], "established");
    assert_eq!(out.lines().count(), 3, "envelope + two findings");
}

/// A face policy's plan (link.v1, #769): each face's section after the
/// rules (its far principal, its downsampling, its window floors, its
/// liveness evidence), the face's denies among the rules, and on the
/// stream a `face` row carrying link.v1's plan and a `downsampling` row
/// carrying zenoh's item.
#[test]
fn an_acl_plan_with_a_face_draws_the_face_and_rows_its_plan() {
    let plan = fx::acl_plan_face();
    let t = table(&plan);
    let face = t
        .split("\nface radio:")
        .nth(1)
        .map(|s| format!("face radio:{s}"))
        .expect("the face's section");
    assert_data_eq!(
        face,
        str![[r#"
face radio: far ground (client), 8 deny rule(s) in its policy
  downsampling on unixsock-stream (egress, put):
    zk2/lab/radio-a/radio.v1/@stream/frames            1 Hz
    zk2/lab/radio-a/radio.v1/stream/air/dropped_total  1 Hz
  tombstone window floors (§2.11):
    lab/radio-a  at least 6 s
  liveness across the face (§2.12):
    lab/radio-a  radio.v1/state/oper, radio.v1/stream/air/dropped_total

"#]]
    );
    assert!(t.contains("✗ face:radio:zk"), "the face's denies are rules");
    assert_data_eq!(
        notes(&plan),
        str![[r#"
face radio to ground (client): its policy carries the face's denies and no presence, history, admin-space or contract grant; every other principal's subject is kept off the face's link protocols; requests cross by grant, never by exposure (link.v1 §2.4, §2.9)
what a router runs is not on the bus: `zenctl check face <router.json5> --face-policy …` judges the file it is said to run (link.v1 §2.14, §2.15); each listed owner of state must run with a tombstone window of at least the face's outage (§2.11), which no tool can observe
18 rule(s), 3 subject(s), 3 polic(y/ies), 1 face(s), 2 downsampling rule(s), compiled from 1 contract revision(s)
write the fragment: `zenctl acl gen --enrollment … --contracts … --json5 > router-acl.json5`, merge it at the router config's top level, restart the router, and regenerate on every contract revision (spec §11.2)

"#]]
    );
    let out = ndjson(&plan);
    let rows: Vec<serde_json::Value> = out
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let face = rows
        .iter()
        .find(|r| r["row"] == "face")
        .expect("a face row");
    assert_eq!(face["name"], "radio");
    assert_eq!(face["attach"]["shape"], "client");
    assert_eq!(face["deny"][0]["id"], "zk");
    let ds = rows
        .iter()
        .find(|r| r["row"] == "downsampling")
        .expect("a downsampling row");
    assert_eq!(ds["id"], "radio");
    assert_eq!(ds["rules"].as_array().unwrap().len(), 2);
    let envelope: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
    assert!(envelope.get("faces").is_none(), "the faces are rows");
    assert!(
        face.get("clocks_agree").is_none() && !t.contains("clocks agree"),
        "a face that states no clocks_agree: neither the row nor the table says a word"
    );
    // link.v2 0.33's `clocks_agree` (#1213): a line of the face's section,
    // and the member in its row.
    let mut agreed = fx::acl_plan_face();
    agreed.faces[0].clocks_agree = true;
    let t = table(&agreed);
    assert!(
        t.contains(
            "  clocks agree across the face (link.v2 §2.22): a reader across it takes no late \
             delivery as a confirmation (freshness.v1 §2.5)\n"
        ),
        "{t}"
    );
    let row = ndjson(&agreed)
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .find(|r| r["row"] == "face")
        .expect("a face row");
    assert_eq!(row["clocks_agree"], true);
    // link.v2 0.35's `refuse_calls`: the face's `calls` deny, a line of its
    // section; a face with none says no word of it.
    assert!(!t.contains("calls refused"), "{t}");
    let mut refusing = fx::acl_plan_face();
    refusing.faces[0].deny.push(zenkey_model::link::Deny {
        id: "calls".into(),
        flows: vec!["ingress"],
        messages: vec!["query"],
        key_exprs: vec!["zk2/*/*/radio.v1/@op/reset".into()],
    });
    let t = table(&refusing);
    assert!(
        t.contains(
            "  calls refused when they arrive across the face, whatever is granted (link.v2 \
             §2.9): zk2/*/*/radio.v1/@op/reset\n"
        ),
        "{t}"
    );
    // 0.43's `refuse_calls_out`, a line of its own.
    let out = refusing.faces[0].deny.last_mut().expect("the calls");
    (out.id, out.flows) = ("calls_out".into(), vec!["egress"]);
    let t = table(&refusing);
    assert!(
        t.contains(
            "  calls refused before they leave over the face, whatever is granted (link.v2 \
             §2.9): zk2/*/*/radio.v1/@op/reset\n"
        ),
        "{t}"
    );
    // 0.44's local keys, denied and slowed: a line each.
    assert!(!t.contains("local keys"), "{t}");
    let face = &mut refusing.faces[0];
    face.deny.push(zenkey_model::link::Deny {
        id: zenkey_model::link::LOCAL.into(),
        flows: vec!["egress", "ingress"],
        messages: vec!["put"],
        key_exprs: vec!["camera/**".into(), "site/debug/**".into()],
    });
    face.limits = Some(zenkey_model::link::Downsampling {
        id: "radio:local".into(),
        link_protocols: vec!["serial".into()],
        flows: vec!["egress"],
        messages: vec!["put"],
        rules: vec![
            zenkey_model::link::Rule {
                key_expr: "fleet/auv/report".into(),
                freq: 0.05,
                keep_last: true,
            },
            zenkey_model::link::Rule {
                key_expr: "site/log".into(),
                freq: 1.0 / 60.0,
                keep_last: false,
            },
        ],
    });
    let t = table(&refusing);
    for line in [
        "  local keys denied both ways (link.v2 §2.24): camera/**, site/debug/**\n",
        "  local keys slowed toward the far side (link.v2 §2.24): fleet/auv/report once in 20 s \
         (its last value kept), site/log once in 60 s\n",
    ] {
        assert!(t.contains(line), "{t}");
    }
    // link.v2 0.38's trunk: a line of the face's section, and the far
    // router's shape in its heading; a face with none says no word of it.
    assert!(!t.contains("trunk"), "{t}");
    let mut link_router = fx::acl_plan_face();
    let face = &mut link_router.faces[0];
    face.attach = zenkey_model::link::AttachPlan::Router;
    face.trunk = Some(zenkey_model::link::TrunkPlan {
        link_protocols: vec!["tcp".into()],
        deny: face.deny.iter().map(zenkey_model::link::reversed).collect(),
    });
    let n = face.deny.len();
    let t = table(&link_router);
    assert!(t.contains("(router), "), "{t}");
    assert!(
        t.contains(&format!(
            "  trunk over tcp (link.v2 §2.23): the policy `trunk` holds the face's {n} deny \
             rule(s) with their flows reversed, so no key of what the face denies crosses it\n"
        )),
        "{t}"
    );
}

/// A file that states `keep_last` is read as data under stock zenoh too
/// (`link.v2` §2.19, #1332), and the note says that, not that the router's
/// zenoh is another.
#[test]
fn a_stock_routers_file_read_as_data_says_why() {
    let mut check = fx::face_check();
    check.binding = Some(zenkey_model::link::Binding::Zenoh1_10_2);
    check.binding_name = Some("zenoh-1.10.2".into());
    check.read = zenkey_fleet::report::ConfigRead::Data;
    let n = notes(&check);
    let why = "a rule of the file states `keep_last`, which not every zenoh takes, so no zenoh \
               loaded the file";
    assert!(n.contains(why), "{n}");
    assert!(!n.contains("may not be the one this tool holds"), "{n}");
    // `acl gen --check` names no binding: either may be why.
    let mut plain = fx::acl_check();
    plain.read = zenkey_fleet::report::ConfigRead::Data;
    let n = notes(&plain);
    assert!(
        n.contains(&format!("may not be the one this tool holds, or {why}")),
        "{n}"
    );
}

/// An `r2` policy's router runs `zm-1.10.2-r2`, which reads as
/// `zm-1.10.2-r1`'s keys, defaults and link protocols (`link.v2` §2.4): the
/// words name the release the policy names, and what it reads as beside it,
/// in `acl gen`'s table and in `check face`'s transport rows and coverage
/// notes alike (#1208, as #1204 did for the generated block's comment).
#[test]
fn an_r2_policy_is_named_as_it_spells_it_and_read_as_r1() {
    use zenkey_model::link::Binding;
    let r1 = Binding::Zm1_10_2R1;
    let mut plan = fx::acl_plan_face();
    plan.binding = Some(r1);
    plan.binding_name = Some("zm-1.10.2-r2".into());
    plan.transport = Some(r1.defaults());
    let t = table(&plan);
    assert!(
        t.contains("the router running zm-1.10.2-r2 (read as zm-1.10.2-r1)"),
        "{t}"
    );
    let mut check = fx::face_check();
    check.binding = Some(r1);
    check.binding_name = Some("zm-1.10.2-r2".into());
    check.read = zenkey_fleet::report::ConfigRead::Data;
    check.transport = vec![zenkey_fleet::report::FaceTransportKey {
        key: "transport.lease_ms".into(),
        path: "transport/link/tx/lease".into(),
        planned: serde_json::json!(280_000),
        observed: serde_json::json!(280_000),
        stated: true,
        peer: None,
    }];
    let t = table(&check);
    assert!(
        t.contains("an omitted key read at the defaults of zm-1.10.2-r2 (read as zm-1.10.2-r1)"),
        "{t}"
    );
    let n = notes(&check);
    assert!(
        n.contains(
            "in zenoh 1.10.1's shapes and the link protocols of zm-1.10.2-r2 (read as zm-1.10.2-r1)"
        ) && n.contains(
            "the loader of zm-1.10.2-r2 (read as zm-1.10.2-r1) may not be the one this tool holds"
        ),
        "{n}"
    );
    // A policy that names the binding itself is named once.
    check.binding_name = Some("zm-1.10.2-r1".into());
    let n = notes(&check);
    assert!(
        n.contains("the loader of zm-1.10.2-r1 may not be") && !n.contains("read as zm"),
        "{n}"
    );
}

/// `check face` (link.v1 §2.15): the faces read, each finding, the windows
/// when asked, the differences from the plan, and the verdict word; the
/// running block's absence from the bus in every medium.
#[test]
fn a_face_check_names_its_findings_windows_and_differences() {
    assert_data_eq!(
        table(&fx::face_check()),
        str![[r#"
router.json5: face radio (far ground): 7 deny rule(s) across subject(s) ground; 1 downsampling rule(s) on its transports
  ✗ zk_not_denied          face radio  @zk
  ✗ wildcard_downsampling  face radio  zk2/lab/*/radio.v1/stream/air/dropped_total
    window lab/radio-a  6 s  face radio: at least 6 s
against the plan: 2 difference(s)
  ✗ policy_missing        ground  planned rules [call-in:tool.console, face:radio:zk] subjects [ground]
  ✗ downsampling_differs  radio   planned link_protocols unixsock-stream egress put zk2/lab/radio-a/radio.v1/@stream/frames@1Hz zk2/lab/radio-a/radio.v1/stream/air/dropped_total@1Hz; configured link_protocols unixsock-stream egress put zk2/lab/*/radio.v1/stream/air/dropped_total@1Hz
FAIL

"#]]
    );
    assert_data_eq!(
        table(&fx::face_check_clean()),
        str![[r#"
router.json5: face radio (far ground): 8 deny rule(s) across subject(s) ground; 2 downsampling rule(s) on its transports
PASS

"#]]
    );
    assert_data_eq!(
        notes(&fx::face_check()),
        str![[r#"
zk_not_denied [face radio] @zk: a pair of the nine messages and both flows is not denied on @zk: presence, descriptors or bundles cross the face (§2.6, §2.15)
wildcard_downsampling [face radio] zk2/lab/*/radio.v1/stream/air/dropped_total: a downsampling rule that is not one concrete key: every key it covers shares one timer (§2.8, §2.15)
judged against the config file router.json5 through zenoh's own loader: what a router runs is not observable on the bus, so a file that differs from what it was started with is invisible here (core §11.3, link.v1 §2.14)
the windows are the ones given: whether each owner runs with its window is its configuration, not on the bus (link.v1 §2.11, §5)

"#]]
    );
    let n = notes(&fx::face_check_clean());
    assert!(n.contains("tombstone windows not asked"), "{n}");
    let out = ndjson(&fx::face_check());
    let kinds: Vec<String> = out
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| v.get("row").and_then(|r| r.as_str()).map(str::to_string))
        .collect();
    assert_eq!(
        kinds,
        [
            "face",
            "finding",
            "finding",
            "window",
            "difference",
            "difference"
        ]
    );
    let envelope: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
    assert_eq!(envelope["report"], "face-check");
    assert_eq!(envelope["judgement"]["answer"], "established");
    assert_eq!(envelope["comparison"]["answer"], "established");
    assert!(envelope.get("windows").is_none(), "the windows are rows");

    // The plan's warnings and refusals (#1173): rows after the verdict's,
    // and neither the table nor the notes, which `plan_notes` says them
    // before.
    let mut warned = fx::face_check_clean();
    warned.warnings.push(zenkey_fleet::report::AclWarning {
        kind: zenkey_fleet::report::AclWarningKind::FacePolicy,
        about: Some("radio".into()),
        text: "no_arq at arq: …".into(),
        cite: "link.v2 §2.1".into(),
    });
    warned
        .face_warnings
        .push(zenkey_fleet::report::LinkFinding::new(
            zenkey_model::link::Code::OwnerHeartbeatDenied,
            Some("radio"),
            "lab/radio-a",
        ));
    warned.refusals.push(zenkey_fleet::report::AclRefusal {
        principal: "ghost".into(),
        reason: "it runs service \"h9/tc\", which the enrollment does not declare".into(),
        cite: "§11.1".into(),
    });
    assert_eq!(table(&warned), table(&fx::face_check_clean()));
    assert_eq!(notes(&warned), notes(&fx::face_check_clean()));
    let out = ndjson(&warned);
    let rows: Vec<serde_json::Value> = out
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let kinds: Vec<&str> = rows.iter().map(|r| r["row"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["face", "warning", "face_warning", "refusal"]);
    assert_eq!(
        rows[2],
        serde_json::json!({
            "row": "face_warning",
            "code": "owner_heartbeat_denied",
            "severity": "warning",
            "face": "radio",
            "at": "lab/radio-a",
        })
    );
    let envelope: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
    for key in ["warnings", "face_warnings", "refusals"] {
        assert!(envelope.get(key).is_none(), "{key} are rows");
    }
    assert_eq!(envelope["judgement"]["answer"], "not_established");
}

/// The explanation answers per direction with the rules that decided, deny
/// first, and its ndjson is one row per direction, tagged with the flow.
#[test]
fn an_acl_explain_answers_per_direction() {
    assert_data_eq!(
        table(&fx::acl_explain()),
        str![[r#"
frontend  query  zk2/*/tc/tc.netif.v1/state/**
  ingress  ALLOWED            consume-in:ops/frontend includes it for query on ingress
      ✓ consume-in:ops/frontend  allow  zk2/*/tc/tc.netif.v1/state/**  (consume)
  egress   denied by default  no rule of frontend's policies includes zk2/*/tc/tc.netif.v1/state/** for query on egress: default_permission deny

"#]]
    );
    let out = ndjson(&fx::acl_explain());
    let rows: Vec<serde_json::Value> = out
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["flow"], "ingress");
    assert_eq!(rows[0]["decision"], "allowed");
    assert_eq!(rows[0]["via"][0]["grant"], "consume");
    assert_eq!(rows[1]["flow"], "egress");
    assert_eq!(rows[1]["decision"], "denied_by_default");
}
// ── The zenctl-local families ─────────────────────────────────────────────
//
// Their fixtures are here rather than in `zenkey-report-fixtures`: that crate
// cannot see a `KeyRelation`, and it must not enable the `decode` feature
// `GenReport` lives behind (#204).

#[test]
fn a_key_relation_carries_its_convention_note_once() {
    let no = zenctl::render::KeyRelation {
        op: zenctl::render::KeyOp::Includes,
        a: "v1/**".into(),
        b: "v1/h-3fa9/@rpc/sysinfo/introspect".into(),
        answer: false,
        note: Some("`**` never crosses an `@`-chunk (core §1.3)".into()),
    };
    assert_data_eq!(
        table(&no),
        str![[r#"
no — v1/** does not include all of v1/h-3fa9/@rpc/sysinfo/introspect
`**` never crosses an `@`-chunk (core §1.3)

"#]]
    );
    // Once: the note is a field of this report, so returning it from `notes()`
    // as well would put the same sentence in the document twice.
    let line = ndjson(&no);
    let doc: serde_json::Value = serde_json::from_str(line.trim()).unwrap();
    assert!(doc.get("note").is_some());
    assert!(doc.get("notes").is_none(), "not twice: {doc}");
}

/// `key canon` is a filter: `$(zenctl key canon "$x")` has to be the answer
/// and nothing else.
#[test]
fn a_key_canon_prints_the_answer_alone_when_it_changed() {
    let changed = zenctl::render::KeyCanon {
        input: "v1/**/**/a".into(),
        canon: "v1/**/a".into(),
        changed: true,
    };
    assert_eq!(table(&changed), "v1/**/a\n");
    let same = zenctl::render::KeyCanon {
        input: "v1/**/a".into(),
        canon: "v1/**/a".into(),
        changed: false,
    };
    assert_eq!(table(&same), "v1/**/a is already canonical\n");
}

/// `zenctl hostid` (#719): the system leads, alone on its line, then where
/// it came from and every input read. An id from the shared file has no v1
/// origin, and the note says why, in every format.
#[test]
fn a_hostid_report_leads_with_the_system() {
    use zenctl::render::{HostIdInput, HostIdReport, V1Origin};
    let input = |path: &str, outcome: &str| HostIdInput {
        path: path.into(),
        outcome: outcome.into(),
    };
    let r = HostIdReport {
        system: "h-504c6767c349".into(),
        from: "/var/lib/zk2/hostid".into(),
        salt: "zk2-hostid-v1".into(),
        inputs: vec![
            input("/etc/machine-id", "refused"),
            input("/var/lib/dbus/machine-id", "absent"),
            input("/var/lib/zk2/hostid", "id"),
        ],
        v1: vec![V1Origin {
            salt: "tcgui-host-id-v1".into(),
            origin: None,
        }],
    };
    assert_data_eq!(
        table(&r),
        str![[r#"
h-504c6767c349
from                        /var/lib/zk2/hostid
salt                        zk2-hostid-v1
  /etc/machine-id           refused
  /var/lib/dbus/machine-id  absent
  /var/lib/zk2/hostid       id
v1 tcgui-host-id-v1         no mapping

"#]]
    );
    assert_data_eq!(
        notes(&r),
        str![[r#"
the id came from the shared file, which no v1 application read: this host's v1 origins have no mapping by derivation

"#]]
    );
    assert_data_eq!(
        ndjson(&r),
        str![[r#"
{"from":"/var/lib/zk2/hostid","notes":[{"text":"the id came from the shared file, which no v1 application read: this host's v1 origins have no mapping by derivation"}],"report":"hostid","salt":"zk2-hostid-v1","system":"h-504c6767c349"}
{"outcome":"refused","path":"/etc/machine-id","row":"input"}
{"outcome":"absent","path":"/var/lib/dbus/machine-id","row":"input"}
{"outcome":"id","path":"/var/lib/zk2/hostid","row":"input"}
{"row":"v1_origin","salt":"tcgui-host-id-v1"}

"#]]
    );
}

/// `zenctl catalog check` (#980 C1c, core §8.6): the id leads, alone on
/// its line, then the file, the epoch and its instant, the lineage and
/// the succession, every entry with whether it is in hand, and each
/// revision in hand the catalog lacks, with what to do about it.
#[test]
fn a_catalog_report_leads_with_its_id() {
    use zenctl::render::{
        CatalogAncestor, CatalogEntryRow, CatalogMissing, CatalogReport, CatalogSuccession,
    };
    let entry = |index, iface: &str, held| CatalogEntryRow {
        index,
        iface: iface.into(),
        contract: format!("sha256:{}", "ab".repeat(32)),
        held: Some(held),
    };
    let r = CatalogReport {
        path: "catalog.json".into(),
        refused: None,
        id: Some("9da7c4a4".into()),
        epoch: Some(1_767_225_600),
        epoch_utc: Some("2026-01-01T00:00:00Z".into()),
        lineage: vec![CatalogAncestor {
            id: "0a90fd61".into(),
            entries: 1,
        }],
        entries: vec![entry(0, "modem.v3", true), entry(1, "camera.v1", false)],
        succession: Some(CatalogSuccession {
            previous: "0a90fd61".into(),
            verdict: "succeeds".into(),
            detail: None,
        }),
        missing: vec![CatalogMissing {
            iface: "health.v1".into(),
            contract: format!("sha256:{}", "cd".repeat(32)),
        }],
        judged: true,
    };
    assert!(r.finding(), "a revision in hand it lacks");
    assert_data_eq!(
        table(&r),
        str![[r#"
9da7c4a4
file      catalog.json
epoch     1767225600 (2026-01-01T00:00:00Z)
succeeds  0a90fd61 (1 entries)
previous  0a90fd61 (succeeds)
  0  modem.v3   sha256:abababababababababababababababababababababababababababababababab  held
  1  camera.v1  sha256:abababababababababababababababababababababababababababababababab  not held
  missing  health.v1  sha256:cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd

"#]]
    );
    assert_data_eq!(
        notes(&r),
        str![[r#"
a revision the catalog lacks has no index a far side can read: append it with `zk2 catalog add` and provision the successor (core §8.6)

"#]]
    );
    assert_data_eq!(
        ndjson(&r),
        str![[r#"
{"epoch":1767225600,"epoch_utc":"2026-01-01T00:00:00Z","id":"9da7c4a4","lineage":[{"entries":1,"id":"0a90fd61"}],"notes":[{"text":"a revision the catalog lacks has no index a far side can read: append it with `zk2 catalog add` and provision the successor (core §8.6)"}],"path":"catalog.json","report":"catalog","succession":{"previous":"0a90fd61","verdict":"succeeds"}}
{"contract":"sha256:abababababababababababababababababababababababababababababababab","held":true,"iface":"modem.v3","index":0,"row":"entry"}
{"contract":"sha256:abababababababababababababababababababababababababababababababab","held":false,"iface":"camera.v1","index":1,"row":"entry"}
{"contract":"sha256:cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd","iface":"health.v1","row":"missing"}

"#]]
    );
}

/// `check schema` over zk2 (#612, FJ8b): the three verdicts each have
/// their own word, the violations follow one per line, and nothing to say
/// is *absent* in the document, not an empty list meaning the same thing.
#[test]
fn a_schema_check_names_its_verdict_and_omits_what_it_lacks() {
    use zenkey_fleet::report::{Conformance, PayloadCheck};
    let valid = PayloadCheck {
        iface: "tc.netif.v1".into(),
        fingerprint: actfx::fp(),
        resource: "state/interfaces/{ns}/{iface}".into(),
        member: "type".into(),
        declared: "json:NetworkInterface".into(),
        encoding: None,
        size: 58,
        conformance: Conformance::Valid,
        value: None,
    };
    let doc: serde_json::Value = serde_json::from_str(ndjson(&valid).trim()).unwrap();
    assert_eq!(
        doc,
        serde_json::json!({
            "report": "schema-check",
            "iface": "tc.netif.v1",
            "fingerprint": actfx::fp(),
            "resource": "state/interfaces/{ns}/{iface}",
            "member": "type",
            "declared": "json:NetworkInterface",
            "size": 58,
            "conformance": {"state": "valid"},
        }),
        "no encoding given and no value kept: both absent"
    );
    assert_eq!(
        table(&valid),
        "json:NetworkInterface tc.netif.v1@sha256:4f534f534f534f53… \
         state/interfaces/{ns}/{iface} type: valid (58 B)\n"
    );

    let invalid = PayloadCheck {
        conformance: Conformance::Invalid {
            violations: vec!["/is_up: expected boolean".into()],
        },
        ..valid.clone()
    };
    let t = table(&invalid);
    assert!(t.contains("type: invalid (58 B)"), "{t}");
    assert!(t.contains("\n  /is_up: expected boolean"), "{t}");

    let undecodable = PayloadCheck {
        encoding: Some("application/cbor".into()),
        conformance: Conformance::Undecodable {
            declared: "json:NetworkInterface".into(),
            reason: "not CBOR".into(),
        },
        ..valid
    };
    let t = table(&undecodable);
    assert!(
        t.contains("type: undecodable (58 B, read as application/cbor)"),
        "the encoding read as is stated when given:\n{t}"
    );
    assert!(t.contains("\n  not CBOR"), "{t}");
}

/// The cache is this tool's own disk footprint, and a script is a user:
/// `cache show --format json | jq -r .dir` is the point of the command (#54).
#[test]
fn a_cache_report_names_its_directory_in_both_formats() {
    let full = zenctl::render::CacheReport {
        dir: "/home/u/.cache/zenkey-explorer/lab/slices".into(),
        listed: vec![String::new(), "prod".into()],
        seen: vec![
            zenctl::render::CachedNamespace {
                namespace: String::new(),
                services: 1,
                ifaces: 1,
            },
            zenctl::render::CachedNamespace {
                namespace: "prod".into(),
                services: 3,
                ifaces: 2,
            },
        ],
    };
    assert_data_eq!(
        table(&full),
        str![[r#"
/home/u/.cache/zenkey-explorer/lab/slices
  (empty)  1 service(s), 1 interface(s)
  prod     3 service(s), 2 interface(s)
namespaces listed: (empty), prod

"#]]
    );
    let doc: serde_json::Value =
        serde_json::from_str(ndjson(&full).lines().next().unwrap()).unwrap();
    assert_eq!(doc["dir"], "/home/u/.cache/zenkey-explorer/lab/slices");
    assert_eq!(doc["namespaces"], 2);

    let empty = zenctl::render::CacheReport {
        dir: "/home/u/.cache/zenkey-explorer/default/slices".into(),
        listed: vec![],
        seen: vec![],
    };
    assert!(notes(&empty).contains("falls back to the static command tree"));
}

/// A GET's coverage claim is exactly its selector and its window, and a silent
/// one has to say so — four different silences, not one, a router's access
/// control refusing it among them (core §11.2).
#[test]
fn a_get_with_no_replies_names_the_four_silences() {
    let silent = zenctl::render::GetReport {
        selector: "acme/zk2/**".into(),
        timeout_s: 5.0,
        elided: 0,
        answers: vec![],
    };
    let n = notes(&silent);
    assert!(n.contains("Nothing may hold it"), "{n}");
    // A refusal by a router's access control is silence too (core §11.2).
    assert!(n.contains("access control may have refused it"), "{n}");
    assert!(n.contains("the four are different"), "{n}");
    let doc: serde_json::Value =
        serde_json::from_str(ndjson(&silent).lines().next().unwrap()).unwrap();
    assert_eq!(doc["selector"], "acme/zk2/**");
    // `5.0`: the seconds unification (#218) — see the budget window above.
    assert_eq!(doc["timeout_s"], 5.0);
}

/// #765: a GET that heard an owner's tombstone counts it among its answers
/// — a deletion is a reply, not silence — and its `answer` row is the row
/// `get` builds for one: `"delete": true`, with no value and no byte count,
/// so it never reads as an empty put. (The table shapes are pinned beside
/// the verb, `cmd/get.rs`, where the human form is drawn.)
#[test]
fn a_get_that_heard_a_tombstone_draws_a_deletion_row() {
    let key = "acme/zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0";
    let mut deleted = zenkey_fleet::SampleRow::of_key(key);
    deleted.encoding = Some("zenoh/bytes".into());
    deleted.delete = true;
    let report = zenctl::render::GetReport {
        selector: key.into(),
        timeout_s: 5.0,
        elided: 0,
        answers: vec![serde_json::to_value(&deleted).expect("a row serializes")],
    };
    assert_data_eq!(
        ndjson(&report),
        str![[r#"
{"answers":1,"report":"get","selector":"acme/zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0","timeout_s":5.0}
{"delete":true,"encoding":"zenoh/bytes","key":"acme/zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0","row":"answer"}

"#]]
    );
    assert!(
        !notes(&report).contains("no replies"),
        "a tombstone is an answer"
    );
}

/// A mock owner still publishes, so the plan is a dry run made visible
/// before anything is brought up — the `replay --dry-run` precedent — and
/// it says where the synthetic marker rides: the descriptor's `meta`, not a
/// sample's attachment (#612, FJ8a).
#[test]
fn a_gen_plan_states_every_key_and_where_the_marker_rides() {
    use zenkey_fleet::report::{GenInterface, GenPlan, GenPlanEntry, MemberSource, QosView};
    use zenkey_model::authoring::{Congestion, Kind, Priority, Reliability};
    let stream = GenPlanEntry {
        iface: "tc.netif.v1".into(),
        resource: "stream/bandwidth/{ns}/{iface}".into(),
        kind: Kind::Stream,
        key: "zk2/host-a/tc/tc.netif.v1/stream/bandwidth/ns-1/iface-1".into(),
        values: [
            ("iface".to_owned(), vec!["iface-1".to_owned()]),
            ("ns".to_owned(), vec!["ns-1".to_owned()]),
        ]
        .into(),
        members: MemberSource::Default,
        declared: "json:BandwidthUpdate".into(),
        encoding: "application/json".into(),
        qos: Some(QosView {
            reliability: Reliability::BestEffort,
            congestion: Congestion::Drop,
            priority: Priority::Data,
            express: false,
        }),
        rate_hz: Some(1.0),
        events_cap: None,
        member_token: false,
        note: Some("synthetic members (name them with --member)".into()),
    };
    let op = GenPlanEntry {
        resource: "@op/diagnostics".into(),
        kind: Kind::Operation,
        key: "zk2/host-a/tc/tc.netif.v1/@op/diagnostics".into(),
        values: Default::default(),
        members: MemberSource::Fixed,
        declared: "json:DiagnosticsResponse".into(),
        qos: None,
        rate_hz: None,
        note: Some("answers each call with one synthesized response".into()),
        ..stream.clone()
    };
    let plan = GenPlan {
        address: "host-a/tc".into(),
        interfaces: vec![GenInterface {
            iface: "tc.netif.v1".into(),
            fingerprint: format!("sha256:{}", "4f".repeat(32)),
        }],
        duration_s: 10.0,
        seed: 42,
        marker: serde_json::json!({"synthetic": true, "tool": "zenctl gen", "seed": 42}),
        entries: vec![stream, op],
    };
    assert_data_eq!(
        table(&plan),
        str![[r#"
plan: a mock owner at host-a/tc implementing tc.netif.v1@sha256:4f4f4f4f4f4f4f4f…, for 10s (seed 42)
  zk2/host-a/tc/tc.netif.v1/stream/bandwidth/ns-1/iface-1 [json:BandwidthUpdate, application/json] 1.00 Hz, qos data/drop/best_effort
    ↳ synthetic members (name them with --member)
  zk2/host-a/tc/tc.netif.v1/@op/diagnostics [json:DiagnosticsResponse, application/json] answers calls
    ↳ answers each call with one synthesized response

"#]]
    );
    let n = notes(&plan);
    assert!(n.contains("meta carries the synthetic marker"), "{n}");
    assert!(n.contains("<param>-1"), "{n}");
    // The envelope counts the entries; the entries are the rows.
    let lines: Vec<serde_json::Value> = ndjson(&plan)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines[0]["report"], "gen-plan");
    assert_eq!(lines[0]["entries"], 2);
    assert_eq!(lines[0]["marker"]["synthetic"], true);
    assert_eq!(lines[1]["row"], "entry");

    let report = zenkey_fleet::report::GenReport {
        address: "host-a/tc".into(),
        instance: "0123456789abcdef".into(),
        duration_s: 5.0,
        entries: 12,
        sent: 240,
        calls: 3,
        failed: 2,
        refused: 0,
        standing_by: 0,
        roles: Default::default(),
        first_errors: vec!["zk2/host-a/tc/tc.netif.v1/state/namespaces: clock ahead".into()],
    };
    assert_data_eq!(
        table(&report),
        str![[r#"
host-a/tc as instance 0123456789abcdef: sent 240 sample(s) over 5.0s across 12 entr(y|ies), answered 3 call(s); 2 not sent
  ✗  zk2/host-a/tc/tc.netif.v1/state/namespaces: clock ahead

"#]]
    );
    assert!(notes(&report).contains("counted, never skipped"));
    assert!(
        !notes(&report).contains("refused"),
        "no refusal, no word of one"
    );
    // A write the runtime's budget refused is its own count (#744).
    let refused = zenkey_fleet::report::GenReport {
        failed: 0,
        refused: 1,
        standing_by: 0,
        roles: Default::default(),
        first_errors: vec!["zk2/host-a/tc/tc.netem.v1/events/applied: refused (core §2.7)".into()],
        ..report
    };
    assert_data_eq!(
        table(&refused),
        str![[r#"
host-a/tc as instance 0123456789abcdef: sent 240 sample(s) over 5.0s across 12 entr(y|ies), answered 3 call(s); 0 not sent, 1 refused by the runtime's budget
  ✗  zk2/host-a/tc/tc.netem.v1/events/applied: refused (core §2.7)

"#]]
    );
    let n = notes(&refused);
    assert!(
        n.contains("1 write(s) refused by the runtime's own budget"),
        "{n}"
    );
    assert!(!n.contains("not sent —"), "{n}");
    // redundancy.v1 (#841, RC): a candidate says its role, and what it held
    // back while it stood by, never as a failure.
    let standby = zenkey_fleet::report::GenReport {
        address: "lab/catalog".into(),
        failed: 0,
        refused: 0,
        sent: 0,
        calls: 0,
        standing_by: 120,
        roles: [("zs.catalog.v1".to_owned(), "standby".to_owned())].into(),
        first_errors: vec![],
        ..refused
    };
    assert_data_eq!(
        table(&standby),
        str![[r#"
lab/catalog as instance 0123456789abcdef: sent 0 sample(s) over 5.0s across 12 entr(y|ies), answered 0 call(s); 0 not sent
  redundancy.v1: zs.catalog.v1 standby; 120 write(s) held back while it stood by

"#]]
    );
    let v = serde_json::to_value(&standby).unwrap();
    assert_eq!(v["roles"]["zs.catalog.v1"], "standby");
    assert_eq!(v["standing_by"], 120);
}

/// Every `Render` impl is drawn somewhere in this file — the mechanical floor
/// #201 asks for, rather than a habit.
///
/// It reads the `FAMILY` constants out of `render/impls/` as text, because a
/// trait impl cannot be enumerated at runtime. That is coarser than reflection
/// and finer than nothing: adding a family fails here until somebody has
/// written down what it draws, which is the moment to write the snapshot.
///
/// `COVERED` is not a second source of truth — it is a checklist, and the
/// assertion is that the checklist and the code agree.
#[test]
fn every_render_impl_is_drawn_somewhere_in_this_file() {
    const COVERED: &[&str] = &[
        "acl-check",
        "acl-explain",
        "acl-plan",
        "admin-graph",
        "admin-routers",
        "alarms",
        "arbitration",
        "bench",
        "cache",
        "cache-action",
        "catalog",
        "compat",
        "config",
        "config-act",
        "conform",
        "context",
        "context-action",
        "context-list",
        "desired",
        "doctor",
        "expect",
        "face-check",
        "field",
        "gen",
        "gen-plan",
        "get",
        "graph",
        "health",
        "hostid",
        "iface-list",
        "iface-show",
        "key-canon",
        "key-relation",
        "namespace-list",
        "operation",
        "probe",
        "rate",
        "record",
        "redundancy",
        "replay",
        "schema-check",
        "schema-show",
        "scout",
        "service-list",
        "service-show",
        "snapshot",
        "snapshot-diff",
        "state",
        "storage-check",
        "storage-explain",
        "storage-list",
        "storage-plan",
        "telemetry",
        "timeline",
        "timing",
        "why",
    ];

    fn families(dir: &std::path::Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("the impls directory") {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                families(&path, out);
                continue;
            }
            let src = std::fs::read_to_string(&path).expect("an impl file");
            for line in src.lines() {
                if let Some(rest) = line.trim().strip_prefix("const FAMILY: &'static str = \"")
                    && let Some(name) = rest.split('"').next()
                {
                    out.push(name.to_string());
                }
            }
        }
    }

    let mut found = Vec::new();
    families(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/render/impls"),
        &mut found,
    );
    found.sort();
    // `watch` wraps another family and takes its rendering wholesale, so it
    // has no drawing of its own to pin; `cmd/watch.rs` owns its one test.
    assert_eq!(
        found, COVERED,
        "a Render impl was added or removed without the checklist in this test \
         moving with it — and the moment to write its snapshot is now, while \
         you still remember what it draws"
    );
}

/// The other half of the mechanical floor (observer §8.2): every family
/// whose verb subscribes or GETs states its observed scope — what was asked,
/// and over what window — as data (`Render::scope`), not only as prose in a
/// note. The checklist below is the list of observing families; adding an
/// observing verb means adding its fixture here, which is the moment to
/// decide what its scope claim is.
#[test]
fn every_observing_family_states_its_scope() {
    fn scoped<R: Render>(r: &R) -> zenctl::render::ObservedScope {
        r.scope().unwrap_or_else(|| {
            panic!(
                "{} subscribes or GETs and must state its observed scope",
                R::FAMILY
            )
        })
    }

    // Window-bearing subscribers.
    let s = scoped(&fx::expect_report());
    assert_eq!(s.asked, ["zk2/*/tc/tc.netif.v1/stream/bandwidth/*/*"]);
    assert_eq!(s.window_s, Some(5.0));
    let s = scoped(&fx::field_report());
    assert_eq!(s.window_s, Some(30.0));
    let s = scoped(&zenctl::render::RateView {
        report: &fx::rate_report(),
        bandwidth: false,
    });
    assert_eq!(s.window_s, Some(10.0));
    scoped(&fx::record_report());
    // The timeline's scope is every selector it watched, over the window;
    // a `.zrec` window has no `window_s` (nothing was asked, O4).
    let s = scoped(&fx::timeline_report_arrival());
    assert_eq!(s.asked, ["acme/zk2/**"]);
    assert_eq!(s.window_s, Some(10.0));

    // A snapshot's window is its collection span — the tooling guide §5 fact
    // every rendering states (#219).
    let s = scoped(&fx::snapshot_report());
    assert_eq!(s.asked, ["acme/zk2/*/*/*/state/**"]);
    assert_eq!(s.window_s, Some(1.25));

    // The doctor's scope is what it read: presence in the namespace, the
    // admin space in none, and the owners' health.v1 state (#721, PF).
    let s = scoped(&fx::doctor_report());
    assert_eq!(
        s.asked,
        [
            "zk2/*/*/@zk/**",
            "@/*/router",
            "zk2/*/*/health.v1/state/**",
            "zk2/*/*/config.v1/state/**"
        ]
    );
    assert_eq!(s.window_s, None);
    // `health` (#721, PF): presence, the readings' GET, the window's
    // subscriptions, over the window.
    let s = scoped(&fx::health_report());
    assert_eq!(s.asked.len(), 4);
    assert_eq!(s.window_s, Some(31.0));
    // `config get` (#768, CC): presence, the GET, a replay, no window; an
    // act: its one key, waiting its timeout.
    let s = scoped(&fx::config_report());
    assert_eq!(s.asked.len(), 3);
    assert_eq!(s.window_s, None);
    let s = scoped(&fx::config_act_pending());
    assert_eq!(s.asked, ["zk2/lab/rf0/config.v1/@op/set/radio"]);
    assert_eq!(s.window_s, Some(2.0));
    // `storage gen --check` sweeps the admin space once, no window.
    let s = scoped(&fx::storage_check());
    assert_eq!(
        s.asked,
        ["@/*/router/status/plugins/storage_manager/storages/**"]
    );
    assert_eq!(s.window_s, None);

    // GET-shaped asks: the wait is the window (R5/P1's `timeout_s`).
    // A probe subscribes like a consumer, and reads presence only to
    // attribute a silence: both are what it asked.
    let s = scoped(&fx::probe_report());
    assert_eq!(
        s.asked,
        [
            "zk2/host-a/tc/tc.netif.v1/state/interfaces/*/*",
            "zk2/host-a/tc/@zk/alive/tc.netif.v1/**"
        ]
    );
    assert_eq!(s.window_s, Some(5.0));
    let s = scoped(&zenctl::render::GetReport {
        selector: "acme/zk2/*/*/*/state/**".into(),
        timeout_s: 5.0,
        elided: 0,
        answers: vec![],
    });
    assert_eq!(s.asked, ["acme/zk2/*/*/*/state/**"]);
    scoped(&fx::bench_report());

    // Sweeps: asked is the claim; a one-shot sweep has no window.
    scoped(&fx::scout_report());
    let s = scoped(&fx::router_list());
    assert_eq!(s.window_s, None);
    let report = fx::topology();
    scoped(&zenctl::render::TopologyView { report: &report });
    // `check conform` (#703): what the suite put to the bus, over its
    // window.
    let s = scoped(&fx::conform_report());
    assert_eq!(s.asked.len(), 3);
    assert_eq!(s.window_s, Some(5.0));
    // `desired` (#840, DD): presence, the reports and the slices, over the
    // window a target may be behind for.
    let s = scoped(&fx::desired_report());
    assert_eq!(s.asked.len(), 3);
    assert_eq!(s.window_s, Some(10.0));
    // `why` (#702): what the ladder put to the bus — presence, the key, the
    // archives after a silence — and no window unless a stream was heard.
    let s = scoped(&fx::why_report_silent());
    assert_eq!(
        s.asked,
        [
            "zk2/host-a/tc/@zk/**",
            "zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0",
            "zk2/*/*/@zk/alive/archive.v1/**"
        ]
    );
    assert_eq!(s.window_s, None);
    // With the instance join (#705), the presence selector it read too.
    let report = fx::topology_with_instances();
    let s = scoped(&zenctl::render::TopologyView { report: &report });
    assert_eq!(s.asked, ["@/*/router", "zk2/*/*/@zk/**"]);
    // zk2's acts and reads (#612, FJ5): the keys a call or a state GET
    // went out on, over its reply wait.
    let s = scoped(&actfx::value());
    assert_eq!(s.asked, ["zk2/host-a/tc/tc.netif.v1/@op/diagnostics"]);
    assert_eq!(s.window_s, Some(5.0));
    let s = scoped(&actfx::state(
        zenkey_fleet::report::StateReading::Current,
        vec![],
    ));
    assert_eq!(s.asked, ["zk2/host-a/tc/tc.netif.v1/state/interfaces/*/*"]);
    // zk2's presence reads (#612, FJ4): one liveliness selector, no window —
    // namespaced for the resolved verbs, across namespaces for `namespace
    // list`.
    let s = scoped(&zk2fx::catalog().services());
    assert_eq!(s.asked, ["zk2/*/*/@zk/**"]);
    assert_eq!(s.window_s, None);
    scoped(&zk2fx::catalog().service(&"host-a/tc".parse().expect("an address")));
    scoped(&zk2fx::catalog().ifaces());
    scoped(&zk2fx::iface_view());
    scoped(&zk2fx::catalog().graph());
    let s = scoped(&zk2fx::namespace_listing());
    assert_eq!(s.asked, ["**/zk2/*/*/@zk/instance/*"]);

    // And the deliberate negatives: replay *publishes*; it observes nothing,
    // so a scope claim would be an invented observation — and a snapshot
    // diff opens no session at all (its two spans ride the envelope).
    assert!(fx::replay_report().scope().is_none());
    assert!(fx::snapshot_diff().scope().is_none());
    // A revision's schemas and a comparison of two read bundles and files:
    // whatever was retrieved to get them, the reports observe nothing.
    assert!(zk2fx::schema_view().scope().is_none());
    assert!(zk2fx::compat_report().scope().is_none());
}

/// The context family, which until #242 had no machine surface at all.
///
/// The two things worth pinning are the three-state base — a stored empty
/// base (`""`, the legal bus-root deployment) must not read like an unset one
/// — and the *flat* json envelope, because the whole point is
/// `zenctl context show --format json | jq -r .base`.
#[test]
fn a_context_list_keeps_an_empty_base_distinct_from_an_absent_one() {
    let list = zenctl::render::ContextList {
        path: "/home/u/.config/zenkey-explorer/config.toml".into(),
        contexts: vec![
            zenctl::render::ContextRow {
                name: "lab".into(),
                current: true,
                base: Some("zensight".into()),
                connect: vec!["tcp/127.0.0.1:7447".into()],
            },
            zenctl::render::ContextRow {
                name: "root".into(),
                current: false,
                // A deployment, not an absence.
                base: Some(String::new()),
                connect: vec![],
            },
            zenctl::render::ContextRow {
                name: "unset".into(),
                current: false,
                base: None,
                connect: vec![],
            },
        ],
    };
    assert_data_eq!(
        table(&list),
        str![[r#"
* lab    base=zensight  connect=["tcp/127.0.0.1:7447"]
  root   base=""  connect=[]
  unset  base=-  connect=[]

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&list)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines[0]["contexts"], 3);
    assert_eq!(
        lines[2]["base"], "",
        "the empty base is carried, not dropped"
    );
    assert!(
        lines[3].get("base").is_none(),
        "an unset base is absent, never null (observer §1)"
    );
}

#[test]
fn a_context_show_puts_the_settings_flat_on_the_envelope() {
    let show = zenctl::render::ContextShow {
        name: "lab".into(),
        current: true,
        context: zenkey_explorer_config::StoredContext {
            base: Some("zensight".into()),
            connect: vec!["tcp/127.0.0.1:7447".into()],
            timeout: Some(30),
            ..Default::default()
        },
    };
    assert_data_eq!(
        table(&show),
        str![[r#"
base = "zensight"
connect = ["tcp/127.0.0.1:7447"]
timeout = 30

"#]]
    );
    let doc: serde_json::Value =
        serde_json::from_str(ndjson(&show).lines().next().unwrap()).unwrap();
    assert_eq!(
        doc["base"], "zensight",
        "`jq -r .base`, not `.context.base`"
    );
    assert_eq!(doc["name"], "lab");
    assert_eq!(doc["current"], true);
}

/// The four file-changing verbs answer "it happened", which is an envelope and
/// a sentence — no rows, and nothing on the table.
#[test]
fn a_context_action_is_an_envelope_and_a_sentence() {
    let created = zenctl::render::ContextAction {
        action: "created",
        name: "lab".into(),
        current: true,
    };
    assert_eq!(table(&created), "", "nothing to draw");
    assert!(notes(&created).contains(r#"created context "lab" (selected)"#));
    let removed = zenctl::render::ContextAction {
        action: "removed",
        name: "lab".into(),
        current: false,
    };
    assert!(
        !notes(&removed).contains("selected"),
        "a removed context is not the selected one"
    );
}

/// `cache clear` has two outcomes that used to differ only in prose. `existed`
/// is what a script branches on: removing a cache that was not there is the
/// desired end state, and not the same event.
#[test]
fn a_cache_clear_says_whether_there_was_anything_to_clear() {
    let removed = zenctl::render::CacheAction {
        action: "cleared",
        dir: "/home/u/.cache/zenkey-explorer/lab/slices".into(),
        services: None,
        existed: true,
    };
    assert!(notes(&removed).starts_with("removed /home/u"));
    let absent = zenctl::render::CacheAction {
        action: "cleared",
        dir: "/home/u/.cache/zenkey-explorer/lab/slices".into(),
        services: None,
        existed: false,
    };
    assert!(notes(&absent).contains("does not exist — nothing to clear"));
    let doc: serde_json::Value =
        serde_json::from_str(ndjson(&absent).lines().next().unwrap()).unwrap();
    assert_eq!(doc["existed"], false);
    assert!(
        doc.get("services").is_none(),
        "clear counts nothing — absent, not zero (observer §1)"
    );
}

// ── The storage-plan families (#393) ──────────────────────────────────────

/// The plan as a table: one row per volume and storage, the derivation and
/// every warning as detail lines, the refusal as a note — and, on the wire,
/// the same facts under `row` tags.
#[test]
fn a_storage_plan_shows_its_derivations_and_names_its_refusals() {
    assert_data_eq!(
        table(&fx::storage_plan()),
        str![[r#"
storage plan for namespace "acme"

volumes:
  fs        fs        durable · latest
  influxdb  influxdb  durable · all     url="http://localhost:8086"

storages:
  events      acme/zk2/*/*/*/events/**       fs (latest)     replicated, complete
    strip acme/zk2
    gc lifespan 86400 s (period 30 s): zenoh's default 86400 s — no contract declares a tombstone lifetime to derive one from
    ! overlap: overlaps links (acme/zk2/*/*/*/events/link/**): a GET under both selectors is answered by both (tooling guide §8.4)
  links       acme/zk2/*/*/*/events/link/**  fs (latest)
    strip acme/zk2
    gc lifespan 3600 s (period 30 s): declared gc_lifespan_s 3600
    ! complete_refused: complete = true refused: it is not replicated — emitted as false (tooling guide §8.4)
    ! overlap: overlaps events (acme/zk2/*/*/*/events/**): a GET under both selectors is answered by both (tooling guide §8.4)
  timeseries  acme/zk2/*/*/*/stream/**       influxdb (all)
    strip acme/zk2
    gc lifespan 86400 s (period 30 s): zenoh's default 86400 s — no contract declares a tombstone lifetime to derive one from
    ! retention_is_the_databases: retention is the database's policy, not zenoh config (tooling guide §8.4)

"#]]
    );
    let notes = notes(&fx::storage_plan());
    assert!(notes.contains("refused storage plant:"), "{notes}");
    assert!(notes.contains("3 storage(s) on 2 volume(s) planned, 1 refused"));
    let out = ndjson(&fx::storage_plan());
    let mut lines = out.lines();
    let envelope: serde_json::Value = serde_json::from_str(lines.next().unwrap()).unwrap();
    assert_eq!(envelope["report"], "storage-plan");
    assert!(
        envelope.get("registry").is_none(),
        "v1's registry claim left at FJ9"
    );
    assert!(
        envelope.get("storages").is_none(),
        "rows do not ride the envelope"
    );
    let kinds: Vec<String> = lines
        .map(|l| {
            serde_json::from_str::<serde_json::Value>(l).unwrap()["row"]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "volume", "volume", "storage", "storage", "storage", "refusal"
        ]
    );
}

/// The check: one line per finding, the unjudged comparison as a coverage
/// note, and the empty admin sweep as a non-verdict rather than a pass.
#[test]
fn a_storage_check_draws_each_finding_and_keeps_unjudged_apart() {
    assert_data_eq!(
        table(&fx::storage_check()),
        str![[r#"
storage check for namespace "acme" against the admin space: 3 planned, 3 observed row(s) — 4 finding(s)
  ✗ events@aabbccdd  strip_prefix differs          planned acme/zk2, observed acme
  ✗ events@aabbccdd  gc.lifespan below the plan's  planned 86400, observed 600
  ✗ timeseries       missing                       planned acme/zk2/*/*/*/stream/**
  ✗ state@aabbccdd   extra                         observed acme/zk2/*/*/*/state/**

"#]]
    );
    assert!(notes(&fx::storage_check()).contains("not judged, which is not the same as agreeing"));
    let out = ndjson(&fx::storage_check());
    let envelope: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
    assert_eq!(envelope["judgement"]["answer"], "established");
    assert_eq!(out.lines().count(), 5, "envelope + four findings");

    assert_data_eq!(
        table(&fx::storage_check_unobservable()),
        str![[r#"
storage check for namespace "acme" against the admin space: 3 planned, 0 observed row(s) — no verdict — the admin space answered no storages

"#]]
    );
    assert!(notes(&fx::storage_check_unobservable()).contains("observer §2"));
}

/// #704: a plan derived from an enrollment names where each union storage
/// came from, and every list the derivation keeps — interfaces whose
/// contract was not given, interfaces without events, archives never
/// planned, the S4 refusal — reaches the notes, a script included, each
/// its own sentence; the derived storage's row carries `derived`.
#[test]
fn an_enrolled_storage_plan_names_its_union_storages_and_what_it_left_out() {
    let plan = fx::storage_plan_enrolled();
    assert_data_eq!(
        table(&plan),
        str![[r#"
storage plan for namespace "acme"

volumes:
  memory  memory  volatile · latest
    ! implicit_volume: no deployment file names an [events] volume: volatile (tooling guide §8.4)

storages:
  events-tc.netem.v1-applied  acme/zk2/*/*/tc.netem.v1/events/applied/*  memory (latest)
    union storage for tc.netem.v1 events/applied, implemented by h-20609002f7b6/tc, h-3fa9c2d41b7e/tc
    strip acme/zk2
    gc lifespan 604800 s (period 30 s): the contract's retention for tc.netem.v1 events/applied, 7d (604800 s, spec §2.6)
    ! retention_not_enforced: the contract's retention (7d) bounds a replay, not this storage (spec §2.6)

"#]]
    );
    let said = notes(&plan);
    for want in [
        "refused storage latest:",
        "from the enrollment: 1 union storage(s)",
        "not planned: nav.v2",
        "tc.netif.v1 declare(s) no event resource",
        "archive ground/archive: not planned",
    ] {
        assert!(said.contains(want), "{want:?} in {said}");
    }
    let lines: Vec<serde_json::Value> = ndjson(&plan)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one object per line"))
        .collect();
    let envelope = &lines[0];
    assert_eq!(
        envelope["enrollment"]["archives"],
        serde_json::json!(["ground/archive"])
    );
    let notes_text = envelope["notes"].to_string();
    assert!(
        notes_text.contains("not planned: nav.v2") && notes_text.contains("archive ground/archive"),
        "a script reads what was left out: {envelope}"
    );
    let storage = lines.iter().find(|l| l["row"] == "storage").expect("a row");
    assert_eq!(storage["derived"]["resource"], "events/applied");
    let refusal = lines.iter().find(|l| l["row"] == "refusal").expect("a row");
    assert_eq!(refusal["cite"], "spec §4.2 S4");
}

/// #704: a check against a router file names the file, carries no zid on
/// its findings, keeps a storage on owners' state its own kind, and claims
/// no scope on the bus — a file is read, not observed.
#[test]
fn a_storage_check_against_a_file_names_it_and_its_s4_finding() {
    let check = fx::storage_check_file();
    assert_data_eq!(
        table(&check),
        str![[r#"
storage check for namespace "acme" against router.json5: 1 planned, 2 observed row(s) — 3 finding(s)
  ✗ events-tc.netem.v1-applied  gc.lifespan below the plan's  planned 604800, observed 86400
  ✗ latest                      extra                         observed acme/zk2/*/*/*/state/**
  ✗ latest                      on owners' state (S4)         observed acme/zk2/*/*/*/state/** (intersects `acme/zk2/*/*/*/state/**`, spec §4.2 S4)

"#]]
    );
    assert!(notes(&check).contains("what zenohd would run"));
    assert!(check.scope().is_none(), "a file is not a bus observation");
    let out = ndjson(&check);
    let envelope: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
    assert_eq!(envelope["source"], "file");
    assert!(out.contains("\"kind\":\"on_owner_state\""), "{out}");
}

/// `--explain`: the taker with its reason, or the reason there is none.
#[test]
fn a_storage_explain_names_the_taker_or_the_reason() {
    assert_data_eq!(
        table(&fx::storage_explain()),
        str![[r#"
acme/zk2/host-a/tc/tc.netif.v1/events/reset/01k0
  → events  acme/zk2/*/*/*/events/**  includes it
      its selector under namespace "acme": acme/zk2/*/*/*/events/** includes every key it names; stored under strip_prefix "acme/zk2" on volume fs (latest)

"#]]
    );
    assert_data_eq!(
        table(&fx::storage_explain_none()),
        str![[r#"
acme/plant/line-1/temp
  none: no planned storage's selector includes it; refused storage(s) plant would have

"#]]
    );
    let out = ndjson(&fx::storage_explain_none());
    let envelope: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
    assert_eq!(envelope["refused_takers"], serde_json::json!(["plant"]));
    assert_eq!(out.lines().count(), 1, "no takers, no rows");
}

// ── The consumers join (#224) ─────────────────────────────────────────────

// ── The metrics surface (#228) ───────────────────────────────────────────────

// ── zk2 (#612, FJ4) ────────────────────────────────────────────────────────
//
// The zk2 reports are built here, from the repository's own contracts
// (`examples/zk2/.history`) and a presence read written out by hand, through
// the fleet's real projections (`Catalog`, `Revision::schema_view`,
// `compat`): `zenkey-report-fixtures` sees neither `zenkey-model` nor the
// catalog, and a hand-built view could not catch the projection drifting
// from what it renders.

mod zk2fx {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    use serde_json::json;
    use zenkey_fleet::report::{CompatReport, IfaceView, NamespaceListing, SchemaView};
    use zenkey_fleet::{Catalog, ContractSet, DescriptorRead, ObservedPresence};
    use zenkey_model::descriptor::Descriptor;

    fn examples() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/zk2")
    }

    /// Every published revision, as `--contracts examples/zk2/.history`.
    ///
    /// Loaded once a process. [`fp`] and [`current`] each ask for it, a
    /// [`catalog`] asks them a dozen times, and loading the history is
    /// seconds of a debug build: `every_observing_family_states_its_scope`
    /// spent 53 s of CPU reloading it (#1151).
    pub fn contracts() -> ContractSet {
        static SET: std::sync::OnceLock<ContractSet> = std::sync::OnceLock::new();
        SET.get_or_init(|| {
            let (set, problems) = ContractSet::load_path(&examples().join(".history"));
            assert!(problems.is_empty(), "{problems:?}");
            set
        })
        .clone()
    }

    /// The current revision of `iface`, as `contracts()` holds it: its
    /// authoring file's, under a mapping of `examples/zk2/` or a profile's
    /// standard contract. The history holds two revisions of most since
    /// #978's F4 and F5 moved them to `freshness.v2`.
    pub fn current(iface: &str) -> std::sync::Arc<zenkey_fleet::Revision> {
        let id: zenkey_model::grammar::IfaceId = iface.parse().expect("an interface");
        let (name, _) = iface.rsplit_once(".v").expect("<name>.v<N>");
        let file = ["tcgui", "walkthrough", "zensight", "zenoh-modem"]
            .iter()
            .map(|d| examples().join(d).join(format!("{iface}.toml")))
            .chain([examples().join(format!("../../spec/profiles/{name}/{iface}.toml"))])
            .find(|p| p.is_file())
            .unwrap_or_else(|| panic!("{iface} has an authoring file"));
        let l = zenkey_model::contract::load_path(&file);
        let c = l.contract.unwrap_or_else(|| panic!("{}", l.report));
        let fp = zenkey_model::canonical::Fingerprint::of(&c).to_string();
        contracts()
            .of_iface(&id)
            .find(|r| r.fingerprint().to_string() == fp)
            .cloned()
            .unwrap_or_else(|| panic!("{iface} {fp} is published"))
    }

    /// The fingerprint of `iface`'s current revision.
    pub fn fp(iface: &str) -> String {
        current(iface).fingerprint().to_string()
    }

    fn fp16(iface: &str) -> String {
        fp(iface)["sha256:".len()..][..16].to_owned()
    }

    fn descriptor(service: &str, instance: &str, rest: serde_json::Value) -> Descriptor {
        let mut v = json!({
            "format": "zk2-descriptor/0.1",
            "service": service,
            "instance": instance,
            "interfaces": [],
        });
        v.as_object_mut()
            .expect("an object")
            .extend(rest.as_object().expect("an object").clone());
        serde_json::from_value(v).expect("a descriptor")
    }

    pub const TC_A: &str = "8f3a5c2e9b1d4f70";
    pub const CAM: &str = "0000000000000002";
    pub const GUI: &str = "0000000000000003";
    pub const TC_B: &str = "0000000000000004";

    /// One presence read: host-a's tc backend by token and descriptor,
    /// a camera serving `health.v1` in the tokenless set, the tcgui
    /// frontend binding two roles (one of which selects nothing), and
    /// host-b's tc backend, whose descriptor did not answer.
    pub fn catalog() -> Catalog {
        let keys: Vec<String> = vec![
            format!("zk2/host-a/tc/@zk/instance/{TC_A}"),
            format!(
                "zk2/host-a/tc/@zk/alive/tc.netif.v1/{TC_A}/{}",
                fp16("tc.netif.v1")
            ),
            format!(
                "zk2/host-a/tc/@zk/alive/tc.netem.v1/{TC_A}/{}",
                fp16("tc.netem.v1")
            ),
            format!("zk2/vehicle-01/cam-front/@zk/instance/{CAM}"),
            format!(
                "zk2/vehicle-01/cam-front/@zk/alive/camera.v1/{CAM}/{}",
                fp16("camera.v1")
            ),
            format!("zk2/ws-01/tcgui-frontend/@zk/instance/{GUI}"),
            format!("zk2/host-b/tc/@zk/instance/{TC_B}"),
            format!(
                "zk2/host-b/tc/@zk/alive/tc.netif.v1/{TC_B}/{}",
                fp16("tc.netif.v1")
            ),
        ];
        let mut o = ObservedPresence::from_keys("zk2/*/*/@zk/**", &keys, true);
        let served = |addr: &str, inst: &str, d: Descriptor| {
            (
                (addr.parse().expect("addr"), inst.parse().expect("id")),
                DescriptorRead::Served(Box::new(d)),
            )
        };
        o.descriptors = Some(BTreeMap::from([
            served(
                "host-a/tc",
                TC_A,
                descriptor(
                    "host-a/tc",
                    TC_A,
                    json!({
                        "interfaces": [
                            {
                                "iface": "tc.netif.v1",
                                "contract": fp("tc.netif.v1"),
                                "minor": 1,
                                "unavailable": [{"resource": "@op/diagnostics", "cause": "config", "reason": "disabled here"}],
                                "cardinality": {"state/interfaces/{ns}/{iface}": 8},
                            },
                            {"iface": "tc.netem.v1", "contract": fp("tc.netem.v1"), "minor": 1},
                        ],
                        "capabilities": ["shaping"],
                    }),
                ),
            ),
            served(
                "vehicle-01/cam-front",
                CAM,
                descriptor(
                    "vehicle-01/cam-front",
                    CAM,
                    json!({"interfaces": [
                        {"iface": "camera.v1", "contract": fp("camera.v1"), "minor": 0},
                        {"iface": "health.v1", "contract": fp("health.v1"), "minor": 1, "token": false},
                    ]}),
                ),
            ),
            served(
                "ws-01/tcgui-frontend",
                GUI,
                descriptor(
                    "ws-01/tcgui-frontend",
                    GUI,
                    json!({"requires": [
                        {"role": "netif", "interface": "tc.netif.v1", "bindings": ["*/tc"]},
                        {"role": "scenario", "interface": "tc.scenario.v1", "bindings": ["*/tc"]},
                    ]}),
                ),
            ),
            (
                (
                    "host-b/tc".parse().expect("addr"),
                    TC_B.parse().expect("id"),
                ),
                DescriptorRead::Silent,
            ),
        ]));
        Catalog::new(&o)
    }

    /// `iface show tc.netif.v1`, its revision held from `--contracts`.
    pub fn iface_view() -> IfaceView {
        catalog().iface(&"tc.netif.v1".parse().expect("iface"), &contracts())
    }

    /// `schema show tc.netif.v1 bandwidth/{ns}/{iface}`.
    pub fn schema_view() -> SchemaView {
        let r = current("tc.netif.v1");
        r.schema_view(Some("bandwidth/{ns}/{iface}"), true)
            .expect("the resource is declared")
    }

    /// `compat tc.netif.v1 tests/cmd/fixtures/zk2/review/tc.netif.v1.toml
    /// --contracts examples/zk2/.history`: one review change.
    pub fn compat_report() -> CompatReport {
        use zenkey_fleet::report::{CompatSide, ContractSource};
        let old = current("tc.netif.v1");
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/cmd/fixtures/zk2/review/tc.netif.v1.toml");
        let l = zenkey_model::contract::load_path(&path);
        let new = l.contract.unwrap_or_else(|| panic!("{}", l.report));
        zenkey_fleet::compat(
            (
                CompatSide {
                    input: "tc.netif.v1".into(),
                    source: ContractSource::History,
                    iface: "tc.netif.v1".into(),
                    fingerprint: old.fingerprint().to_string(),
                },
                &zenkey_model::compat::Revision::of_bundle(old.bundle()),
            ),
            (
                CompatSide {
                    input: "tests/cmd/fixtures/zk2/review/tc.netif.v1.toml".into(),
                    source: ContractSource::File,
                    iface: "tc.netif.v1".into(),
                    fingerprint: zenkey_model::canonical::Fingerprint::of(&new).to_string(),
                },
                &zenkey_model::compat::Revision::of(&new),
            ),
        )
    }

    /// `namespace list` over the bus root and one two-chunk namespace.
    pub fn namespace_listing() -> NamespaceListing {
        let keys: Vec<String> = vec![
            format!("zk2/host-a/tc/@zk/instance/{TC_A}"),
            format!("site/prod/zk2/host-a/tc/@zk/instance/{TC_A}"),
            format!("site/prod/zk2/host-b/tc/@zk/instance/{TC_B}"),
            format!("site/prod/zk2/host-b/tc/@zk/instance/{CAM}"),
        ];
        zenkey_fleet::namespaces(zenkey_fleet::NAMESPACE_SELECTOR, &keys, true)
    }
}

#[test]
fn a_service_listing_keeps_the_token_and_the_descriptor_apart() {
    let listing = zk2fx::catalog().services();
    assert_data_eq!(
        table(&listing),
        str![[r#"
host-a/tc
  instance 8f3a5c2e9b1d4f70                    descriptor served
    tc.netem.v1              1e7f691aeb09b124  sha256:1e7f691aeb09b124…  minor 1
    tc.netif.v1              3d688f1b0d4864a7  sha256:3d688f1b0d4864a7…  minor 1

host-b/tc
  instance 0000000000000004                    descriptor silent
    tc.netif.v1              3d688f1b0d4864a7  —

vehicle-01/cam-front
  instance 0000000000000002                    descriptor served
    camera.v1                0f66b421dc6decf2  sha256:0f66b421dc6decf2…  minor 0
    health.v1                tokenless         sha256:60a4374513172609…  minor 1

ws-01/tcgui-frontend
  instance 0000000000000003                    descriptor served

"#]]
    );
    assert_data_eq!(
        notes(&listing),
        str![[r#"
4 service(s), 4 instance(s).
one service in full: zenctl service show <system>/<service>

"#]]
    );
    // One row per instance, tagged and carrying its address; the envelope
    // leads with the completeness claim.
    let out = ndjson(&listing);
    let first: serde_json::Value =
        serde_json::from_str(out.lines().next().expect("an envelope")).expect("json");
    assert_eq!(first["report"], "service-list");
    assert_eq!(first["complete"], true);
    let rows: Vec<serde_json::Value> = out
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str(l).expect("json"))
        .collect();
    assert_eq!(rows.len(), 4, "{out}");
    assert!(
        rows.iter()
            .all(|r| r["row"] == "instance" && r["address"].is_string())
    );
}

#[test]
fn a_service_view_lays_its_descriptor_out() {
    let view = zk2fx::catalog().service(&"host-a/tc".parse().expect("an address"));
    assert_data_eq!(
        table(&view),
        str![[r#"
host-a/tc  instance 8f3a5c2e9b1d4f70
  descriptor: served (zk2-descriptor/0.1)
  interfaces
    tc.netem.v1  1e7f691aeb09b124  sha256:1e7f691aeb09b1245f64385b83d4631db5de783b947d48c1f616a913b4f1c459  minor 1
    tc.netif.v1  3d688f1b0d4864a7  sha256:3d688f1b0d4864a7732171b9eab633ee2bc532f4f952f6d308ec605cd0762840  minor 1
      unavailable @op/diagnostics (config): disabled here
      cardinality state/interfaces/{ns}/{iface} ≤ 8
  capabilities: shaping

"#]]
    );
    // An address presence did not show: no instance, and the note says
    // why that is not a verdict — and that the verb exits 2.
    let none = zk2fx::catalog().service(&"host-z/tc".parse().expect("an address"));
    assert!(table(&none).is_empty());
    let n = notes(&none);
    assert!(
        n.contains("silence is not a verdict, and this exits 2"),
        "{n}"
    );
}

#[test]
fn an_iface_listing_names_providers_consumers_and_revisions() {
    let listing = zk2fx::catalog().ifaces();
    assert_data_eq!(
        table(&listing),
        str![[r#"
INTERFACE       PROVIDERS                          CONSUMERS             REVISIONS
camera.v1       vehicle-01/cam-front                                     sha256:0f66b421dc6decf2…
health.v1       vehicle-01/cam-front  [tokenless]                        sha256:60a4374513172609…
tc.netem.v1     host-a/tc                                                sha256:1e7f691aeb09b124…
tc.netif.v1     host-a/tc, host-b/tc               ws-01/tcgui-frontend  sha256:3d688f1b0d4864a7…
tc.scenario.v1                                     ws-01/tcgui-frontend

"#]]
    );
    assert_data_eq!(
        notes(&listing),
        str![[r#"
5 interface(s).
one interface in full: zenctl iface show <iface>[@<fingerprint>]
1 instance(s) did not serve a readable descriptor (host-b/tc@0000000000000004 silent): their roles, and any interface they provide without a token, are missing here (spec §8.1)

"#]]
    );
}

#[test]
fn an_iface_view_shows_exposure_and_the_contract_resources() {
    let view = zk2fx::iface_view();
    assert_data_eq!(
        table(&view),
        str![[r#"
tc.netif.v1

providers
  host-a/tc@8f3a5c2e9b1d4f70  3d688f1b0d4864a7  sha256:3d688f1b0d4864a7…  minor 1
    exposes @op/interfaces/{ns}/{iface}/set, state/interfaces/{ns}/{iface}, state/namespaces, stream/bandwidth/{ns}/{iface}
    unavailable @op/diagnostics (config): disabled here
    cardinality state/interfaces/{ns}/{iface} ≤ 8
  host-b/tc@0000000000000004  3d688f1b0d4864a7  —
    exposes — (needs its descriptor and its revision in hand)

consumers
  ws-01/tcgui-frontend@0000000000000003  role netif  ← */tc

revision sha256:3d688f1b0d4864a7732171b9eab633ee2bc532f4f952f6d308ec605cd0762840
  named by host-a/tc@8f3a5c2e9b1d4f70
  contract: held (history)
  uses freshness.v2
  resources
    @op/diagnostics                  operation  json:DiagnosticsRequest → json:DiagnosticsResponse                           fanout allowed serving exclusive replies one interactive_high idempotent
    @op/interfaces/{ns}/{iface}/set  operation  json:InterfaceControlRequest → json:InterfaceControlResponse | json:TcError  fanout forbidden serving exclusive replies one interactive_high
      cardinality ≤ 1024
    state/interfaces/{ns}/{iface}    state      json:NetworkInterface                                                        reliable block data
      cardinality ≤ 1024
    state/namespaces                 state      json:Namespaces                                                              reliable block data
    stream/bandwidth/{ns}/{iface}    stream     json:BandwidthUpdate                                                         best_effort drop data
      cardinality ≤ 1024
  schemas
    tc  jsonschema  sha256:b1e64344ce96a42218cc0ed0f45d72d6f601c46c6639d39c67a78e686d28054e

"#]]
    );
    let out = ndjson(&view);
    for kind in ["provider", "consumer", "revision", "undescribed"] {
        assert!(
            out.contains(&format!(r#""row":"{kind}""#)),
            "{kind} rows are tagged: {out}"
        );
    }
}

#[test]
fn a_graph_draws_bindings_and_the_roles_that_select_nothing() {
    let graph = zk2fx::catalog().graph();
    assert_data_eq!(
        table(&graph),
        str![[r#"
bindings
  ws-01/tcgui-frontend  netif  tc.netif.v1  → host-a/tc
  ws-01/tcgui-frontend  netif  tc.netif.v1  → host-b/tc

roles that select no provider present now
  ws-01/tcgui-frontend  scenario  tc.scenario.v1  ← */tc

services
  host-a/tc             1 instance(s)  provides tc.netem.v1, tc.netif.v1
  host-b/tc             1 instance(s)  provides tc.netif.v1
  vehicle-01/cam-front  1 instance(s)  provides camera.v1, health.v1
  ws-01/tcgui-frontend  1 instance(s)  provides nothing

"#]]
    );
    assert_data_eq!(
        notes(&graph),
        str![[r#"
4 service(s), 2 binding(s).
edges come from declared bindings and present providers, never from traffic; a role with no edge is shown, and judging it is `doctor`'s
1 instance(s) did not serve a readable descriptor (host-b/tc@0000000000000004 silent): their roles, and any interface they provide without a token, are missing here (spec §8.1)

"#]]
    );
    // A plain comparison: Graphviz's `\n` is a backslash, which a snapshot
    // would normalize as a path separator.
    assert_eq!(
        zenctl::render::graph_dot(&graph),
        r#"digraph zk2 {
  rankdir=LR;
  node [shape=box];
  "host-a/tc" [label="host-a/tc\ntc.netem.v1, tc.netif.v1"];
  "host-b/tc" [label="host-b/tc\ntc.netif.v1"];
  "vehicle-01/cam-front" [label="vehicle-01/cam-front\ncamera.v1, health.v1"];
  "ws-01/tcgui-frontend" [label="ws-01/tcgui-frontend"];
  "host-a/tc" -> "ws-01/tcgui-frontend" [label="netif (tc.netif.v1)"];
  "host-b/tc" -> "ws-01/tcgui-frontend" [label="netif (tc.netif.v1)"];
  unbound0 [shape=point];
  unbound0 -> "ws-01/tcgui-frontend" [style=dashed, label="scenario (tc.scenario.v1) ← */tc: no provider"];
}
"#
    );
}

#[test]
fn a_schema_view_lists_members_then_documents() {
    let view = zk2fx::schema_view();
    let t = table(&view);
    // The member rows are pinned; the JSON Schema document is the bundle's
    // own and long, so only its presence is.
    assert_data_eq!(
        t.lines().take(2).collect::<Vec<_>>().join("\n"),
        str![[r#"
tc.netif.v1 sha256:3d688f1b0d4864a7732171b9eab633ee2bc532f4f952f6d308ec605cd0762840  (history)
  stream/bandwidth/{ns}/{iface}  type  json:BandwidthUpdate  sha256:b1e64344ce96a422…
"#]]
    );
    assert!(t.contains("\"BandwidthUpdate\""), "{t}");
    let out = ndjson(&view);
    assert!(out.contains(r#""row":"artifact""#), "{out}");
}

#[test]
fn a_compat_report_names_each_side_and_its_class() {
    let report = zk2fx::compat_report();
    assert_data_eq!(
        table(&report),
        str![[r#"
old  tc.netif.v1  sha256:3d688f1b0d4864a7…  history  tc.netif.v1
new  tc.netif.v1  sha256:b345eaa479da5fdc…  file     tests/cmd/fixtures/zk2/review/tc.netif.v1.toml

review  cardinality_changed  resources."bandwidth/{ns}/{iface}"
  `cardinality` changed

review

"#]]
    );
    // Parsed rather than snapshotted: the finding's `at` carries escaped
    // quotes, and a snapshot normalizes backslashes as path separators.
    let lines: Vec<serde_json::Value> = ndjson(&report)
        .lines()
        .map(|l| serde_json::from_str(l).expect("json"))
        .collect();
    assert_eq!(
        lines,
        [
            serde_json::json!({
                "report": "compat",
                "class": "review",
                "old": {
                    "input": "tc.netif.v1",
                    "source": "history",
                    "iface": "tc.netif.v1",
                    "fingerprint": zk2fx::fp("tc.netif.v1"),
                },
                "new": {
                    "input": "tests/cmd/fixtures/zk2/review/tc.netif.v1.toml",
                    "source": "file",
                    "iface": "tc.netif.v1",
                    "fingerprint": report.new.fingerprint,
                },
            }),
            serde_json::json!({
                "row": "finding",
                "class": "review",
                "rule": "cardinality_changed",
                "at": "resources.\"bandwidth/{ns}/{iface}\"",
                "detail": "`cardinality` changed",
            }),
        ]
    );
}

#[test]
fn a_namespace_listing_spells_the_bus_root() {
    let listing = zk2fx::namespace_listing();
    assert_data_eq!(
        table(&listing),
        str![[r#"
(empty)    1 service(s)  1 instance(s)  host-a/tc
site/prod  2 service(s)  3 instance(s)  host-a/tc, host-b/tc

"#]]
    );
    assert_data_eq!(
        ndjson(&listing),
        str![[r#"
{"complete":true,"report":"namespace-list","selector":"**/zk2/*/*/@zk/instance/*"}
{"instances":1,"namespace":"","row":"namespace","services":["host-a/tc"]}
{"instances":3,"namespace":"site/prod","row":"namespace","services":["host-a/tc","host-b/tc"]}

"#]]
    );
}

/// The completeness claim (spec §8.1) rides every presence family, in
/// every format: a read that ran to its timeout is possibly incomplete,
/// never a quiet short list.
#[test]
fn an_incomplete_presence_read_says_so_in_every_format() {
    let mut listing = zk2fx::catalog().services();
    listing.complete = false;
    let n = notes(&listing);
    assert!(n.contains("possibly incomplete"), "{n}");
    // Its time may have run out at either bound, and the listing does not
    // keep which, so both are named, the interests timeout by its key
    // (core §8.1, 0.41; #882).
    assert!(
        n.contains("ran to its timeout or to its session's interests timeout")
            && n.contains("routing/interests/timeout")
            && n.contains("raise --timeout, and the interests timeout above it"),
        "{n}"
    );
    listing.cut_off_during = true;
    let n = notes(&listing);
    assert!(
        n.contains(zenkey_fleet::CUT_OFF_DURING) && !n.contains("interests timeout"),
        "a cut is said as a cut: {n}"
    );
    listing.cut_off_during = false;
    let out = ndjson(&listing);
    let envelope: serde_json::Value =
        serde_json::from_str(out.lines().next().expect("an envelope")).expect("json");
    assert_eq!(envelope["complete"], false);
    assert!(
        envelope["notes"]
            .as_array()
            .is_some_and(|ns| ns.iter().any(|n| n["text"]
                .as_str()
                .is_some_and(|t| t.contains("possibly incomplete")))),
        "{envelope}"
    );
    let mut graph = zk2fx::catalog().graph();
    graph.complete = false;
    let dot = zenctl::render::graph_dot(&graph);
    assert!(dot.contains("possibly incomplete"), "{dot}");
    assert!(dot.contains("interests timeout"), "{dot}");
}

// ── zk2's acts and reads (#612, FJ5) ─────────────────────────────────────────

mod actfx {
    use std::collections::BTreeMap;

    use serde_json::json;
    use zenkey_fleet::report::{
        CallMode, EnvelopeView, OperationAnswer, OperationReport, PayloadRendering,
        PresenceAttribution, Rendered, ReplierView, RepliesView, ResolvedResource,
        SelectionPresence, SilenceView, Stamp, StateReading, StateReport, StateRow, StateValue,
        Unresolved,
    };

    pub fn fp() -> String {
        format!("sha256:{}", "4f53".repeat(16))
    }

    pub fn reply(
        key: &str,
        member: &str,
        resource: &str,
        value: serde_json::Value,
    ) -> PayloadRendering {
        PayloadRendering {
            key: key.into(),
            size: serde_json::to_vec(&value).expect("json").len(),
            resource: Some(ResolvedResource {
                iface: "tc.netif.v1".into(),
                fingerprint: fp(),
                resource: resource.into(),
                member: member.into(),
                values: BTreeMap::new(),
            }),
            rendered: Rendered::Value {
                declared: "json:DiagnosticsResponse".into(),
                value,
                epoch_assumed: None,
                dated: None,
                bounds: None,
            },
        }
    }

    pub fn call(answer: OperationAnswer, mode: CallMode, address: &str) -> OperationReport {
        OperationReport {
            address: address.into(),
            iface: "tc.netif.v1".into(),
            fingerprint: fp(),
            operation: "@op/diagnostics".into(),
            values: BTreeMap::new(),
            selectors: vec![format!("zk2/{address}/tc.netif.v1/@op/diagnostics")],
            mode,
            timeout_s: 5.0,
            request_epoch_assumed: None,
            answer,
        }
    }

    pub fn value() -> OperationReport {
        let key = "zk2/host-a/tc/tc.netif.v1/@op/diagnostics";
        call(
            OperationAnswer::Value {
                reply: reply(key, "response", "@op/diagnostics", json!({"ok": true})),
                mark: None,
            },
            CallMode::Concrete,
            "host-a/tc",
        )
    }

    /// The as-of mark of an owner answering in the value and error forms
    /// (core §5.1, #980's C4b).
    pub fn mark() -> zenkey_fleet::report::InbandStamp {
        zenkey_fleet::report::InbandStamp {
            run: "0001".into(),
            seq: 7,
        }
    }

    pub fn value_in_form() -> OperationReport {
        let key = "zk2/host-a/tc/tc.netif.v1/@op/diagnostics";
        call(
            OperationAnswer::Value {
                reply: reply(key, "response", "@op/diagnostics", json!({"ok": true})),
                mark: Some(mark()),
            },
            CallMode::Concrete,
            "host-a/tc",
        )
    }

    pub fn refused_in_form() -> OperationReport {
        call(
            OperationAnswer::Refused {
                envelope: EnvelopeView {
                    code: "busy".into(),
                    message: String::new(),
                    cause: None,
                    detail: None,
                    mark: Some(mark()),
                },
            },
            CallMode::Concrete,
            "host-a/tc",
        )
    }

    pub fn refused() -> OperationReport {
        call(
            OperationAnswer::Refused {
                envelope: EnvelopeView {
                    code: "app".into(),
                    message: "the kernel refused".into(),
                    cause: None,
                    detail: Some(Rendered::Value {
                        declared: "json:TcError".into(),
                        value: json!({"kind": "kernel"}),
                        epoch_assumed: None,
                        dated: None,
                        bounds: None,
                    }),
                    mark: None,
                },
            },
            CallMode::Concrete,
            "host-a/tc",
        )
    }

    pub fn silent(presence: PresenceAttribution) -> OperationReport {
        call(
            OperationAnswer::Silent {
                silence: SilenceView {
                    attempts: 3,
                    transport: Some("zenoh/string: Timeout".into()),
                    presence,
                },
            },
            CallMode::Concrete,
            "host-a/tc",
        )
    }

    pub fn fanout() -> OperationReport {
        let (k1, k2) = (
            "zk2/host-a/tc/tc.netif.v1/@op/diagnostics",
            "zk2/host-b/tc/tc.netif.v1/@op/diagnostics",
        );
        let replier = |addr: &str, key: &str, summaries: usize| ReplierView {
            address: addr.into(),
            key: key.into(),
            values: BTreeMap::new(),
            replies: vec![reply(
                key,
                "response",
                "@op/diagnostics",
                json!({"ok": true}),
            )],
            summaries: (0..summaries)
                .map(|_| reply(key, "summary", "@op/diagnostics", json!({"n": 1})))
                .collect(),
            marks: vec![],
            possibly_partial: Some(summaries != 1),
        };
        call(
            OperationAnswer::Replies {
                replies: RepliesView {
                    summary_declared: true,
                    repliers: vec![replier("host-a/tc", k1, 1), replier("host-b/tc", k2, 2)],
                    refusals: vec![EnvelopeView {
                        code: "busy".into(),
                        message: "a scan is running".into(),
                        cause: None,
                        detail: None,
                        mark: None,
                    }],
                    transport: vec![],
                    discarded: 1,
                    presence: SelectionPresence {
                        selector: "zk2/*/tc/@zk/alive/tc.netif.v1/**".into(),
                        complete: true,
                        unheard: vec!["host-c/tc".into()],
                        error: None,
                    },
                },
            },
            CallMode::Fanout,
            "*/tc",
        )
    }

    pub fn state(reading: StateReading, rows: Vec<StateRow>) -> StateReport {
        StateReport {
            reading,
            address: "host-a/tc".into(),
            iface: "tc.netif.v1".into(),
            fingerprint: fp(),
            resource: "state/interfaces/{ns}/{iface}".into(),
            values: BTreeMap::new(),
            selectors: vec!["zk2/host-a/tc/tc.netif.v1/state/interfaces/*/*".into()],
            archive: (reading == StateReading::LastKnown).then(|| "ground/archive".into()),
            timeout_s: 5.0,
            rows,
            snapshots: Vec::new(),
        }
    }

    pub fn rows(last_known: bool) -> Vec<StateRow> {
        let key = "zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0";
        let gone = "zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth9";
        vec![
            StateRow {
                key: key.into(),
                value: StateValue::Value {
                    payload: Box::new(PayloadRendering {
                        rendered: Rendered::Value {
                            declared: "json:NetworkInterface".into(),
                            value: json!({"is_up": true}),
                            epoch_assumed: None,
                            dated: None,
                            bounds: None,
                        },
                        ..reply(
                            key,
                            "type",
                            "state/interfaces/{ns}/{iface}",
                            json!({"is_up": true}),
                        )
                    }),
                },
                // Kept beside the rendering, and drawn nowhere (#765).
                bytes: Some(zenoh::bytes::ZBytes::from(&br#"{"is_up":true}"#[..])),
                inband: Some(zenkey_fleet::report::InbandStamp {
                    run: "0003".into(),
                    seq: 12,
                }),
                timestamp: Some(Stamp {
                    time: "2026-10-08T12:00:00.000000000Z".into(),
                    clock: "a1b2c3".into(),
                }),
                last_confirmation: None,
                confirmed: last_known.then_some(false),
                identity: last_known.then(|| json!({"iface": "tc.netif.v1"})),
            },
            StateRow {
                key: gone.into(),
                value: StateValue::Deleted,
                bytes: None,
                inband: None,
                timestamp: None,
                last_confirmation: None,
                confirmed: last_known.then_some(true),
                identity: None,
            },
        ]
    }

    pub fn structural() -> PayloadRendering {
        PayloadRendering {
            key: "zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0".into(),
            size: 3,
            resource: None,
            rendered: Rendered::Structural {
                why: Unresolved::ContractNotHeld { fingerprint: fp() },
                value: None,
                text: "abc".into(),
            },
        }
    }
}

/// O5's four cases are four first words in a table and four `answer` tags
/// in a document: a value, an envelope, a malformed envelope and silence
/// never read as one another (spec §5.1, the tooling guide's §2).
#[test]
fn a_call_keeps_a_value_an_envelope_and_silence_apart() {
    use zenkey_fleet::report::PresenceAttribution;
    assert_data_eq!(
        table(&actfx::value()),
        str![[r#"
call host-a/tc tc.netif.v1@sha256:4f534f534f534f53… @op/diagnostics  (one address, 5s)
key    zk2/host-a/tc/tc.netif.v1/@op/diagnostics
value  json:DiagnosticsResponse {"ok":true}

"#]]
    );
    assert_data_eq!(
        table(&actfx::refused()),
        str![[r#"
call host-a/tc tc.netif.v1@sha256:4f534f534f534f53… @op/diagnostics  (one address, 5s)
refused  app — the kernel refused
  detail: json:TcError {"kind":"kernel"}

"#]]
    );
    let silent = actfx::silent(PresenceAttribution::NoTokenVisible);
    assert_data_eq!(
        table(&silent),
        str![[r#"
call host-a/tc tc.netif.v1@sha256:4f534f534f534f53… @op/diagnostics  (one address, 5s)
no answer  after 3 attempt(s) — zenoh/string: Timeout
presence   no token of the service is visible to this reader: it may be gone, or this reader may not see its presence (a refused read is empty too)

"#]]
    );
    let tag = |r: &zenkey_fleet::report::OperationReport| -> serde_json::Value {
        serde_json::from_str::<serde_json::Value>(ndjson(r).lines().next().expect("a line"))
            .expect("json")["answer"]
            .clone()
    };
    assert_eq!(
        [
            tag(&actfx::value()),
            tag(&actfx::refused()),
            tag(&silent),
            tag(&actfx::fanout())
        ],
        ["value", "refused", "silent", "replies"].map(serde_json::Value::from)
    );
    // Silence is a note in every format, and only silence is.
    assert!(notes(&silent).contains("never \"no such operation\""));
    assert!(notes(&actfx::value()).is_empty());
    assert!(ndjson(&silent).contains(r#""presence":"no_token_visible""#));
    assert_eq!(actfx::value().exit_code(), 0);
    assert_eq!(actfx::refused().exit_code(), 1);
    assert_eq!(silent.exit_code(), 2);
}

/// An owner answering in the value and error forms (core §5.1, §5.2,
/// #980's C4b): each answer says its as-of mark, an error form with no
/// message says none, and the documents carry `mark` where a reply in no
/// form, or a refusal made before any wire, carries nothing.
#[test]
fn a_call_in_the_forms_says_its_as_of_mark() {
    assert_data_eq!(
        table(&actfx::value_in_form()),
        str![[r#"
call host-a/tc tc.netif.v1@sha256:4f534f534f534f53… @op/diagnostics  (one address, 5s)
key    zk2/host-a/tc/tc.netif.v1/@op/diagnostics
value  json:DiagnosticsResponse {"ok":true}
       as of run 0001, seq 7

"#]]
    );
    assert_data_eq!(
        table(&actfx::refused_in_form()),
        str![[r#"
call host-a/tc tc.netif.v1@sha256:4f534f534f534f53… @op/diagnostics  (one address, 5s)
refused  busy
  as of run 0001, seq 7

"#]]
    );
    let doc = |r: &zenkey_fleet::report::OperationReport| -> serde_json::Value {
        serde_json::from_str(ndjson(r).lines().next().expect("a line")).expect("json")
    };
    assert_eq!(
        doc(&actfx::value_in_form())["mark"],
        serde_json::json!({"run": "0001", "seq": 7})
    );
    assert_eq!(
        doc(&actfx::refused_in_form())["envelope"],
        serde_json::json!({"code": "busy", "message": "", "mark": {"run": "0001", "seq": 7}})
    );
    assert!(
        doc(&actfx::value()).get("mark").is_none(),
        "no form, no mark"
    );
    assert!(doc(&actfx::refused())["envelope"].get("mark").is_none());
}

/// Silence is attributed through presence as what this reader could see
/// (§8.1, 0.8): every attribution has its own sentence, and "no token
/// visible" never claims the service is gone.
#[test]
fn a_silence_is_attributed_as_what_the_reader_could_see() {
    use zenkey_fleet::report::PresenceAttribution as P;
    let line = |p: P| {
        table(&actfx::silent(p))
            .lines()
            .find(|l| l.starts_with("presence"))
            .expect("a presence line")
            .to_owned()
    };
    let lines: std::collections::BTreeSet<String> = [
        P::Present,
        P::InstanceOnly,
        P::NoTokenVisible,
        P::Unknown,
        P::Unobservable,
    ]
    .into_iter()
    .map(line)
    .collect();
    assert_eq!(lines.len(), 5, "{lines:#?}");
    assert!(line(P::NoTokenVisible).contains("visible to this reader"));
    assert!(line(P::Unknown).contains("may be incomplete"));
}

/// A fan-out's values are attributed by their key; its envelopes are not,
/// because a `reply_err` carries none; a replier that did not end with one
/// summary is possibly partial (§5.1, O6). The repliers are the rows, and
/// everything else rides the envelope.
#[test]
fn a_fan_out_attributes_values_by_key_and_leaves_envelopes_unattributed() {
    let r = actfx::fanout();
    assert_data_eq!(
        table(&r),
        str![[r#"
call */tc tc.netif.v1@sha256:4f534f534f534f53… @op/diagnostics  (fan-out, 5s)
REPLIER    KEY                                        REPLY
host-a/tc  zk2/host-a/tc/tc.netif.v1/@op/diagnostics  json:DiagnosticsResponse {"ok":true}
  summary: json:DiagnosticsResponse {"n":1}
host-b/tc  zk2/host-b/tc/tc.netif.v1/@op/diagnostics  json:DiagnosticsResponse {"ok":true}
  summary: json:DiagnosticsResponse {"n":1}
  summary: json:DiagnosticsResponse {"n":1}
  possibly partial: 2 summaries, not exactly one
refused (unattributed): busy — a scan is running
no value from host-c/tc: each holds the interface's token, and refused or was silent — a caller cannot tell which

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&r)
        .lines()
        .map(|l| serde_json::from_str(l).expect("json"))
        .collect();
    assert_eq!(lines.len(), 3, "an envelope and a row per replier");
    assert_eq!(lines[0]["report"], "operation");
    assert_eq!(lines[0]["mode"], "fanout");
    assert!(
        lines[0]["replies"].get("repliers").is_none(),
        "rows, not envelope"
    );
    assert_eq!(lines[0]["replies"]["refusals"][0]["code"], "busy");
    assert_eq!(lines[0]["replies"]["presence"]["unheard"][0], "host-c/tc");
    assert_eq!(lines[1]["row"], "replier");
    assert_eq!(lines[1]["possibly_partial"], false);
    assert_eq!(lines[2]["possibly_partial"], true);
    let n = notes(&r);
    assert!(n.contains("unattributed"), "{n}");
    assert!(n.contains("possibly partial"), "{n}");
    assert!(n.contains("(R6)"), "{n}");
}

/// Current and last-known state are different questions (S6), and no
/// medium lets one pass for the other: the table's first line, the
/// document's `reading`, and a note in every format.
#[test]
fn current_and_last_known_state_never_look_alike() {
    use zenkey_fleet::report::StateReading;
    let current = actfx::state(StateReading::Current, actfx::rows(false));
    let last = actfx::state(StateReading::LastKnown, actfx::rows(true));
    assert_data_eq!(
        table(&current),
        str![[r#"
CURRENT state, the owner's answer: tc.netif.v1@sha256:4f534f534f534f53… state/interfaces/{ns}/{iface} at host-a/tc
KEY                                                      STATE                                 STAMP
zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0  json:NetworkInterface {"is_up":true}  2026-10-08T12:00:00.000000000Z (clock a1b2c3)
  stamped in band: run 0003, seq 12
zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth9  deleted                               —

"#]]
    );
    assert_data_eq!(
        table(&last),
        str![[r#"
LAST-KNOWN state from archive ground/archive, never current: tc.netif.v1@sha256:4f534f534f534f53… state/interfaces/{ns}/{iface} at host-a/tc
KEY                                                      STATE                                 STAMP
zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0  json:NetworkInterface {"is_up":true}  2026-10-08T12:00:00.000000000Z (clock a1b2c3)
  stamped in band: run 0003, seq 12
  NOT confirmed: alignment has not confirmed this key
zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth9  deleted                               —
  confirmed by the archive's alignment

"#]]
    );
    let envelope = |r: &zenkey_fleet::report::StateReport| -> serde_json::Value {
        serde_json::from_str(ndjson(r).lines().next().expect("a line")).expect("json")
    };
    assert_eq!(envelope(&current)["reading"], "current");
    assert_eq!(envelope(&last)["reading"], "last_known");
    assert!(envelope(&current).get("archive").is_none());
    assert_eq!(envelope(&last)["archive"], "ground/archive");
    assert!(notes(&last).contains("last-known, never current"));
    assert!(ndjson(&last).contains("last-known, never current"));
    assert!(!ndjson(&current).contains("last-known, never current"));
    // A current read keeps no confirmation: absent, not false (O4).
    assert!(!ndjson(&current).contains("confirmed"));
    // The in-band stamp rides every row that carried one, a run and a seq
    // (core §4.3, observer §8.3), and is absent from one that did not.
    let rows: Vec<serde_json::Value> = ndjson(&current)
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str(l).expect("json"))
        .collect();
    assert_eq!(
        rows[0]["inband"],
        serde_json::json!({"run": "0003", "seq": 12})
    );
    assert!(rows[1].get("inband").is_none(), "{}", rows[1]);
    // Silence is no rows and a note, never "no value".
    let silent = actfx::state(StateReading::Current, vec![]);
    assert!(notes(&silent).contains("silence, not \"no value\""));
    assert_eq!(ndjson(&silent).lines().count(), 1, "the envelope alone");
}

/// A watched sample says how far its contract reached, and the summary
/// keeps R6's discards apart from what the tool lagged — two counts, two
/// lines, both non-zero here so a renderer that summed them would show.
#[test]
fn a_watch_keeps_r6_discards_apart_from_its_lag() {
    use zenkey_fleet::report::{WatchEnd, WatchEvent, WatchSample, WatchSummary};
    let sample = WatchSample {
        provider: "host-a/tc".into(),
        key: "zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0".into(),
        values: Default::default(),
        inband: None,
        occurred: None,
        timestamp: None,
        event: WatchEvent::Put {
            payload: Box::new(actfx::structural()),
            conformance: zenkey_fleet::report::Conformance::NotChecked {
                reason: "contract not held".into(),
            },
            attachment: None,
        },
        qos_mismatch: None,
        late: false,
    };
    assert_eq!(
        zenctl::render::sample_lines(&sample),
        [
            "zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0  [host-a/tc]",
            &format!(
                "  abc  (structural: contract {} not held)",
                "sha256:4f534f534f534f53…"
            ),
        ]
    );
    let delete = WatchSample {
        event: WatchEvent::Delete,
        ..sample.clone()
    };
    assert!(zenctl::render::sample_lines(&delete)[1].contains("not an empty value"));
    // A value that arrived late across a face whose clocks agree is never
    // shown as current (freshness.v1 §5; #1213): a line under its payload.
    let late = WatchSample {
        late: true,
        ..sample.clone()
    };
    let late_lines = zenctl::render::sample_lines(&late);
    assert_eq!(late_lines.len(), 3, "{late_lines:#?}");
    assert!(
        late_lines[2].starts_with("  <late: ")
            && late_lines[2].contains("its value is not current")
            && late_lines[2].contains("confirms nothing (freshness.v1 §2.5)"),
        "{late_lines:#?}"
    );
    // An in-band stamp rides the head line as a run and a seq, never a time
    // (core §4.3, observer §8.3).
    let stamped = WatchSample {
        inband: Some(zenkey_fleet::report::InbandStamp {
            run: "0003".into(),
            seq: 41,
        }),
        ..sample.clone()
    };
    assert_eq!(
        zenctl::render::sample_lines(&stamped)[0],
        "zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0  [host-a/tc]  in band run 0003, \
         seq 41"
    );
    // An event (core 0.101 §7.5's form 4): its time beside its key's stamp
    // (observer 0.30 §7.3).
    let event = WatchSample {
        occurred: Some("time unknown, run 0003, seq 41".into()),
        ..stamped.clone()
    };
    assert_eq!(
        zenctl::render::sample_lines(&event)[0],
        "zk2/host-a/tc/tc.netif.v1/stream/bandwidth/default/eth0  [host-a/tc]  at time unknown, \
         run 0003, seq 41"
    );
    // A sample that failed its type, off its declared QoS: each its own line,
    // the violation and the axis that differs named.
    let off = WatchSample {
        event: WatchEvent::Put {
            payload: Box::new(actfx::structural()),
            conformance: zenkey_fleet::report::Conformance::Invalid {
                violations: vec!["/is_up: expected boolean".into()],
            },
            attachment: None,
        },
        qos_mismatch: Some(zenkey_fleet::report::QosMismatch {
            declared: zenkey_fleet::report::QosAxes {
                priority: "data".into(),
                congestion: "drop".into(),
                express: false,
            },
            observed: zenkey_fleet::report::QosAxes {
                priority: "real_time".into(),
                congestion: "drop".into(),
                express: false,
            },
            differs: vec!["priority".into()],
        }),
        ..sample
    };
    let lines = zenctl::render::sample_lines(&off);
    assert_eq!(
        lines[2],
        "  invalid against its type: /is_up: expected boolean"
    );
    assert!(
        lines[3].starts_with("  QoS not as declared (spec §2.4): priority")
            && lines[3].contains("data")
            && lines[3].contains("real_time"),
        "{lines:#?}"
    );
    let summary = WatchSummary {
        address: "*/tc".into(),
        iface: "tc.netif.v1".into(),
        fingerprint: actfx::fp(),
        resource: "stream/bandwidth/{ns}/{iface}".into(),
        selectors: vec!["zk2/*/tc/tc.netif.v1/stream/bandwidth/*/*".into()],
        received: 4,
        discarded: 10,
        unresolved: 0,
        qos_mismatched: 0,
        nonconforming: 0,
        lagged: 3,
        heartbeats: 0,
        heartbeats_lost: 0,
        heartbeats_diverged: 0,
        late: 0,
        read_untrusted: 0,
        elapsed_s: 2.0,
        ended: WatchEnd::Window,
    };
    let lines = zenctl::render::summary_lines(&summary);
    assert_eq!(lines.len(), 3, "{lines:#?}");
    assert!(lines[1].starts_with("10 sample(s)") && lines[1].contains("(R6)"));
    assert!(lines[2].starts_with("3 sample(s)") && lines[2].contains("lower bound"));
    // #990 V6: the heartbeats read, a line of their own, the loss and
    // divergence the reader's word.
    let beats = WatchSummary {
        heartbeats: 4,
        heartbeats_lost: 1,
        heartbeats_diverged: 2,
        ..summary.clone()
    };
    let beat_lines = zenctl::render::summary_lines(&beats);
    assert_eq!(beat_lines.len(), 4, "{beat_lines:#?}");
    assert!(
        beat_lines[2].starts_with("4 heartbeat(s) read: 1 after one lost, 2 diverged")
            && beat_lines[2].contains("no finding about the owner"),
        "after the R6 discards, before the lag: {beat_lines:#?}"
    );
    // #671's unresolved, §2.4's QoS and §7's types: three more counts, each
    // its own line, none folded into another.
    let counted = WatchSummary {
        unresolved: 1,
        qos_mismatched: 2,
        nonconforming: 5,
        ..summary.clone()
    };
    let lines = zenctl::render::summary_lines(&counted);
    assert_eq!(lines.len(), 6, "{lines:#?}");
    assert!(lines[2].starts_with("1 sample(s) on a key that resolved to no member"));
    assert!(lines[3].starts_with("2 sample(s) did not ride the resource's declared QoS"));
    assert!(lines[4].starts_with("5 payload(s) failed their declared type"));
    // #1213: what arrived late across a face whose clocks agree, and what a
    // reader with no trusted clock could not judge, each its own line.
    let held = WatchSummary {
        late: 7,
        read_untrusted: 2,
        ..summary.clone()
    };
    let lines = zenctl::render::summary_lines(&held);
    assert_eq!(lines.len(), 5, "{lines:#?}");
    assert!(
        lines[2].starts_with("7 sample(s) or heartbeat(s) arrived late")
            && lines[2].contains("confirmed nothing"),
        "{lines:#?}"
    );
    assert!(
        lines[3].starts_with("2 sample(s) or heartbeat(s) carried a time this reader could not")
            && lines[3].contains("read as arrived"),
        "{lines:#?}"
    );
    let silent = WatchSummary {
        received: 0,
        discarded: 0,
        lagged: 0,
        ..summary
    };
    assert!(
        zenctl::render::summary_lines(&silent)
            .last()
            .is_some_and(|l| l.contains("never a verdict"))
    );
}

/// `config get` (#768, CC): the view drawn as its schema beside every
/// running value, each document's freshness said, then §5's answers each in
/// its own word — `not yet` and `not asked` apart from `no` — a sensitive
/// value never drawn, and a group's and a parameter's answer as rows of
/// their own in ndjson.
#[test]
fn a_config_reading_spells_every_answer_apart_in_every_medium() {
    let r = fx::config_report();
    assert_data_eq!(
        table(&r),
        str![[r#"
config.v1 of lab/rf0 in namespace "acme"
  view: fresh, its owner's reply stamped 2026-10-18T12:00:05.000000000Z by 751033f1fbbb816bc6f7bad180995fa2
  status: fresh, its owner's reply stamped 2026-10-18T12:00:05.000000000Z by 751033f1fbbb816bc6f7bad180995fa2
  instance 3fa9c2d41b7e0012, revision 1, floor 10 s
  pending change: 3fa9c2d41b7e0012-2 on radio, deadline 2026-10-18T12:02:00.000Z (the owner's clock), not every group applied yet
  last change: 3fa9c2d41b7e0012-1 on duty
duty (hot, writable) — the transmit duty cycle
  fraction_ppm  20000 ppm                runtime  startup 10000 ppm — a restart would run it

radio (reach, writable) — the radio channel
  frequency_hz  868100000 Hz             file

sim (hot, writable) — the SIM
  pin           <sensitive: write-only>  file

queue (hot, not writable: outside the startup allowlist) — the transmit queue
  tx_queue_len  100 packets              default

what a tool may conclude (config.v1 §5):
  is a change pending: yes — change 3fa9c2d41b7e0012-2 is pending on radio, its deadline 2026-10-18T12:02:00.000Z (the owner's clock), not every group applied yet — by the fresh view
  did 3fa9c2d41b7e0012-2 land: not yet — it is still pending, its deadline 2026-10-18T12:02:00.000Z (the owner's clock): confirm it, or it is undone then
  was its undo clean: not asked — it is still pending: no undo has run yet
  is duty writable: yes — duty is hot and writable
  is queue writable: no — queue is outside this service's startup allowlist (config.v1 §2.16)
  will duty.fraction_ppm survive a restart: no — it runs 20000, and a restart would run 10000: a divergence an operator may want persisted or undone (config.v1 §2.13)
  will sim.pin survive a restart: unobservable — write-only: its startup value is never shown (config.v1 §2.15)
  has it converged to its desired document: not asked — no desired member: the owner converges no desired state (config.v1 §2.18)

change events read:
  3fa9c2d41b7e0012-1 applied at revision 1, by ops (claimed): duty.fraction_ppm 10000 → 20000

"#]]
    );
    assert_data_eq!(
        notes(&r),
        str![[r#"
presence read through `zk2/lab/rf0/@zk/**`: 1 instance(s) of lab/rf0; its descriptor lists config.v1 (config.v1 §2.1)
a reply's stamp is aged against this host's clock, on the deployment's word that it and the owner's agree (--clocks-synced) (freshness.v1 §2.6)

"#]]
    );
    let lines: Vec<serde_json::Value> = ndjson(&r)
        .lines()
        .map(|l| serde_json::from_str(l).expect("a line of json"))
        .collect();
    assert_eq!(lines[0]["report"], "config");
    assert_eq!(lines[0]["pending"]["answer"], "yes");
    assert_eq!(lines[0]["change"]["landed"]["answer"], "not_yet");
    assert!(lines[0].get("writable").is_none(), "rows ride as rows");
    let kinds: Vec<&str> = lines[1..]
        .iter()
        .map(|l| l["row"].as_str().expect("a tagged row"))
        .collect();
    assert_eq!(kinds, ["group", "group", "parameter", "parameter", "event"]);
    assert_eq!(lines[4]["answer"], "unobservable", "a sensitive value");
    let pin = &lines[0]["view"]["value"]["groups"][2]["parameters"][0];
    assert_eq!(pin["name"], "pin");
    assert!(
        pin.get("value").is_none() && pin.get("startup").is_none(),
        "a sensitive value is never carried: {pin}"
    );
}

/// `config get --status --across-face` with no trusted clock: the status's
/// values drawn as read, and every answer unobservable — never no — with
/// the cure named in the notes (§5, `freshness.v1` §2.6).
#[test]
fn a_status_read_without_a_trusted_clock_answers_nothing() {
    let r = fx::config_status_report();
    assert_data_eq!(
        table(&r),
        str![[r#"
config.v1 of lab/rf0 in the bus root
  status: unobservable — this reader's clock is not trusted to the HLC delta against the stamping clock, its owner's reply stamped 2026-10-18T12:00:05.000000000Z by 751033f1fbbb816bc6f7bad180995fa2
  instance 3fa9c2d41b7e0012, revision 1, floor 10 s
  pending change: none
  last change: 3fa9c2d41b7e0012-1 on duty
duty.fraction_ppm   20000
queue.tx_queue_len  100
radio.frequency_hz  868100000

what a tool may conclude (config.v1 §5):
  is a change pending: unobservable — neither the view nor the status is fresh — the view was not asked (--status); the status this reader's clock is not trusted to the HLC delta against the stamping clock (unobservable)
  has it converged to its desired document: unobservable — neither the view nor the status is fresh — the view was not asked (--status); the status this reader's clock is not trusted to the HLC delta against the stamping clock (unobservable)

"#]]
    );
    assert_data_eq!(
        notes(&r),
        str![[r#"
across a constrained face: presence and descriptors do not cross, and the deployment's word stands for the descriptor (config.v1 §2.19)
no clock was trusted — no window, no --clocks-synced — so a reply's age is unobservable, and a document read only by GET answers nothing of §5 (freshness.v1 §2.6)

"#]]
    );
    let doc: serde_json::Value = serde_json::from_str(ndjson(&r).lines().next().unwrap()).unwrap();
    assert!(doc.get("view").is_none(), "--status asks no view");
    assert_eq!(doc["premise"], "across_face");
    assert_eq!(doc["pending"]["answer"], "unobservable");
}

/// The acts (#768, CC): each branch of the reply union under its own word —
/// `pending` with the owner's instants, `refused` with its `ConfigError`,
/// the compact status, silence attributed and never a failure — the request
/// as sent, a sensitive value redacted, and the envelope carrying the whole
/// act (no rows).
#[test]
fn a_config_act_names_its_reply_branch_in_every_medium() {
    let pending = fx::config_act_pending();
    assert_data_eq!(
        table(&pending),
        str![[r#"
set/radio on lab/rf0 in namespace "acme"  (2s)
  request {"confirm_s":120,"values":{"frequency_hz":869525000}}
  checked first against its view (instance 3fa9c2d41b7e0012, revision 1); the group is reach; values typed by the schema
pending — change 3fa9c2d41b7e0012-2 applies at 2026-10-18T12:00:01.000Z, and is undone at 2026-10-18T12:02:00.000Z unless confirmed (the owner's clock)

"#]]
    );
    assert_data_eq!(
        notes(&pending),
        str![[r#"
read its view over the new link, then: zenctl config confirm lab/rf0 3fa9c2d41b7e0012-2

"#]]
    );
    assert_data_eq!(
        table(&fx::config_act_refused()),
        str![[r#"
set/sim on lab/rf0 in namespace "acme"  (2s)
  request {"values":{"pin":"<redacted>"}}
refused — app: the device refused group "sim"
  ConfigError device-refused

"#]]
    );
    // A config.v2 refusal (zk2py round 102, F-485): its Error code as the
    // packed enum names it, never config.v1's, and a message the error form
    // did not carry absent, never `""`.
    let v2 = fx::config_act_refused_v2();
    assert_data_eq!(
        table(&v2),
        str![[r#"
set/sim on lab/rf0 in namespace "acme"  (2s)
  request {"values":{"pin":"<redacted>"}} — 9 B as set/sim's record
refused — app, no message (as of run 0001, seq 4)
  Error device_refused

"#]]
    );
    let doc = serde_json::to_value(&v2).unwrap();
    assert_eq!(
        doc["refusal"],
        serde_json::json!({"code": "app", "error": {"code": "device_refused"},
                           "mark": {"run": "0001", "seq": 4}})
    );
    assert_data_eq!(
        table(&fx::config_act_status()),
        str![[r#"
confirm on lab/rf0 in namespace "acme"  (2s, across a constrained face)
  request {"answer":"status","token":"3fa9c2d41b7e0012-2"}
answered — its compact status after the act, revision 1
  instance 3fa9c2d41b7e0012, revision 1, floor 10 s
  pending change: none
  last change: 3fa9c2d41b7e0012-2 on radio
duty.fraction_ppm   20000
queue.tx_queue_len  100
radio.frequency_hz  868100000

"#]]
    );
    let silent = fx::config_act_silent();
    assert_data_eq!(
        table(&silent),
        str![[r#"
set/duty on lab/rf0 in namespace "acme"  (2s)
  request {"values":{"fraction_ppm":30000}}
no answer within 2s — silence, never a failure: the service holds the interface's token: it is up and did not answer (an access-control refusal, a frozen server, or a lost reply)

"#]]
    );
    assert_data_eq!(
        notes(&silent),
        str![[r#"
a set that drew nothing started nothing a tool can name: resent without an idempotency key, it may make a second change (config.v1 §5)

"#]]
    );
    for (r, answer) in [
        (&pending, "pending"),
        (&fx::config_act_refused(), "refused"),
        (&fx::config_act_status(), "status"),
        (&silent, "silent"),
    ] {
        let text = ndjson(r);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 1, "one act, one line");
        let doc: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(
            (doc["report"].as_str(), doc["answer"].as_str()),
            (Some("config-act"), Some(answer))
        );
    }
    assert!(ndjson(&fx::config_act_refused()).contains("<redacted>"));
}

/// #990 V6: a heartbeat row says a heartbeat lost before it and a
/// divergence, each the reader's word (`freshness.v2` §5), and confirms
/// nothing where it diverged.
#[test]
fn a_heartbeat_row_says_lost_and_diverged() {
    let c = zenkey_fleet::report::WatchConfirmation {
        provider: "lab/n1".into(),
        key: "zk2/lab/n1/freshness.v2/stream/heartbeat/hb.v1".into(),
        group: None,
        heartbeat: zenkey_fleet::report::InbandStamp {
            run: "0007".into(),
            seq: 5,
        },
        confirmed: Vec::new(),
        lost: true,
        diverged: true,
        absent: false,
        late: false,
    };
    let lines = zenctl::render::confirmation_lines(&c);
    assert!(
        lines
            .iter()
            .any(|l| l.contains("a heartbeat lost before it")),
        "{lines:#?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("diverged") && l.contains("no finding about the owner")),
        "{lines:#?}"
    );
    assert!(
        !lines.iter().any(|l| l.contains("confirmed by heartbeat")),
        "{lines:#?}"
    );
}

/// A group of an owner heartbeat is a `confirmation` row too (#1110): its
/// head line names the class key it rode and its index in the owner's
/// catalog, a loss is its key's, with every group it held, and its JSON
/// carries `group`. Pinned whole.
#[test]
fn an_owner_heartbeats_group_row_names_its_class_key_and_index() {
    let c = zenkey_fleet::report::WatchConfirmation {
        provider: "lab/trio".into(),
        key: "zk2/lab/trio/freshness.v2/stream/heartbeats/host".into(),
        group: Some(2),
        heartbeat: zenkey_fleet::report::InbandStamp {
            run: "0007".into(),
            seq: 5,
        },
        confirmed: vec!["zk2/lab/trio/charlie.v1/state/status".into()],
        lost: true,
        diverged: false,
        absent: false,
        late: false,
    };
    assert_eq!(
        zenctl::render::confirmation_lines(&c),
        [
            "zk2/lab/trio/freshness.v2/stream/heartbeats/host  [lab/trio]  in band run 0007, \
             seq 5  group 2 of its owner's catalog",
            "  <an owner heartbeat lost before it, with every group it held: its key's seqs \
             skipped (freshness.v2 §2.5)>",
            "  confirmed by heartbeat: zk2/lab/trio/charlie.v1/state/status",
        ]
    );
    assert_eq!(
        serde_json::to_value(&c).unwrap(),
        serde_json::json!({
            "provider": "lab/trio",
            "key": "zk2/lab/trio/freshness.v2/stream/heartbeats/host",
            "group": 2,
            "heartbeat": {"run": "0007", "seq": 5},
            "confirmed": ["zk2/lab/trio/charlie.v1/state/status"],
            "lost": true,
            "diverged": false,
        })
    );
    // #1213: a heartbeat that arrived late across a face whose clocks
    // agree: a line saying so, `late` in its JSON, and nothing confirmed.
    let late = zenkey_fleet::report::WatchConfirmation {
        confirmed: Vec::new(),
        lost: false,
        late: true,
        ..c
    };
    let lines = zenctl::render::confirmation_lines(&late);
    assert_eq!(lines.len(), 2, "{lines:#?}");
    assert!(
        lines[1].starts_with("  <late: ")
            && lines[1].contains("confirms nothing (freshness.v2 §2.5)"),
        "{lines:#?}"
    );
    assert_eq!(serde_json::to_value(&late).unwrap()["late"], true);
}
