//! `spec/conformance/packed/vectors.json` through the generated code (core
//! §7.6, #979 B2): each type's tag and lengths, each write's bits, pad and
//! bytes or the writer's refusal, each read's JSON reading or the reader's
//! refusal, the first in §7.6's order. The generated encoder and decoder
//! are straight-line code over `zenkey::packed`; the vectors were written
//! by an independent reading of the text, so they check the generated code
//! and the model's interpreted codec alike.
//!
//! Every type of the vectors is generated but `Wide64`: its bounds lie past
//! the canonical domain, so no contract lists it (E028), and no generated
//! code meets it. Seven of them hold a `text` field (core 0.124, #1236),
//! a `String` in the generated type.

use std::path::Path;

use serde_json::{Value, json};
use zenkey::codec::{Codec, Packed};
use zenkey::model::wire::Tag;
use zenkey::packed::PackedRecord;
use zenkey_codegen_test::zk2::packed_v1::types::*;

fn vectors() -> Value {
    let p =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../spec/conformance/packed/vectors.json");
    serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

/// The types no contract lists, which no generated code meets.
const NOT_GENERATED: &[&str] = &["Wide64"];

/// Runs `f` with the generated type named `ty`.
macro_rules! by_type {
    ($ty:expr, $f:ident, $($arg:expr),*) => {
        match $ty {
            "Sensor" => $f::<Sensor>($($arg),*),
            "Status" => $f::<Status>($($arg),*),
            "Reserved" => $f::<Reserved>($($arg),*),
            "Counters" => $f::<Counters>($($arg),*),
            "Ties" => $f::<Ties>($($arg),*),
            "Clock" => $f::<Clock>($($arg),*),
            "Mode" => $f::<Mode>($($arg),*),
            "Link" => $f::<Link>($($arg),*),
            "LinkV2" => $f::<LinkV2>($($arg),*),
            "Grow" => $f::<Grow>($($arg),*),
            "Chain" => $f::<Chain>($($arg),*),
            "SensorRenamed" => $f::<SensorRenamed>($($arg),*),
            "SensorWide" => $f::<SensorWide>($($arg),*),
            "SensorCollide" => $f::<SensorCollide>($($arg),*),
            "Name" => $f::<Name>($($arg),*),
            "Apn" => $f::<Apn>($($arg),*),
            "Note" => $f::<Note>($($arg),*),
            "One" => $f::<One>($($arg),*),
            "Seven" => $f::<Seven>($($arg),*),
            "Full" => $f::<Full>($($arg),*),
            "NameRenamed" => $f::<NameRenamed>($($arg),*),
            other => panic!("no generated type {other}"),
        }
    };
}

fn layout<T: PackedRecord>(case: &Value) {
    let e = &case["expect"];
    assert_eq!(
        u64::from(T::TAG),
        e["tag"].as_u64().unwrap(),
        "tag of {}",
        T::NAME
    );
    assert_eq!(
        T::MIN_BITS,
        e["min_bits"].as_u64().unwrap(),
        "min of {}",
        T::NAME
    );
    assert_eq!(
        T::MAX_BITS,
        e["max_bits"].as_u64().unwrap(),
        "max of {}",
        T::NAME
    );
}

fn write<T: PackedRecord>(case: &Value) {
    let note = &case["note"];
    let epoch = case.get("epoch").and_then(Value::as_i64);
    let got = match T::from_json(&case["value"]).and_then(|v| v.encode(epoch)) {
        Ok(r) => {
            let want = case.get("reads_as").unwrap_or(&case["value"]);
            let back = T::decode(T::TAG, &r.bytes, epoch).unwrap_or_else(|e| panic!("{note}: {e}"));
            assert_eq!(&back.to_json(), want, "{note}: reads back");
            json!({"hex": hex(&r.bytes), "bits": r.bit_string(), "pad": r.pad()})
        }
        Err(e) => json!({"refused": e.token()}),
    };
    assert_eq!(case["expect"], got, "write: {note}");
}

fn read<T: PackedRecord>(case: &Value) -> Option<&'static str> {
    let note = &case["note"];
    let epoch = case.get("epoch").and_then(Value::as_i64);
    let tag = u8::try_from(case["tag"].as_u64().unwrap()).unwrap();
    let bytes = unhex(case["hex"].as_str().unwrap());
    let (got, refused) = match T::decode(tag, &bytes, epoch) {
        Ok(v) => (json!({"value": v.to_json()}), None),
        Err(e) => (json!({"refused": e.token()}), Some(e.token())),
    };
    assert_eq!(case["expect"], got, "read: {note}");
    refused
}

#[test]
fn every_vector_through_the_generated_code() {
    let doc = vectors();
    let generated = |case: &Value| !NOT_GENERATED.contains(&case["type"].as_str().unwrap());
    let mut counts = [0usize; 3];
    for case in doc["layouts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| generated(c))
    {
        by_type!(case["type"].as_str().unwrap(), layout, case);
        counts[0] += 1;
    }
    for case in doc["writes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| generated(c))
    {
        by_type!(case["type"].as_str().unwrap(), write, case);
        counts[1] += 1;
    }
    let mut refused = std::collections::BTreeSet::new();
    for case in doc["reads"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| generated(c))
    {
        refused.extend(by_type!(case["type"].as_str().unwrap(), read, case));
        counts[2] += 1;
    }
    for token in ["tag", "length", "code", "extension", "pad"] {
        assert!(refused.contains(token), "no read refuses with {token}");
    }
    assert!(counts.iter().all(|n| *n > 0), "{counts:?}");
}

/// The types the fixture contract lists are the vectors' schema's, Wide64
/// alone left out.
#[test]
fn the_fixtures_types_are_the_vectors() {
    let doc = vectors();
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../zenkey/tests/contracts/packed/vectors.json");
    let fixture: Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
    let mut want = doc["schema"]["types"].as_object().unwrap().clone();
    for t in NOT_GENERATED {
        assert!(want.remove(*t).is_some(), "{t}");
    }
    assert_eq!(fixture["types"], Value::Object(want));
}

/// The typed codec over a generated type: its record, read back by the tag
/// its envelope carries and refused under another; a fixed-point value is
/// exact, a reserved code typed, an escape typed.
#[test]
fn the_codec_carries_a_generated_type() {
    use zenkey::packed::{Coded, Decimal, Open};
    let s = Sensor {
        temperature: "21.5".parse().unwrap(),
        humidity: Decimal::from_f64(43.5).unwrap(),
        pressure: "1013.2".parse().unwrap(),
        battery: "3.70".parse().unwrap(),
    };
    let bytes = Packed::<Sensor>::encode(&s, None).unwrap();
    assert_eq!(hex(&bytes), "4ceafbdcaa");
    let tag = Packed::<Sensor>::tag().unwrap();
    assert_eq!(
        Packed::<Sensor>::decode_record(&bytes, None, Some(tag)).unwrap(),
        s
    );
    let other = Tag::new((tag.get() + 1) % 16).unwrap();
    let e = Packed::<Sensor>::decode_record(&bytes, None, Some(other)).unwrap_err();
    assert!(e.contains("tag"), "{e}");
    assert!(Packed::<Sensor>::decode_record(&bytes, None, None).is_err());
    // SensorCollide shares Sensor's tag: its length refuses the record.
    let e = Packed::<SensorCollide>::decode_record(&bytes, None, Some(tag)).unwrap_err();
    assert!(e.contains("length"), "{e}");

    let r = Reserved {
        level: Coded::NotAvailable,
        temperature: Coded::Value("0".parse().unwrap()),
        phase: reserved::Phase::C,
    };
    let rec = r.encode(None).unwrap();
    assert_eq!(
        Reserved::decode(Reserved::TAG, &rec.bytes, None).unwrap(),
        r
    );
    let m = Mode {
        mode: Open::Escape,
        wide: Open::Known(mode::Wide::Y),
    };
    let rec = m.encode(None).unwrap();
    assert_eq!(Mode::decode(Mode::TAG, &rec.bytes, None).unwrap(), m);
}

/// A `text` field is a `String` (core 0.124, #1236): the generated type
/// carries it past 64 bits and on no byte boundary, an optional one is an
/// `Option<String>` whose `Some("")` is another value than `None`, and a
/// text over its bound is `encode`'s to refuse, never shortened.
#[test]
fn a_text_field_is_a_string() {
    use zenkey::packed::WriteRefusal;
    let n = Name::new("abc".to_owned());
    let rec = n.encode(None).unwrap();
    assert_eq!(hex(&rec.bytes), "361626300000000000");
    assert_eq!((Name::MIN_BITS, Name::MAX_BITS), (68, 68));
    assert_eq!(Name::decode(Name::TAG, &rec.bytes, None).unwrap(), n);
    assert_eq!(
        Name::new("abcdefghi".to_owned()).encode(None),
        Err(WriteRefusal::Range)
    );
    // A text between two fields, starting at bit 3.
    let a = Apn::new(3, "internet".to_owned(), true);
    let rec = a.encode(None).unwrap();
    assert_eq!((rec.bits, rec.pad()), (169, 7));
    assert_eq!(Apn::decode(Apn::TAG, &rec.bytes, None).unwrap(), a);
    // Absent and empty are two values, of two lengths.
    let absent = Note::new(1);
    assert_eq!(absent.note, None);
    let empty = Note {
        note: Some(String::new()),
        ..Note::new(1)
    };
    let (short, long) = (absent.encode(None).unwrap(), empty.encode(None).unwrap());
    assert_eq!((short.bits, long.bits), (10, 45));
    assert_eq!(Note::decode(Note::TAG, &short.bytes, None).unwrap(), absent);
    assert_eq!(Note::decode(Note::TAG, &long.bytes, None).unwrap(), empty);
}

/// Where an owner starts a value from (#1182). A type with a required
/// field has `new`, which takes each in the declared order and leaves the
/// optional ones absent: the ones declared optional, and the ones behind
/// an extension marker. A type whose fields are all optional has
/// `Default`. Neither writes a value the owner did not give.
#[test]
fn a_generated_type_starts_from_its_required_fields() {
    use zenkey_codegen_test::zk2::linkframes_v1::types as frames;
    // One required field between an optional one and a marker.
    assert_eq!(
        Link::new(true),
        Link {
            rssi: None,
            up: true
        }
    );
    let rec = Link::new(true).encode(None).unwrap();
    assert_eq!(
        Link::decode(Link::TAG, &rec.bytes, None).unwrap(),
        Link::new(true)
    );
    // The fields behind markers are absent.
    let chain = Chain::new(9);
    assert_eq!(
        chain,
        Chain {
            id: 9,
            a: None,
            b: None
        }
    );
    // It is a value the layout writes, at its shortest.
    let rec = chain.encode(None).unwrap();
    assert_eq!(Chain::decode(Chain::TAG, &rec.bytes, None).unwrap(), chain);
    // Each required field, in the order the type declares them.
    let r = Reserved::new(
        zenkey::packed::Coded::NotAvailable,
        zenkey::packed::Coded::Value("0".parse().unwrap()),
        reserved::Phase::C,
    );
    assert_eq!(
        r,
        Reserved {
            level: zenkey::packed::Coded::NotAvailable,
            temperature: zenkey::packed::Coded::Value("0".parse().unwrap()),
            phase: reserved::Phase::C,
        },
        "a swapped pair would not compare equal"
    );
    // Every field optional: `Default`, and a field set by name after it.
    let mut link = frames::Link::default();
    assert_eq!(
        link,
        frames::Link {
            dropped: None,
            queue_depth: None,
            duty_available: None,
            duty_wait_ms: None
        }
    );
    link.dropped = Some(3);
    let rec = link.encode(None).unwrap();
    assert_eq!(
        frames::Link::decode(frames::Link::TAG, &rec.bytes, None).unwrap(),
        link
    );
}

/// #1281: `fit` through a generated type. A value it writes is left as it
/// is, whatever the type, and a reading out of its range is replaced and
/// named, so its record is written.
#[test]
fn a_generated_value_is_fitted_to_its_layout() {
    use zenkey::packed::{Coded, Fitted};
    fn unchanged<T: PackedRecord + Clone + PartialEq + std::fmt::Debug>(w: &Value) {
        let epoch = w["epoch"].as_i64();
        let Ok(v) = T::from_json(&w["value"]) else {
            return;
        };
        assert_eq!(T::layout().tag(), T::TAG, "{}", T::NAME);
        if v.encode(epoch).is_ok() {
            let f = v.clone().fit(epoch);
            assert_eq!((f.value, f.replaced), (v, Vec::new()), "{w}");
        }
    }
    let v = vectors();
    let mut seen = 0;
    for w in v["writes"].as_array().unwrap() {
        let ty = w["type"].as_str().unwrap();
        if NOT_GENERATED.contains(&ty) {
            continue;
        }
        by_type!(ty, unchanged, w);
        seen += 1;
    }
    assert!(seen > 50, "{seen} writes");

    let strict = Reserved {
        level: Coded::Value(86),
        temperature: Coded::Value("-41".parse().unwrap()),
        ..Reserved::from_json(&json!({"level": 0, "temperature": "0", "phase": "c"})).unwrap()
    };
    assert!(strict.encode(None).is_err());
    let Fitted { value, replaced } = strict.fit(None);
    assert_eq!(value.level, Coded::OutOfRange, "reserved");
    assert_eq!(
        value.temperature,
        Coded::Value("-40".parse().unwrap()),
        "it reserves no out_of_range: the bound"
    );
    let told: Vec<_> = replaced
        .iter()
        .map(|r| (r.field.as_str(), r.given.clone(), r.put.clone().unwrap()))
        .collect();
    assert_eq!(
        told,
        [
            ("level", json!(86), json!("out_of_range")),
            ("temperature", json!("-41"), json!("-40")),
        ]
    );
    value.encode(None).unwrap();
}
