# zenkey-fleet

The fleet engine for [zk2](https://git.marcpardo.eu/marcpardo/zenkey) Zenoh tooling —
the shared core of the zk2 explorers (`zenctl`, `zengui` and the `zenwatch`
notifier), in five layers:

```text
  bus/     holds a session      →  observations
  model/   holds values         →  meaning
  judge/   holds meaning        →  verdicts
  report/  the serialized shapes every layer above hands out
  tape/    traffic as a thing: captured, replayed, manufactured, timed
```

Placing a module is one question in order: does it need a session (`bus/`),
can it answer from values already in hand (`model/`), does it say whether
something is *wrong* (`judge/`), does it turn a stream into a recording or
back (`tape/`)? A new serde-pinned struct is not a module question at all —
it goes to `report/`, by the rule that module's docs state.

It reads a deployment through the zk2 runtime (`zenkey` 0.33) and its
session-free model (`zenkey-model`): presence from instance and interface
tokens, descriptors, contract bundles retrieved by fingerprint, and every
payload rendered through the contract that declares it. **`main` is the zk2
line**: v1's engine — the registry slice sets, RFC 08 §6 introspection, the
v1 roster, the schema-aware decode seam and its codec features, the v1 judges
and the profile-backed features — left at FJ9 (#612) and lives on the `v1`
branch, released as `zenkey-fleet` 0.18.x. Every frontend on `main` runs on
this crate since #614 (zenwatch at FL3, zengui at FL11b); none links the v1
engine.

## Starting

An application does not start here: it writes a contract, generates its
typed module with [`zenkey-build`](https://crates.io/crates/zenkey-build)
in `build.rs`, and brings a service up with `zenkey::ServiceBuilder::new`
([`zenkey`'s README](https://crates.io/crates/zenkey) has the example).
This crate is for a tool that reads a deployment it does not own: open a
session (`bus::session`), read presence and the contracts, and render or
judge what the bus carries, as `zenctl`, `zengui` and `zenwatch` do.

## `bus/` — everything holding a session

Two kinds of session (decided 2026-10-08). A **resolved** reader opens its
session **in** the deployment's namespace, as the deployment's own consumers
do; a **raw** observer runs in **no** namespace and sees the wire as it
really is, full keys included — which is what lets it spot a key outside the
deployment.

- **`presence`** — spec §8.1: liveliness reads (one place, flagging a read
  that ran to its timeout as possibly incomplete), and zk2's services from
  their tokens and descriptors.
- **`contracts`** — spec §8.4: bundles by `(iface, fingerprint)`, verified,
  cached, handed out as revisions; a revision held offline is never
  retrieved.
- **`consume`** / **`operation`** — reading through a contract with the
  runtime's `Consumer` (current state, S4; subscriptions; an archive's
  last-known state), and calling an operation with its `Client` at one
  address or its `Fleet` over a selection.
- **`lens`** — what a raw observer resolves its keys through: one presence
  read in the namespace, every instance's descriptor, every revision they
  name.
- **`query`** — the RFC 05 §2.1 fan-in discipline (`fleet_get`: target `All`,
  consolidation `None`, attribution by the reply's own key), in exactly one
  place. Answers carry zenoh's refcounted `ZBytes` — no per-reply copies.
- **`write`** — the one way an explorer writes a foreign key: a declared
  `Publication` on `WireQos` axes (`priority/congestion/reliability[+express]`),
  with `retire` its tombstone. There is deliberately no bare-put and no
  bare-delete helper. `check_retire` refuses a wildcard outright and prices a
  concrete tombstone as the operator's act (`--i-know`).
- **`monitor`** — `Monitor`: subscription multiplexing + liveliness watching
  into a bounded broadcast of events. Overflow surfaces as an explicit
  `Dropped(n)`; render loops pull the immutable `KeyTreeSnapshot` on the
  stats tick, so a hot bus cannot melt a UI.
- **`admin`** — raw `@/**` admin-space access: routers, the mesh graph, the
  storages they run. Plus `session`, `serve`, `scout`, `seed` (a late
  joiner's, merged by `zenkey_model::seed`) and `stall` (a window's reader
  watching its own transports and a ticker, core §2.7 0.27).

## `model/` — meaning, without a session

- **`lens`** / **`render`** / **`target`** — a raw key resolved through the
  namespace, presence and the contracts in hand, to a zk2 address and
  resource or the rung where resolution stopped; a sample rendered through
  its contract (spec §7.2), or structurally (`structural`) when none is in
  hand; and what a resolved verb aims at, settled before a session opens.
- **`catalog`** — who provides which interface at which revision, who
  requires it, and what each revision's contract says.
- **`acl`** — zk2's access control (spec §11, #612 FJ7): an enrollment and
  the contracts in, a router's `access_control` block out (`plan_acl`), in
  either posture and with a constrained face; `check_acl` against a router's
  config file, `explain_acl` per direction, `to_json5` for zenohd.
- **`storage`** — the RFC 09 §2 storage planner: a deployment file of
  selectors in, the `storage_manager` block out, every derived number shown.
- **`stats` / `tree`** — per-key rate/byte counters (EWMA, SourceInfo gap
  counting) and the chunk-grouped snapshot they build.
- **`bounded` / `retain` / `examples`** — the three mechanisms every
  long-running projection shares: the O6 ceiling with its eviction ledger,
  the retention budget, and "up to N examples, and the count of what they
  stand for". Plus `compat`, `diff`, `snapshot`, `snapshot_diff`,
  `timeline`, `jsonschema` and `namespace`.

## `judge/` — verdicts

`doctor` (zk2's: a deployment against the core, 37 checks, each a
verdict in the judgement shape, #612 FJ6) and its `doctor_delta`, `expect`,
`probe`, `field`, `condition` (the watchdog), and `common` — the caps on how
many offenders a report names.

## `report/` — every serialized contract

One rule, stated in full at the top of the module: **every serde-pinned wire
shape lives here, split by domain, with its pinned-shape test beside it; a
type the wire never sees stays in the module that computes it.** The domain
files are private and re-exported flat, so every shape is spelled
`zenkey_fleet::report::Thing` and the split can be re-cut without a call site
moving.

## `tape/` — traffic as a thing

`record` (`.zrec` capture and replay, normative for the format; version 4
carries each row's QoS axes, and in its header the catalog, the revisions
and their bundles), `ingest` (the row dialect it is made of),
`snapshot` (`.zsnap`), `trigger` (armed capture), `generate`, `mock` and
`synth` (contract-driven mock owners, marked synthetic), `bench`.

---

A raw observer's session is deliberately **un-namespaced** (RFC 09 §5): it
sees the wire as it really is. Do not "fix" that.

Explorer *configuration* — named connection contexts, `~/.config`, the
completion cache — is not here; it lives in `zenkey-explorer-config`, so a
library consumer of this crate does not pay for `dirs` and `toml`.

## Changes since 0.32

- **Breaking, source:** `report::DownsamplingRuleDoc` gains `keep_last`
  ([#1332](https://git.marcpardo.eu/marcpardo/zenkey/issues/1332)). The re-exported `link::Binding`, `link::Rule` and `link::Code` gain
  too: `zenkey-model`'s README lists them.
- **A generated block may keep a slowed key's last value** (link.v2 0.49,
  [#1332](https://git.marcpardo.eu/marcpardo/zenkey/issues/1332)):
  - `acl_plan_json5` writes `keep_last: true` on the rule of each `limit`
    entry that states it, and a comment on the item. Any other block is
    byte-equal.
  - `check_acl` compares the option, and `check_face` reports a rule that
    names it under a zenoh without it.
  - A router's file with a rule that names `keep_last` is read as data under
    every binding (`report::ConfigRead::of_file`).
- **`check conform` listens to each resource for the whole window**
  ([#1317](https://git.marcpardo.eu/marcpardo/zenkey/issues/1317)). `ConformSpec::window` opens once every subscription stands,
  where it opened before the first was declared. A run lasts longer by the
  time the declarations take.
- **Words and rules are read from the contract's `[annotations]`** (core
  0.137, [#1248](https://git.marcpardo.eu/marcpardo/zenkey/issues/1248)). A bundle that holds them on a resource, as 0.32 wrote
  them, reads as one with no table: its words show as numbers.

## Changes since 0.31

- **Breaking, source:**
  - `model::config::V2Target` holds the runtime's `Revision`: its `contract`,
    `interface`, `ttl`, `record_key` and `horizon` are read at `.revision`.
    `model::alarms::V2Revision` is `zenkey::alarms::v2::Revision`
    ([#1270](https://git.marcpardo.eu/marcpardo/zenkey/issues/1270)).
  - `HealthSpec::status_horizon` is gone: `HealthObservation::status_horizon`
    asks it of a service, and may have none. `HealthObservation::revisions` is
    a new field, and `ServiceReading::horizon` and `within` take an `Option`
    ([#1316](https://git.marcpardo.eu/marcpardo/zenkey/issues/1316)).
  - The report's `FaceBlock::far` is a `link::Far` ([#1282](https://git.marcpardo.eu/marcpardo/zenkey/issues/1282)).
  - **New public fields:** `Enrollment::revoked` ([#1283](https://git.marcpardo.eu/marcpardo/zenkey/issues/1283)),
    `Deployment::namespace` ([#1275](https://git.marcpardo.eu/marcpardo/zenkey/issues/1275)), `RouterConfig::region_name`
    ([#1269](https://git.marcpardo.eu/marcpardo/zenkey/issues/1269)), and `AlarmsReport::puts_late`, `puts_untimed` and
    `SlotSample::stamp` ([#1217](https://git.marcpardo.eu/marcpardo/zenkey/issues/1217)).
  - **New variants:** `AclFindingKind::RegionNameDiffers` ([#1269](https://git.marcpardo.eu/marcpardo/zenkey/issues/1269)),
    `AclGrantKind::DenyRevoked` and `AclWarningKind::RevokedStillMatched`
    ([#1283](https://git.marcpardo.eu/marcpardo/zenkey/issues/1283)).
- **`plan_acl`** denies a revoked certificate everything ([#1283](https://git.marcpardo.eu/marcpardo/zenkey/issues/1283)), plans
  link.v2 0.43 to 0.48's faces, and spells a face's `adv` deny
  `**/@adv/**` ([#1268](https://git.marcpardo.eu/marcpardo/zenkey/issues/1268)). `model::acl::into_json5` writes a plan into a
  router's own file ([#1276](https://git.marcpardo.eu/marcpardo/zenkey/issues/1276)).
- **A face's `[transport]`** is a session's only where its own link is on the
  face ([#1265](https://git.marcpardo.eu/marcpardo/zenkey/issues/1265)).
- **The alarms' reader** counts a put that crossed late, or with no time, and
  takes none as a confirmation ([#1217](https://git.marcpardo.eu/marcpardo/zenkey/issues/1217)).
- **A health reading** judges each status at the horizon of the revision its
  service names, held or retrieved ([#1316](https://git.marcpardo.eu/marcpardo/zenkey/issues/1316)).

## Changes since 0.30

- **The flap lint reads no loss where the medium repairs** (link.v2 0.41
  §2.16, [#1259](https://git.marcpardo.eu/marcpardo/zenkey/issues/1259)): a face with `arq = true` draws
  `keep_alive_flaps` only at a `keep_alive` of 1. What `plan_acl` writes
  does not change.
- **A refused policy's refusal cites the text its file asks for**
  ([#1258](https://git.marcpardo.eu/marcpardo/zenkey/issues/1258)): `link.v2 §2.1` for a link.v2 file, where it said
  `link.v1` for every one.

## Changes since 0.29

- **`zk` is denied by its widest spelling** (link.v2 0.39 §2.6,
  [#1193](https://git.marcpardo.eu/marcpardo/zenkey/issues/1193)). A deny holds a query only when it includes the
  query's key expression. `zk2/**/@zk/**` does not include `**/@zk/**`,
  so such a query crossed a face, was served, and only its replies were
  denied. On every face but a device face, `plan_acl` now writes the
  `zk` rule as `**/@zk/**`, and a trunk's reversed denies follow. A
  device face keeps its carve.
  - **Breaking, in what a plan holds:** every block with a non-device
    face changes. Regenerate each block.
  - §2.18 answers the issue's other two items: calls are denied by
    address, and a far end gets no `access_control` of its own from a
    plan.
- **A `south-region` face plans its far owners** (link.v2 0.40,
  [#1230](https://git.marcpardo.eu/marcpardo/zenkey/issues/1230)). The plan's south-region `attach` carries `owners`,
  and every exposure rule reads them as devices. The far principal's
  enrollment lists each among its services, or core §11.2 denies their
  writes.
  - **Breaking, in the plan's types:** `AttachPlan::SouthRegion` gained
    `owners` (`zenkey-model`), and is not `#[non_exhaustive]`. A match
    that names its fields needs `owners` or `..`.

## Changes since 0.28

- **Under `allow`, a queryable is not declared toward a principal that
  may not query it** (core 0.126 §11.2,
  [#1249](https://git.marcpardo.eu/marcpardo/zenkey/issues/1249)).
  `plan_acl`'s `deny-receive:<principal>` holds `declare_queryable`
  beside `put`, `delete`, `reply` and `liveliness_token`.
  - Where a principal may read no state of an interface, `deny-read` and
    `deny-receive` also hold the interface's `state/**`, or `@state/**`:
    an owner serves its states from one queryable over the subtree, which
    is in no deny of one state's key.
  - **Breaking, in what a plan holds:** every `allow` plan with a
    complement changes. Regenerate each block. A `deny` plan is the same.
  - On a link between two routers the key's name still crosses (core
    §11.3).

## Changes since 0.27

- **The configuration model reads enum, fixed-point and text parameters**
  (`config.v2` 0.7 and 0.8,
  [#1235](https://git.marcpardo.eu/marcpardo/zenkey/issues/1235),
  [#1236](https://git.marcpardo.eu/marcpardo/zenkey/issues/1236)). A set
  of an enum is one of its names, and a text past its bound is refused
  before anything is sent. A sensitive text's length is not said.
- **The tape's synthesiser writes a `text` field** of a packed type
  (core 0.124).

## Changes since 0.26

- **`acl gen` plans what `link.v2` 0.34 to 0.38 added**
  (`zenkey-model`'s README has each rule):
  - a link router's `[trunk]`: a subject `trunk` and a policy `trunk`
    that holds the face's denies with their flows reversed, and
    `region_name` for a router a far one holds south
    (`AclPlan::region_name`);
  - `refuse_calls`: one deny of the calls that arrive across a face, and
    `refuse_calls_out` (0.43) one of those that would leave over it;
  - a face with several far principals (0.46): its denies in each one's
    policy, and a refusal of an entry whose owner the enrollment gives to
    another. **Breaking:** `FaceBlock::far` is a `link::Far`;
  - a face's `local` (0.44): the deployment's own keys, denied and slowed
    as the router routes them, never under the namespace, so that
    `check face` finds the router that runs them clean;
  - `acl gen --check` and `check face` under a `link.v2` 0.45 policy
    report a router that does not name the region its plan names
    (`AclFindingKind::RegionNameDiffers`), and a `gateway.south` in the
    file of a router whose plan has none. A south filter's `interfaces`,
    `zids` and `negated` are read too, and a subregion with no filter.
    `RouterConfig` gains `region_name`;
  - `zm-1.10.2-r3` as a binding of its own;
  - the warning `clocks_unstated`;
  - **Breaking:** `AclPlan` and `RouterConfig` gain `region_name`,
    `AclFindingKind` gains `RegionNameDiffers`, and the plan types
    `AclPlan` carries from `zenkey-model` gain fields and variants.

  `link_says` has a sentence for each new code.
- **The alarms' reader reads a heartbeat's time across a face that gave
  its word** ([#1217](https://git.marcpardo.eu/marcpardo/zenkey/issues/1217);
  `link.v2` §2.22, `freshness.v2` §2.5). `AlarmSpec::clocks_agree` is the
  face's word and `AlarmSpec::clock_unknown` the operator's. With the
  word, a heartbeat behind the host's clock by more than the alarms' ttl
  plus 500 ms confirms nothing, establishes no window, and is counted
  (`AlarmBook::heartbeats_late`, `report::AlarmsReport::heartbeats_late`,
  left out of the JSON at zero), an alarms.v1 owner's and an alarms.v2
  owner's alike. The session-free book takes the clock
  through `AlarmBook::heartbeat_across` and `owner_heartbeat_across`;
  `heartbeat` and `owner_heartbeat` read no time, as before.
  - `WatchReads::clock_unknown` hands the operator's word to the
    consumer behind `watch_resource_across`.
  - **Breaking:** `AlarmSpec`, `AlarmBookSpec`, `WatchReads` and
    `AlarmsReport` struct literals need the new fields.
  - Not done: a put with no time across such a face is still a
    confirmation to the alarms' reader.

## Changes since 0.25

- **`FaceCheck` carries the name the policy spells**
  ([#1208](https://git.marcpardo.eu/marcpardo/zenkey/issues/1208)), as
  `AclPlan` has since 0.25 (#1204): `report::FaceCheck::binding_name`,
  `zm-1.10.2-r2` where `binding` is `zm-1.10.2-r1`'s. The report's JSON
  leaves it out. zenctl's words name it.
  - **Breaking:** a `FaceCheck` struct literal needs `binding_name`.

- **A watch says what arrived late** (`freshness.v1` 0.7 §2.5,
  [#1213](https://git.marcpardo.eu/marcpardo/zenkey/issues/1213)). Across a face whose policy states `clocks_agree =
  true`, a sample or a heartbeat whose time is behind this reader's
  clock by more than its horizon and the delta confirms nothing.
  `report::WatchSample::late` and `report::WatchConfirmation::late` mark
  it, each left out of the JSON when false. `Watch::late` and
  `Watch::read_untrusted` are the counts, and `report::WatchSummary`
  carries both, present at zero.
  - **Breaking:** a `WatchSample` or `WatchConfirmation` struct literal
    needs `late`, and a `WatchSummary` one `late` and `read_untrusted`.

- **A call can state a deadline** (core 0.122, O8,
  [#1212](https://git.marcpardo.eu/marcpardo/zenkey/issues/1212)). `OperationCall::expiry` is the caller's own, beside what
  an operation's `expires_ms` has every call state.
  `report::contract::ResourceBody::Operation` gains `expires_ms`, left
  out of the JSON where the operation declares none. An owner's
  `expired` is a refusal like any other, exit 1.
  - **Breaking:** an `OperationCall` struct literal needs `expiry`, and a
    `ResourceBody::Operation` one `expires_ms`.

## Changes since 0.24

- **The block `acl gen` writes names the binding the policy names**
  ([#1204](https://git.marcpardo.eu/marcpardo/zenkey/issues/1204)). Over a
  policy naming `zm-1.10.2-r2` its transport block's comment said
  "binding zm-1.10.2-r1", the binding `r2` reads as. It now says `r2`,
  from `report::AclPlan::binding_name`, which the report's JSON leaves
  out: its `binding` stays the binding's own name. Nothing else in the
  block changes.
  - **Breaking:** an `AclPlan` struct literal needs `binding_name`.

## Changes since 0.23

- **`check conform` dates a state under the owner's catalog**
  ([#1192](https://git.marcpardo.eu/marcpardo/zenkey/issues/1192)). Its GET of each state read the answer's time
  from epoch 0, so under a catalog with an epoch (2026-01-01, say) every
  state not put during the check's window was found stale. It now dates
  the answer under the catalog the owner states, as every other reader
  here does.
- **A state's confirmation under a catalog the reader lacks is undated.**
  Where the owner's epoch is unknown or ambiguous,
  `bus::consume::get_state_answer_in` gives a confirmation no time, where
  it counted one from 0, as the alarms and health readers already did
  (core §8.6).
- **`model::acl` plans a face the near router opens with a user under
  `allow`** (`link.v2` 0.32 §2.5): with `--default-permission allow` the
  plan is drawn, with the warning `near_opens_unauthenticated`, where
  0.23 refused it. Under `deny` it is refused, as before.

## Changes since 0.22

- **The wire breaks 0.22's, as the runtime's does:** a 0.22 tool refuses
  a 0.23 owner's descriptor that states no `minor` (core 0.107), and
  reads no compact one (core 0.120,
  [#980](https://git.marcpardo.eu/marcpardo/zenkey/issues/980)'s C5).
  Move the tools before the owners. Every reader here reads both forms:
  a compact descriptor through the catalogs it was given and each
  revision it names, held or retrieved, and never guessed; the standard
  revisions `zenkey` embeds are every reader's own (`model::standard`),
  so a first-hop owner, which holds no bundle, reads without them given
  (core §8.4). One not read is
  `report::presence::DescriptorAnswer::Unread` and
  `model::catalog::DescriptorRead::Unread`, with why (`unknown_catalog`,
  `unknown_revision`), and the read is not complete.
- **The readers' transport by their routers' binding**
  ([#1011](https://git.marcpardo.eu/marcpardo/zenkey/issues/1011)):
  `ConformSpec`, `AlarmSpec`, `BookSpec`, `TelemetrySpec`, `TimingSpec`
  and `ArbitrationSpec` hold `routers: budget::Routers` in place of
  `lease` and `wait_before_close`, and `WatchdogSpec` and `TriggerSpec`
  gain `routers`. `--binding` names it on the tools, `zenoh-1.10.2`
  among the bindings
  ([#1165](https://git.marcpardo.eu/marcpardo/zenkey/issues/1165)).
- **The owner heartbeat, read**
  ([#1110](https://git.marcpardo.eu/marcpardo/zenkey/issues/1110),
  observer 0.34): a watch reads each group (`WatchConfirmation::group`),
  `tape::generate` writes one (`GenSpec::owner_heartbeat`), and the
  plans weigh it (`report::acl::ServiceSpec::owner_heartbeat`;
  `owner_heartbeat_denied` behind a `link.v1` face, #1145).
  `FaceCheck` gains `warnings`, `face_warnings` and `refusals`.
- **The catalog in more readers:** `TelemetrySpec`, `TimingSpec`,
  `ArbitrationSpec`, `DesiredSpec` and `RedundancySpec` gain `catalogs`;
  `bus::consume::watch_across` (`watch_resource_across`) takes the
  `&Catalogs` and a `WatchReads { far, across_face, timeout }`
  ([#1146](https://git.marcpardo.eu/marcpardo/zenkey/issues/1146));
  `get_config_records` and `observe_why` take the `&Catalogs` too, and
  `bus::presence::describe_where` what it describes through.
- **Four profiles' second majors, read beside the first:** `health.v2`
  (`HealthSpec::contracts`, `HealthGet::v2`, `HealthWindow::{heard_v2,
  status_v2}`, `ServiceReading::horizon`, and each health row's `word`),
  `alarms.v2` (`AlarmSpec::{contracts, face_major}`, `BookSpec::face_major`,
  and each alarm row's `profile`, `slot`, `words` and `record`),
  `desired.v2` (`report::desired::DesiredCurrentState::{Unstamped,
  Entry, Tombstone, NoEntry}`, and each desired row's `profile`) and
  `redundancy.v2` (`RedundancyRow::majors`, `Governed::majors`;
  `judge::redundancy::row` takes each instance's run).
- **Grown or changed, and what to write instead:**
  - a report or spec struct written field by field needs its new
    members, above, and `ConformSpec::first_hop` (the face policy's word
    that the owner is on a first hop, so `contract-served` asks it no
    bundle, core §8.4);
  - `TelemetrySpec` is no longer `Copy`, and `bus::health::ServiceHeard`
    gains private fields, so no literal builds it;
  - `TimingBook::seed` and `owed_read`, and `ViewBook::sample` and `read`,
    take one argument more; `ViewBook::described` is gone.
- **Unchanged:** `.zrec` stays at version 4, and the doctor at its 37
  checks.
- **A watch across a face is repaired as the runtime's is** (core 0.121 §8.5, [#1185](https://git.marcpardo.eu/marcpardo/zenkey/issues/1185)): `Monitor::repaired()` counts the repair subscriptions.

## What 0.33 does not promise

zk2c, the bandwidth-first wire (epic [#975](https://git.marcpardo.eu/marcpardo/zenkey/issues/975)), is built, and its epic is
open. No part of the wire is declared stable yet. These may still change,
and a 0.34 may break them:

- **The texts no second implementation has read cold** ([#1337](https://git.marcpardo.eu/marcpardo/zenkey/issues/1337)). zk2py
  last read them on 2026-11-28, at core 0.119, observer 0.38, link.v2 0.29
  and freshness.v2 0.14. What they say since is the reference's reading
  alone, and a round may amend it: the compact descriptor and the archive's
  compact attachment, the repair subscription, a packed text, a contract's
  own annotations, and link.v2's later rules.
- **What the readers decode, and how the plans are drawn,** move with the
  texts above.
- **The authoring format** and the canonical form a fingerprint is taken
  over, which the lens and the contract retrieval read. A contract that
  lints under 0.33 may need editing under 0.34, and its fingerprint may
  change.

A 0.33.x patch release changes none of them. The rules are the spec's
([`spec/core.md`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/spec/core.md),
its version in its header), and a release implements the spec as it
stood when it was cut.

## Which zenoh

As `zenkey`: your workspace's own, and on a `tls/` link a patched one
([its README](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/zenkey/README.md#which-zenoh)).

## Zenoh's unstable API

This crate takes `zenoh` 1.10 with its `unstable` feature, as `zenkey`
does (its README lists what the runtime opts into, and why). A tool
reads more of a session than an owner does, and the fleet's library
code opts into these, each where `spec/observer.md` names it:

| Unstable in zenoh 1.10.1 and 1.10.2 | Where | Why |
|---|---|---|
| `Reply::replier_id` | `bus::admin`, `tape::snapshot` | Which node sent an admin-space answer, whatever key it is on: S4's check against the admin space verifies an answer by it (observer §4.2). |
| `SessionInfo::transport_events_listener`, `TransportEventsListener` | `bus::stall` | A window's reader watching its own receive path: a router that gave up on it closes its transport (core §2.7, observer §5.2). |
| `Sample::source_info`, `SourceInfo::source_id`, `SourceInfo::source_sn` | `bus::monitor` | The publishing entity and its sample number, where a sample carries them, for the monitor's gap count and a recording's source (zenoh 1.10.1 and 1.10.2 deliver none to a subscriber, and the tools say so). |
| `Sample::reliability`, `PublicationBuilder::reliability` | `bus::monitor`, `bus::write` | A sample's QoS axes, as a `.zrec` row records them, and a foreign key written on the axes it is asked for. |
| `Config::from_file` of a `.toml` file | `bus::session` | zenoh reads a TOML config file only under `unstable`, and a tool's `--zenoh-config` may be one. |

It names no `zenoh-ext` item: its tests use `AdvancedPublisher`, a
dev-dependency.

## Documentation

- [`docs/zk2/`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/docs/zk2/README.md):
  the design record, and the
  [tooling guide](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/docs/zk2/tooling-guide.md),
  how the reference tools meet the observer rules
  ([`spec/observer.md`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/spec/observer.md)).
- Issues: [git.marcpardo.eu/marcpardo/zenkey](https://git.marcpardo.eu/marcpardo/zenkey/issues).
  The GitHub repository is a mirror.

zenkey-fleet 0.18.x on crates.io is v1's engine, maintained on the `v1`
branch. Apache-2.0.
