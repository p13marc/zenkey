"""Core §5.1 (0.122, #1212): a call's deadline (O8) and the attachment that
carries it beside the call's claim (O7), ``conformance/calls/``.

**The two forms.** "A request's attachment says three things of its call,
each optional: who claims to make it (`actor`), the caller's id for it
(`request_id`), and its deadline (`not_after`, O8). It has two forms, told
apart by their first byte."
- **JSON:** "a JSON object. Its `actor` and `request_id` are strings. Its
  `not_after` is the deadline in whole seconds since the Unix epoch. It is
  an integer as §8.6 defines one, from 0 to 2^53 − 1. Other members are
  ignored."
- **Compact:** "exactly 5 bytes: `0x00`, then the deadline as an unsigned
  32-bit integer, big-endian. It counts whole seconds from the deployment
  epoch (§7.6)." "No JSON text begins with `0x00` (RFC 8259), so the first
  byte tells the forms apart."

**Writing** (:func:`write`). "A caller MUST write the JSON form on a call
that carries an `actor` or a `request_id`. A caller given no catalog (§8.6)
MUST write the JSON form too: nothing would tell its owner which epoch a
compact deadline counts from. A caller given a catalog SHOULD write the
compact form on a call that carries a deadline alone. A deadline before the
deployment epoch, or 2^32 seconds or more after it, has no compact form."

**Reading** (:func:`read`). "An owner MUST read both forms. It counts a
compact deadline from its own deployment epoch: its catalog's, or 0 with
none (§7.6)." "The deadline is read first, and alone. An attachment states
one when its first byte is `0x00`, or when it is a JSON object with a
`not_after` member": "a first byte of `0x00` on any length but 5 is a
deadline the owner cannot read (`length`)", and "so is a `not_after` that is
no such integer" (`not_after`). "The claim is read next. An owner reads
`actor` and `request_id` only from a JSON object where each, when present,
is a string. A member of another type, `null` included, leaves both unread.
It does not touch the deadline." "No metadata": no attachment, "bytes that
are no JSON text and do not begin with `0x00`", and "a JSON value that is
not an object".

**The deadline** (:func:`state`, :func:`may_send`, :func:`judge`). "A caller
MUST NOT state one there later than `expires_ms` after it makes the call,
rounded up to the whole second. It MAY state a sooner one", and it "MUST NOT
send a call, a retry included, once its deadline has passed by its own
clock". "An owner MUST refuse with `invalid_request` a call that states a
deadline it cannot read …, and a call to an expiring operation that states
none. A deadline has passed by more than the clock tolerance (O8) when the
owner's clock reads later than the deadline plus the tolerance." "An owner
whose clock is unknown, or held ahead by its clock guard (§4.3, "Ahead"),
MUST NOT refuse a call with `expired`. It runs the call, as an owner did
before deadlines."

Standard library only. Nothing here is shared with the readings the
fixtures were computed by, which are kept out of the repository.
"""

from __future__ import annotations

import json
import re
from typing import Any

#: "exactly 5 bytes, `0x00 · t32`"
COMPACT_LEAD = 0x00
COMPACT_LEN = 5
#: "an integer (§8.6), from 0 to 2^53 − 1"
NOT_AFTER_MAX = 2**53 - 1
#: "The clock tolerance is the HLC's delta (§4.1): 500 ms, unless the
#: deployment's routers run with another."
TOLERANCE_MS = 500

#: core §8.6: an integer is "a JSON number written as digits alone"
_DIGITS = re.compile(r"[0-9]+")


class Refused(ValueError):
    """A deadline an owner cannot read, with the text's token."""

    def __init__(self, token: str, reason: str) -> None:
        super().__init__(f"{token}: {reason}")
        self.token = token


class _Number:
    """A JSON number as it was spelled, so "digits alone" is read from the
    text and never from a float."""

    def __init__(self, text: str) -> None:
        self.text = text


def _no_constant(text: str) -> Any:
    """``json.loads`` takes ``NaN``, ``Infinity`` and ``-Infinity``, which
    RFC 8259 has none of: bytes that hold one are "no JSON text", and state
    no metadata."""
    raise ValueError(f"{text} is no JSON value (RFC 8259)")


def read(attachment: bytes, epoch: int) -> dict[str, Any]:
    """An attachment as its owner reads it: ``{"claim", "not_after"}``, the
    claim ``{"actor", "request_id"}`` or ``None`` where it is not read, the
    deadline in whole seconds since the Unix epoch or ``None``.
    :class:`Refused` for a deadline the owner cannot read."""
    if attachment[:1] == bytes([COMPACT_LEAD]):
        if len(attachment) != COMPACT_LEN:
            raise Refused("length", f"0x00 begins a compact deadline of 5 bytes, not {len(attachment)}")
        return {"claim": None, "not_after": epoch + int.from_bytes(attachment[1:], "big")}
    try:
        value = json.loads(attachment.decode("utf-8"), parse_int=_Number, parse_float=_Number,
                           parse_constant=_no_constant)
    except ValueError:  # UnicodeDecodeError is one
        return {"claim": None, "not_after": None}
    if not isinstance(value, dict):
        return {"claim": None, "not_after": None}
    not_after = None
    if "not_after" in value:
        n = value["not_after"]
        if not isinstance(n, _Number) or _DIGITS.fullmatch(n.text) is None or int(n.text) > NOT_AFTER_MAX:
            raise Refused("not_after", "no integer from 0 to 2^53 - 1")
        not_after = int(n.text)
    members = [value.get(k) for k in ("actor", "request_id") if k in value]
    claim = None
    if all(isinstance(m, str) for m in members):
        claim = {k: value.get(k) for k in ("actor", "request_id")}
    return {"claim": claim, "not_after": not_after}


def write(actor: str | None, request_id: str | None, claim: bool, not_after: int | None,
          catalog_epoch: int | None) -> tuple[str | None, Any]:
    """What a caller writes: ``("compact", bytes)``, ``("json", object)`` or
    ``(None, None)`` for no attachment. ``claim`` says whether the call
    carries call metadata at all: one with neither member is ``{}`` where
    there is no deadline, and carries nothing beside one."""
    names = actor is not None or request_id is not None
    if not names and not_after is not None and catalog_epoch is not None \
            and 0 <= not_after - catalog_epoch < 2**32:
        return "compact", bytes([COMPACT_LEAD]) + (not_after - catalog_epoch).to_bytes(4, "big")
    if not_after is None and not claim:
        return None, None
    value: dict[str, Any] = {}
    if actor is not None:
        value["actor"] = actor
    if request_id is not None:
        value["request_id"] = request_id
    if not_after is not None:
        value["not_after"] = not_after
    return "json", value


def state(made_ms: int, expires_ms: int | None, within_ms: int | None, at_ms: int | None) -> int | None:
    """The deadline a caller states on a call made at ``made_ms``: "A caller
    MUST NOT state one there later than `expires_ms` after it makes the
    call, rounded up to the whole second. It MAY state a sooner one", so the
    soonest of the three, rounded up; ``None`` with none of them."""
    bounds = [made_ms + d for d in (expires_ms, within_ms) if d is not None]
    if at_ms is not None:
        bounds.append(at_ms)
    if not bounds:
        return None
    return (min(bounds) + 999) // 1000


def may_send(now_ms: int, not_after: int) -> bool:
    """"A caller MUST NOT send a call, a retry included, once its deadline
    has passed by its own clock.\""""
    return now_ms <= not_after * 1000


def judge(clock: int | str, call: int | str | None, expiring: bool, tolerance_ms: int = TOLERANCE_MS) -> str:
    """An owner's judgement before any handler runs: ``run``, ``expired``,
    ``invalid_request`` or ``run_untrusted``. ``clock`` is its clock in
    milliseconds since the Unix epoch, ``"unknown"`` or ``"ahead"``;
    ``call`` the call's deadline, ``None`` for none, ``"unreadable"`` for one
    :func:`read` refuses."""
    if call == "unreadable" or (call is None and expiring):
        return "invalid_request"
    if call is None:
        return "run"
    assert isinstance(call, int)
    if isinstance(clock, str):
        if clock not in ("unknown", "ahead"):
            raise ValueError(f"no such clock: {clock!r}")
        # "It runs the call, as an owner did before deadlines."
        return "run_untrusted"
    return "expired" if clock > call * 1000 + tolerance_ms else "run"
