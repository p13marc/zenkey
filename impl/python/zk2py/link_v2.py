"""``link.v2``, text 0.1 to 0.18 (``spec/profiles/link/v2.md``, draft,
written against core 0.77 to 0.100; #988 L1 to L4, #1098, #1106, #1107, #1108): a constrained face, and the
transport it runs. Read cold by zk2py in round 96 (#609).

It restates ``link.v1`` by reference (§0), and :mod:`zk2py.link` keeps those
rules. This module holds what the text adds:
- **the policy** (§2.1, §2.4): :func:`parse_policy` reads a policy with
  ``profile = "link.v2"``, its ``binding``, ``catalog``, ``[transport]`` and
  each face's ``loss_ppm``, ``arq`` and ``reply_timeout_ms``, and every
  finding, ``link.v1``'s codes and the eight this text adds; a policy with no
  ``profile`` is read by :func:`zk2py.link.parse_policy`, finding for finding;
- **the plan** (§2.18): :func:`plan`, ``link.v1``'s per face with its
  ``reply_timeout_ms``, beside the binding, the catalog id and the
  transport; :func:`narrowed`, ``link.v1`` §2.4's narrowing over the
  binding's list;
- **the transport block** (§2.18) and **its checks** (§2.19):
  :func:`emit` and :func:`check_transport`.

**Text 0.3** (#988 L3; round 99), the contract side and frames per face:
- a face's ``frames`` and ``horizon_s`` (§2.1), each entry checked alone
  (:func:`frame_name`);
- the plan's reading of each face (:class:`FaceReading`, handed to
  :func:`zk2py.link.plan_face`): an unlisted frame and a timed stream
  denied (§2.7, §2.8), a listed frame's cadence its ``every_s``, and the
  warnings ``not_packed``, ``timed_downsampled``, ``horizon_under_face``,
  ``block_over_batch`` and ``keep_alive_not_suppressed``; across the faces,
  ``frame_unlisted``, and the refusals ``packed_required`` (§2.17),
  ``frame_unknown``, ``keyframe_unreachable`` (§2.7) and, given the far
  side's catalog, ``catalog_missing`` (§2.18);
- ``v2/exposure.json``'s one resource (:func:`exposure`).

**Text 0.4** (#988 L4) adds §2.20 and §2.21, which point at core §8.1 and
§8.5: :mod:`zk2py.far_side` reads them.

**Text 0.12** (#1098; round 108), a face's ``events`` (§2.1, §2.7): read as
one value (:func:`event_name`), only with ``expose = "link"``; on a face
with ``events``, :meth:`FaceReading.denies` lets an event resource of a
listed interface cross only when the face lists it and its contract exposes
it ``link``, the rest denied by name by ``link.v1``'s carve-out; an entry
naming no event resource is ``event_unknown``. A link.v1 policy's
``events`` is :mod:`zk2py.link`'s ``unknown_field``.

**Text 0.13** (#1106; round 109), a face router stamps nothing (§2.18,
§2.19): :func:`emit` writes ``timestamping: { enabled: { router: false,
peer: false } }`` after the eight keys, :func:`block` nests it beside the
``transport`` and ``routing`` objects, and :func:`far_block` is the same
three for the far end; :func:`check_transport` reads the router's ``mode``
(``router`` where none is stated, as zenohd runs) and its
``timestamping/enabled`` (:func:`stamps`), and warns ``face_timestamping``
at ``timestamping``. :func:`read_config` reads a router's configuration
file as the fixture's ``router`` states it. Text 0.14 is editorial.

**Text 0.15** (#1107; round 110), the end that opens (§2.1, §2.5, §2.18,
§2.19): a face's ``opens``, ``"far"`` where it states none, ``"near"`` only
on a ``south-region`` face; :func:`plan` given ``users``, the principals the
deployment binds by a user name, refuses a face the near router opens whose
far principal is one of them (``near_opens_user``); :func:`far_block` given
them names the far principal the faces other than device faces share, as
``transport.auth.usrpwd.user``, beside placeholders; :func:`stamps` reads a
``null`` as left out. Text 0.16 is editorial: the block is three objects,
merged key by key, the block's value kept (:func:`merge`).

**Text 0.18** (round 112), a ``null`` among the eight keys (§2.19): at
``routing/interests/timeout`` it is left out, read at the binding's default
(:data:`NULL_LEFT_OUT`); at each of the seven others it is no value zenoh
runs, ``transport_differs``, and ``wait_under_lease`` skips it.

**Text 0.17** (#1108; round 110), §2.16's keep-alives beside data as
zenoh's timer counts them: :func:`keep_alives_a_gap`, the bounds of what
an end sends between two batches a cadence apart, :func:`keep_alives`, the
timer over a schedule of batches, and ``keep_alive_not_suppressed`` at the
interval or above it (``>=``, where it was ``>``).

The fixtures are ``conformance/v2/`` (``lints.json``, ``plan.json``,
``exposure.json``, ``transport.json``).
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

from . import link
from .lexical import is_plain_chunk

PROFILE = "link.v2"
#: §2.4: each binding's closed list of link protocols, in its order.
#: ``zenoh-1.10.2`` (link.v2 0.25) is "the same nine, in the same order"
#: as ``zenoh-1.10.1``, and refuses ``unixsock-dgram`` as it does.
BINDINGS = {
    "zenoh-1.10.1": list(link.LINK_PROTOCOL_ORDER),
    "zenoh-1.10.2": list(link.LINK_PROTOCOL_ORDER),
    "zm-1.10.2-r1": ["tcp", "udp", "tls", "quic", "serial", "unixpipe", "unixsock-stream", "unixsock-dgram",
                     "vsock", "ws"],
    # link.v2 0.34 (#1219): "the nine of `zenoh-1.10.2`, in its order".
    "zm-1.10.2-r3": list(link.LINK_PROTOCOL_ORDER),
    # link.v2 0.49 (#1332): "the fork with `keep_last` (§2.24): the same
    # nine, in the same order".
    "zm-1.10.2-r10": list(link.LINK_PROTOCOL_ORDER),
}
#: §2.4 (link.v2 0.49, #1332): "`keep_last` is the fork's, from
#: `zm-1.10.2-r10`". Each binding answers, so a new one has to.
KEEPS_LAST = {"zenoh-1.10.1": False, "zenoh-1.10.2": False, "zm-1.10.2-r1": False, "zm-1.10.2-r3": False,
              "zm-1.10.2-r10": True}
#: §2.4 (link.v2 0.31, 0.34): ``zm-1.10.2-r<n>``, ``n`` a decimal from 1 with
#: no leading zero, names a release of the fork. One the text does not list
#: "reads as the last release at or before it that this text lists".
FORK_RELEASE = "zm-1.10.2-r"
#: The releases §2.4 lists, in order.
FORK_LISTED = (1, 3, 10)


def binding_of(name: Any) -> Any:
    """The binding a policy's ``binding`` names: the name itself, or a
    release of the fork the text does not list as the last one it lists at
    or before it (§2.4); anything else as given."""
    if type(name) is str and name not in BINDINGS and name.startswith(FORK_RELEASE):
        n = name[len(FORK_RELEASE):]
        if n.isascii() and n.isdigit() and not n.startswith("0"):
            return FORK_RELEASE + str(max(r for r in FORK_LISTED if r <= int(n)))
    return name


U32_MAX = link.U32_MAX
#: §2.1's ``[transport]``: key -> (zenoh's configuration key, required,
#: the default where optional), in the table's order.
TRANSPORT = {
    "lease_ms": ("transport/link/tx/lease", True, None),
    "keep_alive": ("transport/link/tx/keep_alive", True, None),
    "wait_before_close_ms": ("transport/link/tx/queue/congestion_control/block/wait_before_close", True, None),
    "sequence": ("transport/link/tx/sequence_number_resolution", True, None),
    "batch_bytes": ("transport/link/tx/batch_size", False, 65535),
    "open_timeout_ms": ("transport/unicast/open_timeout", False, 10_000),
    "accept_timeout_ms": ("transport/unicast/accept_timeout", False, 10_000),
    "interests_timeout_ms": ("routing/interests/timeout", False, 10_000),
}
SEQUENCES = ("8bit", "16bit", "32bit", "64bit")
#: §2.16: "That window is 64 frames at 8bit, 8,192 at 16bit, 2^27 at 32bit
#: and 2^31 at 64bit".
WINDOW = {"8bit": 64, "16bit": 8192, "32bit": 2**27, "64bit": 2**31}
#: §2.19's table: what a configuration omits, read at the binding's default
#: (wait_before_close in µs). ``zenoh-1.10.2``'s column is ``zenoh-1.10.1``'s,
#: its 5 s ``wait_before_close`` included: the fork's 10 s is "the fork's own
#: change, not 1.10.2's default" (§2.4, link.v2 0.25).
DEFAULTS = {
    "zenoh-1.10.1": {"lease_ms": 10_000, "keep_alive": 4, "wait_before_close_ms": 5_000_000, "sequence": "32bit",
                     "batch_bytes": 65535, "open_timeout_ms": 10_000, "accept_timeout_ms": 10_000,
                     "interests_timeout_ms": 10_000},
    "zenoh-1.10.2": {"lease_ms": 10_000, "keep_alive": 4, "wait_before_close_ms": 5_000_000, "sequence": "32bit",
                     "batch_bytes": 65535, "open_timeout_ms": 10_000, "accept_timeout_ms": 10_000,
                     "interests_timeout_ms": 10_000},
    "zm-1.10.2-r1": {"lease_ms": 10_000, "keep_alive": 4, "wait_before_close_ms": 10_000_000, "sequence": "32bit",
                     "batch_bytes": 65535, "open_timeout_ms": 10_000, "accept_timeout_ms": 10_000,
                     "interests_timeout_ms": 10_000},
    # link.v2 0.34 (#1219): r3's column is `zenoh-1.10.2`'s, its 5 s included.
    "zm-1.10.2-r3": {"lease_ms": 10_000, "keep_alive": 4, "wait_before_close_ms": 5_000_000, "sequence": "32bit",
                     "batch_bytes": 65535, "open_timeout_ms": 10_000, "accept_timeout_ms": 10_000,
                     "interests_timeout_ms": 10_000},
    # link.v2 0.49 (#1332): r10's column is r3's.
    "zm-1.10.2-r10": {"lease_ms": 10_000, "keep_alive": 4, "wait_before_close_ms": 5_000_000, "sequence": "32bit",
                      "batch_bytes": 65535, "open_timeout_ms": 10_000, "accept_timeout_ms": 10_000,
                      "interests_timeout_ms": 10_000},
}
FACE_KEYS = ("far", "attach", "region", "select", "class", "expose", "interval_s", "max_outage_s", "link_bps",
             "loss_ppm", "arq", "reply_timeout_ms", "frames", "events", "horizon_s", "devices", "owners",
             "opens", "clocks_agree", "refuse_calls", "refuse_calls_out", "local")
#: §2.1 (0.15): ``opens``'s two values, and its default.
OPENS = ("far", "near")
#: §2.1 (0.3): an entry of ``frames``'s own keys.
FRAME_KEYS = ("every_s", "keyframe_s")
MOVED = ("lease_ms", "batch_bytes")


def _int_in(v: Any, lo: int, hi: int) -> bool:
    return type(v) is int and lo <= v <= hi


@dataclass
class FaceV2:
    face: link.Face
    loss_ppm: int
    arq: bool
    reply_timeout_ms: int
    #: §2.7 (0.3): the frame resource each entry names,
    #: ``<iface>/stream/<template>``, to ``{every_s, keyframe_s}``
    #: (``keyframe_s`` absent where the entry states none); None for a face
    #: with no ``frames``. An empty ``frames`` lists no frame: a face *with*
    #: ``frames``, which lets no frame cross (zk2py's reading, F-465).
    frames: dict[str, dict[str, int]] | None = None
    #: §2.12 (0.3): the shortest horizon the face affords, or None.
    horizon_s: int | None = None
    #: §2.5 (0.7): a device face's devices, ``<system>/<service>``; None on
    #: any other face.
    devices: list[str] | None = None
    #: §2.7 (0.12, #1098): the event resource each entry names,
    #: ``<iface>/events/<template>``; None for a face with no ``events``,
    #: which keeps link.v1's rule. An empty ``events`` lists none.
    events: list[str] | None = None
    #: §2.1, §2.5 (0.15, #1107): which end opens the face's links, ``"far"``
    #: where the face states none.
    opens: str = "far"
    #: §2.1, §2.22 (0.33, #1213): "The deployment's word that the clocks
    #: across the face agree within the delta"; "An absent clocks_agree is
    #: false."
    clocks_agree: bool = False
    #: §2.1, §2.9 (0.35): the calls the near router refuses when they arrive
    #: across the face: None where the face states none, ``"all"``, or the
    #: entries ``<iface>/<path>``.
    refuse_calls: Any = None
    #: §2.22 (0.36, #1218): whether the face states ``clocks_agree`` at all,
    #: ``true`` or ``false``: "A face that states it false has said its
    #: word, and draws none."
    clocks_stated: bool = False
    #: §2.5 (0.40, #1230): a ``south-region`` face's far owners,
    #: ``<system>/<service>``, "read as devices are"; None where it lists
    #: none, and on any other face.
    owners: list[str] | None = None
    #: §2.1 (0.43): the same value, for the calls that leave over the face.
    refuse_calls_out: Any = None
    #: §2.1, §2.24 (0.44): the deployment's own keys: ``{"deny": [..],
    #: "limit": {key: interval_s}, "keep_last": {key, ..}}``, the first two
    #: sorted by their bytes, the third the limits that state ``keep_last``
    #: true (0.49); None where the face states none.
    local: dict[str, Any] | None = None


@dataclass
class PolicyV2:
    """A link.v2 policy read without an error (``v1`` set for a policy with no
    ``profile``, read by ``link.v1``)."""

    system: str
    services: list[str]
    binding: str
    catalog: str | None
    transport: dict[str, Any] | None
    faces: list[FaceV2]
    findings: list[dict[str, Any]] = field(default_factory=list)
    v1: link.Policy | None = None
    #: §2.23 (0.38): the trunk's link protocols, where the policy states a
    #: ``[trunk]``.
    trunk: list[str] | None = None

    def as_v1(self) -> link.Policy:
        """``link.v1``'s policy over the same faces, each face's batch and
        lease the transport's (§0: "a face's batch_bytes and lease_ms are
        [transport]'s")."""
        return self.v1 or link.Policy(self.system, self.services, [f.face for f in self.faces], self.findings)


def parse_policy(text: str) -> tuple[PolicyV2 | None, list[dict[str, Any]]]:
    """§2.1: the policy when it holds no error, and every finding, sorted as
    ``link.v1`` §2.1 sorts them."""
    doc = link._toml(text)
    if doc is None:
        return None, [link.finding("toml", None, "")]
    if "profile" not in doc:
        # "A policy with no profile is a link.v1 policy. A reader of this text
        # MUST read it as link.v1 §2.1 says, finding for finding."
        p, out = link.parse_policy(text)
        if p is None:
            return None, out
        return PolicyV2(p.system, p.services, "zenoh-1.10.1", None, None,
                        [FaceV2(f, 0, True, 0) for f in p.faces], out, v1=p), out
    out: list[dict[str, Any]] = []
    for k in doc:
        if k not in ("profile", "system", "services", "binding", "catalog", "transport", "trunk", "face"):
            out.append(link.finding("unknown_field", None, k))
    if doc["profile"] != PROFILE:
        out.append(link.finding("bad_value", None, "profile"))
    system, services = doc.get("system"), doc.get("services")
    if "system" not in doc:
        out.append(link.finding("missing_field", None, "system"))
    elif type(system) is not str or not is_plain_chunk(system):
        out.append(link.finding("bad_value", None, "system"))
    if "services" not in doc:
        out.append(link.finding("missing_field", None, "services"))
    elif type(services) is not list or any(type(s) is not str or not is_plain_chunk(s) for s in services) \
            or len(set(services)) != len(services):
        out.append(link.finding("bad_value", None, "services"))
    binding = binding_of(doc.get("binding"))
    if "binding" not in doc:
        out.append(link.finding("missing_field", None, "binding"))
    elif binding not in BINDINGS:
        out.append(link.finding("bad_value", None, "binding"))
    protocols_of = BINDINGS.get(binding) if type(binding) is str else None
    catalog = doc.get("catalog")
    if "catalog" in doc and not (type(catalog) is str and len(catalog) == 8
                                 and all(c in "0123456789abcdef" for c in catalog)):
        out.append(link.finding("bad_value", None, "catalog"))
    transport = _transport(doc, out)
    trunk = _trunk(doc["trunk"], protocols_of, out) if "trunk" in doc else None
    faces: list[FaceV2] = []
    good: dict[str, list[str]] = {}
    if "face" not in doc:
        out.append(link.finding("missing_field", None, "face"))
    elif type(doc["face"]) is not dict or not doc["face"]:
        out.append(link.finding("bad_value", None, "face"))
    else:
        for name, body in doc["face"].items():
            if not is_plain_chunk(name) or type(body) is not dict:
                out.append(link.finding("bad_value", name, ""))
                continue
            f, protos = _face(name, body, protocols_of, transport, out, "trunk" in doc,
                              KEEPS_LAST.get(binding) if type(binding) is str else None)
            if protos is not None:
                good[name] = protos
            if f is not None:
                faces.append(f)
    out += link.far_of_two_faces(doc.get("face"), lambda v: [e["principal"] for e in _far_list(v, None) or []])
    out += _device_listed(doc)
    names = sorted(good)
    for i, a in enumerate(names):
        for b in names[i + 1:]:
            if set(good[a]) & set(good[b]):
                out += [link.finding("shared_protocol", a, "select.link_protocols"),
                        link.finding("shared_protocol", b, "select.link_protocols")]
    if "trunk" in doc and type(doc.get("face")) is dict:
        # §2.23 (0.38): "A policy with a [trunk] and more than one face is
        # trunk_faces"; "A link protocol of the trunk's that a face selects
        # is trunk_on_face", each whatever else the policy holds.
        if len(doc["face"]) > 1:
            out.append(link.finding("trunk_faces", None, "trunk"))
        selected = set()
        for body in doc["face"].values():
            lp = body.get("select", {}).get("link_protocols") if type(body) is dict \
                and type(body.get("select")) is dict else None
            if type(lp) is list and lp and all(type(p) is str for p in lp) and len(set(lp)) == len(lp):
                selected |= set(lp)
        if trunk is not None and selected & set(trunk):
            out.append(link.finding("trunk_on_face", None, "trunk.select.link_protocols"))
    if type(doc.get("face")) is dict:
        # §2.5 (0.38): "A router is in one region. Where the `north-region`
        # faces of a policy name more than one, each of them is `bad_value`
        # at `region`."
        north = [(name, body["region"]) for name, body in doc["face"].items()
                 if type(body) is dict and body.get("attach") == "north-region"
                 and type(body.get("region")) is str and _region_ok(body["region"])]
        if len({r for _, r in north}) > 1:
            out += [link.finding("bad_value", name, "region") for name, _ in north]
    out = link.sort_findings(out)
    if any(f["severity"] == "error" for f in out):
        return None, out
    full = {k: transport[k] for k in TRANSPORT} if transport is not None else None
    return PolicyV2(system, list(services), binding, catalog, full,
                    sorted(faces, key=lambda f: link._bytes(f.face.name)), out, trunk=trunk), out


def _trunk(trunk: Any, protocols_of: list[str] | None, out: list[dict[str, Any]]) -> list[str] | None:
    """§2.1 (0.38): "[trunk] is a table whose one key is select, a table
    whose one key is link_protocols, read as a face's." Its link protocols
    when it is one; each fault at its own key, with no face."""
    def bad(at: str, code: str = "bad_value") -> None:
        out.append(link.finding(code, None, at))

    if type(trunk) is not dict:
        bad("trunk")
        return None
    for k in trunk:
        if k != "select":
            bad(f"trunk.{k}", "unknown_field")
    if "select" not in trunk:
        bad("trunk.select", "missing_field")
        return None
    sel = trunk["select"]
    if type(sel) is not dict:
        bad("trunk.select")
        return None
    for k in sel:
        if k == "interfaces":
            bad("trunk.select.interfaces", "select_interfaces")
        elif k != "link_protocols":
            bad(f"trunk.select.{k}", "unknown_field")
    at = "trunk.select.link_protocols"
    lp = sel.get("link_protocols")
    if "link_protocols" not in sel:
        bad(at, "missing_field")
    elif type(lp) is not list or not lp or any(type(p) is not str for p in lp) or len(set(lp)) != len(lp):
        bad(at)
    elif protocols_of is not None and any(p not in protocols_of for p in lp):
        bad(at, "unknown_protocol")
    else:
        return list(lp)
    return None


def _device_listed(doc: dict[str, Any]) -> list[dict[str, Any]]:
    """§2.1 (0.7; 0.40): ``device_listed``, "A device or far owner the
    policy lists elsewhere: among services, as <system>/<service>, or in
    another face's devices or owners. Each face listing it has the finding.
    at is the key that lists it there." Read over the device faces whose
    ``devices`` is a list of strings, and the south-region faces whose
    ``owners`` is one."""
    faces = doc.get("face") if isinstance(doc.get("face"), dict) else {}
    system, services = doc.get("system"), doc.get("services")
    as_service = {f"{system}/{x}" for x in services} if isinstance(services, list) and isinstance(system, str) \
        and all(isinstance(x, str) for x in services) else set()
    lists: dict[str, set[str]] = {}
    keys: dict[str, str] = {}
    for name, body in faces.items():
        attach = body.get("attach") if isinstance(body, dict) else None
        key = {"device": "devices", "south-region": "owners"}.get(attach) if isinstance(attach, str) else None
        if key is not None and isinstance(body.get("far"), list):
            # 0.46: "device_listed is at far there, the key that lists the
            # owner."
            listed = _far_list(body["far"], None)
            if listed is not None:
                lists[name], keys[name] = {d for e in listed for d in e.get(key, [])}, "far"
            continue
        if key is not None and isinstance(body.get(key), list):
            lists[name], keys[name] = {d for d in body[key] if isinstance(d, str)}, key
    out = []
    for name, devs in lists.items():
        others = set().union(*(v for k, v in lists.items() if k != name)) if len(lists) > 1 else set()
        if devs & (as_service | others):
            out.append(link.finding("device_listed", name, keys[name]))
    return out


def _transport(doc: dict[str, Any], out: list[dict[str, Any]]) -> dict[str, Any] | None:
    """``[transport]``, each key checked alone: the valid keys' values, the
    optional ones absent at their defaults, or None with no table."""
    if "transport" not in doc:
        out.append(link.finding("transport_missing", None, "transport"))
        return None
    t = doc["transport"]
    if type(t) is not dict:
        out.append(link.finding("bad_value", None, "transport"))
        return None
    got: dict[str, Any] = {}
    for k in t:
        if k not in TRANSPORT:
            out.append(link.finding("unknown_field", None, f"transport.{k}"))
    bounds = {"lease_ms": U32_MAX, "keep_alive": 255, "wait_before_close_ms": U32_MAX, "batch_bytes": 65535,
              "open_timeout_ms": U32_MAX, "accept_timeout_ms": U32_MAX, "interests_timeout_ms": U32_MAX}
    for k, (_, required, default) in TRANSPORT.items():
        if k not in t:
            if required:
                out.append(link.finding("missing_field", None, f"transport.{k}"))
            else:
                got[k] = default
            continue
        v = t[k]
        ok = v in SEQUENCES if k == "sequence" else _int_in(v, 1, bounds[k])
        if not ok:
            out.append(link.finding("bad_value", None, f"transport.{k}"))
        else:
            got[k] = v
    # §2.16: "A linter reports wait_under_lease when wait_before_close_ms <
    # lease_ms, and refuses the policy."
    if "lease_ms" in got and "wait_before_close_ms" in got and got["wait_before_close_ms"] < got["lease_ms"]:
        out.append(link.finding("wait_under_lease", None, "transport.wait_before_close_ms"))
    return got


def _region_ok(region: Any) -> bool:
    return type(region) is str and 1 <= len(link._bytes(region)) <= 32


def _addresses_ok(v: Any) -> bool:
    return type(v) is list and bool(v) and all(
        type(d) is str and len(d.split("/")) == 2 and all(is_plain_chunk(c) for c in d.split("/")) for d in v) \
        and len(set(v)) == len(v)


def _far_list(v: Any, attach: str | None) -> list[dict[str, Any]] | None:
    """§2.1 (0.46) "An array far is one value": its entries, each
    ``{principal, region?, owners?, devices?}``, or None for an empty array,
    an entry of another form, or a principal, region, owner or device given
    twice. ``attach`` None checks no key against it."""
    if type(v) is not list or not v:
        return None
    regions: list[str] = []
    for e in v:
        if type(e) is not dict or type(e.get("principal")) is not str or not e["principal"]:
            return None
        allowed = {"south-region": {"region", "owners"}, "device": {"devices"},
                   None: {"region", "owners", "devices"}}.get(attach, set())
        if set(e) - {"principal"} - allowed:
            return None
        if (attach == "south-region" and "region" not in e) or (attach == "device" and "devices" not in e):
            return None
        if "region" in e:
            r = e["region"]
            if not (_region_ok(r) or (type(r) is list and r and all(map(_region_ok, r)))):
                return None
            regions += [r] if type(r) is str else r
        if any(k in e and not _addresses_ok(e[k]) for k in ("owners", "devices")):
            return None
    for given in ([e["principal"] for e in v], regions, [o for e in v for o in e.get("owners", [])],
                  [d for e in v for d in e.get("devices", [])]):
        if len(set(given)) != len(given):
            return None
    return v


def _spread(body: dict[str, Any], entries: list[dict[str, Any]]) -> dict[str, Any]:
    """A face of an array ``far`` as one of what its entries state together
    (§2.3, 0.46: "The face's attach then has every entry's regions, in that
    order, and every entry's owners or devices")."""
    out = {k: v for k, v in body.items() if k != "far"}
    names = [e["principal"] for e in entries]
    out["far"] = names[0]
    regions = [r for e in entries if "region" in e for r in ([e["region"]] if type(e["region"]) is str else e["region"])]
    if regions:
        out["region"] = regions[0] if len(regions) == 1 else regions
    for k in ("owners", "devices"):
        given = [x for e in entries for x in e.get(k, [])]
        if given:
            out[k] = given
    return out


def _face(name: str, body: dict[str, Any], protocols_of: list[str] | None, transport: dict[str, Any] | None,
          out: list[dict[str, Any]], trunk: bool = False,
          keeps: bool | None = None) -> tuple[FaceV2 | None, list[str] | None]:
    before = len(out)

    def bad(at: str, code: str = "bad_value", severity: str = "error") -> None:
        out.append(link.finding(code, name, at, severity))

    for k in body:
        if k in MOVED:
            bad(k, "moved_field")
        elif k not in FACE_KEYS:
            bad(k, "unknown_field")
    fars_of: list[str] | None = None
    if type(body.get("far")) is list:
        # 0.46: "beside an array the face's own owners and devices are each
        # bad_value, and so is its region with "south-region""; then the
        # face reads as one whose keys are the entries'.
        a = body.get("attach")
        known = a in ("client", "south-region", "device", "north-region") or (a == "router" and trunk)
        for k in ("owners", "devices", *(["region"] if a == "south-region" else [])):
            if k in body:
                bad(k)
        body = {k: v for k, v in body.items() if k not in ("owners", "devices")
                and not (k == "region" and a == "south-region")}
        entries = _far_list(body["far"], a if known else None)
        if entries is None:
            bad("far")
            # What the entries would have stated is not missing too.
            body = {**body, "far": "-", **({"region": "-"} if a == "south-region" else {}),
                    **({"devices": ["a/b"]} if a == "device" else {})}
        else:
            fars_of = [e["principal"] for e in entries]
            body = _spread(body, entries) if known else {**body, "far": fars_of[0]}
    far, attach, region = body.get("far"), body.get("attach"), body.get("region")
    if "far" not in body:
        bad("far", "missing_field")
    elif type(far) is not str or not far:
        bad("far")
    if "attach" not in body:
        bad("attach", "missing_field")
    elif attach == "router" and not trunk:
        # §2.5 (0.38): "attach = "router" in a policy with no [trunk] is
        # link.v1's router_attach."
        bad("attach", "router_attach")
    elif attach not in ("client", "south-region", "device", "north-region", "router"):
        bad("attach")
    # §2.1 (0.38): "region is a name, or with south-region a non-empty array
    # of names, none repeated. It is one value, reported once."
    several = type(region) is list and bool(region) and all(_region_ok(r) for r in region) \
        and len(set(region)) == len(region)
    if "region" in body and not (_region_ok(region) or several):
        bad("region")
    elif attach in ("south-region", "north-region") and "region" not in body:
        bad("region", "missing_field")
    elif attach in ("client", "device", "router") and "region" in body:
        # 0.7: "region with "device", as with "client"" is bad_value; 0.38:
        # with "router" too.
        bad("region")
    elif attach == "north-region" and several:
        # 0.38: "A router is in one region: an array with north-region is
        # bad_value."
        bad("region")
    # §2.1 (0.7): "devices with any attach but "device" is bad_value ... Each
    # is checked against attach only when attach is client, south-region or
    # device"; "devices is one value": empty, an entry not two plain chunks,
    # a wildcard, a repeat, each bad_value once.
    devices = body.get("devices")
    if attach == "device" and "devices" not in body:
        bad("devices", "missing_field")
    elif "devices" in body and attach in ("client", "south-region", "north-region", "router"):
        bad("devices")
    elif "devices" in body and attach == "device" and (
            type(devices) is not list or not devices or len(set(map(str, devices))) != len(devices)
            or any(type(d) is not str or len(d.split("/")) != 2 or not all(is_plain_chunk(c) for c in d.split("/"))
                   for d in devices)):
        bad("devices")
    # §2.1 (0.40, #1230): "owners is checked as devices is, at owners. It is
    # also bad_value with any attach but "south-region". It is checked
    # against attach only when attach is read."
    owners = body.get("owners")
    if "owners" in body and (
            attach in ("client", "device", "north-region") or (attach == "router" and trunk)
            or type(owners) is not list or not owners or len(set(map(str, owners))) != len(owners)
            or any(type(d) is not str or len(d.split("/")) != 2 or not all(is_plain_chunk(c) for c in d.split("/"))
                   for d in owners)):
        bad("owners")
    # §2.1 (0.15): "opens. A value other than "far" or "near" is bad_value.
    # So is "near" with attach = "client" or "device". ... It is checked
    # against attach only when attach is valid."
    opens = body.get("opens", "far")
    if "opens" in body and (type(opens) is not str or opens not in OPENS
                            or (opens == "near" and attach in ("client", "device"))):
        bad("opens")
    # §2.1 (0.33): "clocks_agree. A value that is not a boolean is
    # bad_value. It is read on any face, whatever its attach and its expose
    # ... and no finding follows from it."
    clocks_agree = body.get("clocks_agree", False)
    if type(clocks_agree) is not bool:
        bad("clocks_agree")
    # §2.1 (0.35): "refuse_calls is one value. An entry is an interface id,
    # /, and a path: one or more chunks, each a plain chunk (core §1.2) or
    # *. A string other than "all", an empty array, an entry of another form
    # and an entry repeated are each bad_value at refuse_calls, reported
    # once. It is read on any face, whatever its attach and its expose."
    # §2.1 (0.43): "refuse_calls_out takes the same value, and is checked the
    # same way at its own key."
    refuse_calls, refuse_calls_out = body.get("refuse_calls"), body.get("refuse_calls_out")
    for at in ("refuse_calls", "refuse_calls_out"):
        if at in body and not _refuse_calls_ok(body[at]):
            bad(at)
    local = _local(body["local"], bad, keeps) if "local" in body else None
    protocols: list[str] | None = None
    if "select" not in body:
        bad("select", "missing_field")
    elif type(body["select"]) is not dict:
        bad("select")
    else:
        sel = body["select"]
        for k in sel:
            if k == "interfaces":
                bad("select.interfaces", "select_interfaces")
            elif k != "link_protocols":
                bad(f"select.{k}", "unknown_field")
        lp = sel.get("link_protocols")
        if "link_protocols" not in sel:
            bad("select.link_protocols", "missing_field")
        elif type(lp) is not list or not lp or any(type(p) is not str for p in lp) or len(set(lp)) != len(lp):
            bad("select.link_protocols")
        elif protocols_of is None:
            # "a binding v2 does not name: bad_value, and the link protocols
            # are not checked against it" (lints.json)
            pass
        elif any(p not in protocols_of for p in lp):
            bad("select.link_protocols", "unknown_protocol")
        else:
            protocols = list(lp)
    if "class" not in body:
        bad("class", "missing_field")
    elif body["class"] != "constrained":
        bad("class")
    expose, interval = body.get("expose"), body.get("interval_s")
    if "expose" not in body:
        bad("expose", "missing_field")
    elif expose not in ("link", "none"):
        bad("expose")
    if "interval_s" in body and not _int_in(interval, 1, U32_MAX):
        bad("interval_s")
    elif expose == "link" and "interval_s" not in body:
        bad("interval_s", "missing_field")
    elif expose == "none" and "interval_s" in body:
        bad("interval_s")
    for k, lo, hi in (("max_outage_s", 1, U32_MAX), ("link_bps", 1, U32_MAX), ("loss_ppm", 0, 1_000_000),
                      ("reply_timeout_ms", 1, U32_MAX)):
        if k not in body:
            bad(k, "missing_field")
        elif not _int_in(body[k], lo, hi):
            bad(k)
    if "arq" not in body:
        bad("arq", "missing_field")
    elif type(body["arq"]) is not bool:
        bad("arq")
    frames = _frames(body, expose, bad)
    events = _events(body, expose, bad)
    horizon = body.get("horizon_s")
    if "horizon_s" in body and (not _int_in(horizon, 1, U32_MAX) or expose == "none"):
        # "frames and horizon_s on a face whose expose is "none" are
        # bad_value, as its interval_s is: nothing crosses there."
        bad("horizon_s")
    # The checks that read [transport], "made when the keys it reads are
    # valid, whatever else the policy holds".
    t = transport or {}
    bps = body.get("link_bps") if _int_in(body.get("link_bps"), 1, U32_MAX) else None
    loss = body.get("loss_ppm") if _int_in(body.get("loss_ppm"), 0, 1_000_000) else None
    lease, ka, batch, seq = t.get("lease_ms"), t.get("keep_alive"), t.get("batch_bytes"), t.get("sequence")
    if bps is not None and lease is not None and batch is not None and batch * 24_000 > lease * bps:
        bad("transport.batch_bytes", "batch_over_lease", "warning")          # §2.10
    # "On a face whose arq is true ... the lint reads no loss" (§2.16, #1259).
    read = 0 if loss is not None and body.get("arq") is True else loss
    if read is not None and lease is not None and ka is not None \
            and 2 * 86_400 * 1_000 * ka * read ** (ka - 1) > lease * 10 ** (6 * (ka - 1)):
        bad("transport.keep_alive", "keep_alive_flaps", "warning")           # §2.16
    if bps is not None and lease is not None and batch is not None and seq is not None \
            and WINDOW[seq] * 8 * batch * 1_000 <= lease * bps:
        bad("transport.sequence", "sequence_window", "warning")              # §2.16
    for k in ("open_timeout_ms", "accept_timeout_ms"):
        if bps is not None and t.get(k) is not None and t[k] * bps < 6_144_000:
            bad(f"transport.{k}", "open_under_handshake", "warning")         # §2.16
    rt = body.get("reply_timeout_ms")
    if bps is not None and batch is not None and _int_in(rt, 1, U32_MAX) and rt * bps < 128_000 * batch:
        bad("reply_timeout_ms", "reply_timeout_short", "warning")            # §2.1
    if body.get("arq") is False:
        bad("arq", "no_arq", "warning")                                      # §2.1
    if any(f["severity"] == "error" for f in out[before:]) or transport is None \
            or not {"lease_ms", "batch_bytes"} <= set(t):
        return None, protocols
    if fars_of is not None and len(fars_of) > 1:
        far = fars_of
    f = link.Face(name, far, attach, region, protocols or [], expose, interval if expose == "link" else None,
                  body["max_outage_s"], t["batch_bytes"], bps, t["lease_ms"])
    return FaceV2(f, loss, body["arq"], rt, frames, horizon, list(devices) if attach == "device" else None,
                  events, opens, clocks_agree, refuse_calls, "clocks_agree" in body,
                  sorted(owners, key=link._bytes) if attach == "south-region" and "owners" in body else None,
                  refuse_calls_out=refuse_calls_out, local=local), protocols


def may_be_zk2(key: str, namespace: str = "") -> bool:
    """§2.24 (0.44): "A local key is outside zk2: no key it matches begins
    with zk2, or with the namespace and then zk2." Chunk for chunk, a chunk
    of the key expression meeting its like, `**` standing for any."""
    chunks = key.split("/")
    prefix = [c for c in namespace.split("/") if c] + ["zk2"]
    for i, want in enumerate(prefix):
        if i >= len(chunks):
            return False
        if chunks[i] == "**":
            return True
        if not link._keyexpr(chunks[i]).intersects(link._keyexpr(want)):
            return False
    return True


def _local(v: Any, bad: Any, keeps: bool | None) -> dict[str, Any] | None:
    """§2.1 (0.44): "local is a table of deny, limit or both. deny is a
    non-empty array of key expressions, none repeated. limit is a non-empty
    array of tables {key, interval_s}: a concrete key, none repeated, and an
    integer from 1 to 2^32−1. Any other value is bad_value, at local,
    local.deny or local.limit, and any other key unknown_field at
    local.<key>"; §2.24: a key that can be zk2's is ``local_in_zk2`` at the
    key.

    0.49 (#1332): "An entry may also state keep_last, a boolean, false when
    left out", any other value "makes local.limit bad_value", and true
    "under a binding without the option is keep_last_unsupported, at the
    key …. It is checked only when binding is valid and limit reads":
    ``keeps`` is whether the binding has it, None where there is none."""
    if type(v) is not dict:
        bad("local")
        return None
    for k in v:
        if k not in ("deny", "limit"):
            bad(f"local.{k}", "unknown_field")
    if not {"deny", "limit"} & set(v):
        bad("local")
    is_ke = lambda k: type(k) is str and link._keyexpr(k) is not None  # noqa: E731
    out: dict[str, Any] = {"deny": [], "limit": {}, "keep_last": set()}
    if "deny" in v:
        d = v["deny"]
        if type(d) is not list or not d or not all(map(is_ke, d)) or len(set(d)) != len(d):
            bad("local.deny")
        else:
            out["deny"] = sorted(d, key=link._bytes)
    if "limit" in v:
        m = v["limit"]
        if type(m) is not list or not m or not all(
                type(e) is dict and set(e) - {"keep_last"} == {"key", "interval_s"} and is_ke(e["key"])
                and "*" not in e["key"] and type(e["interval_s"]) is int and 1 <= e["interval_s"] <= 2**32 - 1
                and type(e.get("keep_last", False)) is bool for e in m) \
                or len({e["key"] for e in m}) != len(m):
            bad("local.limit")
        else:
            out["limit"] = {e["key"]: e["interval_s"] for e in sorted(m, key=lambda e: link._bytes(e["key"]))}
            out["keep_last"] = {e["key"] for e in m if e.get("keep_last", False)}
            if keeps is False:
                for k in sorted(out["keep_last"], key=link._bytes):
                    bad(k, "keep_last_unsupported")
    for k in sorted({*out["deny"], *out["limit"]}, key=link._bytes):
        if may_be_zk2(k):
            bad(k, "local_in_zk2")
    return out


def _refuse_calls_ok(v: Any) -> bool:
    """§2.1 (0.35): ``"all"``, or a non-empty array of entries
    ``<iface>/<path>``, none repeated, each chunk of the path a plain chunk
    or ``*``."""
    from .lexical import is_interface_id, is_plain_chunk

    if type(v) is str:
        return v == "all"
    if type(v) is not list or not v or any(type(e) is not str for e in v) or len(set(v)) != len(v):
        return False
    for e in v:
        iface, sep, path = e.partition("/")
        if not sep or not is_interface_id(iface) or not all(c == "*" or is_plain_chunk(c) for c in path.split("/")):
            return False
    return True


def call_names(path: str, template: str) -> bool:
    """§2.9 (0.35): "The operations of <iface> a key of which the path can
    be, chunk for chunk: a literal chunk of the template meets its like or
    *, a parameter meets any chunk, and a rest parameter the one or more
    chunks that remain." """
    from . import templates

    chunks = path.split("/")
    segs = templates.parse_template(template).segments
    for i, seg in enumerate(segs):
        if i >= len(chunks):
            return False
        if seg.kind == templates.REST:
            return True
        if seg.kind == templates.LITERAL and chunks[i] not in ("*", seg.text):
            return False
    return len(chunks) == len(segs)


def refused_calls(f: FaceV2, listed: list[str], interfaces: dict[str, Any]) -> tuple[
        list[dict[str, Any]], list[dict[str, Any]], list[dict[str, Any]]]:
    """§2.9 (0.35, 0.43) "Calls a face refuses": the face's denies ``calls``
    and ``calls_out``, each only for its member, their ``call_unknown``
    refusals and their ``call_fans_out`` warnings, each said once. "one deny
    calls in the far principal's policy: the message query, the flow ingress,
    on the keys below, sorted by their bytes"; "one deny calls_out, after it:
    the message query, the flow egress"; ""all": the one key
    zk2/*/*/*/@op/**"; "An entry <iface>/<path>: the key
    zk2/*/*/<iface>/@op/<path>". An operation is read "as allowing fan-out
    where any revision does". The interfaces are the listed ones for
    ``refuse_calls``, and every one given for ``refuse_calls_out``."""
    denies: list[dict[str, Any]] = []
    unknown: set[str] = set()
    fan: set[str] = set()
    for i, flow, refused, among in (("calls", "ingress", f.refuse_calls, listed),
                                    ("calls_out", "egress", f.refuse_calls_out, list(interfaces))):
        if refused is None:
            continue
        # each interface's operations: template -> fans out in any revision
        ops: dict[str, dict[str, bool]] = {}
        for iface in among:
            for rev in link.revisions_of(interfaces[iface]):
                for r in rev:
                    if r["token"] == "@op":
                        mine = ops.setdefault(iface, {})
                        mine[r["template"]] = mine.get(r["template"], False) or r.get("fanout") == "allowed"
        if refused == "all":
            keys = ["zk2/*/*/*/@op/**"]
            fan |= {f"{iface}/@op/{t}" for iface, m in ops.items() for t, a in m.items() if a}
        else:
            keys = []
            for e in refused:
                iface, _, path = e.partition("/")
                named = [(t, a) for t, a in ops.get(iface, {}).items() if call_names(path, t)]
                if not named:
                    # "A generator MUST refuse an entry that names no
                    # operation of them (call_unknown)."
                    unknown.add(e)
                fan |= {f"{iface}/@op/{t}" for t, a in named if a}
                keys.append(f"zk2/*/*/{iface}/@op/{path}")
            keys = sorted(set(keys), key=link._bytes)
        denies.append({"id": i, "flows": [flow], "messages": ["query"], "key_exprs": keys})
    return denies, [link.finding("call_unknown", f.face.name, e) for e in sorted(unknown)], \
        [link.finding("call_fans_out", f.face.name, at, "warning") for at in sorted(fan)]


def _events(body: dict[str, Any], expose: Any, bad: Any) -> list[str] | None:
    """§2.1 (0.12): a face's ``events``. "events is one value. An entry that
    is not a string, or not an interface id, / and a template (core §2.2),
    and an entry repeated are each bad_value at events, reported once. An
    empty events lists no event." On a face whose ``expose`` is ``"none"`` it
    is ``bad_value``, as its ``interval_s`` is. Each entry is read as the
    event resource it names (§2.7)."""
    if "events" not in body:
        return None
    entries = body["events"]
    if type(entries) is not list or expose == "none":
        bad("events")
        return None
    names = [event_name(e) for e in entries]
    if any(n is None for n in names) or len(set(names)) != len(names):
        bad("events")
        return None
    return [n for n in names if n is not None]


def event_name(entry: Any) -> str | None:
    """§2.7 (0.12): "An entry <iface>/<template> names the event resource
    <iface>/events/<template>, its template as the contract writes it,
    parameters included." None for an entry of another form (§2.1)."""
    from . import templates
    from .lexical import is_interface_id

    if type(entry) is not str or "/" not in entry:
        return None
    iface, _, template = entry.partition("/")
    if not is_interface_id(iface) or not templates.is_template(template):
        return None
    return f"{iface}/events/{template}"


def _frames(body: dict[str, Any], expose: Any, bad: Any) -> dict[str, dict[str, int]] | None:
    """§2.1 (0.3): a face's ``frames``, each entry checked alone. "A key of
    the wrong form, or a value that is not a table, is bad_value at
    frames.<key>. Its own keys are at frames.<key>.every_s and
    frames.<key>.keyframe_s, and any other is unknown_field there." On a face
    that exposes none, ``frames`` is ``bad_value`` and its entries go
    unread."""
    if "frames" not in body:
        return None
    table = body["frames"]
    if type(table) is not dict or expose == "none":
        bad("frames")
        return None
    out: dict[str, dict[str, int]] = {}
    for key, entry in table.items():
        at = f"frames.{key}"
        name = frame_name(key)
        if name is None or type(entry) is not dict:
            # "each entry reported once" (lints.json): the key's form and
            # the value's are one bad_value.
            bad(at)
            continue
        ok = True
        for k in entry:
            if k not in FRAME_KEYS:
                bad(f"{at}.{k}", "unknown_field")
                ok = False
        if "every_s" not in entry:
            bad(f"{at}.every_s", "missing_field")
            ok = False
        elif not _int_in(entry["every_s"], 1, U32_MAX):
            bad(f"{at}.every_s")
            ok = False
        if "keyframe_s" in entry and not _int_in(entry["keyframe_s"], 1, U32_MAX):
            bad(f"{at}.keyframe_s")
            ok = False
        if ok:
            out[name] = {k: entry[k] for k in FRAME_KEYS if k in entry}
    return out


def frame_name(key: Any) -> str | None:
    """§2.1, §2.7 (0.3): "An entry of frames is keyed by an interface id, /,
    and a template with no parameter"; "An entry <iface>/<template> names the
    frame resource <iface>/stream/<template>". None for a key of another
    form."""
    from . import templates
    from .lexical import is_interface_id

    if type(key) is not str or "/" not in key:
        return None
    iface, _, template = key.partition("/")
    if not is_interface_id(iface) or not templates.is_template(template):
        return None
    if any(seg.kind != templates.LITERAL for seg in templates.parse_template(template).segments):
        return None
    return f"{iface}/stream/{template}"


# -- §2.3 the plan (0.3: §2.7, §2.8, §2.12, §2.16, §2.17, §2.18) -----------------------------

HEARTBEAT_AT = link.HEARTBEAT_IFACE + "/stream/heartbeat/"


class FaceReading:
    """link.v2's reading of one face of a link.v2 policy, given to
    :func:`zk2py.link.plan_face`: what it denies of what link.v1 lets cross,
    a listed frame's cadence, and after the plan its warnings and its
    ``frames`` member. It keeps what crossed (:attr:`crossed`,
    :attr:`beats`) for the policy's own checks (§2.7's ``frame_unlisted`` and
    ``keyframe_unreachable``, §2.18's ``catalog_missing``)."""

    def __init__(self, f: FaceV2, transport: dict[str, Any], devices_all: list[str] | None = None) -> None:
        self.f, self.transport = f, transport
        #: §2.5 (0.7): every device of the policy, listed on every face, and
        #: this face's own, whose streams it does not downsample (§2.8)
        self.devices_all = list(devices_all or [])
        #: §2.8 (0.40): "A far owner's stream is read the same way, on the
        #: face that lists it and on every other."
        self.own_devices = list(f.devices or f.owners or [])
        self.crossed: dict[str, link.Resource] = {}
        self.beats: dict[str, bool] = {}
        self.res: dict[str, list[link.Resource]] = {}

    @property
    def name(self) -> str:
        return self.f.face.name

    def listed(self, r: link.Resource) -> bool:
        return self.f.frames is None or r.name in self.f.frames

    def denies(self, r: link.Resource) -> bool:
        """§2.7: "On a face with frames, a generator MUST let a frame resource
        of a listed interface cross only when the face lists it and its
        contract exposes it link." §2.8: "A generator MUST NOT emit a
        downsampling rule for a timed stream. It denies the stream instead"
        ("The key is read, not its value"); a frame resource is never
        downsampled, so its deadline denies nothing."""
        if r.frame is not None:
            return not self.listed(r)
        if r.token == "events" and self.f.events is not None:
            # §2.7 (0.12): "On a face with events, a generator MUST let an
            # event resource of a listed interface cross only when the face
            # lists it and its contract exposes it link. The rest are denied
            # by name, as an unlisted frame is"; "An empty events, events =
            # [], lists none, and no event crosses the face."
            return r.name not in self.f.events
        return r.token in ("stream", "@stream") and r.timed

    def cadence_ms(self, r: link.Resource) -> int | None:
        """§0: "A crossing frame resource's cadence on a face is its entry's
        every_s when it is listed, and its interval otherwise (core §7.7)";
        §2.8: frame_over_interval and interval_over_horizon read it."""
        if self.f.frames is not None and r.name in self.f.frames:
            return self.f.frames[r.name]["every_s"] * 1000
        return r.frame["interval_ms"] if r.frame is not None else None

    def after(self, listed: list[str], res: dict[str, list[link.Resource]], crossing: Any,
              beats: dict[str, bool], owners: list[tuple[str, list[str]]] | None = None,
              with_heartbeat: set[str] | None = None) -> tuple[list[dict[str, Any]], dict[str, Any]]:
        """§2.3's warnings this face draws of its own, and its ``frames``
        member (§2.3: "each listed frame that crosses it, as {resource,
        every_s, keyframe_s}, sorted by name. It is absent for a face with no
        frames")."""
        face, out = self.f.face, []
        self.res, self.beats = res, dict(beats)
        self.crossed = {r.name: r for i in listed for r in res[i] if crossing(r)}

        def warn(code: str, at: str) -> None:
            out.append(link.finding(code, face.name, at, "warning"))

        for i in listed:
            for r in res[i]:
                if r.exposure() == "link" and link._reading(r.token, r.template, "link", face.expose)["reason"] \
                        == "exposed" and r.frame is None and r.token in ("stream", "@stream") and r.timed:
                    warn("timed_downsampled", r.name)                                  # §2.8
        for r in self.crossed.values():
            if not r.packed:
                warn("not_packed", r.name)                                             # §2.17
            if r.block and r.longest_put is not None and \
                    link.over_batch(r.longest_put, r, self.transport["sequence"], face):
                warn("block_over_batch", r.name)                                       # §2.16 (0.30)
            if self.f.horizon_s is not None and r.frame is not None:
                h = r.horizon()
                if h.horizon == "within" and h.ttl_s < self.f.horizon_s:
                    warn("horizon_under_face", r.name)                                 # §2.12
        cadences = [c for r in self.crossed.values() if r.frame is not None
                    for c in [self.cadence_ms(r)] if c is not None]
        # §2.22 (0.36, #1218): "the shortest horizon of what crosses it: a
        # crossing resource's, a crossing heartbeat's, or the owner
        # heartbeat's"
        horizons = [h.ttl_s for r in self.crossed.values() for h in [r.horizon()] if h.horizon == "within"]
        for i, crosses in sorted(beats.items()):
            if not crosses:
                continue
            h = heartbeat_horizon(res[i])
            if h is None:
                continue
            if self.f.horizon_s is not None and h < self.f.horizon_s:
                warn("horizon_under_face", HEARTBEAT_AT + i)                           # §2.12
            # §2.16: "each crossing heartbeat's period, half its horizon"
            cadences.append(h * 500)
            horizons.append(h)
        if any(beats.values()):
            # 0.19 §2.9 "A crossing heartbeat, wherever one is weighed":
            # "Where the link key crosses, the plan reads it as a heartbeat
            # of each listed service that implements an interface whose
            # heartbeat crosses." One finding at the key, however many
            # services draw it.
            under = over = False
            for _addr, ifs in owners or []:
                mine = [i for i in ifs if i in (with_heartbeat or set())]
                if any(beats.get(i) for i in ifs):
                    h = owner_heartbeat_horizon([res[i] for i in mine])
                    if h is not None:
                        under = under or (self.f.horizon_s is not None and h < self.f.horizon_s)
                        cadences.append(h * 500)
                        horizons.append(h)
                # §2.16: "The plan warns of a face the link key crosses when
                # a listed service's longest owner heartbeat is above
                # batch_bytes".
                longest = owner_heartbeat_longest([res[i] for i in mine])
                # 0.30: "with the allowance of a put at data and drop, the key's QoS".
                over = over or (longest is not None and
                                link.over_batch(longest, None, self.transport["sequence"], face))
            if under:
                warn("horizon_under_face", OWNER_HEARTBEAT_AT)                         # §2.9, §2.12
            if over:
                warn("block_over_batch", OWNER_HEARTBEAT_AT)                           # §2.16
        # §2.22 (0.36, #1218): "The plan warns of a face that states no
        # clocks_agree, and whose max_outage_s is above the shortest horizon
        # of what crosses it (clocks_unstated)."
        if not self.f.clocks_stated and horizons and face.max_outage_s > min(horizons):
            warn("clocks_unstated", "clocks_agree")
        # §2.16 (0.17): "The plan warns of a face whose shortest crossing
        # cadence is the keep-alive interval or above it: cadence ×
        # keep_alive ≥ lease_ms, in milliseconds". 0.3 to 0.16 read >.
        if cadences and min(cadences) * self.transport["keep_alive"] >= self.transport["lease_ms"]:
            warn("keep_alive_not_suppressed", "transport.keep_alive")                  # §2.16
        if self.f.frames is None:
            return out, {}
        rows = []
        for name in sorted(self.f.frames, key=link._bytes):
            if name in self.crossed and self.crossed[name].frame is not None:
                rows.append({"resource": name, **self.f.frames[name]})
        return out, {"frames": rows}


#: 0.19 §2.3: "An owner heartbeat's is freshness.v2/stream/heartbeats/link".
OWNER_HEARTBEAT_AT = "freshness.v2/stream/heartbeats/link"


def _collections(resources: list[link.Resource]) -> list[link.Resource]:
    """An interface's collections as the plan reads them: its states with a
    horizon above 0, the revisions read together (link.v1 §2.3, §2.9)."""
    return [r for r in resources if r.token in ("state", "@state") and r.horizon().horizon == "within"]


def owner_heartbeat_horizon(interfaces: list[list[link.Resource]]) -> int | None:
    """0.19 §2.9: "Its horizon is the shortest among the link collections
    of the service's listed interfaces, each read as link.v1 §2.3 reads
    it." ``interfaces`` are the service's listed interfaces that have a
    heartbeat, each its resources; None with no ``link`` collection."""
    hs = [r.horizon().ttl_s for rs in interfaces for r in _collections(rs) if r.exposure() == "link"]
    return min(hs) if hs else None


def leb128_bits(n: int) -> int:
    """§2.16: "The size is core §7.5's integer over the bits after it: 8
    bits below 128, 16 below 16,384, and so on."""
    out = 8
    while n >= 128:
        n >>= 7
        out += 8
    return out


#: core §2.2's no ceiling (core 0.57: ``"unbounded"`` is 4294967295).
NO_CEILING = 2 ** 32 - 1


def owner_heartbeat_longest_bits(interfaces: list[list[link.Resource]]) -> int | None:
    """0.19 §2.16 "Its longest put", the body's bits: "The body is 46 bits,
    then a group for each listed interface of the service that has a link
    collection. A group is 14 bits, its size, a map bit for each collection
    of the interface, and each link collection's longest section." "A
    section of one member is 33 bits. A templated one of cardinality c is
    33 + ⌈log₂(c + 1)⌉ + c bits". None where no interface has a ``link``
    collection: "It sends no owner heartbeat that would hold no group"
    (freshness.v2 §2.4)."""
    bits, groups = 46, 0
    for rs in interfaces:
        cols = _collections(rs)
        mine = [r for r in cols if r.exposure() == "link"]
        if not mine:
            continue
        groups += 1
        after = len(cols)
        for r in mine:
            if link.has_parameter(r.template):
                c = NO_CEILING if r.cardinality is None else r.cardinality
                after += 33 + c.bit_length() + c
            else:
                after += 33
        bits += 14 + leb128_bits(after) + after
    return bits if groups else None


def owner_heartbeat_longest(interfaces: list[list[link.Resource]]) -> int | None:
    """Its longest put in bytes: "8 bytes of envelope, then its body's bits,
    rounded up to whole bytes"."""
    bits = owner_heartbeat_longest_bits(interfaces)
    return None if bits is None else link.ENVELOPE_BYTES + (bits + 7) // 8


def heartbeat_horizon(resources: list[link.Resource]) -> int | None:
    """§2.12: "A heartbeat's horizon is the shortest of the collections it
    covers": the least horizon of the interface's states with one, the
    revisions read together (``freshness.v2`` §2.4)."""
    hs = [r.horizon().ttl_s for r in resources if r.token in ("state", "@state") and r.horizon().horizon == "within"]
    return min(hs) if hs else None


def packed_required(interfaces: dict[str, Any], listed: list[str]) -> list[dict[str, Any]]:
    """§2.17: "A contract that lists link.v2 MUST type every resource it
    exposes link as packed": each resource of a revision given that lists
    ``link.v2``, a stream, a state or an event exposed ``link``, whose type is
    not packed, at its name with no face. One finding per resource, however
    many revisions draw it."""
    out = []
    for i in listed:
        entry = interfaces[i]
        for uses, rev in zip(link.uses_of(entry), link.revisions_of(entry)):
            if PROFILE not in uses:
                continue
            for r in rev:
                if r["token"] == "@op" or link.exposure_of(r["token"], r.get("annotations") or {}) != "link":
                    continue
                if r.get("type") != "packed":
                    out.append(link.finding("packed_required", None, f"{i}/{r['token']}/{r['template']}"))
    return out


def contract_finding(uses: list[str], token: str, annotations: dict[str, Any], kind: str | None) -> str | None:
    """exposure.json's ``finding``, the contract side's (§2.17)."""
    if PROFILE not in uses or token == "@op" or link.exposure_of(token, annotations) != "link":
        return None
    return None if kind == "packed" else "packed_required"


def exposure(r: dict[str, Any]) -> dict[str, Any]:
    """``v2/exposure.json``'s reading of one resource on a face of a link.v2
    policy: link.v1's tokens, "the first of these that holds, in this order:
    requests_only, invalid, host, face_closed, templated, unlisted, timed,
    exposed"; a frame resource that crosses is ``whole``; and the contract
    side's finding."""
    token, template, ann = r["token"], r["template"], r["annotations"]
    reading = link.exposure(token, template, ann, r["expose"])
    if reading["reason"] == "exposed":
        if r["frame"]:
            if r["listed"] is False:
                reading = {**reading, "pushes": "denied", "reason": "unlisted"}
            else:
                reading = {**reading, "pushes": "whole"}
        elif token in ("stream", "@stream") and "timing.deadline_ms" in ann:
            reading = {**reading, "pushes": "denied", "reason": "timed"}
    return {**reading, "finding": contract_finding(r["uses"], token, ann, r["type"])}


def _catalog(doc: Any) -> Any:
    """The case's catalog, read as core §8.6 reads one (§2.18)."""
    import json

    from . import catalog

    return catalog.read(json.dumps(doc, ensure_ascii=False))


def plan(policy_text: str, implements: dict[str, list[str]], interfaces: dict[str, Any],
         catalog_doc: Any = None, users: list[str] | None = None, owner_heartbeats: Any = None,
         default_permission: str | None = None, namespace: str = "") -> dict[str, Any]:
    """``plan.json``'s ``expect``: the binding, the catalog id, the transport
    (None for a ``link.v1`` policy) and each face's plan, a link.v2 face's
    with its ``reply_timeout_ms`` and, with ``frames``, its listed frames; or
    ``{refused}``: the policy's findings, or the deployment's errors (§2.3's
    refusals: ``packed_required``, ``frame_unknown``,
    ``keyframe_unreachable``, ``catalog_missing``, ``near_opens_user``).
    ``catalog_doc`` is the core §8.6 catalog the far side holds (§2.18), or
    None. ``users`` (0.15) is the principals the deployment binds by a user
    name, or None where no deployment says: §2.5's refusal is then not
    asked. ``owner_heartbeats`` (link.v1 0.21 §2.3) is the listed services
    whose owner heartbeats the deployment turns on: a link.v1 policy's plan
    reads it, as link.v1's does, and a link.v2 policy's draws nothing from it
    (0.27 §2.9, "The deployment's word changes nothing here").
    ``default_permission`` (0.32 §2.5) is the routers' posture: ``"allow"``
    plans a face the near router opens with a user-name far principal and
    warns ``near_opens_unauthenticated``; anything else reads as ``deny``."""
    policy, findings = parse_policy(policy_text)
    if policy is None:
        return {"refused": findings}
    errors = []
    # §2.5 (0.40): a far owner is listed as a device is, by its address.
    devices = sorted({d for f in policy.faces for d in [*(f.devices or []), *(f.owners or [])]}, key=link._bytes)
    for s in [*policy.services, *devices]:
        # §2.3 (0.7): "A device it names none for is service_unknown, at the
        # device's address."
        if not implements.get(s):
            errors.append(link.finding("service_unknown", None, s))
            continue
        errors += [link.finding("contract_unknown", None, i) for i in implements[s] if i not in interfaces]
    for f in policy.faces:
        for d in f.devices or []:
            for i in implements.get(d) or []:
                # §2.5 (0.7; 0.29, round 128): "A generator MUST refuse a device
                # that implements archive.v1, or an interface a revision given
                # of which uses redundancy.v1 or redundancy.v2
                # (presence_required)", the second by redundancy.v2 §2.13.
                if i == "archive.v1" or (i in interfaces and any({"redundancy.v1", "redundancy.v2"} & set(u)
                                                                 for u in link.uses_of(interfaces[i]))):
                    errors.append(link.finding("presence_required", f.face.name, i))
    if namespace.strip("/"):
        # §2.24 (0.44): "The policy does not state the namespace, so the
        # generator holds each local key against it too."
        for f in policy.faces:
            errors += [link.finding("local_in_zk2", f.face.name, k)
                       for k in sorted({*f.local["deny"], *f.local["limit"]} if f.local else [], key=link._bytes)
                       if may_be_zk2(k, namespace)]
    if errors:
        # §2.3 (0.6, F-468): "A refusal lists the deployment's errors alone,
        # as link.v1 §2.3 says: no warning of the policy's or the plan's
        # comes with it."
        return {"refused": link.sort_findings(errors)}
    v1 = policy.as_v1()
    if policy.v1 is not None:
        # "A link.v1 policy's plan is link.v1's, finding for finding. It
        # takes none of this section."
        return {"binding": policy.binding, "catalog": None, "transport": None,
                "faces": [link.plan_face(v1, f.face, implements, interfaces, owner_heartbeats=owner_heartbeats)
                          for f in policy.faces]}
    listed = sorted({i for s in [*policy.services, *devices] for i in implements[s]}, key=link._bytes)
    errors = packed_required(interfaces, listed)
    allow = default_permission == "allow"
    if not allow:
        errors += near_opens_user(policy, users)
        if policy.trunk is not None:
            # §2.23 (0.38): "A generator MUST refuse a policy with a [trunk]
            # under default_permission: deny (trunk_under_deny)", no face,
            # at trunk.
            errors.append(link.finding("trunk_under_deny", None, "trunk"))
    unauthenticated = {f["face"] for f in near_opens_user(policy, users)} if allow else set()
    readings = [FaceReading(f, policy.transport, devices) for f in policy.faces]
    faces = []
    for f, rd in zip(policy.faces, readings):
        fp = link.plan_face(v1, f.face, implements, interfaces, rd)
        fp["reply_timeout_ms"] = f.reply_timeout_ms
        if f.local and f.local["deny"]:
            # §2.24 (0.44): "one deny local, after admin: the nine messages on
            # both flows, on the keys as stated, sorted by their bytes".
            i = next(n for n, d in enumerate(fp["deny"]) if d["id"] == "admin")
            fp["deny"].insert(i + 1, {**fp["deny"][i], "id": "local", "key_exprs": list(f.local["deny"])})
        if f.local and f.local["limit"]:
            # "one downsampling item <face>:local, beside the face's own: put
            # on egress over the face's link protocols, one rule for each
            # key, sorted, at 1/interval_s Hz". §2.3 (0.49): "A rule of
            # limits carries keep_last, true, where its entry states it true.
            # Any other rule carries none."
            fp["limits"] = {"id": f"{f.face.name}:local", "link_protocols": list(f.face.link_protocols),
                            "flows": ["egress"], "messages": ["put"],
                            "rules": [{"key_expr": k, "freq": 1 / n,
                                       **({"keep_last": True} if k in f.local["keep_last"] else {})}
                                      for k, n in f.local["limit"].items()]}
        if f.clocks_agree:
            # §2.3 (0.33): "A face's clocks_agree: true where the policy
            # states it true. It is absent otherwise, for a face that states
            # false too."
            fp["clocks_agree"] = True
        # §2.3 (0.35): "A face's refused calls are one more deny, calls,
        # after every other of the face (§2.9). A face that states no
        # refuse_calls has none." And calls_out after it (0.43).
        calls, unknown, fans = refused_calls(f, listed, interfaces)
        errors += unknown
        fp["deny"] = fp["deny"] + calls
        if fans:
            fp["findings"] = link.sort_findings(fp["findings"] + fans)
        if f.devices:
            # §2.5 (0.7): "The plan warns of each template of a device's
            # interface that declares epoch (epoch_on_device)."
            more = []
            for i in sorted({i for d in f.devices for i in implements[d]}, key=link._bytes):
                seen: set[str] = set()
                for rev in link.revisions_of(interfaces[i]):
                    for r in rev:
                        name = f"{i}/{r['token']}/{r['template']}"
                        if r.get("epoch") and name not in seen:
                            seen.add(name)
                            more.append(link.finding("epoch_on_device", f.face.name, name, "warning"))
            if more:
                fp["findings"] = link.sort_findings(fp["findings"] + more)
        if f.face.name in unauthenticated:
            # §2.5 (0.32): "Under allow ... A generator plans the face and
            # warns near_opens_unauthenticated".
            fp["findings"] = link.sort_findings(
                fp["findings"] + [link.finding("near_opens_unauthenticated", f.face.name, "opens", "warning")])
        shared = far_shared(f, users)
        if shared:
            fp["findings"] = link.sort_findings(
                fp["findings"] + [link.finding("far_shared", f.face.name, p, "warning") for p in shared])
        faces.append(fp)
    errors += _face_errors(policy, readings, listed, faces)
    if catalog_doc is not None:
        errors += _catalog_missing(_catalog(catalog_doc), interfaces, readings)
    if errors:
        return {"refused": link.sort_findings(errors)}
    if policy.trunk is not None:
        # §2.23 (0.38): "The face's plan carries trunk: {link_protocols,
        # deny}, each of the face's denies in the face's order, its id its
        # own, each flow reversed."
        flip = {"egress": "ingress", "ingress": "egress"}
        for fp in faces:
            fp["trunk"] = {"link_protocols": list(policy.trunk),
                           "deny": [{**d, "flows": sorted(flip[f] for f in d["flows"])} for d in fp["deny"]]}
    return {"binding": policy.binding, "catalog": policy.catalog, "transport": policy.transport, "faces": faces}


def far_shared(f: FaceV2, users: list[str] | None) -> list[str]:
    """§2.5 (0.46) "Where nothing tells them apart": of a face with several
    far principals, each "user name, on a face the near router opens", and
    each "CN, on a face that selects a link protocol other than tls and
    quic, whose links carry no certificate"."""
    names = link.fars(f.face)
    if len(names) < 2:
        return []
    certified = set(f.face.link_protocols) <= {"tls", "quic"}
    return [p for p in names if (f.opens == "near" if p in (users or []) else not certified)]


def near_opens_user(policy: PolicyV2, users: list[str] | None) -> list[dict[str, Any]]:
    """§2.5 (0.15): "A generator MUST refuse a deployment whose face the near
    router opens, when it binds the face's far principal by a user name
    (near_opens_user, §2.3)", an error at the face, ``at`` ``opens``. A far
    principal bound by a CN is not this profile's (§5), and so is not
    refused."""
    if not users:
        return []
    return [link.finding("near_opens_user", f.face.name, "opens") for f in policy.faces
            if f.opens == "near" and set(link.fars(f.face)) & set(users)]


def _lets_cross(rd: FaceReading, r: link.Resource) -> bool:
    """Whether a face of the policy lets an exposed frame resource cross:
    it exposes, and it lists the frame or lists none (§2.7)."""
    return rd.f.face.expose == "link" and r.exposure() == "link" and rd.listed(r)


def _face_errors(policy: PolicyV2, readings: list[FaceReading], listed: list[str],
                 faces: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """§2.7's refusals per face, ``frame_unknown``, ``keyframe_unreachable``
    and (0.12) ``event_unknown``, and its ``frame_unlisted`` warning, added
    to the face's plan. An exposed event no face lists draws none: "Its
    owner still publishes it for the readers on its own side"."""
    errors = []
    for rd in readings:
        if rd.f.events is None:
            continue
        # §2.7 (0.12): "A generator refuses an entry that names no event
        # resource of a listed interface (event_unknown)." One the face lists
        # and its contract does not expose is denied, not refused ("Listed and
        # not exposed").
        events_of = {r.name for i in listed for r in rd.res.get(i, []) if r.token == "events"}
        errors += [link.finding("event_unknown", rd.name, name) for name in rd.f.events if name not in events_of]
    for rd, fp in zip(readings, faces):
        if rd.f.frames is None:
            continue
        frames_of = {r.name: r for i in listed for r in rd.res.get(i, []) if r.frame is not None}
        for name, entry in rd.f.frames.items():
            if name not in frames_of:
                errors.append(link.finding("frame_unknown", rd.name, name))
                continue
            r = rd.crossed.get(name)
            if r is None or "keyframe_s" not in entry:
                continue
            # "keyframe_s > keyframe_every × every_s, in integers, is
            # unreachable"; "Across revisions, the plan reads the least
            # keyframe_every."
            if entry["keyframe_s"] > r.frame["keyframe_every"] * entry["every_s"]:
                errors.append(link.finding("keyframe_unreachable", rd.name, name))
        more = []
        for name, r in frames_of.items():
            if name in rd.f.frames or r.exposure() != "link":
                continue
            if not any(_lets_cross(other, r) for other in readings):
                more.append(link.finding("frame_unlisted", rd.name, name, "warning"))
        if more:
            fp["findings"] = link.sort_findings(fp["findings"] + more)
    return errors


def _catalog_missing(held: Any, interfaces: dict[str, Any], readings: list[FaceReading]) -> list[dict[str, Any]]:
    """§2.18: "A generator given the catalog the far side holds MUST refuse a
    deployment in which a revision of an interface with something crossing
    is not an entry"; "Something crossing a face is a crossing resource of
    the interface, or the heartbeat covering it"; "A revision is looked up by
    its interface id and fingerprint. One given as its resources alone, with
    no contract, has no fingerprint, and is not looked up." """
    crossing = {r.iface for rd in readings for r in rd.crossed.values()}
    crossing |= {i for rd in readings for i, c in rd.beats.items() if c}
    entries = set(held.entries)
    out = []
    for i in sorted(crossing, key=link._bytes):
        entry = interfaces.get(i)
        revs = entry["revisions"] if isinstance(entry, dict) and "revisions" in entry else [entry]
        for rev in revs:
            fp = rev.get("fingerprint") if isinstance(rev, dict) else None
            if fp is not None and (i, fp) not in entries:
                out.append(link.finding("catalog_missing", None, f"{i}@{fp}"))
    return out


def narrowed(policy: PolicyV2, principal: str) -> list[str] | None:
    """§2.4 "The narrowing": "A subject bound to a principal P is selected by
    the binding's list, in its order, less the link protocols of every face
    whose far principal is not P"; None when no face excludes any."""
    off = {lp for f in policy.faces if principal not in link.fars(f.face) for lp in f.face.link_protocols}
    # §2.23 (0.38): "The trunk's link protocols are left out of every
    # principal's subject."
    off |= set(policy.trunk or ())
    if not off:
        return None
    return [lp for lp in BINDINGS[policy.binding] if lp not in off]


# -- §2.18 the transport block, §2.19 its checks -------------------------------------------------

#: §2.18 (0.13): "A generator MUST write the near router's timestamping off
#: beside the transport, for a router and for a peer: ``timestamping: {
#: enabled: { router: false, peer: false } }``", after the eight keys
#: (``transport.json``'s ``emit``: "then timestamping off for a router and a
#: peer").
TIMESTAMPING_OFF = (("timestamping/enabled/router", False), ("timestamping/enabled/peer", False))
#: §2.19's table (0.13): "``timestamping/enabled`` | on for a router, off for
#: a peer and a client", in both bindings.
STAMPS_BY_DEFAULT = {"router": True, "peer": False, "client": False}
#: §2.19's table (0.13): "``mode`` | ``"router"``, as zenohd runs".
DEFAULT_MODE = "router"


def emit(policy: PolicyV2) -> list[dict[str, Any]]:
    """§2.18: each key at zenoh's configuration key, ``wait_before_close`` in
    µs, all eight, in the policy's table's order, then timestamping off for a
    router and a peer (0.13); nothing for a ``link.v1`` policy, which states
    no transport to write it beside."""
    if policy.transport is None:
        return []
    return [{"key": f"transport.{k}", "path": path,
             "value": policy.transport[k] * 1000 if k == "wait_before_close_ms" else policy.transport[k]}
            for k, (path, _, _) in TRANSPORT.items()] + \
        [{"key": "timestamping", "path": path, "value": v} for path, v in TIMESTAMPING_OFF]


def block(policy: PolicyV2) -> dict[str, Any]:
    """The emitted keys as the router's top-level ``transport``, ``routing``
    and ``timestamping`` objects (§2.18)."""
    out: dict[str, Any] = {}
    for e in emit(policy):
        node = out
        parts = e["path"].split("/")
        for p in parts[:-1]:
            node = node.setdefault(p, {})
        node[parts[-1]] = e["value"]
    return out


#: §2.18 (0.15): "Its password and dictionary_file are placeholders, since
#: both are the deployment's". The text gives a placeholder no spelling;
#: these are zk2py's. Neither is a password zenoh could present by accident
#: for a real one, nor a file it can read, so "the far end runs none of it
#: unfilled".
PASSWORD_PLACEHOLDER = "<the far principal's password>"
DICTIONARY_PLACEHOLDER = "<the far end's dictionary_file>"


def far_user(policy: PolicyV2, users: list[str] | None) -> str | None:
    """§2.18 (0.15), "Its credentials": "The faces other than device faces
    may share one far principal, a user name. Then the block names it". None
    where they share none, where the one they share is bound by a CN, or
    where the policy holds device faces alone: "A device's session presents
    its own principal's user." """
    fars = {p for f in policy.faces if f.face.attach != "device" for p in link.fars(f.face)}
    if len(fars) != 1 or not users:
        return None
    far = next(iter(fars))
    return far if far in users else None


def far_block(policy: PolicyV2, users: list[str] | None = None) -> dict[str, Any]:
    """§2.18's far end's block: "On request, a generator writes the same three
    objects for the far end: the far router's configuration, the gateway
    client's session configuration, or each device's. A far router routes
    onto the face too." The near router's block, whole; and, given the
    principals the deployment binds by a user name (0.15), the far
    principal's user as ``transport.auth.usrpwd.user``, its ``password`` and
    ``dictionary_file`` placeholders."""
    out = block(policy)
    user = far_user(policy, users)
    if user is not None and out:
        out["transport"]["auth"] = {"usrpwd": {"user": user, "password": PASSWORD_PLACEHOLDER,
                                               "dictionary_file": DICTIONARY_PLACEHOLDER}}
    return out


def merge(config: dict[str, Any], blk: dict[str, Any]) -> dict[str, Any]:
    """§2.18 (0.16): "a router configuration that already holds one of them
    merges the two, key by key ... Where both state a key, the merged file
    keeps the block's value." A new document; neither argument is changed."""
    out = dict(config)
    for k, v in blk.items():
        out[k] = merge(out[k], v) if isinstance(v, dict) and isinstance(out.get(k), dict) else v
    return out


# -- §2.16 "Data spares the keep-alives" (0.17) ---------------------------------------------------

def keep_alives_a_gap(cadence_ms: int, lease_ms: int, keep_alive: int) -> tuple[int, int]:
    """§2.16 (0.17): the least and the most keep-alives an end sends between
    two batches a cadence C apart, I ``lease_ms`` / ``keep_alive``. "an end
    sends ⌈C/I⌉ − 1 keep-alives where C is no whole multiple of I"; "When C
    is a whole multiple of I, the last of them falls due when the next batch
    does. It goes first when that batch is later on its schedule than the
    one before. So the end sends between C/I − 1 and C/I keep-alives a gap."
    In integers: C/I is C × ``keep_alive`` / ``lease_ms``."""
    n, rest = divmod(cadence_ms * keep_alive, lease_ms)
    return (n - 1, n) if rest == 0 else (n, n)


def keep_alives(sent_ms: list[int], interval_ms: int) -> int:
    """§2.16 (0.17), the timer itself: "An end sends a keep-alive one
    interval I after the later of the last batch it sent and its last
    keep-alive." The keep-alives between the first batch of ``sent_ms`` and
    the last. One that falls due at the instant a batch is sent is spared,
    as "A batch spares the keep-alive only when it is no later on its
    schedule than the one before" says of a cadence equal to the
    interval."""
    count = 0
    for a, b in zip(sent_ms, sent_ms[1:]):
        due = a + interval_ms
        while due < b:
            count += 1
            due += interval_ms
    return count


#: §2.19 (0.18): the one of the eight keys a ``null`` leaves out, zenoh's
#: ``routing/interests/timeout``.
NULL_LEFT_OUT = "interests_timeout_ms"


def read_config(config: dict[str, Any]) -> dict[str, Any]:
    """A router's configuration (its JSON5 read as a JSON document), as a
    tool reads it for §2.19 and as ``transport.json``'s ``router`` states
    it: each of the eight keys at zenoh's key where the file states it, its
    ``mode`` and its ``timestamping/enabled`` where it states them."""
    def at(path: str) -> tuple[bool, Any]:
        node: Any = config
        for part in path.split("/"):
            if not isinstance(node, dict) or part not in node:
                return False, None
            node = node[part]
        return True, node

    out: dict[str, Any] = {}
    for path in [p for p, _, _ in TRANSPORT.values()] + ["mode", "timestamping/enabled"]:
        found, v = at(path)
        if found:
            out[path] = v
    return out


def stamps(config: dict[str, Any]) -> bool:
    """§2.19: whether the router stamps what it routes, "read at the mode
    it runs". "A tool reads the configuration's ``mode``, ``router`` where
    it states none, as zenohd runs. It reads ``timestamping/enabled`` as a
    boolean, whatever the mode, or as a value per mode. A mode it leaves out
    is at its default: on for a router, off for a peer and a client."
    ``config`` is :func:`read_config`'s.

    0.22, "As data": "A ``mode`` or a ``timestamping/enabled`` that zenoh
    refuses draws no ``transport_differs`` … A tool reads it at the
    binding's default, as it reads one left out. So a ``mode`` that is none
    of zenoh's three reads as ``router``. A refused ``timestamping/enabled``
    reads as its mode's default. So does a refused value of it for the
    mode." Until 0.22 zk2py read each such shape as stamping (F-562).

    Where the text says nothing, zk2py's reading: a value per mode is read
    at the mode read alone, so a refused value at another mode, or a mode
    name that is none of the three beside it, changes nothing."""
    # 0.15: "A null reads as left out: as the value, at a mode, or as the
    # mode. zenoh 1.10.1 fills each such optional value with its default."
    mode = config.get("mode")
    if not isinstance(mode, str) or mode not in STAMPS_BY_DEFAULT:
        mode = DEFAULT_MODE
    v = config.get("timestamping/enabled")
    if isinstance(v, bool):
        return v
    if isinstance(v, dict):
        at_mode = v.get(mode)
        if isinstance(at_mode, bool):
            return at_mode
    return STAMPS_BY_DEFAULT[mode]


def _read(config: dict[str, Any], binding: str) -> dict[str, Any]:
    """A configuration's eight keys, by zenoh's key, one it omits at the
    binding's default (§2.19's table); values as stated, never converted."""
    d = DEFAULTS[binding]
    out = {k: config.get(path, d[k]) for k, (path, _, _) in TRANSPORT.items()}
    # 0.18, "A null reads as zenoh 1.10.1 reads it": "Left out, where zenoh
    # fills an optional value with its default. There are four such places:
    # timestamping/enabled, a mode of it, the mode, and
    # routing/interests/timeout. A tool reads each at the binding's default."
    # At each of the seven other keys it stays the value stated, "No value
    # zenoh runs … It is transport_differs, as a string is".
    if out[NULL_LEFT_OUT] is None:
        out[NULL_LEFT_OUT] = d[NULL_LEFT_OUT]
    return out


def _same(got: Any, want: Any) -> bool:
    """A configured value equal to the policy's, of its type: a fraction or a
    string is no integer zenoh runs."""
    return type(got) is type(want) and got == want


def check_transport(policy_text: str, router: dict[str, Any], peer: dict[str, Any] | None = None,
                    catalog_doc: Any = None) -> dict[str, Any]:
    """``transport.json``'s ``expect``: what a generator emits, and every
    finding of the router's configuration (§2.19)."""
    import hashlib

    from . import jcs

    policy, findings = parse_policy(policy_text)
    if policy is None:
        return {"emit": [], "findings": findings}
    if policy.transport is None:
        return {"emit": [], "findings": []}
    out: list[dict[str, Any]] = []
    emitted = {e["key"].removeprefix("transport."): e["value"] for e in emit(policy) if e["key"] != "timestamping"}
    got = _read(router, policy.binding)
    for k in TRANSPORT:
        if not _same(got[k], emitted[k]):
            out.append(link.finding("transport_differs", None, f"transport.{k}"))
    lease, wait = got["lease_ms"], got["wait_before_close_ms"]
    if type(lease) is int and type(wait) is int and wait < lease * 1000:
        out.append(link.finding("wait_under_lease", None, "transport.wait_before_close_ms"))
    # §2.19 (0.13): "face_timestamping (warning, at timestamping): the router
    # stamps the puts it routes, read at the mode it runs." The far end's
    # configuration is read for its lease and keep_alive alone.
    if stamps(router):
        out.append(link.finding("face_timestamping", None, "timestamping", "warning"))
    if peer is not None:
        theirs = _read(peer, policy.binding)
        for k in ("lease_ms", "keep_alive"):
            if not _same(theirs[k], got[k]):
                out.append(link.finding("peer_differs", None, f"transport.{k}", "warning"))
    if catalog_doc is not None:
        # §2.19: "The id is the first 4 bytes of the sha256 of the catalog
        # document's JCS bytes (RFC 8785)". transport.json's documents are no
        # catalog core §8.6 reads (an entry's `fingerprint`, an empty
        # lineage), so the id is the JCS bytes' alone, the document read by
        # no rule of §8.6 (F-449); one §8.6 accepts has the same id.
        held = hashlib.sha256(jcs.dumps(catalog_doc)).hexdigest()[:8]
        if policy.catalog is None or held != policy.catalog:
            out.append(link.finding("catalog_mismatch", None, "catalog"))
    return {"emit": emit(policy), "findings": link.sort_findings(out)}


def lint(policy_text: str, block: dict[str, Any] | None = None, *, implements: dict[str, list[str]] | None = None,
         interfaces: dict[str, Any] | None = None, windows: dict[str, int] | None = None,
         catalog_doc: Any = None) -> list[dict[str, Any]]:
    """``lints.json``'s reading: every finding of the policy; with
    ``block`` (0.7), ``link.v1``'s block check, ``zk_not_denied`` on a device
    face read as §2.15 says. With a deployment (0.9: "A case may give a
    deployment and its windows as link.v1's lints.json does … the plan is
    derived, and ``window_under_outage`` reads §2.11's floor"), the plan's
    findings, or its refusal, and with ``windows`` the floor's."""
    policy, out = parse_policy(policy_text)
    if policy is None:
        return out
    out = list(out)
    if implements is not None:
        p = plan(policy_text, implements, interfaces or {}, catalog_doc)
        if "refused" in p:
            out += p["refused"]
        else:
            for f in p["faces"]:
                out += [x for x in f["findings"] if x not in out]
            if windows is not None:
                out += link.check_windows(p, windows)
    if block is not None:
        face = next((f for f in policy.faces if f.face.name == block.get("face")), None)
        device = face is not None and face.face.attach == "device"
        out += link.check_block(block, policy.as_v1(), device=device)
        if policy.v1 is None and not KEEPS_LAST[policy.binding]:
            # §2.15 (0.49): "a rule that states it, true or false, is
            # keep_last_unsupported. at is the rule's key expression"; "A
            # link.v1 policy draws no such code."
            out += [link.finding("keep_last_unsupported", block["face"], r["key_expr"])
                    for r in block.get("downsampling", []) if "keep_last" in r]
    return link.sort_findings(out)
