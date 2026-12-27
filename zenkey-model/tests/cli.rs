//! The `zk2` binary's exit contract (#618): 0 asked and clean, 1 a finding,
//! 2 no verdict.

use std::path::{Path, PathBuf};
use std::process::Command;

fn spec() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/conformance")
}

fn zk2(args: &[&str]) -> i32 {
    Command::new(env!("CARGO_BIN_EXE_zk2"))
        .args(args)
        .output()
        .expect("runs")
        .status
        .code()
        .expect("exits")
}

fn p(rel: &str) -> String {
    spec().join(rel).display().to_string()
}

#[test]
fn exit_codes() {
    assert_eq!(
        zk2(&["contract", "lint", &p("contracts/ok-minimal.toml")]),
        0
    );
    assert_eq!(
        zk2(&["contract", "lint", &p("contracts/e015-event.toml")]),
        1
    );
    assert_eq!(
        zk2(&["contract", "fingerprint", &p("contracts/ok-kinds.toml")]),
        0
    );
    let c = |case: &str, side: &str| p(&format!("compat/contract/{case}/{side}.toml"));
    assert_eq!(
        zk2(&[
            "contract",
            "compat",
            &c("optional-role-added", "old"),
            &c("optional-role-added", "new")
        ]),
        0
    );
    assert_eq!(
        zk2(&[
            "contract",
            "compat",
            &c("priority-changed", "old"),
            &c("priority-changed", "new")
        ]),
        1
    );
    assert_eq!(
        zk2(&[
            "contract",
            "compat",
            &c("resource-removed", "old"),
            &c("resource-removed", "new")
        ]),
        1
    );
    assert_eq!(zk2(&["contract", "check-history", &p("history/ok")]), 0);
    assert_eq!(
        zk2(&["contract", "check-history", &p("history/tampered")]),
        1
    );
    assert_eq!(
        zk2(&[
            "contract",
            "compat",
            &p("bundles/valid.bundle.json"),
            &p("bundles/valid.bundle.json")
        ]),
        0
    );
    assert_eq!(zk2(&["contract", "nope"]), 2);
    assert_eq!(zk2(&["contract", "fingerprint", "/nonexistent.toml"]), 1);
}

/// What `zk2` prints and how it exits, for one run.
fn run(args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_zk2"))
        .args(args)
        .output()
        .expect("runs");
    (
        out.status.code().expect("exits"),
        String::from_utf8(out.stdout).expect("UTF-8"),
    )
}

/// `zk2 catalog` (core §8.6; #980 C1a): `new` writes a first catalog, `add`
/// its successor, `id` and `check` read one; 1 for a refused catalog, one
/// that does not succeed its predecessor or lacks a contract, 2 for usage
/// and unreadable files.
#[test]
fn catalog_exit_codes() {
    let dir = std::env::temp_dir().join(format!("zk2-catalog-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let at = |name: &str| dir.join(name).display().to_string();
    let modem = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../examples/zk2/zenoh-modem/modem.v3.toml")
        .display()
        .to_string();
    // The history's first file by name, so the pick never hangs on the
    // file system's order.
    let mut revisions: Vec<_> = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../spec/profiles/.history/health.v1")
        .read_dir()
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    revisions.sort();
    let health = revisions[0].display().to_string();

    let (code, first) = run(&["catalog", "new", "--epoch", "1767225600", &modem]);
    assert_eq!(code, 0);
    std::fs::write(at("a.json"), &first).unwrap();
    let (code, id_a) = run(&["catalog", "id", &at("a.json")]);
    assert_eq!(code, 0);
    assert_eq!(id_a.trim().len(), 8);

    // A bundle from a history is a revision too; the successor names `a`.
    let (code, second) = run(&["catalog", "add", &at("a.json"), &health, &modem]);
    assert_eq!(code, 0);
    assert!(second.contains(id_a.trim()), "{second}");
    std::fs::write(at("b.json"), &second).unwrap();
    assert_eq!(
        zk2(&[
            "catalog",
            "check",
            &at("b.json"),
            "--previous",
            &at("a.json"),
            &modem,
            &health
        ]),
        0
    );
    // Succession is one way, and adding nothing writes the input unchanged.
    assert_eq!(
        zk2(&[
            "catalog",
            "check",
            &at("a.json"),
            "--previous",
            &at("b.json")
        ]),
        1
    );
    assert_eq!(run(&["catalog", "add", &at("b.json"), &modem]), (0, second));
    // A contract the catalog does not hold is a finding.
    assert_eq!(zk2(&["catalog", "check", &at("a.json"), &health]), 1);
    // The smallest catalog, and its default epoch of 0.
    let (code, empty) = run(&["catalog", "new"]);
    assert_eq!(code, 0);
    assert_eq!(
        empty.trim(),
        r#"{"entries":[],"epoch":0,"format":"zk2-catalog/1"}"#
    );

    std::fs::write(
        at("refused.json"),
        r#"{"format": "zk2-catalog/1", "epoch": -0, "entries": []}"#,
    )
    .unwrap();
    assert_eq!(zk2(&["catalog", "id", &at("refused.json")]), 1);
    assert_eq!(zk2(&["catalog", "check", &at("refused.json")]), 1);
    assert_eq!(zk2(&["catalog", "add", &at("refused.json"), &modem]), 1);

    assert_eq!(zk2(&["catalog", "id", &at("missing.json")]), 2);
    assert_eq!(zk2(&["catalog", "new", "--epoch", "-1"]), 2);
    assert_eq!(zk2(&["catalog", "new", "--epoch", "01"]), 2);
    assert_eq!(zk2(&["catalog", "new", "--epoch", "9007199254740992"]), 2);
    assert_eq!(zk2(&["catalog", "new", &at("missing.toml")]), 2);
    assert_eq!(zk2(&["catalog", "add", &at("a.json")]), 2);
    assert_eq!(
        zk2(&["catalog", "check", &at("a.json"), "--previus", "x"]),
        2
    );
    let invalid = p("contracts/e015-event.toml");
    assert_eq!(zk2(&["catalog", "new", &invalid]), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `zk2 contract compat --history` of a revision the history root holds
/// (core §9.7, zk2py round 97's F-456): it passed its review when it was
/// published, so its review is reported as accepted and the exit is 0.
/// The same revision against a root that holds only its predecessor is a
/// review not yet accepted, exit 1. `health.v1`'s revision 1.1 uses
/// `freshness.v2` where 1.0 used `freshness.v1` (`uses_changed`).
#[test]
fn a_published_review_is_accepted() {
    let profiles = Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/profiles");
    let contract = profiles.join("health/health.v1.toml").display().to_string();
    let history = profiles.join(".history").display().to_string();
    let (code, out) = run(&["contract", "compat", "--history", &history, &contract]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("same revision as a published one"), "{out}");
    assert!(out.contains("review [uses_changed]"), "{out}");
    assert!(out.contains("accepted: the revision is published"), "{out}");

    let dir = std::env::temp_dir().join(format!("zk2-accepted-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("health.v1")).unwrap();
    // Revision 1.0 alone.
    let first = "e9dbcdcb2fc325ca3121fdcacf7badd0091f62d97ab4c7d7a5f022dd8d6671df.bundle.json";
    std::fs::copy(
        profiles.join(".history/health.v1").join(first),
        dir.join("health.v1").join(first),
    )
    .unwrap();
    let root = dir.display().to_string();
    let (code, out) = run(&["contract", "compat", "--history", &root, &contract]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("review [uses_changed]"), "{out}");
    assert!(!out.contains("accepted"), "{out}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `zk2 config derive` on zenoh-modem's `sx1262_config.v1` (#985 G4)
/// prints exactly the five derived types its packed file holds after its
/// three group types, and `contract lint` finds nothing in it.
#[test]
fn config_derive_reproduces_the_sx1262s_derived_types() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/zk2/zenoh-modem/config");
    let contract = dir.join("sx1262_config.v1.toml").display().to_string();
    let out = Command::new(env!("CARGO_BIN_EXE_zk2"))
        .args(["config", "derive", &contract])
        .output()
        .expect("runs");
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let printed: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON");
    let packed: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("schemas/sx1262_config.json")).expect("the packed file"),
    )
    .expect("JSON");
    let names = |v: &serde_json::Value| {
        let mut n: Vec<String> = v["types"]
            .as_object()
            .expect("types")
            .keys()
            .cloned()
            .collect();
        n.sort_unstable();
        n
    };
    let derived = names(&printed);
    assert_eq!(
        derived,
        ["Control", "Error", "Record", "SetDuty", "SetRadio"],
        "Record, a Set<T> per hot or reach group, Control and Error"
    );
    assert_eq!(
        names(&packed),
        [
            "Control",
            "Duty",
            "Error",
            "Modulation",
            "Radio",
            "Record",
            "SetDuty",
            "SetRadio"
        ],
        "the three group types and the five derived ones"
    );
    for n in &derived {
        assert_eq!(printed["types"][n], packed["types"][n], "{n}");
    }
    assert_eq!(zk2(&["contract", "lint", &contract]), 0);
}

/// `zk2 config derive` prints the types config.v2 derives from a contract's
/// declaration (config.v2 §3): for the test contract `rfcfg.v1`, exactly
/// the eight derived types its packed file holds.
#[test]
fn config_derive_writes_the_derived_types() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/profiles/config/conformance");
    let contract = dir.join("contracts/rfcfg.v1.toml");
    let out = Command::new(env!("CARGO_BIN_EXE_zk2"))
        .args(["config", "derive", &contract.display().to_string()])
        .output()
        .expect("runs");
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let printed: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON");
    let packed: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("contracts/rfcfg.json")).expect("rfcfg.json"),
    )
    .expect("JSON");
    let types = printed["types"].as_object().expect("types");
    let names: Vec<&str> = types.keys().map(String::as_str).collect();
    let mut want = vec![
        "Control", "Error", "Record", "SetDuty", "SetLink", "SetQueue", "SetRadio", "SetSim",
    ];
    want.sort_unstable();
    let mut got = names.clone();
    got.sort_unstable();
    assert_eq!(got, want);
    for n in names {
        assert_eq!(printed["types"][n], packed["types"][n], "{n}");
    }
    // `contract lint` runs config.v2's lint: the test contract has no finding.
    assert_eq!(
        zk2(&["contract", "lint", &contract.display().to_string()]),
        0
    );
    assert_eq!(
        zk2(&["config", "derive", &p("contracts/ok-minimal.toml")]),
        1
    );
    assert_eq!(
        zk2(&["config", "derive", &p("contracts/no-such-file.toml")]),
        2
    );
}

/// `zk2 contract lint` runs desired.v2's lint (desired.v2 §2.2, §2.10): the
/// scenarios' two contracts have no finding, and a horizon above 0 under
/// `freshness.v1` is a finding, exit 1, named by its token.
#[test]
fn contract_lint_reads_desired_v2s_declarations() {
    let contracts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../zenkey/tests/contracts");
    for file in ["tasking.v2.toml", "worker.v2.toml"] {
        let out = Command::new(env!("CARGO_BIN_EXE_zk2"))
            .args([
                "contract",
                "lint",
                &contracts.join(file).display().to_string(),
            ])
            .output()
            .expect("runs");
        assert_eq!(out.status.code(), Some(0), "{file}");
        assert!(out.stderr.is_empty(), "{file}: no finding at all");
    }
    let text = std::fs::read_to_string(contracts.join("tasking.v2.toml"))
        .expect("tasking.v2")
        .replace("\"freshness.v2\"", "\"freshness.v1\"")
        .replace("\"freshness.ttl_s\" = 0", "\"freshness.ttl_s\" = 600")
        .replace("jsonschema = [\"tasking.json\"]", "");
    let text = text.replace(
        "type        = \"json:Task\"",
        "type        = { raw = \"text/plain\" }",
    );
    let dir = std::env::temp_dir().join(format!("zk2-cli-desired-v2-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a directory");
    let file = dir.join("tasking.v2.toml");
    std::fs::write(&file, text).expect("the contract");
    let out = Command::new(env!("CARGO_BIN_EXE_zk2"))
        .args(["contract", "lint", &file.display().to_string()])
        .output()
        .expect("runs");
    let _ = std::fs::remove_dir_all(&dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("error[desired.v2 horizon_v1] state/tasks/{system}/{service}"),
        "{stderr}"
    );
    // The contract still loads, with its fingerprint (desired.v2 0.2 §2.2,
    // F-583): printed after the errors, as for any contract that loads.
    let stdout = String::from_utf8_lossy(&out.stdout);
    let printed = format!("{}: tasking.v2 ", file.display());
    assert!(
        stdout.starts_with(&format!("{printed}sha256:"))
            && stdout.trim_end().len() == printed.len() + "sha256:".len() + 64,
        "{stdout}"
    );
}

/// `zk2 contract lint` reads a service's own word tables (health.v2 §2.10,
/// §4): a contract that lists `health.v2` and writes its three keys once,
/// in `[annotations]`, has no finding; one whose table is no list of names
/// exits 1 and names the table, the key and the reason; and one that
/// writes a key on a resource does not load (core E054).
#[test]
fn contract_lint_reads_health_v2s_tables() {
    let dir = std::env::temp_dir().join(format!("zk2-cli-health-v2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let contract = |name: &str, own: &str, on_loss: &str| {
        let path = dir.join(format!("{name}.toml"));
        let text = format!(
            "[interface]\nname = \"tc\"\nmajor = 1\nminor = 0\nuses = [\"health.v2\"]\n\n\
             [annotations]\n{own}\n\n\
             [resources.rates]\nkind = \"stream\"\ntype = {{ raw = \"text/plain\" }}\n\n\
             [resources.loss]\nkind = \"stream\"\ntype = {{ raw = \"text/plain\" }}\n{on_loss}"
        );
        std::fs::write(&path, text).unwrap();
        path.display().to_string()
    };
    let lint = |file: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_zk2"))
            .args(["contract", "lint", file])
            .output()
            .expect("runs");
        (
            out.status.code().expect("exits"),
            String::from_utf8(out.stdout).expect("UTF-8"),
            String::from_utf8(out.stderr).expect("UTF-8"),
        )
    };
    let ok = contract(
        "ok",
        "\"health.reasons\" = [\"tc_netns_gone\", \"tc_probe_stale\"]\n\
         \"health.details\" = [\"tc_no_route\"]\n\"health.codes\" = [\"tc_netns_restarted\"]",
        "",
    );
    let (code, stdout, stderr) = lint(&ok);
    assert_eq!(code, 0, "{stderr}");
    assert!(!stderr.contains("health.v2"), "{stderr}");
    assert!(stdout.contains("tc.v1 sha256:"), "{stdout}");
    let value = contract("value", r#""health.reasons" = ["Bad Name"]"#, "");
    let (code, stdout, stderr) = lint(&value);
    assert_eq!(code, 1, "{stderr}");
    assert!(
        stderr.contains("error[health.v2 value] annotations: health.reasons: "),
        "{stderr}"
    );
    assert!(stdout.contains("tc.v1 sha256:"), "it still loads: {stdout}");
    // Beside the contract's own list, a second on a resource: what the
    // earlier form read as `disagrees` is now a file that does not load.
    let misplaced = contract(
        "misplaced",
        r#""health.codes" = ["tc_a", "tc_b"]"#,
        "annotations = { \"health.codes\" = [\"tc_a\"] }\n",
    );
    let (code, stdout, stderr) = lint(&misplaced);
    assert_eq!(code, 1, "{stderr}");
    assert!(
        stderr.contains(
            "error[E054] resources.\"loss\": annotation \"health.codes\" is the contract's own"
        ),
        "{stderr}"
    );
    assert!(!stdout.contains("sha256:"), "no fingerprint: {stdout}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `zk2 contract lint` warns of a governed interface's invalid declaration
/// (redundancy.v1 §2.2, redundancy.v2 §2.2; #987's N1): an explicit stream
/// under `redundancy.v2` (`explicit_stream`), and an election outside the
/// vocabulary under either major (`value`), which is the contract's own
/// and is named at `annotations`. Its runtime refuses to start it, and the
/// core has no code for either, so they are warnings: the contract loads,
/// its fingerprint is printed, and the exit is 0.
#[test]
fn contract_lint_warns_of_a_governed_declaration() {
    let dir = std::env::temp_dir().join(format!("zk2-cli-redundancy-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let contract = |name: &str, uses: &str, election: &str, explicit: bool| {
        let path = dir.join(format!("{name}.toml"));
        let text = format!(
            "[interface]\nname = \"ledger\"\nmajor = 1\nminor = 0\nuses = [\"{uses}\"]\n\n\
             [annotations]\n\"redundancy.election\" = \"{election}\"\n\n\
             [resources.balance]\nkind = \"state\"\ntype = {{ raw = \"text/plain\" }}\n\n\
             [resources.feed]\nkind = \"stream\"\nexplicit = {explicit}\ntype = {{ raw = \"text/plain\" }}\n"
        );
        std::fs::write(&path, text).unwrap();
        path.display().to_string()
    };
    let lint = |file: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_zk2"))
            .args(["contract", "lint", file])
            .output()
            .expect("runs");
        (
            out.status.code().expect("exits"),
            String::from_utf8(out.stdout).expect("UTF-8"),
            String::from_utf8(out.stderr).expect("UTF-8"),
        )
    };
    let clean = contract("clean", "redundancy.v2", "claim", false);
    let (code, stdout, stderr) = lint(&clean);
    assert_eq!(code, 0, "{stderr}");
    assert!(!stderr.contains("redundancy."), "{stderr}");
    assert!(stdout.contains("ledger.v1 sha256:"), "{stdout}");
    let explicit = contract("explicit", "redundancy.v2", "claim", true);
    let (code, stdout, stderr) = lint(&explicit);
    assert_eq!(code, 0, "a warning moves no exit: {stderr}");
    assert!(
        stderr.contains("  warning[redundancy.v2 explicit_stream] @stream/feed: "),
        "{stderr}"
    );
    assert!(stdout.contains("ledger.v1 sha256:"), "{stdout}");
    let v1 = contract("v1-explicit", "redundancy.v1", "claim", true);
    let (code, _, stderr) = lint(&v1);
    assert_eq!(code, 0, "{stderr}");
    assert!(
        !stderr.contains("redundancy."),
        "v1 fences an explicit stream: {stderr}"
    );
    for uses in ["redundancy.v1", "redundancy.v2"] {
        let value = contract(&format!("value-{uses}"), uses, "quorum", false);
        let (code, _, stderr) = lint(&value);
        assert_eq!(code, 0, "{stderr}");
        assert!(
            stderr.contains(&format!("  warning[{uses} value] annotations: ")),
            "{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// `zk2 contract lint` holds a contract that lists `link.v2` to its packed
/// requirement (link.v2 §2.17; #979). `box.v1` is shaped as the contract
/// of `v2/plan.json`'s `packed_required` case, with a state and an event
/// beside its stream. A JSON type exposed `link` exits 1 and names each
/// resource by its name (link.v1 §0), and the contract still loads. Kept
/// on the host bus, or packed, or in a contract that lists `link.v1`, it
/// draws nothing. `v2/exposure.json`'s other two kinds are a second
/// contract: an exposed `@stream` draws the finding in words of its own,
/// since it is never packed (core E044), and an operation draws nothing.
///
/// `zenkey-build/tests/link_v2.rs` holds a build to the same contracts,
/// from its own copy of their text: a published crate's tests read no file
/// of another crate, so the two are kept in step by hand.
#[test]
fn contract_lint_reads_link_v2s_packed_requirement() {
    let lint = |file: &Path| {
        let out = Command::new(env!("CARGO_BIN_EXE_zk2"))
            .args(["contract", "lint", &file.display().to_string()])
            .output()
            .expect("runs");
        (
            out.status.code().expect("exits"),
            String::from_utf8(out.stdout).expect("UTF-8"),
            String::from_utf8(out.stderr).expect("UTF-8"),
        )
    };
    // The profile's own contract lists `link.v2`, and every resource it
    // exposes is packed.
    let probe = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../spec/profiles/link/conformance/contracts/probe.v1.toml");
    let (code, _, stderr) = lint(&probe);
    assert_eq!(code, 0, "{stderr}");
    assert!(stderr.is_empty(), "{stderr}");

    let dir = std::env::temp_dir().join(format!("zk2-cli-link-v2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // `level`, `oper` and `fault` take the case's type and exposure;
    // `packed` crosses packed and `home` stays JSON on the host bus, always.
    let contract = |case: &str, uses: &str, ty: &str, exposure: &str| {
        let d = dir.join(case);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            d.join("levels.json"),
            r#"{"$schema": "https://json-schema.org/draft/2020-12/schema", "$defs": {"Level": {"type": "object", "properties": {"value": {"type": "integer"}}, "additionalProperties": false}}}"#,
        )
        .unwrap();
        std::fs::write(
            d.join("box.json"),
            r#"{"types": {"Level": {"fields": [{"name": "value", "type": "int", "minimum": 0, "maximum": 1022}]}}}"#,
        )
        .unwrap();
        let annotations = format!("annotations = {{ \"link.exposure\" = \"{exposure}\" }}");
        let text = format!(
            "[interface]\nname = \"box\"\nmajor = 1\nminor = 0\nuses = [\"{uses}\"]\n\n\
             [schemas]\njsonschema = [\"levels.json\"]\npacked = [\"box.json\"]\n\n\
             [resources.level]\nkind = \"stream\"\ntype = \"{ty}\"\n{annotations}\n\n\
             [resources.oper]\nkind = \"state\"\ntype = \"{ty}\"\n{annotations}\n\n\
             [resources.fault]\nkind = \"event\"\ntype = \"{ty}\"\nrate = \"low\"\nretention = \"1d\"\n{annotations}\n\n\
             [resources.packed]\nkind = \"stream\"\ntype = \"packed:Level\"\n\
             annotations = {{ \"link.exposure\" = \"link\" }}\n\n\
             [resources.home]\nkind = \"stream\"\ntype = \"json:Level\"\n"
        );
        let file = d.join("box.v1.toml");
        std::fs::write(&file, text).unwrap();
        file
    };

    let (code, stdout, stderr) = lint(&contract("exposed", "link.v2", "json:Level", "link"));
    assert_eq!(code, 1, "{stderr}");
    for name in ["events/fault", "state/oper", "stream/level"] {
        assert!(
            stderr.contains(&format!(
                "  error[link.v2 packed_required] box.v1/{name}: it is exposed `link`, and \
                 its type is not packed (core §7.6): pack it, or keep it on the host bus\n"
            )),
            "{name}: {stderr}"
        );
    }
    assert_eq!(
        stderr.matches("packed_required").count(),
        3,
        "neither the packed stream nor the one on the host bus: {stderr}"
    );
    assert!(
        stdout.contains("box.v1 sha256:"),
        "it still loads: {stdout}"
    );

    // §2.17's "No `@stream`", and an operation, which crosses by grant.
    // `image` is an explicit stream and takes the case's exposure; `reset`
    // is an operation, exposed `link` always. Packing `image` would be core
    // E044, so the line does not say to.
    let explicit = |case: &str, exposure: &str| {
        let d = dir.join(case);
        std::fs::create_dir_all(&d).unwrap();
        let text = format!(
            "[interface]\nname = \"box\"\nmajor = 1\nminor = 0\nuses = [\"link.v2\"]\n\n\
             [resources.image]\nkind = \"stream\"\nexplicit = true\n\
             type = {{ raw = \"image/jpeg\" }}\n\
             annotations = {{ \"link.exposure\" = \"{exposure}\" }}\n\n\
             [resources.reset]\nkind = \"operation\"\n\
             request = {{ raw = \"text/plain\" }}\nresponse = {{ raw = \"text/plain\" }}\n\
             annotations = {{ \"link.exposure\" = \"link\" }}\n"
        );
        let file = d.join("box.v1.toml");
        std::fs::write(&file, text).unwrap();
        file
    };
    let (code, stdout, stderr) = lint(&explicit("explicit", "link"));
    assert_eq!(code, 1, "{stderr}");
    assert!(
        stderr.contains(
            "  error[link.v2 packed_required] box.v1/@stream/image: it is exposed `link`, and \
             an explicit stream is never packed (core E044): keep it on the host bus, or \
             declare a stream that is not explicit and pack it\n"
        ),
        "{stderr}"
    );
    assert_eq!(
        stderr.matches("packed_required").count(),
        1,
        "the operation is not bound: {stderr}"
    );
    assert!(
        stdout.contains("box.v1 sha256:"),
        "it still loads: {stdout}"
    );
    // The line's first way out, with the operation still exposed.
    let (code, _, stderr) = lint(&explicit("explicit-host", "host"));
    assert_eq!(code, 0, "{stderr}");
    assert!(stderr.is_empty(), "{stderr}");

    for (case, uses, ty, exposure) in [
        ("host", "link.v2", "json:Level", "host"),
        ("packed", "link.v2", "packed:Level", "link"),
        // link.v2 §2.17: a contract that does not list `link.v2` is not bound.
        ("v1", "link.v1", "json:Level", "link"),
    ] {
        let (code, stdout, stderr) = lint(&contract(case, uses, ty, exposure));
        assert_eq!(code, 0, "{case}: {stderr}");
        assert!(stderr.is_empty(), "{case}: {stderr}");
        assert!(stdout.contains("box.v1 sha256:"), "{case}: {stdout}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
