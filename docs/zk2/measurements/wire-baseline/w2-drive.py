#!/usr/bin/env python3
"""Drive W2 (constrained-overhead-review.md §2.2) through the owner example (#989).

Two owners, each a zenoh client, fed on standard input:
- the device, on router A: `owner --health-v1 --alarms-v1 --config --desired-target
  fleet/desired --desired-watch --desired-reread-ms 300000 h-3fa9c2d41b7e/rf0
  gendev.v1.toml`;
- the desired author, on router B: `owner --desired-author fleet/desired`.

The timeline, from the device's ready line:
1. the author puts the device's document; the device raises 3 alarms;
2. from the next 10-s boundary, every 10 s: 8 gauges and 4 counters
   (`telemetry put`), for the whole run;
3. --settle-s, then the steady window (--steady-s): nothing but the periodic;
4. the device's acts, each 4 s after a telemetry tick and at least 3 ticks
   apart: two health status changes, two events, an alarm raised and
   resolved;
5. the reconnect: the relay cut for --cut-s, restored, and --after-s to
   settle;
6. the host's acts: two config changes made from router B (`zenctl config
   set`), then --after-s.

With --zk2c (#989's zk2c run) the device is zk2's compact wire as the
reference writes it today, at link.v2's transport:
- the owner example implements health.v1, alarms.v1, config.v2 (`--config-v2`,
  rfcfg.v1, the profile's scenarios' contract) and the desired target, with
  no gendev.v1 and no telemetry puts: a status, an alarm and the record are
  put on change and vouched for by their heartbeats (freshness.v2);
- `zenctl gen` implements gendev.v1 1.1 beside it at the device's address
  (--i-know: the owner example drives no contract's frame writer but its
  scenarios'), every resource at 0.1 Hz: frames/sample gathers three 10-s
  records a frame, a frame every 30 s; its JSON streams have no subscriber
  across the link, so none crosses; its oper_change keeps its declared rate,
  60 an hour, so the events are costed per occurrence;
- the config changes are config.v2's `zenctl config set` on rfcfg.v1.
The owner is zenkey's reference, not a constrained device's firmware.

With --owner-heartbeat (#1110's H4; it needs --catalog) the device confirms
its interfaces by owner heartbeats (freshness.v2 §2.4): `owner --catalog FILE
--owner-heartbeat`, one put per class of exposure in place of each listed
interface's heartbeat. The catalog lists the device's revisions that have a
collection; gen, whose gendev.v1 has none, runs as before. The host's probes
inside the cut read through the same catalog.

With --v2 (#986's J5 and #984's S4, with --zk2c) the device's desired target and
its alarms are on their v2 profiles, and nothing else changes:
- the device is `owner --alarms-v2 --desired-v2 --desired-timeout-ms 15000 …
  w2rules.v1.toml` (--rules): its alarms are packed records written by
  w2rules.v1's table (alarms.v2 §4), and each of its re-reads is a conditional
  read (desired.v2 §2.5) that waits rf0's 15-s reply timeout, where the 1-s
  default lost some (README, "W2 zk2c");
- the author is `owner --desired-author --desired-v2`, a 16-bit run with
  --run-files;
- with --desired-ttl S both take "tasking.v2, watched" at that horizon: the
  author sends a heartbeat, and the target reads when its section moves, in
  place of its 300-s period (desired.v2 §2.5);
- the acts are W2's, and around them: a refresh of `hot`, a change of the
  device's document, the host's `zenctl desired --across-face` of it, and a
  late joiner's `zenctl alarms --across-face granted` with three alarms firing,
  then with none after the three are resolved ("nothing fires", alarms.v2
  §2.15). Each probe's JSON is LOGS/<act>-<i>.json.

With --watch (the honesty run of the same; it needs --health-contract) the
host also reads health.v1's status as a consumer does, from the device's
ready line to the end: `zenctl watch … state/status --across-face`, once
through the catalog (watch-catalog.jsonl) and once with none
(watch-none.jsonl), each row stamped. And `zenctl health --across-face
crosses` reads it 60 s before the cut, while heartbeats cross
(probe-health-crossing), and beside the two probes inside it
(probe-health-across). The costing runs leave it out: a watch re-reads its
collection by a GET of its own when it diverges, which is no part of W2.

Writes, in --logs: marks.json (every bound and act, wall clock), device.out
and author.out (each owner's answers, stamped), and acts.jsonl.
Standard library only.
"""
import argparse
import atexit
import json
import random
import signal
import socket
import subprocess
import sys
import threading
import time

DEVICE = "h-3fa9c2d41b7e/rf0"
AUTHOR = "fleet/desired"
GAUGES = {  # name: (start, step, decimals): every value written in 5 or 6 characters
    "temperature": (21.53, 0.05, 2), "humidity": (43.50, 0.10, 2), "pressure": (1013.2, 0.1, 1),
    "battery": (3.700, 0.001, 3), "rssi": (-97.5, 0.5, 1), "snr": (7.250, 0.25, 3),
    "cpu_load": (12.50, 0.5, 2), "mem_free": (51200, 64, 0),
}
COUNTERS = ("tx_frames_total", "rx_frames_total", "errors_total", "resets_total")
ALARMS = [
    {"rule": "hot", "severity": "warning", "summary": "Temperature high", "labels": {"sensor": "t1"}},
    {"rule": "battery_low", "severity": "warning", "summary": "Battery low"},
    {"rule": "link_degraded", "severity": "info", "summary": "Link margin low"},
]
TRANSIENT = {"rule": "door_open", "severity": "critical", "summary": "Enclosure door open"}
# --v2: the same alarms, by w2rules.v1's table (alarms.v2 §4). A table's rule writes its own
# summary, and `hot` carries its reading as its argument, so a new reading at one severity is
# a refresh (§2.5). No label: W2's usual record is a table's rule with none.
ALARMS_V2 = [
    {"rule": "hot", "severity": "warning", "summary": "Temperature high", "reading": "45.0"},
    {"rule": "battery_low", "severity": "warning", "summary": "Battery low"},
    {"rule": "link_degraded", "severity": "info", "summary": "Link margin low"},
]
REFRESH_V2 = {"rule": "hot", "severity": "warning", "summary": "Temperature high",
              "reading": "46.5"}
DOCUMENT = {"revision": 1, "mode": "run", "rate_hz": 5}
CHANGED = {"revision": 2, "mode": "run", "rate_hz": 2}


class Owner:
    def __init__(self, name, argv, logs):
        self.name = name
        self.out = open(f"{logs}/{name}.out", "w", buffering=1)
        self.p = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=open(f"{logs}/{name}.err", "w"), text=True, bufsize=1)
        self.lines = []
        self.cv = threading.Condition()
        self.lock = threading.Lock()
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.p.stdout:
            t = time.time()
            self.out.write(f"{t:.6f} {line}")
            with self.cv:
                self.lines.append(line.rstrip("\n"))
                self.cv.notify_all()

    def wait(self, prefix, timeout):
        end = time.time() + timeout
        with self.cv:
            while True:
                for line in self.lines:
                    if line.startswith(prefix):
                        return line
                left = end - time.time()
                if left <= 0 or self.p.poll() is not None:
                    raise SystemExit(f"{self.name}: no {prefix!r} line: {self.lines[-5:]}")
                self.cv.wait(left)

    def send(self, line):
        with self.lock:
            self.out.write(f"{time.time():.6f} > {line}\n")
            self.p.stdin.write(line + "\n")
            self.p.stdin.flush()

    def close(self):
        try:
            self.p.stdin.close()
            self.p.wait(timeout=20)
        except Exception:
            self.p.kill()


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--owner", required=True)
    ap.add_argument("--zenctl", required=True)
    ap.add_argument("--contract", required=True)
    ap.add_argument("--device-connect", required=True)
    ap.add_argument("--host-connect", required=True)
    ap.add_argument("--control", required=True, help="the relay's control address")
    ap.add_argument("--logs", required=True)
    ap.add_argument("--settle-s", type=float, default=120)
    ap.add_argument("--steady-s", type=float, default=2100)
    ap.add_argument("--cut-s", type=float, default=15)
    ap.add_argument("--after-s", type=float, default=90)
    ap.add_argument("--seed", type=int, default=0)
    ap.add_argument("--loss-at-steady", type=float,
                    help="tell the relay this loss 60 s before the steady window")
    ap.add_argument("--config-timeout-s", type=int, default=30,
                    help="zenctl's reply wait for a config change: its default 5 s draws silence on RF")
    ap.add_argument("--zk2c", action="store_true", help="the device on zk2's compact wire (above)")
    ap.add_argument("--rfcfg", help="with --zk2c: rfcfg.v1's contract, for zenctl config set")
    ap.add_argument("--gen-s", type=float, default=4 * 3600, help="with --zk2c: gen's --duration")
    ap.add_argument("--run-files", action="store_true",
                    help="with --zk2c: the device and gen take 16-bit runs from run files")
    ap.add_argument("--catalog", help="with --zk2c: the deployment catalog the device writes under")
    ap.add_argument("--owner-heartbeat", action="store_true",
                    help="with --zk2c and --catalog: the device sends owner heartbeats (#1110)")
    ap.add_argument("--watch", action="store_true",
                    help="with --zk2c: the host watches health.v1's status and reads health (above)")
    ap.add_argument("--health-contract", help="with --watch: health.v1's contract")
    ap.add_argument("--v2", action="store_true",
                    help="with --zk2c: desired.v2 and alarms.v2 (above)")
    ap.add_argument("--rules", help="with --v2: the device's alarms.rules contract")
    ap.add_argument("--desired-ttl", type=int, default=0,
                    help="with --v2: tasking.v2's horizon, seconds; above 0 the target watches")
    ap.add_argument("--desired-timeout-ms", type=int, default=15_000,
                    help="with --v2: each of the target's reads waits this (rf0's reply timeout)")
    ap.add_argument("--tasking", help="with --v2: tasking.v2's contract, for the host's probe")
    ap.add_argument("--worker", help="with --v2: worker.v2's contract, for the host's probe")
    ap.add_argument("--alarms-contract", help="with --v2: alarms.v2's standard contract")
    a = ap.parse_args()
    if a.v2 and not (a.zk2c and a.rules and a.tasking and a.worker and a.alarms_contract):
        ap.error("--v2 needs --zk2c, --rules, --tasking, --worker and --alarms-contract")
    if a.owner_heartbeat and not (a.zk2c and a.catalog):
        ap.error("--owner-heartbeat needs --zk2c and --catalog")
    if a.watch and not (a.zk2c and a.health_contract):
        ap.error("--watch needs --zk2c and --health-contract")
    rng = random.Random(a.seed)
    marks = {}
    acts = open(f"{a.logs}/acts.jsonl", "w", buffering=1)

    def mark(name, **kw):
        marks[name] = round(time.time(), 6)
        acts.write(json.dumps({"t": marks[name], "mark": name, **kw}) + "\n")
        print(f"mark {name} {time.strftime('%H:%M:%S')}", flush=True)

    v2 = []
    if a.v2:
        v2 = ["--desired-v2", *(["--desired-ttl", str(a.desired_ttl)] if a.desired_ttl else [])]
    author_runs = ["--run-file", f"{a.logs}/author.run"] if a.v2 and a.run_files else []
    author = Owner("author", [a.owner, "--connect", a.host_connect, "--desired-author", *v2,
                              *author_runs, "--desired-record", f"{a.logs}/author-record.json",
                              AUTHOR], a.logs)
    author.wait("ready", 60)
    author.send(f"desired put {DEVICE} {json.dumps(DOCUMENT)}")
    author.wait("desired put", 30)
    runs = []
    if a.zk2c and a.run_files:
        # 16-bit runs from a run file, as a constrained owner takes them (core §4.3).
        runs = ["--run-file", f"{a.logs}/device.run"]
    # The catalog the device writes under and the host's tools read through (core §8.6).
    catalog = ["--catalog", a.catalog] if a.zk2c and a.catalog else []
    if a.owner_heartbeat:
        runs += [*catalog, "--owner-heartbeat"]
    if a.v2:
        device = Owner("device", [a.owner, "--connect", a.device_connect, "--health-v1", "--alarms-v2",
                                  "--config-v2", "--desired-target", AUTHOR, *v2, "--desired-watch",
                                  "--desired-reread-ms", "300000", "--desired-timeout-ms",
                                  str(a.desired_timeout_ms), *runs, DEVICE, a.rules], a.logs)
    elif a.zk2c:
        device = Owner("device", [a.owner, "--connect", a.device_connect, "--health-v1", "--alarms-v1",
                                  "--config-v2", "--desired-target", AUTHOR, "--desired-watch",
                                  "--desired-reread-ms", "300000", *runs, DEVICE], a.logs)
    else:
        device = Owner("device", [a.owner, "--connect", a.device_connect, "--health-v1", "--alarms-v1",
                                  "--config", "--desired-target", AUTHOR, "--desired-watch",
                                  "--desired-reread-ms", "300000", DEVICE, a.contract], a.logs)
    device.wait("ready", 120)
    mark("device_ready")
    watches = []

    def stop_watches():
        """Each watch and the stamp.py it feeds, ended and waited for. Registered below, so
        it also runs when the drive ends early: an owner that never answers, a probe's
        timeout, the harness's SIGTERM. A second call finds nothing left."""
        while watches:
            w, stamp = watches.pop()
            w.terminate()
            for proc in (w, stamp):      # stamp.py ends at its input's end
                try:
                    proc.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()

    if a.watch:
        atexit.register(stop_watches)
        # `wire.sh down` signals the drive: leave by SystemExit, so atexit runs.
        signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
        here = __file__.rsplit("/", 1)[0]
        for name, extra in (("watch-catalog", catalog), ("watch-none", [])):
            w = subprocess.Popen(
                [a.zenctl, "watch", DEVICE, "health.v1", "state/status", "--across-face",
                 "--contracts", a.health_contract, *extra, "--namespace", "",
                 "--timeout", str(a.config_timeout_s), "-c", a.host_connect,
                 "--format", "ndjson"],
                stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                stderr=open(f"{a.logs}/{name}.err", "w"))
            stamp = subprocess.Popen([sys.executable, "-I", "-u", f"{here}/stamp.py",
                                      f"{a.logs}/{name}.jsonl", "--all"], stdin=w.stdout,
                                     stdout=subprocess.DEVNULL)
            w.stdout.close()
            watches.append((w, stamp))
    gen = None
    if a.zk2c:
        gen = subprocess.Popen([a.zenctl, "gen", "--namespace", "", DEVICE, "gendev.v1",
                                "--contracts", a.contract, "--rate", "0.1",
                                "--duration", str(int(a.gen_s)), "--i-know",
                                *(["--run-file", f"{a.logs}/gen.run"] if a.run_files else []),
                                "-c", a.device_connect, "--format", "ndjson"],
                               stdin=subprocess.DEVNULL, stdout=open(f"{a.logs}/gen.out", "w"),
                               stderr=open(f"{a.logs}/gen.err", "w"))
        mark("gen_start")
    for alarm in ALARMS_V2 if a.v2 else ALARMS:
        device.send("alarm raise " + json.dumps(alarm))

    values = {k: v[0] for k, v in GAUGES.items()}
    counts = {k: 1_000_000 + 1000 * i for i, k in enumerate(COUNTERS)}
    t0 = (int(time.time()) // 10 + 1) * 10
    stop = threading.Event()

    def telemetry():
        k = 0
        while not stop.is_set():
            due = t0 + 10 * k
            time.sleep(max(0.0, due - time.time()))
            if stop.is_set():
                return
            for name, (_, step, dec) in GAUGES.items():
                values[name] += rng.choice((-1, 0, 1)) * step
                text = f"{values[name]:.{dec}f}" if dec else f"{int(values[name])}"
                device.send(f"telemetry put {name} {text}")
            for name in COUNTERS:
                counts[name] += rng.randint(0, 40)
                device.send(f"telemetry put {name} {counts[name]}")
            k += 1

    if not a.zk2c:
        threading.Thread(target=telemetry, daemon=True).start()

    def next_tick(after, plus):
        k = max(0, int((after - t0) // 10) + 1)
        return t0 + 10 * k + plus

    def at(t):
        time.sleep(max(0.0, t - time.time()))

    steady_start = next_tick(time.time() + a.settle_s, 5)
    ctl = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    host, port = a.control.rsplit(":", 1)
    if a.loss_at_steady is not None:
        # The setup was made lossless (LOSS_START=0): every declaration
        # crossed. The medium's loss from the settle on.
        at(steady_start - 60)
        ctl.sendto(f"loss {a.loss_at_steady}".encode(), (host, int(port)))
        mark("loss_on", loss=a.loss_at_steady)
    at(steady_start)
    mark("steady_start")
    at(steady_start + a.steady_s)
    mark("steady_end")

    def config_set(value):
        argv = [a.zenctl, "config", "set", DEVICE, "duty", f"fraction_ppm={value}",
                "--timeout", str(a.config_timeout_s), "-c", a.host_connect, "--format", "json"]
        if a.zk2c:
            argv += ["--namespace", "", "--contracts", a.rfcfg]
        out = subprocess.run(argv, capture_output=True, text=True, timeout=120)
        return {"exit": out.returncode, "stdout": out.stdout[-400:], "stderr": out.stderr[-400:]}

    events = [] if a.zk2c else [
        ("event", lambda: device.send("put gendev.v1 events/oper_change")),
        ("event", lambda: device.send("put gendev.v1 events/oper_change")),
    ]
    plan = [
        ("health", lambda: device.send("status DEGRADED battery low")),
        ("health", lambda: device.send("status OK")),
        *events,
        ("alarm_raise", lambda: device.send("alarm raise " + json.dumps(TRANSIENT))),
        ("alarm_resolve", lambda: device.send("alarm resolve " + transient_key())),
        ("config", lambda: config_set(5000)),
        ("config", lambda: config_set(10000)),
    ]
    if a.v2:
        plan = [
            ("health", lambda: device.send("status DEGRADED battery low")),
            ("health", lambda: device.send("status OK")),
            ("alarm_raise", lambda: device.send("alarm raise " + json.dumps(TRANSIENT))),
            ("alarm_refresh", lambda: device.send("alarm raise " + json.dumps(REFRESH_V2))),
            ("alarm_resolve", lambda: device.send("alarm resolve " + raised(3))),
            ("desired_change", lambda: author.send(f"desired put {DEVICE} {json.dumps(CHANGED)}")),
            ("probe_desired", lambda: host_probe("probe_desired", desired_probe)),
            ("probe_alarms", lambda: host_probe("probe_alarms", alarms_probe)),
            *[("alarm_resolve", lambda i=i: device.send("alarm resolve " + raised(i)))
              for i in range(3)],
            ("probe_alarms", lambda: host_probe("probe_alarms", alarms_probe)),
            ("config", lambda: config_set(5000)),
            ("config", lambda: config_set(10000)),
        ]

    def transient_key():
        for line in device.lines:
            if line.startswith("alarm raised") and "door_open" in line:
                return line.split()[2]
        return "unknown"

    def raised(i):
        """The alert key of the i-th alarm raised, in the order raised: each command is
        answered by one line, in order, and a table's rule's answer names no rule."""
        keys = [line.split()[2] for line in device.lines if line.startswith("alarm raised")]
        return keys[i] if i < len(keys) else "unknown"

    # The host's tools as a ground operator reads the device across the link (core §8.5):
    # the deployment's word for presence, the revisions in hand.
    desired_probe = [a.zenctl, "desired", DEVICE, "--across-face", "--role", "task",
                     "--author", AUTHOR, "--contracts", a.worker, "--contracts", a.tasking or ""]
    # One host's clocks: the deployment's word that they agree, so a firing entry is aged by
    # its confirmation (freshness.v2 §2.6), as the zk2c probes take it.
    alarms_probe = [a.zenctl, "alarms", f"zk2/{DEVICE}/alarms.v2/state/alarms/*",
                    "--across-face", "granted", "--clocks-synced", "--contracts",
                    a.alarms_contract or "", "--contracts", a.rules or ""]
    probes = {"n": 0}

    def host_probe(name, argv):
        probes["n"] += 1
        out = subprocess.run(argv + ["--namespace", "", "-c", a.host_connect, "--timeout",
                                     str(a.config_timeout_s), "--format", "json"],
                             capture_output=True, text=True, timeout=120)
        stem = f"{a.logs}/{name}-{probes['n']}"
        open(f"{stem}.json", "w").write(out.stdout)
        open(f"{stem}.err", "w").write(out.stderr)
        return {"exit": out.returncode, "stderr": out.stderr[-400:]}

    def run_acts(acts_plan, first):
        t = next_tick(time.time(), 4)
        for i, (kind, act) in enumerate(acts_plan, first):
            at(t)
            started = round(time.time(), 6)
            result = act()
            acts.write(json.dumps({"t": started, "act": kind, "i": i, "done": round(time.time(), 6),
                                   "result": result}) + "\n")
            t = next_tick(max(t + 20, time.time()), 4)
        at(t)

    # The device's own acts, then the reconnect, then the host's config
    # changes last: a change from the host can close the transport at W2's
    # load (README), and a reconnect measured after it would not be one.
    run_acts([p for p in plan if p[0] != "config"], 0)
    mark("acts_end")

    def probe(name, argv):
        mark(name)
        out = subprocess.run(argv + [*catalog, "--namespace", "", "-c", a.host_connect,
                                     "--format", "json"],
                             capture_output=True, text=True, timeout=120)
        open(f"{a.logs}/{name}.json", "w").write(out.stdout)
        open(f"{a.logs}/{name}.err", "w").write(out.stderr)
        acts.write(json.dumps({"t": round(time.time(), 6), "probe": name,
                               "exit": out.returncode}) + "\n")

    # health.v1's reader as it reads an owner across a constrained link: the
    # deployment's word that it implements health.v1, no presence read.
    across = [a.zenctl, "health", DEVICE, "--across-face", "crosses", "--clocks-synced",
              "--timeout", str(a.config_timeout_s)]
    t = next_tick(time.time(), 4)
    if a.watch:
        t = next_tick(t + 60, 4)
        at(t - 60)
        probe("probe-health-crossing", across)
    at(t)
    ctl.sendto(b"cut", (host, int(port)))
    mark("cut")
    if a.zk2c:
        # #989's "stale is never fresh": inside the cut and the lease, the
        # transport still up and the device's tokens held, but health.v1's
        # heartbeat silent past its 60-s horizon. The host's tools read it.
        at(t + min(100, a.cut_s - 30))
        for name, argv in (
                ("probe-health", [a.zenctl, "health", DEVICE, "--clocks-synced"]),
                ("probe-doctor", [a.zenctl, "doctor", "--clocks-synced", "--check", "health-stale"]),
                *([("probe-health-across", across)] if a.watch else [])):
            probe(name, argv)
    at(t + a.cut_s)
    ctl.sendto(b"restore", (host, int(port)))
    mark("restore")
    at(time.time() + a.after_s)
    mark("reconnected")

    run_acts([p for p in plan if p[0] == "config"], len(plan) - 2)
    at(time.time() + a.after_s)
    mark("end")
    stop.set()
    json.dump(marks, open(f"{a.logs}/marks.json", "w"), indent=1)
    stop_watches()
    if gen is not None:
        gen.terminate()
        try:
            gen.wait(timeout=20)
        except subprocess.TimeoutExpired:
            gen.kill()
    device.close()
    author.close()


if __name__ == "__main__":
    sys.exit(main())
