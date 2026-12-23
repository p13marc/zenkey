"""A generic watcher: ``python -m zk2py.echo_tool -c ENDPOINT [--for SECS]
[--count N] [--format json|ndjson] [--contracts FILE]… [--epoch SECS |
--catalog FILE] [--across-face SYSTEM/SERVICE]… [SELECTOR]`` (#609, rounds
83 and 84; packed records since the mend after round 94; across a face and
the catalog since round 95).

Written from ``spec/observer.md`` §8.1 and §8.2 (text 0.2; the medium, text
0.3, F-292) and ``spec/scenarios/grammar.md`` §1 step 5 (core 0.59, F-287),
as a tool's implementer reads them. It subscribes to ``SELECTOR``,
base-relative and in no namespace (``zk2/**`` by default), on a callback
(observer §3.1's handlers bind no data subscriber, but a callback keeps
nothing bounded), for ``--for`` seconds or until ``--count`` samples.

With ``--format json``, the default, it prints one JSON document:

- ``samples``: each sample as it arrived, its key, its kind token where the
  key parses as zk2 (core §1.1), its byte count and its encoding. A key that
  is not zk2 is a fact, not an error (observer §8.1): shown, with its kind
  ``null`` and ``zk2`` false. Each put's payload is **sniffed**
  (``sniffed``, :func:`zk2py.decoding.sniff`): a structural rendering, JSON,
  CBOR, text or hexadecimal, since the tool holds no declared type for it.
  ``declared_type`` says which case that is and where it stopped resolving
  the key (:func:`zk2py.decoding.unheld`): "A payload whose declared type
  the tool does not hold is sniffed (§8.1). That is a foreign key's, or a
  zk2 key's whose contract is not in hand or is unavailable (§2). The tool
  says which, naming where it stopped resolving the key" (observer §7.3,
  text 0.12, F-406). The tool reads no descriptor and holds no contract, so
  every zk2 data key stops at its contract, not in hand;
- ``scope``: the selector, the kind tokens it **watches** (the plain kinds
  ``stream``, ``state`` and ``events`` it reaches, and any verbatim kind it
  names), and the verbatim kinds it **excludes** (:func:`zk2py.live.blind_spots`),
  with the sentence observer §8.2 asks of it: "A tool that offers a
  wildcard scope either names the verbatim kinds it watches beside it, or
  states that they are excluded, in every medium it writes: a field of its
  report, or, for a stream of rows that has no place for one (NDJSON), its
  standard error." The same sentence goes to standard error before it
  listens, so a person reading either medium has it.

With ``--format ndjson`` it prints each sample as one JSON line as it
arrives, the rows of ``samples`` and nothing else: a stream of rows has no
place for the scope, so standard error states it (:func:`scope_line`),
before the first row, whatever the format (observer §8.2, text 0.3).

zenoh's callback only queues each row (:class:`Rows`); the main thread
writes them, so a reader slow to take standard output never stalls the
session's delivery. A write that fails (a closed pipe, any ``OSError``)
ends the run: the tool says on standard error that the stream was cut and
exits 2, never 0 on a truncated stream (review-bot on PR #955).

At its start it says on standard error what its ``RLIMIT_MEMLOCK`` admits
(observer §7.4, :func:`zk2py.live.memlock_said`; round 89).

Without ``--contracts`` it holds no contract, so every payload is one whose
declared type it does not hold, which it sniffs as observer §7.3 says.

**Packed records** (observer §7.3, text 0.16; core §7.6). Each
``--contracts`` file is one revision the tool holds of its interface, at
most one per interface, since the tool reads no descriptor to choose
between two. A zk2 data key whose interface it holds and whose resource is
of a ``packed`` type is read through that type's layout, under the tag its
envelope's CH carried: ``decoded`` is the record's JSON reading, and one
the layout refuses, or that came in no envelope, is ``undecodable``, the
refusal named. ``declared_type`` names the type ``packed:<name>``, decoded
or not. Its ``time`` fields are read under ``--epoch``, the deployment's,
0, the Unix epoch, where it states none. A held type of another kind is
still sniffed, and ``declared_type`` says so: decoding protobuf and JSON
Schema types field by field needs more than zk2py's echo holds (README,
"What it does not cover").

**A heartbeat** (observer §7.3, text 0.20; round 97) is never read as a
record of its resource's type, and never sniffed: its row's ``heartbeat``
reads its body with the covered revision's collections when that revision
is held (``--contracts``), and otherwise shows it by its envelope, its form,
the interface it covers and its size (:func:`heartbeat_of`).

**A frame** (observer §7.6, text 0.21; round 97): with its frame resource's
contract held, each frame key's frames are read in arrival order by one
:class:`zk2py.frame.Reader`, the row's ``frame`` each record at its seq and
time (a scheduled one with its ``after_ms`` and ``jitter_ms``, never as
measured), every field in its state (``within`` with its delta, ``unknown``
with why, ``unknown`` and ``absent`` with no value). A mutation or a body
the layout refuses is ``undecodable``, named. Without the declaration a
frame is shown by its envelope, its run, its seq and its size, its body
never sniffed.

**Across a constrained face** (core §8.5, 0.78; observer §7.5, text 0.18).
``--across-face SYSTEM/SERVICE``, repeatable, needs ``--contracts`` and no
``SELECTOR``: the tool subscribes by the scopes the contracts in hand give
for those addresses, each concrete resource by its exact key and each
template by its selector, an event's occurrence chunk a wildcard
(:func:`zk2py.face.scopes`), one subscriber each. No descriptor crosses, so
the addresses and their contracts are the deployment's word. The scope says
what it excludes: operations, control keys, ``@adv``, and every key no held
contract declares there (observer §8.2).

**Across a face, its far side** (core §8.1, §8.5 at 0.91; observer §7.5 at
0.23; round 99). ``--face-policy F --face NAME`` beside ``--across-face``:
the session runs the face's ``[transport]`` where its own link is on the
face (link.v2 0.47 §2.20), and where the face's medium
repairs no lost frame (``arq = false``) each scope with a horizon is
declared again after two of its horizons of silence, its transport up
(:class:`zk2py.far_side.Redeclaring`). Each declaration made again is said
on stderr and counted in the report's notes; silence stays silence.

**A catalog** (core §8.6, 0.79). ``--catalog FILE`` is the deployment's
catalog, read as §8.6 reads one; a refused one is refused input, exit 2,
naming the refusal. Its epoch is the one packed ``time`` fields are read
under, in place of ``--epoch``: across a face, which catalog an owner writes
under is the deployment's word.

It judges nothing, so it exits 0 once it has watched, and 2 when it could
not (the session did not open, the selector is not a key expression, or
its standard output refused a write).
"""

from __future__ import annotations

import argparse
import json
import queue
import sys
import threading
import time
from typing import Any, Callable, TextIO

from . import decoding, live

#: The plain kinds by the data form's key (core §1.1: the kind token at
#: position 5, then one resource chunk or more; an event's last chunk is
#: its occurrence chunk, core §2.6). A selector watches a kind when it intersects its
#: form, by zenoh's intersection.
PLAIN_REACH = (
    ("stream", "zk2/*/*/*/stream/*/**"),
    ("state", "zk2/*/*/*/state/*/**"),
    ("events", "zk2/*/*/*/events/*/**"),
)


def scope_of(selector: str) -> dict[str, Any]:
    """Observer §8.2 for one base-relative selector: the kind tokens it
    watches, the verbatim kinds it excludes, and what a tool says of them."""
    import zenoh

    sel = zenoh.KeyExpr(selector)
    excluded = live.blind_spots(selector)
    watched = [k for k, form in PLAIN_REACH if sel.intersects(zenoh.KeyExpr(form))] + [
        k for k, _ in live.VERBATIM_REACH if k not in excluded]
    if excluded:
        says = (f"{selector} excludes {', '.join(excluded)}: `*` and `**` never match a verbatim chunk, so what it "
                f"does not show of them is out of its reach, not absent (observer §8.2; core §1.3)")
    else:
        says = f"{selector} excludes no verbatim kind (observer §8.2)"
    return {"selector": selector, "watched": watched, "excluded": excluded, "says": says}


def face_scope(selectors: list[str], addresses: list[str]) -> dict[str, Any]:
    """Observer §8.2 for observer §7.5's scopes: what they watch and what
    they exclude."""
    watched = sorted({sel.split("/")[4] for sel in selectors if len(sel.split("/")) > 4})
    says = (f"across a constrained face, {len(selectors)} scopes from the contracts in hand at "
            f"{', '.join(addresses)}: each concrete resource by its exact key and each template by its selector "
            "(observer §7.5); they exclude operations (@op), control keys (@zk), @adv sidecars, and every key no "
            "held contract declares at those addresses (observer §8.2)")
    return {"selector": None, "selectors": selectors, "across_face": addresses, "watched": watched,
            "excluded": ["@op", "@zk", "@adv"], "says": says}


def scope_line(scope: dict[str, Any]) -> str:
    """What standard error says of a scope, in every format: what it
    watches and what it excludes (observer §8.2). In NDJSON it is the only
    medium that says it."""
    return f"echo: watching {', '.join(scope['watched']) or 'no kind'}; {scope['says']}"


class Held:
    """The contracts a tool holds (``--contracts``): what each zk2 data key's
    resource declares. Several revisions of one interface may be held
    (observer 0.29 §7.5, round 106): no descriptor names the owner's, so each
    sample is read with "the revision chosen in this order", by the
    deployment's word, then CH's tag, then the catalog's latest
    (:meth:`choose`, :func:`zk2py.across.revision_of_key`). ``by_iface``
    keeps the one revision of an interface held once."""

    def __init__(self, contracts: list[Any], catalog: Any = None) -> None:
        from . import across, templates

        self.catalog = catalog
        self.revisions: dict[str, Any] = {c.fingerprint: across.Revision.of_contract(c) for c in contracts}
        self.contracts = list(contracts)
        groups: dict[str, list[Any]] = {}
        for c in contracts:
            groups.setdefault(c.interface, []).append(c)
        self.by_iface: dict[str, Any] = {i: cs[0] for i, cs in groups.items() if len(cs) == 1}
        self.several = {i for i, cs in groups.items() if len(cs) > 1}
        #: one frame reader per frame key heard (observer §7.6)
        self.readers: dict[str, Any] = {}
        self._templates = {
            name: [(templates.parse_template(r["template"]), r) for r in c.canonical["resources"]]
            for name, c in self.by_iface.items()}

    def choose(self, key: str, ch: int, size: int) -> Any:
        """Observer §7.5's "The revision of a key" for a put on ``key`` whose
        CH is ``ch``: a :class:`zk2py.across.Choice`."""
        from . import across

        return across.revision_of_key(key, ch, size, self.revisions, self.catalog)

    def contract(self, fingerprint: str) -> Any:
        return self.revisions[fingerprint].contract

    def resource(self, parsed: dict[str, Any]) -> tuple[Any, dict[str, Any]] | None:
        """The (contract, resource) a parsed data key is a sample of, or
        None where its interface is not held or no resource declares it."""
        from . import templates

        c = self.by_iface.get(parsed["iface"])
        if c is None:
            return None
        chunks = parsed["resource"][:-1] if parsed["token"] == "events" else parsed["resource"]
        rows = [(t, r) for t, r in self._templates[parsed["iface"]] if r["token"] == parsed["token"]]
        best = templates.resolve([t for t, _ in rows], chunks)
        if best is None:
            return None
        return c, next(r for t, r in rows if t is best[0])

    def frame_reader(self, key: str, c: Any, r: dict[str, Any]) -> Any:
        """The one :class:`zk2py.frame.Reader` of a frame key, which reads its
        frames in the order they arrive (observer §7.6), or None where the
        resource's layout does not resolve."""
        from . import frame

        if key not in self.readers:
            lo = frame.layout_of(c, r)
            self.readers[key] = None if lo is None else frame.Reader(lo)
        return self.readers[key]


def heartbeat_of(key: str, read: Any, size: int, held: "Held | None") -> dict[str, Any]:
    """A heartbeat's row member (observer §7.3, text 0.20): "A tool MUST NOT
    decode, render or judge a heartbeat's body as a record of its resource's
    type." With the covered revision held it reads the body with that
    revision's collections, and shows what it vouches for; a body of another
    revision's tag, or one §7.5 refuses, is named. Without it, "it shows the
    heartbeat by its envelope: its form, the interface it covers and its
    size". The body is never sniffed."""
    from . import heartbeat

    covers = key.split("/")[-1]
    out: dict[str, Any] = {"form": "heartbeat", "covers": covers, "bytes": size, "vouches": None}
    c = None if held is None else held.by_iface.get(covers)
    if held is not None and covers in held.several:
        # observer 0.29 §7.5: "A heartbeat's revisions are those of that
        # interface whose contracts use freshness.v2"; chosen by CH's tag
        ch = held.choose(key, (6 << 5) | (16 if read.stamp is not None and read.stamp.width == 32 else 0) | read.tag,
                         size)
        c = None if ch.revision is None else held.contract(ch.revision)
    if c is None:
        out["says"] = (f"a heartbeat covering {covers}: its covered revision is not held, so it is shown by its "
                       "envelope, its form, the interface it covers and its size (observer §7.3)")
        return out
    lo = heartbeat.layout_of(c.canonical, c.fingerprint)
    if read.tag != lo.tag:
        out["says"] = (f"a heartbeat of another revision of {covers}: CH's tag {read.tag} is not the held "
                       f"revision's {lo.tag}, so it is shown by its envelope (freshness.v2 §2.5 step 1)")
        return out
    try:
        out["vouches"] = heartbeat.read(lo, read.record or b"")
        # freshness.v2 0.12 §5: "A tool that shows a heartbeat's time shows
        # the ahead time as ahead: never as unknown, and never as an
        # instant. It shows the unknown time as unknown, never as the epoch."
        out["clock"] = heartbeat.reading_of(out["vouches"]["time"])
        out["says"] = (f"read with the held revision of {covers}'s collections (observer §7.3); its time is "
                       + {"instant": "an instant", "unknown": "unknown: its owner's clock reads no instant the "
                          "epoch codes, or its owner does not trust it", "ahead": "ahead: its owner's clock guard "
                          "held when it wrote it"}
                       [out["clock"]] + " (core §7.5)")
    except heartbeat.Refused as e:
        out["says"] = f"undecodable: the body is refused ({e.token}, core §7.5)"
    return out


def is_owner_heartbeat_key(key: str) -> bool:
    """freshness.v2 0.9 §3: ``zk2/<system>/<service>/freshness.v2/stream/heartbeats/<class>``.
    "A reader tells an owner heartbeat from a heartbeat by its key, never by
    its bytes." """
    c = key.split("/")
    return len(c) == 7 and c[0] == "zk2" and c[3:6] == ["freshness.v2", "stream", "heartbeats"]


def owner_heartbeat_of(key: str, read: Any, size: int, held: "Held | None") -> dict[str, Any]:
    """An owner heartbeat's row member (observer 0.34 §7.3, §7.5). "A tool
    needs no contract to show its groups, each by its index, its tag and its
    size. Given a catalog, it shows what a group vouches for with the
    revision the group's index names." §7.5: "A tool MUST read an owner
    heartbeat's group with the revision its index names in the catalog the
    tool was given, as core §8.6 reads an index, and never with one these
    steps would choose." "The tag is its check … Where they differ it says
    so, and shows the group by its envelope". "By its envelope is by its
    index, its tag and its size. A tool shows so each group it cannot read:
    every group where it was given no catalog, one whose index core §8.6
    refuses, and one whose revision it does not hold. It reads the put's
    other groups all the same." The body is never sniffed."""
    from . import catalog as cat
    from . import heartbeat, owner_heartbeat as oh

    out: dict[str, Any] = {"form": "owner_heartbeat", "class": key.split("/")[-1], "bytes": size, "groups": None}
    if read.tag != 0:
        out["says"] = f"undecodable: CH's tag is {read.tag}, and an owner heartbeat's is 0 (tag, core §7.5)"
        return out
    try:
        body = oh.read_body(read.record or b"")
    except oh.Refused as e:
        out["says"] = f"undecodable: the owner heartbeat is refused whole ({e.token}, core §7.5)"
        return out
    out["time"] = body.time
    out["clock"] = heartbeat.reading_of(body.time)   # freshness.v2 0.12 §5: ahead as ahead, unknown as unknown
    catalog = None if held is None else held.catalog
    groups = []
    for g in body.groups:
        row: dict[str, Any] = {"index": g.index, "tag": g.tag, "bits": g.size, "vouches": None}
        if catalog is None:
            row["says"] = "no catalog given: shown by its index, its tag and its size"
        else:
            try:
                entry = cat.resolve([catalog], catalog.id, g.index).entry
            except cat.Refused as e:
                row["says"] = f"its index is refused ({e.token}, core §8.6): shown by its envelope"
                groups.append(row)
                continue
            assert entry is not None and held is not None
            row["iface"] = entry[0]
            rev = held.revisions.get(entry[1])
            if rev is None:
                row["says"] = f"the revision of {entry[0]} its index names is not held: shown by its envelope"
            else:
                lo = heartbeat.layout_of(rev.canonical, rev.fingerprint)
                if g.tag != lo.tag:
                    row["says"] = (f"its tag {g.tag} is not that revision's {lo.tag}: the bytes disagree with the "
                                   "deployment's word, and it is shown by its envelope")
                else:
                    try:
                        row["vouches"] = oh.read_sections(lo, g.bits)
                        row["says"] = f"read with the revision of {entry[0]} its index names in the catalog"
                    except oh.Refused as e:
                        row["says"] = f"undecodable: its sections are refused ({e.token}, core §7.5)"
        groups.append(row)
    out["groups"] = groups
    out["says"] = (f"an owner heartbeat of the class {out['class']}: {len(groups)} groups, "
                   + ("each read with the revision its index names in the catalog given, where the catalog lists "
                      "it and the tool holds it" if catalog is not None else
                      "shown by their envelopes, no catalog given") + " (observer §7.3, §7.5)")
    return out


def snapshot_of(key: str, read: Any, size: int) -> dict[str, Any]:
    """A snapshot's row member (core §7.5, 0.97): a snapshot carries "a body
    there instead, never a record of the resource's type", and "A snapshot's
    is read without the contract". So the tool reads the page with §7.5's
    reading, and shows its run, asof, index, collection and entries, each
    member's key the reply's key and its id; a body the reading refuses is
    named. The body is never decoded as the resource's type, nor sniffed.
    How a tool shows a snapshot is E2's (core 0.97's entry); zk2py shows it
    as it shows a heartbeat it cannot read whole (observer §7.3)."""
    from . import snapshot

    out: dict[str, Any] = {"form": "snapshot", "run": read.stamp.run_hex(), "asof": read.stamp.seq, "bytes": size,
                           "page": None}
    try:
        page = snapshot.read_body(read.record or b"", read.stamp.width, read.stamp.run)
    except snapshot.Refused as e:
        out["says"] = f"undecodable: the snapshot's body is refused ({e.token}, core §7.5)"
        return out
    page["members"] = [snapshot.member_key(key, e["id"]) for e in page["live"] + page["tombs"]]
    out["page"] = page
    out["says"] = ("a snapshot's page, read without the contract: its entries' records are never decoded as the "
                   "resource's type, nor sniffed (core §7.5)")
    return out


def _held_type(c: Any, r: dict[str, Any]) -> dict[str, Any]:
    """``declared_type`` for a key whose contract the tool holds."""
    t = r["type"]
    name = {"packed": f"packed:{t.get('name')}", "jsonschema": f"json:{t.get('name')}",
            "raw": t.get("media_type")}.get(t["kind"], t.get("name") or t.get("message"))
    return {"held": True, "name": name, "kind": t["kind"],
            "says": f"{c.interface}'s {r['token']}/{r['template']} declares {name}"
                    + ("" if t["kind"] == "packed" else ": zk2py's echo decodes packed types alone, so it is sniffed")}


def row_of(key: str, delete: bool, size: int, encoding: str, payload: bytes | None = None,
           attachment: bytes | None = None, held: Held | None = None, epoch: int | None = None) -> dict[str, Any]:
    """One sample's row, the same in the JSON document's ``samples`` and as
    an NDJSON line: its key, whether it is zk2, its kind token (``None``
    for a key that is not zk2, a fact and not an error, observer §8.1);
    ``declared_type``, what the tool says of a payload whose declared type
    it does not hold, which case and where it stopped resolving the key;
    and ``sniffed``, a put's payload sniffed (observer §7.3, 0.12), ``None``
    for a delete, which has none, or when no payload was handed in.

    **The envelope first** (observer §7.3, text 0.14). A sample on a zk2
    stream, state or event key under ``zenoh/bytes`` is read as core §7.5's
    envelope: ``envelope`` is its in-band stamp, a run and a seq, never a
    time (observer §8.3, 0.15), and what is sniffed is its record. A
    refused envelope is ``undecodable``, its refusal named, and its bytes
    are never sniffed. An event (core §7.5's form 4, observer 0.30) adds
    ``event``: its run and seq, its key's, and its time or that the owner's
    clock was unknown (:func:`event_of`); its record is every byte after its
    time.

    **A packed type held** (``held``, observer §7.3 at 0.16): its put is
    read through the type's layout under its envelope's tag, ``decoded``
    its JSON reading, or ``undecodable``, ``undecodable as packed:<name>:
    <token> (<why>)``, where the token is the layout's refusal, or
    ``no_envelope``, or a refused envelope's own (core §7.5); never
    sniffed. ``time`` fields under ``epoch``, 0 where none is given."""
    from . import keys, packed, zk2c

    parsed = keys.parse(key)
    read = None
    if payload is not None or delete:
        read = zk2c.read_delete(key, encoding, attachment) if delete else zk2c.read_put(key, encoding, payload)
    stamp = None if read is None or read.stamp is None else {
        "run": read.stamp.run_hex(), "seq": read.stamp.seq, "shown": str(read.stamp)}
    data_key = bool(parsed and parsed.get("form") == "data")
    choice = None
    found = None
    if held is not None and data_key and read is not None and not delete and payload is not None \
            and read.tag is not None and read.form in ("mutation", "event", "frame", "heartbeat") \
            and not (read.form == "heartbeat" and is_owner_heartbeat_key(key)):
        # (observer 0.34: "An owner heartbeat is not read by these steps …
        # never with one these steps would choose")
        # observer 0.29 §7.5: the revision chosen in three steps, CH's tag
        # checked as §7.3 says. An event (core 0.101) carries its record's
        # type's tag as a mutation does; observer 0.33 names it among the
        # steps' samples (F-512's answer)
        choice = held.choose(key, payload[0], len(read.record or b""))
        if choice.revision is not None and read.form != "heartbeat":
            from . import across

            c = held.contract(choice.revision)
            r = across.resource_for(held.revisions[choice.revision], key)
            found = None if r is None else (c, r)
    elif held is not None and data_key:
        found = held.resource(parsed)
    declared = decoding.unheld(key) if found is None else _held_type(*found)
    if choice is not None:
        declared["revision"] = choice.expect()
        if choice.revision is None:
            declared["says"] = (f"{declared.get('says', '')}; the revision of this key: "
                                + (f"none left at {choice.none}" if choice.none else
                                   f"ambiguous among {choice.ambiguous}")
                                + " (observer §7.5), so its type is not held").lstrip("; ")
        elif choice.by == "tag":
            declared["says"] = (declared.get("says", "") + f"; read with {choice.revision}, chosen by CH's tag at "
                                f"step {choice.step}: the tool's reading of CH, never the deployment's word "
                                "(observer §7.5)")
    sniffed = decoded = None
    undecodable = None if read is None or not read.refused else read.undecodable()
    rec = None
    beat = framed = None
    reader = None
    tag_refused = choice is not None and choice.refused == "tag"
    if found is not None and found[1].get("frame") is not None and not tag_refused:
        reader = held.frame_reader(key, *found)
    elif found is not None and found[1]["type"]["kind"] == "packed" and not tag_refused:
        rec = found[0].schemas.packed_record(found[1]["type"])
    elif found is not None and not tag_refused and read is not None and read.tag:
        # observer 0.29 §7.3: "A tool MUST NOT decode a record as its declared
        # type under a tag that is not that type's", 0 for any other kind
        tag_refused = True
    snap = None
    if read is not None and not delete and payload is not None and read.form == "heartbeat":
        # observer §7.3 (0.20): never read as a record, never sniffed
        # observer 0.34: an owner heartbeat "is form 6 too, told by its key
        # and never by its bytes"
        beat = owner_heartbeat_of(key, read, size, held) if is_owner_heartbeat_key(key) \
            else heartbeat_of(key, read, size, held)
    elif read is not None and not delete and payload is not None and read.form == "snapshot":
        # core §7.5 (0.97): a body, never a record of the resource's type
        snap = snapshot_of(key, read, size)
    elif reader is not None and not delete and payload is not None and read is not None:
        # observer §7.6 (0.21): a frame key's frames through one reader, in
        # arrival order; a mutation or a refused body undecodable, named
        framed = reader.read_put(read, epoch)
        if "undecodable" in framed:
            undecodable = f"undecodable as a frame of packed:{reader.layout.record.name}: {framed['undecodable']}"
        else:
            # observer §7.6 "Measured time" and §8.3: whose clock each time is on
            framed["clock"] = ("record 0's time is the owner's wall clock, from the deployment epoch, or unknown; a "
                               "measured offset is on its monotonic clock from record 0; a scheduled time is an "
                               "instant and a bound, never a measurement (observer §7.6, §8.3)")
    elif read is not None and not delete and payload is not None and read.form == "frame":
        # observer §7.6: "A frame whose declaration the tool does not hold is
        # shown by its envelope: its run, its seq and its size. Its body is
        # never sniffed as a record (§7.3)."
        framed = {"form": "frame", "run": read.stamp.run_hex(), "seq": read.stamp.seq, "bytes": size,
                  "says": "a frame whose declaration this tool does not hold: shown by its envelope, its body never "
                          "sniffed (observer §7.6)"}
    elif rec is not None and not delete and payload is not None and read is not None:
        got = packed.read_sample(rec, read, epoch)
        if got.undecodable:
            # Every refusal under a packed type is named as that type's: its
            # layout's, no envelope, and a refused envelope's own token
            # (``read_sample`` hands that token on), so a row always says
            # ``undecodable as packed:<name>: <token> (<why>)``.
            undecodable = got.says(rec.name)
        else:
            decoded = got.value
    elif tag_refused and not delete and payload is not None and read is not None:
        undecodable = (f"undecodable as {declared.get('name')}: tag (CH carries tag {read.tag}, not its type's; "
                       "observer §7.3)")
    elif not delete and payload is not None and read is not None and not read.refused and read.tag \
            and read.form == "mutation":
        # observer 0.29 §7.3: "A tool that holds no type for a record whose
        # tag is not 0 MUST NOT sniff it. It shows it as a packed record, by
        # its tag and the record's size in bytes."
        row_packed = {"tag": read.tag, "bytes": len(read.record or b"")}
        declared = {**declared, "packed_record": row_packed,
                    "shown": f"<packed record, tag {read.tag}, {len(read.record or b'')} bytes>"}
    elif not delete and payload is not None and not (read is not None and read.refused):
        sniffed = decoding.sniff(read.record if read is not None and read.record is not None else payload, encoding)
    row = {"key": key, "zk2": parsed is not None,
           "kind": parsed.get("token") if parsed and parsed.get("form") == "data" else None,
           "delete": delete, "bytes": size, "encoding": encoding, "declared_type": declared,
           "envelope": stamp, "undecodable": undecodable, "sniffed": sniffed}
    if held is not None:
        row["decoded"] = decoded
    if read is not None and not delete and read.form == "event" and read.stamp is not None:
        row["event"] = event_of(read, epoch)
    if beat is not None:
        row["heartbeat"] = beat
    if framed is not None:
        row["frame"] = framed
    if snap is not None:
        row["snapshot"] = snap
    return row


def event_of(read: Any, epoch: int | None = None) -> dict[str, Any]:
    """An event's row (observer §7.3, 0.30): "A tool reads the run and the
    seq from the key, and the record after the time. It shows the time, or
    that the owner's clock was unknown, beside the run and the seq." The
    time counts from the deployment epoch ``epoch``, 0 where none is given
    (core §7.6)."""
    import datetime

    from . import zk2c

    st = read.stamp
    if read.time is None or read.time == zk2c.UNKNOWN_TIME:
        return {"run": st.run_hex(), "seq": st.seq, "time": "unknown", "at_ms": None,
                "shown": f"{st}, the owner's clock unknown"}
    at = ((epoch or 0) + read.time["s"]) * 1000 + read.time["ms"]
    when = datetime.datetime.fromtimestamp(at / 1000, datetime.timezone.utc).isoformat(timespec="milliseconds")
    return {"run": st.run_hex(), "seq": st.seq, "time": read.time, "at_ms": at, "shown": f"{st}, at {when}"}


#: What the report's notes say of every payload (observer §7.3, 0.12).
SNIFFED = ("this tool holds no contract, so every payload is sniffed, never decoded by its declared type: each row's "
           "declared_type says which case it is and where the tool stopped resolving the key (observer §7.3)")


#: What the report's notes say with ``--contracts`` (observer §7.3, 0.16).
HELD = ("this tool holds the contracts given: a packed type's record is decoded through its layout, under its "
        "envelope's tag, its time fields under the deployment epoch (0 where none is stated); every other payload "
        "is sniffed, each row's declared_type saying why (observer §7.3)")


class StreamCut(Exception):
    """Standard output refused a write: what the reader got is truncated."""


#: What standard error says when the stream is cut.
CUT = "echo: the stream was cut"


class Rows:
    """The rows a window hears, handed from zenoh's callback to the thread
    that writes them. :meth:`offer`, the callback's half, keeps the row
    under a lock and queues it, and never writes; :meth:`pump`, the main
    thread's, hands each queued row on in arrival order. ``count``, when
    set, keeps the first ``count`` rows and drops the rest."""

    def __init__(self, count: int = 0) -> None:
        self.count = count
        self.got: list[dict[str, Any]] = []
        self.queue: "queue.SimpleQueue[dict[str, Any]]" = queue.SimpleQueue()
        self.lock = threading.Lock()
        self.done = threading.Event()

    def offer(self, row: dict[str, Any]) -> None:
        with self.lock:
            if self.count and len(self.got) >= self.count:
                return
            self.got.append(row)
            self.queue.put(row)
            if self.count and len(self.got) >= self.count:
                self.done.set()

    def pump(self, each: Callable[[dict[str, Any]], None] | None, until: float) -> None:
        """Hand each row to ``each`` on the caller's thread until the
        monotonic instant ``until``, or until the count is reached and every
        row has been handed on. An exception ``each`` raises ends it."""
        while True:
            left = until - time.monotonic()
            if left <= 0 or (self.done.is_set() and self.queue.empty()):
                return
            try:
                row = self.queue.get(timeout=min(left, 0.05))
            except queue.Empty:
                continue
            if each is not None:
                each(row)

    def rest(self, each: Callable[[dict[str, Any]], None] | None) -> None:
        """Hand on every row still queued, the window over."""
        while True:
            try:
                row = self.queue.get_nowait()
            except queue.Empty:
                return
            if each is not None:
                each(row)

    def rows(self) -> list[dict[str, Any]]:
        with self.lock:
            return list(self.got)


def writer(out: TextIO) -> Callable[[dict[str, Any]], None]:
    """One NDJSON line per row on ``out``, flushed at once; a write that
    fails raises :class:`StreamCut`."""

    def line(row: dict[str, Any]) -> None:
        try:
            out.write(json.dumps(row) + "\n")
            out.flush()
        except OSError as e:
            raise StreamCut(str(e) or type(e).__name__) from e

    return line


def watch(session: Any, selector: str | list[str], window_s: float, count: int = 0,
          listening: Any = None, each: Any = None, held: Held | None = None,
          epoch: int | None = None, across: Any = None, horizons: dict[str, float | None] | None = None,
          redeclared: list[tuple[str, float]] | None = None) -> list[dict[str, Any]]:
    """Every sample the selector delivers within the window, or until
    ``count`` of them, in arrival order; ``listening`` is called once the
    subscriber is declared, the window's start, and ``each`` with every
    row in arrival order, on the caller's thread, never in zenoh's
    callback (:class:`Rows`). What ``each`` raises ends the window and
    reaches the caller. A list of selectors, observer §7.5's scopes, is a
    subscriber each.

    ``across``, a :class:`zk2py.far_side.FarSide` (observer §7.5, 0.23):
    where the face's medium repairs no lost frame, each scope with a
    horizon in ``horizons`` (:func:`zk2py.far_side.scope_horizons`) is
    declared again after two of them of silence, its transport up; each
    declaration made again is appended to ``redeclared`` as (scope, its
    instant on the monotonic clock). Silence on a scope declared again is
    still silence: no verdict."""
    import zenoh

    from . import far_side

    rows = Rows(count)

    def received(s: Any) -> None:
        payload = s.payload.to_bytes()
        att = None if s.attachment is None else s.attachment.to_bytes()
        rows.offer(row_of(str(s.key_expr), s.kind == zenoh.SampleKind.DELETE, len(payload), str(s.encoding),
                          payload, att, held, epoch))

    subs = [(sel, far_side.subscribe(session, sel, received, (horizons or {}).get(sel), across))
            for sel in ([selector] if isinstance(selector, str) else selector)]
    if listening is not None:
        listening()
    try:
        rows.pump(each, time.monotonic() + window_s)
    finally:
        for sel, sub in subs:
            sub.undeclare()
            if redeclared is not None and isinstance(sub, far_side.Redeclaring):
                redeclared += [(sel, t) for t in sub.redeclared]
    rows.rest(each)
    return rows.rows()


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="python -m zk2py.echo_tool", description=__doc__.split("\n")[0])
    ap.add_argument("selector", nargs="?", default=None)
    ap.add_argument("-c", "--connect", required=True)
    ap.add_argument("--for", dest="window", type=float, default=5.0)
    ap.add_argument("--count", type=int, default=0)
    ap.add_argument("--format", choices=("json", "ndjson"), default="json")
    ap.add_argument("--contracts", action="append", default=[],
                    help="a contract file the tool holds, repeatable; several revisions of one interface are "
                         "chosen among per sample (observer §7.5)")
    ap.add_argument("--epoch", type=int, default=None,
                    help="the deployment epoch, Unix seconds, for packed time fields (default 0, core §7.6)")
    ap.add_argument("--catalog", default=None,
                    help="the deployment's catalog, whose epoch packed time fields count from (core §8.6)")
    ap.add_argument("--across-face", dest="across_face", action="append", default=[],
                    help="an address across a constrained face, subscribed by the scopes of the contracts held, "
                         "the face's plan's with --face-policy and --face, a SELECTOR narrowed to them (observer "
                         "§7.5; repeatable, needs --contracts)")
    ap.add_argument("--face-policy", dest="face_policy", default=None,
                    help="the routers' link.v2 face policy, with --face: the session runs the face's [transport] "
                         "where its own link is on the face, and where its medium repairs no lost frame each scope "
                         "is declared again after two of its horizons of silence (observer §7.5, 0.23; core §8.5)")
    ap.add_argument("--face", default=None, help="the face of --face-policy the tool is across")
    args = ap.parse_args(argv)
    if args.across_face and not args.contracts:
        print("echo: --across-face needs --contracts: its scopes are the contracts' (observer §7.5)",
              file=sys.stderr)
        return 2
    across = None
    if (args.face_policy is None) != (args.face is None) or (args.face_policy is not None and not args.across_face):
        print("echo: --face-policy and --face go together, beside --across-face (observer §7.5)", file=sys.stderr)
        return 2
    if args.face_policy is not None:
        from pathlib import Path

        from . import far_side

        try:
            across = far_side.far_side(Path(args.face_policy).read_text(encoding="utf-8"), args.face)
        except (OSError, ValueError) as e:
            print(f"echo: --face-policy: {e}", file=sys.stderr)
            return 2
    catalog_epoch: int | None = None
    held_catalog: Any = None
    catalog_doc: Any = None
    if args.catalog is not None:
        from pathlib import Path

        from . import catalog

        if args.epoch is not None:
            print("echo: --catalog states the epoch: not with --epoch (core §8.6)", file=sys.stderr)
            return 2
        try:
            held_catalog = catalog.read(Path(args.catalog).read_bytes())
        except OSError as e:
            print(f"echo: --catalog: {e}", file=sys.stderr)
            return 2
        except catalog.Refused as e:
            print(f"echo: --catalog: refused, {e.token}: {e} (core §8.6)", file=sys.stderr)
            return 2
        catalog_epoch = catalog.resolve([held_catalog], held_catalog.id).epoch
        catalog_doc = json.loads(Path(args.catalog).read_text(encoding="utf-8"))
    selector = args.selector if args.selector is not None else "zk2/**"
    held = None
    if args.contracts:
        from pathlib import Path

        from .contract import load_contract

        try:
            loaded = [load_contract(Path(p)) for p in args.contracts]
            bad = [f"{c.path}: {c.codes}" for c in loaded if not c.valid]
            if bad:
                raise ValueError("not a valid contract: " + "; ".join(bad))
            held = Held(loaded, held_catalog)
        except Exception as e:  # noqa: BLE001 - a contract it cannot hold is refused input
            print(f"echo: --contracts: {e}", file=sys.stderr)
            return 2
    # The epoch packed time fields are read under, once every input is
    # checked: the catalog's, else --epoch, else 0 (core §7.6, §8.6).
    epoch = catalog_epoch if catalog_epoch is not None else args.epoch
    watched: str | list[str] = selector
    horizons: dict[str, float | None] = {}
    if args.across_face:
        from pathlib import Path

        from . import across as across_mod
        from . import far_side

        assert held is not None
        # observer 0.29 §7.5: with a face policy and its face, the scopes are
        # what the face's plan lets cross; each heartbeat's exact key; a
        # selector given narrowed to them, and one that meets none refused
        pol = None if args.face_policy is None else Path(args.face_policy).read_text(encoding="utf-8")
        # observer 0.34: a tool given a catalog has a scope for each owner
        # heartbeat key too; "The catalog adds that scope alone. A plan is
        # derived as it is without one", so the plan is given none.
        sc = across_mod.scopes(held.contracts, args.across_face, "samples", pol, args.face, None,
                               catalog_given=held_catalog is not None)
        if sc.plan_refused is not None:
            print(f"echo: the face's plan is refused ({', '.join(sc.plan_refused)}): no scope (observer §7.5)",
                  file=sys.stderr)
            return 2
        d = across_mod.declared(sc.scopes, None if args.selector is None else [args.selector])
        if d.refused:
            print(f"echo: {', '.join(d.refused)}: meets none of the scopes across the face: refused, never dropped "
                  "(observer §7.5)", file=sys.stderr)
            return 2
        watched = d.selectors
        scope = face_scope(watched, args.across_face)
        horizons = far_side.scope_horizons(held.contracts, args.across_face)
        for a in args.across_face:
            for c in held.contracts:
                hb = across_mod.heartbeat_key(a, c.interface)
                if hb in watched:
                    horizons[hb] = far_side.heartbeat_horizon_s(c)
            # core §8.5 (as freshness.v2 0.9 adopts it): "An owner
            # heartbeat's is the shortest of the collections its groups
            # cover", here the class's collections of the contracts in hand
            for cls in across_mod.owner_heartbeat_classes(held.contracts):
                key = across_mod.owner_heartbeat_key(a, cls)
                if key in watched:
                    horizons[key] = far_side.owner_heartbeat_horizon_s(held.contracts, cls)
    else:
        try:
            scope = scope_of(selector)
        except Exception as e:  # noqa: BLE001 - a selector zenoh refuses is no scope
            print(f"echo: {selector!r}: not a key expression: {e}", file=sys.stderr)
            return 2
    try:
        session = live.open_client(args.connect, transport=None if across is None else across.session_config(args.connect))
    except Exception as e:  # noqa: BLE001 - no session, no watch
        print(f"echo: the session did not open: {e}", file=sys.stderr)
        return 2
    print(scope_line(scope), file=sys.stderr, flush=True)
    # observer §7.4: "A tool SHOULD check the limit at start" (round 89).
    print(f"echo: {live.memlock_said()}", file=sys.stderr, flush=True)
    try:
        start = time.monotonic()
        again: list[tuple[str, float]] = []
        samples = watch(session, watched, args.window, args.count,
                        lambda: print("echo: listening", file=sys.stderr, flush=True),
                        writer(sys.stdout) if args.format == "ndjson" else None, held, epoch,
                        across=across, horizons=horizons, redeclared=again)
        watched_s = round(time.monotonic() - start, 3)
        notes = [scope["says"], SNIFFED if held is None else HELD]
        if across is not None:
            notes.append(f"across face {across.face}: arq {str(across.arq).lower()}, reply timeout "
                         f"{across.reply_timeout_ms} ms; " + (
                             f"{len(again)} scope declarations made again after two horizons of silence (core "
                             "§8.5): silence on a scope declared again is still silence, no verdict"
                             if across.redeclares else "its medium repairs lost frames: nothing declared again"))
        for sel, t in again:
            print(f"echo: declared {sel} again at {round(t - start, 3)} s, after two horizons of silence (core §8.5)",
                  file=sys.stderr, flush=True)
        if args.format == "json":
            doc = {"report": "echo", "selector": scope["selector"], "scope": scope, "window_s": watched_s,
                   "samples": samples, "notes": notes, "exit": 0}
            try:
                sys.stdout.write(json.dumps(doc, indent=2) + "\n")
                sys.stdout.flush()
            except OSError as e:
                raise StreamCut(str(e) or type(e).__name__) from e
    except StreamCut as e:
        print(f"{CUT}: {e}: what reached the reader is truncated", file=sys.stderr, flush=True)
        return 2
    finally:
        live.close(session)
    return 0


if __name__ == "__main__":
    code = main()
    try:
        sys.stdout.flush()
    except OSError as e:
        print(f"{CUT}: {e}: what reached the reader is truncated", file=sys.stderr, flush=True)
        code = code or 2
    import os

    os._exit(code)
