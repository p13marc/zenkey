//! What a consumer's build makes of a contract that lists `link.v2`
//! (`spec/profiles/link/v2.md` §2.17; #979): one whose exposed resources
//! are all packed lints and generates, and one that exposes a resource of
//! any other type, or an explicit stream, fails the build, as
//! `desired.v2`'s, `health.v2`'s and `alarms.v2`'s lints do. A face's far
//! side decodes what crosses through the catalog, and a JSON record costs
//! the link many times its information.
//!
//! `box.v1`'s text is also in `zenkey-model/tests/cli.rs`
//! (`contract_lint_reads_link_v2s_packed_requirement`), which holds
//! `zk2 contract lint` to the same contracts: a published crate's tests
//! read no file of another crate, so the two are kept in step by hand.

use std::path::{Path, PathBuf};

use zenkey_build::{Config, Error};

fn generate(d: &Path) -> Result<zenkey_build::Generated, Error> {
    Config::new()
        .contracts_dir(d)
        .out_file(d.join("out/zk2.rs"))
        .generate()
}

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("zk2-link-v2-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A scratch directory holding `box.v1`, shaped as the contract of
/// `v2/plan.json`'s `packed_required` case, with a state and an event
/// beside its stream. `level`, `oper` and `fault` take `ty` and
/// `exposure`; `packed` crosses packed and `home` stays JSON on the host
/// bus, always.
fn boxed(name: &str, uses: &str, ty: &str, exposure: &str) -> PathBuf {
    let d = scratch(name);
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
    std::fs::write(d.join("box.v1.toml"), text).unwrap();
    d
}

/// A scratch directory holding a `box.v1` of `v2/exposure.json`'s other
/// two kinds, under `link.v2`: `image`, an explicit stream, takes
/// `exposure`, and `reset`, an operation, is exposed `link` always.
fn explicit(name: &str, exposure: &str) -> PathBuf {
    let d = scratch(name);
    let text = format!(
        "[interface]\nname = \"box\"\nmajor = 1\nminor = 0\nuses = [\"link.v2\"]\n\n\
         [resources.image]\nkind = \"stream\"\nexplicit = true\n\
         type = {{ raw = \"image/jpeg\" }}\n\
         annotations = {{ \"link.exposure\" = \"{exposure}\" }}\n\n\
         [resources.reset]\nkind = \"operation\"\n\
         request = {{ raw = \"text/plain\" }}\nresponse = {{ raw = \"text/plain\" }}\n\
         annotations = {{ \"link.exposure\" = \"link\" }}\n"
    );
    std::fs::write(d.join("box.v1.toml"), text).unwrap();
    d
}

/// The profile's own `probe.v1` lists `link.v2`: frames, a timed stream
/// and a block state, each exposed and packed.
#[test]
fn a_contract_whose_exposed_resources_are_packed_generates() {
    let d = scratch("probe");
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/profiles/link/conformance/contracts");
    for f in ["probe.v1.toml", "probe.json"] {
        std::fs::copy(fixtures.join(f), d.join(f)).unwrap();
    }
    let g = generate(&d).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(g.interfaces, ["probe.v1"]);
    assert!(g.warnings.is_empty(), "{:?}", g.warnings);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn an_exposed_resource_that_is_not_packed_fails_the_build() {
    let d = boxed("exposed", "link.v2", "json:Level", "link");
    let e = generate(&d).unwrap_err();
    let Error::Lint { file, report } = &e else {
        panic!("{e}")
    };
    assert!(file.ends_with("box.v1.toml"), "{file}");
    for name in ["events/fault", "state/oper", "stream/level"] {
        assert!(
            report.lines().any(|l| l
                == format!(
                    "error[link.v2 packed_required] box.v1/{name}: it is exposed `link`, and \
                     its type is not packed (core §7.6): pack it, or keep it on the host bus"
                )),
            "{name}: {report}"
        );
    }
    assert_eq!(
        report.lines().count(),
        3,
        "neither the packed stream nor the one on the host bus: {report}"
    );
    assert!(!d.join("out/zk2.rs").exists(), "nothing is generated");
    std::fs::remove_dir_all(d).unwrap();
}

/// §2.17's "No `@stream`": an exposed explicit stream fails the build too,
/// in words that do not say to pack it, which core E044 refuses. An
/// operation crosses by grant, so its exposure draws nothing, and the same
/// contract builds once the stream stays on the host bus.
#[test]
fn an_exposed_explicit_stream_fails_the_build_and_an_operation_does_not() {
    let d = explicit("explicit", "link");
    let e = generate(&d).unwrap_err();
    let Error::Lint { file, report } = &e else {
        panic!("{e}")
    };
    assert!(file.ends_with("box.v1.toml"), "{file}");
    assert_eq!(
        report,
        "error[link.v2 packed_required] box.v1/@stream/image: it is exposed `link`, and \
         an explicit stream is never packed (core E044): keep it on the host bus, or \
         declare a stream that is not explicit and pack it",
        "one line: the operation is not bound"
    );
    assert!(!d.join("out/zk2.rs").exists(), "nothing is generated");
    std::fs::remove_dir_all(d).unwrap();

    let d = explicit("explicit-host", "host");
    let g = generate(&d).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(g.interfaces, ["box.v1"]);
    assert!(g.warnings.is_empty(), "{:?}", g.warnings);
    std::fs::remove_dir_all(d).unwrap();
}

/// The same types build where nothing binds them: kept on the host bus,
/// packed, or in a contract that lists `link.v1` (§2.17: not bound).
#[test]
fn a_resource_on_the_host_bus_or_packed_or_under_link_v1_generates() {
    for (name, uses, ty, exposure) in [
        ("host", "link.v2", "json:Level", "host"),
        ("packed", "link.v2", "packed:Level", "link"),
        ("v1", "link.v1", "json:Level", "link"),
    ] {
        let d = boxed(name, uses, ty, exposure);
        let g = generate(&d).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(g.interfaces, ["box.v1"], "{name}");
        assert!(g.warnings.is_empty(), "{name}: {:?}", g.warnings);
        std::fs::remove_dir_all(d).unwrap();
    }
}
