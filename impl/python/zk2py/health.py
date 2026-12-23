"""``health.v1``: how well a service serves (profile text 0.1, draft,
written against core 0.23; ``spec/profiles/health/v1.md``). Read again
against text 0.5 (#609, round 86; #935): its inline history taken out and
§2.2's long sentence split, no rule changed, and none of this module's
rules moved. Text 0.6 (round 87) rewrote only the scenarios' clock
convention (F-327), no rule changed.

The first standard-contract profile (core §10 point 1): its contract is
``spec/profiles/health/health.v1.toml``, three resources, ``state/status``
(``freshness.ttl_s = 60``), ``state/checks/{check}`` and ``stream/faults``.

The session-free half, the reader's:
- the levels (§2.1, §2.6): :func:`level_of`, with unknown levels kept apart;
- :func:`judge`, §2.11's procedure over one :class:`Reading`, as
  ``conformance/judgements.json`` writes it, the status's freshness judged
  by :mod:`zk2py.freshness` at the contract's horizon;
- :func:`rollup` (§2.2, §5) and :func:`code_class` (§2.10);
- :func:`clock_question` (§5's fourth question, `conformance/clock.json`, 0.9),
  and :func:`clock_from` over what a subscriber heard: the faults and the
  time of each heartbeat covering health.v1, never the status (§2.5, 0.9);
- the payloads, ``health.v1.Status``, ``Check`` and ``Fault``, encoded and
  decoded as proto3 (``proto/health/v1/health.proto``).

The owner half, :class:`HealthOwner`, over :class:`zk2py.owner.Owner`:
- the status before step 4 (§2.3), re-put by freshness (§2.4), never
  deleted while the service runs;
- checks put on change and deleted when retired, with §2.2's rule and the
  order of the puts;
- faults as occurrences, with codes of §2.10's form;
- ``clock_ahead`` (§2.5): published when the guard first holds, again once
  per period of the heartbeat covering health.v1 while it holds (28.5 s in
  revision 1.1, 30 s at most, 0.9), and not after it releases. The guard
  holds no status since 0.9 (core §4.3, 0.88): the status carries no Zenoh
  timestamp, so it is put as at any other time, and its heartbeat goes on
  vouching for it, its time unknown (freshness.v2 §2.10, 0.4).
"""

from __future__ import annotations

import re
import threading
import time
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from . import freshness as fr

REPO = Path(__file__).resolve().parents[3]
CONTRACT = REPO / "spec" / "profiles" / "health" / "health.v1.toml"
IFACE = "health.v1"
#: §3: Level.
UNSPECIFIED, OK, DEGRADED, FAILED = 0, 1, 2, 3
NAMES = {OK: "ok", DEGRADED: "degraded", FAILED: "failed"}
RANK = {"ok": 1, "degraded": 2, "failed": 3}
#: §2.4: the status's horizon under the standard contract.
HORIZON = fr.horizon("state", {"freshness.ttl_s": 60})
#: §2.4 (0.12), "A revision not in hand gives no horizon": read as
#: freshness.v1's ``not_a_horizon``.
NO_HORIZON = fr.Horizon("invalid")
#: §2.5 (0.9): "at least once per period of its heartbeat covering
#: health.v1 (freshness.v2 §2.4), 30 s at most".
FAULT_PERIOD_S = 30.0
#: §2.10.
CODE_FORM = re.compile(r"[a-z][a-z0-9_]*")
PROFILE_CODES = {"clock_ahead": FAILED}

# Verdicts (§5).
HEALTHY, UNHEALTHY, STALE, UNOBSERVABLE, NOT_ASKED = "healthy", "unhealthy", "stale", "unobservable", "not_asked"


# -- the levels (§2.1, §2.6) ---------------------------------------------------------

@dataclass(frozen=True)
class Unknown:
    """A level that is not one (§2.6): ``unknown_level`` for
    ``LEVEL_UNSPECIFIED`` or a number the enum does not list, ``undecodable``
    for a payload that does not decode."""

    reason: str
    value: Any = None


Level = str | Unknown  # "ok", "degraded", "failed", or Unknown


def level_of(value: Any) -> Level | None:
    """A level as judgements.json writes it (or a decoded enum number):
    ``"ok"``, ``"degraded"``, ``"failed"``; ``"unspecified"`` or a number
    the enum does not list is unknown; ``"undecodable"`` is undecodable;
    None is no value read."""
    if value is None:
        return None
    if isinstance(value, bool):
        return Unknown("unknown_level", value)
    if isinstance(value, int):
        return NAMES.get(value, Unknown("unknown_level", value))
    if value in RANK:
        return value
    if value == "undecodable":
        return Unknown("undecodable")
    return Unknown("unknown_level", value)


def worse(a: str, b: str) -> bool:
    return RANK[a] > RANK[b]


# -- §2.4 the revision's horizon (0.12, #1316) ------------------------------------------

def status_horizon(canonical: dict[str, Any]) -> fr.Horizon:
    """The horizon of the status a revision's canonical form declares."""
    for r in canonical.get("resources") or []:
        if r.get("token") == "state" and r.get("template") == "status":
            return fr.horizon("state", r.get("annotations") or {})
    return fr.horizon("state", {})


def horizon_named(iface: str, descriptor: dict[str, Any] | None,
                  revision: Callable[[str], dict[str, Any] | None]) -> fr.Horizon:
    """§2.4 (0.12), "The horizon is the revision's": of the revisions of
    ``iface`` an owner's descriptor names (core §3.3), the soonest.
    ``revision`` gives the canonical form of a fingerprint, held or
    retrieved, or None for one not in hand, which "gives no horizon"."""
    named = [e.get("contract") for e in (descriptor or {}).get("interfaces") or [] if e.get("iface") == iface]
    had = [None if fp is None else revision(fp) for fp in named]
    if not had or any(c is None for c in had):
        return NO_HORIZON
    return min((status_horizon(c) for c in had if c is not None),
               key=lambda h: h.ttl_s if h.horizon == "within" and h.ttl_s is not None else float("inf"))


def revisions(tool: Any, iface: str, contracts: list[Any], timeout: float) -> Callable[[str], dict[str, Any] | None]:
    """The canonical form of a revision of ``iface`` by its fingerprint: one
    of ``contracts``, else retrieved (core §8.4)."""
    held = {c.fingerprint: c.canonical for c in contracts}

    def find(fp: str) -> dict[str, Any] | None:
        from . import live

        if fp not in held:
            got = live.retrieve_bundle(tool, iface, fp, timeout)
            held[fp] = got.verified.contract if got.available and got.verified is not None else None
        return held[fp]

    return find


# -- §2.11 the reader's procedure ------------------------------------------------------

@dataclass(frozen=True)
class Reading:
    """One reading of one service (§0), as judgements.json gives it:
    - ``presence``: present, absent, incomplete, or across_face;
    - ``descriptor``: None (not read), ``{"lists": False}``, or
      ``{"lists": True, "token": bool}``; read only when present;
    - ``face``: ``{"status_crosses": bool}``, read only across a face;
    - ``observations`` of ``state/status`` (freshness.v1's);
    - ``level``: the latest status value's level, None for no value;
    - ``checks``: None when not read, else ``[(name, level)]``;
    - ``horizon``: the status's, of the revision the owner's descriptor
      names (§2.4, 0.12; :func:`horizon_named`), the standard's unless said;
    - ``forgotten``: on a bus, the keys the subscription's recording's bound
      forgot, reported (observer §4.1, 0.11: "counts the keys the bound
      forgot, and reports the count"; round 92). No judge reads it."""

    presence: str
    descriptor: dict[str, Any] | None = None
    face: dict[str, Any] | None = None
    observations: list[Any] | None = None
    level: Level | None = None
    checks: list[tuple[str, Level]] | None = None
    forgotten: int = 0
    horizon: fr.Horizon = HORIZON


@dataclass(frozen=True)
class Answer:
    verdict: str
    reason: str
    level: str | None = None
    detail: str = ""

    def expect(self) -> dict[str, Any]:
        return {"verdict": self.verdict, "reason": self.reason, "level": self.level}


def judge(r: Reading) -> Answer:
    """§2.11: "the first of these steps that answers"."""
    across = r.presence == "across_face"
    # 1. Presence.
    if r.presence == "absent":
        return Answer(NOT_ASKED, "absent", None, "a complete read without its instance token (§2.1)")
    if r.presence == "incomplete":
        return Answer(UNOBSERVABLE, "presence_incomplete", None, "its token not seen in a read possibly incomplete")
    if across:
        if not (r.face or {}).get("status_crosses"):
            return Answer(UNOBSERVABLE, "face_closed", None, "the face does not let state/status cross (§2.8)")
    elif r.presence == "present":
        # 2. The descriptor (§2.7); the interface token plays no part.
        if r.descriptor is None:
            return Answer(UNOBSERVABLE, "no_descriptor", None, "the descriptor was not read")
        if not r.descriptor.get("lists"):
            return Answer(NOT_ASKED, "not_listed", None, "its descriptor does not list health.v1")
    else:
        raise ValueError(f"presence {r.presence!r}")
    # 3. The status's freshness, freshness.v1 §2.7 at the contract's horizon.
    v = fr.judge("state", r.horizon, list(r.observations or []))
    if v.verdict == fr.STALE:
        if across and v.reason == "no_delivery":
            return Answer(UNOBSERVABLE, "nothing_crossed", None, "nothing of the status has crossed (§2.8)")
        return Answer(STALE, v.reason, None, v.detail)
    if v.verdict == fr.UNOBSERVABLE:
        return Answer(UNOBSERVABLE, v.reason, None, v.detail)
    if v.verdict == fr.NOT_ASKED:
        if v.reason == "last_known":
            return Answer(NOT_ASKED, "last_known", None, "only an archive's status was read (core S6)")
        if v.reason == "deleted":
            return Answer(UNOBSERVABLE, "deleted", None, "the owner deleted its status, which §2.3 forbids")
        return Answer(NOT_ASKED, v.reason, None, v.detail)
    # 4. The status's level, then 5. the checks read with it (§2.4).
    current = [lv for _, lv in (r.checks or []) if isinstance(lv, str)]
    worst = max(current, key=RANK.__getitem__) if current else None
    level = r.level if r.level is not None else Unknown("unknown_level")
    if isinstance(level, str):
        if worst is not None and worse(worst, level):
            return Answer(UNHEALTHY, "inconsistent", worst, f"a current check at {worst} under a status at {level}")
        return Answer(HEALTHY, "ok", "ok") if level == "ok" else Answer(UNHEALTHY, level, level)
    if worst is not None and worst != "ok":
        return Answer(UNHEALTHY, "check", worst, "a status at an unknown level, and a current check bad")
    return Answer(UNOBSERVABLE, level.reason, None, "a status at an unknown level, and no check bad")


def rollup(answers: list[Answer]) -> dict[str, Any]:
    """§2.2, §5: "the worst level among the verdicts it established",
    counting stale, unobservable and not-asked services apart."""
    counts = {k: 0 for k in (HEALTHY, NOT_ASKED, STALE, UNHEALTHY, UNOBSERVABLE)}
    worst = None
    for a in answers:
        counts[a.verdict] += 1
        if a.verdict in (HEALTHY, UNHEALTHY) and a.level is not None:
            if worst is None or worse(a.level, worst):
                worst = a.level
    return {"counts": counts, "worst": worst}


def code_class(code: str) -> str:
    """§2.10: ``profile``, ``application`` or ``malformed``. Exact: no
    trimming and no case folding."""
    if code in PROFILE_CODES:
        return "profile"
    return "application" if CODE_FORM.fullmatch(code) and code.isascii() else "malformed"


def clock_question(presence: str, descriptor: dict[str, Any] | None, heard: list[str]) -> tuple[str, str]:
    """§5, "Is this service's clock ahead?" (0.9, ``conformance/clock.json``),
    over what one subscriber heard of one service in arrival order:
    ``heartbeat`` (a heartbeat covering health.v1 whose status section it
    read in step, its time known), ``heartbeat_held`` (the same, its time
    unknown), ``status_put``, ``status_deleted``, ``clock_ahead`` (a fault of
    that code, whatever its level and stamp) and ``fault`` (another code).
    Not asked as the first question's for an absent service or one whose
    descriptor does not list health.v1. Else, the first that holds, in the
    order the checks run:
    1. **yes** (``clock_ahead``): a clock_ahead fault was heard, and no
       heartbeat whose time is known came after the last one. A fault after
       the last known heartbeat is yes, whatever held heartbeats follow it;
    2. **no** (``confirmed``): the last heartbeat heard has its time known;
    3. **unobservable** ``time_unknown``: the last heartbeat heard has its
       time unknown;
    4. **unobservable** ``nothing_heard``: no heartbeat, and no clock_ahead
       fault, was heard.
    A put or a delete of the status says nothing of the clock, and neither
    does a fault of another code. A fault heard is the service's own word,
    whatever else presence says (review-bot on round 98: the docstring in
    the checks' order)."""
    if presence == "absent":
        return NOT_ASKED, "absent"
    if presence == "present" and descriptor is not None and not descriptor.get("lists"):
        return NOT_ASKED, "not_listed"
    last_fault = max((i for i, x in enumerate(heard) if x == "clock_ahead"), default=None)
    known = [i for i, x in enumerate(heard) if x == "heartbeat"]
    beats = [i for i, x in enumerate(heard) if x in ("heartbeat", "heartbeat_held")]
    if last_fault is not None and not any(i > last_fault for i in known):
        return "yes", "clock_ahead"
    if beats and heard[beats[-1]] == "heartbeat":
        return "no", "confirmed"
    if beats:
        return UNOBSERVABLE, "time_unknown"
    return UNOBSERVABLE, "nothing_heard"


def heard_from(subscriber: Any, address: str) -> list[str]:
    """What one subscriber heard of ``address``'s health, in arrival order,
    as clock.json writes it (0.9): ``status_put`` and ``status_deleted``
    from its deliveries of the status (a heartbeat's confirmation, recorded
    as a delivery, is none of them); ``heartbeat`` or ``heartbeat_held`` for
    each heartbeat covering health.v1 the subscriber follows
    (:meth:`zk2py.freshness.Subscriber.follow`) whose status section it read
    in step with its view, its bit set or clear (§2.5: "A heartbeat counts
    where the reader read the status's section in step with its view"), by
    its time an instant or none (0.11: "No instant is the ahead time or the
    unknown time (core §7.5)"; under this major the ahead time answers
    nothing alone, as the unknown time did); and ``clock_ahead`` or
    ``fault`` from the faults."""
    status_key = f"zk2/{address}/{IFACE}/state/status"
    faults_key = f"zk2/{address}/{IFACE}/stream/faults"
    out: list[tuple[int, str]] = []
    for x in subscriber.of(status_key):
        if getattr(x, "confirmation", False):
            continue
        out.append((x.arrival_ns, "status_put" if x.kind == "put" else "status_deleted"))
    for t, answer in getattr(subscriber, "beats", {}).get((address, IFACE), []):
        sec = answer.get("read", {}).get("sections", {}).get("state/status")
        if isinstance(sec, dict):
            from . import heartbeat as _hb

            instant = _hb.reading_of(answer.get("time")) == _hb.INSTANT
            out.append((t, "heartbeat" if instant else "heartbeat_held"))
    for x in subscriber.of(faults_key):
        f = decode_fault(x.payload)
        out.append((x.arrival_ns, "clock_ahead" if f is not None and f["code"] == "clock_ahead" else "fault"))
    return [k for _, k in sorted(out)]


def clock_from(subscriber: Any, address: str, presence: str = "present",
               descriptor: dict[str, Any] | None = None) -> str:
    """§5's clock question over what ``subscriber`` heard (clock.json)."""
    return clock_question(presence, descriptor if descriptor is not None else {"lists": True},
                          heard_from(subscriber, address))[0]


# -- the payloads (§3, proto3) --------------------------------------------------------

def _varint(v: int) -> bytes:
    if v < 0:
        v += 1 << 64
    out = bytearray()
    while True:
        b = v & 0x7F
        v >>= 7
        out.append(b | (0x80 if v else 0))
        if not v:
            return bytes(out)


def _fields(spec: list[tuple[int, str, Any]]) -> bytes:
    """proto3: a field at its default is not written."""
    out = bytearray()
    for number, kind, value in spec:
        if kind == "varint" and value:
            out += _varint(number << 3) + _varint(int(value))
        elif kind == "string" and value:
            data = value.encode("utf-8")
            out += _varint((number << 3) | 2) + _varint(len(data)) + data
    return bytes(out)


def status(level: int, reason: str = "", since_ns: int = 0) -> bytes:
    return _fields([(1, "varint", level), (2, "string", reason), (3, "varint", since_ns)])


def check(level: int, detail: str = "", checked_at_ns: int = 0) -> bytes:
    return _fields([(1, "varint", level), (2, "string", detail), (3, "varint", checked_at_ns)])


def fault(code: str, level: int, detail: str = "", at_ns: int = 0) -> bytes:
    return _fields([(1, "string", code), (2, "varint", level), (3, "string", detail), (4, "varint", at_ns)])


class _Malformed(ValueError):
    """Bytes that are no protobuf message."""


def read_varint(data: bytes, pos: int) -> tuple[int, int]:
    """A protobuf varint at ``pos``: (its value, the position after it)."""
    value = shift = 0
    while True:
        if pos >= len(data):
            raise _Malformed("truncated varint")
        b = data[pos]
        pos += 1
        value |= (b & 0x7F) << shift
        if not b & 0x80:
            return value, pos
        shift += 7
        if shift >= 64:
            raise _Malformed("varint too long")


def _skip(data: bytes, pos: int, wire: int, field: int) -> int:
    """Past an unknown field of wire type ``wire``, a group to its end."""
    if wire == 0:
        return read_varint(data, pos)[1]
    if wire == 1:
        pos += 8
    elif wire == 5:
        pos += 4
    elif wire == 2:
        n, pos = read_varint(data, pos)
        pos += n
    elif wire == 3:
        while True:
            key, pos = read_varint(data, pos)
            if key & 7 == 4:
                if key >> 3 != field:
                    raise _Malformed("mismatched end group")
                return pos
            pos = _skip(data, pos, key & 7, key >> 3)
    else:
        raise _Malformed(f"wire type {wire}")
    if pos > len(data):
        raise _Malformed("truncated field")
    return pos


def decode(data: bytes, layout: dict[int, str]) -> dict[int, Any] | None:
    """A proto3 message whose fields are ``layout``'s (number -> "enum",
    "uint64" or "string"); None when it does not decode. Unknown fields are
    skipped, and the last occurrence of a field wins."""
    out: dict[int, Any] = {}
    pos = 0
    try:
        while pos < len(data):
            key, pos = read_varint(data, pos)
            number, wire = key >> 3, key & 7
            if number == 0:
                return None
            kind = layout.get(number)
            if kind in ("enum", "uint64"):
                if wire != 0:
                    return None
                v, pos = read_varint(data, pos)
                if kind == "enum":
                    v &= (1 << 64) - 1
                    v = v - (1 << 64) if v >= 1 << 63 else v
                    v = ((v + (1 << 31)) % (1 << 32)) - (1 << 31)  # int32
                out[number] = v
            elif kind == "string":
                if wire != 2:
                    return None
                n, pos = read_varint(data, pos)
                if pos + n > len(data):
                    return None
                out[number] = data[pos:pos + n].decode("utf-8")
                pos += n
            else:
                pos = _skip(data, pos, wire, number)
    except (_Malformed, UnicodeDecodeError):
        return None
    return out


STATUS_LAYOUT = {1: "enum", 2: "string", 3: "uint64"}
CHECK_LAYOUT = {1: "enum", 2: "string", 3: "uint64"}
FAULT_LAYOUT = {1: "string", 2: "enum", 3: "string", 4: "uint64"}


def status_level(payload: bytes) -> Level:
    """A status payload's level (§2.6): unknown when UNSPECIFIED or not
    listed, undecodable when it does not decode as ``health.v1.Status``."""
    m = decode(payload, STATUS_LAYOUT)
    return Unknown("undecodable") if m is None else level_of(m.get(1, UNSPECIFIED))  # type: ignore[return-value]


def check_level(payload: bytes) -> Level:
    m = decode(payload, CHECK_LAYOUT)
    return Unknown("undecodable") if m is None else level_of(m.get(1, UNSPECIFIED))  # type: ignore[return-value]


def decode_fault(payload: bytes) -> dict[str, Any] | None:
    m = decode(payload, FAULT_LAYOUT)
    if m is None:
        return None
    return {"code": m.get(1, ""), "level": m.get(2, UNSPECIFIED), "detail": m.get(3, ""), "at_ns": m.get(4, 0)}


def decode_status(payload: bytes) -> dict[str, Any] | None:
    m = decode(payload, STATUS_LAYOUT)
    return None if m is None else {"level": m.get(1, UNSPECIFIED), "reason": m.get(2, ""), "since_ns": m.get(3, 0)}


# -- the owner half ---------------------------------------------------------------------

class HealthRuleError(ValueError):
    """A put that would break §2.2 or §2.10, refused before it is made."""


class HealthOwner:
    """A service's ``health.v1`` (§2.3), over :class:`zk2py.owner.Owner`:
    ``owner`` is the service, built with the health contract and any
    others, and the status it holds at start is put before step 4."""

    def __init__(self, system: str, service: str, *, contracts: list[Any] | None = None,
                 level: int = UNSPECIFIED, reason: str = "starting", fault_period_s: float | None = None,
                 clock_ns: Any = None, **owner_kw: Any):
        from .contract import load_contract
        from .owner import Owner

        self.contract = load_contract(CONTRACT)
        if not self.contract.valid:
            raise ValueError(f"{CONTRACT}: {self.contract.codes}")
        self.level, self.reason = level, reason
        self.clock_ns = clock_ns or time.time_ns
        self.since_ns = self.clock_ns()
        self.fault_period_s = fault_period_s
        self.checks: dict[str, int] = {}
        self.faults: list[dict[str, Any]] = []
        self.owner = Owner(system, service, [self.contract, *(contracts or [])],
                           initial={f"{IFACE}/state/status": status(level, reason, self.since_ns)}, **owner_kw)
        self.owner.on_guard = self._guard
        self._repeat: threading.Thread | None = None
        self._stop = threading.Event()
        self._lock = threading.RLock()

    # keys
    def key(self, rel: str) -> str:
        return f"zk2/{self.owner.system}/{self.owner.service}/{IFACE}/{rel}"

    @property
    def status_key(self) -> str:
        return self.key("state/status")

    def check_key(self, name: str) -> str:
        from .slug import slug

        return self.key(f"state/checks/{slug(name)}")

    def start(self) -> None:
        self.owner.start()

    def close(self) -> None:
        """The status is left: "When it closes, it leaves the status" (§2.3)."""
        self._stop.set()
        self.owner.close()

    # §2.2 and §2.3
    def _worst_check(self, without: str | None = None) -> int:
        levels = [lv for n, lv in self.checks.items() if n != without and lv in NAMES]
        return max(levels, key=lambda lv: RANK[NAMES[lv]]) if levels else OK

    def set_status(self, level: int, reason: str = "") -> None:
        """Put the status. ``since_ns`` moves only when the level changes. A
        level better than the worst current check is refused (§2.2)."""
        with self._lock:
            if level in NAMES and self.checks:
                w = self._worst_check()
                if worse(NAMES[w], NAMES[level]):
                    raise HealthRuleError(f"status {NAMES[level]} would be better than a check at {NAMES[w]} (§2.2)")
            if level != self.level:
                self.since_ns = self.clock_ns()
            self.level, self.reason = level, reason
            self.owner.set_state(self.status_key, status(level, reason, self.since_ns))

    def set_check(self, name: str, level: int, detail: str = "") -> None:
        """Put a check on change. "A check that gets worse than the status:
        the status first, then the check" (§2.2): the status is put at the
        check's level, its reason naming the check, before the check."""
        with self._lock:
            if level in NAMES and self.level in NAMES and worse(NAMES[level], NAMES[self.level]):
                self.set_status(level, f"check {name}: {detail or NAMES[level]}")
            self.checks[name] = level
            self.owner.set_state(self.check_key(name), check(level, detail, self.clock_ns()))

    def retire_check(self, name: str) -> None:
        """Delete a retired check (core S3). The status, if it may improve,
        is the application's to put after (§2.2)."""
        with self._lock:
            self.checks.pop(name, None)
            self.owner.delete_state(self.check_key(name))

    def publish_fault(self, code: str, level: int, detail: str = "") -> None:
        """A fault: an occurrence (§2.3), its code of §2.10's form."""
        if code_class(code) == "malformed":
            raise HealthRuleError(f"fault code {code!r} is not [a-z][a-z0-9_]* (§2.10)")
        at = self.clock_ns()
        # §2.5 (0.2): "An owner that sets the stamp itself MAY, from the
        # clock it mints its state stamps with". zk2py does when that clock
        # is set apart from its session's (a test's offset clock), so the
        # offset stamps its faults as it stamps its state.
        stamp = self.owner.clock() if self.owner.clock is not None else None
        self.owner.publish(self.key("stream/faults"), fault(code, level, detail, at), timestamp=stamp)
        self.faults.append({"code": code, "level": level, "detail": detail, "at_ns": at})

    # §2.5
    def fault_period(self) -> float:
        """The repeat's period (§2.5, 0.9): the one given, else the period of
        the owner's heartbeat covering health.v1, 30 s at most."""
        if self.fault_period_s is not None:
            return self.fault_period_s
        from . import freshness_v2

        lo = self.owner.hb_layouts.get(IFACE)
        p = None if lo is None else freshness_v2.period_ns(lo)
        return FAULT_PERIOD_S if p is None else min(FAULT_PERIOD_S, p / 1e9)

    def _guard(self, held: bool, offset_ns: int) -> None:
        if not held:
            self._stop.set()
            return
        self._stop = threading.Event()
        self.publish_fault("clock_ahead", FAILED, f"the clock is {offset_ns / 1e9:.3f} s ahead of its router")
        stop = self._stop

        period = self.fault_period()

        def repeat() -> None:
            # §2.5 (0.9): "While the guard holds, the owner SHOULD publish it
            # again at least once per period of its heartbeat covering
            # health.v1 (freshness.v2 §2.4), 30 s at most".
            while not stop.wait(period):
                if not self.owner.ahead:
                    return
                self.publish_fault("clock_ahead", FAILED,
                                   f"the clock is still ahead of its router (last measured {offset_ns / 1e9:.3f} s)")

        self._repeat = threading.Thread(target=repeat, daemon=True)
        self._repeat.start()


# -- the reader half on a bus (§2.4, §2.7, §2.11) -----------------------------------

def status_agrees(r: Reading) -> str:
    """§5, "Does its status agree with its checks?": ``yes`` a fresh status
    at a level and no current check worse; ``no`` a current check worse
    than a fresh status at a level (a finding, from two readings a grace
    apart, §2.2); otherwise ``unobservable``, or ``not_asked`` as the first
    question's."""
    a = judge(r)
    if a.verdict == NOT_ASKED:
        return NOT_ASKED
    if a.reason == "inconsistent":
        return "no"
    v = fr.judge("state", r.horizon, list(r.observations or []))
    if v.verdict != fr.FRESH or not isinstance(r.level, str) or r.checks is None:
        return UNOBSERVABLE
    return "yes"


_STANDARD: list[Any] = []


def standard() -> Any:
    """The standard contract (§3), loaded once."""
    from .contract import load_contract

    if not _STANDARD:
        c = load_contract(CONTRACT)
        if not c.valid:
            raise ValueError(f"{CONTRACT}: {c.codes}")
        _STANDARD.append(c)
    return _STANDARD[0]


def read_near(tool: Any, address: str, *, subscriber: fr.Subscriber | None = None,
              trust: fr.ClockTrust | None = None, get: bool = True,
              timeout: float = 1.0, contracts: list[Any] | None = None) -> tuple[Reading, dict[str, Any]]:
    """One reading of ``address`` (``<system>/<service>``) on the near side,
    for §2.11: its presence (observer §3), its descriptor (§2.7, the interface
    token playing no part), the status as ``subscriber`` saw it (a present,
    listed owner holds one, §2.3, so its silence ages it) and as a GET over
    ``health.v1/state/**`` answered it (core S2, aged against ``trust``),
    and the checks that GET answered (§2.4). The GET reads the owner's
    revision among ``contracts``, the standard contract where none is
    given (core 0.102 §4.2), and the status is judged at its horizon
    (§2.4, 0.12). Returns the reading and what was read."""
    import json

    from . import live
    from . import seed as sd
    from .slug import unslug

    info: dict[str, Any] = {}
    pres = live.list_presence(tool, f"zk2/{address}/@zk/**")
    info["presence"] = pres
    if pres.instances:
        presence = "present"
    elif pres.complete:
        presence = "absent"
    else:
        presence = "incomplete"
    descriptor = None
    horizon = HORIZON
    if presence == "present":
        inst = pres.instances[0]["instance"]
        d = live.get_descriptor(tool, f"zk2/{address}/@zk/instance/{inst}", timeout=timeout)
        if len(d) == 1 and d[0].ok:
            doc = json.loads(d[0].payload)
            info["descriptor"] = doc
            entry = next((e for e in doc.get("interfaces") or [] if e.get("iface") == IFACE), None)
            descriptor = {"lists": False} if entry is None else {"lists": True, "token": entry.get("token", True)}
            horizon = horizon_named(IFACE, doc, revisions(tool, IFACE, [standard(), *(contracts or [])], timeout))
    status_key = f"zk2/{address}/{IFACE}/state/status"
    observations: list[Any] = []
    # The status as a late joiner holds it: the subscription's samples and
    # the GET's reply merged by core §4.2, the newer by the owner's stamp,
    # across two ids too (observer §4.1, 0.10; round 91). Round 90 took the
    # subscription's last put by arrival, which an old epoch's late value
    # could displace.
    arrivals: list[tuple[Any, bool, bytes]] = []
    if subscriber is not None:
        observations.append(subscriber.observation(status_key))
        arrivals += [(sd.Mark(x.inband, sd.Stamp.of(x.stamp)), x.kind == "delete", x.payload)
                     for x in subscriber.of(status_key) if x.refusal is None]
    checks = None
    if get:
        # core 0.102 §4.2 (review-bot on #1100, 2): the owner's revision read
        # by its descriptors, so that a stray reply_del is never merged
        from . import seed_snapshot as ss

        st = live.get_state(tool, f"zk2/{address}/{IFACE}/state/**", timeout=timeout,
                            revision=ss.ByDescriptor(contracts if contracts is not None else [standard()]))
        info["replies"] = st.replies
        mine = [x for x in st.replies if x.key == status_key]
        if mine:
            x = mine[-1]
            # core 0.100: the status, a freshness.v2 state, is a snapshot's
            # entry, aged by its confirmation (freshness.v2 0.7 §2.6) from
            # epoch 0: this reader holds no catalog
            got = fr.reading_of(x, 0, bool(st.complete_for(status_key)) or x.snapshot_key is None)
            arrivals.append((sd.Mark(x.inband, sd.Stamp.of(x.stamp)), x.deleted, x.payload))
        else:
            got = fr.GetReading(None)
        info["status_reading"] = got
        observations.append(got.observation(trust or fr.ClockTrust()))
        prefix = f"zk2/{address}/{IFACE}/state/checks/"
        checks = [(unslug(x.key[len(prefix):]) or x.key[len(prefix):], check_level(x.payload))
                  for x in st.replies if x.key.startswith(prefix) and not x.deleted]
    held = sd.merged(arrivals)
    payload = None if held is None or held[1] else held[2]
    level = None if payload is None else status_level(payload)
    # observer §4.1 (0.11): the bound's count, reported; None with no
    # subscription, which holds nothing and forgets nothing
    forgotten, info["bound"] = (0, None) if subscriber is None else subscriber.bound()
    return Reading(presence, descriptor, None, observations, level, checks, forgotten, horizon), info


def read_across(subscriber: fr.Subscriber, address: str, status_crosses: bool) -> Reading:
    """A reading across a constrained face (§2.8): presence and descriptors
    do not cross, and the deployment's word says whether the face lets
    ``state/status`` cross. Only the subscriber's observation is had."""
    status_key = f"zk2/{address}/{IFACE}/state/status"
    last = [x for x in subscriber.of(status_key) if x.kind == "put"]
    return Reading("across_face", None, {"status_crosses": status_crosses},
                   [subscriber.observation(status_key)], status_level(last[-1].payload) if last else None, None,
                   subscriber.forgotten)
