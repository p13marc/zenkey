//! What a consumer's build makes of a packed `text` field (core 0.124
//! §7.6, #1236): a `String`, written and read whole by the model's
//! `BitWriter::text` and `BitReader::text`, since a text has no `u64` code
//! to push. The contract is the packed vectors' own, `packed.v1`, whose
//! generated types `fixtures/codegen-test` runs every vector through; this
//! reads the statements, which need no runtime to check.

use std::path::Path;

use zenkey_build::Config;

fn generated() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let d = std::env::temp_dir().join(format!("zk2-packed-text-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let g = Config::new()
        .contracts_dir(root.join("zenkey/tests/contracts/packed"))
        .out_file(d.join("zk2.rs"))
        .generate()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(g.interfaces, ["packed.v1"]);
    // The packed types are a file of their own beside the entry file, one
    // per packed document.
    let types = d.join("zk2.d/packed");
    let text = std::fs::read_dir(&types)
        .unwrap()
        .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
        .collect::<String>();
    std::fs::remove_dir_all(d).unwrap();
    text
}

/// The text between `from` and the next `until` after it.
fn part<'a>(text: &'a str, from: &str, until: &str) -> &'a str {
    let at = text
        .find(from)
        .unwrap_or_else(|| panic!("no {from:?} in the generated code"));
    let rest = &text[at..];
    &rest[..rest[from.len()..]
        .find(until)
        .map_or(rest.len(), |n| n + from.len())]
}

fn squeezed(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn a_text_field_is_a_string_written_and_read_whole() {
    let text = generated();
    // The struct: a `String`, and an `Option` of one where optional.
    let name = squeezed(part(&text, "pub struct Name {", "}"));
    assert!(name.contains("pub name: ::std::string::String,"), "{name}");
    assert!(
        text.contains("`text`, up to 8 bytes of UTF-8"),
        "the field's doc"
    );
    let note = squeezed(part(&text, "pub struct Note {", "}"));
    assert!(
        note.contains("pub note: ::std::option::Option<::std::string::String>,"),
        "{note}"
    );
    let one = squeezed(part(&text, "pub struct One {", "}"));
    assert!(one.contains("pub c: ::std::string::String,"), "{one}");
    assert!(
        text.contains("`text`, up to 1 byte of UTF-8"),
        "a bound of 1"
    );

    // The codec: no code is pushed for a text, and none is taken.
    let codec = squeezed(part(
        &text,
        "impl ::zenkey::packed::PackedRecord for super::Name {",
        "impl ::zenkey::packed::PackedRecord for",
    ));
    assert!(
        codec.contains("{ let v = &self.name; w.text(v, 8)?; }"),
        "{codec}"
    );
    assert!(codec.contains("let name = r.text(8)?;"), "{codec}");
    assert!(
        codec.contains("::zenkey::packed::Json::String(v.clone())"),
        "{codec}"
    );
    assert!(
        codec.contains(
            "let v = ::zenkey::packed::required(m, \"name\")?; ::zenkey::packed::json_text(v)?"
        ),
        "{codec}"
    );
    assert!(!codec.contains("w.push("), "{codec}");
    assert!(!codec.contains("r.take("), "{codec}");

    // An optional one: the presence bit, then the text.
    let codec = squeezed(part(
        &text,
        "impl ::zenkey::packed::PackedRecord for super::Note {",
        "impl ::zenkey::packed::PackedRecord for",
    ));
    assert!(
        codec.contains("::std::option::Option::Some(v) => { w.bit(true); w.text(v, 4)?; }"),
        "{codec}"
    );
    assert!(
        codec.contains(
            "let note = if r.bit()? { ::std::option::Option::Some(r.text(4)?) } else { ::std::option::Option::None };"
        ),
        "{codec}"
    );

    // A text between two scalars: each field in the layout's order.
    let codec = squeezed(part(
        &text,
        "impl ::zenkey::packed::PackedRecord for super::Apn {",
        "impl ::zenkey::packed::PackedRecord for",
    ));
    let at = |what: &str| {
        codec
            .find(what)
            .unwrap_or_else(|| panic!("no {what:?} in {codec}"))
    };
    assert!(at("w.push(c, 3);") < at("w.text(v, 20)?;"), "{codec}");
    assert!(at("w.text(v, 20)?;") < at("w.push(c, 1);"), "{codec}");
    assert!(at("let slot =") < at("let apn = r.text(20)?;"), "{codec}");
    assert!(
        at("let apn = r.text(20)?;") < at("let roaming ="),
        "{codec}"
    );
}
