#!/usr/bin/env python3
"""Read a soak.py run (rc-023, #975 and #989): each reopen, what crossed after it, each
probe's verdict, and each process's RSS over the run.

Usage: soak-analyze.py <logs-dir> [--json out.json]

- **Reopens.** For each, its kind and when the stopped process was started again; then, to
  the next reopen, what the relay passed each way, the first frames/fast frame the far
  reader got after it, and every far key's rows: a link that came back carries frames
  again, and one that did not carries none.
- **Probes.** Each round's tools, their exit, their time and the judgement or verdict
  their JSON states, so a silence after a reopen is told from an answer.
- **Memory.** Each process by the name wire.sh or soak.py gave it, its samples once a minute,
  each its RssAnon and its VmSwap together, the memory it allocated, whether resident or
  swapped out (a host short of memory shrinks RSS alone, which is no process's doing):
  the first, at 10 minutes, the last and the largest, the least-squares slope over each half
  of its life, KB an hour, and the median of each third. A process grows without levelling
  off when its last third's median is over its middle third's by more than 2 % and 512 KB,
  and over the largest sample of its first third: a process that levels off holds its middle
  third's size, give or take its own noise.
- **Readers** (rc-023-soak-face-3, #1185): each far frame reader's rows (far.jsonl, and
  far-<n>.jsonl for soak.py --readers), its first frame after each restart, and each of its
  re-declarations and repairs from its log (far-modem*.log, `zenkey::redeclare` at info),
  counted (`redeclared`, `repaired`, `failed`) and placed in the reopen whose span holds it.
  **Silences:** for each reader and each resource it heard (an event's key less its
  occurrence), the gaps between its rows from the soak's start to its end, the longest, and
  every one over --silence-s, with the reopens it spans; gen's plan (gen.log) gives each
  event's cap on occurrences over the run (`events_cap`), so an event silent after its last is
  told from a lost one.
Standard library only.
"""
import argparse
import json
import os
import re
from collections import Counter, defaultdict
from datetime import datetime

ANSI = re.compile(r"\x1b\[[0-9;]*m")


def jsonl(path):
    if not os.path.exists(path):
        return []
    out = []
    for line in open(path):
        try:
            out.append(json.loads(line))
        except ValueError:
            pass
    return out


def slope(points):
    """Least squares, KB an hour, over (t seconds, kb)."""
    if len(points) < 3:
        return None
    n = len(points)
    mt = sum(t for t, _ in points) / n
    mv = sum(v for _, v in points) / n
    var = sum((t - mt) ** 2 for t, _ in points)
    if var == 0:
        return None
    return round(sum((t - mt) * (v - mv) for t, v in points) / var * 3600, 1)


def verdict(doc):
    """The judgement a tool's JSON states, in its own words, or None."""
    if not isinstance(doc, dict):
        return None
    for k in ("judgement", "verdict", "answer", "result", "outcome"):
        v = doc.get(k)
        if isinstance(v, dict):
            words = {x: v[x] for x in ("answer", "reason", "verdict", "level") if x in v}
            if words:
                return words
        elif isinstance(v, str):
            return {k: v}
    return None


def summarize_probe(logs, rnd, name):
    stem = f"{logs}/probe-{rnd:02d}-{name}"
    text = open(f"{stem}.json").read() if os.path.exists(f"{stem}.json") else ""
    try:
        doc = json.loads(text) if text.strip() else None
    except ValueError:
        doc = None
        for line in text.splitlines():           # ndjson: the envelope first
            try:
                doc = json.loads(line)
                break
            except ValueError:
                continue
    out = {"verdict": verdict(doc)}
    if isinstance(doc, dict):
        for k in ("state", "status", "health", "phase", "converged", "applied", "outcome"):
            if k in doc and not isinstance(doc[k], (dict, list)):
                out[k] = doc[k]
    return out


def resource(key):
    """A far row's resource: its key from the interface on, an event's occurrence dropped."""
    parts = key.split("/")[3:]
    if len(parts) > 2 and parts[1] == "events":
        parts = parts[:-1]
    return "/".join(parts)


def reader_acts(path):
    """Each re-declaration, repair and failure a reader's log states (zenkey::redeclare)."""
    out = []
    if not os.path.exists(path):
        return out
    for line in open(path, errors="replace"):
        line = ANSI.sub("", line)
        if "zenkey::redeclare" not in line:
            continue
        try:
            t = datetime.fromisoformat(line.split()[0].replace("Z", "+00:00")).timestamp()
        except ValueError:
            continue
        if "declared a repair subscription" in line:
            act = "repaired"
        elif "declared a silent subscription again" in line:
            act = "redeclared"
        elif "declaring a silent subscription again failed" in line:
            act = "failed"
        else:
            continue
        key = re.search(r"\bkey=(\S+)", line)
        repair = re.search(r"\brepair=(\S+)", line)
        out.append({"t": t, "act": act, "key": key.group(1) if key else None,
                    **({"repair": repair.group(1)} if repair else {})})
    return out


def events_caps(path):
    """gen's plan: each event resource's cap on occurrences over the run."""
    caps = {}
    for r in jsonl(path):
        if r.get("kind") == "event" and "events_cap" in r:
            caps["/".join(r["key"].split("/")[3:])] = r["events_cap"]
    return caps


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("logs")
    ap.add_argument("--json")
    ap.add_argument("--rss", help="the samples, if not LOGS/rss.jsonl (rc-023's sampler with swap)")
    ap.add_argument("--silence-s", type=float, default=400,
                    help="a reader's gap on a resource longer than this is listed")
    a = ap.parse_args()
    logs = a.logs
    marks = json.load(open(f"{logs}/marks.json"))
    acts = jsonl(f"{logs}/acts.jsonl")
    air = [r for r in jsonl(f"{logs}/air.jsonl") if "dir" in r]
    far = [r for r in jsonl(f"{logs}/far.jsonl") if r.get("key")]
    end = marks.get("end") or max([r["t"] for r in air] + [0])
    # Samples to the end mark: the teardown after it is no process's life.
    rss = [r for r in jsonl(a.rss or f"{logs}/rss.jsonl") if r["t"] <= end]
    soak_start = marks["soak_start"]
    res = {"run": os.path.basename(logs.rstrip("/")),
           "hours": round((end - soak_start) / 3600, 2)}

    reopens = [x for x in acts if str(x.get("mark", "")).startswith("reopen_")]
    restarted = {x["mark"].split("_")[1]: x for x in acts
                 if str(x.get("mark", "")).startswith("restarted_")}
    rows = []
    for k, x in enumerate(reopens):
        i = x["mark"].split("_")[1]
        t0 = restarted.get(i, x)["t"]
        t1 = reopens[k + 1]["t"] if k + 1 < len(reopens) else end
        seg = [r for r in air if t0 <= r["t"] < t1]
        per = {}
        for d in ("ab", "ba"):
            s = [r for r in seg if r["dir"] == d]
            passed = [r for r in s if not r["drop"] and not r.get("cut")]
            per[d] = {"sdus": len(s), "passed": len(passed), "bytes": sum(r["n"] for r in passed),
                      "first_s": round(passed[0]["t"] - t0, 1) if passed else None,
                      "last_s": round(passed[-1]["t"] - t0, 1) if passed else None}
        fr = [r for r in far if t0 <= r["t"] < t1]
        frames = [r for r in fr if r["key"].endswith("/frames/fast")]
        keys = Counter("/".join(r["key"].split("/")[3:]) for r in fr)
        rows.append({"reopen": int(i), "kind": x.get("kind"), "at": round(x["t"] - soak_start, 1),
                     "restart_s": round(t0 - x["t"], 2), "span_s": round(t1 - t0, 1),
                     "air": per, "frames": len(frames),
                     "first_frame_s": round(frames[0]["t"] - t0, 1) if frames else None,
                     "far_keys": dict(sorted(keys.items())),
                     "link_back": bool(frames)})
    res["reopens"] = rows

    probes = defaultdict(dict)
    for x in acts:
        if "probe" in x:
            p = {"exit": x["exit"], "seconds": round(x["done"] - x["t"], 1),
                 **summarize_probe(logs, x["round"], x["probe"])}
            if x["exit"] not in (0, 1):
                p["stderr"] = x.get("stderr", "")[-200:]
            probes[x["round"]][x["probe"]] = p
    res["probes"] = {str(k): v for k, v in sorted(probes.items())}
    tally = defaultdict(Counter)
    for rnd in probes.values():
        for name, p in rnd.items():
            tally[name][str(p["exit"])] += 1
    res["probe_exits"] = {k: dict(v) for k, v in sorted(tally.items())}

    # Each far frame reader: far.jsonl is far-modem's (under --face its only writer), and
    # far-<n>.jsonl far-modem-<n>'s.
    readers = []
    for f in sorted(os.listdir(logs), key=lambda f: (len(f), f)):
        m = re.fullmatch(r"far(?:-(\d+))?\.jsonl", f)
        if m:
            readers.append(("far-modem" if m.group(1) is None else f"far-modem-{m.group(1)}",
                            f"{logs}/{f}"))
    caps = events_caps(f"{logs}/gen.log")
    spans = [(int(r["reopen"]), restarted.get(str(r["reopen"]), {}).get("t"), r) for r in rows]

    def reopen_of(t):
        held = [i for i, t0, _ in spans if t0 is not None and t >= t0]
        return held[-1] if held else 0

    res["readers"] = {}
    for name, path in readers:
        got = [r for r in jsonl(path) if r.get("key") and soak_start <= r["t"] <= end]
        first = {}
        for i, t0, r in spans:
            if t0 is None:
                # A reopen with no restart mark: a restart that failed, or a run cut short.
                first[str(i)] = None
                continue
            t1 = t0 + r["span_s"]
            fr = [x["t"] for x in got if t0 <= x["t"] < t1 and x["key"].endswith("/frames/fast")]
            first[str(i)] = round(fr[0] - t0, 1) if fr else None
        by = defaultdict(list)
        for x in got:
            by[resource(x["key"])].append(x["t"])
        silences = {}
        for res_name, ts in sorted(by.items()):
            ts.sort()
            edges = [soak_start, *ts, end]
            gaps = [(edges[k], edges[k + 1]) for k in range(len(edges) - 1)]
            longest = max(gaps, key=lambda g: g[1] - g[0])
            over = [{"from_s": round(a0 - soak_start, 1), "to_s": round(b0 - soak_start, 1),
                     "s": round(b0 - a0, 1), "to_end": b0 == end,
                     "reopens": sorted({reopen_of(a0), reopen_of(b0)})}
                    for a0, b0 in gaps if b0 - a0 > a.silence_s]
            silences[res_name] = {"rows": len(ts), "last_s": round(ts[-1] - soak_start, 1),
                                  "longest_s": round(longest[1] - longest[0], 1),
                                  "longest_from_s": round(longest[0] - soak_start, 1),
                                  **({"events_cap": caps[res_name]} if res_name in caps else {}),
                                  "over": over}
        acts_of = [x for x in reader_acts(f"{logs}/{name}.log") if x["t"] <= end]
        counts = Counter(x["act"] for x in acts_of)
        res["readers"][name] = {
            "rows": len(got), "first_frame_s": first,
            "counts": {k: counts.get(k, 0) for k in ("redeclared", "repaired", "failed")},
            "acts": [{"at_s": round(x["t"] - soak_start, 1), "reopen": reopen_of(x["t"]),
                      **{k: v for k, v in x.items() if k != "t"}} for x in acts_of],
            "silences": silences}

    series = defaultdict(list)
    for r in rss:
        # What a process allocated: its anonymous pages, resident or swapped out (its RSS
        # alone where a sample has neither).
        held = r["anon_kb"] + r["swap_kb"] if "anon_kb" in r else r["rss_kb"]
        series[(r["name"], r["comm"], r["pid"])].append((r["t"], held))
    procs = []
    for (name, comm, pid), pts in sorted(series.items(), key=lambda kv: (kv[0][0], kv[0][2])):
        pts.sort()
        t_first = pts[0][0]
        life = pts[-1][0] - t_first
        after10 = [v for t, v in pts if t - t_first >= 600]
        half = t_first + life / 2
        first_half = [(t - t_first, v) for t, v in pts if t <= half]
        second_half = [(t - t_first, v) for t, v in pts if t >= half]
        s1, s2 = slope(first_half), slope(second_half)
        last = pts[-1][1]
        thirds = [sorted(v for t, v in pts if t_first + life * k / 3 <= t <= t_first + life * (k + 1) / 3)
                  for k in range(3)]
        med = [x[len(x) // 2] if x else None for x in thirds]
        grows = (life >= 1800 and None not in med
                 and med[2] - med[1] > max(0.02 * med[1], 512) and med[2] > max(thirds[0]))
        procs.append({"name": name, "comm": comm, "pid": pid, "minutes": round(life / 60, 1),
                      "samples": len(pts), "first_kb": pts[0][1],
                      "at_10min_kb": after10[0] if after10 else None, "last_kb": last,
                      "max_kb": max(v for _, v in pts), "slope_first_half_kb_h": s1,
                      "slope_second_half_kb_h": s2, "median_by_third_kb": med,
                      "grows_without_levelling": grows})
    res["rss"] = procs

    if a.json:
        with open(a.json, "w") as f:
            json.dump(res, f, indent=1)
            f.write("\n")
    print(f"{res['run']}: {res['hours']} h after the setup, {len(rows)} reopens")
    for r in rows:
        print(f"  reopen {r['reopen']:2d} {r['kind']:9s} +{r['at']:7.1f}s: frames {r['frames']:2d} "
              f"(first +{r['first_frame_s']}s), A->B {r['air']['ab']['passed']} SDUs "
              f"(last +{r['air']['ab']['last_s']}s), B->A {r['air']['ba']['passed']}")
    for rnd, ps in res["probes"].items():
        print(f"  round {rnd}: " + ", ".join(f"{n} {p['exit']}" + (f" {p['verdict']}" if p.get('verdict') else "")
                                           for n, p in ps.items()))
    for name, rd in res["readers"].items():
        print(f"  reader {name}: {rd['rows']} rows, {rd['counts']}, first frame after each restart "
              + ", ".join(f"{i}:{s}" for i, s in rd["first_frame_s"].items()))
        for x in rd["acts"]:
            print(f"    +{x['at_s']}s (reopen {x['reopen']}) {x['act']} {x['key']}")
        for res_name, sl in rd["silences"].items():
            cap = f", cap {sl['events_cap']}" if "events_cap" in sl else ""
            print(f"    {res_name}: {sl['rows']} rows, last +{sl['last_s']}s{cap}, longest "
                  f"{sl['longest_s']}s from +{sl['longest_from_s']}s; over: "
                  + "; ".join(f"{o['s']}s +{o['from_s']}..{o['to_s']} reopens {o['reopens']}"
                              + (" (to the end)" if o["to_end"] else "") for o in sl["over"]))
    for p in procs:
        flag = "  GROWS" if p["grows_without_levelling"] else ""
        print(f"  rss {p['name']:18s} {p['comm']:15s} {p['minutes']:6.1f} min {p['first_kb']:>8} -> "
              f"{p['last_kb']:>8} KB (max {p['max_kb']}), KB/h {p['slope_first_half_kb_h']} then "
              f"{p['slope_second_half_kb_h']}, thirds {p['median_by_third_kb']}{flag}")


if __name__ == "__main__":
    main()
