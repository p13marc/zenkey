#!/usr/bin/env python3
"""Whether W2's link carried, window by window, and came back (zenoh-modem#210).

Usage: reopen.py <run dir>... [--json <out>]

For each run, from what does not need the drivers' counters:
- the far reader (far.jsonl): the samples it got in each of W2's windows, when
  the last of them came, its gaps over 60 s in the steady window, and its first
  sample after the restore;
- the relay's capture (air.jsonl): each direction's SDUs, those lost and their
  bytes, in the steady window and from the restore to the end;
- each router's log: its "Closing transport!" lines, and when the first was.

A link that stalls as #210's did shows as samples ending inside the steady
window, closes on router A, and no sample after the restore while SDUs still
cross: each new transport's handshake and declarations.
"""
import json
import re
import sys

WINDOWS = (("device_ready", "steady_start"), ("steady_start", "steady_end"),
           ("steady_end", "cut"), ("restore", "end"))
# zenohd's log lines start with an RFC 3339 time in UTC, `…T22:04:33.959100Z`.
STAMP = re.compile(r"^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)\.\d+Z")
ANSI = re.compile(r"\x1b\[[0-9;]*m")


def rows(path):
    with open(path) as f:
        return [json.loads(line) for line in f if line.strip()]


def one(run):
    with open(f"{run}/marks.json") as f:
        m = json.load(f)
    far = rows(f"{run}/far.jsonl")
    air = [r for r in rows(f"{run}/air.jsonl") if "dir" in r]
    out = {"run": run.rstrip("/").split("/")[-1], "far": {}, "air": {}, "closes": {}}
    for a, b in WINDOWS:
        got = sorted(r["t"] for r in far if m[a] <= r["t"] < m[b])
        out["far"][f"{a}..{b}"] = {
            "window_s": round(m[b] - m[a], 1), "samples": len(got),
            "last_at_s": round(got[-1] - m[a], 1) if got else None}
    steady = sorted(r["t"] for r in far if m["steady_start"] <= r["t"] < m["steady_end"])
    # The window's bounds are sentinels, so a silence at its start or its end,
    # a stall that never ended, is a gap too.
    bounds = [m["steady_start"]] + steady + [m["steady_end"]]
    out["far"]["steady_gaps_over_60_s"] = [
        {"at_s": round(x - m["steady_start"], 1), "s": round(y - x, 1)}
        for x, y in zip(bounds, bounds[1:]) if y - x > 60]
    after = [r["t"] for r in far if m["restore"] <= r["t"] < m["end"]]
    out["far"]["first_after_restore_s"] = round(min(after) - m["restore"], 1) if after else None
    for a, b in (("steady_start", "steady_end"), ("restore", "end")):
        for d in ("ab", "ba"):
            sent = [r for r in air if r["dir"] == d and m[a] <= r["t"] < m[b]]
            out["air"][f"{a}..{b} {d}"] = {
                "sdus": len(sent), "lost": sum(1 for r in sent if r["drop"]),
                "bytes": sum(r["n"] for r in sent)}
    for x in "ab":
        with open(f"{run}/zenohd-{x}.log", errors="replace") as f:
            lines = [ANSI.sub("", l) for l in f if "Closing transport" in l]
        first = STAMP.match(lines[0]) if lines else None
        out["closes"][f"router_{x}"] = {"count": len(lines),
                                        "first": first.group(1) + "Z" if first else None}
    return out


def main():
    args = sys.argv[1:]
    dest = None
    if "--json" in args:
        i = args.index("--json")
        dest = args[i + 1]
        del args[i:i + 2]
    res = [one(run) for run in args]
    text = json.dumps(res if len(res) > 1 else res[0], indent=1)
    if dest:
        with open(dest, "w") as f:
            f.write(text + "\n")
    print(text)


if __name__ == "__main__":
    main()
