# Moving from v1 to zk2

This note is for a team that runs keyspace-v2 v1 (zenkey 0.11.x, the RFCs
at v1.50) and is weighing zk2. It maps what v1 had onto what zk2 has, says
what a port involves and what zk2 does not have yet, and takes the three
adopters one by one. Issue #614 owes it.

It is not normative. The rules are [`spec/core.md`](../../spec/core.md),
cited "core §n", and the profiles in
[`spec/profiles/`](../../spec/profiles/README.md). The design and its
reasons are [`architecture.md`](architecture.md), cited "r4 §n" (r4 keeps
r3's section numbers).

## 1. Who this is for, and the two lines

You run v1 if your application keeps a `registry/` of TOML or KDL files,
calls v1's `zenkey_build` from its build script, and declares an
`AppProfile` static. Two lines live in this repository now:

| | The v1 line | The zk2 line |
|---|---|---|
| Branch | `v1` | `main` |
| Rules | [`rfcs/`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/v1/rfcs), frozen at v1.50: errata only | [`spec/core.md`](../../spec/core.md), its version in its header, and the profiles of [the index](../../spec/profiles/README.md#index) |
| Libraries | `zenkey` and `zenkey-build` 0.11.x, `zenkey-fleet` 0.18.x, on crates.io | `zenkey`, `zenkey-build`, `zenkey-fleet` and the new `zenkey-model`, on crates.io at one version, from 0.20.0 on. [`CHANGELOG.md`](../../CHANGELOG.md) opens with the latest. |
| Tools | zenctl, zengui and zenwatch, released as 0.14.x | the same three, ported, in every release from 0.23.0 on |
| Also | v1's sources and the `fixture-tests` corpus | a second implementation of the spec, [`impl/python/`](../../impl/python/README.md) |

- **One line per consumer.** zk2 reuses the crate names. On crates.io,
  `zenkey = "0.11"` is v1, and 0.20 and later are zk2. A finished port links
  one line. While a port is under way, Cargo's `package =` rename can hold
  both: zengui ported pane by pane beside
  `zenkey-fleet-v1 = { package = "zenkey-fleet", version = "=0.18.0" }`,
  and removed it once nothing read it (`CLAUDE.md`, the FL decisions).
- **v1 stays maintained.** Fixes land on the `v1` branch and ship as
  0.14.N tags. A production source build tracks `--branch v1`, or pins the
  latest tag ([`README.md`](README.md), "v1").
- **Both lines share a bus.** `v1/…` keys and `zk2/…` keys never match each
  other's selectors (core §1.7), so v1 and zk2 services can run side by side
  while a port moves. zk2's tools show a v1 key as a foreign key, `not zk2`,
  with no v1 overlay.

## 2. The concept map

| Before (v1) | Now (zk2) | Where |
|---|---|---|
| `<base>/v1/<origin>/<class>/<producer>/<subject…>` (RFC 03 §1) | `[<namespace>/]zk2/<system>/<service>/<iface>.v<major>/<kind>/<resource…>`. Positions 1–5 have fixed arity, so `zk2/*/*/*/state/**` is exact, and "every provider of X" is the interface chunk. | core §1.1, §1.3 |
| `<base>`, the session namespace | Unchanged: the namespace, added on egress and stripped on ingress. Keys are base-relative. | core §1.6 |
| Classes `telemetry`, `state`, `events`; planes `@rpc`, `@media`, `@blob` | Kind tokens `stream`, `state` and `events`, and the verbatim `@stream`, `@state` and `@op`, which no ambient selector reaches. A profile's verbatim kind, such as `@blob`, is reserved and refused for now. | core §1.2, §1.3 |
| An origin: a host (`h-<12hex>`) or a service origin (`@catalog`, `@desired`) | An address, `<system>/<service>`, plus an instance id per run, which is the continuity epoch. A service origin becomes a plain system: `fleet/catalog`. | core §1.5; [zensight](../../examples/zk2/zensight/README.md), "Shape" |
| A producer and its subjects; a device as a key chunk | A service that implements interfaces. Resources are templates with typed `{param}` and rest `{param...}` chunks. A device becomes a service of its own (device-as-service), or a template parameter. | core §1.5, §2.2 |
| The registry (RFC 08 §2), its slices, and `deprecated.lock` | Contracts in the [authoring format](../../examples/zk2/README.md), one file per interface major. Each has a canonical form, whose sha256 is its fingerprint, and ships as a bundle. Published bundles go in an append-only `.history`. Revisions inside a major are FULL_TRANSITIVE compatible, and a resource can be marked `deprecated`. | core §9; [`examples/zk2/README.md`](../../examples/zk2/README.md) |
| `AppProfile` and its salt, one per application (RFC 06 §1) | `hostid.v1`: one salt for every application, `zk2-hostid-v1`. A system is minted only when the configuration asks for one (`address = "@hostid.v1/<service>"`). The construction is v1's, but the salt is not, so every minted name changes. | hostid.v1 §2.1–§2.3, Appendix A |
| Five named QoS profiles: `sampled`, `refreshed`, `transition`, `alert`, `frame` (RFC 04 §3) | Four wire axes on each resource (`reliability`, `congestion`, `priority`, `express`), with defaults per kind. They are fingerprinted, and the generated writer applies them. | core §2.4 |
| `ttl_s` required on every state subject | `freshness.ttl_s`, optional, on streams too. A re-put is a mutation with a fresh stamp. | freshness.v1 §2.3, §2.4, Appendix A |
| `cardinality`, judged by tools | `cardinality` is required on every templated resource. The population budget is core, and the runtime refuses a new member past the bound. | core §2.2, §2.7 |
| The framework state set (`common = "…"`, RFC 04 §1.4): health, alerts, evidence | Profiles' standard contracts, `health.v1`'s among them, and the application's own interfaces, found through descriptors. A deployment may leave them tokenless. | core §8.1; health.v1 Appendix A |
| `@rpc` procedures and `error/*` replies (RFC 05) | Operations on `@op`, under rules O1–O8: a concrete, `complete` queryable, and fan-out only where `fanout = "allowed"` (the default is forbidden; v1's reads defaulted to allowed). Failures carry the error envelope, whose `unavailable` names its cause: `build`, `config` or `capability`. A read that returns a document becomes state. | core §5; [tcgui](../../examples/zk2/tcgui/README.md), "Decisions recorded here" |
| Configuration (RFC 05 §5.1) | [`config.v1`](../../spec/profiles/config/v1.md) (#768), and [`config.v2`](../../spec/profiles/config/v2.md) (#985) on a smaller wire. zenoh-modem's binding was their reference. | [`config.v1-binding.md`](../../examples/zk2/zenoh-modem/config.v1-binding.md) |
| A storage on `state/**` as the late joiner's seed (RFC 04 §3.5) | The owner answers, with S4's GET (target `All`, consolidation `Latest`). A deployment MUST NOT run a storage that answers on an owner's `state/**` or `@state/**` keys. A late joiner subscribes first, then GETs, and merges by the owner's stamp. Last-known state comes from an `archive.v1`, read explicitly and never shown as current. Union storages on `events/**` stay. | core §4.2, §4.4, §2.6 |
| `alive` tokens (RFC 04 §5), the `sensor` document, and the roster built from them and `@catalog` | An instance token for every instance, pure consumers included, and an interface token per interface it exposes something of. The descriptor lists exposure, capabilities, bindings and profiles. Bring-up follows a fixed order, so alive means callable. | core §3.3, §8.1, §8.2 |
| `introspect` and `describe` (RFC 08 §6, §7) | The descriptor, and each contract's bundle, retrieved by fingerprint and verified by its hash. | core §3.3, §8.4 |
| Registration (`registered`, `unregistered`, no slice) and a three-pole payload verdict (RFC 13 §3) | Identity rungs, from the namespace and the key's form through provider, revision, contract and resource to the decode. Conformance has four poles: valid, invalid, undecodable, not checked. | [`tooling-guide.md`](tooling-guide.md) §3, §6 |
| Two publishers MUST NOT share a subject (RFC 03 §1.5), but a tool wrote any key: `zenctl pub` and `retire` did | P3: a key is written only by the service whose address prefixes it. Data reaches a component through roles bound to providers (R1–R7). The tools refuse to write a zk2 key. | core §6, §3.2; r4 §2 |

## 3. What a port involves

1. **Write the contracts from the registry.**
   - One file per interface major. Split by what a consumer binds
     separately: tcgui's one `tc.toml` became three interfaces.
   - Mutations stay operations, and their request types drop fields that
     repeat a template parameter (lint W102). Reads that return a document
     become state.
   - `introspect`, `describe` and `sensor` are deleted: the descriptor and
     the bundle replace them.
   - Pick a schema kind. JSON Schema, Rust-first, means schemars output,
     committed (tcgui, zenwatch). Protobuf is the walkthrough's choice.
   - Check and publish with the contract CI, the `zk2` binary in
     `zenkey-model`. Its exits are 0, 1 and 2, as zenctl's.

     ```bash
     cargo run -p zenkey-model --bin zk2 -- contract lint contracts/*.toml
     cargo run -p zenkey-model --bin zk2 -- contract fingerprint contracts/tc.netem.v1.toml
     cargo run -p zenkey-model --bin zk2 -- contract bundle contracts/tc.netem.v1.toml --history contracts/.history
     ```

     `contract compat` and `contract check-history` gate later revisions
     against the history.
2. **Generate code with `zenkey-build`** ([`codegen.md`](codegen.md)).

   ```rust
   // build.rs
   zenkey_build::Config::new()
       .contracts_dir("contracts")
       .history_dir("contracts/.history")
       .json_type("json:Status", "crate::model::Status") // a Rust-first type
       .generate()?;
   ```

   - It generates one module per interface: its types, `BUNDLE` and
     `FINGERPRINT`, a `Server` to serve it and a `Consumer` to read it.
     With operations come `Handlers`, `Client` and `Api`, and `Fleet` where
     one allows fan-out.
   - A lint error, or a revision `breaking` against the history, fails the
     build. A `review` finding is a warning.
   - `contract_crate(true)` puts the runtime behind a `zenoh` feature, for
     a crate that out-of-tree implementers depend on without zenoh.
3. **Move writers onto `ServiceBuilder`, and readers onto `Consumer`.**
   - A service is configured, never coded: its address (literal, or
     `@hostid.v1/<service>`) and its bindings.
   - `Server::declare` on the builder, then `start()`, which brings it up
     in core §8.2's order. The typed writers apply the contract's QoS and
     `Encoding`, and state writers stamp every put and delete (S1).
     `ServiceBuilder::health()` gives `health.v2`, and
     `health_v1()` the first major.
   - A reader binds a role (`Consumer::bind(&service, role)`) and gets
     typed `subscribe_…`, `get_…` (S4) and `last_known_…` (an archive).
   - A pure consumer is still a service, so that it appears in the graph:
     tcgui's frontend holds an instance token and no interface token. A
     tool without a service uses `Consumer::for_tool` and `Client::new`.
4. **Map the hand-built keys.**
   - List every key built with `format!`, every positional parser, and
     every key string inside a payload or a configuration file.
   - Generated handles cover the keys a contract declares. For the rest,
     use `zenkey::model::grammar` (`data_key`, `kind_selector`, `parse`)
     and `zenkey::model::template::Template::build`, which slugs values,
     never `format!`.
   - Payloads carry identities as structured fields (system, service,
     resource), never as key strings (r4 §0.2).
   - On each host, `zenctl hostid --v1-salt <salt>` prints the zk2 system
     beside the v1 origin it replaces. The hash is one-way, so only the
     host can compute the pair (hostid.v1 Appendix B).
5. **Change the deployment files.**
   - Remove every storage that answers on an owner's `state/**` or
     `@state/**` (S4). `zenctl storage gen --enrollment … --contracts …`
     plans the union storages for events, and refuses any selector over an
     owner's state.
   - Run an `archive.v1` where last-known state is needed (core §4.4).
   - Regenerate access control with `zenctl acl gen`, from the contracts
     and a zk2 enrollment ([`examples/zk2/acl/`](../../examples/zk2/acl/)).
   - For the tools to check S4, enable the routers' admin space,
     read-only, for the tools' principals (core §4.2).
6. **Check it.**
   - `zenctl service list` and `service show <system>/<service>` show what
     presence and the descriptors say.
   - `zenctl doctor --namespace <ns>` judges the deployment, one verdict a
     check: among them `split-brain`, `binding-unsatisfied`,
     `token-missing` and `storage-on-state`.
   - `zenctl check conform <system>/<service> <iface>` judges one service
     against its contract: the contract and resources served, payload
     types, QoS, operations, fan-out refused, state stamps and GETs,
     freshness, budget and health.
   - `zenctl watch <system>/<service> <iface> <resource>` prints each
     sample, decoded through the contract.
   - The judgements exit 0 when clean, 1 on a finding, and 2 when they
     cannot say.
   - The proof that a cutover is done is still RFC 13 §6's: the old root
     silent while the new keys speak, and a probe that builds concrete keys
     as the product does. `check cutover` stayed on the `v1` branch
     ([`zenctl/CHANGELOG.md`](../../zenctl/CHANGELOG.md), FJ9).

**Worked examples.**
- **The walkthrough:** [`examples/zk2/walkthrough/`](../../examples/zk2/walkthrough/),
  narrated in r4 §4.1–§4.3, in protobuf, with operations, arbitration and
  a durable command. `zenkey-build/fixtures/codegen-test` generates and
  compiles it.
- **tcgui:** [`examples/zk2/tcgui/`](../../examples/zk2/tcgui/README.md)
  maps every entry of a v1 registry, in Rust-first JSON Schema, with a
  bindings file and an access-control enrollment.
- **zenwatch's own state:** a v1 producer ported in this repository
  (FL3). [`zenwatch/contracts/zenwatch.v1.toml`](../../zenwatch/contracts/zenwatch.v1.toml)
  and its `build.rs` are the result, and
  [`zenwatch/CHANGELOG.md`](../../zenwatch/CHANGELOG.md) ("What it
  publishes") maps each v1 key.

## 4. The tools

zenctl, zengui and zenwatch are zk2's on `main`, and none of them links a
v1 crate. The `v1` branch keeps building and releasing their v1 versions.

- **`--namespace`** names the deployment. `--base` stays as its alias,
  and the `ZENCTL_BASE`, `ZENGUI_BASE` and `ZENWATCH_BASE` variables stay
  as rungs. Resolved reads use a session in the namespace, and raw wire
  selectors a session in none.
- **`--contracts`** replaces `--registry`. It takes an authoring file, a
  directory of them, or a `.history` root, and contracts not held there
  are retrieved from the bus. zenctl no longer has `--registry`. zengui
  refuses it by name (exit 2), and zenwatch refuses `bus.registry` the same
  way: its key is `contracts` now.
- **`--origin`, `--class` and `--producer`** give way to a wire selector,
  or an address `<system>/<service>`.

Each tool's CHANGELOG has the old→new tables, one row per spelling, each
naming where its question went:
- [`zenctl/CHANGELOG.md`](../../zenctl/CHANGELOG.md): FJ4 (the inspection
  nouns), FJ5 (`call`, `get state`, `watch`), FJ9 (what left with v1), FK1
  (`why` and `check conform` in zk2's terms), then each profile's entry;
- [`zengui/CHANGELOG.md`](../../zengui/CHANGELOG.md): "zengui on zk2
  (#614)", surface by surface;
- [`zenwatch/CHANGELOG.md`](../../zenwatch/CHANGELOG.md): FL2 (the rules,
  the doctor's check ids, the state file) and FL3 (what it publishes).

Two changes need a hand during the move. zenwatch refuses a version-1
state file rather than migrating it, so move it aside. `origin-down`
rules become `instance-gone <system>/<service>`.

## 5. What zk2 does not have yet

zk2's profiles are listed, each with its text version and status, in
[the profiles index](../../spec/profiles/README.md#index). Archives have
their core rules (core §4.4) and a minimal runtime (`zenkey::archive`),
while the `archive.v1` text is #613's. These have no text yet either:

| Profile | What waits on it |
|---|---|
| `blob.v1` | zenctl's `blob`, zengui's Blob browser, ZenSight's artifacts |
| `media.v1` | zengui's Media viewer, ZenSight's parallax. An explicit `@stream` carries frames meanwhile. |
| `views.v1` | ZenSight's GUI's presentation documents |
| `clock.v1` | simulated time |
| `jobs.v1` | work that outlives a query timeout |

Of the profiles specified, what zk2 has for these, and what still waits
on each. **Eight have a second major.** It keeps what the first promises, on a
smaller wire. An owner implements one major, and the tools read both, but
where the table names one:

| Profile | What zk2 has | Still waiting |
|---|---|---|
| `freshness.v1` (#720), `freshness.v2` (#978) | Every state is confirmed: by re-puts under the first, by one heartbeat an interface under the second (`zenkey::heartbeat`). A subscription says how old a value is. | — |
| `health.v1` (#721), `health.v2` (#986) | The owner (`ServiceBuilder::health()` for the second, `health_v1()` for the first), a reader (`zenkey::health::v2::Reader`), zenctl's `health`, the doctor's `health-*` checks, zengui's nodes | tcgui's and ZenSight's health |
| `config.v1` (#768), `config.v2` (#985) | The owner (`zenkey::config_v1`, `zenkey::config_v2`), a client for the second (`config_v2::Client`), zenctl's `config` verbs, the doctor's `config-*` checks, `check conform`'s `config-*` cases, zengui's Config tool | — |
| `link.v1` (#769), `link.v2` (#988) | A router's block compiled from a face policy (`zenctl acl gen --face-policy`) and judged (`zenctl check face`). The second also states the routers' transport settings. | — |
| `alarms.v1` (#800), `alarms.v2` (#984) | The owner (`ServiceBuilder::alarms()` for the second, `alarms_v1()` for the first), a reader (`zenkey::alarms::v2::Reader`), zenctl's `alarms`, the watchdog's and `record --on`'s `alert-firing`, the doctor's `alarm-key` and `alarm-stale` on the first major, zenwatch's `alerts` and `alert-firing` | ZenSight's alerts |
| `telemetry.v1` (#819), `telemetry.v2` (#983) | Its standard schema, `telemetry.v1.Point`; writers that refuse what a metric's declaration refuses and write its epoch (`zenkey::telemetry`); `zenctl telemetry`, the doctor's `telemetry-*` checks and `check conform`'s `telemetry-*` cases, in place of `kind-mismatch`, and a metric sample read by the profile wherever a payload is checked; zengui's metric kind, unit and rate. The second reads a frame's fields as metric series. | ZenSight's readings per core, disk or interface: a frame has no templated series (#1336) |
| `desired.v1` (#840), `desired.v2` (#986) | The author and the target (`zenkey::desired`), each in the major the author's contract lists; `zenctl desired`, the doctor's `desired-*` checks, `check conform`'s `desired-*` cases | ZenSight's desired state |
| `redundancy.v1` (#841), `redundancy.v2` (#987) | The candidate (`ServiceBuilder::redundancy()`), `zenctl redundancy`, the doctor reading the standby mark and its `redundancy-vacancy`, `check conform`'s `redundancy-*` cases, `zenctl gen` and `serve` as candidates, zengui's Workbench | ZenSight's catalog and desired singletons |
| `timing.v1` (#908) | A consumer's deadline events and a sample's lifespan (`zenkey::timing`), `zenctl timing`, the doctor's `timing-declaration`, `check conform`'s `timing-period` and `timing-deadline`, zengui's Inspector | a zenwatch rule (`silent-for` watches a selector's silence meanwhile) |
| `arbitration.v1` (#909) | `ServiceBuilder::arbitrate` and `Consumer::arbitrate` (`zenkey::arbitration`), `zenctl arbitration`, the doctor's `arbitration-declaration`, zengui's Workbench | a zenwatch rule |

- **Writing against `media.v1` and `views.v1` already works.** A contract may
  list one in `uses` and write its interim keys (core §10, Appendix D). What
  the profile itself defines, its rules and its standard contract, is not
  there to rely on.
- **Dark in the tools until their profiles exist:** `blob` and `export`.
  `config` came back with `config.v1` (#768), the alert rules with
  `alarms.v1` (#800): the watchdog's `alert-firing`, and zenwatch's
  `alerts` and `alert-firing` (one notification per alarm, its selector
  base-relative: `zk2/…`), and the kind checks with `telemetry.v1` (#819):
  `zenctl telemetry`, the `telemetry-*` checks and cases, and a metric
  sample read by the profile wherever a payload is checked.
  `field-stuck` has its profile in `freshness.v1`, and waits to be ported
  onto it (tooling guide §6).
- **The population budget is not dark.** It went dark at FJ9 with v1's
  other profile-backed checks, and came back as core in 0.24 (#735): `check conform`'s `budget` cases and
  the doctor's `population-over-bound` ask it.
- **Removed, not dark:** zenwatch's inhibition read v1's catalog, and no
  profile brings it back.

A team that needs one of these stays on the v1 line until it exists. The
`v1` branch keeps the tool features that went dark, and inhibition.

## 6. Per adopter

**tcgui, the pilot** (decided 2026-10-07). Its whole v1 registry (11
subjects, 8 procedures) is mapped: three interfaces, `tc.netif.v1`,
`tc.netem.v1` and `tc.scenario.v1`, plus `health.v2`, on the service `tc`
of a system minted by `hostid.v1`. The frontend is a pure consumer that
binds each interface to `*/tc`. It needs only `hostid.v1`,
`freshness.v2` and `health.v2`. Its planned blob tier is out of the pilot.
Its contracts already generate in `zenkey-build/fixtures/codegen-test`,
and zengui's test scenes and demo traffic run them. The port is tcgui's own,
in its repository, and is not started (#614). The mapping's gap 4 asks it to drop the identity fields its payloads duplicate
([README](../../examples/zk2/tcgui/README.md)).

**zenoh-modem runs zk2,** since zenkey 0.23.0 (2026-11-28).
- **It moved in one step.** No v1 key, registry or lock was kept, and v1 and
  zk2 never ran side by side
  ([zenoh-modem#214](https://git.marcpardo.eu/marcpardo/zenoh-modem/issues/214)).
- **What it runs.** Each device is a service (`rf0`, `sat0`, `wwan0`) on a
  system that is the host id, and implements `modem.v4`. Each node's agent
  implements `node.v1`. The configuration is contracts of its own under
  `config.v2`. The services serve `health.v2` and `alarms.v2`, and the slow
  links are `link.v2` face policies.
- **`modem-contract` is a zk2 contract crate**, without zenoh by default, on
  which out-of-tree backends build.
- **Where.** In its CI and in a lab of network namespaces, over simulated
  links. Nothing has run on hardware yet.

[`examples/zk2/zenoh-modem/`](../../examples/zk2/zenoh-modem/README.md) is the
record of the draft, `modem.v3`, and
[`MIGRATION.md`](../../examples/zk2/zenoh-modem/MIGRATION.md) that of the
port's steps.

**ZenSight, the largest.** Its 22 registries (813 subjects, 200
procedures) are mapped on paper, with twelve representative contracts and
24 gaps ([README](../../examples/zk2/zensight/README.md)). The migration
debt is in the mapping's "Migration debt": identities inside payloads
(artifact prefixes, alert references, historian series and the persisted
timeline uids), 23 production sites that build keys by hand, and a web
client that spells its keys by hand. Most of its planes need profiles:
alarms, desired state, redundancy and telemetry are specified, and views,
media and blobs do not exist yet. Its presence also needs the tokenless
set to stay within the budget (r4 §4.9).

**ZenSight's path is undecided.** There are three options, and this note
recommends none:
1. **Stay on v1.** The v1 line keeps releasing 0.14.x, every feature
   ZenSight uses stays there, and the RFCs take errata only.
2. **Migrate incrementally.** v1 and zk2 keys share a bus without seeing
   each other (core §1.7), so services can move one at a time. A consumer
   that spans both reads both, and each host's origins map to its system
   through hostid.v1's table (Appendix B), which ZenSight's catalog could
   publish as aliases (r4 §0.3, D26).
3. **Rewrite on profiles.** Build ZenSight's planes on #613's profiles as
   they land, as the mapping sketches them.
