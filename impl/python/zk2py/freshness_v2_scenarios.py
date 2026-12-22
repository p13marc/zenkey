"""The ``freshness.v2`` scenarios (``spec/profiles/freshness/scenarios-v2.md``,
text 0.1, core 0.82; #978 F3) on in-process zenoh-python routers:
``python -m zk2py.freshness_v2_scenarios [--pairing …] [--only 1 …]``.

**The pairings** (#609, round 96), each section run in each:
- ``py-py``: zk2py's owner (:class:`zk2py.owner.Owner`) and zk2py's readers:
  H and S are :class:`zk2py.freshness_v2.Subscriber`, G is
  :func:`zk2py.freshness.get_reading`;
- ``rust-py``: the Rust owner example, a black box (``put``, ``delete``,
  ``vouch``, ``--clock-reference`` and ``--clock-offset-ms``), with zk2py's
  readers;
- ``py-zenctl``: zk2py's owner, with ``zenctl watch`` as S (its ``sample``
  and ``confirmation`` rows, each dated at its line's arrival) and H (its
  rows on ``freshness.v2``'s ``heartbeat/{iface}``), and ``zenctl get
  state`` as G (its ``last_confirmation``). zenctl judges no freshness, so
  "S judges" applies v2.md §2.5 to zenctl's rows, and "G judges" §2.6 to its
  reply's stamp.

**The bus** is the text's: R1, a router with timestamping on; the owner,
S, H and G its clients, the owner's session with timestamping off (core
§8.2). Timeouts are 1 s. Jitter: 200 ms on loopback, as the reference
allows. §4's R2 is a router linked to R1 through a TCP relay the run cuts
(:class:`zk2py.budget_scenarios.Link`); §7's R1 also listens on a
``unixsock-stream`` path, the face, runs the plan's downsampling block,
and F is its client there. §9's and §10's R2 is linked to R1 through the
same relay, stalled and let go within the transport's lease; A and B are
zk2py's subscribers there, A with its face's word
(:class:`zk2py.freshness.FaceWord`), so ``py-zenctl`` runs neither.

**The contract** is ``beacon.v2``, copied from the text into
``impl/python/interop/freshness/beacon.v2.toml``. Since ``freshness.v2``
0.2 it marks ``status`` and ``level`` ``link.exposure = "link"`` and lists
``link.v1`` (F-443's answer), so §7's face runs it too, and round 96's
``beacon-face.v2.toml`` is gone (round 97).

Exit 0 when every check passes, 1 when any fails, 2 when a pairing cannot
run (a black box missing).
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tempfile
import threading
import time
from datetime import datetime
from pathlib import Path
from typing import Any

from . import freshness as fr
from . import freshness_v2 as fv2
from . import heartbeat, zk2c
from .blackbox import BLACKBOX

REPO = Path(__file__).resolve().parents[3]
BEACON = REPO / "impl" / "python" / "interop" / "freshness" / "beacon.v2.toml"
#: §7's contract: beacon.v2 itself since freshness.v2 0.2 (F-443's answer)
BEACON_FACE = BEACON
#: §2 step 6 (freshness.v2 0.5, F-461's answer): "The reference keeps it as
#: zenkey/tests/contracts/beacon-governed.v2.toml", a contract file read as
#: any contract is
GOVERNED = REPO / "zenkey" / "tests" / "contracts" / "beacon-governed.v2.toml"
IFACE = "beacon.v2"
BASE = f"zk2/lab/beacon/{IFACE}"
STATUS, PEER_A, PEER_B = f"{BASE}/state/status", f"{BASE}/state/peer/a", f"{BASE}/state/peer/b"
JITTER_S = 0.2
NS = fr.NS
PAIRINGS = ("py-py", "rust-py", "py-zenctl")


class Report:
    def __init__(self) -> None:
        self.rows: list[tuple[str, str, str, bool, str]] = []

    def check(self, pairing: str, section: str, name: str, ok: bool, detail: str = "") -> bool:
        self.rows.append((pairing, section, name, ok, detail))
        print(f"{'PASS' if ok else 'FAIL'} [{pairing}] [{section}] {name}" + (f": {detail}" if detail else ""),
              flush=True)
        return ok

    def note(self, pairing: str, section: str, text: str) -> None:
        print(f"NOTE [{pairing}] [{section}] {text}", flush=True)


def _contract(path: Path = BEACON) -> Any:
    from .contract import load_contract

    c = load_contract(path)
    assert c.valid, c.codes
    return c


def _sleep_until(mono_ns: int) -> None:
    d = (mono_ns - time.monotonic_ns()) / NS
    if d > 0:
        time.sleep(d)


# -- the owners ---------------------------------------------------------------------------

class PyOwner:
    """zk2py's owner of ``beacon.v2`` at ``lab/<service>``, a client of R1;
    it holds no capability, so ``route`` is not exposed."""

    impl = "zk2py"

    def __init__(self, ep: str, service: str = "beacon", contract: Path = BEACON, *, ahead_beat: str | None = None,
                 governed: bool = False):
        from .owner import Owner

        # governed: a redundancy.v1 contract makes zk2py's owner a candidate,
        # its session stamping every write (Owner.candidate, Owner.hlc).
        self.c = _contract(contract)
        self.base = f"zk2/lab/{service}/{IFACE}"
        kw: dict[str, Any] = {}
        if ahead_beat is not None:
            kw.update(heartbeat=ahead_beat, delta_s=0.5)
        self.o = Owner("lab", service, [self.c], connect=ep, **kw)
        if ahead_beat is not None:
            from .freshness_scenarios import offset_clock

            self.o.open_session()
            self.o.clock = offset_clock(self.o, 2 * NS)
        self.o.start()
        self.instance_key = self.o.instance_key
        self.closed_at: int | None = None

    def key(self, rel: str) -> str:
        return f"{self.base}/state/{rel}"

    def put(self, rel: str, value: bytes = b"1") -> None:
        self.o.set_state(self.key(rel), value)

    def delete(self, rel: str) -> None:
        self.o.delete_state(self.key(rel))

    def vouch(self, rel: str, on: bool) -> None:
        self.o.vouch(self.key(rel), on)

    def ahead(self) -> bool:
        return self.o.ahead

    def clock_right(self) -> None:
        """Its clock right again: the session's own, no offset."""
        self.o.clock = None

    def try_put(self, rel: str, value: bytes = b"1") -> str | None:
        try:
            self.put(rel, value)
        except Exception as e:  # noqa: BLE001 - the guard's refusal, named
            return f"refused {type(e).__name__}: {e}"
        return "put"

    def zid(self) -> str:
        return str(self.o.session.zid())

    def close(self) -> None:
        if self.closed_at is None:
            self.o.close()
            self.closed_at = time.monotonic_ns()


class RustOwner:
    """The owner example, a black box, of ``beacon.v2`` at ``lab/<service>``:
    each put puts ``ok``. It exposes ``route``: it takes no capabilities
    argument (its usage), so §1's map reads 1 1 1 against it."""

    impl = "rust"

    def __init__(self, ep: str, service: str = "beacon", contract: Path = BEACON, *, ahead_beat: str | None = None,
                 governed: bool = False):
        from .live_interop import Owner as Exe

        flags: list[str] = []
        if ahead_beat is not None:
            flags += ["--clock-reference", ahead_beat, "--clock-offset-ms", "2000"]
        if governed:
            # its usage: --standby takes part in redundancy.v1's election and
            # turns the session's timestamping on (redundancy.v1 §2.10)
            flags += ["--standby", "--election", "claim"]
        self.base = f"zk2/lab/{service}/{IFACE}"
        self.p = Exe(BLACKBOX / "owner", f"lab/{service}", [contract], connect=ep, flags=flags)
        got = self.p.wait_for("ready ", 120)
        if got is None:
            raise RuntimeError(f"the owner example did not start: {self.p.stderr[-3:]}")
        self.instance_key = got.strip()
        self.ep = ep
        self.closed_at: int | None = None
        self._zid: str | None = None
        self._ahead = False
        if governed:
            got = self.p.command(f"redundancy wait {IFACE} serving 15000", timeout=20)
            if got is None or '"reached":true' not in got:
                raise RuntimeError(f"the owner example did not serve: {got!r}")

    def key(self, rel: str) -> str:
        return f"{self.base}/state/{rel}"

    def _resource(self, rel: str) -> str:
        if rel.startswith("peer/"):
            return f"state/peer/{{peer}} {rel.split('/', 1)[1]}"
        return f"state/{rel}"

    def command(self, line: str) -> str:
        got = self.p.command(line)
        if got is None or got.startswith("refused"):
            raise RuntimeError(f"{line!r}: {got!r}")
        return got

    def put(self, rel: str, value: bytes = b"1") -> None:
        self.command(f"put {IFACE} {self._resource(rel)}")

    def try_put(self, rel: str, value: bytes = b"1") -> str | None:
        """Its put command's answer: ``put <key>``, or ``refused …``. It
        puts ``ok`` whatever ``value`` is (its usage)."""
        return self.p.command(f"put {IFACE} {self._resource(rel)}")

    def delete(self, rel: str) -> None:
        self.command(f"delete {IFACE} {self._resource(rel)}")

    def vouch(self, rel: str, on: bool) -> None:
        self.command(f"vouch {IFACE} {self._resource(rel)} {'on' if on else 'off'}")

    def clock_right(self) -> None:
        self.command("clock-offset 0")

    def ahead(self) -> bool:
        """Whether its guard holds (core 0.88): it says so on stderr, "this
        owner's clock is ahead of its router", since its guard refuses no
        put of a freshness.v2 member any longer."""
        if not self._ahead:
            self._ahead = any("clock is ahead of its router" in x for x in self.p.stderr)
        return self._ahead

    def zid(self) -> str:
        return self._zid or ""

    def close(self) -> None:
        if self.closed_at is None:
            self.p.close()
            self.closed_at = time.monotonic_ns()


def make_owner(impl: str, ep: str, **kw: Any) -> Any:
    return RustOwner(ep, **kw) if impl == "rust" else PyOwner(ep, **kw)


# -- zenctl as a reader ---------------------------------------------------------------------

class ZWatch:
    """``zenctl watch`` on one resource, its ndjson rows each dated at its
    line's arrival on this process's monotonic clock."""

    def __init__(self, ep: str, address: str, iface: str, resource: str, for_s: float, contract: Path = BEACON):
        exe = BLACKBOX / "zenctl"
        # The revisions it holds offline (``--contracts``), so a watch
        # declared before the owner is up resolves (zenctl refuses one with
        # no revision of the interface, exit 2).
        held = contract if iface == IFACE else fv2.CONTRACT
        self.proc = subprocess.Popen([str(exe), "watch", address, iface, resource, "--for", f"{for_s:g}",
                                      "--format", "ndjson", "-c", ep, "--contracts", str(held)],
                                     stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        self.rows: list[tuple[int, dict[str, Any]]] = []
        self.err: list[str] = []
        self._t = threading.Thread(target=self._pump, daemon=True)
        self._t.start()
        threading.Thread(target=lambda: self.err.extend(self.proc.stderr), daemon=True).start()

    def _pump(self) -> None:
        for line in self.proc.stdout:
            try:
                self.rows.append((time.monotonic_ns(), json.loads(line)))
            except ValueError:
                pass

    def wait(self, timeout: float = 60.0) -> None:
        try:
            self.proc.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            self.proc.kill()
            self.proc.wait()
        self._t.join(timeout=2.0)

    def samples(self, key: str | None = None) -> list[tuple[int, dict[str, Any]]]:
        return [(t, r) for t, r in self.rows if r.get("row") == "sample" and (key is None or r.get("key") == key)]

    def confirmations(self, key: str) -> list[int]:
        return [t for t, r in self.rows if r.get("row") == "confirmation" and key in r.get("confirmed", [])]

    def kinds(self) -> list[str]:
        return sorted({r.get("row", "?") for _, r in self.rows})


def zget(ep: str, rel: str, extra: list[str] | None = None, address: str = "lab/beacon") -> dict[str, Any] | None:
    """``zenctl get state <address> beacon.v2 <rel>`` as JSON, or None."""
    exe = BLACKBOX / "zenctl"
    r = subprocess.run([str(exe), "get", "state", address, IFACE, rel, "--format", "json", "-c", ep,
                        "--timeout", "1", *(extra or [])],
                       capture_output=True, text=True, timeout=60)
    try:
        return json.loads(r.stdout)
    except ValueError:
        return None


def _rfc3339_ns(text: str) -> int:
    """An RFC 3339 UTC time with nanoseconds, as zenctl writes a stamp."""
    main, _, frac = text.rstrip("Z").partition(".")
    dt = datetime.strptime(main, "%Y-%m-%dT%H:%M:%S")
    from calendar import timegm

    return timegm(dt.timetuple()) * NS + int((frac + "000000000")[:9])


def zget_reading(ep: str, key: str) -> tuple[fr.GetReading, dict[str, Any] | None]:
    """G through ``zenctl get state``: the row of ``key``, its stamp the
    ``last_confirmation`` (else its ``timestamp``)."""
    rel = key.split(f"/{IFACE}/state/", 1)[1]
    doc = zget(ep, rel.split("/", 1)[0] if "/" in rel else rel,
               ["--param", f"peer={rel.split('/', 1)[1]}"] if "/" in rel else None,
               address="/".join(key.split("/")[1:3]))
    rows = [] if doc is None else [r for r in doc.get("rows", []) if r.get("key") == key]
    if not rows:
        return fr.GetReading(None), doc
    row = rows[0]
    snaps = [] if doc is None else doc.get("snapshots") or []
    if snaps:
        # core 0.100: zenctl reads the owner's snapshot, and shows an entry's
        # confirmation as its time (text 0.7 §5), "last_confirmation"
        whole = any(x.get("complete") for x in snaps)
        if row.get("state") == "deleted":
            return fr.GetReading("delete", snapshot=True, complete=whole), row
        st = row.get("last_confirmation")
        return fr.GetReading("put", None, None, None, snapshot=True, complete=whole,
                             confirmed_ns=None if not st else _rfc3339_ns(st["time"]),
                             owner_id=None if not st else st.get("clock")), row
    if row.get("state") == "deleted":
        return fr.GetReading("delete"), row
    st = row.get("last_confirmation") or row.get("timestamp")
    if not st:
        return fr.GetReading("put"), row
    return fr.GetReading("put", _rfc3339_ns(st["time"]), st["clock"], f"{st['time']}/{st['clock']}"), row


# -- zk2py as a reader ----------------------------------------------------------------------

def subscriber(session: Any, follows: list[str], seed: bool = False, service: str = "beacon",
               contract: Path = BEACON, across: fr.FaceWord | None = None) -> fv2.Subscriber:
    c = _contract(contract)
    return fv2.Subscriber(session, f"lab/{service}", c.canonical, c.fingerprint, follows=follows, seed=seed,
                          across=across)


def _judge_rows(w: ZWatch, key: str, ttl_s: int, at: int, since: int) -> fr.Verdict:
    """v2.md §2.5 over zenctl's rows: the member's last confirmation the
    later of its last put row and its last confirmation row, at ``at``."""
    puts = [t for t, r in w.samples(key) if t <= at]
    kinds = [r.get("kind") for t, r in w.samples(key) if t <= at]
    confs = [t for t in w.confirmations(key) if t <= at]
    if kinds and kinds[-1] == "delete":
        return fr.judge_subscription(fr.Horizon("within", ttl_s),
                                     fr.Subscription(at - since, True, fr.Delivery("delete", 0)))
    last = max(puts + confs, default=None)
    return fr.judge_subscription(fr.Horizon("within", ttl_s),
                                 fr.Subscription(at - since, True,
                                                 None if last is None else fr.Delivery("put", at - last)))


def _echo(ep: str, contract: Path | None) -> subprocess.Popen:
    """zk2py's echo tool on the owner's heartbeat key for 9 s, given
    ``contract`` or nothing."""
    env = dict(os.environ, PYTHONPATH=str(REPO / "impl" / "python"))
    return subprocess.Popen([sys.executable, "-m", "zk2py.echo_tool", "-c", ep, "--for", "9",
                             *(["--contracts", str(contract)] if contract is not None else []),
                             f"zk2/lab/beacon/{fv2.PROFILE}/stream/heartbeat/*"],
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env)


def _echo_rows(p: subprocess.Popen) -> list[dict[str, Any]]:
    try:
        out, _ = p.communicate(timeout=60)
    except subprocess.TimeoutExpired:
        p.kill()
        out, _ = p.communicate()
    try:
        return json.loads(out)["samples"]
    except (ValueError, KeyError):
        return []


# -- the bus ---------------------------------------------------------------------------------

class Bus:
    def __init__(self) -> None:
        from . import live
        from .live_interop import _r1

        self.router, self.endpoint, self.r1_zid = _r1()
        self.sessions = [live.open_client(self.endpoint) for _ in range(3)]
        self.s_session, self.h_session, self.g_session = self.sessions
        self.closers: list[Any] = []

    def close(self) -> None:
        for x in reversed(self.closers):
            try:
                x.close()
            except Exception:  # noqa: BLE001 - closing anyway
                pass
        for s in self.sessions:
            s.close()
        self.router.close()


class TokenWatch:
    """When the owner's instance token went: a liveliness subscriber on its
    ``@zk/instance/**``."""

    def __init__(self, session: Any, service: str = "beacon"):
        import zenoh

        self.gone: int | None = None
        self.sub = session.liveliness().declare_subscriber(f"zk2/lab/{service}/@zk/instance/*",
                                                           zenoh.handlers.Callback(self._heard))

    def _heard(self, sample: Any) -> None:
        import zenoh

        if sample.kind == zenoh.SampleKind.DELETE and self.gone is None:
            self.gone = time.monotonic_ns()

    def close(self) -> None:
        try:
            self.sub.undeclare()
        except Exception:  # noqa: BLE001
            pass


def _cadence(beats: list[tuple[int, zk2c.InBand | None, int | None]]) -> tuple[bool, str]:
    """Each heartbeat at most 1 s plus jitter after the one before, its seqs
    consecutive within one run, every CH beacon.v2's tag."""
    gaps = [(b[0] - a[0]) / NS for a, b in zip(beats, beats[1:])]
    seqs_ok = all(b[1] is not None and a[1] is not None and (not a[1].same_run(b[1]) or b[1].seq == a[1].seq + 1)
                  for a, b in zip(beats, beats[1:]))
    tag = heartbeat.layout_of(_contract().canonical, _contract().fingerprint).tag
    tags = {t for _, _, t in beats}
    ok = len(beats) >= 2 and max(gaps, default=0) <= 1.0 + JITTER_S and seqs_ok and tags <= {tag}
    return ok, f"{len(beats)} heartbeats, largest gap {max(gaps, default=0):.3f} s, seqs consecutive {seqs_ok}, " \
               f"tags {sorted(t for t in tags if t is not None)} (beacon.v2's {tag})"


def _h_beats(h: fv2.Subscriber, since: int = 0) -> list[tuple[int, zk2c.InBand | None, int | None]]:
    return [(x.arrival_ns, x.stamp, x.tag) for x in h.answers(since)]


def _z_beats(w: ZWatch, since: int = 0) -> list[tuple[int, zk2c.InBand | None, int | None]]:
    tag = heartbeat.layout_of(_contract().canonical, _contract().fingerprint).tag
    out = []
    for t, r in w.samples():
        if t < since:
            continue
        ib = r.get("inband")
        st = None if not ib else zk2c.InBand(len(ib["run"]) * 4, int(ib["run"], 16), ib["seq"])
        # zenctl shows no CH: its declared reading names the covered revision
        out.append((t, st, tag if "beacon.v2" in json.dumps(r.get("conformance", {})) else None))
    return out


# -- §1 ---------------------------------------------------------------------------------------

def section1(report: Report, pairing: str) -> None:
    from . import live

    sec = "§1 the cadence, and the bits"
    owner_impl, reader = pairing.split("-")
    bus = Bus()
    try:
        tw = TokenWatch(bus.g_session)
        bus.closers.append(tw)
        if reader == "py":
            h = subscriber(bus.h_session, [])
            s = subscriber(bus.s_session, ["state/status", "state/peer/{peer}"])
            bus.closers += [h, s]
            # observer §7.3 (0.20): zk2py's echo tool on the heartbeat key,
            # given beacon.v2 and given nothing.
            echoes = [_echo(bus.endpoint, BEACON), _echo(bus.endpoint, None)]
            time.sleep(2.0)
        else:
            zh = ZWatch(bus.endpoint, "lab/beacon", fv2.PROFILE, "heartbeat/{iface}", 14)
            zs = ZWatch(bus.endpoint, "lab/beacon", IFACE, "state/status", 14)
            zp = ZWatch(bus.endpoint, "lab/beacon", IFACE, "state/peer/{peer}", 14)
            time.sleep(1.0)
        o = make_owner(owner_impl if owner_impl == "rust" else "py", bus.endpoint)
        bus.closers.append(o)
        d = live.get_descriptor(bus.g_session, o.instance_key)
        doc = json.loads(d[0].payload) if d and d[0].ok else {}
        ifaces = sorted(i["iface"] for i in doc.get("interfaces", []))
        report.check(pairing, sec, "the descriptor lists beacon.v2 and freshness.v2",
                     {"beacon.v2", "freshness.v2"} <= set(ifaces), f"interfaces {ifaces}")
        time.sleep(0.3)
        t1 = time.monotonic_ns()
        o.put("status", b"up")
        o.put("peer/a", b"1")
        o.put("peer/b", b"1")
        time.sleep(5.0)
        t1_end = time.monotonic_ns()
        if reader == "py":
            beats = _h_beats(h, t1)
            ok, detail = _cadence(beats)
            report.check(pairing, sec, "step 1: H hears a heartbeat at least every 1 s plus jitter, each form 6 "
                                       "under beacon.v2's tag, its seqs consecutive within one run", ok, detail)
            maps = {tuple(sorted(x.value["sections"])) for x in h.answers(t1) if x.value}
            want_map = {("state/peer/{peer}", "state/status")} if owner_impl == "py" else \
                {("state/peer/{peer}", "state/route", "state/status")}
            report.check(pairing, sec, "step 1: each body's map is 1 0 1, route not exposed" if owner_impl == "py"
                         else "step 1: each body's map is 1 1 1: the owner example exposes route (it takes no "
                              "capability argument), the map its exposure's", maps == want_map, f"maps {maps}")
            sm = {k: [x for x in s.samples if x[1] == k] for k in (STATUS, PEER_A, PEER_B)}
            last = h.answers(t1)[-1].value if h.answers(t1) else None
            stamp = {k: (v[-1][3] if v else None) for k, v in sm.items()}
            want_status = None if stamp[STATUS] is None else \
                f"{heartbeat.digest([(STATUS, stamp[STATUS].width, stamp[STATUS].run, stamp[STATUS].seq)]):08x}"
            want_peer = None if None in (stamp[PEER_A], stamp[PEER_B]) else f"{heartbeat.digest([(k, stamp[k].width, stamp[k].run, stamp[k].seq) for k in (PEER_A, PEER_B)]):08x}"
            got_s = None if last is None else last["sections"].get("state/status")
            got_p = None if last is None else last["sections"].get("state/peer/{peer}")
            report.check(pairing, sec, "step 1: status's section vouches for it, its digest status's stamp's; "
                                       "peer/{peer}'s holds 2 live, both vouched for, its digest over both stamps",
                         got_s == {"digest": want_status, "vouched": True}
                         and got_p is not None and got_p["live"] == 2 and got_p["vouched"] == [0, 1]
                         and got_p["digest"] == want_peer, f"status {got_s} (want {want_status}), peer {got_p} "
                                                           f"(want {want_peer})")
            puts = {k: [x for x in v if x[0] >= t1] for k, v in sm.items()}
            report.check(pairing, sec, "step 1: no re-put: S hears each put once, nothing else on status or peer/* "
                                       "in 5 s",
                         all(len(v) == 1 for v in puts.values()), f"{ {k.rsplit('/', 2)[-2] + '/' + k.rsplit('/', 1)[-1]: len(v) for k, v in puts.items()} }")
            v = s.judge(STATUS, t1_end)
            report.check(pairing, sec, "step 1: S judges status fresh 5 s after its put, beyond its horizon: the "
                                       "heartbeats confirmed it", v.verdict == fr.FRESH, f"{v.pair()}")
            held, bare = (_echo_rows(e) for e in echoes)
            hb_h = [r.get("heartbeat") or {} for r in held]
            hb_b = [r.get("heartbeat") or {} for r in bare]
            report.check(pairing, sec, "observer §7.3: zk2py's echo tool never reads a heartbeat's body as a record: "
                                       "given beacon.v2 it shows what each vouches for; given nothing, its form, "
                                       "the interface it covers and its size; never sniffed",
                         bool(held) and bool(bare) and all(r.get("sniffed") is None for r in held + bare)
                         and all(isinstance(x.get("vouches"), dict) and "state/status" in x["vouches"]["sections"]
                                 for x in hb_h)
                         and all(x.get("form") == "heartbeat" and x.get("covers") == IFACE and x.get("bytes")
                                 and x.get("vouches") is None for x in hb_b),
                         f"{len(held)} and {len(bare)} rows; {hb_h[:1]} {hb_b[:1]}")
        else:
            beats = _z_beats(zh, t1)
            ok, detail = _cadence(beats)
            report.check(pairing, sec, "step 1: zenctl watch hears a heartbeat at least every 1 s plus jitter, its "
                                       "seqs consecutive within one run, each read as beacon.v2's (zenctl shows "
                                       "no CH)", ok, detail)
            report.note(pairing, sec, f"zenctl watch on heartbeat/{{iface}} reads each sample "
                                      f"{zh.samples()[0][1].get('conformance') if zh.samples() else None}")
            puts = {k: [x for x in w.samples(k) if x[0] >= t1] for k, w in ((STATUS, zs), (PEER_A, zp), (PEER_B, zp))}
            report.check(pairing, sec, "step 1: no re-put: zenctl watch shows each put once, nothing else on status "
                                       "or peer/* in 5 s", all(len(v) == 1 for v in puts.values()),
                         f"{ {k.rsplit('/', 1)[-1]: len(v) for k, v in puts.items()} }")
            confs = {k: [t for t in w.confirmations(k) if t >= t1] for k, w in
                     ((STATUS, zs), (PEER_A, zp), (PEER_B, zp))}
            report.check(pairing, sec, "step 1: its confirmation rows confirm status, peer/a and peer/b at each "
                                       "heartbeat (the bits and the digests, as zenctl reads them)",
                         all(len(v) >= 4 for v in confs.values()), f"{ {k.rsplit('/', 1)[-1]: len(v) for k, v in confs.items()} }")
            v = _judge_rows(zs, STATUS, 2, t1_end, t1)
            report.check(pairing, sec, "step 1: status judged fresh 5 s after its put from zenctl's rows",
                         v.verdict == fr.FRESH, f"{v.pair()}")
        # Step 2.
        o.vouch("peer/b", False)
        t2 = time.monotonic_ns()
        time.sleep(2.0)
        if reader == "py":
            got = [x.value["sections"].get("state/peer/{peer}") for x in h.answers(t2 + 1_200_000_000) if x.value]
            report.check(pairing, sec, "step 2: the next heartbeats vouch for rank 0, peer/a, and not for peer/b, "
                                       "still live", bool(got) and all(g and g["live"] == 2 and g["vouched"] == [0]
                                                                       for g in got), f"{got}")
        else:
            a = [t for t in zp.confirmations(PEER_A) if t >= t2 + 1_200_000_000]
            b = [t for t in zp.confirmations(PEER_B) if t >= t2 + 1_200_000_000]
            report.check(pairing, sec, "step 2: zenctl's next confirmation rows confirm peer/a, not peer/b",
                         bool(a) and not b, f"peer/a {len(a)}, peer/b {len(b)}")
        # Step 3.
        o.delete("peer/a")
        t3 = time.monotonic_ns()
        time.sleep(2.0)
        if reader == "py":
            got = [x.value["sections"].get("state/peer/{peer}") for x in h.answers(t3 + 1_200_000_000) if x.value]
            sb = [x for x in s.samples if x[1] == PEER_B][-1][3]
            want = f"{heartbeat.digest([(PEER_B, sb.width, sb.run, sb.seq)]):08x}"
            report.check(pairing, sec, "step 3: the next heartbeats hold 1 live member, peer/b, the digest its "
                                       "stamp's alone", bool(got) and all(g and g["live"] == 1 and g["digest"] == want
                                                                         for g in got), f"{got}, want {want}")
        else:
            dels = [r for t, r in zp.samples(PEER_A) if t >= t3]
            b = [t for t in zp.confirmations(PEER_B) if t >= t3]
            report.check(pairing, sec, "step 3: zenctl watch shows peer/a's delete, and confirms neither peer since "
                                       "(peer/b's bit is clear)",
                         [r.get("kind") for r in dels] == ["delete"] and not b, f"{[r.get('kind') for r in dels]}, "
                                                                                f"peer/b {len(b)}")
        # Step 4.
        o.close()
        time.sleep(2.0)
        gone = tw.gone
        if reader == "py":
            after = [] if gone is None else _h_beats(h, gone)
        else:
            zh.wait()
            zs.wait()
            zp.wait()
            after = [] if gone is None else _z_beats(zh, gone)
        report.check(pairing, sec, "step 4: no heartbeat after the owner's tokens went",
                     gone is not None and not after, f"token gone {gone is not None}, {len(after)} after")
    finally:
        bus.close()


# -- §2 ---------------------------------------------------------------------------------------

def section2(report: Report, pairing: str) -> None:
    sec = "§2 a vouch withdrawn goes stale"
    owner_impl, reader = pairing.split("-")
    impl = "rust" if owner_impl == "rust" else "py"
    bus = Bus()
    try:
        if reader == "py":
            s = subscriber(bus.s_session, ["state/status"])
            bus.closers.append(s)
        else:
            zs = ZWatch(bus.endpoint, "lab/beacon", IFACE, "state/status", 40)
            time.sleep(1.0)
        since = time.monotonic_ns()
        o = make_owner(impl, bus.endpoint)
        bus.closers.append(o)
        time.sleep(0.3)

        def judge(at: int) -> fr.Verdict:
            return s.judge(STATUS, at) if reader == "py" else _judge_rows(zs, STATUS, 2, at, since)

        def confs(lo: int, hi: int) -> list[int]:
            if reader == "py":
                return [x.arrival_ns for x in s.answers(lo) if x.arrival_ns <= hi and isinstance(
                    x.answer.get("read", {}).get("sections", {}).get("state/status"), dict)
                    and STATUS in x.answer["read"]["sections"]["state/status"]["confirmed"]]
            return [t for t in zs.confirmations(STATUS) if lo <= t <= hi]

        # Step 1.
        t1 = time.monotonic_ns()
        o.put("status", b"up")
        _sleep_until(t1 + 3 * NS)
        v1 = judge(time.monotonic_ns())
        report.check(pairing, sec, "step 1: S judges status fresh at 3 s, past its horizon", v1.verdict == fr.FRESH,
                     f"{v1.pair()}")
        # Step 2.
        o.vouch("status", False)
        t2 = time.monotonic_ns()
        v_just = judge(t2 + 50_000_000)
        time.sleep(4.0)
        last = max(confs(t1, t2 + 1_000_000_000), default=None)
        v_after = None if last is None else judge(last + 2_100_000_000)
        report.check(pairing, sec, "step 2: fresh just after the bit cleared, never stale at once; stale more than "
                                   "2 s after the last heartbeat that vouched",
                     v_just.verdict == fr.FRESH and v_after is not None and v_after.verdict == fr.STALE,
                     f"{v_just.pair()}, then {None if v_after is None else v_after.pair()}")
        # Step 3.
        o.vouch("status", True)
        t3 = time.monotonic_ns()
        time.sleep(2.0)
        again = confs(t3, time.monotonic_ns())
        v3 = None if not again else judge(again[0] + 100_000_000)
        report.check(pairing, sec, "step 3: fresh again from the next heartbeat",
                     v3 is not None and v3.verdict == fr.FRESH and again[0] - t3 <= int((1.0 + JITTER_S) * NS),
                     f"first confirmation {(again[0] - t3) / NS if again else None} s after; {None if v3 is None else v3.pair()}")
        # Step 4 (freshness.v2 0.4, core 0.88, #978 F6): a second owner, its
        # clock 2 s ahead; its guard holds no put of a member of this profile.
        beat = "zk2py/freshness-v2/clock-reference"
        ahead_key = "zk2/lab/ahead/beacon.v2/state/status"
        if reader == "py":
            s2 = subscriber(bus.s_session, ["state/status"], service="ahead")
            h2 = subscriber(bus.h_session, [], service="ahead")
            bus.closers += [s2, h2]
        else:
            zs2 = ZWatch(bus.endpoint, "lab/ahead", IFACE, "state/status", 16)
            zh2 = ZWatch(bus.endpoint, "lab/ahead", fv2.PROFILE, "heartbeat/{iface}", 16)
            time.sleep(1.0)
        since2 = time.monotonic_ns()
        oa = make_owner(impl, bus.endpoint, service="ahead", ahead_beat=beat)
        bus.closers.append(oa)
        time.sleep(0.3)
        first_put = "ok"
        try:
            oa.put("status", b"up")
        except Exception as e:  # noqa: BLE001 - named
            first_put = f"{type(e).__name__}: {e}"
        stop = threading.Event()

        def beats() -> None:
            while not stop.wait(0.2):
                bus.g_session.put(beat, b"beat")  # no timestamp: R1 stamps it

        threading.Thread(target=beats, daemon=True).start()
        deadline = time.monotonic() + 8.0
        while time.monotonic() < deadline and not oa.ahead():
            time.sleep(0.1)
        held = time.monotonic_ns()
        second = "ok"
        try:
            oa.put("status", b"still up")
        except Exception as e:  # noqa: BLE001 - named
            second = f"{type(e).__name__}: {e}"
        time.sleep(4.0)
        at4 = time.monotonic_ns()
        trust = fr.ClockTrust(fr.DEFAULT_DELTA_NS, word=True)
        if reader == "py":
            gr = fr.get_reading(bus.g_session, ahead_key)
        else:
            gr, _ = zget_reading(bus.endpoint, ahead_key)
        g_now = time.time_ns()
        vg = fr.judge_observation("state", {"freshness.ttl_s": 2}, gr.observation(trust, g_now))
        stop.set()
        report.check(pairing, sec, "step 4: the owner's guard holds (it detects the drift); its puts of status, "
                                   "before and once the guard holds, both go on: neither carries a Zenoh timestamp "
                                   "(§2.10)",
                     oa.ahead() and first_put == "ok" and second == "ok", f"guard {oa.ahead()}, puts {first_put}, {second}")
        if reader == "py":
            # the owner puts status at its start too (§8.2's state values), so
            # "the second put" is the one heard after the guard held
            puts = [x for x in s2.samples if x[1] == ahead_key and x[2] == "put" and x[0] >= held]
            last = puts[-1][3] if puts else None
            want = None if last is None else f"{heartbeat.digest([(ahead_key, last.width, last.run, last.seq)]):08x}"
            vals = [x.value for x in h2.answers(held + 1_100_000_000) if x.value is not None]
            exposed = {"state/status", "state/peer/{peer}"} | ({"state/route"} if impl == "rust" else set())
            ok = bool(vals) and all(x["time"] == heartbeat.AHEAD and set(x["sections"]) == exposed
                                    and x["sections"]["state/status"]["vouched"] is True
                                    and x["sections"]["state/status"]["digest"] == want for x in vals)
            report.check(pairing, sec, "step 4: S2 receives the second put; H2 hears heartbeats while the guard "
                                       "holds, the time the ahead time (freshness.v2 0.12), the map as §1's, each vouching "
                                       "for status, its digest over the second put's stamp",
                         len(puts) == 1 and ok,
                         f"{len(puts)} put heard after the guard held, {last}; {len(vals)} heartbeats: "
                         f"{vals[-1] if vals else None}"
                         f" (want digest {want})")
            v4 = s2.judge(ahead_key, at4)
            report.check(pairing, sec, "step 4: S2 judges status fresh 4 s on, past its horizon: the heartbeats "
                                       "confirmed it", v4.verdict == fr.FRESH, f"{v4.pair()}")
        else:
            zh2.wait()
            zs2.wait()
            puts = [r for t, r in zs2.samples(ahead_key) if r.get("kind") != "delete" and t >= held]
            n = len(_z_beats(zh2, held + 1_100_000_000))
            conf = [t for t in zs2.confirmations(ahead_key) if t >= held + 1_100_000_000]
            report.check(pairing, sec, "step 4: zenctl watch receives the second put and hears heartbeats while the "
                                       "guard holds, with confirmation rows of status (zenctl shows no body)",
                         len(puts) == 1 and n >= 2 and bool(conf),
                         f"{len(puts)} put after the guard held, {n} heartbeats, {len(conf)} confirmations")
            v4 = _judge_rows(zs2, ahead_key, 2, at4, since2)
            report.check(pairing, sec, "step 4: status of lab/ahead judged fresh 4 s on, from zenctl's rows",
                         v4.verdict == fr.FRESH, f"{v4.pair()}")
        # core 0.100, text 0.7: "G's answer is a snapshot of status alone, its
        # entry vouched for at the snapshot's time. That time is from the
        # clock ahead, ahead of G's clock beyond the delta."
        ahead_ns = None if gr.confirmed_ns is None else gr.confirmed_ns - g_now
        report.check(pairing, sec, "step 4: G's answer is a snapshot of status alone, its entry vouched for at the "
                                   "snapshot's time, from the clock ahead, ahead of G's clock beyond the delta; G "
                                   "judges status unobservable (v1 §2.6's band)",
                     gr.snapshot and ahead_ns is not None and ahead_ns > fr.DEFAULT_DELTA_NS
                     and vg.verdict == fr.UNOBSERVABLE,
                     f"snapshot {gr.snapshot}, {None if ahead_ns is None else ahead_ns / NS} s ahead of G, {vg.pair()}")
        # Step 5.
        o.close()
        t5 = time.monotonic_ns()
        time.sleep(3.0)
        last = max(confs(t1, time.monotonic_ns()), default=None)
        v5 = None if last is None else judge(last + 2_100_000_000)
        report.check(pairing, sec, "step 5: a silent heartbeat: stale more than 2 s after the last; never reported "
                                   "down (a freshness verdict, no presence read)",
                     v5 is not None and v5.verdict == fr.STALE and last is not None and last <= t5,
                     f"{None if v5 is None else v5.pair()}")
        if reader != "py":
            zs.wait()
        step6(report, pairing, bus, impl, reader, beat)
    finally:
        bus.close()


def step6(report: Report, pairing: str, bus: Bus, impl: str, reader: str, beat: str) -> None:
    """§2 step 6 (freshness.v2 0.5, core 0.90; F-461's answer, round 99): a
    candidate, its session stamping every write, its clock 2 s ahead. Its
    held put of ``status`` clears the bit; the release alone sets nothing;
    the next put that goes through sets it again. H3 reads the heartbeats'
    bodies (zk2py's reader), or zenctl watch their confirmation rows."""
    sec = "§2 a vouch withdrawn goes stale"
    key = "zk2/lab/candidate/beacon.v2/state/status"
    if reader == "py":
        s3 = subscriber(bus.s_session, ["state/status"], service="candidate", contract=GOVERNED)
        h3 = subscriber(bus.h_session, [], service="candidate", contract=GOVERNED)
        bus.closers += [s3, h3]
    else:
        zs3 = ZWatch(bus.endpoint, "lab/candidate", IFACE, "state/status", 24, contract=GOVERNED)
        zh3 = ZWatch(bus.endpoint, "lab/candidate", fv2.PROFILE, "heartbeat/{iface}", 24, contract=GOVERNED)
        time.sleep(1.0)
    stop = threading.Event()

    def beats() -> None:
        while not stop.wait(0.2):
            bus.g_session.put(beat, b"beat")  # no timestamp: R1 stamps it

    threading.Thread(target=beats, daemon=True).start()
    try:
        oc = make_owner(impl, bus.endpoint, service="candidate", contract=GOVERNED, ahead_beat=beat, governed=True)
        bus.closers.append(oc)
        if impl == "rust":
            from . import live

            d = live.get_descriptor(bus.g_session, oc.instance_key)
            oc._zid = json.loads(d[0].payload).get("meta", {}).get("zid") if d and d[0].ok else None
        first = oc.try_put("status", b"up")
        deadline = time.monotonic() + 8.0
        while time.monotonic() < deadline and not oc.ahead():
            time.sleep(0.1)
        guard = oc.ahead()
        held_at = time.monotonic_ns()
        time.sleep(1.2)
        before_second = time.monotonic_ns()
        second = oc.try_put("status", b"still up")
        second_at = time.monotonic_ns()
        time.sleep(2.5)
        oc.clock_right()
        right_at = time.monotonic_ns()
        # "once its guard releases": the first heartbeat whose time is known
        # (zk2py's reader), else the owner's own word; then 2.5 s more.
        released_at = None
        deadline = time.monotonic() + 6.0
        while time.monotonic() < deadline and released_at is None:
            if reader == "py":
                known = [x.arrival_ns for x in h3.answers(right_at) if x.value is not None
                         and heartbeat.reading_of(x.value["time"]) == heartbeat.INSTANT]
                released_at = known[0] if known else None
            elif impl == "py" and not oc.ahead():
                released_at = time.monotonic_ns()
            time.sleep(0.05)
        if released_at is None:
            released_at = time.monotonic_ns()
        time.sleep(2.5)
        third_at = time.monotonic_ns()
        third = oc.try_put("status", b"still up")
        time.sleep(1.5)
        end = time.monotonic_ns()
    finally:
        stop.set()
    refused = second is not None and second.startswith("refused")
    report.check(pairing, sec, "step 6: the candidate's guard holds; its first put went on, and the second is "
                               "refused, since it would carry a Zenoh timestamp (core §4.3 \"A candidate's\")",
                 guard and first is not None and first.startswith("put") and refused,
                 f"guard {guard}, first {first!r}, second {second!r}")
    if reader == "py":
        from .live import _zid_value

        puts = [x for x in s3.samples if x[1] == key and x[2] == "put"]
        # core 0.93 §8.2 "Whatever its clock" (F-467's answer): "A
        # candidate's session stamps every write while its clock is ahead
        # too"; without it "its puts carry its router's stamp or none".
        ids = [x[4].split("/", 1)[1] if x[4] else None for x in puts]
        report.check(pairing, sec, "step 6: every put of status S hears carries a Zenoh timestamp of the "
                                   "candidate's own zid, its clock ahead or set right (core 0.93 §8.2)",
                     len(ids) >= 2 and all(i is not None and _zid_value(i) == _zid_value(oc.zid()) for i in ids),
                     f"{len(ids)} puts, clocks {sorted({str(i) for i in ids})}, candidate {oc.zid()}, "
                     f"R1 {bus.r1_zid}")
        before = [x for x in puts if x[0] <= before_second]
        stamp1 = before[-1][3] if before else None
        d1 = None if stamp1 is None else f"{heartbeat.digest([(key, stamp1.width, stamp1.run, stamp1.seq)]):08x}"
        after3 = [x for x in puts if x[0] >= third_at]
        stamp3 = after3[0][3] if after3 else None
        d3 = None if stamp3 is None else f"{heartbeat.digest([(key, stamp3.width, stamp3.run, stamp3.seq)]):08x}"

        def bodies(lo: int, hi: int) -> list[dict[str, Any]]:
            return [x.value for x in h3.answers(lo) if x.value is not None and x.arrival_ns <= hi
                    and "state/status" in x.value["sections"]]

        pre = bodies(held_at + 300_000_000, before_second)
        mid = bodies(second_at + 1_100_000_000, right_at)
        post = bodies(released_at, third_at)
        late = bodies(third_at + 1_100_000_000, end)
        sec_of = lambda b: b["sections"]["state/status"]  # noqa: E731
        report.check(pairing, sec, "step 6: before the second put, its heartbeats vouch for status, the time the ahead time",
                     bool(pre) and all(b["time"] == heartbeat.AHEAD and sec_of(b)["vouched"] is True for b in pre),
                     f"{len(pre)} heartbeats: {pre[-1] if pre else None}")
        report.check(pairing, sec, "step 6: from the second put on, each heartbeat vouches for nothing, its time "
                                   "the ahead time, status's digest still over the first put's stamp",
                     bool(mid) and all(b["time"] == heartbeat.AHEAD and sec_of(b)["vouched"] is False
                                       and sec_of(b)["digest"] == d1 for b in mid),
                     f"{len(mid)} heartbeats: {mid[-1] if mid else None} (want digest {d1})")
        report.check(pairing, sec, "step 6: after the release the time is an instant, and the bit stays clear",
                     bool(post) and all(heartbeat.reading_of(b["time"]) == heartbeat.INSTANT and sec_of(b)["vouched"] is False for b in post),
                     f"{len(post)} heartbeats: {post[-1] if post else None}")
        report.check(pairing, sec, "step 6: the third put goes on, and a heartbeat after it vouches for status, its "
                                   "digest over that put's stamp",
                     third is not None and third.startswith("put") and bool(late)
                     and all(sec_of(b)["vouched"] is True and sec_of(b)["digest"] == d3 for b in late),
                     f"third {third!r}; {len(late)} heartbeats: {late[-1] if late else None} (want digest {d3})")
    else:
        zs3.wait()
        zh3.wait()
        conf = zs3.confirmations(key)
        pre = [t for t in conf if held_at + 300_000_000 <= t <= before_second]
        mid = [t for t in conf if second_at + 1_100_000_000 <= t <= third_at]
        late = [t for t in conf if t >= third_at + 1_100_000_000]
        n_mid = len([1 for t, _ in zh3.rows if second_at + 1_100_000_000 <= t <= third_at])
        report.check(pairing, sec, "step 6: zenctl watch: confirmation rows of status before the second put, none "
                                   "while heartbeats go on from it to the third put (its bit clear), and again "
                                   "after the third (zenctl shows no body, so no time)",
                     bool(pre) and not mid and n_mid >= 2 and bool(late) and third is not None
                     and third.startswith("put"),
                     f"{len(pre)} before, {len(mid)} between ({n_mid} heartbeat rows), {len(late)} after; third "
                     f"{third!r}")


# -- §3 ---------------------------------------------------------------------------------------

def section3(report: Report, pairing: str) -> None:
    """§3 at core 0.100 and text 0.7: G's answer a snapshot, its entry's
    confirmation 1 or 2 aged by §2.6 (no epoch: the owner is given no
    catalog, so 0, Unix seconds)."""
    from . import live

    sec = "§3 a GET reader's age"
    owner_impl, reader = pairing.split("-")
    impl = "rust" if owner_impl == "rust" else "py"
    bus = Bus()
    trust = fr.ClockTrust(fr.DEFAULT_DELTA_NS, word=True)
    h = fr.Horizon("within", 2)
    try:
        hb = subscriber(bus.s_session, ["state/status", "state/peer/{peer}"])
        bus.closers.append(hb)
        if reader == "py":
            s = hb
        else:
            zs = ZWatch(bus.endpoint, "lab/beacon", IFACE, "state/status", 14)
            time.sleep(1.0)
        o = make_owner(impl, bus.endpoint)
        bus.closers.append(o)
        time.sleep(0.3)
        o.put("status", b"up")
        time.sleep(0.5)
        time.sleep(2.5)

        def g() -> tuple[fr.GetReading, Any]:
            if reader == "py":
                return fr.get_reading(bus.g_session, STATUS), None
            return zget_reading(bus.endpoint, STATUS)

        raw = live.get_state(bus.g_session, STATUS, timeout=1.0)
        r1, row1 = g()
        now = time.time_ns()
        obs = r1.observation(trust, now)
        v1 = fr.judge_observation("state", {"freshness.ttl_s": 2}, obs)
        age = None if r1.confirmed_ns is None else (now - r1.confirmed_ns) / NS
        heard = [x for x in raw.snapshots if x.key == STATUS]
        entry = heard[0].pages[0]["live"] if len(heard) == 1 and heard[0].done else []
        report.check(pairing, sec, "step 1: G's answer is a snapshot of status alone, with no Zenoh timestamp; its "
                                   "entry has confirmation 1, vouched for at the snapshot's time, within jitter of G's "
                                   "clock; G judges status fresh 3 s after its put",
                     [(k, w, t) for k, w, t in raw.arrivals] == [(STATUS, "page", None)]
                     and [(e["id"], e["confirmation"]) for e in entry] == [("", "time")] and r1.snapshot
                     and age is not None and abs(age) <= 1.0 + JITTER_S and v1.verdict == fr.FRESH,
                     f"{raw.arrivals}; {entry}; aged {age} s, {v1.pair()}" + (f"; zenctl {row1}" if row1 else ""))
        # The put reaches S stamped by R1's clock, if at all.
        if reader == "py":
            ids = {x[4].split("/", 1)[1] if x[4] else None for x in s.samples if x[1] == STATUS}
        else:
            rows = [r for _, r in zs.samples(STATUS)]
            ids = {(r.get("timestamp") or {}).get("clock") for r in rows}
        from .live import _zid_value

        report.check(pairing, sec, "the put reaches S stamped by R1's clock, if at all: the owner set no Zenoh "
                                   "timestamp (core §4.3's table)",
                     all(i is None or _zid_value(i) == _zid_value(bus.r1_zid) for i in ids),
                     f"clocks {ids}, R1 {bus.r1_zid}")
        # Step 2.
        o.vouch("status", False)
        cleared = time.monotonic_ns()

        def vouching(x: Any) -> bool:
            return x.value is not None and x.value["sections"].get("state/status", {}).get("vouched") is True

        def aged() -> bool:
            # review-bot on #1090: polled, where a fixed 3.5 s slept: a
            # heartbeat after the clear that no longer vouches, and the last
            # one that did more than ttl + δ (2.5 s) back, with 0.2 s to spare
            before = [x for x in hb.heartbeats if x.arrival_ns < cleared and vouching(x)]
            after = [x for x in hb.heartbeats if x.arrival_ns > cleared and x.value is not None and not vouching(x)]
            return bool(before) and bool(after) and time.monotonic_ns() - before[-1].arrival_ns > 2.7 * NS

        deadline = time.monotonic() + 10.0
        while not aged() and time.monotonic() < deadline:
            time.sleep(0.05)
        beats = [x for x in hb.heartbeats if x.arrival_ns < cleared and vouching(x)]
        last_t = beats[-1].value["time"] if beats else None
        raw2 = live.get_state(bus.g_session, STATUS, timeout=1.0)
        r2, row2 = g()
        now = time.time_ns()
        v2 = fr.judge_observation("state", {"freshness.ttl_s": 2}, r2.observation(trust, now))
        h2 = [x for x in raw2.snapshots if x.key == STATUS]
        e2 = h2[0].pages[0]["live"] if len(h2) == 1 and h2[0].done else []
        report.check(pairing, sec, "step 2: the entry has confirmation 2, its conf the last confirmation before the bit "
                                   "cleared, to the millisecond the time H read in the last heartbeat that vouched for "
                                   "status; G judges status stale, its age above ttl + δ",
                     [(e["id"], e["confirmation"], e.get("conf")) for e in e2] == [("", "conf", last_t)]
                     and last_t is not None and r2.confirmed_ns is not None
                     and (now - r2.confirmed_ns) / NS > 2.5 and v2.verdict == fr.STALE,
                     f"{e2}; H's last vouching heartbeat {last_t}; aged "
                     f"{None if r2.confirmed_ns is None else (now - r2.confirmed_ns) / NS} s, {v2.pair()}"
                     + (f"; zenctl {row2}" if row2 else ""))
        # Step 3: §1's steps 1 and 2, peer/a vouched for, peer/b not.
        o.put("peer/a", b"1")
        o.put("peer/b", b"1")
        time.sleep(1.5)
        o.vouch("peer/b", False)
        time.sleep(1.5)
        peer = f"{BASE}/state/peer"
        beats = [x for x in hb.heartbeats if x.value is not None]
        st3 = live.get_state(bus.g_session, f"{peer}/**", timeout=1.0)
        h3 = [x for x in st3.snapshots if x.key == peer]
        got = {} if len(h3) != 1 or not h3[0].done else {
            e["id"]: (e["confirmation"], e.get("conf")) for p_ in h3[0].pages.values() for e in p_["live"]}
        last_b = None
        for x in beats:
            sec_ = x.value["sections"].get("state/peer/{peer}")
            if isinstance(sec_, dict) and sec_.get("live") == 2 and 1 in (sec_.get("vouched") or []):
                last_b = x.value["time"]
        report.check(pairing, sec, "step 3: G's collection read draws one snapshot of peer/{peer}: a with "
                                   "confirmation 1, and b with confirmation 2 and its last confirmation",
                     len(h3) == 1 and got.get("a") == ("time", None) and got.get("b", ("",))[0] == "conf"
                     and got["b"][1] is not None and (last_b is None or got["b"][1] == last_b),
                     f"{[(x.key, x.header['coll']) for x in st3.snapshots]}; {got}; H's last for b {last_b}")
        if reader != "py":
            zs.wait()
    finally:
        bus.close()


# -- §4 ---------------------------------------------------------------------------------------

def section4(report: Report, pairing: str) -> None:
    import zenoh

    from . import live
    from .budget_scenarios import Link
    from .owner import free_loopback_port

    sec = "§4 a lost change, detected and re-read"
    owner_impl, reader = pairing.split("-")
    impl = "rust" if owner_impl == "rust" else "py"
    bus = Bus()
    try:
        link = Link(bus.endpoint)
        bus.closers.append(link)
        port = free_loopback_port()
        conf = zenoh.Config()
        conf.insert_json5("mode", json.dumps("router"))
        conf.insert_json5("listen/endpoints", json.dumps([f"tcp/127.0.0.1:{port}"]))
        conf.insert_json5("connect/endpoints", json.dumps([link.endpoint]))
        conf.insert_json5("scouting/multicast/enabled", "false")
        r2 = zenoh.open(conf)
        bus.closers.append(r2)
        r2_ep = f"tcp/127.0.0.1:{port}"
        o = make_owner(impl, bus.endpoint)
        bus.closers.append(o)
        o.put("peer/a", b"1")
        o.put("peer/b", b"1")
        time.sleep(0.3)
        if reader == "py":
            ss = live.open_client(r2_ep)
            bus.closers.append(ss)
            s = subscriber(ss, ["state/peer/{peer}"], seed=True)
            bus.closers.append(s)
        else:
            zp = ZWatch(r2_ep, "lab/beacon", IFACE, "state/peer/{peer}", 18)
        # zenctl seeds by no GET of its own: its first heartbeats diverge
        time.sleep(2.0 if reader == "py" else 3.5)
        if reader == "py":
            ok1 = any(isinstance(x.answer.get("read", {}).get("sections", {}).get("state/peer/{peer}"), dict)
                      and len(x.answer["read"]["sections"]["state/peer/{peer}"]["confirmed"]) == 2
                      for x in s.answers())
        else:
            ok1 = bool(zp.confirmations(PEER_A)) and bool(zp.confirmations(PEER_B))
        report.check(pairing, sec, "step 1: S's heartbeats confirm both members" + (" (S seeds by its own GET)"
                                                                                   if reader == "py" else ""), ok1)
        # Step 2.
        link.cut()
        time.sleep(1.5)
        o.put("peer/a", b"2")
        time.sleep(1.5)
        link.heal()
        healed = time.monotonic_ns()
        time.sleep(6.0)
        if reader == "py":
            after = s.answers(healed)
            first = after[0] if after else None
            gap = first is not None and first.answer.get("read", {}).get("gap") is True
            v_gap = None if first is None else s.judge(PEER_A, first.arrival_ns + 1)
            report.check(pairing, sec, "expected 1: the first heartbeat after the heal follows a gap in its key's "
                                       "seqs", gap, f"{None if first is None else first.answer.get('read', {}).get('gap')}")
            report.note(pairing, sec, f"peer/a judged at that heartbeat: {None if v_gap is None else v_gap.pair()}")
            div = [x.answer["read"]["sections"]["state/peer/{peer}"] for x in after if "read" in x.answer]
            reads = [r for r in s.reads if r[1] >= healed]
            report.check(pairing, sec, "expected 2: no heartbeat confirms peer/{peer} until S re-reads: it diverges",
                         len(div) >= 2 and div[0] == "diverged" and div[1] == "diverged", f"{div[:4]}")
            report.check(pairing, sec, "expected 3: after two in a row diverge, S re-reads once; the answer holds "
                                       "peer/a's new stamp, and the next heartbeat confirms both",
                         len(reads) == 1 and any(isinstance(d, dict) and len(d["confirmed"]) == 2 for d in div[2:]),
                         f"reads {len(reads)}, then {div[2:5]}")
        else:
            zp.wait()
            puts_a = [r for t, r in zp.samples(PEER_A)]
            confs = [t for t in zp.confirmations(PEER_A) if t >= healed]
            report.check(pairing, sec, "zenctl watch never heard peer/a = 2 (nor its first put, before it "
                                       "subscribed), and confirms peer/a again after the heal: its re-read, as its "
                                       "rows show it",
                         not puts_a and bool(confs), f"{len(puts_a)} put rows, {len(confs)} confirmations "
                                                     f"after the heal; rows {zp.kinds()}")
            report.note(pairing, sec, f"zenctl's row kinds: {zp.kinds()}")
    finally:
        bus.close()


# -- §5 ---------------------------------------------------------------------------------------

def section5(report: Report, pairing: str) -> None:
    sec = "§5 a late joiner by S4"
    owner_impl, reader = pairing.split("-")
    impl = "rust" if owner_impl == "rust" else "py"
    bus = Bus()
    try:
        o = make_owner(impl, bus.endpoint)
        bus.closers.append(o)
        t_put = time.monotonic_ns()
        o.put("peer/a", b"1")
        o.put("peer/b", b"1")
        time.sleep(1.0)
        if reader == "py":
            s = subscriber(bus.s_session, ["state/peer/{peer}"], seed=True)
            sp = subscriber(bus.h_session, ["state/peer/{peer}"], seed=False)
            bus.closers += [s, sp]
        else:
            zp = ZWatch(bus.endpoint, "lab/beacon", IFACE, "state/peer/{peer}", 6)
            g = zget(bus.endpoint, "peer/{peer}")
            report.note(pairing, sec, f"zenctl get state answered {len((g or {}).get('rows', []))} rows")
        time.sleep(5.0)
        if reader == "py":
            first = s.answers()[0] if s.answers() else None
            fsec = None if first is None else first.answer.get("read", {}).get("sections", {}).get("state/peer/{peer}")
            v = [s.judge(k, t_put + 6 * NS).verdict for k in (PEER_A, PEER_B)]
            report.check(pairing, sec, "S confirms both members at its first heartbeat, with no re-read, and judges "
                                       "both fresh 6 s after their puts",
                         isinstance(fsec, dict) and len(fsec["confirmed"]) == 2 and not s.reads and v == [fr.FRESH] * 2,
                         f"first {fsec}, reads {len(s.reads)}, verdicts {v}")
            secs = [x.answer.get("read", {}).get("sections", {}).get("state/peer/{peer}") for x in sp.answers()]
            report.check(pairing, sec, "S′ holds no member, so its first heartbeats diverge; it re-reads once, and "
                                       "its next heartbeat confirms both",
                         secs[:2] == ["diverged", "diverged"] and len(sp.reads) == 1
                         and any(isinstance(d, dict) and len(d["confirmed"]) == 2 for d in secs[2:]),
                         f"{secs[:4]}, reads {len(sp.reads)}")
        else:
            zp.wait()
            a, b = zp.confirmations(PEER_A), zp.confirmations(PEER_B)
            report.check(pairing, sec, "zenctl watch, a late joiner, confirms both members from its heartbeats",
                         bool(a) and bool(b), f"peer/a {len(a)}, peer/b {len(b)} confirmations; rows {zp.kinds()}")
    finally:
        bus.close()


# -- §6 ---------------------------------------------------------------------------------------

def section6(report: Report, pairing: str) -> None:
    sec = "§6 a restart, a new run"
    owner_impl, reader = pairing.split("-")
    impl = "rust" if owner_impl == "rust" else "py"
    bus = Bus()
    try:
        if reader == "py":
            s = subscriber(bus.s_session, ["state/peer/{peer}"])
            bus.closers.append(s)
        else:
            zp = ZWatch(bus.endpoint, "lab/beacon", IFACE, "state/peer/{peer}", 14)
            time.sleep(1.0)
        o = make_owner(impl, bus.endpoint)
        bus.closers.append(o)
        o.put("peer/a", b"1")
        o.put("peer/b", b"1")
        time.sleep(2.0)
        o.close()
        o2 = make_owner(impl, bus.endpoint)
        bus.closers.append(o2)
        restarted = time.monotonic_ns()
        o2.put("peer/a", b"1")
        time.sleep(6.0)
        if reader == "py":
            after = s.answers(restarted)
            gaps = [x.answer.get("read", {}).get("gap") for x in after if "read" in x.answer]
            secs = [x.answer["read"]["sections"]["state/peer/{peer}"] for x in after if "read" in x.answer]
            report.check(pairing, sec, "no gap: the new instance's heartbeats are of another run", not any(gaps),
                         f"gaps {gaps[:4]}")
            report.check(pairing, sec, "the leftover: S's view holds peer/b of the old run, so its heartbeats "
                                       "diverge; the re-read replaces the view, peer/b leaves it, and the next "
                                       "heartbeat confirms peer/a alone",
                         "diverged" in secs and any(isinstance(d, dict) and d["confirmed"] == [PEER_A] for d in secs)
                         and PEER_B not in s.view.members and len([r for r in s.reads if r[1] >= restarted]) == 1,
                         f"{secs[:5]}, reads {len(s.reads)}, view {sorted(s.view.members)}")
            last_b = s.heard[PEER_B].last_confirmation if PEER_B in s.heard else None
            v = None if last_b is None else s.judge(PEER_B, last_b + 4_100_000_000)
            later_b = [x for x in after if isinstance(x.answer.get("read", {}).get("sections", {}).get(
                "state/peer/{peer}"), dict) and PEER_B in x.answer["read"]["sections"]["state/peer/{peer}"]["confirmed"]]
            report.check(pairing, sec, "no heartbeat confirms peer/b again, and S judges it stale more than 4 s after "
                                       "its last confirmation",
                         not later_b and v is not None and v.verdict == fr.STALE, f"{None if v is None else v.pair()}")
        else:
            zp.wait()
            b = [t for t in zp.confirmations(PEER_B) if t >= restarted]
            a = [t for t in zp.confirmations(PEER_A) if t >= restarted]
            report.check(pairing, sec, "zenctl watch confirms peer/a after the restart, and never peer/b again",
                         bool(a) and not b, f"peer/a {len(a)}, peer/b {len(b)}; rows {zp.kinds()}")
    finally:
        bus.close()


# -- §7 ---------------------------------------------------------------------------------------

FACE_POLICY = """system   = "lab"
services = ["beacon"]

[face.rf]
far          = "ground"
attach       = "client"
select       = { link_protocols = ["unixsock-stream"] }
class        = "constrained"
expose       = "link"
interval_s   = 2
max_outage_s = 60
batch_bytes  = 1000
link_bps     = 2400
"""


def section7(report: Report, pairing: str) -> None:
    import zenoh

    from . import link, live
    from .contract import load_contract
    from .owner import free_loopback_port

    sec = "§7 across a face"
    owner_impl, reader = pairing.split("-")
    impl = "rust" if owner_impl == "rust" else "py"
    face_c = load_contract(BEACON_FACE)
    std = fv2.standard_contract()
    plan = link.plan(FACE_POLICY, {"beacon": [IFACE, fv2.PROFILE]},
                     {IFACE: {"revisions": [link.revision_of(face_c)]},
                      fv2.PROFILE: {"revisions": [link.revision_of(std)]}})
    face = plan["faces"][0]
    rules = [r["key_expr"] for r in (face["downsampling"] or {}).get("rules", [])]
    hb_key = heartbeat.heartbeat_key("lab", "beacon", IFACE)
    denied = [k for d in face["deny"] for k in d["key_exprs"]
              if zenoh.KeyExpr(k).intersects(zenoh.KeyExpr(hb_key))]
    ev = [e for e in face["liveness"] if e["service"] == "lab/beacon"]
    report.check(pairing, sec, "the plan: one downsampling rule, level's, none for the heartbeat key; no deny "
                               "reaches it; lab/beacon's evidence lists freshness.v2/stream/heartbeat/beacon.v2",
                 rules == [f"{BASE}/stream/level"] and not denied
                 and ev and "freshness.v2/stream/heartbeat/beacon.v2" in ev[0]["evidence"],
                 f"rules {rules}, denies reaching it {denied}, evidence {ev}")
    workdir = tempfile.mkdtemp(prefix="zk2py-fv2-face-")
    sock = os.path.join(workdir, "face.sock")
    port = free_loopback_port()
    near = f"tcp/127.0.0.1:{port}"
    conf = zenoh.Config()
    conf.insert_json5("mode", json.dumps("router"))
    conf.insert_json5("listen/endpoints", json.dumps([near, f"unixsock-stream/{sock}"]))
    conf.insert_json5("scouting/multicast/enabled", "false")
    conf.insert_json5("timestamping/enabled", "true")
    for k, v in link.router_extras(face).items():
        conf.insert_json5(k, json.dumps(v))
    r1 = zenoh.open(conf)
    closers: list[Any] = []
    try:
        far_ep = f"unixsock-stream/{sock}"
        if reader == "py":
            fs = live.open_client(far_ep)
            closers.append(fs)
            f_hb = fv2.Subscriber(fs, "lab/beacon", face_c.canonical, face_c.fingerprint, follows=["state/status"])
            levels: list[int] = []
            closers.append(f_hb)
            closers.append(fs.declare_subscriber(f"{BASE}/stream/level",
                                                 zenoh.handlers.Callback(lambda s: levels.append(time.monotonic_ns()))))
        else:
            zh = ZWatch(far_ep, "lab/beacon", fv2.PROFILE, "heartbeat/{iface}", 7)
            zl = ZWatch(far_ep, "lab/beacon", IFACE, "stream/level", 7, contract=BEACON_FACE)
            time.sleep(1.0)
        o = make_owner(impl, near, contract=BEACON_FACE)
        closers.append(o)
        o.put("status", b"up")
        stop = threading.Event()

        def levels_loop() -> None:
            n = 0
            while not stop.wait(0.2):
                n += 1
                if impl == "py":
                    o.o.publish(f"{BASE}/stream/level", str(n).encode())
                else:
                    o.p.command(f"put {IFACE} stream/level")

        threading.Thread(target=levels_loop, daemon=True).start()
        t0 = time.monotonic_ns()
        time.sleep(5.0)
        end = time.monotonic_ns()
        stop.set()
        if reader == "py":
            beats = _h_beats(f_hb, t0)
            lv = [t for t in levels if t >= t0]
            last_hb = beats[-1][0] if beats else None
        else:
            zh.wait()
            zl.wait()
            beats = _z_beats(zh, t0)
            lv = [t for t, _ in zl.samples() if t >= t0]
            last_hb = beats[-1][0] if beats else None
        gaps = [(b[0] - a[0]) / NS for a, b in zip(beats, beats[1:])]
        lgaps = [(b - a) / NS for a, b in zip(lv, lv[1:])]
        report.check(pairing, sec, "no downsampling: F hears a heartbeat at least every 1 s plus jitter",
                     len(beats) >= 4 and max(gaps, default=9) <= 1.0 + JITTER_S,
                     f"{len(beats)} heartbeats, largest gap {max(gaps, default=0):.3f} s")
        report.check(pairing, sec, "level at most once every 2 s (the face's downsampling)",
                     len(lv) >= 1 and min(lgaps, default=2.0) >= 2.0 - JITTER_S,
                     f"{len(lv)} level samples, smallest gap {min(lgaps, default=0):.3f} s")
        hb_age = None if last_hb is None else (end - last_hb) / NS
        report.check(pairing, sec, "liveness: F judges the heartbeat key fresh at the end, by its horizon of 2 s, so "
                                   "lab/beacon live across the face",
                     hb_age is not None and hb_age <= 2.0, f"last heartbeat {hb_age} s before the end")
    finally:
        for c in reversed(closers):
            try:
                c.close()
            except Exception:  # noqa: BLE001
                pass
        r1.close()


# -- §9, §10 -----------------------------------------------------------------------------------

class Held:
    """§9's bus: R1 and R2, a link between them that the run stalls, the
    owner R1's client, and A and B R2's, each following ``state/status``.
    A's face states ``clocks_agree = true``, and B's states none. They
    subscribe once the owner is up (:meth:`far`): an owner puts each of its
    states as it starts, and the scenario's puts are the run's own."""

    def __init__(self, impl: str, timestamping: bool):
        import zenoh

        from . import live
        from .budget_scenarios import Link
        from .live_interop import _r1
        from .owner import free_loopback_port

        self.closers: list[Any] = []
        r1, near, _ = _r1(timestamping=timestamping)
        self.closers.append(r1)
        self.link = Link(near)
        self.closers.append(self.link)
        port = free_loopback_port()
        conf = zenoh.Config()
        conf.insert_json5("mode", json.dumps("router"))
        conf.insert_json5("listen/endpoints", json.dumps([f"tcp/127.0.0.1:{port}"]))
        conf.insert_json5("connect/endpoints", json.dumps([self.link.endpoint]))
        conf.insert_json5("scouting/multicast/enabled", "false")
        conf.insert_json5("timestamping/enabled", "true" if timestamping else "false")
        self.closers.append(zenoh.open(conf))
        self.word = fr.FaceWord()
        self.far_sessions = [live.open_client(f"tcp/127.0.0.1:{port}") for _ in range(2)]
        self.closers += self.far_sessions
        self.o = make_owner(impl, near)
        self.closers.append(self.o)
        time.sleep(0.5)

    def far(self) -> list[fv2.Subscriber]:
        """A and B, declared across the link."""
        both = [subscriber(s, ["state/status"], across=w) for s, w in zip(self.far_sessions, (self.word, None))]
        self.closers += both
        return both

    def written_after(self, s: fv2.Subscriber, utc_ms: int, vouched: bool | None = None,
                      timeout: float = 15.0) -> bool:
        """Waits until ``s`` has read a heartbeat written after ``utc_ms``
        whose own section vouches for ``status``, or does not."""
        def read() -> bool:
            for r in s.answers():
                t = (r.value or {}).get("time")
                sec = (r.value or {}).get("sections", {}).get("state/status")
                if isinstance(t, dict) and t["s"] * 1000 + t["ms"] > utc_ms and sec is not None \
                        and (vouched is None or bool(sec["vouched"]) == vouched):
                    return True
            return False

        return _until(read, timeout)

    def close(self) -> None:
        self.link.resume()
        for c in reversed(self.closers):
            try:
                c.close()
            except Exception:  # noqa: BLE001 - closing anyway
                pass


def _until(cond: Any, timeout: float = 15.0) -> bool:
    end = time.monotonic() + timeout
    while not cond():
        if time.monotonic() > end:
            return False
        time.sleep(0.01)
    return True


def _utc_ms() -> int:
    return time.time_ns() // 1_000_000


def _confirmed_since(s: fv2.Subscriber, since: int) -> bool:
    return any(isinstance(x, dict) for r in s.answers(since)
               for x in r.answer.get("read", {}).get("sections", {}).values())


def section9(report: Report, pairing: str) -> None:
    sec = "§9 a heartbeat a face held"
    owner_impl, reader = pairing.split("-")
    if reader != "py":
        return
    bus = Held("rust" if owner_impl == "rust" else "py", timestamping=True)
    try:
        o, (a, b), word = bus.o, bus.far(), bus.word
        o.put("status", b"up")
        ok = _until(lambda: _confirmed_since(a, 0) and _confirmed_since(b, 0))
        va, vb = a.judge(STATUS), b.judge(STATUS)
        report.check(pairing, sec, "step 1: a heartbeat in time confirms status for both, and neither counts a late "
                                   "one", ok and va.verdict == vb.verdict == fr.FRESH and word.late == 0,
                     f"A {va.pair()}, B {vb.pair()}, {word.late} late")
        stalled = time.monotonic_ns()
        bus.link.stall()
        time.sleep(1.5)
        o.vouch("status", False)
        cleared = _utc_ms()
        _sleep_until(stalled + 6 * NS)
        bus.link.resume()
        healed = time.monotonic_ns()
        ok = all([bus.written_after(s, cleared, False) for s in (a, b)])
        va, vb = a.judge(STATUS), b.judge(STATUS)
        held = [r for r in a.answers(healed) if r.value is not None and r.value["sections"]["state/status"]["vouched"]]
        read = [r.answer["read"]["sections"]["state/status"] for r in held if "read" in r.answer]
        gaps = [r.answer["read"]["gap"] for r in a.answers(healed) if "read" in r.answer]
        report.check(pairing, sec, "step 3: A reads each heartbeat written before the bit was cleared as late, none "
                                   "as a gap or a divergence, counts it, and judges status stale",
                     ok and read and set(read) == {"late"} and not any(gaps) and word.late >= len(read)
                     and va.verdict == fr.STALE, f"{len(read)} held that vouched, read {sorted(set(map(str, read)))}, "
                                                 f"{word.late} late, A {va.pair()}")
        report.check(pairing, sec, "step 3: B confirms status by each at its arrival, and judges it fresh",
                     ok and _confirmed_since(b, healed) and vb.verdict == fr.FRESH, f"B {vb.pair()}")
        late, again = word.late, time.monotonic_ns()
        o.vouch("status", True)
        ok = _until(lambda: _confirmed_since(a, again) and _confirmed_since(b, again))
        va, vb = a.judge(STATUS), b.judge(STATUS)
        report.check(pairing, sec, "step 4: vouched for again, both judge status fresh, and A's count stays",
                     ok and va.verdict == vb.verdict == fr.FRESH and word.late == late,
                     f"A {va.pair()}, B {vb.pair()}, {word.late} late, {late} before")
    finally:
        bus.close()


def section10(report: Report, pairing: str) -> None:
    sec = "§10 a put a face held"
    owner_impl, reader = pairing.split("-")
    if reader != "py":
        return
    bus = Held("rust" if owner_impl == "rust" else "py", timestamping=False)

    def puts(s: fv2.Subscriber) -> list[Any]:
        return [x for x in s.samples if x[1] == STATUS and x[2] == "put"]

    try:
        o, word = bus.o, bus.word
        o.vouch("status", False)
        a, b = bus.far()
        o.put("status", b"up")
        ok = _until(lambda: puts(a) and puts(b))
        first = puts(a)[0][0] if puts(a) else time.monotonic_ns()
        va, vb = a.judge(STATUS), b.judge(STATUS)
        report.check(pairing, sec, "step 1: a put reaches both with no time: A takes it as no confirmation, counts it, "
                                   "and judges status unobservable, unconfirmed; B judges it fresh",
                     ok and [x[4] for x in puts(a) + puts(b)] == [None, None] and word.unconfirmed == 1
                     and va.pair() == {"verdict": fr.UNOBSERVABLE, "reason": "unconfirmed"}
                     and vb.verdict == fr.FRESH, f"A {va.pair()}, {word.unconfirmed} counted, B {vb.pair()}")
        _sleep_until(first + 2_500_000_000)
        va, vb = a.judge(STATUS), b.judge(STATUS)
        report.check(pairing, sec, "step 2: 2.5 s later, no heartbeat having vouched for it, both judge it stale",
                     va.verdict == vb.verdict == fr.STALE, f"A {va.pair()}, B {vb.pair()}")
        since = time.monotonic_ns()
        o.vouch("status", True)
        ok = _until(lambda: _confirmed_since(a, since) and _confirmed_since(b, since))
        va, vb = a.judge(STATUS), b.judge(STATUS)
        report.check(pairing, sec, "step 3: vouched for, both judge it fresh by a heartbeat in time",
                     ok and va.verdict == vb.verdict == fr.FRESH, f"A {va.pair()}, B {vb.pair()}")
        stalled = time.monotonic_ns()
        bus.link.stall()
        time.sleep(1.0)
        o.put("status", b"down")
        time.sleep(0.5)
        o.vouch("status", False)
        withdrawn = _utc_ms()
        _sleep_until(stalled + 6 * NS)
        bus.link.resume()
        ok = all([bus.written_after(s, withdrawn, False) for s in (a, b)])
        va, vb = a.judge(STATUS), b.judge(STATUS)
        report.check(pairing, sec, "step 5: the held put gives A its value and no confirmation, a second counted, and "
                                   "at least one held heartbeat is read late: A judges status stale",
                     ok and len(puts(a)) == 2 and word.unconfirmed == 2 and word.late >= 1
                     and va.verdict == fr.STALE, f"{len(puts(a))} puts, {word.unconfirmed} counted, {word.late} late, "
                                                 f"A {va.pair()}")
        report.check(pairing, sec, "step 5: B confirms status by the put at its arrival, and judges it fresh",
                     ok and len(puts(b)) == 2 and vb.verdict == fr.FRESH, f"B {vb.pair()}")
        again = time.monotonic_ns()
        o.vouch("status", True)
        ok = _until(lambda: _confirmed_since(a, again) and _confirmed_since(b, again))
        va, vb = a.judge(STATUS), b.judge(STATUS)
        report.check(pairing, sec, "step 6: vouched for again, both judge it fresh, and A's count of puts stays at two",
                     ok and va.verdict == vb.verdict == fr.FRESH and word.unconfirmed == 2,
                     f"A {va.pair()}, B {vb.pair()}, {word.unconfirmed} counted")
    finally:
        bus.close()


SECTIONS = {1: section1, 2: section2, 3: section3, 4: section4, 5: section5, 6: section6, 7: section7,
            9: section9, 10: section10}


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="python -m zk2py.freshness_v2_scenarios")
    ap.add_argument("--pairing", action="append", choices=PAIRINGS)
    ap.add_argument("--only", type=int, action="append", choices=sorted(SECTIONS))
    args = ap.parse_args(argv)
    pairings = args.pairing or list(PAIRINGS)
    if any(p != "py-py" for p in pairings):
        need = ["owner"] if "rust-py" in pairings else []
        need += ["zenctl"] if "py-zenctl" in pairings else []
        missing = [n for n in need if not (BLACKBOX / n).is_file()]
        if missing:
            print(f"error: the black boxes {missing} are not in {BLACKBOX}", file=sys.stderr)
            return 2
    report = Report()
    for p in pairings:
        for n in args.only or sorted(SECTIONS):
            try:
                SECTIONS[n](report, p)
            except Exception as e:  # noqa: BLE001 - a section that crashes is a failure, named
                import traceback

                traceback.print_exc()
                report.check(p, f"§{n}", "the section ran", False, f"{type(e).__name__}: {e}")
    failed = [r for r in report.rows if not r[3]]
    print(f"\n{len(report.rows) - len(failed)} of {len(report.rows)} checks pass")
    by = {}
    for p, s, _, ok, _ in report.rows:
        by.setdefault((p, s.split(" ")[0]), []).append(ok)
    for (p, s), oks in sorted(by.items()):
        print(f"  {p:10s} {s:4s} {sum(oks)}/{len(oks)}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
