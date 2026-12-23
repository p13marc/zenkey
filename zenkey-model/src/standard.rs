//! The profiles' standard schemas (core §9.4 "Standard schemas", §10
//! point 1): every revision a profile publishes, by its artifact id, so a
//! contract names one in `[schemas.standard]` and keeps no copy of it.
//!
//! The bytes are `spec/profiles/.schemas/<name>/<hex>.json`, copied into
//! this crate, which is published without `spec/`; a test holds the two
//! equal. A new revision is a file there, its copy here, and a row in
//! [`SCHEMAS`].

use crate::schema::SchemaKind;

/// One published revision of one profile's standard schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StandardSchema {
    /// The schema's name, its file's stem: `config.v2`.
    pub name: &'static str,
    /// The kind of its file: JSON Schema or packed.
    pub kind: SchemaKind,
    /// The revision's artifact id (core §9.4), `sha256:<hex>`.
    pub id: &'static str,
    /// The file.
    pub text: &'static str,
}

macro_rules! schema {
    ($name:literal, $kind:ident, $hex:literal) => {
        StandardSchema {
            name: $name,
            kind: SchemaKind::$kind,
            id: concat!("sha256:", $hex),
            text: include_str!(concat!("../schemas/", $name, "/", $hex, ".json")),
        }
    };
}

/// Every revision, by name, each name's oldest first.
pub const SCHEMAS: &[StandardSchema] = &[
    schema!(
        "config.v2",
        JsonSchema,
        "0dadb0afae6b405abf958f23a2ff8d61063580028afb6980fdfc208d53a730f1"
    ),
    schema!(
        "config.v2",
        JsonSchema,
        "6819fbf04ab3a42f44164e8496d72ffa62469fd11e47b47574ab66ba20513dd0"
    ),
    schema!(
        "desired.v1",
        JsonSchema,
        "8c5ffce35fadeb6196233a46e163ee3b15cbd2bd8339a05de2cf8fe22b52e9ef"
    ),
    schema!(
        "desired.v1",
        JsonSchema,
        "43c952598f454ec903dba63bad36419f5dcff3312db727bd4e58a88dc1ca55ae"
    ),
    schema!(
        "desired.v2",
        Packed,
        "1ac893a1cb14a102cc1b01ea526a317b19390a8ed6c40707f08754f4429532dd"
    ),
    schema!(
        "telemetry.v1",
        JsonSchema,
        "3d6276dd302873ca5938013a44d460267971123fd25500f189e30be718f9dc1e"
    ),
    schema!(
        "telemetry.v1",
        JsonSchema,
        "715ce537b2150beb3863f0e5cd356281357f7ec56d93625ee64e14f0045629e9"
    ),
];

/// The revisions of the schema `name`, oldest first; none when no profile
/// this crate knows publishes one of that name.
pub fn revisions(name: &str) -> impl DoubleEndedIterator<Item = &'static StandardSchema> {
    SCHEMAS.iter().filter(move |s| s.name == name)
}

/// The revision of the schema `name` whose artifact id is `id`.
#[must_use]
pub fn find(name: &str, id: &str) -> Option<&'static StandardSchema> {
    revisions(name).find(|s| s.id == id)
}

/// The last revision of the schema `name`.
#[must_use]
pub fn latest(name: &str) -> Option<&'static StandardSchema> {
    revisions(name).next_back()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use super::*;
    use crate::authoring::SchemasSection;
    use crate::diag::Report;
    use crate::schema::SchemaSet;

    /// This crate's copies are the spec's files, byte for byte, and it holds
    /// each one; the newest is the file beside the profile's text.
    #[test]
    fn the_embedded_schemas_are_the_specs() {
        let profiles = Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/profiles");
        let mut published = BTreeSet::new();
        for dir in std::fs::read_dir(profiles.join(".schemas")).expect("the spec's schemas") {
            let dir = dir.expect("an entry").path();
            let name = dir.file_name().unwrap().to_str().unwrap().to_owned();
            for f in std::fs::read_dir(&dir).expect("a schema's revisions") {
                let f = f.expect("an entry").path();
                let hex = f.file_stem().unwrap().to_str().unwrap();
                let id = format!("sha256:{hex}");
                let held = find(&name, &id).unwrap_or_else(|| panic!("{name} {id} is not held"));
                assert_eq!(
                    held.text,
                    std::fs::read_to_string(&f).unwrap(),
                    "{name} {id}"
                );
                published.insert((name.clone(), id));
            }
            let profile = name.split('.').next().unwrap();
            let now = profiles.join(profile).join(format!("{name}.json"));
            assert_eq!(
                latest(&name).unwrap().text,
                std::fs::read_to_string(&now).unwrap(),
                "{}: the last revision",
                now.display()
            );
        }
        let held: BTreeSet<_> = SCHEMAS
            .iter()
            .map(|s| (s.name.to_owned(), s.id.to_owned()))
            .collect();
        assert_eq!(held, published);
    }

    /// The ids are the ones each profile's reader knows its types by, in
    /// the order the profile published them.
    #[test]
    fn the_embedded_schemas_are_the_ones_the_profiles_read() {
        let ids = |name| revisions(name).map(|s| s.id).collect::<Vec<_>>();
        assert_eq!(ids("config.v2"), crate::config::v2::STANDARD_SCHEMAS);
        assert_eq!(ids(crate::desired::SCHEMA_STEM), crate::desired::PUBLISHED);
        assert_eq!(
            ids(crate::desired::v2::SCHEMA_STEM),
            crate::desired::v2::PUBLISHED
        );
        assert_eq!(
            ids(crate::telemetry::SCHEMA_STEM),
            crate::telemetry::PUBLISHED
        );
    }

    /// Each revision loads with no finding, as the artifact its id says.
    #[test]
    fn every_revision_loads_as_the_artifact_it_is_named_by() {
        for s in SCHEMAS {
            let sec = SchemasSection {
                standard: [(s.name.to_owned(), s.id.to_owned())].into(),
                ..SchemasSection::default()
            };
            let mut report = Report::default();
            let set = SchemaSet::load(Path::new("/nowhere"), &sec, &mut report);
            assert!(report.codes().is_empty(), "{} {}: {report}", s.name, s.id);
            let art = &set.artifacts()[s.id];
            assert_eq!((art.kind, art.name.as_str()), (s.kind, s.name));
            assert_eq!(art.id(), s.id);
        }
    }
}
