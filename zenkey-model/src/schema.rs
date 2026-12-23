//! Schema artifacts and type resolution (r3 §3.9, r3.3 D5–D7).
//!
//! - **Protobuf:** every listed `.proto` file is compiled on its own with
//!   `protox` into a `FileDescriptorSet` that includes its imports, without
//!   source info. That set is the file's artifact. A message type resolves
//!   to the listed file that defines it. The well-known types
//!   (`google.protobuf.*`) are always available; one that no listed file
//!   defines is compiled on demand and becomes an artifact of its own.
//! - **JSON Schema:** every listed file is one artifact, hashed over its
//!   JCS form. `json:<Name>` names a `$defs` entry that is unique across
//!   the listed files; `json:<stem>#<Name>` names one in the file whose stem
//!   is `<stem>`. A cross-file `$ref` may point only at listed files, and
//!   in a bundle it resolves by the file stem of its path, so stems are
//!   unique per contract, and so are ids: two listed files with one JCS
//!   form would be one artifact under one name (spec §9.4, 0.6).
//! - **Packed** (core §7.6, §9.4, 0.75): every listed file is one
//!   artifact, read and hashed as a JSON Schema file is. `packed:<Name>`
//!   names a `types` entry unique across the listed packed files, and
//!   `packed:<stem>#<Name>` one in the file of that stem. Its declarations
//!   are linted by [`crate::packed`] (E038 to E045).
//! - **Standard schemas** (core §9.4, 0.134): `[schemas.standard]` names a
//!   profile's by its name and a revision's artifact id, and
//!   [`crate::standard`] holds the file. It is the artifact a listed copy
//!   would be, so the canonical form is the same.
//! - **Raw:** a media type (`image/jpeg`) or family (`video/*`), with no
//!   artifact.
//!
//! An artifact's id is `sha256:<hex>` of its bytes (protobuf) or of its JCS
//! form (JSON Schema). A type's identity is (kind, name, artifact id).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};

use base64::Engine as _;
use prost_reflect::DescriptorPool;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::authoring::{RawType, SchemasSection, TypeRef};
use crate::diag::{Diagnostic, Report};

/// A schema artifact's kind, by MCAP's spellings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SchemaKind {
    Protobuf,
    JsonSchema,
    /// A packed file (core §7.6): strict JSON, carried as
    /// [`ArtifactData::Json`].
    Packed,
}

impl SchemaKind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Protobuf => "protobuf",
            Self::JsonSchema => "jsonschema",
            Self::Packed => "packed",
        }
    }
}

/// One schema artifact, as a bundle carries it.
#[derive(Debug, Clone, PartialEq)]
pub struct Artifact {
    pub kind: SchemaKind,
    /// The protobuf file name (include-relative, as imports spell it) or
    /// the JSON Schema file stem.
    pub name: String,
    pub data: ArtifactData,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ArtifactData {
    /// An encoded `FileDescriptorSet`.
    Protobuf(Vec<u8>),
    /// A JSON Schema document, or a packed one.
    Json(Value),
}

impl Artifact {
    /// `sha256:<hex>` over the artifact's bytes, or its JCS form.
    #[must_use]
    pub fn id(&self) -> String {
        match &self.data {
            ArtifactData::Protobuf(b) => sha256_id(b),
            ArtifactData::Json(v) => sha256_id(&jcs(v)),
        }
    }

    /// The `data` member of the artifact's bundle entry: base64 of a
    /// descriptor set, or the JSON Schema document itself.
    #[must_use]
    pub fn data_value(&self) -> Value {
        match &self.data {
            ArtifactData::Protobuf(b) => {
                Value::String(base64::engine::general_purpose::STANDARD.encode(b))
            }
            ArtifactData::Json(v) => v.clone(),
        }
    }
}

/// A resolved type identity.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TypeId {
    Protobuf {
        name: String,
        schema: String,
    },
    JsonSchema {
        name: String,
        schema: String,
    },
    /// A packed type (core §7.6): a `types` entry of a packed artifact.
    Packed {
        name: String,
        schema: String,
    },
    Raw {
        media_type: String,
        media_param: Option<String>,
    },
}

impl TypeId {
    #[must_use]
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::Protobuf { .. } => "protobuf",
            Self::JsonSchema { .. } => "jsonschema",
            Self::Packed { .. } => "packed",
            Self::Raw { .. } => "raw",
        }
    }
    #[must_use]
    pub fn is_json(&self) -> bool {
        matches!(self, Self::JsonSchema { .. })
    }
    #[must_use]
    pub fn is_packed(&self) -> bool {
        matches!(self, Self::Packed { .. })
    }
}

struct ProtoFile {
    /// The include-relative name (`nav/v2/nav.proto`).
    name: String,
    pool: DescriptorPool,
    artifact: String,
}

struct JsonFile {
    stem: String,
    doc: Value,
    artifact: String,
}

struct PackedFile {
    stem: String,
    doc: crate::packed::PackedDoc,
    artifact: String,
}

/// A type whose layout tag is 0, in a packed file with no E028: E051's
/// candidate (core §9.2, cascade 7), until the contract's resources say
/// whether a profile derives it (§7.6, [`SchemaSet::report_tag_zero`]).
struct TagZero {
    stem: String,
    name: String,
    at: String,
}

/// The compiled schemas of one contract.
pub struct SchemaSet {
    artifacts: BTreeMap<String, Artifact>,
    proto: Vec<ProtoFile>,
    json: Vec<JsonFile>,
    packed: Vec<PackedFile>,
    /// E051's candidates, in the order the files list them.
    tag_zero: Vec<TagZero>,
    /// Set when a listed file failed to load, so unresolved references of
    /// that kind are not reported twice.
    proto_failed: bool,
    json_failed: bool,
    packed_failed: bool,
}

/// The well-known types, by the file that defines them.
const WELL_KNOWN: &[(&str, &[&str])] = &[
    ("google/protobuf/any.proto", &["Any"]),
    ("google/protobuf/duration.proto", &["Duration"]),
    ("google/protobuf/empty.proto", &["Empty"]),
    ("google/protobuf/field_mask.proto", &["FieldMask"]),
    (
        "google/protobuf/struct.proto",
        &["Struct", "Value", "ListValue"],
    ),
    ("google/protobuf/timestamp.proto", &["Timestamp"]),
    (
        "google/protobuf/wrappers.proto",
        &[
            "DoubleValue",
            "FloatValue",
            "Int64Value",
            "UInt64Value",
            "Int32Value",
            "UInt32Value",
            "BoolValue",
            "StringValue",
            "BytesValue",
        ],
    ),
];

impl SchemaSet {
    /// Loads and compiles every listed schema file, relative to `dir`.
    /// E051 waits for the contract's resources:
    /// [`SchemaSet::report_tag_zero`].
    pub fn load(dir: &Path, sec: &SchemasSection, report: &mut Report) -> Self {
        let mut set = Self {
            artifacts: BTreeMap::new(),
            proto: Vec::new(),
            json: Vec::new(),
            packed: Vec::new(),
            tag_zero: Vec::new(),
            proto_failed: false,
            json_failed: false,
            packed_failed: false,
        };
        set.load_proto(dir, sec, report);
        // Before the files, so that E024 refuses the copy listed beside one.
        set.load_standard(sec, report);
        set.load_json(dir, sec, report);
        set.load_packed(dir, sec, report);
        set
    }

    /// Standard schemas (core §9.4): each revision named, from
    /// [`crate::standard`]. One it does not hold is E029, and the kind that
    /// lacks it is that of the name's other revisions, or either.
    fn load_standard(&mut self, sec: &SchemasSection, report: &mut Report) {
        for (name, id) in &sec.standard {
            let at = format!("schemas.standard {name:?}");
            if let Some(s) = crate::standard::find(name, id) {
                let doc = crate::strict::parse_json(s.text).expect("a test loads every revision");
                match s.kind {
                    SchemaKind::Packed => {
                        self.add_packed(at, name.clone(), doc, report);
                    }
                    _ => {
                        self.add_json(at, name.clone(), doc, report);
                    }
                }
                continue;
            }
            let (message, kind) = match crate::standard::latest(name) {
                Some(last) => {
                    let ids: Vec<&str> = crate::standard::revisions(name).map(|s| s.id).collect();
                    (
                        format!(
                            "{id:?} is no revision of it that this version knows, which are, \
                             oldest first: {}",
                            ids.join(", ")
                        ),
                        Some(last.kind),
                    )
                }
                None => {
                    let mut names: Vec<&str> =
                        crate::standard::SCHEMAS.iter().map(|s| s.name).collect();
                    names.dedup();
                    (
                        format!(
                            "no profile that this version knows publishes a standard schema of \
                             that name; they are {}",
                            names.join(", ")
                        ),
                        None,
                    )
                }
            };
            report.push(Diagnostic::error("E029", at, message));
            self.json_failed |= kind != Some(SchemaKind::Packed);
            self.packed_failed |= kind != Some(SchemaKind::JsonSchema);
        }
    }

    /// Packed files (core §7.6, §9.4): read as JSON Schema files are.
    fn load_packed(&mut self, dir: &Path, sec: &SchemasSection, report: &mut Report) {
        for f in &sec.packed {
            let at = format!("schemas.packed {f:?}");
            let doc = match std::fs::read_to_string(dir.join(f)) {
                Ok(text) => match crate::strict::parse_json(&text) {
                    Ok(v) => v,
                    Err(e) => {
                        report.push(Diagnostic::error(
                            "E029",
                            at,
                            format!("is not valid JSON: {e}"),
                        ));
                        self.packed_failed = true;
                        continue;
                    }
                },
                Err(e) => {
                    report.push(Diagnostic::error(
                        "E029",
                        at,
                        format!("cannot be read: {e}"),
                    ));
                    self.packed_failed = true;
                    continue;
                }
            };
            let stem = file_stem(f);
            if let Some(id) = self.add_packed(at.clone(), stem.clone(), doc, report) {
                warn_of_a_drifted_copy(SchemaKind::Packed, &stem, &id, at, report);
            }
        }
    }

    /// One packed document, linted by [`crate::packed::PackedDoc::read`]. A
    /// stem is unique among the packed files, and an id among the JSON
    /// Schema and packed files, both E024. Its id, when it is taken.
    fn add_packed(
        &mut self,
        at: String,
        stem: String,
        doc: Value,
        report: &mut Report,
    ) -> Option<String> {
        let unsafe_number = unsafe_integer(&doc);
        if let Some(n) = &unsafe_number {
            report.push(Diagnostic::error(
                "E028",
                at.clone(),
                format!("{n} is outside ±(2^53−1), so the artifact has no portable id"),
            ));
        }
        if self.packed.iter().any(|p| p.stem == stem) {
            report.push(Diagnostic::error(
                "E024",
                at,
                format!(
                    "a second listed packed file has the stem {stem:?}; stems are unique per \
                     contract"
                ),
            ));
            return None;
        }
        let art = Artifact {
            kind: SchemaKind::Packed,
            name: stem.clone(),
            data: ArtifactData::Json(doc.clone()),
        };
        let id = art.id();
        let taken = self
            .json
            .iter()
            .map(|j| (&j.artifact, &j.stem))
            .chain(self.packed.iter().map(|p| (&p.artifact, &p.stem)))
            .find(|(a, _)| **a == id);
        if let Some((_, first)) = taken {
            report.push(Diagnostic::error(
                "E024",
                at,
                format!("the same document as {first:?} (one id); list it once"),
            ));
            return None;
        }
        let read = crate::packed::PackedDoc::read(&doc);
        for x in &read.findings {
            let place = if x.at.is_empty() {
                at.clone()
            } else {
                format!("{at} {}", x.at)
            };
            report.push(Diagnostic::error(x.code, place, x.message.clone()));
        }
        // E051 (core §9.2, cascade 7; #1152): a type whose layout tag is
        // 0, the tag a record of any other kind carries (§7.5), read in
        // every type with a layout, named by a resource or not. A file
        // with E028 has no form every implementation hashes alike. A
        // type a profile derives is set aside (§7.6), which the
        // resources tell: `report_tag_zero`.
        if unsafe_number.is_none() {
            for (name, layout) in &read.types {
                if layout.as_ref().is_some_and(|l| l.tag() == 0) {
                    self.tag_zero.push(TagZero {
                        stem: stem.clone(),
                        name: name.clone(),
                        at: format!("{at} types.{name}"),
                    });
                }
            }
        }
        self.artifacts.insert(id.clone(), art);
        self.packed.push(PackedFile {
            stem,
            doc: read,
            artifact: id.clone(),
        });
        Some(id)
    }

    /// The layout of a packed type this set resolved, when its declaration
    /// has no finding.
    #[must_use]
    pub fn packed_layout(&self, t: &TypeId) -> Option<&crate::packed::Layout> {
        let TypeId::Packed { name, schema } = t else {
            return None;
        };
        self.packed
            .iter()
            .find(|p| &p.artifact == schema)?
            .doc
            .types
            .get(name)?
            .as_ref()
    }

    fn load_proto(&mut self, dir: &Path, sec: &SchemasSection, report: &mut Report) {
        if sec.protobuf.is_empty() {
            return;
        }
        let includes: Vec<PathBuf> = match &sec.proto_include {
            Some(v) => v.iter().map(|p| dir.join(p)).collect(),
            None if dir.join("proto").is_dir() => vec![dir.join("proto")],
            None => vec![dir.to_path_buf()],
        };
        for f in &sec.protobuf {
            let at = format!("schemas.protobuf {f:?}");
            let compiled = protox::Compiler::new(&includes).and_then(|mut c| {
                c.include_imports(true).include_source_info(false);
                c.open_file(dir.join(f))?;
                Ok(c)
            });
            let c = match compiled {
                Ok(c) => c,
                Err(e) => {
                    report.push(Diagnostic::error(
                        "E029",
                        at,
                        format!("does not compile: {e}"),
                    ));
                    self.proto_failed = true;
                    continue;
                }
            };
            let Some(name) = c
                .files()
                .find(|m| !m.is_import())
                .map(|m| m.name().to_owned())
            else {
                report.push(Diagnostic::error("E029", at, "compiled to no file"));
                self.proto_failed = true;
                continue;
            };
            let art = Artifact {
                kind: SchemaKind::Protobuf,
                name: name.clone(),
                data: ArtifactData::Protobuf(c.encode_file_descriptor_set()),
            };
            let id = art.id();
            self.artifacts.insert(id.clone(), art);
            self.proto.push(ProtoFile {
                name,
                pool: c.descriptor_pool(),
                artifact: id,
            });
        }
    }

    fn load_json(&mut self, dir: &Path, sec: &SchemasSection, report: &mut Report) {
        let mut paths = Vec::new();
        for f in &sec.jsonschema {
            let at = format!("schemas.jsonschema {f:?}");
            let path = dir.join(f);
            let doc = match std::fs::read_to_string(&path) {
                Ok(text) => match crate::strict::parse_json(&text) {
                    Ok(v) => v,
                    Err(e) => {
                        report.push(Diagnostic::error(
                            "E029",
                            at,
                            format!("is not valid JSON: {e}"),
                        ));
                        self.json_failed = true;
                        continue;
                    }
                },
                Err(e) => {
                    report.push(Diagnostic::error(
                        "E029",
                        at,
                        format!("cannot be read: {e}"),
                    ));
                    self.json_failed = true;
                    continue;
                }
            };
            let stem = file_stem(f);
            if let Some(id) = self.add_json(at.clone(), stem.clone(), doc, report) {
                warn_of_a_drifted_copy(SchemaKind::JsonSchema, &stem, &id, at, report);
                paths.push((f.clone(), normalize(&path), self.json.len() - 1));
            }
        }
        self.check_refs(&paths, report);
    }

    /// One JSON Schema document, its keywords linted (E037). A stem and an
    /// id are unique among them (E024). Its id, when it is taken.
    fn add_json(
        &mut self,
        at: String,
        stem: String,
        doc: Value,
        report: &mut Report,
    ) -> Option<String> {
        if let Some(n) = unsafe_integer(&doc) {
            report.push(Diagnostic::error(
                "E028",
                at.clone(),
                format!("{n} is outside ±(2^53−1), so the artifact has no portable id"),
            ));
        }
        let mut refused = std::collections::BTreeSet::new();
        refused_keywords(&doc, &mut refused);
        for k in refused {
            report.push(Diagnostic::error(
                "E037",
                at.clone(),
                format!("keyword {k:?} is outside the zk2 JSON Schema subset"),
            ));
        }
        if self.json.iter().any(|j| j.stem == stem) {
            report.push(Diagnostic::error(
                "E024",
                at,
                format!(
                    "a second listed file has the stem {stem:?}; stems are unique per contract"
                ),
            ));
            return None;
        }
        let art = Artifact {
            kind: SchemaKind::JsonSchema,
            name: stem.clone(),
            data: ArtifactData::Json(doc.clone()),
        };
        let id = art.id();
        // One id, one name (spec §9.4, 0.6): a later file with an earlier
        // one's JCS bytes would share its id, and the canonical form
        // could list it under one name only, so a bundle `$ref` naming
        // the other stem would resolve to nothing.
        if let Some(first) = self.json.iter().find(|j| j.artifact == id) {
            report.push(Diagnostic::error(
                "E024",
                at,
                format!(
                    "the same document as {:?} (one id); list it once",
                    first.stem
                ),
            ));
            return None;
        }
        self.artifacts.insert(id.clone(), art);
        self.json.push(JsonFile {
            stem,
            doc,
            artifact: id.clone(),
        });
        Some(id)
    }

    /// Cross-file `$ref`s: listed files only, existing definitions only. A
    /// standard schema named has no path, so none reaches it (core §9.4).
    /// Each listed file, its path and its place in `json`.
    fn check_refs(&self, paths: &[(String, PathBuf, usize)], report: &mut Report) {
        for (f, path, own) in paths {
            let mut refs = Vec::new();
            collect_refs(&self.json[*own].doc, &mut refs);
            for r in refs {
                let at = format!("schemas.jsonschema {f:?}");
                let (file_part, pointer) = r.split_once('#').unwrap_or((r.as_str(), ""));
                let target = if file_part.is_empty() {
                    Some(*own)
                } else if file_part.contains(':') {
                    None
                } else {
                    let p = normalize(&path.parent().unwrap_or(Path::new("")).join(file_part));
                    paths.iter().find(|(_, q, _)| *q == p).map(|(.., i)| *i)
                };
                let Some(t) = target else {
                    report.push(Diagnostic::error(
                        "E032",
                        at,
                        format!("$ref {r:?} points outside the listed files"),
                    ));
                    continue;
                };
                if !pointer.is_empty() && self.json[t].doc.pointer(pointer).is_none() {
                    report.push(Diagnostic::error(
                        "E032",
                        at,
                        format!("$ref {r:?} points at a missing definition"),
                    ));
                }
            }
        }
    }

    /// Resolves a type reference, reporting E023/E024 at `at`.
    pub fn resolve(&mut self, r: &TypeRef, at: &str, report: &mut Report) -> Option<TypeId> {
        match r {
            TypeRef::Raw(raw) => resolve_raw(raw, at, report),
            TypeRef::Named(s) => {
                if let Some(rest) = s.strip_prefix("json:") {
                    self.resolve_json(s, rest, at, report)
                } else if let Some(rest) = s.strip_prefix("packed:") {
                    self.resolve_packed(s, rest, at, report)
                } else {
                    self.resolve_proto(s, at, report)
                }
            }
        }
    }

    fn resolve_json(
        &self,
        full: &str,
        rest: &str,
        at: &str,
        report: &mut Report,
    ) -> Option<TypeId> {
        let (stem, name) = match rest.split_once('#') {
            Some((stem, name)) => (Some(stem), name),
            None => (None, rest),
        };
        let has = |j: &JsonFile| j.doc.get("$defs").and_then(|d| d.get(name)).is_some();
        let found: Vec<&JsonFile> = self
            .json
            .iter()
            .filter(|j| stem.is_none_or(|s| j.stem == s) && has(j))
            .collect();
        match found.as_slice() {
            [j] => Some(TypeId::JsonSchema {
                name: name.to_owned(),
                schema: j.artifact.clone(),
            }),
            [] => {
                if !self.json_failed {
                    report.push(Diagnostic::error(
                        "E023",
                        at,
                        format!("{full:?}: no listed JSON Schema file defines $defs/{name}"),
                    ));
                }
                None
            }
            many => {
                let stems: Vec<&str> = many.iter().map(|j| j.stem.as_str()).collect();
                report.push(Diagnostic::error(
                    "E024",
                    at,
                    format!("{full:?} is defined in {stems:?}; qualify it as json:<stem>#{name}"),
                ));
                None
            }
        }
    }

    fn resolve_packed(
        &self,
        full: &str,
        rest: &str,
        at: &str,
        report: &mut Report,
    ) -> Option<TypeId> {
        let (stem, name) = match rest.split_once('#') {
            Some((stem, name)) => (Some(stem), name),
            None => (None, rest),
        };
        let found: Vec<&PackedFile> = self
            .packed
            .iter()
            .filter(|p| stem.is_none_or(|s| p.stem == s) && p.doc.types.contains_key(name))
            .collect();
        match found.as_slice() {
            [p] => Some(TypeId::Packed {
                name: name.to_owned(),
                schema: p.artifact.clone(),
            }),
            [] => {
                if !self.packed_failed {
                    report.push(Diagnostic::error(
                        "E023",
                        at,
                        format!("{full:?}: no listed packed file defines types/{name}"),
                    ));
                }
                None
            }
            many => {
                let stems: Vec<&str> = many.iter().map(|p| p.stem.as_str()).collect();
                report.push(Diagnostic::error(
                    "E024",
                    at,
                    format!("{full:?} is defined in {stems:?}; qualify it as packed:<stem>#{name}"),
                ));
                None
            }
        }
    }

    fn resolve_proto(&mut self, name: &str, at: &str, report: &mut Report) -> Option<TypeId> {
        let found: Vec<&ProtoFile> = self
            .proto
            .iter()
            .filter(|p| {
                p.pool
                    .get_message_by_name(name)
                    .is_some_and(|m| m.parent_file().name() == p.name)
            })
            .collect();
        match found.as_slice() {
            [p] => {
                return Some(TypeId::Protobuf {
                    name: name.to_owned(),
                    schema: p.artifact.clone(),
                });
            }
            [] => {}
            _ => {
                report.push(Diagnostic::error(
                    "E023",
                    at,
                    format!("{name:?} is defined by more than one listed .proto file"),
                ));
                return None;
            }
        }
        if let Some(short) = name.strip_prefix("google.protobuf.")
            && let Some((file, _)) = WELL_KNOWN.iter().find(|(_, ms)| ms.contains(&short))
        {
            return self.well_known(file, name);
        }
        if !self.proto_failed {
            let hint = if self
                .proto
                .iter()
                .any(|p| p.pool.get_message_by_name(name).is_some())
            {
                " (it is defined by an imported file: list that file)"
            } else {
                ""
            };
            report.push(Diagnostic::error(
                "E023",
                at,
                format!("{name:?}: no listed .proto file defines this message{hint}"),
            ));
        }
        None
    }

    fn well_known(&mut self, file: &str, name: &str) -> Option<TypeId> {
        if let Some(p) = self.proto.iter().find(|p| p.name == file) {
            return Some(TypeId::Protobuf {
                name: name.to_owned(),
                schema: p.artifact.clone(),
            });
        }
        let mut c = protox::Compiler::new::<_, &Path>([]).ok()?;
        c.include_imports(true).include_source_info(false);
        c.open_file(file).ok()?;
        let art = Artifact {
            kind: SchemaKind::Protobuf,
            name: file.to_owned(),
            data: ArtifactData::Protobuf(c.encode_file_descriptor_set()),
        };
        let id = art.id();
        self.artifacts.insert(id.clone(), art);
        self.proto.push(ProtoFile {
            name: file.to_owned(),
            pool: c.descriptor_pool(),
            artifact: id.clone(),
        });
        Some(TypeId::Protobuf {
            name: name.to_owned(),
            schema: id,
        })
    }

    /// The top-level field names of a message or object type, for the D21
    /// lint. `None` for raw types, or when the shape is not plain.
    #[must_use]
    pub fn field_names(&self, t: &TypeId) -> Option<Vec<String>> {
        match t {
            TypeId::Protobuf { name, schema } => {
                let p = self.proto.iter().find(|p| &p.artifact == schema)?;
                let m = p.pool.get_message_by_name(name)?;
                Some(m.fields().map(|f| f.name().to_owned()).collect())
            }
            TypeId::JsonSchema { name, schema } => {
                let j = self.json.iter().find(|j| &j.artifact == schema)?;
                let props = j
                    .doc
                    .get("$defs")?
                    .get(name)?
                    .get("properties")?
                    .as_object()?;
                Some(props.keys().cloned().collect())
            }
            TypeId::Packed { .. } | TypeId::Raw { .. } => None,
        }
    }

    /// Every artifact, by id.
    #[must_use]
    pub fn artifacts(&self) -> &BTreeMap<String, Artifact> {
        &self.artifacts
    }

    /// Whether a listed packed file, with no E028, defines a type whose
    /// layout tag is 0: E051's candidates, before a profile's derivation
    /// sets any aside.
    #[must_use]
    pub fn has_tag_zero(&self) -> bool {
        !self.tag_zero.is_empty()
    }

    /// E051 (core §9.2, cascade 7), per type: each type of a listed packed
    /// file with no E028 whose layout tag is 0, named by a resource or not,
    /// "but a type a profile derives (§7.6)". `derived` holds those, each
    /// `(stem, name)`: the contract's loader asks the profiles that derive
    /// types (`config.v2`'s `Record` and each `Set<T>`, config.v2 §3,
    /// [`crate::config::v2::derived_types`]).
    pub fn report_tag_zero(&self, derived: &BTreeSet<(String, String)>, report: &mut Report) {
        for t in &self.tag_zero {
            if derived.contains(&(t.stem.clone(), t.name.clone())) {
                continue;
            }
            report.push(Diagnostic::error(
                "E051",
                t.at.clone(),
                "its layout form has the tag 0, the tag of a record of any other kind, so a \
                 tool holding no type would sniff its records (core §7.6): swap two of its \
                 fields of different forms, move a bound, or add a reserved code or a marker; \
                 a rename keeps the tag"
                    .to_owned(),
            ));
        }
    }
}

/// W109 (core §9.4): a listed file with the name and the kind of a
/// profile's standard schema that is no revision the profile publishes. A
/// reader knows the profile's types by the artifact's id, so this file's are
/// none of them.
fn warn_of_a_drifted_copy(kind: SchemaKind, stem: &str, id: &str, at: String, report: &mut Report) {
    let mut published = crate::standard::revisions(stem)
        .filter(|s| s.kind == kind)
        .peekable();
    if published.peek().is_none() || published.any(|s| s.id == id) {
        return;
    }
    report.push(Diagnostic::warning(
        "W109",
        at,
        format!(
            "is no published revision of the standard schema {stem:?}, so no reader takes its \
             types for the profile's. Name a revision under [schemas.standard], or name the \
             file otherwise if its types are your own"
        ),
    ));
}

fn resolve_raw(raw: &RawType, at: &str, report: &mut Report) -> Option<TypeId> {
    if !is_media_type(&raw.raw) {
        report.push(Diagnostic::error(
            "E023",
            at,
            format!(
                "{:?} is not a lowercase media type <type>/<subtype> or family <type>/*",
                raw.raw
            ),
        ));
        return None;
    }
    Some(TypeId::Raw {
        media_type: raw.raw.clone(),
        media_param: raw.media_param.clone(),
    })
}

fn is_media_type(s: &str) -> bool {
    let tok = |t: &str| {
        let mut cs = t.chars();
        cs.next()
            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            && cs.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "!#$&-^_.+".contains(c))
    };
    match s.split_once('/') {
        Some((t, sub)) => tok(t) && (sub == "*" || tok(sub)),
        None => false,
    }
}

fn file_stem(f: &str) -> String {
    let base = f.rsplit('/').next().unwrap_or(f);
    base.strip_suffix(".json").unwrap_or(base).to_owned()
}

/// Lexically normalizes a path (`.` and `..` folded), without touching the
/// filesystem.
fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// Visits every schema object at a schema position (spec §7.3): the
/// document root; each value of `properties` and `$defs`; each element of
/// `prefixItems`, `oneOf` and `anyOf`; the value of `items` and
/// `additionalProperties`. The value of a refused keyword is not a schema
/// position, and neither is data (`enum`, `const`, `default`, `examples`):
/// a `$ref` or a keyword written there is not one.
pub(crate) fn visit_schemas<'a>(
    schema: &'a Value,
    f: &mut dyn FnMut(&'a serde_json::Map<String, Value>),
) {
    let Value::Object(m) = schema else { return };
    f(m);
    for (k, v) in m {
        match (k.as_str(), v) {
            ("properties" | "$defs", Value::Object(subs)) => {
                subs.values().for_each(|s| visit_schemas(s, f));
            }
            ("prefixItems" | "oneOf" | "anyOf", Value::Array(subs)) => {
                subs.iter().for_each(|s| visit_schemas(s, f));
            }
            ("items" | "additionalProperties", sub) => visit_schemas(sub, f),
            _ => {}
        }
    }
}

/// Every `$ref` at a schema position, in document order.
fn collect_refs(v: &Value, out: &mut Vec<String>) {
    visit_schemas(v, &mut |m| {
        if let Some(Value::String(r)) = m.get("$ref") {
            out.push(r.clone());
        }
    });
}

/// RFC 8785 (JCS) bytes of a JSON value.
///
/// # Panics
/// Never for a `serde_json::Value`, which always serializes.
#[must_use]
pub fn jcs(v: &Value) -> Vec<u8> {
    serde_json_canonicalizer::to_vec(v).expect("a serde_json::Value always serializes")
}

/// `sha256:<lowercase hex>` of some bytes.
#[must_use]
pub fn sha256_id(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut s = String::with_capacity(71);
    s.push_str("sha256:");
    for b in digest {
        let _ = write!(s, "{b:02x}");
    }
    s
}

/// The first number outside ±(2^53−1) in a JSON document, if any: an
/// integer, or a float JCS writes as one
/// ([`crate::canonical::outside_safe_range`]). JCS implementations disagree
/// beyond it (Python's `rfc8785` raises).
pub(crate) fn unsafe_integer(v: &Value) -> Option<String> {
    match v {
        Value::Number(n) => crate::canonical::outside_safe_range(n).then(|| n.to_string()),
        Value::Array(a) => a.iter().find_map(unsafe_integer),
        Value::Object(m) => m.values().find_map(unsafe_integer),
        _ => None,
    }
}

/// The zk2 JSON Schema subset (spec `core.md` §7.3): the keywords a schema
/// may use. Annotations are carried and ignored.
const SUBSET: &[&str] = &[
    "type",
    "properties",
    "required",
    "additionalProperties",
    "items",
    "prefixItems",
    "enum",
    "const",
    "minimum",
    "maximum",
    "exclusiveMinimum",
    "exclusiveMaximum",
    "minLength",
    "maxLength",
    "minItems",
    "maxItems",
    "$ref",
    "oneOf",
    "anyOf",
];
const ANNOTATIONS: &[&str] = &[
    "$schema",
    "$id",
    "$defs",
    "$comment",
    "title",
    "description",
    "default",
    "examples",
    "format",
    "deprecated",
    "readOnly",
    "writeOnly",
];

/// Every keyword outside the subset at a schema position of a JSON Schema
/// document ([`visit_schemas`]: never property names, which are data, and
/// never inside a refused keyword, whose content is not walked).
fn refused_keywords(schema: &Value, out: &mut std::collections::BTreeSet<String>) {
    visit_schemas(schema, &mut |m| {
        for k in m.keys() {
            if !SUBSET.contains(&k.as_str()) && !ANNOTATIONS.contains(&k.as_str()) {
                out.insert(k.clone());
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_types() {
        for ok in [
            "image/jpeg",
            "video/*",
            "application/vnd.foo+cbor",
            "audio/l16",
        ] {
            assert!(is_media_type(ok), "{ok}");
        }
        for bad in ["image", "Image/jpeg", "*/*", "image/", "image/jpeg; q=1"] {
            assert!(!is_media_type(bad), "{bad}");
        }
    }

    #[test]
    fn well_known_types_compile_on_demand() {
        let mut report = Report::default();
        let mut set = SchemaSet::load(Path::new("."), &SchemasSection::default(), &mut report);
        let t = set
            .resolve(
                &TypeRef::Named("google.protobuf.Empty".into()),
                "x",
                &mut report,
            )
            .unwrap();
        assert!(report.0.is_empty(), "{report}");
        let TypeId::Protobuf { schema, .. } = t else {
            panic!()
        };
        assert_eq!(set.artifacts()[&schema].name, "google/protobuf/empty.proto");
        assert!(
            set.resolve(
                &TypeRef::Named("google.protobuf.Nope".into()),
                "x",
                &mut report
            )
            .is_none()
        );
        assert_eq!(report.codes(), ["E023"]);
    }

    /// Spec §9.4 (0.6, F-62): a later listed file with an earlier one's id
    /// (equal JCS bytes, whatever the file bytes) is E024 and not loaded, so
    /// every name a `$ref` can use stays one artifact's in the bundle.
    #[test]
    fn a_listed_file_with_a_taken_id_is_e024() {
        let dir = std::env::temp_dir().join(format!("zk2-schema-ids-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("a.json"),
            r#"{"$defs": {"X": {"type": "string"}}}"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("b.json"),
            "{\"$defs\":{\"X\":{\"type\":\"string\"}}}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("c.json"),
            r#"{"$defs": {"Y": {"$ref": "a.json#/$defs/X"}}}"#,
        )
        .unwrap();
        let sec = SchemasSection {
            jsonschema: vec!["a.json".into(), "b.json".into(), "c.json".into()],
            ..SchemasSection::default()
        };
        let mut report = Report::default();
        let set = SchemaSet::load(&dir, &sec, &mut report);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(report.codes(), ["E024"], "{report}");
        let names: Vec<&str> = set.artifacts().values().map(|a| a.name.as_str()).collect();
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"a") && names.contains(&"c"), "{names:?}");
    }

    #[test]
    fn normalize_folds_dots() {
        assert_eq!(
            normalize(Path::new("a/./b/../c.json")),
            PathBuf::from("a/c.json")
        );
        assert_eq!(normalize(Path::new("../x")), PathBuf::from("../x"));
    }
}
