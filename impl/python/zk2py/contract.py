"""Contracts: the authoring format, the lints, resolution, the canonical form
and the fingerprint (core.md §9.1–§9.5, Appendix D).

``load_contract(path)`` returns every diagnostic (§9.2: "exactly the codes
… sorted, with repeats") and, for a valid contract, the canonical form, its
JCS bytes and its fingerprint.
"""

from __future__ import annotations

import datetime
import re
import tomllib
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from . import jcs, packed
from .lexical import GATE_NAME, IDENT, is_interface_id, is_interface_name, parse_interface_id
from .schemas import JSON, PACKED, SchemaSet
from .shape import Checker, load_schema
from .templates import REST, Template, TemplateError, overlap, parse_template

FORMAT = "zk2-contract/draft-1"
#: core §9.5 (0.137): "A contract that writes at least one holds the member
#: `annotations`, and its `format` is `zk2-contract/draft-2`. A contract that
#: writes none holds no such member and keeps `zk2-contract/draft-1`, with its
#: bytes and its fingerprint. The two go together."
FORMAT_ANNOTATED = "zk2-contract/draft-2"


def format_refusal(contract: Any) -> str | None:
    """§9.6 step 5 (0.137), for a canonical contract read from a bundle:
    "`contract.format` is `zk2-contract/draft-1` and `contract` holds no
    `annotations`, or it is `zk2-contract/draft-2` and
    `contract.annotations` is an object with at least one member (a
    `contract` that is not an object fails here)". ``None`` when it passes,
    else why it does not."""
    if not isinstance(contract, dict):
        return "contract is not an object"
    fmt = contract.get("format")
    if fmt == FORMAT:
        if "annotations" in contract:
            return f"contract.format is {FORMAT} and the contract holds annotations"
        return None
    if fmt == FORMAT_ANNOTATED:
        own = contract.get("annotations")
        if isinstance(own, dict) and own:
            return None
        return f"contract.format is {FORMAT_ANNOTATED} and contract.annotations is not an object with a member"
    return f"contract.format is neither {FORMAT} nor {FORMAT_ANNOTATED}"
#: §2.2 (0.57): the no-ceiling value's name in the authoring format (draft 2),
#: and what it is "from resolution on" (§9.1): the canonical form's
#: 4294967295. "The two spellings have one canonical form (§9.5), so one
#: fingerprint, and an implementation MUST read them alike."
UNBOUNDED = "unbounded"
NO_CEILING = 4294967295
KINDS = ("stream", "state", "event", "operation")
TYPE_FIELDS = ("type", "attachment", "request", "response", "error", "summary")

# -- Appendix D: authoring fields by kind -----------------------------------

_COMMON = {"kind", "doc", "params", "cardinality", "epoch", "optional", "gate",
           "deprecated", "annotations"}
_PUBLISHED = {"type", "attachment", "encoding", "attachment_encoding",
              "reliability", "congestion", "priority", "express"}
#: core §5.1 (0.122): an expiring operation "declares `expires_ms`, from 1 to
#: 2^32 − 1 (§9.2, E052)".
EXPIRES_MS_MAX = 2**32 - 1
#: Fields each kind takes. ``history`` is handled apart (E019, not E014).
LEGAL = {
    "stream": _COMMON | _PUBLISHED | {"explicit"},
    "state": _COMMON | _PUBLISHED | {"explicit"},
    "event": _COMMON | _PUBLISHED | {"rate", "retention"},
    "operation": _COMMON | {"encoding", "priority", "request", "response", "error", "summary",
                            "idempotent", "fanout", "serving", "replies", "timeout_ms", "expires_ms"},
}
REQUIRED = {
    "stream": ("type",),
    "state": ("type",),
    "event": ("type", "rate", "retention"),
    "operation": ("request", "response"),
}

#: Appendix D (0.21), published annotation vocabularies: "the profile's own
#: table replaces its interim one". W105 reads one of these first.
PUBLISHED_VOCABULARY = {
    "freshness": {"ttl_s"},  # profiles/freshness/v1.md §4
    # profiles/link/v1.md §4 (core 0.29): link.downsample_ms left with the
    # interim row, "a face's rate is its face policy's interval_s".
    "link": {"exposure"},
    # profiles/alarms/v1.md §4 (core 0.34): published, and empty. The interim
    # alarms.severity_default is dropped, so every alarms.<key> draws W105.
    "alarms": set(),
    # profiles/telemetry/v1.md §4 (core 0.35): the interim row's four keys,
    # published; W105 reads them as before.
    "telemetry": {"kind", "unit", "buckets", "semantic"},
    # profiles/desired/v1.md §4 (core 0.36): target_param alone. The interim
    # desired.target is retired: R2's binding already says which identity
    # fills each target parameter, so desired.target draws W105.
    "desired": {"target_param"},
    # profiles/redundancy/v1.md §4 (core 0.39): the interim row's one key,
    # published unchanged; any other redundancy.<key>, a fencing epoch
    # among them, draws W105.
    "redundancy": {"election"},
    # profiles/timing/v1.md §4 (core 0.53): the interim row's three keys,
    # published unchanged; any other timing.<key>, a rate ceiling such as
    # timing.max_rate among them, draws W105 (contracts/w105-timing-max-rate).
    "timing": {"period_ms", "deadline_ms", "lifespan_ms"},
    # profiles/arbitration/v1.md §4 (core 0.54): the interim row's one key,
    # published unchanged, read on a requirement; any other
    # arbitration.<key>, a tightened deadline among them, draws W105
    # (contracts/w105-arbitration-deadline).
    "arbitration": {"policy"},
}

#: Appendix D, interim annotation vocabularies (W105 outside them, until each
#: profile publishes its own). freshness's, link's, alarms's, telemetry's,
#: desired's, redundancy's, timing's and arbitration's rows moved to the
#: published table.
INTERIM_VOCABULARY = {
    "media": {"tiers", "tier_param", "frame_clock", "control", "receiver_report"},
    "views": {"document"},
}

#: W105's table for a profile: "the table the profile publishes, else its
#: interim one (Appendix D, 0.21)".
VOCABULARY = {**INTERIM_VOCABULARY, **PUBLISHED_VOCABULARY}

#: A major whose published table is not its profile's first one, by the
#: ``uses`` name a contract lists (core §10: "A key names its profile
#: without a major, so a contract uses one major of a profile"):
#: ``telemetry.v2`` §4 (text 0.1, #983), "v1 §4's four keys, and this one",
#: ``series``; "W105 reads this table for a contract that uses
#: telemetry.v2" (its §1).
#: ``desired.v2`` §4 (text 0.1, core 0.112's Appendix D row): "W105 reads
#: this table for a contract that lists desired.v2 (core §10). Any other key
#: desired.<key>, desired.target included, is outside it."
#: ``health.v2`` §4 (text 0.1, core 0.113's Appendix D row): "W105 reads
#: this table for a contract that lists health.v2 (core §10). Any other key
#: health.<key> is outside it." "health.v1 publishes no table and had no
#: interim one, so a key health.<key> in a contract that lists health.v1
#: draws no W105, as before": ``health`` has no row in the tables above.
#: ``alarms.v2`` §4 (text 0.1, core 0.115's Appendix D row, "none;
#: ``alarms.v2`` §4 adds ``rules``"): "W105 reads it for a contract that
#: lists ``alarms.v2``, and any other ``alarms.<key>`` there draws W105. A
#: contract that lists ``alarms.v1`` and writes ``alarms.rules`` draws W105
#: as well": ``alarms.v1``'s published table above stays empty.
VOCABULARY_BY_MAJOR = {"telemetry.v2": {"kind", "unit", "buckets", "semantic", "series"},
                       "desired.v2": {"target_param", "report", "pointers", "details"},
                       "health.v2": {"reasons", "details", "codes"},
                       "alarms.v2": {"rules"}}

#: Appendix D (core 0.137, #1248), "Keys of the contract (E054 on a
#: defaults table or on a resource)": "They are the contract's whichever
#: major of the profile `uses` lists."
CONTRACT_KEYS = frozenset({"alarms.rules", "health.reasons", "health.details", "health.codes",
                           "redundancy.election"})


def is_elsewhere_key(key: str) -> bool:
    """§9.3, "A key has one place": whether ``key`` is "any other key of a
    published or interim vocabulary", a resource's or a requirement's,
    which is E054 in ``[annotations]``. By its name, whichever major
    ``uses`` lists; a key of a profile with no vocabulary is neither."""
    profile, _, name = key.rpartition(".")
    tables = [VOCABULARY.get(profile, set())]
    tables += [keys for pid, keys in VOCABULARY_BY_MAJOR.items() if pid.rpartition(".v")[0] == profile]
    return key not in CONTRACT_KEYS and any(name in t for t in tables)


# -- §2.4 / §9.3: built-in defaults -----------------------------------------

#: §2.4's QoS table, by kind token.
QOS_DEFAULTS = {
    "stream": {"reliability": "best_effort", "congestion": "drop", "priority": "data", "express": False},
    "@stream": {"reliability": "best_effort", "congestion": "drop", "priority": "data_low", "express": False},
    "state": {"reliability": "reliable", "congestion": "block", "priority": "data", "express": False},
    "@state": {"reliability": "reliable", "congestion": "block", "priority": "data", "express": False},
    "events": {"reliability": "reliable", "congestion": "block", "priority": "data", "express": False},
}
#: §9.3, operations.
OP_DEFAULTS = {"idempotent": False, "fanout": "forbidden", "serving": "exclusive",
               "replies": "one", "timeout_ms": None, "priority": "interactive_high"}

_RATE = re.compile(r"rare|low|burst\(([1-9][0-9]*)/h\)")
_RETENTION = re.compile(r"([0-9]+)([smhdw])")
_RETENTION_UNIT = {"s": 1, "m": 60, "h": 3600, "d": 86400, "w": 604800}
_GATE = re.compile(r"(build|config|capability):(.*)")


def kind_token(kind: str, explicit: bool) -> str:
    """core.md §1.3 / §2.1: the key token of a resource."""
    if kind == "stream":
        return "@stream" if explicit else "stream"
    if kind == "state":
        return "@state" if explicit else "state"
    if kind == "event":
        return "events"
    return "@op"


# -- results ----------------------------------------------------------------

@dataclass
class Diagnostic:
    code: str
    message: str
    resource: str | None = None  # the template, when the finding is a resource's
    #: a table-wide check (E021, the second-epoch E022, the replaced_by half
    #: of E031): it does not take its resource out of W101 (§9.2 cascade 4)
    table_wide: bool = False

    @property
    def is_error(self) -> bool:
        return self.code.startswith("E")


@dataclass
class Contract:
    path: Path
    diagnostics: list[Diagnostic] = field(default_factory=list)
    interface: str | None = None
    minor: int | None = None
    raw: dict[str, Any] | None = None
    schemas: SchemaSet | None = None
    canonical: dict[str, Any] | None = None
    canonical_bytes: bytes | None = None
    fingerprint: str | None = None
    #: template -> resolved type objects, for resources that resolved
    types: dict[str, dict[str, Any]] = field(default_factory=dict)
    #: the revision's bundle bytes, where this is a revision held as its
    #: bundle alone (:func:`zk2py.bundle.held`): no authoring file, so no
    #: ``minor`` ("A bundle keeps no minor", core §3.3, §9.5), no ``raw`` and
    #: no ``schemas``
    bundle: bytes | None = None

    @property
    def codes(self) -> list[str]:
        return sorted(d.code for d in self.diagnostics)

    @property
    def valid(self) -> bool:
        return not any(d.is_error for d in self.diagnostics)

    @property
    def templates(self) -> list[str]:
        return list((self.raw or {}).get("resources", {}))


# -- helpers ----------------------------------------------------------------

def _holds_datetime(v: Any) -> bool:
    if isinstance(v, (datetime.datetime, datetime.date, datetime.time)):
        return True
    if isinstance(v, dict):
        return any(_holds_datetime(x) for x in v.values())
    if isinstance(v, list):
        return any(_holds_datetime(x) for x in v)
    return False


def _beyond_i64(v: Any) -> bool:
    if isinstance(v, int) and not isinstance(v, bool):
        return not -(2**63) <= v < 2**63
    if isinstance(v, dict):
        return any(_beyond_i64(x) for x in v.values())
    if isinstance(v, list):
        return any(_beyond_i64(x) for x in v)
    return False


def _gates(value: Any) -> list[str]:
    if value is None:
        return []
    return [value] if isinstance(value, str) else list(value)


def _history(value: Any) -> dict[str, Any] | None:
    """§9.3: ``true`` means ``{depth = 1}``, ``false`` means none."""
    if value is None or value is False:
        return None
    if value is True:
        return {"depth": 1, "miss_detection_ms": None}
    return {"depth": value["depth"], "miss_detection_ms": value.get("miss_detection_ms")}


def resolve_cardinality(value: Any) -> Any:
    """§9.1 (0.57): "`cardinality` is an integer or the string
    `"unbounded"`, which is 4294967295 from resolution on". Any other string
    never reaches here: ``contract.schema.json`` refuses it, E000."""
    return NO_CEILING if value == UNBOUNDED else value


class _Loader:
    def __init__(self, path: Path, check_file_name: bool, spec_dir: Path | None,
                 text: str | None = None):
        self.c = Contract(path)
        self.check_file_name = check_file_name
        self.spec_dir = spec_dir
        self.text = text

    def diag(self, code: str, message: str, resource: str | None = None,
             table_wide: bool = False) -> None:
        self.c.diagnostics.append(Diagnostic(code, message, resource, table_wide))

    # -- §9.1: TOML and shape -------------------------------------------

    def parse(self) -> dict[str, Any] | None:
        _require_toml_1_0_reader()
        try:
            text = self.text if self.text is not None else self.c.path.read_bytes().decode("utf-8")
            # §9.1 (0.4): "syntax that only TOML 1.1 has is E000". tomllib is
            # a strict TOML 1.0 reader, so it refuses every construct §9.1
            # lists; _require_toml_1_0_reader keeps that true.
            doc = tomllib.loads(text)
        except (UnicodeDecodeError, tomllib.TOMLDecodeError) as e:
            self.diag("E000", f"not TOML 1.0: {e}")
            return None
        if _beyond_i64(doc):
            # TOML 1.0: "If an integer cannot be represented losslessly [as a
            # 64-bit signed integer], an error must be thrown." Python's
            # tomllib does not; this reader does (§9.1 "Integers", 0.5).
            self.diag("E000", "not TOML 1.0: an integer beyond 64 bits")
            return None
        errors = Checker(load_schema("contract.schema.json", self.spec_dir)).errors(doc)
        if errors:
            # §9.1: E000 is "reported once, and it stops the load".
            self.diag("E000", "outside the format's shape: " + "; ".join(errors[:5]))
            return None
        return doc

    # -- §9.2 lints -----------------------------------------------------

    def run(self) -> Contract:
        doc = self.parse()
        if doc is None:
            return self.c
        self.c.raw = doc
        iface = doc["interface"]
        name, major = iface["name"], iface["major"]
        self.c.minor = iface.get("minor")
        self.c.interface = f"{name}.v{major}"
        # E001: the interface name (§1.2). The major's range is the shape's
        # (uint32, E000).
        if not is_interface_name(name):
            self.diag("E001", f"interface name {name!r}")
        # E002: each `uses` entry is <name>.v<major>.
        self.uses = []
        for u in iface.get("uses", []):
            pid = parse_interface_id(u)
            if pid is None:
                self.diag("E002", f"uses entry {u!r} is not <name>.v<major>")
            else:
                self.uses.append(pid)
        # E002 (0.22): "two entries name one profile at two majors … once per
        # profile listed at more than one major". A repeat of one id is the
        # canonical form's to remove (§9.5), not a second major.
        majors: dict[str, set[int]] = {}
        for pid in self.uses:
            majors.setdefault(pid.name, set()).add(pid.major)
        for name, ms in majors.items():
            if len(ms) > 1:
                self.diag("E002", f"uses names {name!r} at {len(ms)} majors "
                                  f"({', '.join(f'v{m}' for m in sorted(ms))}): one major per contract (§10)")
        self.profile_names = {u.name for u in self.uses}
        # W104: minor absent.
        if self.c.minor is None:
            self.diag("W104", "[interface] minor is absent")

        sch = doc.get("schemas", {})
        self.schemas = SchemaSet.load(self.c.path.parent, sch.get("jsonschema", []),
                                      sch.get("protobuf", []), sch.get("proto_include"),
                                      sch.get("packed", []), sch.get("standard", {}))
        self.c.schemas = self.schemas
        for f in self.schemas.findings:
            self.diag(f.code, f.message)

        # core §9.1 (0.137): `[annotations]`, "the contract's own
        # annotations: keys `<profile>.<key>`, as a resource's". §9.3: "It is
        # merged onto no resource, and no defaults table adds to it. An empty
        # table is the same as none."
        self.own = doc.get("annotations") or {}
        self.check_annotations(self.own, "[annotations]")
        # E054 (core 0.137, #1248), §9.3 "A key has one place": "any other
        # key of a published or interim vocabulary in `[annotations]`".
        for key in self.own:
            if is_elsewhere_key(key):
                place = "the requirement it is of" if key.startswith("arbitration.") \
                    else "the resource it is of, [defaults] or [defaults.<kind>]"
                self.diag("E054", f"[annotations]: annotation {key!r} is not the contract's own: write it on {place}")
        self.defaults = doc.get("defaults") or {}
        self.check_defaults()
        resources = doc.get("resources", {})
        tables = [("[defaults]", self.defaults)]
        tables += [(f"[defaults.{kind}]", self.defaults.get(kind) or {}) for kind in KINDS]
        for where, table in tables:
            self.misplaced_contract_keys(table.get("annotations") or {}, where)
        if not resources:
            # E053 (core 0.125, #1246): "An annotation on `[defaults]` or
            # `[defaults.<kind>]` in a contract that declares no resource",
            # "per key, in each table that writes it". §9.3: "A default
            # reaches resources only." Read on the file as written. "E053
            # does not fall on a key that draws E054" (0.137).
            for where, table in tables:
                for key in table.get("annotations") or {}:
                    if key in CONTRACT_KEYS:
                        continue
                    self.diag("E053", f"{where}: annotation {key!r} reaches nothing: the contract "
                                      "declares no resource to carry it")
        self.parsed: dict[str, Template] = {}
        self.tokens: dict[str, str] = {}
        #: core §7.7: each frame resource with no finding, its declaration
        self.frames: dict[str, Any] = {}
        # §9.2 "Order" (0.5): resources are taken in the bytewise order of
        # their template text, "since TOML gives a table's keys no order".
        for text in sorted(resources):
            self.check_resource(text, resources[text], resources)
        self.check_shapes()
        self.check_second_epochs(resources)
        for role, req in doc.get("requires", {}).items():
            self.check_requirement(role, req)
        self.check_overlaps(resources)
        self.check_tag_zero(resources)

        if self.check_file_name and self.c.path.name != f"{self.c.interface}.toml":
            self.diag("W107", f"file is not named {self.c.interface}.toml")

        if self.c.valid:
            self.canonicalize(doc)
        return self.c

    def check_tag_zero(self, resources: dict[str, Any]) -> None:
        """§9.2's E051 over the schemas' candidates (core 0.117, cascade 7),
        "but a type a profile derives (§7.6)": a type ``config.v2`` derives
        from the declaration, as §3's lint tells one, by its resource and its
        derivation field by field (:func:`zk2py.config_v2.derived_types`).
        Every other candidate draws E051, per type."""
        cands = self.schemas.tag_zero
        if not cands:
            return
        derived: set[tuple[str, str]] = set()
        if "config.v2" in {f"{u.name}.v{u.major}" for u in self.uses} and isinstance(resources.get("config"), dict):
            from . import config_v2

            stems = {a.id: a.name for a in self.schemas.packed_files}
            named: dict[str, dict[str, tuple[str, str]]] = {}
            for text, types in self.c.types.items():
                for role, obj in types.items():
                    if obj.get("kind") == PACKED and obj.get("schema") in stems:
                        named.setdefault(text, {})[role] = (stems[obj["schema"]], obj["name"])
            spec = resources["config"]
            ann: dict[str, Any] = {}
            ann.update(self.defaults.get("annotations") or {})
            ann.update((self.defaults.get(spec.get("kind")) or {}).get("annotations") or {})
            ann.update(spec.get("annotations") or {})
            if "config.groups" in ann:
                docs = config_v2.Docs([(a.name, a.data) for a in self.schemas.packed_files])
                derived = config_v2.derived_types(ann["config.groups"], docs, named)
        for art, name, where in cands:
            if (art.name, name) not in derived:
                self.diag("E051", where)

    def misplaced_contract_keys(self, table: dict[str, Any], where: str, resource: str | None = None) -> None:
        """E054 (core 0.137, #1248), §9.3: "A profile says which of its keys
        are the contract's (Appendix D). One of those on `[defaults]`, on
        `[defaults.<kind>]` or on a resource is E054", "per key, in each
        table that writes it"."""
        for key in table:
            if key in CONTRACT_KEYS:
                self.diag("E054", f"{where}: annotation {key!r} is the contract's own: write it once, in "
                                  "[annotations]", resource)

    def check_annotations(self, table: dict[str, Any], where: str, resource: str | None = None) -> None:
        """E020 and W105 over one table (§9.2). A key is ``<profile>.<key>``
        split at the last dot; the profile is a ``uses`` name without its
        major; the value holds no datetime of any kind at any depth (§9.1).
        0.5: "once for the value, and once for the key or its profile, so one
        key can give two"."""
        for k, v in table.items():
            profile, dot, key = k.rpartition(".")
            well_formed = bool(dot and profile) and IDENT.fullmatch(key) is not None
            if not well_formed:
                self.diag("E020", f"{where}: annotation key {k!r} is not <profile>.<key>", resource)
            elif profile not in self.profile_names:
                self.diag("E020", f"{where}: profile {profile!r} is not in uses", resource)
            if _holds_datetime(v):
                self.diag("E020", f"{where}: annotation {k!r} holds a datetime", resource)
            if well_formed and profile in self.profile_names:
                # W105: the profile's published table, else its interim
                # one (0.21); a profile with neither has none (§10).
                vocab = VOCABULARY.get(profile)
                for u in self.uses:
                    if u.name == profile and f"{u.name}.v{u.major}" in VOCABULARY_BY_MAJOR:
                        vocab = VOCABULARY_BY_MAJOR[f"{u.name}.v{u.major}"]
                if vocab is not None and key not in vocab:
                    which = "interim" if profile in INTERIM_VOCABULARY and profile not in PUBLISHED_VOCABULARY \
                        else "published"
                    self.diag("W105", f"{where}: {k!r} is outside the {which} vocabulary", resource)

    def check_history_depth(self, value: Any, where: str, resource: str | None = None) -> None:
        if isinstance(value, dict) and value.get("depth") == 0:
            self.diag("E034", f"{where}: history.depth is 0", resource)

    def check_defaults(self) -> None:
        d = self.defaults
        # [defaults]: every defaultable field is allowed here; a default
        # applies only where its field is legal (§9.3).
        self.check_history_depth(d.get("history"), "[defaults]")
        self.check_annotations(d.get("annotations", {}), "[defaults]")
        for kind in KINDS:
            block = d.get(kind)
            if block is None:
                continue
            where = f"[defaults.{kind}]"
            for f in block:
                if f == "history":
                    if kind in ("event", "operation"):
                        self.diag("E019", f"{where}: history on {kind}")
                elif f != "annotations" and f not in LEGAL[kind]:
                    self.diag("E014", f"{where}: {f} is not a field of {kind}")
            self.check_history_depth(block.get("history"), where)
            self.check_annotations(block.get("annotations", {}), where)

    def resolved(self, kind: str, spec: dict[str, Any], f: str, builtin: Any) -> Any:
        """§9.3: the resource, then [defaults.<kind>], then [defaults], then
        the built-in default, field by field."""
        if f in spec:
            return spec[f]
        block = self.defaults.get(kind) or {}
        if f in block:
            return block[f]
        if f in self.defaults:
            return self.defaults[f]
        return builtin

    def check_resource(self, text: str, spec: dict[str, Any], resources: dict[str, Any]) -> None:
        kind = spec["kind"]
        # E031, replaced_by half: over every template, whatever else is wrong
        # with its resource (§9.2 cascades 1 and 3).
        dep = spec.get("deprecated")
        if dep is not None and dep.get("replaced_by") is not None:
            rb = dep["replaced_by"]
            if rb == text or rb not in resources:
                self.diag("E031", f"{text}: replaced_by {rb!r} names no other template", text,
                          table_wide=True)
        # E010 stops the resource's other checks (§9.2 cascade 1).
        try:
            tpl = parse_template(text)
        except TemplateError as e:
            self.diag("E010", f"{text!r}: {e}", text)
            return
        self.parsed[text] = tpl
        explicit = spec.get("explicit") is True and kind in ("stream", "state")
        token = kind_token(kind, explicit)
        self.tokens[text] = token

        # E014 / E019: field legality (§9.1, Appendix D).
        for f in spec:
            if f == "history":
                if kind not in ("stream", "state") or explicit:
                    self.diag("E019", f"{text}: history on {token}", text)
            elif f == "frame":
                # core 0.83 (#981 K1), authoring draft 4: "Outside a plain
                # stream whose template has no parameter, it is E046."
                if kind != "stream" or explicit or tpl.param_names:
                    self.diag("E046", f"{text}: frame on a {token} resource"
                                      + (" with a parameter" if tpl.param_names else ""), text)
            elif f not in LEGAL[kind]:
                self.diag("E014", f"{text}: {f} is not a field of {kind}", text)
        tparams = tpl.param_names
        if "cardinality" in spec and not tparams:
            self.diag("E014", f"{text}: cardinality without parameters", text)
        # E015: required fields.
        for f in REQUIRED[kind]:
            if f not in spec:
                self.diag("E015", f"{text}: {f} is required on {kind}", text)
        # E011 / E012: parameters (§2.2).
        params = spec.get("params", {})
        rest = {s.text for s in tpl.segments if s.kind == REST}
        for p in tparams:
            if p not in params:
                self.diag("E011", f"{text}: parameter {p!r} missing from params", text)
        for p, ptype in params.items():
            if p not in tparams:
                self.diag("E011", f"{text}: params entry {p!r} is not in the template", text)
            elif (ptype == "path") != (p in rest):
                self.diag("E012", f"{text}: parameter {p!r} of type {ptype}", text)
        # E013: cardinality on a template with parameters. "unbounded" (0.57)
        # is the no-ceiling value, a positive integer like any other. The
        # message is zk2py's own: no fixture compares a diagnostic's text,
        # since contracts/expect.json gives the sorted codes and a valid
        # contract's fingerprint alone (core Appendix E), so only "E013"
        # is checked. A fixture that compared it would have to quote this.
        if tparams and not spec.get("cardinality"):
            self.diag("E013", f"{text}: cardinality is required and positive: write a number, "
                              f"the most members one instance will hold, or \"unbounded\"", text)
        # E016 / E017: gates (§2.3).
        gates = _gates(spec.get("gate"))
        # E016 (0.5): "a non-empty gate without optional = true"; an empty
        # list is no gate.
        if gates and spec.get("optional") is not True:
            self.diag("E016", f"{text}: gate without optional = true", text)
        for g in gates:
            m = _GATE.fullmatch(g)
            if m is None or GATE_NAME.fullmatch(m.group(2)) is None:
                self.diag("E017", f"{text}: gate {g!r}", text)
        # E022, first condition: epoch names a single-chunk parameter.
        if "epoch" in spec and spec["epoch"] not in tpl.single_chunk_params():
            self.diag("E022", f"{text}: epoch {spec['epoch']!r} is not a single-chunk parameter", text)
        # E026: rate and retention (§2.6).
        # §2.6 (0.5): a rate's <n> "from 1 to 2^32−1"; a retention's <n> at
        # least 1, leading zeros allowed, and "the seconds MUST fit 64 bits"
        # (unsigned, §2.6 in 0.6); beyond ±(2^53−1) they are E028 in
        # the canonical form.
        if "rate" in spec:
            m = _RATE.fullmatch(spec["rate"])
            if m is None or (m.group(1) is not None and int(m.group(1)) > 2**32 - 1):
                self.diag("E026", f"{text}: rate {spec['rate']!r}", text)
        if "retention" in spec:
            m = _RETENTION.fullmatch(spec["retention"])
            if (m is None or int(m.group(1)) < 1
                    or int(m.group(1)) * _RETENTION_UNIT[m.group(2)] > 2**64 - 1):
                self.diag("E026", f"{text}: retention {spec['retention']!r}", text)
        # E034: history.depth 0 where history is legal (E019 alone otherwise).
        if kind in ("stream", "state") and not explicit:
            self.check_history_depth(spec.get("history"), text, text)
        # E020 / W105.
        self.check_annotations(spec.get("annotations", {}), text, text)
        self.misplaced_contract_keys(spec.get("annotations", {}), text, text)
        # E031, since half: only when minor is present.
        if dep is not None and self.c.minor is not None and dep["since"] > self.c.minor:
            self.diag("E031", f"{text}: deprecated.since {dep['since']} > minor {self.c.minor}", text)

        # Types: E023 / E024 (§9.4), E025 (media_param).
        resolved: dict[str, Any] = {}
        for f in TYPE_FIELDS:
            if f in spec and f in LEGAL[kind]:
                obj, findings = self.schemas.resolve(spec[f])
                for fd in findings:
                    self.diag(fd.code, f"{text}: {f}: {fd.message}", text)
                if obj is not None:
                    resolved[f] = obj
                    mp = obj.get("media_param") if obj["kind"] == "raw" else None
                    if mp is not None and mp not in tpl.single_chunk_params():
                        self.diag("E025", f"{text}: media_param {mp!r} is not a single-chunk parameter", text)
        self.c.types[text] = resolved
        # §7.1 (0.92): "A packed type MUST be the type of a stream that is
        # not explicit, a state or an event, or an operation's request,
        # response, error or summary (E044)"; "An explicit stream's type and
        # an attachment travel with no CH … A packed type is never one."
        # Per reference, on a reference that resolved.
        for f, obj in resolved.items():
            if obj["kind"] == PACKED and (f == "attachment" or (f == "type" and token == "@stream")):
                self.diag("E044", f"{text}: {f}: a packed type with no CH to carry its tag", text)

        if "frame" in spec and kind == "stream" and not explicit and not tpl.param_names:
            self.check_frame(text, spec, resolved)

        if kind == "operation":
            # E018 / E033 on resolved values (§9.3, 0.5).
            serving = self.resolved(kind, spec, "serving", "exclusive")
            idempotent = self.resolved(kind, spec, "idempotent", False)
            if serving == "replicated" and idempotent is not True:
                self.diag("E018", f"{text}: replicated serving without idempotent = true", text)
            replies = self.resolved(kind, spec, "replies", "one")
            if "summary" in spec and replies != "many":
                self.diag("E033", f"{text}: summary without replies = \"many\"", text)
            # E052 (core 0.122, #1212): "an operation's `expires_ms` not
            # from 1 to 2^32 − 1 (§5.1)", per resource. It is the resource's
            # own, never defaulted (Appendix D), so `spec` alone states it.
            if "expires_ms" in spec and not 1 <= spec["expires_ms"] <= EXPIRES_MS_MAX:
                self.diag("E052", f"{text}: expires_ms {spec['expires_ms']} is not from 1 to 2^32 - 1", text)
            # W102: a request field named like a template parameter.
            req = resolved.get("request")
            if req is not None and set(self.request_fields(req)) & set(tparams):
                self.diag("W102", f"{text}: request repeats a template parameter", text)
        # W103 judges only types that resolved: an unresolved one is already
        # an error, and whether a JSON Schema type "takes" the encoding is then
        # unknown.
        unresolved = any(f in spec and f in LEGAL[kind] and f not in resolved for f in TYPE_FIELDS)
        if kind == "operation":
            json_any = any(resolved.get(f, {}).get("kind") == JSON
                           for f in ("request", "response", "error", "summary"))
            if "encoding" in spec and not json_any and not unresolved:
                self.diag("W103", f"{text}: encoding on an operation with no JSON Schema type", text)
        elif not unresolved:
            if "encoding" in spec and resolved.get("type", {}).get("kind") != JSON:
                self.diag("W103", f"{text}: encoding on a non-JSON-Schema type", text)
            if "attachment_encoding" in spec and resolved.get("attachment", {}).get("kind") != JSON:
                self.diag("W103", f"{text}: attachment_encoding without a JSON Schema attachment", text)

    def check_frame(self, text: str, spec: dict[str, Any], resolved: dict[str, Any]) -> None:
        """Core §7.7 and §9.2's E047 to E050 on a frame resource, in cascade
        8's order (core 0.83, #981 K1): E047 and E049 read the record type,
        waiting for one that resolves, and E047's marker and text halves
        (core 0.124: "or a packed type with an extension marker or a `text`
        field", once per resource) and E049 for a
        packed declaration with no finding (core 0.118: "(E038 to E043,
        E045). An attachment's E044 does not stop them"); E050 waits for the
        values it
        reads, none of them E048's, and reads the ``timing.*`` values as
        ``timing.v1`` §2.2 reads a declaration: one that does not read makes
        it invalid, and E050 reads none of them (core 0.85, F-452). A frame
        resource with no finding is kept in ``frames`` for its canonical
        form."""
        from . import frame, timing

        table = spec["frame"]
        if not isinstance(table, dict):
            self.diag("E048", f"{text}: frame is not a table", text)
            return
        n = 0

        def bad(what: str) -> None:
            nonlocal n
            n += 1
            self.diag("E048", f"{text}: frame {what}", text)

        def int_in(v: Any, lo: int, hi: int) -> bool:
            return type(v) is int and lo <= v <= hi

        records = table.get("records", 1)
        records_ok = int_in(records, 1, 256)
        if not records_ok:
            bad(f"records {records!r}: from 1 to 256")
        step = table.get("step_ms")
        step_ok = int_in(step, 1, 2**32 - 1)
        if "step_ms" in table:
            if not step_ok:
                bad(f"step_ms {step!r}: from 1 to 2^32 − 1")
            elif records_ok and records == 1:
                bad("step_ms given with records 1")
        elif records_ok and records > 1:
            bad("step_ms absent with records above 1")
        if "jitter_ms" in table:
            j = table["jitter_ms"]
            if "step_ms" not in table:
                bad("jitter_ms without step_ms")
            elif step_ok and not (type(j) is int and 0 <= j and 2 * j <= step):
                bad(f"jitter_ms {j!r}: from 0 to step_ms / 2")
        if "keyframe_every" in table and not int_in(table["keyframe_every"], 1, 65536):
            bad(f"keyframe_every {table['keyframe_every']!r}: from 1 to 65,536")
        deadband = table.get("deadband", {})
        good_db: dict[str, frame.Deadband] = {}
        if isinstance(deadband, dict):
            for name, d in deadband.items():
                ok = isinstance(d, dict)
                delta = packed.read_decimal(d.get("delta")) if ok else None
                if delta is None or delta <= 0:
                    bad(f"deadband {name}: delta {d.get('delta') if ok else d!r}: a decimal string above 0")
                    ok = False
                if not (isinstance(d, dict) and int_in(d.get("max_records"), 1, 65536)):
                    bad(f"deadband {name}: max_records: from 1 to 65,536")
                    ok = False
                if ok and delta is not None:
                    good_db[name] = frame.Deadband(delta, d["max_records"])
        # E047, E049: the record type.
        t = resolved.get("type")
        rec = None
        has_text = False
        if t is not None:
            if t["kind"] != PACKED:
                self.diag("E047", f"{text}: a frame's type is packed, not {t['kind']}", text)
            else:
                rec = self.schemas.packed_record(t)
                if rec is not None and packed.MARKER in rec.items:
                    self.diag("E047", f"{text}: packed:{t['name']} holds an extension marker", text)
                    rec = None
                elif rec is not None and any(isinstance(f, packed.Field) and f.type == "text" for f in rec.items):
                    # E049 still reads the record: a text field takes no
                    # deadband either.
                    self.diag("E047", f"{text}: packed:{t['name']} holds a text field", text)
                    has_text = True
        e049 = 0
        if rec is not None and isinstance(deadband, dict):
            for name in deadband:
                f = rec.field(name)
                if f is None or f.type not in ("int", "fixed", "counter"):
                    e049 += 1
                    self.diag("E049", f"{text}: deadband {name}: no int, fixed or counter field of "
                                      f"{rec.name}", text)
        # E050: the timing a frame cannot keep (timing.v1 §2.3).
        ann = {}
        ann.update(self.defaults.get("annotations", {}))
        ann.update((self.defaults.get("stream") or {}).get("annotations", {}))
        ann.update(spec.get("annotations", {}))
        # Core 0.85 (F-452): "It reads the timing.* values as timing.v1 §2.2
        # reads a declaration. Where one of them does not read, the
        # declaration is invalid. E050 then reads none of its values".
        read = {k: timing.value_ms(ann[k]) for k in timing.KEYS if k in ann}
        if any(v is None for v in read.values()):
            read = {}
        deadline, period = read.get(timing.DEADLINE), read.get(timing.PERIOD)
        span = records * step if records_ok and step_ok and "step_ms" in table and records > 1 else None
        has_step = "step_ms" in table
        if deadline is not None and span is not None and deadline < span:
            self.diag("E050", f"{text}: timing.deadline_ms {deadline} below the span {span}", text)
        if deadline is not None:
            interval = span if has_step else period
            for name, d in good_db.items():
                if has_step and span is None:
                    continue  # the step is E048's: no interval to read
                if interval is None or d.max_records * interval > deadline:
                    self.diag("E050", f"{text}: deadband {name}: {d.max_records} × the interval "
                                      f"{interval} past the deadline {deadline}", text)
        if read.get(timing.LIFESPAN) is not None:
            self.diag("E050", f"{text}: timing.lifespan_ms on a frame resource", text)
        # W108 (core 0.87): "a frame resource whose interval (§7.7) is above
        # half its freshness.ttl_s"; "W108 waits for E048's none too. It
        # reads the horizon as freshness.v1 §2.1 reads one, and an unstated
        # interval gives none." The interval is the span with a step, else
        # the timing.period_ms read with the declaration above (none of an
        # invalid one, as E050 reads it).
        if n == 0:
            from . import freshness

            interval = span if has_step else period
            h = freshness.horizon("stream", ann)
            if interval is not None and h.horizon == "within" and 2 * interval > h.ttl_s * 1000:
                self.diag("W108", f"{text}: an interval of {interval} ms above half the horizon of {h.ttl_s} s, "
                                  "so its owner, which puts a frame at least every ttl/2, cannot keep it", text)
        if n == 0 and e049 == 0 and rec is not None and not has_text and len(good_db) == len(deadband or {}):
            self.frames[text] = frame.declaration(table)

    def request_fields(self, req: dict[str, Any]) -> list[str]:
        if req["kind"] == JSON:
            hit = self.schemas.json_definition(req)
            if hit is None:
                return []
            art, node = hit
            if isinstance(node, dict) and "$ref" in node:
                target = self.schemas.resolve_ref(art, node["$ref"])
                node = target[1] if target else {}
            props = node.get("properties", {}) if isinstance(node, dict) else {}
            return list(props) if isinstance(props, dict) else []
        if req["kind"] == "protobuf":
            return self.schemas.proto_fields(req)
        return []

    def check_shapes(self) -> None:
        """E021: two templates under one kind token with the same shape; once
        per template after the first of its shape (§2.2, §9.2)."""
        seen: set[tuple[str, str]] = set()
        for text, tpl in self.parsed.items():
            key = (self.tokens[text], tpl.shape)
            if key in seen:
                self.diag("E021", f"{text}: shape {tpl.shape!r} already taken under {key[0]}", text,
                          table_wide=True)
            seen.add(key)

    def check_second_epochs(self, resources: dict[str, Any]) -> None:
        """E022, second condition, over the raw resources table: once per
        ``epoch`` template after the first (§8.1, §9.2)."""
        with_epoch = sorted(t for t, s in resources.items() if "epoch" in s)
        for t in with_epoch[1:]:
            self.diag("E022", f"{t}: a second template declares epoch", t, table_wide=True)

    def check_requirement(self, role: str, req: dict[str, Any]) -> None:
        """E030 (§3.1, §9.2), and the requirement's annotations (E020/W105)."""
        if IDENT.fullmatch(role) is None:
            self.diag("E030", f"requires.{role}: role name")
        if not is_interface_id(req["interface"]):
            self.diag("E030", f"requires.{role}: interface {req['interface']!r}")
        res = req.get("resources")
        if res is not None:
            if res == []:
                self.diag("E030", f"requires.{role}: resources = []")
            for r in res:
                try:
                    parse_template(r)
                except TemplateError:
                    self.diag("E030", f"requires.{role}: {r!r} is not a template")
        self.check_annotations(req.get("annotations", {}), f"requires.{role}")

    def check_overlaps(self, resources: dict[str, Any]) -> None:
        """W101: two resolved resources under one token whose templates
        overlap, with different types; per pair, over resources without
        errors (§9.2 cascade 4)."""
        bad = {d.resource for d in self.c.diagnostics
               if d.is_error and d.resource and not d.table_wide}
        ok = [t for t in self.parsed if t not in bad]

        def types_of(t: str) -> Any:
            r = self.c.types.get(t, {})
            if resources[t]["kind"] == "operation":
                return (r.get("request"), r.get("response"))
            return r.get("type")

        for i, a in enumerate(ok):
            for b in ok[i + 1:]:
                if self.tokens[a] != self.tokens[b]:
                    continue
                if overlap(self.parsed[a], self.parsed[b]) and types_of(a) != types_of(b):
                    self.diag("W101", f"{a!r} and {b!r} overlap with different types", a)

    # -- §9.3 / §9.5: resolution and the canonical form ----------------------

    def canonical_resource(self, text: str, spec: dict[str, Any]) -> dict[str, Any]:
        kind = spec["kind"]
        token = self.tokens[text]
        types = self.c.types[text]
        dep = spec.get("deprecated")
        ann: dict[str, Any] = {}
        ann.update(self.defaults.get("annotations", {}))
        ann.update((self.defaults.get(kind) or {}).get("annotations", {}))
        ann.update(spec.get("annotations", {}))
        out: dict[str, Any] = {
            "token": token,
            "template": text,
            "kind": kind,
            "params": dict(spec.get("params", {})),
            "cardinality": resolve_cardinality(spec.get("cardinality")),
            "epoch": spec.get("epoch"),
            "optional": spec.get("optional", False),
            "gate": sorted(set(_gates(spec.get("gate")))),
            "deprecated": None if dep is None else {
                "since": dep["since"],
                "replaced_by": dep.get("replaced_by"),
                "reason": dep.get("reason"),
            },
            "annotations": ann,
        }
        if kind == "operation":
            json_any = any(types.get(f, {}).get("kind") == JSON
                           for f in ("request", "response", "error", "summary"))
            out.update({
                "request": types["request"],
                "response": types["response"],
                "error": types.get("error"),
                "summary": types.get("summary"),
                "encoding": self.resolved(kind, spec, "encoding", "json") if json_any else None,
            })
            for f, builtin in OP_DEFAULTS.items():
                out[f] = self.resolved(kind, spec, f, builtin)
            # core §9.5 (0.122): "An expiring operation (§5.1) adds
            # `expires_ms`, and no other resource has the member".
            if "expires_ms" in spec:
                out["expires_ms"] = spec["expires_ms"]
            return out
        qos = QOS_DEFAULTS[token]
        is_json = types["type"]["kind"] == JSON
        att = types.get("attachment")
        att_json = att is not None and att["kind"] == JSON
        history = None
        if token in ("stream", "state"):
            history = _history(self.resolved(kind, spec, "history", None))
        rate = spec.get("rate") if kind == "event" else None
        retention_s = None
        if kind == "event":
            m = _RETENTION.fullmatch(spec["retention"])
            assert m is not None
            retention_s = int(m.group(1)) * _RETENTION_UNIT[m.group(2)]
        out.update({
            "type": types["type"],
            "attachment": att,
            "encoding": self.resolved(kind, spec, "encoding", "json") if is_json else None,
            "attachment_encoding": (self.resolved(kind, spec, "attachment_encoding", "json")
                                    if att_json else None),
            "reliability": self.resolved(kind, spec, "reliability", qos["reliability"]),
            "congestion": self.resolved(kind, spec, "congestion", qos["congestion"]),
            "priority": self.resolved(kind, spec, "priority", qos["priority"]),
            "express": self.resolved(kind, spec, "express", qos["express"]),
            "history": history,
            "rate": rate,
            "retention_s": retention_s,
        })
        # core §9.5 (0.83): "A frame resource adds frame, and no other
        # resource has the member".
        if text in self.frames:
            out["frame"] = self.frames[text].canonical()
        return out

    def canonicalize(self, doc: dict[str, Any]) -> None:
        resources = [self.canonical_resource(t, s) for t, s in doc.get("resources", {}).items()]
        resources.sort(key=lambda r: (r["token"], r["template"]))
        uses = sorted({(u.name, u.major) for u in self.uses})
        requires = {}
        for role, req in doc.get("requires", {}).items():
            res = req.get("resources")
            requires[role] = {
                "interface": req["interface"],
                "resources": None if res is None else sorted(set(res)),
                "cardinality": req.get("cardinality", "one"),
                "optional": req.get("optional", False),
                "annotations": dict(req.get("annotations", {})),
            }
        # §9.6 (0.5): "Two listed JSON Schema files with identical bytes have
        # one id, so the canonical form lists it once, under the name of the
        # last of them in [schemas] order."
        by_id = {}
        for a in self.schemas.artifacts():
            by_id[a.id] = a
        arts = sorted(by_id.values(), key=lambda a: a.id or "")
        canonical = {
            "format": FORMAT,
            "interface": self.c.interface,
            "uses": [f"{n}.v{m}" for n, m in uses],
            "schemas": [{"id": a.id, "kind": a.kind, "name": a.name} for a in arts],
            "resources": resources,
            "requires": requires,
        }
        # core §9.5 (0.137): `annotations`, "the contract's own annotations
        # (§9.1), as written. Present only when the contract writes at least
        # one", and then the format is `zk2-contract/draft-2`.
        if self.own:
            canonical["format"] = FORMAT_ANNOTATED
            canonical["annotations"] = dict(self.own)
        # §9.5 restrictions: E027 / E028, per value, only when no other error.
        ascii_bad, int_bad = jcs.restriction_violations(canonical)
        for _ in range(ascii_bad):
            self.diag("E027", "a string outside printable ASCII in the canonical form")
        for _ in range(int_bad):
            self.diag("E028", "an integer outside ±(2^53−1) in the canonical form")
        if ascii_bad or int_bad:
            return
        try:
            data = jcs.dumps(canonical)
        except Exception as e:  # noqa: BLE001 - a float JCS cannot write (nan, inf)
            self.diag("E028", f"the canonical form has no JCS bytes: {e}")
            return
        self.c.canonical = canonical
        self.c.canonical_bytes = data
        self.c.fingerprint = jcs.sha256_id(data)


def load_contract(path: str | Path, *, check_file_name: bool = False,
                  spec_dir: Path | None = None, text: str | None = None) -> Contract:
    """Load one contract file and run every per-file lint (§9.1–§9.5).

    ``check_file_name`` enables W107; the fixtures load without it. With
    ``text``, the contract is that text, as if it were the file ``path``
    (schema paths resolve from ``path``'s directory): the compat wrappers of
    ``compat/README.md`` load this way.
    """
    return _Loader(Path(path), check_file_name, spec_dir, text).run()


#: The five TOML 1.1-only constructs §9.1 lists (0.4), one probe each.
_TOML_1_1_PROBES = (
    "a = { b = 1,\n c = 2 }",   # a newline inside an inline table
    "a = { b = 1, }",           # a trailing comma inside an inline table
    'a = "\\e"',              # the \e escape
    'a = "\\x41"',            # the \xHH escape
    "a = 07:32",                # a time without seconds
)


def _require_toml_1_0_reader() -> None:
    """zk2py's E000 for TOML 1.1-only syntax is tomllib refusing it. A
    tomllib that reads TOML 1.1 would silently accept those contracts, so
    refuse to run instead: §9.1 (0.5) lets a reader parse later TOML only
    "provided it reports these as E000"."""
    global _READER_CHECKED
    if _READER_CHECKED:
        return
    for probe in _TOML_1_1_PROBES:
        try:
            tomllib.loads(probe)
        except tomllib.TOMLDecodeError:
            continue
        raise RuntimeError(f"this tomllib accepts TOML 1.1 ({probe!r}); zk2py needs a TOML 1.0 reader")
    _READER_CHECKED = True


_READER_CHECKED = False
