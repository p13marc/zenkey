//! `config.v2`'s fixtures (`spec/profiles/config/conformance/v2/`, #985
//! G1), run against `zenkey_model::config::v2`. Each was computed by an
//! independent reading of the text, never blessed: a failure here is the
//! model's, or a fixture to raise with the text it contradicts.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use zenkey_model::authoring::{Fanout, Kind, Replies, Serving};
use zenkey_model::config::v2::{
    self, Answer, Interface, Mint, Output, Reply, Res, ResBody, Resources, Start, State, Step,
    TypeRef,
};
use zenkey_model::config::{self, Call, ControlOp, DesiredConfig, Time};
use zenkey_model::contract::{Contract, Rate, load_path};
use zenkey_model::packed;
use zenkey_model::wire::{Envelope, Run, Seq, Stamp, Tag};

use super::{Layer, device_result, profiles, read_json, unhex};

fn dir() -> PathBuf {
    profiles().join("config/conformance")
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// The test contract, `rfcfg.v1`, loaded and linted.
fn rfcfg() -> Contract {
    let l = load_path(&dir().join("contracts/rfcfg.v1.toml"));
    l.contract
        .unwrap_or_else(|| panic!("rfcfg.v1 does not load:\n{}", l.report))
}

fn rfcfg_interface() -> Interface {
    Interface::of(&rfcfg()).expect("rfcfg.v1 declares its groups")
}

fn layout_json(l: &packed::Layout) -> Value {
    json!({
        "tag": l.tag(),
        "sha256": l.sha256_hex(),
        "min_bits": l.min_bits(),
        "max_bits": l.max_bits(),
    })
}

fn stamp_of(v: &Value) -> Stamp {
    let run = u32::try_from(v["run"].as_u64().expect("run")).expect("a run");
    Stamp {
        run: match v["run_width"].as_u64() {
            Some(32) => Run::U32(run),
            _ => Run::U16(u16::try_from(run).expect("a 16-bit run")),
        },
        seq: Seq::new(u32::try_from(v["seq"].as_u64().expect("seq")).expect("a seq"))
            .expect("a seq"),
    }
}

// --- derive.json ------------------------------------------------------------------

/// A type reference as `derive.json` resolves one: `packed:[<stem>#]<Name>`,
/// a JSON Schema type `{kind, name, schema}`, or any other.
fn type_ref(v: &Value) -> Option<TypeRef> {
    if v.is_null() {
        return None;
    }
    if let Some(s) = v.as_str() {
        return Some(match s.strip_prefix("packed:") {
            Some(rest) => match rest.split_once('#') {
                Some((stem, name)) => TypeRef::Packed {
                    stem: Some(stem.to_owned()),
                    name: name.to_owned(),
                },
                None => TypeRef::Packed {
                    stem: None,
                    name: rest.to_owned(),
                },
            },
            None => TypeRef::Other,
        });
    }
    Some(match v["kind"].as_str() {
        Some("jsonschema") => TypeRef::JsonSchema {
            name: v["name"].as_str().expect("name").to_owned(),
            schema: v["schema"].as_str().expect("schema").to_owned(),
        },
        Some("packed") => TypeRef::Packed {
            stem: None,
            name: v["name"].as_str().expect("name").to_owned(),
        },
        _ => TypeRef::Other,
    })
}

fn retention_s(s: &str) -> u64 {
    let (n, unit) = s.split_at(s.len() - 1);
    let n: u64 = n.parse().expect("a retention");
    n * match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        "d" => 86_400,
        "w" => 604_800,
        other => panic!("unit {other:?}"),
    }
}

/// A resource as `derive.json`'s `contracts_base` resolves one.
fn resource(template: &str, v: &Value) -> Res {
    let kind = match v["kind"].as_str().expect("kind") {
        "stream" => Kind::Stream,
        "state" => Kind::State,
        "event" => Kind::Event,
        "operation" => Kind::Operation,
        other => panic!("kind {other:?}"),
    };
    let body = if kind == Kind::Operation {
        ResBody::Operation {
            request: type_ref(&v["request"]).expect("a request"),
            response: type_ref(&v["response"]).expect("a response"),
            error: type_ref(&v["error"]),
            fanout: serde_json::from_value::<Fanout>(v["fanout"].clone()).expect("fanout"),
            idempotent: v["idempotent"].as_bool().expect("idempotent"),
            serving: serde_json::from_value::<Serving>(v["serving"].clone()).expect("serving"),
            replies: serde_json::from_value::<Replies>(v["replies"].clone()).expect("replies"),
        }
    } else {
        ResBody::Data {
            type_: type_ref(&v["type"]).expect("a type"),
            rate: v["rate"].as_str().map(|r| Rate::parse(r).expect("a rate")),
            retention_s: v["retention"].as_str().map(retention_s),
        }
    };
    Res {
        template: template.to_owned(),
        kind,
        params: serde_json::from_value(v["params"].clone()).expect("params"),
        optional: v["optional"].as_bool().expect("optional"),
        annotations: serde_json::from_value(v["annotations"].clone()).expect("annotations"),
        body,
    }
}

/// A `contracts` case's resources: the test contract resolved, the case's
/// `uses`, `resources` and `types` in place of its own.
fn case_resources(doc: &Value, case: &Value) -> Resources {
    let mut resources: BTreeMap<String, Value> =
        serde_json::from_value(doc["contracts_base"]["resources"].clone()).expect("resources");
    if let Some(m) = case["resources"].as_object() {
        for (t, r) in m {
            if r.is_null() {
                resources.remove(t);
            } else {
                resources.insert(t.clone(), r.clone());
            }
        }
    }
    let mut packed_doc = doc["contracts_packed"].clone();
    if let Some(m) = case["types"].as_object() {
        for (n, t) in m {
            packed_doc["types"][n] = t.clone();
        }
    }
    let uses = if case["uses"].is_null() {
        &doc["contracts_base"]["uses"]
    } else {
        &case["uses"]
    };
    Resources {
        uses: serde_json::from_value(uses.clone()).expect("uses"),
        resources: resources.iter().map(|(t, r)| resource(t, r)).collect(),
        packed: vec![("rfcfg".to_owned(), packed_doc)],
    }
}

fn derived_json(i: &Interface) -> (Value, Value) {
    let mut fields = serde_json::Map::new();
    let mut layouts = serde_json::Map::new();
    for n in i.derived.names() {
        let d = i.derived.declaration(n).expect("a derived type");
        fields.insert(n.to_owned(), json!({ "fields": d["fields"] }));
        layouts.insert(
            n.to_owned(),
            layout_json(i.derived.layout(n).expect("a layout")),
        );
    }
    (Value::Object(fields), Value::Object(layouts))
}

/// `config/conformance/v2/derive.json`: `config.groups` read and its types
/// derived, or the reasons it is invalid; and the contract's lint
/// (config.v2 §2.2, §3).
#[test]
fn config_v2_derive() {
    let doc = read_json(&dir().join("v2/derive.json"));
    let files = [("schema", &doc["schema"])];
    for case in doc["cases"].as_array().expect("cases") {
        let note = case["note"].as_str().expect("note");
        let got = match Interface::read(&case["groups"], &files) {
            Ok(i) => {
                let (derived, layouts) = derived_json(&i);
                json!({
                    "declaration": "declared",
                    "groups": i.groups.to_json(),
                    "derived": derived,
                    "layouts": layouts,
                })
            }
            Err(reasons) => json!({
                "declaration": "invalid",
                "reasons": reasons.iter().map(|r| json!({
                    "entry": r.entry,
                    "reason": r.reason.token(),
                })).collect::<Vec<_>>(),
            }),
        };
        assert_eq!(case["expect"], got, "{note}");
    }
    // The test contract's groups, and its standard schema by artifact id.
    let c = rfcfg();
    let i = Interface::of(&c).expect("rfcfg.v1's groups");
    assert_eq!(
        doc["contract_groups"],
        i.groups.to_json(),
        "contract_groups"
    );
    let id = doc["standard_schema"]["id"].as_str().expect("id");
    assert_eq!(id, v2::STANDARD_SCHEMA, "the file is the last revision");
    assert_eq!(
        doc["standard_schema"]["revisions"],
        json!(v2::STANDARD_SCHEMAS),
        "the standard schema's revisions, in order"
    );
    // The file's id is the sha256 of its JCS bytes: the contract's lock
    // computed it, below. The first revision's is the copy an adopter
    // that declares no enum and no fixed parameter still lists.
    let artifact = |p: PathBuf| zenkey_model::schema::Artifact {
        kind: zenkey_model::schema::SchemaKind::JsonSchema,
        name: "config.v2".to_owned(),
        data: zenkey_model::schema::ArtifactData::Json(read_json(&p)),
    };
    assert_eq!(
        artifact(profiles().join("config/config.v2.json")).id(),
        v2::STANDARD_SCHEMAS[1],
        "the file's id"
    );
    assert_eq!(
        artifact(profiles().join(format!(
            ".schemas/config.v2/{}.json",
            v2::STANDARD_SCHEMAS[0].trim_start_matches("sha256:")
        )))
        .id(),
        v2::STANDARD_SCHEMAS[0],
        "the first revision's file"
    );
    let event = c
        .resource(zenkey_model::grammar::KindToken::Events, v2::CHANGE)
        .expect("events/change");
    match &event.body {
        zenkey_model::contract::Body::Data(d) => assert_eq!(
            d.type_,
            zenkey_model::schema::TypeId::JsonSchema {
                name: v2::EVENT_TYPE.to_owned(),
                schema: id.to_owned()
            },
            "the standard schema's id is the sha256 of its JCS bytes"
        ),
        zenkey_model::contract::Body::Operation(_) => panic!("change is an event"),
    }
    for case in doc["contracts"].as_array().expect("contracts") {
        let note = case["note"].as_str().expect("note");
        let resources = match case["contract"].as_str() {
            Some(p) => {
                let l = load_path(&dir().join(p));
                Resources::of(
                    &l.contract
                        .unwrap_or_else(|| panic!("{note}: {p} does not load:\n{}", l.report)),
                )
            }
            None => case_resources(&doc, case),
        };
        let got: Vec<Value> = v2::lint(&resources)
            .iter()
            .map(|f| json!({"at": f.at, "reason": f.reason.token()}))
            .collect();
        assert_eq!(case["expect"]["findings"], json!(got), "{note}");
    }
}

/// `zk2 config derive`'s output is the test contract's packed file's eight
/// derived types, descriptions included.
#[test]
fn config_v2_derived_types_are_rfcfgs() {
    let i = rfcfg_interface();
    let packed_doc = read_json(&dir().join("contracts/rfcfg.json"));
    let text: Value = serde_json::from_str(&i.derived.to_text()).expect("JSON");
    let names: Vec<&str> = i.derived.names().collect();
    assert_eq!(
        names,
        [
            "Record", "SetDuty", "SetRadio", "SetLink", "SetSim", "SetQueue", "Control", "Error"
        ]
    );
    for n in names {
        assert_eq!(text["types"][n], packed_doc["types"][n], "{n}");
    }
    assert_eq!(
        text["types"].as_object().map(serde_json::Map::len),
        Some(8),
        "the derived types alone"
    );
    assert!(v2::lint_contract(&rfcfg()).is_empty());
}

// --- a derived type at the tag 0 (core §7.6, §9.2's E051; #1152) ---------------------

/// `rfcfg.v1`'s shape with `derive.json` case 2's declaration, a contract
/// group alone (`modulation`), and so no `set/<group>`: `config`'s type is
/// `config_type`, and `uses` lists `uses`.
fn modcfg_text(config_type: &str, uses: &str) -> String {
    let mut text = format!(
        r#"[interface]
name  = "modcfg"
major = 1
minor = 0
uses  = [{uses}]

[schemas]
packed     = ["modcfg.json"]
jsonschema = ["config.v2.json"]

[defaults.operation]
idempotent = false
fanout     = "forbidden"

[resources.config]
kind = "state"
type = "packed:{config_type}"

[resources.config.annotations]
"freshness.ttl_s" = 60
"config.groups"   = [{{ name = "modulation", class = "contract", type = "packed:Modulation" }}]

[resources.change]
kind      = "event"
type      = "json:ConfigChangeEvent"
rate      = "burst(600/h)"
retention = "7d"
"#
    );
    for op in v2::CONTROLS {
        text += &format!(
            "\n[resources.{op}]\nkind     = \"operation\"\nrequest  = \"packed:Control\"\n\
             response = \"packed:Record\"\nerror    = \"packed:Error\"\n"
        );
        if op == "persist" {
            text += "optional = true\n";
        }
    }
    text
}

const BOTH: &str = r#""config.v2", "freshness.v2""#;

/// `derive.json` case 2: its group type, `Modulation`, as the case's
/// schema declares it, and its declaration's derived types' expected
/// layouts.
fn case2() -> (Value, Value) {
    let doc = read_json(&dir().join("v2/derive.json"));
    let case = &doc["cases"][2];
    assert_eq!(
        case["groups"],
        json!([{"name": "modulation", "class": "contract", "type": "packed:Modulation"}]),
        "{}",
        case["note"]
    );
    (
        doc["schema"]["types"]["Modulation"].clone(),
        case["expect"]["layouts"].clone(),
    )
}

/// A scratch directory holding `file` (its text `contract`), a packed file
/// `modcfg.json` of `types`, and config.v2's standard schema.
fn scratch(name: &str, file: &str, contract: &str, types: &Value) -> PathBuf {
    let d = std::env::temp_dir().join(format!("zk2-e051-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::copy(
        profiles().join("config/config.v2.json"),
        d.join("config.v2.json"),
    )
    .unwrap();
    std::fs::write(d.join(file), contract).unwrap();
    std::fs::write(
        d.join("modcfg.json"),
        serde_json::to_string_pretty(&json!({ "types": types })).unwrap(),
    )
    .unwrap();
    d
}

/// `zk2 <args>`: its exit code, its stdout and its stderr.
fn zk2(args: &[&str]) -> (Option<i32>, String, String) {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_zk2"))
        .args(args)
        .output()
        .expect("runs");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Case 2's group type and the types `zk2 config derive` writes from its
/// declaration, read by the model.
fn case2_types() -> Value {
    let (modulation, _) = case2();
    let files = json!({ "types": { "Modulation": modulation } });
    let annotation =
        json!([{"name": "modulation", "class": "contract", "type": "packed:Modulation"}]);
    let i = Interface::read(&annotation, &[("modcfg", &files)]).expect("case 2 is valid");
    let mut types: Value =
        serde_json::from_str::<Value>(&i.derived.to_text()).expect("JSON")["types"].take();
    types["Modulation"] = modulation;
    types
}

/// Core 0.117 §7.6, "A derived type may be 0", and config.v2 0.6 §3, "One
/// in 16 has the layout tag 0, and E051 does not read it" (F-619):
/// `derive.json` case 2 derives a `Record` at the tag 0. `zk2 config
/// derive` writes it into the contract's packed file, and the contract
/// loads with no code, `zk2 contract lint` exits 0 with no E051, and
/// config.v2's lint has no finding.
#[test]
fn a_derived_record_at_the_tag_0_draws_no_e051() {
    let (modulation, layouts) = case2();
    let d = scratch(
        "derived",
        "modcfg.v1.toml",
        &modcfg_text("Record", BOTH),
        &json!({ "Modulation": modulation }),
    );
    let contract = d.join("modcfg.v1.toml").display().to_string();
    let (code, out, err) = zk2(&["config", "derive", &contract]);
    assert_eq!(code, Some(0), "{err}");
    let mut types: Value = serde_json::from_str::<Value>(&out).expect("JSON")["types"].take();
    let names: Vec<&String> = types.as_object().expect("types").keys().collect();
    assert_eq!(
        names,
        ["Control", "Error", "Record"],
        "no Set<T>: no settable group"
    );
    types["Modulation"] = modulation;
    std::fs::write(
        d.join("modcfg.json"),
        serde_json::to_string_pretty(&json!({ "types": types })).unwrap(),
    )
    .unwrap();

    let l = load_path(&d.join("modcfg.v1.toml"));
    assert!(l.report.codes().is_empty(), "{}", l.report);
    let c = l.contract.expect("it loads");
    let record = Interface::of(&c)
        .expect("its groups")
        .derived
        .record()
        .clone();
    assert_eq!(
        layout_json(&record),
        layouts["Record"],
        "derive.json case 2's Record"
    );
    assert_eq!(record.tag(), 0);
    assert_eq!(v2::lint_contract(&c), []);
    let (code, _, err) = zk2(&["contract", "lint", &contract]);
    assert_eq!(code, Some(0), "{err}");
    assert!(!err.contains("E051"), "{err}");
    std::fs::remove_dir_all(d).unwrap();
}

/// E051 reads every other type at the tag 0 as before (cascade 7): the
/// derived `Record`'s declaration in a contract that declares it freely;
/// copied under a name no resource gives; beside a written type at 0 as
/// `config`'s, no derivation; and in case 2's contract with `config.v2`
/// left out of `uses`, which derives nothing (E020 for its annotation).
#[test]
fn a_type_at_the_tag_0_no_profile_derives_draws_e051() {
    let types = case2_types();
    let free = r#"[interface]
name  = "free"
major = 1
minor = 0

[schemas]
packed = ["modcfg.json"]

[resources.level]
kind = "stream"
type = "packed:Record"
"#;
    let d = scratch("free", "free.v1.toml", free, &types);
    let l = load_path(&d.join("free.v1.toml"));
    assert_eq!(l.report.codes(), ["E051"], "{}", l.report);
    assert!(
        l.report.to_string().contains("types.Record"),
        "{}",
        l.report
    );
    let (code, _, err) = zk2(&[
        "contract",
        "lint",
        &d.join("free.v1.toml").display().to_string(),
    ]);
    assert_eq!(code, Some(1), "{err}");
    assert!(
        err.contains("E051") && err.contains("types.Record"),
        "{err}"
    );
    std::fs::remove_dir_all(d).unwrap();

    let zero = read_json(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../spec/conformance/contracts/schemas/packed/tag.json"),
    )["types"]["Zero"]
        .clone();
    let mut copy = types.clone();
    copy["Copy"] = types["Record"].clone();
    let mut written = types.clone();
    written["Zero"] = zero;
    for (name, contract, types, codes, at) in [
        (
            "copy",
            modcfg_text("Record", BOTH),
            copy,
            vec!["E051"],
            "types.Copy",
        ),
        (
            "written",
            modcfg_text("Zero", BOTH),
            written,
            vec!["E051"],
            "types.Zero",
        ),
        (
            "unused",
            modcfg_text("Record", r#""freshness.v2""#),
            types,
            vec!["E020", "E051"],
            "types.Record",
        ),
    ] {
        let d = scratch(name, "modcfg.v1.toml", &contract, &types);
        let l = load_path(&d.join("modcfg.v1.toml"));
        assert_eq!(l.report.codes(), codes, "{name}: {}", l.report);
        let e051: Vec<String> = l
            .report
            .0
            .iter()
            .filter(|x| x.code == "E051")
            .map(|x| x.at.clone())
            .collect();
        assert_eq!(e051.len(), 1, "{name}: {}", l.report);
        assert!(e051[0].ends_with(at), "{name}: {}", l.report);
        std::fs::remove_dir_all(d).unwrap();
    }
}

// --- records.json -------------------------------------------------------------------

/// A revision's interface from `derive.json`'s spelling of its groups: the
/// annotation and a packed file of the group types it names.
fn interface_of_groups(groups: &Value) -> Interface {
    let mut annotation = Vec::new();
    let mut types = serde_json::Map::new();
    for g in groups.as_array().expect("groups") {
        if g == "..." {
            annotation.push(json!("..."));
            continue;
        }
        let mut entry = json!({
            "name": g["name"],
            "class": g["class"],
            "type": format!("packed:{}", g["type"].as_str().expect("type")),
        });
        let mut units = serde_json::Map::new();
        let mut sensitive = Vec::new();
        let mut fields = Vec::new();
        for p in g["parameters"].as_array().expect("parameters") {
            let mut f = json!({"name": p["name"], "type": p["kind"]});
            if p["kind"] == "int" || p["kind"] == "fixed" {
                f["minimum"] = p["minimum"].clone();
                f["maximum"] = p["maximum"].clone();
            }
            if p["kind"] == "fixed" {
                f["resolution"] = p["resolution"].clone();
            }
            if p["kind"] == "enum" {
                f["values"] = p["values"].clone();
            }
            if p["kind"] == "text" {
                f["max_bytes"] = p["max_bytes"].clone();
            }
            fields.push(f);
            if let Some(u) = p["unit"].as_str() {
                units.insert(p["name"].as_str().expect("name").into(), json!(u));
            }
            if p["sensitive"] == true {
                sensitive.push(p["name"].clone());
            }
        }
        if !units.is_empty() {
            entry["units"] = Value::Object(units);
        }
        if !sensitive.is_empty() {
            entry["sensitive"] = json!(sensitive);
        }
        types.insert(
            g["type"].as_str().expect("type").into(),
            json!({ "fields": fields }),
        );
        annotation.push(entry);
    }
    let doc = json!({ "types": types });
    let i = Interface::read(&Value::Array(annotation), &[("growth", &doc)])
        .expect("a declaration's groups");
    assert_eq!(&i.groups.to_json(), groups, "a declaration read back");
    i
}

fn read_json_state(i: &Interface, tag: u8, bytes: &[u8], epoch: i64) -> Value {
    match i.read_record(tag, bytes, epoch) {
        Ok(s) => json!({ "state": s }),
        Err(r) => json!({ "refused": r.token() }),
    }
}

/// `config/conformance/v2/records.json`: an owner's state written as a
/// record, its put and its reply; records read back or refused; and two
/// revisions read by each other (config.v2 §2.3, §3).
#[test]
fn config_v2_records() {
    let doc = read_json(&dir().join("v2/records.json"));
    records_section(&rfcfg_interface(), &doc);
    // Text 0.7: a declaration of the four kinds.
    let kinds = &doc["kinds"];
    records_section(&interface_of_groups(&kinds["groups"]), kinds);
    // Text 0.8: a declaration of text parameters.
    let text = &doc["text"];
    records_section(&interface_of_groups(&text["groups"]), text);
    growth_section(&doc["growth"]);
}

/// A section's `layout`, `writes` and `reads` under the interface `i`.
fn records_section(i: &Interface, doc: &Value) {
    assert_eq!(doc["layout"], layout_json(i.derived.record()), "layout");
    let tag = Tag::new(i.derived.record().tag()).expect("a tag");
    assert!(!doc["writes"].as_array().expect("writes").is_empty());
    for w in doc["writes"].as_array().expect("writes") {
        let note = w["note"].as_str().expect("note");
        let epoch = w["epoch"].as_i64().expect("epoch");
        let state: State = serde_json::from_value(w["state"].clone()).expect("a state");
        let rec = i.write_record(&state, epoch).expect("written");
        let stamp = stamp_of(&w["stamp"]);
        let got = json!({
            "fields": i.fields(&state),
            "bits": rec.bit_string(),
            "hex": hex(&rec.bytes),
            "bytes": rec.bytes.len(),
            "mutation": hex(&Envelope::mutation(tag, stamp, &rec.bytes).write()),
            "value": hex(&Envelope::value(tag, stamp, &rec.bytes).write()),
        });
        assert_eq!(w["expect"], got, "{note}");
        assert_eq!(
            i.read_record(tag.get(), &rec.bytes, epoch).as_ref(),
            Ok(&state),
            "{note}: read back"
        );
    }
    for r in doc["reads"].as_array().expect("reads") {
        let note = r["note"].as_str().expect("note");
        let got = read_json_state(
            i,
            u8::try_from(r["tag"].as_u64().expect("tag")).expect("a tag"),
            &unhex(r["hex"].as_str().expect("hex")),
            r["epoch"].as_i64().expect("epoch"),
        );
        assert_eq!(r["expect"], got, "{note}");
    }
}

/// `growth`: two revisions read by each other.
fn growth_section(g: &Value) {
    let revisions: BTreeMap<&str, Interface> = g["groups"]
        .as_object()
        .expect("groups")
        .iter()
        .map(|(n, gs)| (n.as_str(), interface_of_groups(gs)))
        .collect();
    let tags: BTreeSet<u8> = revisions
        .values()
        .map(|i| i.derived.record().tag())
        .collect();
    assert_eq!(tags.len(), 1, "growth behind the marker keeps Record's tag");
    let tag = *tags.first().expect("a tag");
    for r in g["records"]
        .as_array()
        .expect("records")
        .iter()
        .chain(g["reads"].as_array().expect("reads"))
    {
        let reader = &revisions[r["read_by"].as_str().expect("read_by")];
        let got = read_json_state(reader, tag, &unhex(r["hex"].as_str().expect("hex")), 0);
        assert_eq!(r["expect"], got, "{r}");
    }
}

// --- validation.json and window.json --------------------------------------------------

fn facts_of(s: &Value) -> v2::Facts {
    v2::Facts {
        revision: u32::try_from(s["revision"].as_u64().expect("revision")).expect("32 bits"),
        pending: (!s["pending"].is_null()).then(|| v2::PendingFacts {
            token: s["pending"]["token"].as_u64().expect("token"),
            applied: s["pending"]["applied"].as_bool().expect("applied"),
            deadline_passed: s["pending"]["deadline_passed"]
                .as_bool()
                .expect("deadline_passed"),
        }),
        last: (!s["last"].is_null()).then(|| v2::LastFacts {
            token: s["last"]["token"].as_u64().expect("token"),
            set_sensitive: s["last"]["set_sensitive"].as_bool().expect("set_sensitive"),
        }),
        persist: s["persist"].as_bool().expect("persist"),
        in_flight: s["in_flight"].as_bool().expect("in_flight"),
        writable: serde_json::from_value(s["writable"].clone()).expect("writable"),
    }
}

fn control_op(op: &str) -> ControlOp {
    match op {
        "confirm" => ControlOp::Confirm,
        "cancel" => ControlOp::Cancel,
        "extend" => ControlOp::Extend,
        "persist" => ControlOp::Persist,
        other => panic!("op {other:?}"),
    }
}

/// `config/conformance/v2/validation.json`: one request against an owner's
/// state, accepted or refused in the error form; and desired documents
/// refused whole (config.v2 §2.5, §2.10, §2.13, §2.18).
#[test]
fn config_v2_validation() {
    let doc = read_json(&dir().join("v2/validation.json"));
    validation_section(&rfcfg_interface(), &doc, &doc);
    // Text 0.7: a declaration of the four kinds.
    let kinds = &doc["kinds"];
    validation_section(&interface_of_groups(&kinds["groups"]), &doc, kinds);
    // Text 0.8: a declaration of text parameters.
    let text = &doc["text"];
    validation_section(&interface_of_groups(&text["groups"]), &doc, text);
}

/// A section's `cases` and `desired` under the interface `i`, with the
/// file's `stamp` and `error_tag`.
fn validation_section(i: &Interface, file: &Value, doc: &Value) {
    let stamp = stamp_of(&file["stamp"]);
    assert_eq!(
        file["error_tag"],
        json!(i.derived.error().tag()),
        "Error's tag"
    );
    assert!(!doc["cases"].as_array().expect("cases").is_empty());
    for case in doc["cases"].as_array().expect("cases") {
        let note = case["note"].as_str().expect("note");
        let payload = unhex(case["hex"].as_str().expect("hex"));
        let facts = facts_of(&case["state"]);
        let op = case["op"].as_str().expect("op");
        // The request's JSON reading, where it parses, both ways.
        if !case["fields"].is_null() {
            if op == "set" {
                let g = case["group"].as_str().expect("group");
                let (s, fields) = i
                    .decode_set(g, &payload)
                    .expect("a settable group")
                    .expect("parses");
                assert_eq!(case["fields"], fields, "{note}: the request read");
                assert_eq!(s.to_json(), fields, "{note}: Set's reading");
                assert_eq!(
                    i.encode_set(g, &s).as_deref(),
                    Ok(payload.as_slice()),
                    "{note}"
                );
            } else {
                let c = i.decode_control(&payload).expect("parses");
                assert_eq!(case["fields"], c.to_json(), "{note}: the request read");
                assert_eq!(
                    i.encode_control(&c).as_deref(),
                    Ok(payload.as_slice()),
                    "{note}"
                );
            }
        }
        let result = if op == "set" {
            v2::validate_set(i, &facts, case["group"].as_str().expect("group"), &payload)
                .expect("a settable group")
        } else {
            v2::validate_control(i, control_op(op), &facts, &payload)
        };
        let got = match super::under_encoding(case, result) {
            Ok(()) => json!({"accepted": true}),
            Err(r) => json!({
                "refused": {
                    "code": r.code.as_str(),
                    "cause": r.cause(),
                    "app": r.app.as_ref().map(|_| v2::DEVICE_REFUSED),
                },
                "reply_err": hex(&i.error(&r, stamp).payload),
            }),
        };
        assert_eq!(case["expect"], got, "{note}");
    }
    for case in doc["desired"].as_array().expect("desired") {
        let note = case["note"].as_str().expect("note");
        let d: DesiredConfig =
            serde_json::from_value(case["document"].clone()).expect("a document");
        let writable: BTreeSet<String> =
            serde_json::from_value(case["writable"].clone()).expect("writable");
        let got = match v2::check_desired(i, &writable, &d) {
            Ok(()) => json!({"accepted": true}),
            Err(r) => json!({"refused": {
                "code": r.code.map(v2::DesiredCode::as_str),
                "group": r.group,
                "parameter": r.parameter,
            }}),
        };
        assert_eq!(case["expect"], got, "{note}");
    }
}

/// `config/conformance/v2/window.json`: the window, the deadline and
/// `apply_at`, rounded up to whole seconds, and their codes (config.v2
/// §2.8).
#[test]
fn config_v2_window() {
    let doc = read_json(&dir().join("v2/window.json"));
    for case in doc["cases"].as_array().expect("cases") {
        let note = case["note"].as_str().expect("note");
        let n = |k: &str| case[k].as_i64().unwrap_or_else(|| panic!("{note}: {k}"));
        let cs = u16::try_from(n("confirm_s")).expect("confirm_s");
        let fs = u16::try_from(n("floor_s")).expect("floor_s");
        let epoch = n("epoch");
        let code =
            |t: Time| packed::time_code(t.millis().into(), Some(epoch), false).expect("a time");
        let deadline = v2::deadline(Time::from_millis(n("received")), cs, fs);
        let mut got = json!({
            "window_s": config::window(cs.into(), fs.into()),
            "deadline": deadline.millis(),
            "deadline_code": code(deadline),
        });
        if let Some(d) = case["device_apply_at"].as_i64() {
            let a = v2::apply_at(Time::from_millis(d));
            got["apply_at"] = json!(a.millis());
            got["apply_at_code"] = json!(code(a));
        }
        assert_eq!(case["expect"], got, "{note}");
    }
}

// --- lifecycle.json and redaction.json ------------------------------------------------

/// The runs a fixture's owner takes, in order, each with its token
/// counter's start, and the first run's first seq.
struct Runs {
    runs: Vec<(Run, u16)>,
    at: usize,
    next: u32,
    last: Option<u32>,
}

impl Runs {
    fn of(setup: &Value) -> Self {
        let counters = setup["counters"].as_array().expect("counters");
        let runs = setup["runs"]
            .as_array()
            .expect("runs")
            .iter()
            .enumerate()
            .map(|(k, r)| {
                let n = u32::try_from(r["run"].as_u64().expect("run")).expect("a run");
                let run = match r["width"].as_u64() {
                    Some(32) => Run::U32(n),
                    _ => Run::U16(u16::try_from(n).expect("16 bits")),
                };
                let c = counters
                    .get(k)
                    .and_then(Value::as_u64)
                    .map_or(0, |c| u16::try_from(c).expect("a counter"));
                (run, c)
            })
            .collect();
        Self {
            runs,
            at: 0,
            next: setup["seq_start"]
                .as_u64()
                .map_or(0, |s| u32::try_from(s).expect("a seq")),
            last: None,
        }
    }
}

impl Mint for Runs {
    fn run(&self) -> Run {
        self.runs[self.at].0
    }

    fn last_seq(&self) -> Option<Seq> {
        self.last.and_then(Seq::new)
    }

    fn stamp(&mut self) -> Stamp {
        if self.next > Seq::MAX.get() {
            self.next_run();
        }
        let seq = self.next;
        self.next += 1;
        self.last = Some(seq);
        Stamp {
            run: self.run(),
            seq: Seq::new(seq).expect("a seq"),
        }
    }

    fn next_run(&mut self) {
        self.at += 1;
        assert!(self.at < self.runs.len(), "the fixture lists no run more");
        self.next = 0;
        self.last = None;
    }

    fn counter_start(&mut self) -> u16 {
        self.runs[self.at].1
    }
}

fn owner_under(iface: Interface, setup: &Value, runs: &mut Runs) -> (v2::Owner, Output) {
    let startup: Layer<(config::Value, config::Source)> =
        serde_json::from_value::<Layer<serde_json::Map<String, Value>>>(setup["startup"].clone())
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
    v2::Owner::start(
        iface,
        Start {
            service: setup["service"].as_str().expect("service").into(),
            startup,
            overlay: serde_json::from_value(setup["overlay"].clone()).expect("overlay"),
            floor_s: u16::try_from(setup["floor_s"].as_u64().expect("floor_s")).expect("16 bits"),
            apply_after: Duration::from_millis(
                setup["apply_after_ms"].as_u64().expect("apply_after_ms"),
            ),
            persist: setup["persist"].as_bool().expect("persist"),
            writable: serde_json::from_value(setup["writable"].clone()).expect("writable"),
            events: Vec::new(),
            epoch: setup["epoch"].as_i64().expect("epoch"),
        },
        runs,
    )
    .expect("a valid setup")
}

/// What one step wrote.
#[derive(Default)]
struct Wrote {
    acts: Vec<&'static str>,
    out: Output,
}

impl Wrote {
    fn take(&mut self, out: Output) {
        self.out.puts.extend(out.puts);
        if out.reply.is_some() {
            self.out.reply = out.reply;
        }
        self.out.events.extend(out.events);
    }

    fn json(&self) -> Value {
        json!({
            "acts": self.acts,
            "puts": self.out.puts.iter().map(|p| json!({
                "run": p.stamp.run.value(),
                "seq": p.stamp.seq.get(),
                "record": p.state,
                "hex": hex(&p.payload),
            })).collect::<Vec<_>>(),
            "reply": self.out.reply.as_ref().map_or(Value::Null, reply_json),
            "events": self.out.events.iter().map(|e| json!({
                "run": e.stamp.run.value(),
                "seq": e.stamp.seq.get(),
                "event": e.event,
            })).collect::<Vec<_>>(),
        })
    }
}

fn reply_json(r: &Reply) -> Value {
    match &r.answer {
        Answer::Value { stamp, state } => json!({"value": {
            "run": stamp.run.value(),
            "seq": stamp.seq.get(),
            "record": state,
            "hex": hex(&r.payload),
        }}),
        Answer::Error {
            stamp,
            code,
            cause,
            app,
            message,
        } => json!({"error": {
            "run": stamp.run.value(),
            "seq": stamp.seq.get(),
            "code": code.as_str(),
            "cause": cause.map(|c| c.as_str()),
            "app": app.then_some(v2::DEVICE_REFUSED),
            "message": message,
            "hex": hex(&r.payload),
        }}),
    }
}

/// Runs a step to its answer, each act with the next device result.
fn drive(
    owner: &mut v2::Owner,
    now: Time,
    mut step: Step,
    device: &mut VecDeque<Value>,
    runs: &mut Runs,
    wrote: &mut Wrote,
) {
    loop {
        match step {
            Step::Done(out) => {
                wrote.take(out);
                return;
            }
            Step::Act(a) => {
                wrote.acts.push(match a {
                    config::Act::Apply { .. } => "apply",
                    config::Act::Undo { .. } => "undo",
                });
                let r = device.pop_front().unwrap_or(json!("ok"));
                step = owner.finish(now, device_result(&r), runs);
            }
        }
    }
}

/// Runs one lifecycle step.
fn run_step(owner: &mut v2::Owner, step: &Value, runs: &mut Runs) -> Wrote {
    let now = Time::from_millis(step["t"].as_i64().expect("t"));
    let mut device: VecDeque<Value> = step["device"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into();
    let call = Call {
        actor: step["call"]["actor"].as_str().map(str::to_owned),
        request_id: step["call"]["request_id"].as_str().map(str::to_owned),
    };
    let payload = step["hex"].as_str().map(unhex).unwrap_or_default();
    let mut wrote = Wrote::default();
    match step["do"].as_str().expect("do") {
        "set" => {
            let s = owner.set(
                now,
                step["group"].as_str().expect("group"),
                &payload,
                &call,
                runs,
            );
            drive(owner, now, s, &mut device, runs, &mut wrote);
        }
        "confirm" => {
            let s = owner.confirm(now, &payload, &call, runs);
            drive(owner, now, s, &mut device, runs, &mut wrote);
        }
        "cancel" => {
            let s = owner.cancel(now, &payload, &call, runs);
            drive(owner, now, s, &mut device, runs, &mut wrote);
        }
        "extend" => {
            let s = owner.extend(now, &payload, &call, runs);
            drive(owner, now, s, &mut device, runs, &mut wrote);
        }
        "persist" => match owner.persist(now, &payload, runs) {
            Ok(plan) => {
                let out = owner.persisted(plan, runs);
                wrote.take(out);
            }
            Err(out) => wrote.take(out),
        },
        "due" => {
            while let Some(s) = owner.due(now, runs) {
                drive(owner, now, s, &mut device, runs, &mut wrote);
                if owner.in_flight() {
                    break;
                }
            }
        }
        "restart" => {
            let (next, out) = owner.restart(runs);
            *owner = next;
            wrote.take(out);
        }
        // §2.18: a desired document bound to the owner, as a runtime
        // converges one: what `converge` asks next, each `set` the owner's
        // own, with no caller and so no reply, then the report.
        "desire" => {
            let d: DesiredConfig =
                serde_json::from_value(step["document"].clone()).expect("a document");
            loop {
                match owner.converge(&d) {
                    v2::Converge::Wait => panic!("a desire step with a change pending"),
                    v2::Converge::Refused(r) | v2::Converge::Converged(r) => {
                        wrote.take(owner.report_desired(Some(r), runs));
                        break;
                    }
                    v2::Converge::Set { group, request } => {
                        let payload = owner
                            .interface()
                            .encode_set(&group, &request)
                            .expect("a converging set is written");
                        let s = owner.set(now, &group, &payload, &Call::default(), runs);
                        drive(owner, now, s, &mut device, runs, &mut wrote);
                        let reply = wrote.out.reply.take().expect("the set's answer");
                        assert!(
                            matches!(reply.answer, Answer::Value { .. }),
                            "a converging set the fixtures show is applied"
                        );
                    }
                }
            }
        }
        other => panic!("do {other:?}"),
    }
    wrote
}

fn start_json(out: Output) -> Value {
    Wrote {
        acts: Vec::new(),
        out,
    }
    .json()
}

/// `config/conformance/v2/lifecycle.json`: one owner's puts, replies and
/// events, step by step (config.v2 §2.3, §2.5 to §2.14, §2.17).
#[test]
fn config_v2_lifecycle() {
    let doc = read_json(&dir().join("v2/lifecycle.json"));
    lifecycle_section(&rfcfg_interface(), &doc);
    // Text 0.7: a declaration of the four kinds.
    let kinds = &doc["kinds"];
    lifecycle_section(&interface_of_groups(&kinds["groups"]), kinds);
    // Text 0.8: a declaration of text parameters.
    let text = &doc["text"];
    lifecycle_section(&interface_of_groups(&text["groups"]), text);
}

/// A section's `cases`, each on one owner of the interface `i`.
fn lifecycle_section(i: &Interface, doc: &Value) {
    assert!(!doc["cases"].as_array().expect("cases").is_empty());
    for case in doc["cases"].as_array().expect("cases") {
        let note = case["note"].as_str().expect("note");
        let mut runs = Runs::of(&case["setup"]);
        let (mut owner, start) = owner_under(i.clone(), &case["setup"], &mut runs);
        assert_eq!(case["start"], start_json(start), "{note}: the start");
        for (k, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let got = run_step(&mut owner, step, &mut runs).json();
            assert_eq!(
                step["expect"], got,
                "{note}, step {k} ({} at t={})",
                step["do"], step["t"]
            );
        }
    }
}

/// `config/conformance/v2/redaction.json`: what carries a sensitive value
/// (config.v2 §2.15).
#[test]
fn config_v2_redaction() {
    let doc = read_json(&dir().join("v2/redaction.json"));
    redaction_section(&rfcfg_interface(), &doc, "sim");
    // Text 0.8: a declaration of text parameters, one of them sensitive.
    let text = &doc["text"];
    redaction_section(
        &interface_of_groups(&text["groups"]),
        text,
        text["group"].as_str().expect("group"),
    );
}

/// A section's `cases` and `same_bytes`, on owners of the interface `i`,
/// each call on `group`, which holds the sensitive parameter.
fn redaction_section(i: &Interface, doc: &Value, group: &str) {
    let prefix = format!("{group}__");
    assert!(!doc["cases"].as_array().expect("cases").is_empty());
    for case in doc["cases"].as_array().expect("cases") {
        let note = case["note"].as_str().expect("note");
        let mut runs = Runs::of(&case["setup"]);
        let (mut owner, _) = owner_under(i.clone(), &case["setup"], &mut runs);
        for (k, step) in case["before"]
            .as_array()
            .expect("before")
            .iter()
            .enumerate()
        {
            let got = run_step(&mut owner, step, &mut runs).json();
            assert_eq!(step["expect"], got, "{note}, before {k}");
        }
        let payload = unhex(case["hex"].as_str().expect("hex"));
        let now = Time::from_millis(0);
        let mut wrote = Wrote::default();
        let log = match case["op"].as_str().expect("op") {
            "set" => {
                let mut device: VecDeque<Value> = case["device_words"]
                    .as_str()
                    .map(|w| json!({ "refused": w }))
                    .into_iter()
                    .collect();
                let s = owner.set(now, group, &payload, &Call::default(), &mut runs);
                drive(&mut owner, now, s, &mut device, &mut runs, &mut wrote);
                match i
                    .decode_set(group, &payload)
                    .expect("the group is settable")
                {
                    Ok((_, fields)) => i.log_set(group, &fields),
                    Err(_) => Value::Null,
                }
            }
            "persist" => {
                match owner.persist(now, &payload, &mut runs) {
                    Ok(plan) => {
                        let out = owner.persisted(plan, &mut runs);
                        wrote.take(out);
                    }
                    Err(out) => wrote.take(out),
                }
                i.decode_control(&payload)
                    .map_or(Value::Null, |c| c.to_json())
            }
            other => panic!("op {other:?}"),
        };
        let state = match wrote.out.reply.as_ref().map(|r| &r.answer) {
            Some(Answer::Value { state, .. }) => (**state).clone(),
            _ => owner.state(),
        };
        let part: serde_json::Map<String, Value> = i
            .fields(&state)
            .as_object()
            .expect("fields")
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let got = json!({
            group: part,
            "reply": wrote.out.reply.as_ref().map_or(Value::Null, reply_json),
            "edits": wrote.out.events.first().map_or(Value::Null, |e| json!(e.event.edits)),
            "log": log,
        });
        assert_eq!(case["expect"], got, "{note}");
    }
    // No bit of the record depends on a sensitive value.
    let setup = &doc["cases"][0]["setup"];
    let mut puts = Vec::new();
    let mut requests = Vec::new();
    for pair in doc["same_bytes"].as_array().expect("same_bytes") {
        let mut runs = Runs::of(setup);
        let (mut owner, _) = owner_under(i.clone(), setup, &mut runs);
        let payload = i
            .encode_set(group, &set_of(i, group, &pair["fields"]))
            .expect("a Set<T>");
        // Text 0.8: a request's payload, where the section gives it. Its
        // length does not follow a text's (§2.15).
        if let Some(request) = pair["request"].as_str() {
            assert_eq!(request, hex(&payload), "same_bytes {}", pair["fields"]);
            requests.push(payload.len());
        }
        let mut wrote = Wrote::default();
        let s = owner.set(
            Time::from_millis(0),
            group,
            &payload,
            &Call::default(),
            &mut runs,
        );
        drive(
            &mut owner,
            Time::from_millis(0),
            s,
            &mut VecDeque::new(),
            &mut runs,
            &mut wrote,
        );
        let put = hex(&wrote.out.puts.first().expect("a put").payload);
        assert_eq!(pair["hex"], json!(put), "same_bytes {}", pair["fields"]);
        puts.push(put);
    }
    assert!(puts.windows(2).all(|w| w[0] == w[1]), "equal byte for byte");
    assert!(requests.windows(2).all(|w| w[0] == w[1]), "one length");
}

/// A group's `Set<T>` from its JSON reading.
fn set_of(i: &Interface, group: &str, fields: &Value) -> v2::Set {
    let payload = {
        let layout = i.derived.set(group).expect("a Set<T>").1;
        let rec = layout.write(fields, None).expect("a Set<T>");
        zenkey_model::wire::Request::new(Tag::new(layout.tag()).expect("a tag"), &rec.bytes).write()
    };
    i.decode_set(group, &payload)
        .expect("the group is settable")
        .expect("parses")
        .0
}

/// One call on `owner` at `t_ms`, driven to its answer, the device saying
/// "ok" to every act.
fn call_at(
    owner: &mut v2::Owner,
    runs: &mut Runs,
    t_ms: i64,
    op: &str,
    group: &str,
    fields: &Value,
) -> Wrote {
    let i = owner.interface().clone();
    let now = Time::from_millis(t_ms);
    let call = Call::default();
    let step = match op {
        "set" => {
            let payload = i
                .encode_set(group, &set_of(&i, group, fields))
                .expect("a Set<T>");
            owner.set(now, group, &payload, &call, runs)
        }
        "extend" => {
            let c = v2::Control {
                token: fields["token"].as_u64().expect("token"),
                confirm_s: fields["confirm_s"]
                    .as_u64()
                    .map(|s| u16::try_from(s).expect("16 bits")),
            };
            let payload = i.encode_control(&c).expect("a Control");
            owner.extend(now, &payload, &call, runs)
        }
        other => panic!("op {other:?}"),
    };
    let mut wrote = Wrote::default();
    drive(owner, now, step, &mut VecDeque::new(), runs, &mut wrote);
    wrote
}

/// The code and cause of an error reply, or `("value", None)`.
fn answered(w: &Wrote) -> (String, Option<String>) {
    let r = reply_json(w.out.reply.as_ref().expect("a reply"));
    match r.get("error") {
        Some(e) => (
            e["code"].as_str().expect("code").to_owned(),
            e["cause"].as_str().map(str::to_owned),
        ),
        None => ("value".to_owned(), None),
    }
}

/// #1277, config.v2 §2.8 "A time with no code": an owner whose clock reads
/// before the deployment epoch refuses a `set` that would state a deadline
/// or an `apply_at`, `unavailable` with cause `config`, before the device
/// sees it, and takes nothing; a dry run and a `set` without a window are
/// taken, and a windowed `set` once the clock reads past the epoch.
#[test]
fn a_clock_before_the_epoch_refuses_a_window_and_takes_the_rest() {
    let doc = read_json(&dir().join("v2/lifecycle.json"));
    let mut setup = doc["cases"][0]["setup"].clone();
    let epoch: i64 = 1_767_225_600;
    setup["epoch"] = json!(epoch);
    let mut runs = Runs::of(&setup);
    let (mut owner, start) = owner_under(rfcfg_interface(), &setup, &mut runs);
    assert_eq!(
        start.puts.len(),
        1,
        "the first record has no time: it is put"
    );
    let before = (epoch - 86_400) * 1000;
    let unavailable = (String::from("unavailable"), Some(String::from("config")));

    // A hot set with a window: no act, no put, no event.
    let w = call_at(
        &mut owner,
        &mut runs,
        before,
        "set",
        "duty",
        &json!({"fraction_ppm": 20000, "confirm_s": 10, "dry_run": false}),
    );
    assert_eq!(answered(&w), unavailable, "a hot set with a window");
    assert!(w.acts.is_empty() && w.out.puts.is_empty() && w.out.events.is_empty());
    // The error form carries no message (§2.5); the owner's log has the
    // reason, in the reply's note.
    let reply = w.out.reply.as_ref().expect("a reply");
    let Answer::Error { message, .. } = &reply.answer else {
        panic!("an error")
    };
    assert_eq!(message, &None, "no message sent");
    assert!(
        reply.note.as_deref().is_some_and(
            |n| n.contains("deadline") && n.contains("no code under the deployment epoch")
        ),
        "{:?}",
        reply.note
    );
    // An extend with nothing pending has no change to look a deadline up
    // for: `not_found`, §2.10's own check, which comes before row 15
    // (#1287).
    let w = call_at(
        &mut owner,
        &mut runs,
        before,
        "extend",
        "",
        &json!({"token": 1, "confirm_s": 30}),
    );
    assert_eq!(answered(&w), ("not_found".to_owned(), None));
    assert!(w.acts.is_empty() && w.out.puts.is_empty() && w.out.events.is_empty());
    // A reach set: its apply_at and its deadline have no code.
    let w = call_at(
        &mut owner,
        &mut runs,
        before,
        "set",
        "radio",
        &json!({"frequency_hz": 869_525_000, "confirm_s": 120, "dry_run": false}),
    );
    assert_eq!(answered(&w), unavailable, "a reach set");
    assert!(w.acts.is_empty() && w.out.puts.is_empty() && w.out.events.is_empty());
    assert!(owner.state().pending.is_none(), "nothing pending");
    // A dry run takes no change, so it states no time.
    let w = call_at(
        &mut owner,
        &mut runs,
        before,
        "set",
        "duty",
        &json!({"fraction_ppm": 20000, "confirm_s": 10, "dry_run": true}),
    );
    assert_eq!(answered(&w).0, "value", "a dry run");
    // A set without a window is taken.
    let w = call_at(
        &mut owner,
        &mut runs,
        before,
        "set",
        "duty",
        &json!({"fraction_ppm": 20000, "dry_run": false}),
    );
    assert_eq!(answered(&w).0, "value", "a set without a window");
    assert_eq!(
        (w.acts.len(), w.out.puts.len(), w.out.events.len()),
        (1, 1, 1)
    );
    // The clock set: a window is taken, never busy.
    let w = call_at(
        &mut owner,
        &mut runs,
        (epoch + 60) * 1000,
        "set",
        "duty",
        &json!({"fraction_ppm": 30000, "confirm_s": 10, "dry_run": false}),
    );
    assert_eq!(
        answered(&w).0,
        "value",
        "a window once the clock reads past the epoch"
    );
    assert!(owner.state().pending.is_some());
}

/// #1277, the far end: a deadline 2^32 s or more after the epoch has no
/// code. The last second the epoch codes is taken; one past it is
/// refused, a `set` and an `extend` alike, and an `extend` refused leaves
/// the deadline where it was, the undo coming at it.
#[test]
fn a_deadline_past_the_epochs_32_bits_is_refused_set_and_extend() {
    let doc = read_json(&dir().join("v2/lifecycle.json"));
    let setup = doc["cases"][0]["setup"].clone();
    assert_eq!(setup["epoch"], json!(0));
    let last = i64::from(u32::MAX);
    let unavailable = (String::from("unavailable"), Some(String::from("config")));

    // A deadline at 2^32 s: refused.
    let mut runs = Runs::of(&setup);
    let (mut owner, _) = owner_under(rfcfg_interface(), &setup, &mut runs);
    let w = call_at(
        &mut owner,
        &mut runs,
        (last - 9) * 1000,
        "set",
        "duty",
        &json!({"fraction_ppm": 20000, "confirm_s": 10, "dry_run": false}),
    );
    assert_eq!(answered(&w), unavailable, "a deadline at 2^32 s");
    assert!(w.acts.is_empty() && w.out.puts.is_empty());
    // At 2^32 - 1 s: the last second coded, taken.
    let w = call_at(
        &mut owner,
        &mut runs,
        (last - 10) * 1000,
        "set",
        "duty",
        &json!({"fraction_ppm": 20000, "confirm_s": 10, "dry_run": false}),
    );
    assert_eq!(answered(&w).0, "value", "a deadline at 2^32 - 1 s");
    let p = owner.state().pending.expect("pending");
    assert_eq!(p.deadline, last * 1000);

    // An extend past the end: refused, the deadline kept, the undo at it.
    let mut runs = Runs::of(&setup);
    let (mut owner, _) = owner_under(rfcfg_interface(), &setup, &mut runs);
    let t = (last - 100) * 1000;
    let w = call_at(
        &mut owner,
        &mut runs,
        t,
        "set",
        "duty",
        &json!({"fraction_ppm": 20000, "confirm_s": 10, "dry_run": false}),
    );
    assert_eq!(answered(&w).0, "value");
    let p = owner.state().pending.expect("pending");
    let w = call_at(
        &mut owner,
        &mut runs,
        t + 1000,
        "extend",
        "",
        &json!({"token": p.token, "confirm_s": 200}),
    );
    assert_eq!(answered(&w), unavailable, "an extend past 2^32 s");
    assert!(w.out.puts.is_empty());
    assert_eq!(owner.state().pending.expect("pending").deadline, p.deadline);
    let deadline = Time::from_millis(p.deadline);
    assert_eq!(owner.next_due(), Some(deadline));
    let mut wrote = Wrote::default();
    let s = owner.due(deadline, &mut runs).expect("the undo is due");
    drive(
        &mut owner,
        deadline,
        s,
        &mut VecDeque::new(),
        &mut runs,
        &mut wrote,
    );
    assert_eq!(wrote.acts, ["undo"]);
    assert_eq!(wrote.out.puts.len(), 1, "the record put, nothing pending");
    assert!(owner.state().pending.is_none());
}

/// #1277 with #1278: row 15 asks whether the time the owner would state
/// has a code, and the owner states its times on the wall clock, its
/// `now` plus the wall offset (`v2::Owner::set_wall_offset`). A unit that
/// boots a day before the epoch and is stepped past it by GPS keeps
/// counting `now` from its boot, so a window is taken once the wall clock
/// is past the epoch, whatever `now` reads; stepped back before it, a
/// window is refused though `now` reads past it.
#[test]
fn row_15_reads_the_time_stated_on_the_wall_clock() {
    let doc = read_json(&dir().join("v2/lifecycle.json"));
    let mut setup = doc["cases"][0]["setup"].clone();
    let epoch: i64 = 1_767_225_600;
    setup["epoch"] = json!(epoch);
    let day = 86_400_000;
    let unavailable = (String::from("unavailable"), Some(String::from("config")));
    let hot = json!({"fraction_ppm": 20000, "confirm_s": 10, "dry_run": false});
    let reach = json!({"frequency_hz": 869_525_000, "confirm_s": 120, "dry_run": false});

    // Booted a day before the epoch, then stepped two days on.
    let mut runs = Runs::of(&setup);
    let (mut owner, _) = owner_under(rfcfg_interface(), &setup, &mut runs);
    let before = (epoch - 86_400) * 1000;
    let w = call_at(&mut owner, &mut runs, before, "set", "duty", &hot);
    assert_eq!(answered(&w), unavailable, "before the step");
    owner.set_wall_offset(2 * day);
    let w = call_at(&mut owner, &mut runs, before + 1000, "set", "duty", &hot);
    assert_eq!(answered(&w).0, "value", "a hot window after the step");
    let p = owner.state().pending.expect("pending");
    assert_eq!(
        p.deadline,
        before + 1000 + 2 * day + 10_000,
        "stated on the stepped clock"
    );
    // A reach set, on an owner stepped so before its first call.
    let mut runs = Runs::of(&setup);
    let (mut owner, _) = owner_under(rfcfg_interface(), &setup, &mut runs);
    owner.set_wall_offset(2 * day);
    let w = call_at(&mut owner, &mut runs, before, "set", "radio", &reach);
    assert_eq!(answered(&w).0, "value", "a reach window after the step");
    assert!(owner.state().pending.is_some_and(|p| p.apply_at.is_some()));

    // Booted a day after the epoch, then stepped two days back.
    let mut runs = Runs::of(&setup);
    let (mut owner, _) = owner_under(rfcfg_interface(), &setup, &mut runs);
    let after = (epoch + 86_400) * 1000;
    owner.set_wall_offset(-2 * day);
    let w = call_at(&mut owner, &mut runs, after, "set", "duty", &hot);
    assert_eq!(
        answered(&w),
        unavailable,
        "a window stepped before the epoch"
    );
    assert!(w.acts.is_empty() && w.out.puts.is_empty());
}
