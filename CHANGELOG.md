# Changelog

Releases of the workspace as a whole. The convention's own amendment ledger
is [`rfcs/CHANGELOG.md`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/v1/rfcs/CHANGELOG.md) on the `v1` branch; `zenctl`'s command-tree cut has
its own migration table in [`zenctl/CHANGELOG.md`](zenctl/CHANGELOG.md).

Versions per crate. They moved independently until 0.23.0; from 0.23.0 every
crate takes the release's version:

| Crate | 0.6.0 | 0.7.0 | 0.7.1 | 0.7.2 | 0.8.0 | 0.9.0 | 0.10.0 | 0.11.0 | 0.11.1 | 0.12.0 | 0.13.0 | 0.14.0 | 0.23.0 | 0.24.0 | 0.25.0 | 0.26.0 | 0.27.0 | 0.28.0 | 0.29.0 | 0.30.0 | 0.31.0 | 0.32.0 | 0.33.0 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `zenkey` | 0.6.0 | 0.7.0 | 0.7.0 — unchanged | 0.7.0 — unchanged | **0.8.0** | **0.8.1** | **0.9.0** | **0.10.0** | **0.10.1** | **0.11.0** | 0.11.0 — unchanged | **0.11.1** | **0.23.0** | 0.24.0 — no change of its own | 0.25.0 — no change of its own | **0.26.0** | **0.27.0** | **0.28.0** | 0.29.0 — no change of its own | 0.30.0 — no change of its own | **0.31.0** | **0.32.0** | **0.33.0** |
| `zenkey-model` | — | — | — | — | — | — | — | — | — | — | — | — | **0.23.0** (new on crates.io from 0.20.0) | **0.24.0** | **0.25.0** | **0.26.0** | **0.27.0** | **0.28.0** | **0.29.0** | **0.30.0** | **0.31.0** | **0.32.0** | **0.33.0** |
| `zenkey-build` | 0.6.0 | 0.7.0 | 0.7.0 — unchanged | 0.7.0 — unchanged | **0.8.0** | **0.8.1** | **0.9.0** | **0.10.0** | **0.10.1** | **0.11.0** | 0.11.0 — unchanged | **0.11.1** | **0.23.0** | **0.24.0** | 0.25.0 — no change of its own | **0.26.0** | **0.27.0** | **0.28.0** | 0.29.0 — no change of its own | 0.30.0 — no change of its own | 0.31.0 — no change of its own | **0.32.0** | **0.33.0** |
| `zenkey-fleet` | 0.9.0 | 0.10.0 | **0.11.0** | **0.11.1** | **0.12.0** | **0.13.0** | **0.14.0** | **0.15.0** | **0.15.1** | **0.16.0** | **0.17.0** | **0.18.0** | **0.23.0** | **0.24.0** | **0.25.0** | **0.26.0** | **0.27.0** | **0.28.0** | **0.29.0** | **0.30.0** | **0.31.0** | **0.32.0** | **0.33.0** |
| `zenctl` | 0.4.0 | 0.5.0 | **0.5.1** | 0.5.1 — unchanged | **0.6.0** | **0.7.0** | **0.8.0** | **0.9.0** | **0.9.1** | **0.10.0** | **0.11.0** | **0.12.0** | **0.23.0** | **0.24.0** | **0.25.0** | **0.26.0** | **0.27.0** | **0.28.0** | **0.29.0** | **0.30.0** | **0.31.0** | **0.32.0** | **0.33.0** |
| `zengui` | 0.2.0 | 0.3.0 | **0.3.1** | 0.3.1 — unchanged | **0.4.0** | **0.5.0** | 0.5.0 — unchanged | **0.5.1** | 0.5.1 — unchanged | **0.5.2** | **0.6.0** | **0.7.0** | **0.23.0** | **0.24.0** | 0.25.0 — no change of its own | **0.26.0** | **0.27.0** | **0.28.0** | 0.29.0 — no change of its own | 0.30.0 — no change of its own | 0.31.0 — no change of its own | **0.32.0** | **0.33.0** |
| `zenwatch` | — | — | — | — | **0.1.0** (new) | 0.1.0 — unchanged | **0.2.0** | 0.2.0 — unchanged | 0.2.0 — unchanged | **0.3.0** | **0.4.0** | **0.5.0** | **0.23.0** | **0.24.0** | 0.25.0 — no change of its own | 0.26.0 — no change of its own | 0.27.0 — no change of its own | 0.28.0 — no change of its own | 0.29.0 — no change of its own | 0.30.0 — no change of its own | 0.31.0 — no change of its own | 0.32.0 — no change of its own | **0.33.0** |

---

## 0.33.0 — second majors by default, a service's tables on its contract, and a suspend that counts (2026-12-27)

**Release commit** on 2026-12-27, with the `0.33.0` tag:
- **To crates.io:** `zenkey-model`, `zenkey`, `zenkey-build` and `zenkey-fleet` 0.33.0.
- **As release binaries:** `zenctl`, `zengui` and `zenwatch` 0.33.0.

**What breaks for an adopter**

- **A service's tables are written on the contract** (core 0.137, [#1248](https://git.marcpardo.eu/marcpardo/zenkey/issues/1248)). `alarms.rules`,
  `health.reasons`, `health.details`, `health.codes` and `redundancy.election` move from
  `[defaults]` to a table of their own, `[annotations]`. One of them left on `[defaults]` or
  on a resource is E054, and the build fails.
  - The contract's fingerprint changes, and so does every catalog and descriptor that names
    it. A contract that writes none of the five keeps its fingerprint.
  - A contract that holds a table states the format `zk2-contract/draft-2`. zenkey 0.32
    refuses it by that tag, and 0.33 reads no table from a 0.32 bundle: it reports the key
    as `misplaced`. Move the owners and the readers of such a contract together.
  - A contract may now declare a table and no resource. The placeholder resource goes.
  - `zenkey_model::contract::Contract` and `authoring::ContractFile` gain the field
    `annotations`. The `declaration` functions of `alarms::v2`, `health::v2`, `redundancy`
    and `redundancy::v2` take the contract's value, and `Invalid::Disagrees` is
    `Invalid::Misplaced`. `declaration_of`, `table_of` and `Tables::of` keep their
    signatures. `BundleError::Format` holds the tag and why it is refused, where it held
    the tag alone.
  - The history gate reads the move as a review: `annotations_changed` on each resource and
    `contract_annotations_changed`.
- **An owner serves the second majors unless its code asks for the first** ([#1335](https://git.marcpardo.eu/marcpardo/zenkey/issues/1335)).
  - `ServiceBuilder::alarms()` and `alarms_with()` take and return `alarms.v2`'s types, and
    `Service::alarms()` returns its handle. Code that called them does not build until it
    chooses. `alarms_v1()`, `alarms_v1_with()` and `Service::alarms_v1()` are the first
    major.
  - `ServiceBuilder::health()` and `health_with()` implement `health.v2`. **They build
    unchanged, and put other bytes:** keys under `health.v2`, and packed records of 6, 6 and
    8 bytes for a status, a check and a fault. A reason or a detail that no table names is
    written `out_of_range`, its text in the owner's log. Before the owner declares a level,
    the status is `unknown` with the reason `starting`. `health_v1()` and `health_v1_with()`
    are the first major.
  - `health_with()` given a revision of `health.v1` still builds, and is refused when it is
    called, with a contract error. `health_v1_with()` takes it.
  - `health_v2()`, `alarms_v2()`, their `_with` forms and `Service::alarms_v2()` stay, as
    other names for the same.
  - Give the deployment's catalog before either (`ServiceBuilder::catalog`). An owner with no
    catalog writes its records' times as counts from 1970. A reader that holds no catalog
    for that owner reads them so.
  - A reader older than 0.23 does not see such an owner. It answers `not_listed`, and its
    "is anything firing?" can read no while the owner fires. Move the readers first.
  - A service's own words are written in its contract's `[annotations]` (#1248, above).
- **A `link.v2` contract that exposes a resource it does not pack fails its build** ([#979](https://git.marcpardo.eu/marcpardo/zenkey/issues/979)).
  Such a resource is a JSON Schema, protobuf or raw one, or an `@stream`, exposed `link`. The
  finding is `packed_required`, and `zk2 contract lint` exits 1 on it too. Before, only the face
  plan refused the contract.
  - Pack the type, or keep the resource on the host bus. An `@stream` cannot be packed: declare a
    stream that is not explicit, and pack that.
  - A contract that lists `link.v1` is not bound.
- **After its host was suspended, a subscription does not read an old value as fresh**
  (freshness.v1 0.10, freshness.v2 0.20, [#1305](https://git.marcpardo.eu/marcpardo/zenkey/issues/1305)). On Linux and Android an age counts the time
  suspended.
  - After a resume, a value past its ttl reads unobservable (`incomplete`) until it is heard or
    read again. It read fresh for up to one ttl more. Take `Unobservable` as "not known".
  - A member whose owner went away during the sleep stays unobservable, not stale.
  - Across a constrained face, `Consumer::liveness` reads `Unobservable` for a provider last heard
    longer ago than the window, the sleep counted. It read `Fresh`.
  - `timing.v1`'s deadlines and the tools' own views still count the time awake alone.
- **`zenkey_model::link`'s types gain the option `keep_last`** ([#1332](https://git.marcpardo.eu/marcpardo/zenkey/issues/1332)). `Local::limit` maps a
  key to a `Limit`, `Rule` and `BlockRule` have a new field, `Binding` and `Code` a new
  variant, and `zenkey_fleet::report::DownsamplingRuleDoc` a new field. A struct literal adds the
  field, and an exhaustive `match` the variant.
- **A face policy that names `zm-1.10.2-r10` or a later release of the fork** plans under the
  name `zm-1.10.2-r10` ([#1332](https://git.marcpardo.eu/marcpardo/zenkey/issues/1332)), where it planned under `zm-1.10.2-r3`. What is generated for it
  is the same: there is nothing to do.

**A face's own keys**

- **A limit may keep the last value of its interval** (link.v2 0.49, [#1332](https://git.marcpardo.eu/marcpardo/zenkey/issues/1332)). Zenoh passes the
  first put of an interval and drops the rest, so the last value of a burst never crossed. A
  `limit` entry with `keep_last = true` has the rule keep it, and send it when the interval
  ends. It needs a router of the fork from `zm-1.10.2-r10`: under any other `binding` the
  policy is refused, `keep_last_unsupported`.

**The runtime**

- **An archive keeps a record it makes while it aligns** ([#1028](https://git.marcpardo.eu/marcpardo/zenkey/issues/1028)). It read the owner's
  descriptor, and then dropped a key whose put it had recorded during that read.
- **`alarms::v2::Reader` and `health::v2::Reader` keep the revisions a compact descriptor names**
  ([#1322](https://git.marcpardo.eu/marcpardo/zenkey/issues/1322)). They retrieved each one again at every read, once an instance. A read that lacks one
  now retrieves it once every instance has answered.
- **A subscription is cheaper to declare** ([#1317](https://git.marcpardo.eu/marcpardo/zenkey/issues/1317)). It computes its contract's fingerprint for a
  collection alone, and once.
- **No requirement of the four libraries on another crate moved** since 0.32.0.

**The tools**

- **`zenwatch` publishes `health.v2`**, and `zenwatch.v1` is at minor 3
  ([#1335](https://git.marcpardo.eu/marcpardo/zenkey/issues/1335)). A check's detail is a word, and its sentence is in zenwatch's log.
- **`zenctl health <address> --across-face`** reads `health.v2` where no `--iface` says
  otherwise ([#1335](https://git.marcpardo.eu/marcpardo/zenkey/issues/1335)).
- **Built on the owner's zenoh fork at `zm-1.10.2-r10`** ([#1332](https://git.marcpardo.eu/marcpardo/zenkey/issues/1332)), from
  `zm-1.10.2-r8`. It mends three faults: a failed link that waits for a peer that is gone, an
  admin query that hangs the router asked, and a failed TLS handshake that holds up the next
  one. The libraries on crates.io still build on the zenoh their user's workspace names.
- **`zenctl check conform` listens to each resource for the whole of `--for`** ([#1317](https://git.marcpardo.eu/marcpardo/zenkey/issues/1317)). The
  window opened before the subscriptions were declared, so on a loaded host the last one heard
  little or nothing of a short window. A run lasts longer by the time the declarations take.
- **A TLS 1.3 handshake offers P-384 first**, where it offered X25519 (rustls 0.23.49, [#31](https://git.marcpardo.eu/marcpardo/zenkey/issues/31)).
  An older rustls client, which supports P-384 and sends an X25519 share, pays one more round trip
  at a listener built on it.
- **`zengui` no longer asks the desktop for its colour scheme over D-Bus.** It never used the
  answer: its theme is its own preference. zbus 5 goes with it, which RUSTSEC-2026-0724
  affects.

**The texts:** core 0.137, freshness.v1 0.10, freshness.v2 0.20, health.v2 0.7, alarms.v1 0.16,
alarms.v2 0.5, redundancy.v1 0.12, redundancy.v2 0.2, arbitration.v1 0.8, link.v2 0.49, and
draft 7 of the authoring format. Core 0.136 changed no rule ([#965](https://git.marcpardo.eu/marcpardo/zenkey/issues/965)).

## 0.32.0 — TLS links that hold, readers for alarms and health, and faces with several far principals (2026-12-23)

**Release commit** on 2026-12-23, with the `0.32.0` tag:
- **To crates.io:** `zenkey-model`, `zenkey`, `zenkey-build` and `zenkey-fleet` 0.32.0.
- **As release binaries:** `zenctl`, `zengui` and `zenwatch` 0.32.0.

Most of it is what zenoh-modem carried glue for, and what its faces met.
- **The tools are built on the owner's zenoh fork**, at `zm-1.10.2-r8` ([#1299](https://git.marcpardo.eu/marcpardo/zenkey/issues/1299)). On stock
  1.10.2 a TLS link can drop with nothing wrong with it, and the process can crash.
  **The libraries on crates.io cannot carry the fork.** Their user builds on the zenoh its own
  workspace names. With a `tls/` link, patch it as this workspace does, or run its reader and
  writer on one thread: [`zenkey/README.md`](zenkey/README.md) says how.
- **A program that reads** needs `zenkey` alone ([#1270](https://git.marcpardo.eu/marcpardo/zenkey/issues/1270)): `alarms::v2::Reader`,
  `health::v2::Reader` and `config_v2::Client`.
- **What a subscription hands over:**
  - A state's values come in order, an older one dropped, and a read asks every provider at once
    (core 0.130, [#1266](https://git.marcpardo.eu/marcpardo/zenkey/issues/1266)).
  - It holds its live members and recent deletions, where it kept an entry for every key it ever
    heard (freshness.v1 0.9, [#1267](https://git.marcpardo.eu/marcpardo/zenkey/issues/1267)).
- **An owner:**
  - A refused occurrence says when the next is allowed, and an event may be paced by its
    contract's rate ([#1274](https://git.marcpardo.eu/marcpardo/zenkey/issues/1274)).
  - One reading out of its range no longer costs its record ([#1281](https://git.marcpardo.eu/marcpardo/zenkey/issues/1281)).
  - A suspend of the host no longer stretches a configuration change's window (config.v1 0.16,
    config.v2 0.10, [#1287](https://git.marcpardo.eu/marcpardo/zenkey/issues/1287)).
- **Faces** (link.v2 0.42 to 0.48):
  - several far principals, each with its region and its owners ([#1282](https://git.marcpardo.eu/marcpardo/zenkey/issues/1282));
  - the deployment's own keys, denied or slowed ([#1275](https://git.marcpardo.eu/marcpardo/zenkey/issues/1275));
  - calls refused before they leave over the face ([#1273](https://git.marcpardo.eu/marcpardo/zenkey/issues/1273)), and `adv` denied by its widest
    spelling ([#1268](https://git.marcpardo.eu/marcpardo/zenkey/issues/1268));
  - a check that reads the router's region, and a gateway no face plans ([#1269](https://git.marcpardo.eu/marcpardo/zenkey/issues/1269)).
- **`zenctl acl gen --into`** writes a plan into a router's own file, and a plan says what an idle
  face costs a day ([#1276](https://git.marcpardo.eu/marcpardo/zenkey/issues/1276)).
- **A revoked certificate** is denied everything, in every router's block (core 0.133,
  [#1283](https://git.marcpardo.eu/marcpardo/zenkey/issues/1283)).
- **A tool behind a face** keeps its own link's transport, and says how long it waits
  ([#1265](https://git.marcpardo.eu/marcpardo/zenkey/issues/1265)).
- **What confirms a value:**
  - A put that crossed a face late, or with no time, confirms nothing to `zenctl alarms` and
    zengui ([#1217](https://git.marcpardo.eu/marcpardo/zenkey/issues/1217)).
  - `zenctl health` judges a status at the horizon of the revision its service names, where it
    read each at 60 s (health.v1 0.12, health.v2 0.5, [#1316](https://git.marcpardo.eu/marcpardo/zenkey/issues/1316)).
- **A contract names a profile's standard schema by its revision**, and copies no file (core
  0.134, authoring draft 6, [#1271](https://git.marcpardo.eu/marcpardo/zenkey/issues/1271)).

**Breaking from 0.31, at the source. No contract's wire moved.** A 0.31 service and a 0.32 one
understand each other. The names are in each crate's README.
- **Regenerate each block of a `link.v2` face.** Its `adv` deny is spelled `**/@adv/**`, so
  `zenctl acl gen --check` finds a difference in one 0.31 wrote. Other applications' `@adv` keys
  no longer cross such a face either.
- **A state's subscriber hears fewer deliveries**: one older than the last of its run is dropped.
  `Consumer::with_every_arrival` is the old behaviour.
- **`Subscription::members()` forgets a deletion** 60 s after it, or after the resource's ttl
  where that is longer, and lists no event's occurrences.
- **`zenctl health` may read `stale` or `unobservable`** for a service it called healthy: one whose
  own contract states a horizon under 60 s, or names a revision the tool can neither hold nor
  retrieve.
- **A session behind a face** no longer runs the face's `[transport]` on its own link.

## 0.31.0 — clocks that step or are not trusted, reads across a slow face, and calls that always end (2026-12-22)

**Release commit** on 2026-12-22, with the `0.31.0` tag:
- **To crates.io:** `zenkey-model`, `zenkey`, `zenkey-build` and `zenkey-fleet` 0.31.0.
- **As release binaries:** `zenctl`, `zengui` and `zenwatch` 0.31.0.

Mostly what a review of the workspace found on 2026-12-19. The last two items were met by
zenoh-modem's face policies.
- **An owner's clock that steps, or that it does not trust.**
  - A `config` change's window is elapsed time (config.v1 0.15, config.v2 0.9, [#1278](https://git.marcpardo.eu/marcpardo/zenkey/issues/1278)). A
    step forward undid a change before it applied; a step back left one that cut the only link
    standing for as long as the step was.
  - A collection's times are the clock's reading, not minted (core 0.128, [#1279](https://git.marcpardo.eu/marcpardo/zenkey/issues/1279)). After a
    step back they stayed ahead of true time for as long as the step was.
  - An owner that does not trust its clock writes the unknown time in its heartbeats and frames
    (freshness.v2 0.17, core 0.129, [#1272](https://git.marcpardo.eu/marcpardo/zenkey/issues/1272)). Across a face whose clocks agree, a reader
    judged them by the time they carried.
- **Reads across a slow face.**
  - A subscription's re-read is complete by what it got, not by the session's interests timeout
    ([#1263](https://git.marcpardo.eu/marcpardo/zenkey/issues/1263)): on such a face none ever replaced the view. One that replaced nothing is
    counted, logged and backed off.
  - Every presence read waits the face's reply timeout at least ([#1264](https://git.marcpardo.eu/marcpardo/zenkey/issues/1264)).
    `wait_for_provider` waited one second a round, and sent a query about once a second until its
    deadline.
- **A call always ends.**
  - A deadline or an `apply_at` with no code under the catalog's epoch is refused `unavailable`
    (config.v2 0.9 §2.8, [#1277](https://git.marcpardo.eu/marcpardo/zenkey/issues/1277)): a node that booted before the epoch panicked, and every
    later `set` was `busy`.
  - A handler that panics is answered `internal`, and a wait on a GET's replies ends one second
    past the GET's timeout, on the caller's runtime ([#1280](https://git.marcpardo.eu/marcpardo/zenkey/issues/1280)).
- **No refusal repeats a value sent for a sensitive parameter** ([#1285](https://git.marcpardo.eu/marcpardo/zenkey/issues/1285)), on the wire or in
  the owner's log.
- **The flap lint reads no loss where the medium repairs** (link.v2 0.41, [#1259](https://git.marcpardo.eu/marcpardo/zenkey/issues/1259)), and
  `zenctl acl gen` reports a refused policy as refused beside `--catalog` ([#1258](https://git.marcpardo.eu/marcpardo/zenkey/issues/1258)).

**Breaking from 0.30, at the source: two of `zenkey-model`'s public structs. No contract's wire
moved.** A 0.30 service and a 0.31 one understand each other. One write changes: an owner told
that its clock is unknown now writes the unknown time, which a 0.30 reader already reads as never
late.
- **`config::v2::Reply::note` and `link::Parsed::profile`** are new public fields of structs that
  are not `#[non_exhaustive]`: a struct literal of either adds the field.
- **`config::Owner::deadline()` and `apply_at()`** return the instants the owner states. They
  differ from the ones it acts on only after `set_wall_offset`.
- **A caller that read silence reads an answer**: `internal` for a handler that panicked,
  `unavailable` for a time the epoch has no code for.
- **A presence read across a face takes longer to say "nobody"**: the face's reply timeout, where
  it was the caller's timeout or one second.
- No block needs regenerating: what `zenctl acl gen` writes is what 0.30 wrote.

## 0.30.0 — `zk` denied by its widest spelling, far owners on a `south-region` face, and the flaky tests' cause (2026-12-15)

**Release commit** on 2026-12-15, with the `0.30.0` tag:
- **To crates.io:** `zenkey-model`, `zenkey`, `zenkey-build` and `zenkey-fleet` 0.30.0.
- **As release binaries:** `zenctl`, `zengui` and `zenwatch` 0.30.0.

What a project shipping router configurations met (zenoh-modem's generated blocks), and the
cause of the suite's flaky tests.
- **`zk` is denied by its widest spelling** (link.v2 0.39 §2.6, [#1193](https://git.marcpardo.eu/marcpardo/zenkey/issues/1193)). A deny holds a query
  only when it includes the query's key expression. `zk2/**/@zk/**` does not include
  `**/@zk/**`, so such a query crossed a face, was served, and only its replies were denied:
  on a paid link, a query billed for nothing. On every face but a device face a generator now
  writes `zk` as `**/@zk/**`, which includes the old spelling. A device face keeps its carve.
  A trunk holds the face's denies reversed, so it is respelled too. §2.18 answers #1193's
  other two items: calls are denied by address, and a far end gets no `access_control` of its
  own from a plan.
- **A `south-region` face lists far owners** (link.v2 0.40, [#1230](https://git.marcpardo.eu/marcpardo/zenkey/issues/1230)). A ground router's face
  toward a vehicle listed the vehicle's owner as a device, which states no region, so the
  ground's `gateway.south` was written by hand. `owners` on a `south-region` face names the
  owners behind the far router. Every rule that reads a device reads them, but none of a
  first hop's: their face keeps the whole `zk`. The enrollment lists each among the far
  principal's services. `zenctl acl gen` shows them in the attach line.
- **Eleven places where two spec files disagreed or one was silent** (core 0.127,
  [#1240](https://git.marcpardo.eu/marcpardo/zenkey/issues/1240)). No rule moved.
- **The flaky tests' cause** ([#1244](https://git.marcpardo.eu/marcpardo/zenkey/issues/1244), refs [#1028](https://git.marcpardo.eu/marcpardo/zenkey/issues/1028)). `s7` read its descriptors through a
  subscription declared but not yet routed; the congestion-control hypothesis was refuted by
  A/B. Five siblings read once after a change, and now wait for what they read. 60 loaded
  runs of the three binaries, none failed.

**Breaking from 0.29: what `zenctl acl gen` writes, and two of `zenkey-model`'s public types.
No byte of any contract's wire moved.** A 0.29 service and a 0.30 one understand each other.
- **`zenkey-model` gained public fields, source-breaking:** `Face::owners`, and `owners` on the
  `AttachPlan::SouthRegion` variant. Neither type is `#[non_exhaustive]`, so a struct literal of
  `Face` and an exhaustive pattern or a constructor of `AttachPlan::SouthRegion` no longer
  compile: add `owners` (empty for a face that lists none), or `..` in a pattern.
  `Policy::far_owners` is new beside them.
- **Regenerate every block with a non-device face.** Its `zk` rule's key expression changes,
  on the face and on a trunk. `zenctl acl gen --check --against <running config>` reports it
  as `rule_differs` until the new block is loaded. A device face's block does not change.
- **A policy that writes `owners`** needs link.v2 0.40; 0.29 refuses it as an unknown field.

## 0.29.0 — under `allow`, a queryable is not declared toward a principal that may not query it (2026-12-12)

**Release commit** on 2026-12-12, with the `0.29.0` tag:
- **To crates.io:** `zenkey-model`, `zenkey`, `zenkey-build` and `zenkey-fleet` 0.29.0.
- **As release binaries:** `zenctl`, `zengui` and `zenwatch` 0.29.0.

A small release: one change to the access control a router is given, one new lint, and a
dependency of `zenwatch` past three advisories.
- **Under `allow`, a queryable is not declared toward a principal that may not query it**
  (core 0.126 §11.2, [#1249](https://git.marcpardo.eu/marcpardo/zenkey/issues/1249)). Each grant compiles to denies of its complement.
  The egress deny, `deny-receive:<principal>`, held `put`, `delete`, `reply` and
  `liveliness_token`, and now holds `declare_queryable` too. A far router no longer records
  queryables it can route nothing to.
  - An owner serves an interface's states from one queryable over `state/**`, which is in no
    deny of one state's key. So where a principal may read no state of an interface, the
    generator also denies that interface's `state/**`, or `@state/**`.
  - zk2py's generator already denied the message. The Rust one now agrees with it.
  - On a link between two routers the key's name still crosses (§11.3). Denying it on a link
    router's trunk as well was measured and not built ([#1251](https://git.marcpardo.eu/marcpardo/zenkey/issues/1251)): the names then
    cross the other way when the second bearer returns.
- **E053: an annotation on a defaults table of a contract with no resource** (core 0.125
  §9.2, [#1246](https://git.marcpardo.eu/marcpardo/zenkey/issues/1246)). A default is resolved onto resources, so `alarms.rules` or a
  `health.v2` table written on `[defaults]` of a contract that declares no resource was held
  nowhere, and the contract linted clean. It is now an error, and the message says what to
  add. No fingerprint moves. Holding a table once, at the contract's level, stays open
  ([#1248](https://git.marcpardo.eu/marcpardo/zenkey/issues/1248)).
- **`zenwatch` is built with `lettre` 0.11.26**, past RUSTSEC-2026-0665, 0666 and 0667.
- **The publish job's gate is the CI's test job**, retry included
  ([#1244](https://git.marcpardo.eu/marcpardo/zenkey/issues/1244)). Why `s7_the_run_changes_before_the_seq_wraps` failed 2 runs in 40
  on a loaded machine is not found, and the issue stays open.

**Breaking from 0.28: what `zenctl acl gen` writes under `allow`, and one lint. No byte of
any contract's wire moved, and no library API changed.** A 0.28 service and a 0.29 one
understand each other.
- **Regenerate every `allow` block.** `deny-read:<p>` and `deny-receive:<p>` change for
  every principal with a complement. `zenctl acl gen --check --against <running config>`
  reports them as `rule_differs` until the new block is loaded. A `deny` block does not
  change.
- **A contract with no resource and an annotation on `[defaults]`** is refused, E053, where
  0.28 loaded it. Add a resource, or remove the annotation: it never had an effect.

---

## 0.28.0 — a text in a packed record, and three more kinds of parameter in config.v2 (2026-12-09)

**Release commit** on 2026-12-09, with the `0.28.0` tag:
- **To crates.io:** `zenkey-model`, `zenkey`, `zenkey-build` and `zenkey-fleet` 0.28.0.
- **As release binaries:** `zenctl`, `zengui` and `zenwatch` 0.28.0.

This release is about what a device's configuration can say when it is packed. `config.v2` had
`int` and `bool` alone, so a backend with a name, a level in decibels or a mode stayed on
`config.v1` and its JSON.
- **`text`, a seventh packed field type** (core 0.124 §7.6, [#1236](https://git.marcpardo.eu/marcpardo/zenkey/issues/1236)):
  `{"type": "text", "max_bytes": N}`, N from 1 to 255. A length, then N bytes: the text's UTF-8,
  then zeros. A record keeps one length, so the tag, the length check and byte equality hold.
  - A text is as wide as its bound in every record that carries it. A contract bounds it tightly.
  - A writer refuses a longer text and never shortens one. A reader refuses a length past the
    bound, a bit set after the text, and ill-formed UTF-8.
  - Never in a frame's type. A changed `max_bytes` is a breaking revision.
- **`config.v2` takes an enum and a fixed-point parameter** (0.7, [#1235](https://git.marcpardo.eu/marcpardo/zenkey/issues/1235)). A value is
  spelt as core §7.6 reads its field: the enum's name, the decimal in its shortest form. An owner
  rounds a fixed-point value to its code.
- **`config.v2` takes a text parameter** (0.8, #1236). A sensitive text has no bits in the
  record, and a set carries it at its fixed width, so a request's size says nothing of its length.
- **A reading list for a consumer and a caller in another language**
  ([#1237](https://git.marcpardo.eu/marcpardo/zenkey/issues/1237)): `spec/implementing-a-consumer-and-caller.md`. The sections those two
  classes bind, the fixture families they need, which expectations were written independently of
  the Rust runner, and where a third implementation's findings go.
- **A presence test waits for its tokens at the router** ([#1028](https://git.marcpardo.eu/marcpardo/zenkey/issues/1028)).

**Breaking from 0.27: the API of the two libraries. No byte of an existing contract's wire
moved.** A 0.27 service and a 0.28 one understand each other. A 0.27 reader refuses a contract
that declares a `text` field, or a `config.v2` contract with an enum, a fixed-point or a text
parameter.
- **`zenkey_model::config::Kind::Text`** is now `Kind::Text { max_bytes }`. Write `Kind::text()`
  for `config.v1`'s any string. `Kind` also gains `Enum` and `Fixed`.
- **`zenkey_model::config::v2::ParamKind`** gains `Enum`, `Fixed` and `Text`, and is no longer
  `Copy` or `Hash`.
- **`zenkey_model::packed::FieldKind`** gains `Text`. `Field::code`, `value` and `check_code`
  refuse a text: walk a layout with `Field::put`, `take` and `skim`.
- **`config::Misfit`** gains `NoCode` and `TooLong`.

---

## 0.27.0 — a link router's face policy, and a face that refuses calls (2026-12-08)

**Release commit** on 2026-12-08, with the `0.27.0` tag:
- **To crates.io:** `zenkey-model`, `zenkey`, `zenkey-build` and `zenkey-fleet` 0.27.0.
- **As release binaries:** `zenctl`, `zengui` and `zenwatch` 0.27.0.

Most of this release is `link.v2`, 0.33 to 0.38: what a face policy can say, and what `acl gen`
writes from it. The case is zenoh-modem's node, which runs a central router and one router for
each kind of link.
- **A link router's trunk, and a far router in three shapes** (`link.v2` 0.38 §2.5, §2.23).
  A policy may state a `[trunk]`: the link router's link to its node's central router. The plan
  holds the face's denies there with their flows reversed, so the link router never learns of
  what the face would deny, and no key of it crosses the face. A far router may be a region held
  south (`south-region`, with one region or several), a router that holds this one south
  (`north-region`), or a router of this one's own graph (`router`, only beside a `[trunk]`).
- **A face may refuse the calls that arrive across it** (`link.v2` 0.35 §2.9): `refuse_calls`,
  `"all"` or a list of `<iface>/<operation>`. The plan adds one deny of those queries as they
  enter, whatever else is granted.
- **A face that holds traffic past a horizon is told to state `clocks_agree`** (`link.v2` 0.36
  §2.22, [#1218](https://git.marcpardo.eu/marcpardo/zenkey/issues/1218)): the warning `clocks_unstated`. `true` or `false` answers it.
- **Across a face whose clocks agree, a put with no time confirms nothing of a followed member**
  (`freshness.v2` 0.16 §2.5, `freshness.v1` 0.8, [#1213](https://git.marcpardo.eu/marcpardo/zenkey/issues/1213)). The member waits for a
  heartbeat in time, unobservable up to its ttl and stale after.
- **The tools read a heartbeat's time across such a face** ([#1217](https://git.marcpardo.eu/marcpardo/zenkey/issues/1217)): `zenkey-fleet`'s
  alarm reader, `zenctl alarms` and zengui's freshness views. `alarms` says how many heartbeats
  arrived late, `alarms --face` names the face, and `--clock-unknown` says the host's clock is
  not to be trusted.
- **A reader across a face that says `arq = false` repairs a silent subscription two horizons
  sooner** (core 0.123 §8.5, [#1189](https://git.marcpardo.eu/marcpardo/zenkey/issues/1189)): the repair is declared beside the declaration
  again, not two horizons after it.
- **`zm-1.10.2-r3` is a binding of its own** (`link.v2` 0.34 §2.4, [#1219](https://git.marcpardo.eu/marcpardo/zenkey/issues/1219)): stock
  zenoh's link protocols and its 5 s close. A fork release the text does not list reads as the
  last one it lists, with a warning.
- **A generated packed struct starts from its required fields** ([#1182](https://git.marcpardo.eu/marcpardo/zenkey/issues/1182)): `new` where
  the type has a required field, `Default` where it has none.
- **The texts say draft 5** wherever they named an older authoring draft ([#1220](https://git.marcpardo.eu/marcpardo/zenkey/issues/1220)).
- **Three tests no longer race an owner's start** ([#1028](https://git.marcpardo.eu/marcpardo/zenkey/issues/1028)).

**Breaking from 0.26: the face policy and what a reader shows.** No byte of the wire moved. A
0.26 service and a 0.27 one understand each other.
- **A face policy that states `[trunk]`, `refuse_calls`, `attach = "north-region"`,
  `attach = "router"` or a `region` array** is refused by 0.26's reader, so by 0.26's `zenctl`,
  `zengui` and `zenwatch`. A policy that states none of them plans byte-equal, with one
  exception:
- **`binding = "zm-1.10.2-r3"`** was read as `zm-1.10.2-r1`. Its `wait_before_close` default
  falls from 10 s to 5 s, and a face on `unixsock-dgram` under it is refused
  (`unknown_protocol`).
- **A policy that planned clean may now warn** `clocks_unstated`. The block is the same.
- **A reader across a `clocks_agree = true` face** no longer shows a member fresh on a put with
  no time alone. It waits for the heartbeat, at most half the horizon.
- **`zenctl alarms --across-face`** with a `--face-policy` of several faces and no `--face` is
  refused, exit 2.

**Breaking from 0.26, for code built on the libraries** (each crate's README, "Changes since
0.26"). No type below is `#[non_exhaustive]`: a struct literal needs the new field, and an
exhaustive `match` the new arm.
- **`zenkey-model`:** `freshness::Last` gains `Unconfirmed`, and `freshness::Reason` a variant
  for it. `link::Attach` gains `SouthRegions`, `NorthRegion` and `Router`, and `AttachPlan`
  gains `NorthRegion` and `Router`. `AttachPlan::SouthRegion`'s `region` is an `Option`.
  `link::FacePolicy` and `FacePlan` gain `trunk`. `link::Face` gains `refuse_calls` and
  `clocks_stated`. `link::Binding` gains `Zm1_10_2R3`, and `link::Code` gains variants.
- **`zenkey`:** `Delivery` gains `unconfirmed`.
- **`zenkey-fleet`:** `AclPlan` gains `region_name`. `AlarmSpec` gains `clocks_agree` and
  `clock_unknown`, `AlarmBookSpec` gains `clocks_agree`, `WatchReads` gains `clock_unknown`, and
  `report::AlarmsReport` gains `heartbeats_late`.
- **`zenkey-build`:** nothing breaks. A generated packed struct gains `new` or `Default`.
- **`zenctl`'s output** ([`zenctl/CHANGELOG.md`](zenctl/CHANGELOG.md), 0.27.0): `acl gen`'s
  table gains lines for a trunk, for refused calls and for a far router's shape.

**Not run before this release:**
- zenoh-modem's SBD files in the link router's shape pass its whole suite against this tree.
  Its RF and LoRa routers are not in the shape yet.
- No tool has read a late heartbeat across a real face. The rule is the model's, and its
  fixtures test it. [#1217](https://git.marcpardo.eu/marcpardo/zenkey/issues/1217) stays open for a put with no time in the tools, and for
  zk2py's live reader.
- A face that lists a device whose far end is a router cannot state that router's region:
  such a router's `gateway.south` or `region_name` is still written by hand
  ([#1230](https://git.marcpardo.eu/marcpardo/zenkey/issues/1230)).

**The texts:** `spec/core.md` 0.123, `spec/observer.md` 0.40, `link.v2` 0.38, `freshness.v1` 0.8
and `freshness.v2` 0.16.
**The stack:** zenoh 1.10.2 and Rust 1.98, unchanged.

---

## 0.26.0 — a call expires, and a late delivery confirms nothing (2026-12-06)

**Release commit** on 2026-12-06, with the `0.26.0` tag:
- **To crates.io:** `zenkey-model`, `zenkey`, `zenkey-build` and `zenkey-fleet` 0.26.0.
- **As release binaries:** `zenctl`, `zengui` and `zenwatch` 0.26.0.

The two changes of substance are for a face that holds traffic through an outage and delivers
it when its link returns. The case is zenoh-modem's: an AUV dives under SBD for less than the
link's lease, and what was queued crosses when it surfaces, up to about 50 minutes late.
- **A call expires** (core 0.122, O8, [#1212](https://git.marcpardo.eu/marcpardo/zenkey/issues/1212)).
  An operation may declare `expires_ms`, and a caller may state a deadline: `Client::with_expiry`,
  `Client::with_deadline`, and `zenctl call --expires-ms`. An owner refuses a call past its
  deadline with `expired`, the ninth code, before any handler runs. The deadline is the caller's
  clock's, judged by the owner's with a tolerance of 500 ms. An owner that cannot trust its clock
  runs the call and counts it (`Service::calls_run_untrusted`).
- **Across a face whose clocks agree, a late delivery confirms nothing** (`link.v2` 0.33 §2.22,
  `freshness.v1` 0.7 §2.5, `freshness.v2` 0.15 §2.5, [#1213](https://git.marcpardo.eu/marcpardo/zenkey/issues/1213)).
  A link.v2 face policy may state `clocks_agree = true`. Late is a time behind the reader's
  clock by more than the resource's ttl plus 500 ms. A consumer across such a face still
  delivers a late put or sample, with `Delivery::late` set, and takes neither it nor a late
  heartbeat as a confirmation (`Subscription::deliveries_late`). `zenctl watch` shows each as
  late. A face that states no `clocks_agree` is read as before.
- **`acl gen`'s table and `check face`'s words name the release the policy names**
  ([#1208](https://git.marcpardo.eu/marcpardo/zenkey/issues/1208)), as the generated block's
  comment has since 0.25.0.
- **`examples/zk2/zenoh-modem`** says its faces are the draft's, and how zenoh-modem's own have
  moved on ([#1209](https://git.marcpardo.eu/marcpardo/zenkey/issues/1209)).

**Breaking from 0.25: the wire, the authoring format and the face policy.** A 0.25 service and
a 0.26 one understand each other wherever no call states a deadline and no operation declares
`expires_ms`. Elsewhere:
- **The error byte** (core §7.5). Its bit 0 was the extension bit, and is now the code's high
  bit: `expired` is `0x01`. A reader built on 0.25 refuses that byte as `extension`, so it reads
  the reply as the transport's and reports silence. The first eight codes keep their bytes.
- **An owner built on 0.25 reads no deadline.** It ignores `not_after` in the attachment's JSON
  form, and the compact form whole, and runs the call whenever it arrives. A deadline holds only
  where the owner is built on 0.26.
- **An owner built on 0.26 refuses two calls a 0.25 owner ran**, each with `invalid_request`:
  a call to an operation that declares `expires_ms` and states no deadline, and a call whose
  attachment states a deadline it cannot read. A caller built on 0.25 states no deadline, so it
  cannot call an expiring operation.
- **The authoring format is draft 5**: an operation may declare `expires_ms`. 0.25 refuses a
  contract file that does. A contract that builds under 0.25 builds under 0.26, at the same
  fingerprint: the canonical form holds `expires_ms` only where it is declared. `compat` classes
  `expires_ms` added or removed as breaking.
- **A face policy that states `clocks_agree`** is refused by 0.25's reader (`unknown_field`),
  so by 0.25's `zenctl`, `zengui` and `zenwatch`. No byte moved for #1213: a policy without the
  key plans byte-equal, and a 0.25 reader across such a face confirms a late delivery at its
  arrival, as before.

**Breaking from 0.25, for code built on the libraries** (each crate's README, "Changes since
0.25"). No type below is `#[non_exhaustive]`: a struct literal needs the new field, and an
exhaustive `match` the new arm.
- **`zenkey-model`:** `envelope::Code` has a ninth variant, `Expired`, and `Code::ALL` and
  `envelope::CODES` nine entries. `wire::Refusal::Extension` is gone, and `Refusal::Code` is new.
  `freshness::Last` and `freshness::SectionRead` each gain `Late`. `contract::Operation` and
  `authoring::ResourceSpec` gain `expires_ms`. `link::Face`, `FarSide` and `FacePlan` gain
  `clocks_agree`.
- **`zenkey`:** `consumer::HeartbeatSection` gains `Late`, and `Delivery` gains `late`.
  `call::Refusal::code` and an `OpError`'s code can be `expired`.
- **`zenkey-fleet`:** `report::FaceCheck` gains `binding_name`. `report::WatchSample` and
  `report::WatchConfirmation` gain `late`, and `report::WatchSummary` gains `late` and
  `read_untrusted`. `OperationCall` gains `expiry`, and
  `report::contract::ResourceBody::Operation` gains `expires_ms`.
- **`zenkey-build`:** nothing breaks. A generated `Client` and `Fleet` gain `with_expiry` and
  `with_deadline`.
- **`zenctl`'s output** ([`zenctl/CHANGELOG.md`](zenctl/CHANGELOG.md), 0.26.0): the lines
  `acl gen` and `check face` print for a binding are reworded, for every binding. Its JSON rows
  gain members and lose none.

**Not run before this release:** neither change has crossed a face that held traffic for long.
Core 0.122's scenario runs on one router, and `freshness.v2`'s on a link that stalls for 6 s.
The 50-minute SBD stall is zenoh-modem's to run, so #1212 and #1213 stay open.

**The texts:** `spec/core.md` 0.122, `link.v2` 0.33, `freshness.v1` 0.7 and `freshness.v2` 0.15.
`spec/observer.md` 0.39, unchanged. **The stack:** zenoh 1.10.2 and Rust 1.98, unchanged.

---

## 0.25.0 — `acl gen` names the fork's release the policy names (2026-12-05)

**Release commit** on 2026-12-05, with the `0.25.0` tag:
- **To crates.io:** `zenkey-model`, `zenkey`, `zenkey-build` and `zenkey-fleet` 0.25.0.
- **As release binaries:** `zenctl`, `zengui` and `zenwatch` 0.25.0.

Both changes are about the fork's `zm-1.10.2-r2`, which zenoh-modem's face policies name since
its move to 0.24.
- **The block `zenctl acl gen` writes names the binding the policy names** ([#1204](https://git.marcpardo.eu/marcpardo/zenkey/issues/1204)).
  Over a policy naming `zm-1.10.2-r2`, the comment above the transport block said "binding
  zm-1.10.2-r1", the binding `r2` reads as (`link.v2` §2.4). It now names `r2`. The block is
  otherwise byte-equal, and the JSON plan's `binding` is still the binding's own name.
- **W2 on the fork's `r2`, beside `r1`** (`docs/zk2/measurements/wire-baseline/README.md`,
  zenoh-modem#210). On `r1`, W2 bare stalled in its steady window and W2 zk2c never came back
  from its cut. On `r2` both carried throughout and came back 14.5 s and 31.9 s after the
  restore.

**Breaking, for code built on `zenkey-model` or `zenkey-fleet`:** `link::FacePolicy` and
`report::AclPlan` each gain a public field, `binding_name` (each crate's README, "Changes since
0.24"), so a struct literal of either needs it. `AclPlan`'s is left out of its JSON. The wire and
the authoring format did not change: a 0.24 service and a 0.25 one understand each other, and a
contract that builds under 0.24 builds under 0.25, at the same fingerprint.

**The texts:** `spec/core.md` 0.121, `spec/observer.md` 0.39 and `link.v2` 0.32, unchanged.
**The stack:** zenoh 1.10.2 and Rust 1.98, unchanged.

---

## 0.24.0 — what zenoh-modem's move to 0.23 found (2026-12-04)

**Release commit** on 2026-12-04, with the `0.24.0` tag:
- **To crates.io:** `zenkey-model`, `zenkey`, `zenkey-build` and `zenkey-fleet` 0.24.0.
- **As release binaries:** `zenctl`, `zengui` and `zenwatch` 0.24.0.

Each change came from porting zenoh-modem onto 0.23 (zenoh-modem #214–#219) and from its routed
two-site shape, `app - zenohd - modem ~ modem - zenohd - app`.
- **`link.v2` 0.31: a later release of the fork names the fork's binding** ([#1191](https://git.marcpardo.eu/marcpardo/zenkey/issues/1191)).
  `zm-1.10.2-r<n>` plans as `zm-1.10.2-r1`. zenoh-modem ships on `r2`, which fixed a lane
  socket's reactor and changed nothing a plan reads.
- **`link.v2` 0.32: a face the near router opens may name a user under `allow`.** The plan is
  drawn with the warning `near_opens_unauthenticated`: nothing authenticates the far end, and
  its subject is its link protocols alone. Under `deny` it is refused, as before. An SBD remote
  always dials its ground, so its face is planned this way.
- **`check conform` dates a state under the owner's catalog** ([#1192](https://git.marcpardo.eu/marcpardo/zenkey/issues/1192)): under a catalog
  with an epoch, every state not put during the check was found stale.
- **A generated `Server::declare` fits a small stack** ([#1194](https://git.marcpardo.eu/marcpardo/zenkey/issues/1194)): each declaration in a
  boxed future of its own, so a wide contract declares on a 1 MiB debug-build worker.
- **`examples/zk2/zenoh-modem`** says what 0.23's codegen generates, that an event's replay needs
  a union storage, and that it is the record of the draft `modem.v3` ([#1195](https://git.marcpardo.eu/marcpardo/zenkey/issues/1195)).

**Breaking, for code built on `zenkey-model`:** `link::Code` gains a variant, and
`link::Deployment` a field, `default_allow` (each crate's README, "Changes since 0.23"). The
wire and the authoring format did not change: a 0.23 service and a 0.24 one understand each
other, and a contract that builds under 0.23 builds under 0.24, at the same fingerprint.

**The texts:** `spec/core.md` 0.121 and `spec/observer.md` 0.39, unchanged; `link.v2` 0.32.
**The stack:** zenoh 1.10.2 and Rust 1.98, unchanged.

---

## 0.23.0 — zk2, the first release from `main` (2026-11-28)

**Release commit** on 2026-11-28, with the `0.23.0` tag:
- **To crates.io, from 07a9bd8d (#1184):** `zenkey-model`, `zenkey`, `zenkey-build` and `zenkey-fleet` 0.23.0.
- **As release binaries:** `zenctl`, `zengui` and `zenwatch` 0.23.0.

Every crate in the workspace now takes this one version.

`main` is zk2, the keyspace-v2 convention (epic #585), and its bandwidth-first wire, zk2c (epic #975).
- **The texts:** the normative texts are `spec/core.md` (0.121), `spec/observer.md` (0.39) and the profiles under `spec/profiles/`. Each has its own changelog.
- **v1** (the RFC set at v1.50, `zenkey` 0.11.x and `zenkey-fleet` 0.18.x, the tools at `zenctl` 0.12.x, `zengui` 0.7.x and `zenwatch` 0.5.x) stays on the `v1` branch.
- **The library crates' 0.20.0, 0.21.0 and 0.22.0** went to crates.io from `main` without a tag. Each crate's README lists what changed, under "Changes since 0.22" and its earlier sections. It also says what 0.23 does not promise: the zk2c wire is not frozen.
- **The tools:** what changed since v1 is in `zenctl/CHANGELOG.md`, `zengui/CHANGELOG.md` and `zenwatch/CHANGELOG.md`, under 0.23.0. They read and judge zk2 deployments only.
- **Proved before release:** the release candidate ran on zenoh-modem's shape over simulated RF and LoRa links, with three soaks of about two hours each across a face at 5 % loss (`docs/zk2/measurements/wire-baseline/README.md`, "Release candidate 0.23.0").
- **The stack:** zenoh 1.10.2 and Rust 1.98.

---

## 0.14.0 — the second pass, and configuration from the GUI (2026-10-06)

**Release commit** on 2026-10-06: `zenkey` and `zenkey-build` 0.11.1 and
`zenkey-fleet` 0.18.0 to crates.io, the `0.14.0` tag; `zenctl` 0.12.0,
`zengui` 0.7.0 and `zenwatch` 0.5.0 as release binaries.

Two zengui epics and one wire amendment. **Epic #531** gave zengui a visual
system — bundled type, one palette as tokens, a kit every surface draws
through, and the gates that keep it that way. **Epic #556** carried it to
the surfaces #531 did not reach, fixed what the new shots showed was broken
(tree rows painting over each other, an opaque scrollbar rail hiding the
right-hand end of every list), and added the **Config tool** (#481) — which
needed **RFC v1.50** (#518) to settle how a token rides on a change and how
a change made without a window is persisted. Every chunk's PR carries its
before/after shots.

### zengui's visual system (epic #531, chunks DU–EE)

- **A picture of every surface** (#532): `just shots` renders every
  whole-window scene in both themes to PNGs on Vulkan (`just shots-base
  <rev>` the same from another revision) — the only way to look at the GUI
  on a display-less host, and what every later PR attaches.
- **Bundled type and icons** (#533): Inter, JetBrains Mono NL and a Lucide
  subset, embedded, so every host draws the same type (licences in
  `zengui/assets/fonts/NOTICE.md`, shipped beside the binary).
- **One palette** (#534): zinc surfaces and one indigo primary as `Tokens`,
  the iced theme built from them, every text role tested at WCAG AA on its
  ground and its chip, and `check-color.sh` — only `theme` and `kit` name a
  colour.
- **Chips and ranked buttons** (#535), **an app bar** with the layout
  presets on screen (#536), **docks as cards** with tab counts, a status
  strip that flags and modals over a scrim (#537).
- **Echo rows stop overlapping** (#538); payload previews in colour
  (syntax spans computed at ingest), freshness as words.
- **The Inspector's facts as fields**, one casing rule, empty states by
  kind (#539); **charts with a ground**, and a mesh that claims nothing it
  did not see (#540); **the mesh a tool of its own** (#541); **a Traffic
  tab** — where the traffic is, the heaviest keys and their share (#542).

### zengui's second pass (epic #556)

- **Tree rows hold their line** (#557): a narrow Locator wrapped the counts
  onto lines that painted over the next rows. Rows clip; chips never wrap;
  width tiers decide what a row spells; a badge with no room is left out
  whole and counted (`+N`), never cut and never silently gone; the
  scrollbar is embedded. "unwatched" is a choice, not a finding (#543).
- **Replay is a mode, not an alarm** (#544): a fuchsia mode hue of its own
  (`Tone::Mode`), for replay and recording, where danger and caution stood.
- **The palette and help** (#558): sectioned, each command with its chord
  read off the shortcut map (`shortcuts::keys_for`), which the tooltips use
  too; help grouped by the map's own sections; `kit::search`.
- **Labelled fields and one error idiom** (#559): `kit::form_field` and
  `kit::error`, through Connect, Settings, the scope editor — then Send
  (#562), Detail (#563), the Inspector's sections (#564), the Activity
  streams (#565) and the workbench and planes (#566). No hand-coloured
  error text is left outside the kit, no `Debug` name reaches the screen,
  and no hand-drawn glyph stands in for a badge.
- **The Config tool** (#481, below).

### The Config tool (#481)

A producer's configuration, read and changed through RFC 05 §5.1 from the
GUI. The schema is the one the producer serves, so the tool works against
a producer this build has never heard of. A `hot` group applies at once —
typed against the served kinds, judged by the producer's own validator
before anything is sent, guarded by the read-back's revision, keyed so a
retry after a lost reply is never a doubled write. A `reach` group, which
can cut the link, leaves only with a rollback window and a person's yes;
its pending change is then driven — confirm, extend, cancel — with the
producer's deadline verbatim beside this window's own count. A change made
while one is pending joins it by its token; `persist` is its own button.
What the producer did not say is drawn as not said: a value not read back
is *unknown*, a sensitive one *write-only*, silence after a write an
*unknown outcome*. Entry points: "configure" on a configurable producer's
presence row and on a `state/<p>/config/<r>` key; `spray` serves the RFC 05
§5.1 test double as `probe`'s configuration, so `just gui-demo` has one to
try.

### zenctl config speaks RFC v1.50 (#560), and `call` refuses a non-chunk (#561)

`config set --token` joins a pending change; `config persist` with no token
takes the read-back's `last_change`; the control verbs draw their reply as
the read-back it is. `zenkey_fleet::call` refuses a procedure path that is
not plain chunks (a declared template such as `config/{device}/set`)
instead of reaching the selector builder's assert. The old → new rows are
in [`zenctl/CHANGELOG.md`](zenctl/CHANGELOG.md).

### The change's name (#518, RFC v1.50)

The two configuration wire questions v1.47 and v1.48 left open, decided
when the GUI form (#481) was planned. **`zenkey` 0.11.1 — additive**:

- `ConfigChange.token` (with `ConfigChange::joining`): a `set` carrying
  the pending change's token joins it — its group with it, confirmed,
  cancelled, persisted and rolled back as one, under the change's window.
  `ConfigSchema::validate` takes the token as a reach group's window, and
  refuses a change carrying both (`ConfigError::JoiningWithWindow`,
  `error/invalid-args`).
- Every applied change has a token: `ConfigView.last_change` (`LastChange
  {token, groups}`) names the most recent change made permanent at
  runtime, and `persist` takes it — how a change made without a window
  survives a restart.
- `PendingReply {token, apply_at}`: a reach `set`'s reply, typed.
- A read-back from before v1.50 still deserializes (no `last_change`).

The config test double (`zenkey-fleet/tests/util/config_server.rs` then,
`zengui/tests/util/config_server.rs` since #614's FL5) serves all of it;
RFC 09 §3's worked slice says `persist` answers the read-back (errata — it
has since v1.47).

### User principals, and principals on a face (#529, RFC v1.49)

For zenoh-modem#153: a per-operator write grant on a constrained face whose
link authenticates by zenoh `usrpwd` (zenoh-modem#98). **`zenkey-fleet`
moves to 0.18.0 — breaking**: `PrincipalSpec` gains `user`, `AclSubject`
gains `usernames` (struct literals need the field), `plan_face` takes the
enrollment's principals as a fourth argument, and `AclWarningKind` gains
`GrantCannotCarve`.

- `plan_acl` binds a principal by `cn`, `user` or both (zenoh ANDs them);
  `user` becomes the subject's `usernames`, deduplicated like a CN, and the
  subject id defaults to the CN, then the user.
- `plan_face` plans a `user` console or watch onto the face as a subject on
  the face's transport whose policy **repeats every face deny** — zenoh
  matches every subject whose properties match and lets any one's allow
  win, so an allow beside the face's denies would open the face — with
  `deny-rpc` split into `deny-rpc-legs` (put, delete, declare_subscriber,
  denied whole) and the console's write carve over query, reply and
  declare_queryable. Every other principal is refused by name; before,
  `--face` dropped them all silently. `tests/acl_face.rs` judges the block
  with zenoh itself: a real router holding it beside a `usrpwd`
  dictionary, the granted user answered, a write it was not granted,
  another user and an unauthenticated peer all denied — as a client and,
  in the adopter's peer-to-peer shape, as a peer.
- A `writes` pattern narrower than the declared write it falls in
  (`config/rf0/power/set` under `config/{device}/power/set`) cannot carve
  it, because no finite deny includes every key of a `*` but one. It was
  emitted as a dead allow under a `grant_matches_nothing` note saying it was
  undeclared and allowed — both wrong; it is now not emitted, with a
  `grant_cannot_carve` warning naming the declared write.
- `to_json5` renders `usernames`; `check_acl` compares them, and calls a
  property *unplanned* only when the plan's subject of that id does not
  carry it; `explain_acl` resolves a principal by user.

zenctl's half is in [`zenctl/CHANGELOG.md`](zenctl/CHANGELOG.md).

---

## 0.13.0 — zenctl in production (2026-10-02)

**Release commit** on 2026-10-02: `zenkey-fleet` 0.17.0 to crates.io, the
`0.13.0` tag; `zenkey` and `zenkey-build` are unchanged at 0.11.0.

Epic #498, from a production-readiness review of `zenctl` that reproduced
six things against a live bus that must not reach a production one: every
explorer joined the mesh as a full **peer** listening on every interface;
`--zenoh-config` silently turned **multicast scouting on**; a typo'd or dead
endpoint read as an **empty bus, exit 0**; `pub 'prod/v1/**'` was
**accepted**; an invalid name **panicked** (exit 101); and `doctor` was
**green on an empty bus**. None of `zenctl`'s own tests touched a bus. The
rule the epic held every fix to: *an operator's mistake ends in a refusal
or an exit 2, never in a silent write or a green exit.* Six chunks — **DP**
(a live suite: the real binary against an in-process producer, first,
so every later fix landed with its regression), **DQ** (the session
posture), **DR** (write guards), **DS** (exit honesty), **DT** (the
operator surface) — and two RFC amendments, **v1.47** and **v1.48**
([rfcs/CHANGELOG.md](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/v1/rfcs/CHANGELOG.md), on the `v1` branch). Every changed behaviour a script
can see is in [`zenctl/CHANGELOG.md`](zenctl/CHANGELOG.md)'s old → new
tables. #518 (two RFC 05 §5.1 wire questions the config test double
found) stays open past this release.

### Explorer session posture (epic #498, chunk DQ)

Every session `zenkey-fleet` opens for an explorer — zenctl's, zengui's, and
zenwatch's, which goes through the same `open_reporting` — is now a zenoh
**client** unless it listens (#501), takes **multicast off** unless the user's
`--zenoh-config` file states otherwise (#502), and **refuses an endpoint that
does not parse** by name instead of dropping it (#503). A client whose router
does not answer fails `open`, so an unreachable bus is an
`OpenFailure::Transport`, not an empty one; zenctl exits 2 on it for every
verb. `zenkey-fleet` reads a named config file twice — through zenoh, and raw
(JSON5 or YAML, the dialects zenoh reads; `json5` and `serde_yaml` were
already in the lock) — to tell a key the file states from one zenoh
defaulted. `explorer_config` is fallible. The behaviour table is in
[`zenctl/CHANGELOG.md`](zenctl/CHANGELOG.md).

**zenwatch** inherits the posture with no code change: it is a client now,
and when no router answers at start it **exits 1** rather than watching an
empty bus — run it under a service manager that restarts it (systemd
`Restart=on-failure` with a `RestartSec`). `bus.listen` endpoints, or
`mode: "peer"` in its zenoh config file, make it a peer again
([`zenwatch/README.md`](zenwatch/README.md#the-session-a-client-and-it-fails-fast)).

**zengui** keeps #196's doctrine through the change: a session that never
opened on the transport still loads the `--registry` dirs (labelled
dirs-only, the link line saying it failed); a malformed endpoint or a
config file it refuses loads nothing past it.

### Write guards (epic #498, chunk DR)

**The write guards — chunk DR of epic #498** (#504, #505, #506, #507,
#508). Five ways a production operator's mistake wrote to a bus with no
consent and exited 0; each now ends in a refusal or the acknowledgement
its verb carries. `zenctl`'s half, with the old → new table, is in
[`zenctl/CHANGELOG.md`](zenctl/CHANGELOG.md). The engine's half is
`zenkey-fleet`, and it is **breaking**: `CallSpec` gained `force`, which
struct literals must add.

- **One wildcard refusal for every write** (#504). `check_concrete(key,
  WriteAct)` is the refusal `check_retire` carried alone since v1.12, now
  asked by every put path too, never overridable: `declare_publication`
  refuses a wildcard key itself — the only publish path, so zengui, `gen`
  and `replay` cannot forget it — and `replay` counts a wildcard put row
  as refused rather than failing on it. RFC 07 §3 makes a publisher's key
  concrete by rule; a wildcard put is delivered to every subscriber it
  intersects.
- **The fan-out guard judges what it does not know** (#505).
  `check_fanout` is the registry layer of RFC 05 §2.1, lifted out of
  `call` so `bench` (which builds its own querier and never asked it) and
  a frontend refusing before a session opens ask the same function. A
  fleet call whose kind could not be established — no slices, an
  undeclared producer or procedure, a kind token this build cannot read —
  used to proceed and is now refused unless `force`. What is known is
  judged as before, plus two things: the convention's own procedures
  (`introspect`, `describe`, RFC 05 §5.1's `config/` keys) have the kind
  the convention gives them with no registry, and a templated declaration
  (`config/{device}/access/set`) now matches the call that fills it,
  where the guard compared paths literally.

### Exit honesty (epic #498, chunk DS)

**A doctor run that judged nothing says so** (#510). `DoctorReport` gains
`unobservable: Option<String>`, set — with the reason — when no producer is
on the roster, no router answered the admin space, and nothing else answered
or rode (introspect, describe, a `--deep` state read, a `--for` sample).
Absent otherwise, so an ordinary document is unchanged; pinned beside the
report. `DoctorReport::judgement(threshold)` is the run as an RFC 13 §1.2
`Judgement` — `Established` on a finding at or above the threshold,
`NotEstablished` otherwise (and always, with no threshold), `Unobservable`
for an empty scope under every threshold — and `DoctorSeverity` gains
`as_str` and `reaches`. A `doctor <check>` condition, `DoctorWatch` (so
`doctor --transitions`) and zenwatch's scheduled doctor read an empty-scope
run as **unobservable** for every check, exactly as they read a failed run —
zenwatch keeps the previous report and sends no `resolved` for findings it
could not see. zengui's doctor panel states the reason.

**A bounded watchdog run ends on a judgement** (#511). `WatchdogSummary`
carries the rules that ended `firing` and those that ended `unobservable`
(or were never evaluated), by canonical spelling, and
`WatchdogSummary::judgement()` folds them: firing → `Established`, else
unobservable → `Unobservable`, else `NotEstablished`. `RuleSet::standing()`
is the same split for a second driver. `WatchdogSummary` is no longer
`Copy` (it holds the two lists); its serialized shape is now pinned.

### The operator surface (epic #498, chunk DT)

zenctl's half — the existing-output refusal, the off-base selector hint,
the build in `--version`, the short help, the operator README — is in
[`zenctl/CHANGELOG.md`](zenctl/CHANGELOG.md) (#512, #513, #514, #515,
#516). One file outside the crate: `.gitattributes` marks
`zenctl/describe.txt` `export-subst`, so the release tarball `release.yml`
cuts with `git archive` carries the tag's description, and a `zenctl`
built from it names its release where it would otherwise say `unknown`.

---

## 0.12.0 — the contract executed, and the registry's second spelling (2026-09-29)

**Release commit** on 2026-09-29: `zenkey` 0.11.0, `zenkey-build` 0.11.0
and `zenkey-fleet` 0.16.0 to crates.io, the `0.12.0` tag for the binaries.

The rest of epic #458, as it was designed on 2026-09-07 and then held back
while 0.11.0 became the second adopter's release: chunk **DL** (#222, the
registry run as a conformance suite) and chunks **DM → DN → DO** (#374, the
KDL spelling, from the RFC text to a producer that serves it). Three RFC
amendments, **v1.44 → v1.46**. v1.45 and v1.46 were written *from* the
implementations, stating the cases the text had left to them, so that a
second tool agrees with the first. And one honesty bug the new spelling made
likelier (#491, #495): an `introspect` reply that answered but could not be
read was reported as no reply at all.

`zenkey` is **breaking** (0.11.0): `WireEncoding` gained `Toml` and `Kdl`,
and `SliceError` gained `Kdl` and `Encoding` and is now `#[non_exhaustive]`,
so an exhaustive match must add the arms (once, for the last time, in the
error's case). `kdl` 6.7.1 is a new unconditional dependency: no default
features and no proc-macro, 66 → 72 crates in zenkey-build's graph.
`zenkey-build` is **breaking** (0.11.0): a registry directory may hold `.kdl`
files. The generated `REGISTRY_TOML` and `registry_toml()` are
`#[deprecated]` aliases of the new `REGISTRY_SOURCE` and `registry_source()`,
which a `-D warnings` build notices. A new `REGISTRY_ENCODING` /
`registry_encoding()` names the spelling. The `migrate` feature is new and
off by default. `zenkey-fleet` is **breaking** (0.16.0): `ServedSlice`,
`ProducerInfo` and `NodeRow` gained fields that struct literals must add, and
`SliceSet` carries unreadable replies. `zenctl` 0.10.0 gains a judgement and
two registry verbs without moving any spelling; `zengui` 0.5.2 names an
unreadable slice; `zenwatch` 0.3.0 serves its own registry as KDL.

**`zenctl check conform`, and RFC v1.45 — what the suite may assume** (#222,
PR #490; chunk DL). `check conform --producer P [--origin O] [--for S]
[--deep] [--junit PATH]` runs one producer's registry against the live
fleet. It asserts one thing per declared surface, and each assertion is
*met*, *not met*, or *unknowable* with its reason; the third is never folded
into the second (RFC 13 §3). It works in two halves:

- Every rostered origin is called: `introspect`, and each `read` procedure
  with a concrete path, with no arguments. A write is never called.
- One doctor run scoped to the producer is projected onto the surfaces it
  judges. `--for` adds presence in a window; `--deep` adds freshness and the
  declared budget.

The verdicts are Conforms, Violates and Unproven, exiting 0, 1 and 2 on the
one contract. `--junit` writes unknowable assertions as *skipped*, so a build
never goes red on one. The generator is the oracle: `gen` clean conforms,
and each `gen --fault` fails exactly its one assertion. v1.45 (13 §3) states
the three rules the implementation needed:

- A `when` exemption is held to the device's served `capabilities` claim
  (04 §5, v1.41). An entry with a `config:` predicate is never held to it.
- A suite calls only `read` procedures and `introspect`.
- Any `error/` reply is a reply, whether the slice registers it or not.

**RFC v1.44 — the second spelling** (#374, PR #489; chunk DM). A registry
file MAY be written in KDL 2.0 (08 §5.1):

- One node per entry, and the identifying column is the node's one argument.
- Every other column is a property, and the list columns are child nodes.
- String columns MUST be KDL strings: `since="1.1"`, never a number.
- Type annotations and repeated properties are refused.
- `/-` is a deletion that still owes its ledger line.
- A directory may mix spellings, but one stem may not exist in both.

The `introspect` reply declares `application/toml` or `application/kdl`,
and an undeclared reply is TOML, the pre-v1.44 wire (08 §6). The rollout
order is **consumers first**, and this release is that step for every tool
in this repository.

**Both spellings read, TOML still written, and RFC v1.46 — what the reader
found** (#374, PR #492; chunk DN). zenkey gains `registry_doc`:

- `RawTable`/`RawValue`, the document with both spellings' front-ends;
- `SliceFormat`;
- `negotiate`, §6's table as one function;
- `write_kdl`.

`parse_slice` sniffs, and `parse_served` honours a declared encoding.
zenkey-build builds a mixed directory. fixture-tests carries the corpus in
both spellings: generating code from the two directories differs in exactly
the `include_str!` path and `REGISTRY_ENCODING` lines. The fleet reads each
reply in the spelling it declares, and `zenctl registry export --as kdl` is
new. v1.46 (08) states the cases the text had left to the reader:

- an unknown node's arguments are ignored, and its repeats are rows;
- a `type` node outside `types.kdl` declares nothing;
- string-list elements are KDL strings;
- a reply with nothing to sniff is TOML.

**`zenctl registry migrate --to kdl`, and zenwatch's registry in KDL**
(#374, PR #493; chunk DO). A directory is converted all or nothing:

- The source is linted, converted, proven to read back to the same tree,
  linted again, and only then written.
- `--out` refuses a directory that isn't empty. `--in-place` removes a
  `.toml` only after every `.kdl` is written.
- Comments cross onto their nodes. One written on a key is hoisted as
  `// <key>: …`, and counted.

The converter is zenkey-build's `migrate` feature, and the fixture's KDL
mirror is its output. zenwatch is the first producer that serves
`application/kdl`: its registry was migrated by the tool, and
`registry.lock` did not change a byte. "zenkey-build emits KDL by default",
phase 3 of #374, turned out to be an empty step: serving is `include_str!`
of the source file, so migrating a file *is* the flip.

**An unreadable slice is not a missing one** (#491, PR #494; #495, PR
#496). An origin whose `introspect` reply could not be read (a declared
spelling this consumer does not know, or a malformed document) was shown as
"no introspect reply". That is the silence RFC 13 §3 O4 forbids, and it is
what a KDL slice looks like to a consumer that cannot read one.
`report::UnreadableSlice` names the encoding and the first line of the
error, and appears on these surfaces:
- `node info`;
- zengui's node detail;
- `node list --verbose`;
- the doctor, whose wildcard path now files `slice-parse` instead of
  calling the producer mute;
- `check conform`, where it is not met.

A served row and a no-reply row serialize exactly as before.

**Not in this release.** Adopter repositories convert their registries on
their own schedule, after their consumers have taken this release. The KDL
spelling is not a deprecation of TOML, and nothing here says a file should
move. The crates.io lane has failed on every dispatch since 2026-09-28, so
0.11.0, 0.11.1 and this release were published from a maintainer machine
with the same `cargo publish` the lane runs.

---

## 0.11.1 — what the adopter hit first (2026-09-29)

Two fixes the second adopter filed the day 0.11.0 shipped, both additive:
`zenkey` 0.10.1, `zenkey-build` 0.10.1 (the workspace version; no change of
its own), `zenkey-fleet` 0.15.1, `zenctl` 0.9.1. zengui and zenwatch keep
their versions.

* **`ConfigChangeEvent` and `Edit` have constructors** (#487). Both are
  `#[non_exhaustive]`, so a producer outside the crate could not build the
  RFC 05 §5.1 change event at all — zenoh-modem built it as a
  `serde_json::Value` and proved the shape in a test. `Edit::of(parameter,
  old, new)`, `Edit::redacted(parameter)` and `ConfigChangeEvent::new(resource,
  revision, outcome, edits)` with the `token`/`actor`/`request_id`/
  `claimed_source` setters, in the style of `ConfigChange::of` and
  `PendingChange::new`; a test pins the serialized shape.
* **`acl gen --json5` prints a fragment that pastes** (#486). The
  `access_control: { … }` and `downsampling: [ … ]` blocks each end in a
  member comma now — legal JSON5 even before the closing `}` — so the output
  spliced into a router config parses without two hand-added commas (the
  constrained-face output, where both blocks appear, was the one that broke).
  A test pastes both outputs into a router config and has zenoh's own loader
  read it.

---

## 0.11.0 — what a second adopter needed (2026-09-27)

**Release commit** on 2026-09-27: `zenkey` 0.10.0, `zenkey-build` 0.10.0
and `zenkey-fleet` 0.15.0 to crates.io by the manual `publish-crates`
dispatch, the `0.11.0` tag for the binaries — both the maintainer's act,
after this commit.

Six pull requests on six RFC amendments, **v1.38 → v1.43**, every one
asked for by the convention's second adopter — a driver for radios and
satellite terminals (marcpardo/zenoh-modem#111) whose devices are
configured over the links they carry, whose counters reset when a modem
re-enumerates under a driver that never restarted, and whose routers kept
three hundred lines of ACL comments that a thousand-line test guarded by
hand. Plus chunk DK of the 0.11.0 epic (#458): the `when` field, which
the same adopter turned out to need twice over.

`zenkey` is **breaking** (0.10.0): `DeprecatedKind` gained `Error`, so an
exhaustive match must add the arm; `SubjectDecl` and `ProcedureDecl` are
`#[non_exhaustive]` and gained fields, which a struct literal outside the
crate could never have written anyway. `zenkey-build` is **breaking**
(0.10.0): `ConditionalSubject` gained `predicates`. `zenkey-fleet` is
**breaking** (0.15.0): `ReservedError` has a seventh member and
`Responder` a different shape; `SubjectFacts`, `TopicInfo`, `AclSubject`,
`AclPlan`, `AclRegistryFacts` and `PrincipalSpec` gained fields that
struct literals must add; `AclDecision`, `AclWarningKind` and `Role`
gained variants. `zenctl` 0.9.0 gains a noun and a flag family without
moving any spelling; `zengui` 0.5.1 shows two new registry facts;
`zenwatch` is unchanged.

**RFC v1.38 — a broadcast write is refused at the server** (#472, PR #478).
RFC 05 §2.1 refused a fan-out write at the builder and at the registry and
left the third layer to the ACL — and Zenoh ACL denies by *inclusion*, so
a query on `v1/*/@rpc/**` walks past a deny rule on
`v1/*/@rpc/<producer>/**` however literal the rule, and under a permissive
default is forwarded to every queryable it intersects before the concrete
replies are denied. The refusal is now the server's: `BringUp::serve_write`
marks a responder exact, and `next()`/`stream()` answer a non-exact query
`error/fanout-forbidden` before the handler runs. `zenkey::require_exact`
and `ExactKeyError`; `ReservedError::FanoutForbidden`, `ALL` seven. RFC 09
§3 gains fact 6 — deny is by inclusion, a constrained face denies a plane
by its widest spelling — and the `no-remote-actions` cite says which lock
it is.

**RFC v1.39 — a counter may reset when its device's token cycles** (#476,
PR #478). A `counter` was allowed to reset across the *producer's* `alive`
cycle only; a modem re-enumerating under a driver that never restarted
resets the counters under that device and no other. RFC 04 §5 makes the
device token SHOULD-cycle on a discontinuity, RFC 08 §2 and 13 §3 say the
judge accepts it. `zenkey::selector::all_device_liveliness`, the doctor
subscribes device tokens, `judge::kind` keys cycles by `(origin,
producer, device)` and excuses a reset under exactly that device.

**RFC v1.40 — `[[error]]`, the fifth entry kind** (#474, PR #479). RFC 05
§3 had said since v1.0 that a producer's error names are registered like
subjects; nothing registered them. `[[error]]` with `name`, `procedures`,
`since`, `description`; retired through `[[deprecated]]` with `kind =
"error"`; served by `introspect`; pinned as `error\t<producer>\t<name>` in
`registry.lock`; one generated `&str` constant per name under `pub mod
error`. `zenkey::rpc_error` holds the reserved vocabulary once, and an
`[[error]]` that spells a reserved name is refused rather than shadowed.

**The `when` field, and RFC v1.41 — which conditions hold here** (#171,
PR #480; chunk DK of #458). v1.35's text, implemented: `when = ["<kind>:
<name>", …]` and `gate_note` on subjects and procedures, the closed kind
vocabulary linted, `when-subject`/`when-procedure` lock lines that are
*stale* on every change and never incompatible, the one-spelling lint
(a `conditional.lock` line naming an entry that declares `when` is an
error), `when()`/`gate_note()` in codegen, the field on `SubjectFacts`
and `TopicInfo`, `topic info` and zengui showing the gate. And the half
v1.35 could not say: the `sensor` document MAY carry `capabilities`, a map
from device chunks to the `capability:` names that hold on each — one
driver, three modems, `capability:rssi` true on `rf0` and false on `sat0`
at the same moment (04 §5).

**RFC v1.42 — the configuration convention** (#473, PR #482). RFC 05 §5
sanctioned `<topic>/set`, a read and a `state` echo, and every adopter
invented the rest. 05 §5.1 is the rest, once, for a producer that declares
a configuration resource: the keys (a read, a per-group `set`,
`confirm`/`cancel`/`extend` with `{token}`, `persist` on its own key so an
ACL can allow a change and deny making it survive a restart, the
`transition` echo, the change event); the schema **served** beside the
values; **groups** as the resource of a write; three **classes** declared
per group — `hot`, `reach` (can cut the link: accepted only with a
rollback armed, answered before it is applied, never carried by desired
state), `contract` (refused with the restart named); the **sensitive**
flag, write-only by rule; `expected_revision`, `idempotency_key`,
`dry_run`, `confirm_s`; confirmed commit with the undo applied once; one
pending change per resource; the change event after RFC 6470 with `actor`
and `request_id` defined as caller-claimed. 09 §3 works it as a registry
slice with the grant table that falls out of the key shape. `zenkey::
config` is the reference types and the one validator, so every producer
refuses the same input in the same words; `Sensitive<T>` can be received
and can never leave. `zenctl config get|set|confirm|cancel|extend|persist`
draws the read-back as the document it is, types a change against the
declared kind, runs the producer's validator here, and asks before sending
a reach change. The zengui form is #481.

**RFC v1.43 — where a value may go** (#475, PR #483). `exposure = "host" |
"link" | "fleet"` on subjects and procedures (08 §2) — a property of the
entry, never of a router — and `sensitive = true` on a write, denied to
every principal until a grant names it (RFC 8341's `default-deny-all` as
data). `writes = […]` on a principal (09 §3): per-resource write grants,
one allow and a **carved** deny, because deny wins and a carve-out has to
be an absence; needs the registry, and says so without one. And the
constrained-face profile, generated (09 §4): `acl gen --face constrained
--link-protocol … --link-interval <SECS|none>` emits the face's
`access_control` under a permissive default — the permission is
node-global — with a deny per `host` subject or per wholly-`host` class,
the planes by their widest spelling, and its `downsampling`, one rule per
`link` subject; what still crosses is said, never denied on the planner's
initiative. `--check` compares a face, `--explain` answers `allowed by
default` over it. The fixture registry marks three entries; the
reference adopter's rf0 and sat0 shapes are the oracle in the tests.

**After this release.** zenoh-modem's epic continues from its #116 on the
published crates; the 0.11.0 epic's remaining chunks (DL–DO: `check
conform`, the KDL spelling) are unchanged by any of this and still queued
under #458.

## 0.10.0 — what the sensors already judged (2026-09-25)

**Tagged `0.10.0`** on 2026-09-25; `zenkey` 0.9.0, `zenkey-build` 0.9.0 and
`zenkey-fleet` 0.14.0 published to crates.io the same day.

Four issues that were ready, filed by the reference application's
consumers against gaps a real outage and a waiting feature exposed. The
0.10.0 epic's own chunks — `when`, `check conform`, the KDL spelling —
moved to **0.11.0** (#458) untouched. On **RFC v1.36**.

The motivation for the first two is one incident (zensight#1286): a
`forgejo.service` down on a live host for 22 hours, a sensor correctly
reporting it as a critical alert the whole time, and every observer that
could have said so either not reading the alert plane (the watchdog: five
`origin-down` rules, all truthfully `ok`, because the host *was* alive)
or reading it with a plain subscription it started after the alert fired
(zenwatch).

`zenkey` is **breaking** (0.9.0): `SubjectKind` gained a fifth member, so
an exhaustive match over it must add the arm. `zenkey-build` 0.9.0 follows
it. `zenkey-fleet` is **breaking** (0.14.0): a new `Condition` variant, and
new fields on `SweepOutcome`, `TickEvidence` and `SubjectFacts` that
struct literals must add. `zenctl` 0.8.0 and `zenwatch` 0.2.0 gain a rule
and fix a bug without moving any spelling; `zengui` is unchanged.

**zenwatch: the `alerts` rule seeds** (#464, PR #465). The `alerts <SEL>`
selectors were a plain subscription while the catalog feed beside them was
seeded, so a notifier started mid-incident never learned of an alert that
was already firing — a sensor republishes a firing alert only on a content
change — and dropped its resolve too. They are now seeded watches with the
engine's timeout as the budget: the documents up at start replay through
the same transition path (baseline stated, `prior: None`), a later
tombstone resolves, and a seed that will not come up is announced and
degrades to the live subscription. Found after zensight#1286's 22-hour
outage.

**A ninth watchdog condition: `alert-firing <SEL> [<MIN-SEVERITY>]`**
(#463, PR #467). The watchdog judged stream behaviour, bus conformance and
presence, and never read the alert plane — so a fleet where a sensor
correctly reported a critical alert for 22 hours was `ok` for 22 hours
(zensight#1286: five `origin-down` rules, all truthfully `ok`, because the
host was alive). The new rule asks the alert plane with one bounded GET
per distinct selector per tick, beside the roster ask — never a
subscription, since a firing alert is republished only on a content
change and a subscribe-only rule started mid-outage would report `ok`
forever. One state per rule, like `doctor <CHECK-ID>`: `firing` while any
document at or above the floor (`info < warning < critical`, default
`warning`) answers, with the count and the first named in the evidence;
`ok` at zero; `unobservable` when the ask failed or did not run. It is
content-agnostic — severity, rule and summary are lifted as
`alert_transition` lifts them, and nothing else is read. `zenkey-fleet`
gains `Condition::AlertFiring`, `AlertFloor`, `AlertAsk`,
`judge_alert_firing`, `RuleSet::{wants_alerts, alert_selectors}`, and
`alerts`/`base` on `SweepOutcome`/`TickEvidence` (breaking: struct
literals of both must add the fields); the watchdog and `record --on`'s
trigger both run the ask. zenctl's `watchdog --rule` and `record --on`
help, zenwatch's vocabulary, help and README name the spelling.

**rustls 0.23.45** (RUSTSEC-2026-0285, PR #466) — lockfile only.

**`RegistrySlice::bind(class, tail)`** (#460, PR #468). A consumer holding only a
producer's slice binds a live subject tail to its declaration and reads
the `{var}` bindings, with the generated parse's grammar and precedence
(`pattern::best_match`). `Bound { decl, vars }`, `Bound::var`. Additive.

**RFC v1.36 — the distribution and the hint** (#459, #461, PR
#469). A fifth
subject `kind`, `histogram`: a fixed-bucket distribution (Prometheus
classic / OTLP explicit-bucket) with payload tag `histogram`, over the
boundaries a new `buckets` field declares — required iff the kind is
`histogram`, refused otherwise, strictly ascending and finite, `+Inf`
implicit — and stated boundaries must equal the declared ones. And
`semantic`, an optional closed presentation hint (`temperature`, `power`,
`bytes`, `duration`, `ratio`, `count`, `identity`, `state`) for what
`kind` and `unit` leave ambiguous; absent changes nothing and no judge
reads it. Deliberately not: exponential histograms, summaries, optional
buckets, `buckets` as a `registry.lock` column.

- `zenkey` (**breaking**): `SubjectKind::Histogram` — an exhaustive match
  over `SubjectKind` must add the arm; `ALL` has five members. Additive:
  `Semantic`, `Buckets` (bit-equality, so `SubjectDecl` keeps `Eq`),
  `SubjectDecl::{buckets, semantic}` (the struct is `#[non_exhaustive]`),
  parsed from and emitted to TOML bit for bit.
- `zenkey-build`: the lint refuses `histogram` without `buckets`, `buckets`
  on any other kind, a malformed list, and an unknown `semantic`, each
  naming RFC 08 §2; generated `Subject::{buckets, semantic}` and their
  `AnySubject` dispatch, and `kind()` maps `histogram`.
- `zenkey-fleet`: the `kind-mismatch` judge judges a histogram — the value
  must be an object, and stated boundaries (a `buckets` array of numbers
  or of `{le}` objects, trailing `+Inf` dropped) must equal the declared
  ones, the first differing bound named. `SubjectFacts.buckets` (breaking
  for struct literals); `KindObservation::observe_declared` takes the
  declared bounds, `observe` keeps its signature. A `histogram` payload tag
  on a non-histogram subject is now a disagreement, where it was foreign.

---

## 0.9.0 — the explorer suite, executed (2026-09-07)

**Tagged `0.9.0`** on 2026-09-07; `zenkey` 0.8.1, `zenkey-build` 0.8.1 and
`zenkey-fleet` 0.13.0 published to crates.io the same day.

The nine `later` features of the explorer epic (#174) were filed on
2026-08-20 as the questions no other tool has the *data* to ask. Eight of
them ship here, on two RFC amendments: **v1.34** (the `.zrec` state
preamble and trigger record, the `.zsnap` snapshot, the exporter
obligations, observation-derived drafts) and **v1.35** (the `when` field
for conditional surfaces and the conformance-suite obligation — text only
in this release; the code is 0.10.0's). The ninth, `check conform`
(#222), waits on that code.

`zenkey` and `zenkey-build` are **additive** (0.8.1): `selector::all_under`,
`slice::toml_quote`, `Config::allow_drafts` and `LintKind::Draft`.
`zenkey-fleet` is **breaking** (0.13.0): `.zrec` is version 2 — the reader
still reads version 1 — and `ZrecItem` gained `Preamble` and `Trigger`,
`FleetAnswer` gained the reply's `timestamp`, and `ValueDiff`/`Change`/
`ByteDiff` moved under `report/` (the root paths are unchanged). `zenctl`
0.7.0 and `zengui` 0.5.0 gain verbs and sections without moving any
spelling; `zenwatch` is rebuilt on the new engine at 0.1.0. Also in this
release: `zenctl get` prints the responder's HLC on a reply when the
responder stamped it (it printed nothing before), and the README names
the new verbs.

**Toolchain and dependencies**: the MSRV moves from 1.97 to **1.98**
(the toolchain file, the workspace `rust-version` and the CI msrv job
move together, as the fleet policy says). `json5` 1, `jsonschema` 0.55,
`sipper` 0.2 and `dirs` 7 — no source change beyond two `zenwatch
check-config` snapshots, which now show the source position json5 1.x
puts on a config error.

The per-verb and per-shape record follows, as the chunks wrote it.

**The exporter — a metrics surface that exports its own blind spots**
(#228, RFC 13 §3 *Exporter obligations*, v1.34). `zenkey-fleet` gains the
pure ledger `model::export` (`ExportLedger::{ingest, fold}` — series
identity `(origin, producer, declared pattern, {var} bindings, field)`,
values from a structural number, the RFC 11 `{type, value}` tag or
top-level numeric fields; every refusal counted by reason; drops taint the
series fed meanwhile; coalescing counted as the third O6 kind), the
exposition `model::prom::exposition` (a pure function of the snapshot,
names and units from the registry, deterministic bytes) and the wire shape
`report::ExportSnapshot` with `SeriesRow`/`SeriesState`/`ObserverCounters`/
`ContractCounters`/`DoctorSummary`, pinned; `report-fixtures::
export_snapshot` and `tests/fixtures/export.prom`. `zenctl export` serves it
(see `zenctl/CHANGELOG.md`); `docs/redesign-2026-07.md` §6.1's Daemon row
records it as the third of the permitted second kind.
**Trigger capture — the thirty seconds before it fired** (#218; RFC 13
§4.1 version 2). `zenkey-fleet`'s `ZREC_VERSION` is **2** and the reader
speaks `ZREC_READS = [1, 2]`: a version-1 file reads exactly as before, a
version-1 reader refuses version 2 by the rule it already had, and
`{"zrec": 3}` is refused with what this reader does speak. The dialect
gains the **state preamble** — rows marked `"preamble": true` at `t: 0`,
each keeping the fetched value's HLC as provenance — and the **trigger
record** `{"trigger": {rule, from, to, at, evidence}}` interleaved where
the transition was observed; the header MAY carry `preamble`
(`PreambleInfo`: count, collected_over_s, selectors, `semantics`
absent_from_window|full, incomplete, failed) and `pre_roll`
(`PreRollInfo`: asked_s, covered_s, watched, evicted, expired — the ring's
two eviction kinds apart, O6). `ZrecItem::{Preamble, Trigger}`,
`ZrecWriter`/`ZrecSink::{write_preamble, write_trigger}`, `SinkCounts`
(the kinds never folded), `Transition: Deserialize`. Replay skips preamble
rows unless `ReplaySpec.seed_state`, saying why per row
(`ReplayEvent::PreambleSkipped`, `PREAMBLE_SKIP_REASON`, RFC 13 §4.2) and
counting `preamble_skipped`/`preamble_seeded`/`triggers` in
`ReplayReport`. The new `tape/trigger.rs` (`record_on`, `TriggerSpec`,
`TriggerEvent`, `state_projection`, `watch_cover`) arms a `RuleSet` over
the retained window and writes a file only when a rule fires: preamble →
pre-roll at its real `t` → trigger → post-roll, over **one** event stream
and one drop ledger. `RuleSet` is the watchdog's per-tick body lifted out
of `watchdog()`, which is now a driver over it; `SweepOutcome` is the
sweep as the rules see it. `RecordReport` gains `trigger`, `preamble`,
`pre_roll`, `preamble_rows`. zengui's pane replay seeds its session-less
fold from the preamble rows and marks the triggers on the scrubber. See
`zenctl/CHANGELOG.md` for `record --on/--pre/--post/--every/--preamble`
and `replay --seed-state`.

**Consumers and blast radius — the admin space answers who reads this**
(#224). `zenkey-fleet` gains the consumers join: `consumers` and
`subject_impact` under `bus/admin.rs` (one pass over the admin space —
topology, the five declared-entity sweeps, attachments from the token
entities already in hand) and the pure `model::consumers::join_consumers`
that relates every declared subscriber and querier to a target by
`zenoh-keyexpr` and attributes it to a session on the admin `sources`;
wire shapes `ConsumersReport`, `ConsumerRow`, `AdminAnswer`, `Relation`,
`Attribution`, `SubjectImpact`, `DeprecationFact` under `report/`, pinned.
`AdminAnswer::NotAvailable` is *not asked*, never an empty set (RFC 13 §3
O4); nothing here is matching status (RFC 12 §9). `zenctl registry
consumers|impact` render it (see `zenctl/CHANGELOG.md`); zengui's
Inspector gains a Consumers section — one admin sweep per click, never
ambient. Also: `origin_attachments` goes through the pure `attach_tokens`,
`declared_entities_within` keeps the elided count, `EntityKind::ALL`.

### `zenkey-fleet`

* **Registry inference** (#225, RFC 08 §6.1): `model::infer` (decode-gated,
  pure) — `InferObservation` folds samples into one chunk trie per
  (producer, class) spanning every origin, `infer` drafts `[[subject]]`s
  from it, and `to_draft_toml`/`to_draft_types_toml`/`draft_schema_files`
  emit the draft. The literal-vs-`{var}` heuristic is three kinds of
  evidence (interior siblings with one sub-structure after recursive
  inference of the merged subtree, leaf siblings whose membership varies
  by origin, write-once leaves under `events`) plus a rest rule for
  device-defined trees; the module doc names six failure modes and each
  rides the entry it produces as a comment. Wire shapes `InferReport`,
  `InferredProducer`, `InferredSubject`, `InferredType` under `report/`,
  pinned. `PathStats` gains `all_integral`. `tests/infer.rs` round-trips
  `sysinfo.toml` and `gnmi.toml` as shapes from synthetic rows, and two
  `zenctl gen` runs over a real bus.
* **The fleet timeline** (#216): `model/timeline.rs`, a pure projection
  from a window of samples — live `SampleView`s or `.zrec` lines — to one
  merged ordering on a stated clock, lanes per origin/producer, and the
  three provenances of a position kept apart. `Placed<HlcAxis>::new` is the
  only way onto the HLC axis and refuses an unstamped row (a compile-fail
  doctest pins that it cannot be promised for an arbitrary row);
  `HlcClaim` rests on the zenoh 1.10 fact the module doc cites (an HLC is
  updated on receive only where the node has one — routers by default,
  peers and clients not). `report/timeline.rs` pins the wire; every row
  carries `order_by`; the sequence-number lane is structurally
  unavailable with a fixed reason. `ZrecItem::Sample` gains `source`, so a
  replayed window classifies its stampers exactly as the live one did.
  Deliberately no edges.
* **The `.zsnap` snapshot** (#219, RFC 13 §4.4). `report::{ZsnapHeader,
  SnapshotRow, Snapshot, SnapshotReport, SnapshotDiff, KeyChange}` and
  the row's four facet vocabularies — `StamperWire` (O7), `RegistrationWire`
  (O2, the `TopicVerdict` spellings), `VerdictWire` (three-valued, tagged
  `state`) and `Holder` (`live {origin, answered_by}` / `storage_only` /
  `unattributed {reason}`, tagged `kind`) — plus the origin-alignment
  shapes (`OriginPair`, `MapEvidence`, `Unmapped`, `SubjectDelta`) settled
  now for chunk DD. `bus::query::snapshot_get` is the third sibling of
  `fleet_get` and `state_snapshot`: payload *and* timestamp, with the
  replier's zid. `model::snapshot` (`fold_latest`, `holder_of`,
  `registration_of`, `verdict_of`, `stamper_of`) and
  `model::snapshot_diff::diff_snapshots` are session-free;
  `tape::snapshot` carries `ZsnapWriter`/`ZsnapReader` (version 1, an
  unknown version refused in the `.zrec` reader's words) and, under
  `decode`, `take_snapshot` — prewarm + seal, the roster ask joined with
  one GET per selector, the span measured over all of it.
* **`ValueDiff`, `Change` and `ByteDiff` moved** from `model::diff` to
  `report::diff` and gained `Serialize`/`Deserialize` (`Change` is tagged
  `op: added | removed | changed`). The algorithms (`diff`, `byte_diff`)
  stay in `model::diff`; the old `model::diff::{ValueDiff, Change}`
  spelling and the root re-exports (`ValueDiff`, `Change`, `ByteDiff`,
  `value_diff`, `byte_diff`) resolve unchanged. `Asked<T>` now implements
  `Deserialize` (a present value is `Asked`; absence stays `NotAsked`
  through `#[serde(default)]`).
* `SnapshotRow::payload()` decodes a row's `bytes` in one place.
* **Origin alignment across deployments** (#220). `model::origin_map`:
  `origin_profiles` reads every host origin's producer set and the
  `source` label its identity-bridge documents carry (RFC 06 §6.2,
  `state/<p>/health|sensor`; `Label::verified` when `host_id` is the
  origin the document sits under; `Asked::NotAsked` when the snapshot
  holds no such row), and `plan_map` pairs explicit `--map`s, then
  verified labels unique among the unpaired on both sides, then producer
  sets unique on both sides, listing everything else as `Unmapped` with
  the count it failed on — never a guess. `MapError` refuses an explicit
  pair naming an origin a snapshot does not hold. `diff_normalized` reads
  `b` through a `MapPlan` (origin chunk, base, holder, the bridge
  document's `host_id` re-serialised canonically on both sides), runs the
  same comparison with `DiffOpts::stamps_alone` off — two clocks never
  agreed — and rolls it up into `SubjectDelta`s; over an incomplete plan
  it makes no comparison: `SnapshotDiff::refused`, `to_judgement` →
  `Unobservable`, exit 2. `MapEvidence::Label { source }` carries the
  label itself. `DiffOpts` gains `stamps_alone` (default `true`; build it
  with `..DiffOpts::default()`).

- **The RPC trace window** (#215): `call_traced` in `bus/write.rs` —
  subscribe first (the origin's subtree and the fleet's, on two monitors so
  a busy fleet's lag lands on the concurrent lane's own `dropped` and never
  as a break in the origin's lanes), take `t0`, call exactly as `call`
  does, hold the window. `model/trace.rs` relates each sample to the
  procedure from values in hand (`TraceTarget::relation_of`, a first-chunk
  naming heuristic stated as one); the rows take their clocks and
  provenance from `TimelineRow`, not a second vocabulary. `report/trace.rs`
  pins `TraceReport` — `subscribed_before_call` always `true` and pinned so
  an inverted order changes the document — and the exit code is the
  call's. Additive: `FleetAnswer` carries the reply sample's HLC, and
  `Responder::reply_stamped` lets a producer stamp its reply, which is what
  gives a trace its HLC reference (zenoh's timestamping stamps
  publications, not replies).

### `zenkey`

- `selector::all_under(scope)` — `v1/<scope>/**`, the data-class firehose
  of one origin or the fleet, typed (#215).
- `toml_quote` — the TOML basic-string quoting `slice_to_toml` always
  used, public so the draft emitter escapes identically (#225).

### `zenkey-build`

- **`draft = true` is a refusal, not a comment** (#225, RFC 08 §6.1
  v1.34). A registry file may declare `draft = true` in its `[registry]`
  header — the marker an observation-derived draft carries. `checked`
  refuses one with the new `LintKind::Draft` (never forceable, never
  resolved by writing a lock) unless `Config::allow_drafts(true)` admits
  it, in which case its subjects may omit `since` and every draft file
  comes back as a `RegistryWarning`. A draft MUST be `compat = "none"` and
  MUST NOT carry `since` (`Invalid` otherwise).

### `zenctl`

* `timeline`, a new wire verb at the root — see `zenctl/CHANGELOG.md`.
* **`snapshot`** and **`snapshot diff`** — see `zenctl/CHANGELOG.md`.
* **`registry infer`** and `registry lint --allow-drafts` (#225) — see
  `zenctl/CHANGELOG.md`.

### `zengui`

* A `.zsnap` opens from the Replay tab and sits beside the live world
  (no mode entered); the Inspector's History section compares the key's
  newest sample against the snapshot's row, captioned by the snapshot's
  moment and span (#219).

---
- `timeline`, a new wire verb at the root — see `zenctl/CHANGELOG.md`.
- `service call --trace [--for SECS]`, the RPC trace window — see
  `zenctl/CHANGELOG.md`.

## 0.8.0 — what the adopters found (2026-09-06)

**Tagged `0.8.0`** (bare, per the scheme since 0.7.1) on 2026-09-06; the three
library crates published to crates.io the same day.

The week after 0.7.2, two adopters — tcgui and zensight — filed five
findings that were all one shape: the contract could not *say* something,
so no tool could *judge* it, so the application invented a local rule and
the wire drifted. This release is the text first (RFC v1.31, v1.32, v1.33),
the code that enforces it, a third binary, and the two RFC 09 recipes that
had gone undeployed for a year because nobody could write them by hand.

`zenkey` and `zenkey-build` are **breaking** (the slug re-keys; the
framework enums grow); `zenkey-fleet` is breaking (`CheckId` grows,
`InterfaceShow` gains a field, `schemas_for_type` is gone); `zenctl` and
`zengui` gain verbs and rows without moving any. `zenwatch` is new.

### The convention (RFC v1.31 → v1.33)

* **v1.31, the adopters' batch.** [03 §2] the slug is injective — one
  reserved prefix `x-` on both sides of the passthrough boundary, `_xHH`
  escapes with no closing underscore, the decoder stated beside the encoder
  (see the `zenkey` section for the re-keying table). [05 §3.2] a bounded
  reply is an envelope (`items`, `next_cursor`, `partial`, `scanned`,
  `covers_from`), with a value cursor and "partial with no cursor" named a
  contract violation — the issue that asked for it cited a section that did
  not exist. [04 §4, 11 §2, 09 §2] telemetry history as a computed answer
  served by an ordinary host-origin producer.
* **v1.32, the declaration batch.** [08 §2] `kind = counter | gauge | text |
  bool` on a subject, and a per-producer `[budget]`; [04 §1.2] the health
  document MAY carry `self_stats`; [13 §3] both judged on the four poles —
  a producer that publishes no `self_stats` is *unobservable* and says so.
  Errata: 08 §2's `common` row had stopped at v1.25's vocabulary (#425).
* **v1.33, the generators.** [09 §3] the fifth ACL fact — interest is
  evaluated on egress against the responding face's subject, so own-origin
  grants leave a peer-mode publisher publishing to nobody; the shared
  egress-only `interest-prop` row — and the two 09 recipes become tooling.
* **The Docs lane** (#420): `docs.yml` runs the RFC gate when and only when
  prose changes, and the gate now checks that 00-index, CLAUDE.md and
  README.md name the newest ledger version (two of them were at v1.28).

### `zenkey` 0.8.0 — breaking

* **The slug is injective** (#418, RFC 03 §2 v1.31). It was not, twice
  over: the v1.4 escape produced chunks that were themselves legal values,
  so the literal `x_x5f_myns` and the escaped `_myns` shared a key (tcgui#39,
  found slugging Linux device names, where both are legal), and its leading
  marker `x` was also a byte a value could start with, so `x@b` and `@b`
  collapsed to `x_x40_b`. The v1.31 rule reserves **one prefix on both sides
  of the boundary**: a value passes through only when it is charset-legal
  *and* does not start with `x-`; everything else is `x-` plus a body in
  which every byte outside `[a-z0-9]` is `_xHH` (no closing underscore),
  `.` and `-` staying literal except as the last byte, and the empty value
  is `x-_x`. `chunk_unslug` / `Chunk::unslug` is the decoder, shipped beside
  the encoder with a round-trip test as the RFC now requires; it is the left
  inverse on the slug's image and refuses everything else.

  **This re-keys every value that was ever escaped**, and every legal value
  that starts with `x-`. Clean values, IP slugs and ULID slugs are
  byte-identical. The 0.6 → 0.7 move from the `e` sentinel to the `x`
  marker never had a changelog line; this table is the record of all three,
  and `slug_outputs_are_pinned` fails the build the next time a row moves.

  | value | 0.6 | 0.7 | 0.8 |
  |---|---|---|---|
  | `ETH0` | `e_x45__x54__x48_0` | `x_x45__x54__x48_0` | `x-_x45_x54_x480` |
  | `_myns` | `e_myns` | `x_x5f_myns` | `x-_x5fmyns` |
  | `*` | `e_x2a_e` | `x_x2a_x` | `x-_x2a` |
  | `foo@1.service` | `foo_x40_1.service` | `foo_x40_1.service` | `x-foo_x401.service` |
  | `x-foo` | `x-foo` | `x-foo` | `x-x-foo` |
* **The framework vocabulary reaches v1.30** (#425): `CommonState` gains
  `EvidenceRelation`, `CatalogIncident`, `CatalogAck`, `CatalogSilence`,
  `CatalogEdge`; `CommonFamily` gains `EvidenceRelation` (`ALL` is 8). The
  enums stay exhaustive by design, so a consumer's `match` grows.
* `SubjectDecl.kind` (`SubjectKind`), `RegistrySlice.budget` (`BudgetDecl`,
  `TableBudget`) — both round-trip byte for byte when absent.
* `alert::alert_ref` / `parse_alert_ref` (RFC 11 §3.2).

### `zenkey-build` 0.8.0 — breaking

* The five v1.29/v1.30 `common` tokens lint and generate (#425); a registry
  declaring `common = "edge"` no longer fails the consumer's build.
* `kind` is carried into `Subject::kind()`, `AnySubject`, the AsyncAPI
  export and `registry.lock` as an optional sixth column: adding one is
  *stale* (regenerate), changing or removing one is *incompatible*.
  `check_compat_lock` now compares shape columns strictly and metadata
  separately.
* `[budget]` is linted (non-negative, unique table names) and rides
  `REGISTRY_TOML` verbatim — no codegen.

### `zenkey-fleet` 0.12.0 — breaking

* **`CheckId` gains `kind-mismatch` and `budget-exceeded`** (`ALL` is 23).
  The doctor's listen phase now watches the liveliness selectors, so a
  counter reset across an `alive` cycle is not a finding; `--deep` fetches
  each budgeted producer's health documents.
* **`interface show` reports the engine's drift verdict per origin**
  (#410): the describe sweep moved into `bus/describe.rs`; `InterfaceShow`
  gains `drift: Vec<SchemaDrift>`; `schemas_for_type` — which kept the
  first reply per producer and no origin — is removed.
* `CallAnswer::page_signal()` reads the RFC 05 §3.2 envelope (#424).
* For zenwatch, none behind `decode`: `AlertTransition` / `alert_transition`,
  the catalog documents (`EntityDoc`, `AliasDoc`, `EdgeDoc`, `EdgeKind`),
  `attribute` / `entity_of` (impact, depth-capped, containment kinds only),
  `doctor_delta` (moved out of zengui).
* The storage and ACL planners (`plan_storages`, `plan_acl`, their checks
  and explains) with pinned plan shapes.
* `rpc_key` is decode-gated like both of its callers.

### `zenctl` 0.6.0

* **`storage gen`** (#393) and **`acl gen`** (#392): the RFC 09 §2 and §3
  blocks derived from the registry — `lifespan` computed and shown, the
  grant matrix expanded per principal with `interest-prop` on every
  publishing policy — each with `--json5`, `--check` and `--explain`. The
  running ACL is not readable from the zenoh 1.10 admin space, so
  `acl gen --check` reads the router's config file. Details in
  `zenctl/CHANGELOG.md`.
* `interface show --schema` names both hosts of a disagreement (#410);
  `call` says *stopped early* on a partial page and flags a null cursor
  (#424); `topic info` shows `kind`; `doctor` carries the two new checks;
  `registry export --as toml` keeps `[budget]`.

### `zengui` 0.4.0

* The registry-facts line shows a subject's `kind`; the doctor panel's
  run-over-run delta now comes from the engine.

### `zenwatch` 0.1.0 — new

The notifier daemon (#387 — #388, #389, #390): one JSON5 config, N rules
over the engine's closed watchdog vocabulary plus `alerts <SEL>` and
`liveliness-gone <SEL>`, M sinks (ntfy, webhook, exec, smtp; secrets by env
name or file path only), the three states preserved into the sink payload,
`--dry-run`, `check-config`, `test-sink`; `for` duration, dedup, grouping,
repeat, inhibition over the catalog's containment edges, a bounded
persisted ledger that survives a restart; self-publication (`health`,
`firing/{rule_id}`, `doctor`, `introspect`/`describe`, `alive`) so something
can watch the watcher; and a scheduled doctor routing run-over-run deltas.
Ships as a Forgejo release binary beside zenctl and zengui. HTTP rides
reqwest on `rustls-no-provider` with the ring provider zenoh already uses —
no second crypto provider (`cargo tree -i aws-lc-rs` is empty).

### Housekeeping

* The instance runner did not execute a single job on the day this was
  built; every merge carries the local gate list in its PR body, and CI
  runs on `main` when the runner returns.

---

## 0.7.2 — a tombstone is not a value (2026-08-30)

One fix, one crate: `zenkey-fleet` 0.11.1. Nothing else is republished.

* **The doctor no longer judges `Delete` tombstones as payloads**
  (zensight#830). A retirement rides the bus as a `Delete` sample with an
  empty payload (RFC 04 §1.2); `observe_traffic` never looked at
  `SampleView.kind`, so the empty body fell through the encoding sniff to
  CBOR and ciborium's `UnexpectedEof` surfaced as a `payload-undecodable`
  **error** against a correct retire. The alert plane is exactly where
  put-then-retire is routine, so any fleet that clears an alert inside a
  doctor window drew a manufactured error finding. Deletes now skip the
  field-intelligence parse and the decode/validate ladder; the wire facts
  about the publisher — QoS axes, registration, stamping, event rate —
  stay judged, because a tombstone rides the same declared publisher and
  can be wrong in all the same ways. The regression test had to *serve a
  schema* to reproduce the bug: without one the ladder stops at `NoSchema`,
  which is why no fixture ever hit it.

---

## 0.7.1 — what the fleet does not agree about (2026-08-29)

**Tagged `0.7.1`, not `v0.7.1`** — the tag scheme goes bare here (#412); see
the build section below.

A small release four days after a large one, and every item in it is a
correction. Six issues, filed as one audit batch the day after 0.7.0's work
settled, each recording something the code or the RFC got wrong, promised
without delivering, or deferred to work that had since shipped.

Two of them are the same defect on two planes, and the pattern is worth
naming because it will recur: **a fan-in answer that drops the origin that
gave it**. A fleet GET goes to `*/@rpc/<producer>/…`, so N hosts answer;
keep one and you have a report that says a producer is wrong and gives
nobody a host to go and look at — and worse, a producer whose two hosts
disagree collapses to one claim and stops being a finding at all. The
mid-rollout fleet, which is the case these checks exist for, read as
agreeing.

`zenkey-fleet` is breaking. `zenkey` and `zenkey-build` are untouched and
are not republished; their 0.7.0 remains current.

### The engine

* **The describe sweep keeps the origin that answered** (#398). `describe`
  fans in across every host running the producer, and the sweep kept the
  first parseable reply. `SchemaServer` gains `origin`, `schema_drift`
  compares **answers** rather than producers — so one producer on two hosts
  at two hashes is a disagreement it can see — and the finding reads
  `producer@origin (hash)`. `DescribedSchema` is the attributed value, the
  opposite number of `ServedSlice`. *Breaking: `SchemaServer` has a new
  field, `schema_drift` takes a new input type.*
* **The watchdog is a `Sipper`** (#397). `run_watchdog`'s `emit` callback
  was infallible by construction, so a caller that could fail while emitting
  had to stash the error and answer for it after the run. It is now
  `watchdog`, returning a `Straw<WatchdogSummary, Transition, Error>`:
  transitions while it runs, the summary when it stops, the acknowledged
  monitor teardown in between. `sip()` for the sequence, `await` for the
  output — nothing to forget, and a consumer that gives up mid-run still
  gets the teardown. *Breaking: renamed, no callback, returns a `Straw`. New
  dependency `sipper` 0.1, re-exported so consumers need no direct one.*
* **The registry collapse is three-state** (#399). `SliceSet::collapsed()`
  returns `Asked<&[CollapsedProducer]>`: an empty list could not tell
  *asked, and every producer had one origin* from *built from files, which
  have no origin to collapse*. `CollapsedProducer` moves to `report/` —
  it is rendered now, so it is a wire shape. *Breaking: accessor signature,
  module, and the loss of `#[non_exhaustive]` on the move.*

### The explorers

* **`zenctl registry diff` stops printing `agree` about a comparison it made
  against one of several answers** (#399). The diff carries the receipt, the
  row names both hosts and both versions, and a served side that never came
  off the bus says the question was never put rather than printing a silence
  that reads as agreement.
* **Every registry-aware verb says when its answer came from a pick**
  (#399), through a fourth `resolve::notes` sentence emitted from both slice
  loads. Worded to be unmistakable for the existing bus-versus-checkout
  note: this one is the fleet against *itself*.
* **zengui's status strip gains `· N FLEET-SPLIT`** beside `· N DISAGREE`
  (#399). The `Dirs` source gets no such field rather than a zero — files
  have no origin to disagree across, and never asked.
* **`zenctl watchdog` returns a write error where it happens** (#397). The
  stashed `io::Error` and the after-the-run `BrokenPipe` re-check are gone.

### The convention (RFC v1.28)

* **The storage history mode is per volume, not per storage** (#401).
  v1.27 added a `redb` row to 09 §2.1 ahead of the backend, with a status
  note promising to remove it on shipping. `zenoh-backend-redb` #10 and #11
  closed 2026-08-28 — and chose differently, so this is a correction rather
  than a caveat removal: Zenoh asks the *volume* for its capability, and the
  storage manager decides replication and outdated-sample dropping from that
  answer. §2.2's "a misconfiguration a deployment should be told about"
  becomes the startup refusal it is, and the row gains what the capability
  pair does not say — mandatory retention, kept tombstones, `_time`-ranged
  reads.

### The build, and how a release is tagged

Not part of the audit batch — the fleet-uniformity rollout (#412, part of
#407) landed in the same window and ships here.

* **Tags are bare `X.Y.Z` from this release on**, not `vX.Y.Z`. 0.7.1 is the
  first, and there is no retro-tagging: the `v`-prefixed tags up to and
  including `v0.7.0` stay exactly as they are. `release.yml` also gains a
  `workflow_dispatch` that re-releases an existing tag, so a lane that failed
  on a runner rather than on the code no longer needs the tag deleted and
  pushed again.
* **The toolchain is pinned**: `rust-toolchain.toml` at 1.97, `rust-version =
  "1.97"` in `[workspace.package]`, and all eight members inherit it. The
  MSRV a consumer reads and the compiler CI uses are now one number.
* **`cargo deny check` is a CI job**, with `deny.toml` as the single
  supply-chain lint. Its advisory ignores are transitive through zenoh 1.10
  and dated, to be re-checked on every zenoh bump.
* `chacha20` moves 0.10.1 → 0.10.2, off a yanked release.

### Documentation

* **Four forward references that had outlived their issues** (#400, #402).
  Three engine module docs promised a zengui surface "deferred to a later
  window"; all three had landed (#214, #223, #221). `Subject::Key`'s
  deferral to the path arena is answered rather than deferred: arena ids are
  per-flatten and a `Subject` outlives every flatten, so a `PathId` there
  would resolve to a different key than the one clicked.

---

## 0.7.0 — the API we mean to keep (2026-08-25)

**306 commits. Breaking, deliberately, across every crate.** This is the
release where the published surface stops being the surface that happened
and becomes the one that was chosen: the breaking work was gathered into one
window rather than dribbled across four, so a consumer upgrades once.

The convention moves to **RFC v1.26**, which carries the first
wire-observable change since ratification.

### The convention (RFC v1.26)

- **`frame` loses `express`; `alert` keeps it** (04 §3). Traced through the
  transport rather than argued from the labels: `express` forces the current
  batch out, batching engages *only* under back-pressure, so express is a
  no-op on an unsaturated link and spends per-message overhead exactly when
  a `drop` profile is supposed to be shedding. The axis is
  rare-and-must-arrive versus continuous-and-sheddable. `express` is one of
  the four axes `doctor`'s `qos-observed-mismatch` compares, so a `@media`
  publisher not yet rebuilt is *correctly* reported as deviating.
- **The stream control surface is what is actually served** (07 §1.1, 11 §5):
  one `stream/set` carrying a tagged command, not the three keys the prose
  named and nothing ever served. `@rpc/<producer>/stream/report` is newly
  ratified for receiver feedback.
- **Adaptation is receiver-driven** (07 §1.2, normative): a producer MUST NOT
  re-tune a shared tier from one consumer's report.
- **The frame-age clock is named** (07 §1.3): the sample's publisher HLC,
  read as observed skewed latency, negatives shown rather than clamped.
- **Browser consumers** (07 §1.4) and the two consequences the text had made
  inevitable without stating.
- **Retirement covers procedures** (08 §3): `[[deprecated]]` takes a `kind`,
  and `deprecated.lock` a leading kind field. Before this, a procedure
  removed from a `compat = "backward"` registry had **no sanctioned exit at
  all**.
- **The `streams` procedure is profile-local** (11 §5.1), and stays.

### `zenkey`

The typed core: what used to be a `String` and could have been anything is
now a type that could only ever have been what it is.

- `RegistrySlice` carries its vocabularies as types, not strings.
- The producer position is typed, like the origin beside it; position 5 is
  one field because it was always one choice.
- The schema entry is the tagged union it always was.
- An application names its two constants and the compiler checks them.
- One pattern grammar, real error chains (`KeyError` gained variants where a
  string used to carry the reason), and a full API-guideline pass:
  `#[non_exhaustive]` on every parse result, `#[must_use]`, `Display`
  before `to_string`.

### `zenkey-build`

- A lint failure has a **kind** (`Incompatible`, `Vanished`, `Stale`,
  `BadLine`, `Invalid`), so a caller can classify without matching on
  prose, and a warning is a value rather than a line on stderr.
- `[[deprecated]]` and `deprecated.lock` cover procedures (RFC 08 §3).

### `zenkey-fleet`

- **The crate root is the whole supported surface, as it says.** A module
  path is *a* spelling, never the only one.
- **The engine classifies its own failures**: `zenkey_fleet::Error` with a
  `Display`/`source()` convention (Display says *what* failed, `source()`
  says *why*) and `is_unaskable()` for the exit-2 boundary. `anyhow` is gone
  from the crate.
- The check and rung vocabularies are types, in `report/`. Judgements take
  named evidence.
- **Two producers that said nothing are not agreeing**: `schema_drift` read
  two absent hashes as agreement, which is an O4 failure — a `SchemaDrift`
  report with a `DriftVerdict` replaces the bool.
- One timer per window, bounded declarations (every `declare_*` gets a
  deadline), and a bounded observation limit shared with the GUI.
- `Duration` at the boundaries, `f64` seconds in the reports.

### `zenctl`

- **One tree, one flag per concept, one exit contract** — the command-tree
  cut, with its full old→new table in `zenctl/CHANGELOG.md`.
- The exit contract is a type and a value (`exit::Asking`), not four
  spellings of the same `match`.
- `run()` is 107 lines of arms rather than 462 lines of arms *and
  decisions*; all fourteen `#[allow(clippy::too_many_arguments)]` are gone,
  and with them the transposition hazards they were hiding.
- `doctor --transitions` and `watchdog` answer for their primary output
  instead of dropping write errors.

### `zengui`

- Subject slots and pins (#181, #257): a torn Inspector *is* a pin, and one
  bus tick fans out to every slot's recorder — a pin costs a bounded ring,
  never a second subscription.
- Windows: the process owns N of them, and a role has one home.
- Spacing off the 8pt grid by role, gated by `check-spacing.sh`.
- `services::ServiceError` keeps a failure's cause chain across the message
  seam, where `map_err(|e| e.to_string())` used to keep one sentence.
- One `kit::Viewport` for the four virtualized lists; the frame path stops
  re-allocating strings it materialised one line earlier.

---

## 0.6.0 and earlier

See the git history and `zenctl/CHANGELOG.md`. This file starts at 0.7.0
because that is the release where the workspace as a whole became worth
describing in one place — 306 commits is more than a tag message can hold.
