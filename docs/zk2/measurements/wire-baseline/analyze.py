#!/usr/bin/env python3
"""Per-direction figures for one #989 run: the drivers' counters and the relay's capture.

Usage: analyze.py <run-dir> [--json out.json] [--link-failed-at-s S --steady-end-s E]

Reads, from the run directory measure.sh or measure-w2.sh wrote:
- marks.json: each window's bounds (wall clock, seconds);
- configs/params.json: the medium and stack (absent for phase 1's runs: RF);
- counters-a.jsonl, counters-b.jsonl: each driver's management readings, stamped;
- air.jsonl: every datagram the relay carried, per direction;
- far.jsonl: what the far side's subscribers received;
- acts.jsonl (W2): when each act was made.

A window's counter delta is the reading last published at or before its end,
less the one last published at or before its start (published every second).
The relay's figures count exactly the datagrams inside the window.

W1's SDUs other than keep-alives are split into data (from each of gen's
ticks to its burst's end) and the rest; links_opened counts the InitSyns A
sent, each a transport opened again, and keepalives_lost the keep-alives the
relay dropped (on LoRa, with the times of both).

A->B is driver A's transmit side (the owner's router toward the reader's), and
B->A driver B's. Airtime is each medium's, per SDU, as fake-medium's
SimMedium charges a frame with no ARQ (sim.rs `airtime`): on RF 8 bits a byte
at 2,400 bit/s; on LoRa the Semtech formula (LoRa::airtime: 125 kHz, CR 4/5,
an 8-symbol preamble, explicit header, CRC on, low-data-rate optimisation at
SF11-12). On LoRa each direction's duty use is its airtime an hour against
EU868's 1 %, 36 s, which nothing here enforces.

freshness.v2's heartbeats (#1110's H4), in every window of a zk2c run whose far
side heard one: each key's puts, their payloads, the SDUs that carried them and
how many shared one, and the element a day (heartbeats' docstring). A bare run
decodes them; a lean run's are placed by what the far side received and when.

W2 (marks with steady_start): the steady window as above, then the acts and
the reconnect (w2's docstring says how each is costed). When the link failed
in the steady window and never came back, --link-failed-at-s says when (s
into the window) and --steady-end-s where the window is cut, before the
failure: the acts and the reconnect then ran on a link that carried nothing,
and are recorded as not measured, with the reason.
"""
import json
import math
import os
import sys
from collections import Counter

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import zdecode  # noqa: E402

DAY = 86_400
DIRS = (("ab", "a", "b"), ("ba", "b", "a"))
# Daily counts of W2's rare acts (report §2.2): an alarm raise and its resolve
# are each a transition.
W2_DAILY = {"health": 4, "event": 15, "alarm_raise": 5, "alarm_resolve": 5, "config": 5,
            # The v2 runs' other acts (#986's J5, #984's S4), each costed per act: W2
            # counts none of them.
            "alarm_refresh": 0, "desired_change": 0, "probe_desired": 0, "probe_alarms": 0}
W2_RECONNECTS = 4
# What each act moves, and how long it takes: a config change is made from
# the host by `zenctl config set`, a session that reads presence, the
# descriptor and the view before its call, and a 1.4 KB view crosses in 5 s.
ACT_ELEMENTS = {
    "health": ("health",), "event": ("events",), "alarm_raise": ("alarms",),
    "alarm_resolve": ("alarms",), "alarm_refresh": ("alarms",), "desired_change": ("desired",),
    "config": ("config", "presence", "declarations", "interests", "admin", "oam", "other"),
    "probe_desired": ("desired", "presence", "declarations", "interests", "admin", "oam", "other"),
    "probe_alarms": ("alarms", "presence", "declarations", "interests", "admin", "oam", "other"),
}
ACT_SLOT_S = 25.0
SESSION = ("presence", "declarations", "interests", "admin", "oam", "other")


def act_messages(a, msgs):
    """The messages an act made, among those of the 25 s after it.

    health, an event, an alarm raised: its element's first put from the
    device. An alarm resolved: its first put and its first delete. A config
    change: everything zenctl's session made (presence, declarations,
    interests, admin), config's requests and replies, then the first view and
    status put after the call's reply and any config event: the change's own
    re-put, since a change puts both at once.

    The v2 runs': an alarm refreshed is its first put; a change of the device's
    document is every desired message in the slot, both ways (the author's put, the
    target's report, any read it made); a host's probe is everything its session made
    and its element's requests and replies.
    """
    if a["act"] == "desired_change":
        return [x for x in msgs if x["element"] == "desired"]
    if a["act"] in ("probe_desired", "probe_alarms"):
        el = ACT_ELEMENTS[a["act"]][0]
        done = a.get("done", a["t"]) + 10
        return [x for x in msgs if x["t"] < done and (x["element"] in SESSION or (
            x["element"] == el and x["kind"].startswith(("request", "response"))))]
    if a["act"] in ("health", "event", "alarm_raise", "alarm_resolve", "alarm_refresh"):
        el = {"health": "health", "event": "events"}.get(a["act"], "alarms")
        puts = [x for x in msgs if x["dir"] == "ab" and x["element"] == el]
        first_put = [x for x in puts if x["kind"] == "push-put"][:1]
        if a["act"] == "alarm_resolve":
            return first_put + [x for x in puts if x["kind"] == "push-del"][:1]
        return first_put
    done = a.get("done", a["t"]) + 10
    out = [x for x in msgs if x["t"] < done and (x["element"] in SESSION or (
        x["element"] == "config" and x["kind"].startswith(("request", "response"))))]
    replies = [x["t"] for x in out if x["element"] == "config" and x["kind"].startswith("response")]
    after = max(replies) if replies else a["t"]
    for suffix in ("/view", "/status"):
        out += [x for x in msgs if x["element"] == "config" and x["kind"] == "push-put"
                and x["t"] >= after and (x["key"] or "").endswith(suffix)][:1]
    out += [x for x in msgs if x["element"] == "config" and "/events/" in (x["key"] or "")]
    return out
RECONNECT_ELEMENTS = ("handshake", "declarations", "presence", "admin", "interests", "oam",
                      "desired", "other")


def load_jsonl(path):
    try:
        with open(path) as f:
            return [json.loads(line) for line in f if line.strip()]
    except FileNotFoundError:
        return []


def counters(rows):
    """{suffix: [(t, value), ...]} for numeric readings.

    A driver puts each reading at `zk2/<system>/<device>/modem.v4/stream/<suffix>`
    since zenoh-modem moved to zk2 (#214), and at
    `v1/<host>/telemetry/modem/device/<device>/<suffix>` before."""
    out = {}
    for r in rows:
        k, v = r.get("key"), r.get("value")
        if not k or not isinstance(v, (int, float)) or isinstance(v, bool):
            continue
        if "/modem.v4/stream/" in k:
            suffix = k.split("/modem.v4/stream/", 1)[1]
        elif "/device/" in k:
            suffix = k.split("/device/", 1)[1].split("/", 1)[1]
        else:
            continue
        out.setdefault(suffix, []).append((r["t"], v))
    return out


def at(series, t):
    best = None
    for ts, v in series:
        if ts <= t:
            best = v
        else:
            break
    return best


def delta(series, t0, t1):
    a, b = at(series, t0), at(series, t1)
    return None if a is None or b is None else b - a


def lora(params):
    """A LoRa medium (sf7, sf9, sf12, sf7ka4); RF's are rf and rf-zk2c (#989's zk2c runs)."""
    return not params.get("medium", "rf").startswith("rf")


def airtime_fn(params):
    medium = params.get("medium", "rf")
    if not lora(params):
        rate = params.get("rate", 2400)
        return lambda n: n * 8 / rate
    sf = int("".join(c for c in medium[2:].split("ka")[0].split("-")[0] if c.isdigit()))
    t_sym = 2**sf / 125_000
    de = 1 if t_sym > 0.016 else 0

    def toa(n):
        steps = math.ceil((8 * n - 4 * sf + 28 + 16) / (4 * (sf - 2 * de)))
        return (8 + 4.25) * t_sym + (8 + max(steps, 0) * 5) * t_sym
    return toa


def keepalive_size(params):
    lean = params.get("stack") == "lean"
    frag = "fragment" in params
    # A keep-alive is 1 byte. compress stores it (+1), aead adds 13, the
    # overhead 2; a fragment packet of one tile adds rule, 0xFF and the RCS (6).
    n = 1 + (14 if lean else 0) + (6 if frag else 0) + (2 if lean else 0)
    return n


def classify(params, r):
    ka = keepalive_size(params)
    if params.get("stack") != "lean" and "fragment" not in params:
        return "keep-alive" if r["n"] == 1 and r["hex"] == "04" else "other"
    return "keep-alive" if r["n"] == ka else "other"


def initsyn_size(params):
    """An InitSyn (27 bytes, the first of a link's handshake) under the run's layers. Under a
    face (#989's zk2c runs) it carries usrpwd's extension, 30 bytes, and the far side opens."""
    n = (30 if params.get("face") else 27) + (14 if params.get("stack") == "lean" else 0)
    if "fragment" in params:
        n += 6
    return n + (2 if params.get("stack") == "lean" else 0)


def split_w1(run, d, rows):
    """W1's SDUs that are not keep-alives, as data and the rest (re-opened
    links, their declarations). Data is what A sent in the 2 s (5 s in
    tiles) before a reading reached the far side, or a period of 60 s from
    one (a reading lost on the air reaches nothing)."""
    span = 5 if "fragment" in run["params"] else 2
    # #989's LoRa runs: a frame of 3 SDUs at SF9, or a 222-B SDU in 51-B tiles at SF12,
    # takes longer to cross, and gen ticks once a face's period (marks' period_s).
    medium = run["params"].get("medium", "")
    span = {"sf9-zk2c": 6, "sf12-zk2c": 40}.get(medium, span)
    # A frame lost on the air has no arrival: its tick is a neighbour's, a period away, and
    # the neighbour may be a frame of one SDU that arrived at once, where the lost one's
    # SDUs took the span to leave. So at these two media the span counts after a tick too.
    after = span if medium in ("sf9-zk2c", "sf12-zk2c") else 0.5
    period = run["marks"].get("period_s", 60)
    if "_ticks" not in run:
        far = sorted(r["t"] for r in run["far"] if r.get("key"))
        run["_ticks"] = sorted({round(f + period * k, 3) for f in far for k in (-1, 0, 1)})
    data, rest = [], []
    for r in rows:
        hit = d == "ab" and any(f - span <= r["t"] <= f + after for f in run["_ticks"])
        (data if hit else rest).append(r)
    return data, rest


def in_window(run, d, t0, t1):
    return [r for r in run["air"] if r.get("dir") == d and t0 <= r["t"] < t1]


HEARTBEAT = "/freshness.v2/stream/heartbeat"
# The relay delivers a datagram 120 to 180 ms after it took it (150 +- 30 ms on RF), and
# the far reader prints it within milliseconds. A paced driver sends nothing for an SDU's
# own air time after it, 130 ms for 39 bytes at 2,400 bit/s.
RELAY_MIN_S = 0.10


def far_puts(run):
    """Each put the far side received, once: several far readers may hold one key (each
    reader of a class's collection holds the class's owner heartbeat key), and each prints
    the put. Rows on one key less than 1 s apart are one put."""
    if "_far_puts" not in run:
        last, out = {}, []
        for r in sorted((r for r in run["far"] if r.get("key")), key=lambda r: r["t"]):
            if r["t"] - last.get(r["key"], -1e9) >= 1.0:
                out.append(r)
            last[r["key"]] = r["t"]
        run["_far_puts"] = out
    return run["_far_puts"]


def heartbeats(run, t0, t1):
    """freshness.v2's heartbeats A->B in [t0, t1): a heartbeat per interface on
    `…/heartbeat/<iface>`, an owner heartbeat per class on `…/heartbeats/<class>` (#1110).

    Per key: the puts the owner made, received and lost; their payload sizes; the sizes of
    the SDUs that carried one, and how many carried nothing else. Then the element: its
    SDUs, bytes and air time, in the window and a day.

    A bare run decodes (zdecode): every put of the capture, a dropped SDU's too, with its
    payload, its own bytes and its SDU's. An SDU shared with another message counts for the
    heartbeat's share of its bytes, as zdecode shares every SDU.

    A lean run's SDUs are sealed. Each put the far side received (far.jsonl) is placed in
    the last SDU the relay passed at least RELAY_MIN_S before it arrived. A put that never
    arrived is a slot of its key's cadence with no arrival, and it is placed in the SDU the
    relay dropped nearest that slot, within 2 s. One it cannot place is counted
    (`lost_unplaced`) and costs nothing here. An SDU that carried other puts too counts for
    the heartbeat's share of the payload bytes it delivered. The same placing runs on a
    bare run beside its decode (`placed`), so the two can be compared.
    """
    params, air_s = run["params"], run["airtime"]
    span = t1 - t0
    scale = DAY / span
    ab = [r for r in run["air"] if r.get("dir") == "ab"]
    passed = [r for r in ab if not r["drop"]]
    dropped = [r for r in ab if r["drop"]]
    puts = far_puts(run)

    def carrier(t):
        got = None
        for r in passed:
            if r["t"] <= t - RELAY_MIN_S:
                got = r
            else:
                break
        return got

    if "_carried" not in run:
        # SDU (by its time at the relay) -> the puts it delivered.
        carried = {}
        for r in puts:
            c = carrier(r["t"])
            if c is not None:
                carried.setdefault(c["t"], []).append(r)
        run["_carried"] = carried
    carried = run["_carried"]
    keys = sorted({r["key"] for r in puts if HEARTBEAT in r["key"]})
    if not keys:
        return None

    def short(key):
        return key.split("/freshness.v2/", 1)[1]

    placed = {"keys": {}, "sdus": 0.0, "bytes": 0.0, "lost_unplaced": 0}
    used = set()
    for key in keys:
        mine = [r for r in puts if r["key"] == key]
        gaps = sorted(b["t"] - a["t"] for a, b in zip(mine, mine[1:]))
        period = gaps[len(gaps) // 2] if gaps else None
        k = {"received": 0, "lost": 0, "period_s": round(period, 2) if period else None,
             "payload_bytes": Counter(), "sdu_bytes": Counter(), "alone": 0, "shared": 0,
             "shared_with": Counter()}
        for r in mine:
            if not t0 <= r["t"] < t1:
                continue
            k["received"] += 1
            k["payload_bytes"][r["n"]] += 1
            c = carrier(r["t"])
            if c is None:
                continue
            k["sdu_bytes"][c["n"]] += 1
            others = [x for x in carried[c["t"]] if x is not r]
            if others:
                k["shared"] += 1
                for x in others:
                    k["shared_with"][short(x["key"]) if HEARTBEAT in x["key"]
                                     else x["key"].split("/", 3)[-1].rsplit("/", 1)[0]] += 1
            else:
                k["alone"] += 1
            if c["t"] not in used:
                # The SDU once, for the share of its payload bytes that were heartbeats'.
                used.add(c["t"])
                all_n = sum(x["n"] or 0 for x in carried[c["t"]])
                hb_n = sum(x["n"] or 0 for x in carried[c["t"]] if HEARTBEAT in x["key"])
                share = hb_n / all_n if all_n else 1.0
                placed["sdus"] += share
                placed["bytes"] += share * c["n"]
        # The slots of its cadence that no arrival filled.
        for a, b in zip(mine, mine[1:]):
            n = round((b["t"] - a["t"]) / period) if period else 1
            for j in range(1, n):
                slot = a["t"] + j * (b["t"] - a["t"]) / n
                if not t0 <= slot < t1:
                    continue
                k["lost"] += 1
                near = [r for r in dropped if abs(r["t"] + 0.15 - slot) <= 2.0 and r["t"] not in used]
                if not near:
                    placed["lost_unplaced"] += 1
                    continue
                c = min(near, key=lambda r: abs(r["t"] + 0.15 - slot))
                used.add(c["t"])
                k["sdu_bytes"][c["n"]] += 1
                placed["sdus"] += 1
                placed["bytes"] += c["n"]
        placed["keys"][short(key)] = {
            **{x: k[x] for x in ("received", "lost", "period_s", "alone", "shared")},
            "payload_bytes": dict(sorted(k["payload_bytes"].items())),
            "sdu_bytes": dict(sorted(k["sdu_bytes"].items())),
            "shared_with": dict(sorted(k["shared_with"].items()))}
    placed["sdus"], placed["bytes"] = round(placed["sdus"], 2), round(placed["bytes"], 1)
    placed["airtime_s"] = round(air_s(placed["bytes"]), 3)
    placed["per_day"] = {"puts": round(sum(k["received"] + k["lost"] for k in placed["keys"].values()) * scale),
                         "sdus": round(placed["sdus"] * scale), "bytes": round(placed["bytes"] * scale),
                         "airtime_s": round(air_s(placed["bytes"]) * scale, 1)}
    out = {"placed": placed}
    if params.get("stack") != "lean" and "fragment" not in params:
        if "_pushes" not in run:
            run["_pushes"] = []
            zdecode.decode(run["air"], pushes=run["_pushes"])
        mine = [x for x in run["_pushes"] if x["dir"] == "ab" and x["element"] == "heartbeat"
                and t0 <= x["t"] < t1]
        at = Counter(x["t"] for x in run["_pushes"] if x["dir"] == "ab")
        dec = {}
        for x in mine:
            k = dec.setdefault(short(x["key"]), {
                "puts": 0, "lost": 0, "payload_bytes": Counter(), "put_bytes": Counter(),
                "sdu_bytes": Counter(), "alone": 0, "shared": 0})
            k["puts"] += 1
            k["lost"] += 1 if x["drop"] else 0
            k["payload_bytes"][x["payload"]] += 1
            k["put_bytes"][x["message"]] += 1
            k["sdu_bytes"][x["sdu"]] += 1
            k["alone" if at[x["t"]] == 1 else "shared"] += 1
        out["decoded"] = {key: {**{x: k[x] for x in ("puts", "lost", "alone", "shared")},
                                **{x: dict(sorted(k[x].items()))
                                   for x in ("payload_bytes", "put_bytes", "sdu_bytes")}}
                          for key, k in sorted(dec.items())}
    return out


def window(run, name, t0, t1):
    span = t1 - t0
    scale = DAY / span
    params = run["params"]
    air_s = run["airtime"]
    res = {"window": name, "seconds": round(span, 3)}
    for d, tx, rx in DIRS:
        ctx, crx = run["counters"][tx], run["counters"][rx]
        sdus = delta(ctx.get("sdu/tx_sdus_total", []), t0, t1)
        byts = delta(ctx.get("sdu/tx_bytes_total", []), t0, t1)
        rsdus = delta(crx.get("sdu/rx_sdus_total", []), t0, t1)
        rbyts = delta(crx.get("sdu/rx_bytes_total", []), t0, t1)
        air = in_window(run, d, t0, t1)
        kinds, kbytes, kair, sizes = Counter(), Counter(), Counter(), Counter()
        for r in air:
            k = classify(params, r)
            kinds[k] += 1
            kbytes[k] += r["n"]
            kair[k] += air_s(r["n"])
            if k == "other":
                sizes[r["n"]] += 1
        layer = {}
        for key in ("layer/compress/compressed_total", "layer/compress/stored_total",
                    "layer/compress/bytes_saved_total", "layer/fragment/fragments_total",
                    "layer/aead/auth_failures_total", "layer/aead/replays_total"):
            v = delta(ctx.get(key, []), t0, t1)
            if v is not None:
                layer[key.split("/", 1)[1]] = v
        airtime = sum(air_s(r["n"]) for r in air)
        opener = "ba" if params.get("face") else "ab"
        reopened = sum(1 for r in air if r["n"] == initsyn_size(params)
                       and classify(params, r) == "other") if d == opener else None
        if name == "w1" and params.get("medium", "").endswith("-zk2c") and lora(params):
            # For #1108 (#989's LoRa runs): when each keep-alive left, and each frame's first
            # SDU, seconds into the window, so the spacing between them can be read.
            rel_ka = [round(r["t"] - t0, 2) for r in air if classify(params, r) == "keep-alive"]
            rel_at = {"keepalives_at": rel_ka}
            if d == "ab":
                data_rows, _ = split_w1(run, d, [r for r in air if classify(params, r) == "other"])
                firsts, last = [], None
                for r in sorted(data_rows, key=lambda r: r["t"]):
                    if last is None or r["t"] - last > 20:
                        firsts.append(round(r["t"] - t0, 2))
                    last = r["t"]
                rel_at["frames_at"] = firsts
        else:
            rel_at = {}
        if name == "w1":
            data, rest = split_w1(run, d, [r for r in air if classify(params, r) == "other"])
            kinds.pop("other", None), kbytes.pop("other", None), kair.pop("other", None)
            for label, rows in (("data", data), ("other", rest)):
                if rows:
                    kinds[label] = len(rows)
                    kbytes[label] = sum(r["n"] for r in rows)
                    kair[label] = sum(air_s(r["n"]) for r in rows)
        rel = {
            "tx_sdus": sdus, "tx_bytes": byts, "rx_sdus_far": rsdus, "rx_bytes_far": rbyts,
            "relay_sdus": len(air), "relay_bytes": sum(r["n"] for r in air),
            "relay_dropped": sum(1 for r in air if r["drop"]),
            "kinds": dict(kinds), "kind_bytes": dict(kbytes),
            "kind_airtime_s": {k: round(v, 3) for k, v in kair.items()},
            "other_sizes": dict(sorted(sizes.items())),
            "tx_layers": layer,
            "airtime_s": round(airtime, 3),
        }
        rel.update(rel_at)
        if reopened is not None:
            rel["links_opened"] = reopened
        rel["keepalives_lost"] = sum(1 for r in air if r["drop"] and classify(params, r) == "keep-alive")
        if lora(params):
            # On LoRa, when each keep-alive was lost and each link opened again
            # (seconds into the window): a close follows a lost keep-alive.
            rel["keepalives_lost_at"] = [round(r["t"] - t0, 1) for r in air
                                         if r["drop"] and classify(params, r) == "keep-alive"]
            if d == opener:
                rel["links_opened_at"] = [round(r["t"] - t0, 1) for r in air
                                          if r["n"] == initsyn_size(params)
                                          and classify(params, r) == "other"]
        if sdus is not None and byts is not None:
            rel["per_day"] = {
                "sdus": round(sdus * scale), "bytes": round(byts * scale),
                "airtime_s": round(airtime * scale, 1),
                "airtime_pct": round(100 * airtime * scale / DAY, 3),
                "keepalives": round(kinds.get("keep-alive", 0) * scale),
                "by_kind": {k: {"sdus": round(kinds[k] * scale), "bytes": round(kbytes[k] * scale),
                                "airtime_s": round(kair[k] * scale, 1)} for k in kinds},
            }
            if lora(params):
                rel["duty_s_per_hour"] = round(airtime * 3600 / span, 2)
                rel["duty_pct_of_eu868"] = round(100 * airtime * 3600 / span / 36, 1)
        res[d] = rel
    def resource(key):
        # An event's last chunk is its occurrence (core §2.6): count by resource.
        rest = key.split("/", 4)[-1]
        return rest.rsplit("/", 1)[0] if rest.startswith("events/") or "/events/" in rest else rest
    # A heartbeat counts once, however many far readers hold its key (far_puts).
    heard = [r for r in run["far"] if r.get("key") and HEARTBEAT not in r["key"]]
    heard += [r for r in far_puts(run) if HEARTBEAT in r["key"]]
    far = Counter(resource(r["key"]) for r in heard if t0 <= r["t"] < t1)
    if far:
        res["far_samples"] = dict(sorted(far.items()))
    # zk2c's (#989): each frame's payload size as the far reader got it, and
    # what its records held (every field known, or every one absent).
    sizes = {}
    for r in heard:
        if r.get("key") and t0 <= r["t"] < t1 and r.get("n") is not None:
            sizes.setdefault(resource(r["key"]), Counter())[r["n"]] += 1
    if sizes and any("/frames/" in k or "/events/" in k for k in sizes):
        res["far_payload_bytes"] = {k: dict(sorted(v.items())) for k, v in sorted(sizes.items())}
    if params.get("medium", "").endswith("-zk2c"):
        hb = heartbeats(run, t0, t1)
        if hb:
            res["heartbeats"] = hb
    if params.get("stack") != "lean" and "fragment" not in params:
        # A bare run decodes: each element's share of the window, per day.
        got = zdecode.decode(run["air"], t0, t1)
        res["elements_per_day"] = {
            d: {el: {"bytes": round(v["bytes"] * scale), "sdus": round(v["sdus"] * scale, 1)}
                for el, v in got[d].items()} for d in ("ab", "ba")}
        res["decode_errors"] = got["errors"]
        # The v2 runs' messages, one by one (#986's J5, #984's S4): each desired, alarms or
        # heartbeat message's own bytes and its SDU's, counted by kind and key's end.
        msgs = []
        zdecode.decode(run["air"], t0, t1, listing=msgs)
        each = Counter()
        for x in msgs:
            if x["element"] in ("desired", "alarms", "heartbeat"):
                tail = "/".join((x["key"] or "").split("/")[-3:])
                each[(x["dir"], x["element"], x["kind"], tail, x["own"], x["sdu"])] += 1
        res["messages"] = [{"dir": d, "element": el, "kind": k, "key": tail, "own": own,
                            "sdu": sdu, "count": n}
                           for (d, el, k, tail, own, sdu), n in sorted(each.items())]
        # Each transport opened in the window, by its InitSyn, decoded (a
        # face's usrpwd and 16-bit resolution change the InitSyn's size).
        res["opens_at"] = {d: [round(t - t0, 1) for t in got["opens"][d]] for d in ("ab", "ba")}
    return res


def totals(rows, air_s):
    return {"sdus": len(rows), "bytes": sum(r["n"] for r in rows),
            "airtime_s": sum(air_s(r["n"]) for r in rows)}


def w2(run, steady):
    """Acts and the reconnect, against the steady window.

    Bare runs decode (zdecode): an act's cost is what its elements carried in
    the act's slot, less what the steady window carried of the same elements
    in as long a span. The reconnect's cost is what it carried from the cut to
    the end of the elements a reconnect makes (handshake, declarations,
    presence, admin, interests, oam, desired's re-seed), less the steady
    window's rate of them; what the periodic elements lost while the link was
    down is stated beside it. Every run also gets the net excess: everything
    from the cut to the end, less the steady window's rate over that span.
    """
    m, params, air_s = run["marks"], run["params"], run["airtime"]
    t0, t1 = m["steady_start"], m["steady_end"]
    span0 = t1 - t0
    decodable = params.get("stack") != "lean" and "fragment" not in params
    out = {"daily_counts": W2_DAILY, "reconnects_per_day": W2_RECONNECTS, "decoded": decodable}
    rate = {}
    if decodable:
        st = zdecode.decode(run["air"], t0, t1)
        rate = {d: {el: (v["bytes"] / span0, v["sdus"] / span0) for el, v in st[d].items()}
                for d in ("ab", "ba")}
    acts = [a for a in run["acts"] if "act" in a]
    failed = run.get("link_failed_at_s")
    if failed is not None:
        out["not_measured"] = (
            f"the link failed {failed} s into the steady window and never came back: the acts, "
            "the reconnect and the config changes ran on a link that carried nothing")
        acts, m = [], {k: v for k, v in m.items() if k not in ("cut", "end")}
    if decodable:
        slots, per = [], {}
        for a in acts:
            msgs = []
            zdecode.decode(run["air"], a["t"], a["t"] + ACT_SLOT_S, listing=msgs)
            mine = act_messages(a, msgs)
            row = {"act": a["act"], "t": a["t"]}
            for d in ("ab", "ba"):
                ms = [x for x in mine if x["dir"] == d]
                row[d] = {"bytes": round(sum(x["bytes"] for x in ms), 1),
                          "sdus": round(sum(x["sdus"] for x in ms), 2),
                          "messages": [f'{x["element"]}:{x["kind"]}:{(x["key"] or "")[-40:]}' for x in ms],
                          # Each message's own bytes and its SDU's (the v2 runs' per-message table).
                          "sizes": [[x["own"], x["sdu"]] for x in ms]}
                per.setdefault(a["act"], {}).setdefault(d, []).append(row[d])
            slots.append(row)
        out["act_slots"] = slots
        out["acts"] = {}
        for kind, dirs in per.items():
            out["acts"][kind] = {}
            for d, rows in dirs.items():
                mb = sum(r["bytes"] for r in rows) / len(rows)
                mn = sum(r["sdus"] for r in rows) / len(rows)
                daily = W2_DAILY[kind]
                out["acts"][kind][d] = {"per_act": {"bytes": round(mb, 1), "sdus": round(mn, 2)},
                                        "per_day": {"bytes": round(mb * daily), "sdus": round(mn * daily, 1)}}
    if "cut" in m and "end" in m:
        rec_end = m.get("reconnected", m["end"])
        span = rec_end - m["cut"]
        rec = {}
        for d, _, _ in DIRS:
            r = {k: steady[d]["relay_" + k] / steady["seconds"] for k in ("sdus", "bytes")}
            r["airtime_s"] = steady[d]["airtime_s"] / steady["seconds"]
            cut = totals(in_window(run, d, m["cut"], m["restore"]), air_s)
            after = totals(in_window(run, d, m["restore"], rec_end), air_s)
            gross = {k: cut[k] + after[k] for k in cut}
            rec[d] = {"cut_s": round(m["restore"] - m["cut"], 3), "after_s": round(rec_end - m["restore"], 3),
                      "during_cut": {k: round(v, 3) for k, v in cut.items()},
                      "after_restore": {k: round(v, 3) for k, v in after.items()},
                      "net_excess": {k: round(gross[k] - r[k] * span, 1) for k in gross}}
        if decodable:
            got = zdecode.decode(run["air"], m["cut"], rec_end)
            for d in ("ab", "ba"):
                made, lost = {}, {}
                for el, v in got[d].items():
                    rb, rn = rate[d].get(el, (0, 0))
                    ex = (round(v["bytes"] - rb * span, 1), round(v["sdus"] - rn * span, 2))
                    (made if el in RECONNECT_ELEMENTS else lost)[el] = {"bytes": ex[0], "sdus": ex[1]}
                for el, (rb, rn) in rate[d].items():
                    if el not in got[d] and el not in RECONNECT_ELEMENTS:
                        lost[el] = {"bytes": round(-rb * span, 1), "sdus": round(-rn * span, 2)}
                rec[d]["made"] = made
                rec[d]["periodic_change"] = lost
                rec[d]["cost"] = {"bytes": round(sum(v["bytes"] for v in made.values()), 1),
                                  "sdus": round(sum(v["sdus"] for v in made.values()), 2)}
        out["reconnect"] = rec
    day = {}
    for d, _, _ in DIRS:
        pd = steady[d]["per_day"]
        day[d] = {"steady": {k: pd[k] for k in ("sdus", "bytes")}}
        if "acts" in out:
            day[d]["acts"] = {k: round(sum(v[d]["per_day"][k] for v in out["acts"].values()), 1)
                              for k in ("sdus", "bytes")}
        rc = out.get("reconnect", {}).get(d, {})
        if "cost" in rc:
            day[d]["reconnects"] = {k: round(W2_RECONNECTS * rc["cost"][k], 1) for k in ("sdus", "bytes")}
        day[d]["total"] = {k: round(sum(v[k] for v in day[d].values()), 1) for k in ("sdus", "bytes")}
    out["per_day"] = day
    return out


def main():
    path = sys.argv[1]
    marks = json.load(open(f"{path}/marks.json"))
    pfile = f"{path}/configs/params.json"
    params = json.load(open(pfile)) if os.path.exists(pfile) else {
        "medium": "rf", "rate": 2400, "stack": marks.get("stack", "bare")}
    run = {
        "marks": marks, "params": params, "airtime": airtime_fn(params),
        "counters": {x: counters(load_jsonl(f"{path}/counters-{x}.jsonl")) for x in "ab"},
        "air": load_jsonl(f"{path}/air.jsonl"),
        "far": load_jsonl(f"{path}/far.jsonl"),
        "acts": load_jsonl(f"{path}/acts.jsonl"),
    }
    out = {"run": os.path.basename(os.path.normpath(path)), "medium": params.get("medium"),
           "stack": params.get("stack"), "loss": params.get("loss", marks.get("loss")),
           "windows": []}

    def opt(name):
        return float(sys.argv[sys.argv.index(name) + 1]) if name in sys.argv else None
    if opt("--link-failed-at-s") is not None:
        run["link_failed_at_s"] = out["link_failed_at_s"] = opt("--link-failed-at-s")
        cut = opt("--steady-end-s")
        assert cut is not None and cut < run["link_failed_at_s"], "--steady-end-s before the failure"
        out["steady_window_s"] = {"made": round(marks["steady_end"] - marks["steady_start"], 3), "used": cut}
        marks = dict(marks, steady_end=marks["steady_start"] + cut)
        run["marks"] = marks
    for name, a, b in (("idle", "idle_start", "idle_end"), ("w1", "w1_start", "w1_end"),
                       ("steady", "steady_start", "steady_end")):
        if a in marks and b in marks:
            out["windows"].append(window(run, name, marks[a], marks[b]))
    if "steady_start" in marks:
        out["w2"] = w2(run, out["windows"][-1])
    text = json.dumps(out, indent=1)
    if "--json" in sys.argv:
        with open(sys.argv[sys.argv.index("--json") + 1], "w") as f:
            f.write(text + "\n")
    print(text)


if __name__ == "__main__":
    main()
