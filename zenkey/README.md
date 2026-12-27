# zenkey

The **zk2 runtime**: the session half of
[zk2](https://git.marcpardo.eu/marcpardo/zenkey), typed interface
contracts over [Zenoh](https://zenoh.io). A service at an address
`<system>/<service>` implements interfaces, each declared by a contract.
This crate brings the service up on a Zenoh session in the spec's order
(its resources, then its descriptor and bundles, then its liveliness
tokens), writes every sample with its contract's QoS,
reads data through a role's bindings, serves and calls operations, and
runs the owner's half of each profile that has one (`hostid.v1`,
`health.v2`, `freshness.v2`, `alarms.v2`, `config.v1`, `telemetry.v1`,
`desired.v1` and `desired.v2`, …). `ServiceBuilder::health` serves
`health.v2`: packed records, their words as indices into tables.
`ServiceBuilder::alarms` serves `alarms.v2`: each alarm is one packed record
on a slot, named by the service's own table of rules or by words. The first
majors, in JSON, are `health_v1` and `alarms_v1`. A service implements one
major of each profile.

Give the builder the deployment's catalog before either
(`ServiceBuilder::catalog`). A packed record's times count from the
catalog's epoch, and from 1970 when the owner has none.

A program that reads what others own needs this crate alone:
`alarms::v2::Reader` says which alarms of the services it names fire,
`health::v2::Reader` whether they are healthy and why, both in the words of
each service's own contract, and `config_v2::Client` sets, confirms and
reads a configuration. Each reads across a constrained face with
`across(far)`.

What needs no session (keys, contracts, bundles) is
[`zenkey-model`](https://crates.io/crates/zenkey-model)'s, re-exported as
`zenkey::model`. The typed module of each interface comes from
[`zenkey-build`](https://crates.io/crates/zenkey-build). Without its
default `zenoh` feature, this crate builds with no zenoh crate but
`zenoh-keyexpr`: what a contract crate's types and traits need.

## Starting

```toml
[dependencies]
zenkey = "0.33"
zenoh = "1.10"
tokio = { version = "1", features = ["full"] }

[build-dependencies]
zenkey-build = "0.33"
```

Take `zenkey` and `zenkey-build` at the same 0.x: the generated code is
written against this crate's `zenkey::typed`.

1. **A contract** per interface major, a TOML file in the authoring format
   ([`examples/zk2/README.md`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/examples/zk2/README.md)),
   say `contracts/thruster.v1.toml`. The contract CI checks it: `cargo
   install zenkey-model` gives `zk2 contract lint`.
2. **`zenkey-build` in `build.rs`** lints the contracts, gates them against
   their `.history`, embeds their bundles and generates a typed module per
   interface:

   ```rust
   // build.rs
   fn main() {
       zenkey_build::Config::new()
           .contracts_dir("contracts")
           .history_dir("contracts/.history")
           .generate()
           .unwrap_or_else(|e| panic!("{e}"));
   }
   ```

   ```rust
   // src/zk2.rs
   include!(concat!(env!("OUT_DIR"), "/zk2.rs"));
   ```

3. **A service**, configured rather than coded, and brought up by
   `ServiceBuilder::new`:

   ```rust
   use std::sync::Arc;
   use zenkey::{ServiceBuilder, ServiceConfig};
   use crate::zk2::thruster_v1;

   let session = zenoh::open(zenoh::Config::default()).await?;
   // A literal address; `ServiceConfig::minted` asks hostid.v1 for the system.
   let config = ServiceConfig::new("vehicle-01/thruster-l".parse()?)
       .bind("cmd", &["vehicle-01/teleop"]);
   let mut b = ServiceBuilder::new(&session, config);
   // `MyThruster` implements `thruster_v1::Handlers`: `arm` and `disarm`.
   let thruster = thruster_v1::Server::declare(&mut b, Arc::new(MyThruster)).await?;
   let _service = b.start().await?; // resources, descriptor and bundles, then tokens
   thruster
       .telemetry
       .put(&thruster_v1::types::Telemetry { rpm: 1200.0, ..Default::default() })
       .await?;
   ```

The walkthrough is the worked example: its contracts are in
[`examples/zk2/walkthrough/`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/examples/zk2/walkthrough),
and `examples/owner.rs` is a service to interoperate with, driven from
its standard input.

## Changes since 0.32

- **Breaking: an owner serves the second majors unless its code asks for the
  first** ([#1335](https://git.marcpardo.eu/marcpardo/zenkey/issues/1335)). Move the readers before the owners: a reader older than
  0.23 does not see such an owner.
  - `ServiceBuilder::alarms` and `alarms_with` take and return `alarms.v2`'s
    types, and `Service::alarms` returns its handle. For the first major, call
    `alarms_v1`, `alarms_v1_with` and `Service::alarms_v1`.
  - `ServiceBuilder::health` and `health_with` implement `health.v2`. They
    build unchanged, and write other bytes under other keys. For the first
    major, call `health_v1` and `health_v1_with`.
  - `health_v2`, `alarms_v2`, their `_with` forms and `Service::alarms_v2`
    stay, as other names for the same.
  - Give the builder its catalog before either (`ServiceBuilder::catalog`).
- **Breaking: a service's own words, its alarm rules and its election are
  written in the contract's `[annotations]`** (core 0.137, [#1248](https://git.marcpardo.eu/marcpardo/zenkey/issues/1248)).
  `zenkey-model`'s README, "Changes since 0.32", has the move.
- **Changed: a subscription counts a suspend of its host** on Linux and
  Android ([#1305](https://git.marcpardo.eu/marcpardo/zenkey/issues/1305)), as the config runtimes do since 0.32.
  - After a resume, a value past its ttl reads unobservable (`incomplete`)
    until it is heard or read again. It read fresh for up to one ttl more.
  - A member whose owner went away during the sleep stays unobservable, not
    stale.
  - `Subscription::listened` counts the sleep. `since`, `last_seen` and
    `confirmed` are still instants of the monotonic clock.
  - Across a constrained face, `Consumer::liveness` reads `Unobservable` for
    a provider last heard longer ago than the window, the sleep counted.
  - `timing.v1`'s deadlines still count the time awake alone.
- **Fixed: an archive keeps a record it makes while it aligns** ([#1028](https://git.marcpardo.eu/marcpardo/zenkey/issues/1028)).
  It read the owner's descriptor, and then dropped a key whose put it had
  recorded during that read.
- **`alarms::v2::Reader` and `health::v2::Reader`** keep the revisions a
  compact descriptor names ([#1322](https://git.marcpardo.eu/marcpardo/zenkey/issues/1322)), which they retrieved again at every
  read. A read that lacks one retrieves it once every instance has answered.
- **A subscription is cheaper to declare** ([#1317](https://git.marcpardo.eu/marcpardo/zenkey/issues/1317)): it computes its
  contract's fingerprint for a collection alone, and once.

## Changes since 0.31

- **Breaking, source:**
  - `budget::Breach::Rate` has a new field, `retry_after` ([#1274](https://git.marcpardo.eu/marcpardo/zenkey/issues/1274)).
  - `packed::PackedRecord` has a new required item, `layout()` ([#1281](https://git.marcpardo.eu/marcpardo/zenkey/issues/1281)):
    build with this release's `zenkey-build`, and add it to an
    implementation of your own.
- **Changed, for a subscriber:**
  - A state's values are handed over in order (core 0.130 §4.3,
    [#1266](https://git.marcpardo.eu/marcpardo/zenkey/issues/1266)). One whose seq is not above the last of its run is dropped,
    and counted by `Subscription::deliveries_outdated`.
    `Consumer::with_every_arrival` hands over each as it arrives.
  - A deletion is forgotten 60 s after it, or after the resource's ttl where
    that is longer (freshness.v1 0.9 §2.5, [#1267](https://git.marcpardo.eu/marcpardo/zenkey/issues/1267)).
    `Consumer::with_deletions_kept` sets it. `members()` of an event is
    empty: its occurrences are not held.
  - `get`, `get_answer`, `get_conditional` and `replay` ask every provider at
    once ([#1266](https://git.marcpardo.eu/marcpardo/zenkey/issues/1266)). One out of reach no longer delays the rest.
- **Readers** ([#1270](https://git.marcpardo.eu/marcpardo/zenkey/issues/1270)): `alarms::v2::Reader`, `health::v2::Reader`,
  `config_v2::Client` and `reader::collect`. Each reads across a constrained
  face with `across(far)`.
- **An owner's rate** ([#1274](https://git.marcpardo.eu/marcpardo/zenkey/issues/1274)): `EventWriter::next_allowed` and
  `Refusal::retry_after` say when the next occurrence may go.
  `EventWriter::paced` publishes what the rate allows and folds the rest into
  one. `alarms.v2`'s `Startup::with_deferred_put` puts the last reading at the
  end of its window.
- **`PackedRecord::fit`** ([#1281](https://git.marcpardo.eu/marcpardo/zenkey/issues/1281)): a value out of its range becomes
  `out_of_range`, or the nearest bound, and the rest of the record is
  written.
- **Both config runtimes count a window over a suspend of the host** on Linux
  and Android ([#1287](https://git.marcpardo.eu/marcpardo/zenkey/issues/1287)).
- **TLS links:** zenoh 1.10.2 can drop one, and crash the process.
  [Which zenoh](#which-zenoh) says what to do ([#1299](https://git.marcpardo.eu/marcpardo/zenkey/issues/1299)).

## Changes since 0.30

- **A clock the owner does not trust, or that steps:**
  - An owner whose application says its clock is unknown
    (`Minter::set_clock_unknown`) writes the unknown time in its
    heartbeats, owner heartbeats and frames (freshness.v2 0.17, core
    0.129, [#1272](https://git.marcpardo.eu/marcpardo/zenkey/issues/1272)). `Minter::unknown_times_written` and
    `Service::unknown_times_written` count them.
  - A collection's times are the clock's reading, not minted (core 0.128
    §4.3, [#1279](https://git.marcpardo.eu/marcpardo/zenkey/issues/1279)). After a step back they used to run ahead of true
    time for as long as the step was.
  - Both config runtimes count a window as elapsed time
    ([#1278](https://git.marcpardo.eu/marcpardo/zenkey/issues/1278)): a step moves none. `Configuration::simulate_step` is
    new, for tests.
- **Across a face:**
  - A subscription's re-read is complete by what it got, not by the
    session's `routing/interests/timeout` ([#1263](https://git.marcpardo.eu/marcpardo/zenkey/issues/1263)). Where a face's
    round trip was over that timeout, no re-read ever replaced the view.
    `Subscription::rereads_incomplete` counts those that replaced
    nothing, and each backs off.
  - Every presence read of a `Consumer`, a `Client` and a `Fleet` waits
    the face's reply timeout at least ([#1264](https://git.marcpardo.eu/marcpardo/zenkey/issues/1264)).
- **A call always ends:**
  - A handler that panics is answered `internal` ([#1280](https://git.marcpardo.eu/marcpardo/zenkey/issues/1280)).
    `OperationServer::within` is new and off by default: past its bound
    the handler is aborted and the call answered `internal`.
  - A wait on a GET's replies ends one second past the GET's own
    timeout, on the caller's runtime. It used to end only when a Zenoh
    timer closed the channel.
- **`config.v2` refusals:** a deadline or an `apply_at` the catalog's epoch
  has no code for is refused `unavailable` ([#1277](https://git.marcpardo.eu/marcpardo/zenkey/issues/1277)); it used to be a
  panic, and silence for the caller. A refusal's reason is logged, and no
  refusal repeats a value sent for a sensitive parameter ([#1285](https://git.marcpardo.eu/marcpardo/zenkey/issues/1285)).

## Changes since 0.29

No change of its own: no line of its API moved. Its tests changed
([#1244](https://git.marcpardo.eu/marcpardo/zenkey/issues/1244)): five that read a state once after a change now wait
for it.

## Changes since 0.28

No change of its own. A contract with no resource and an annotation on
`[defaults]` is refused where it is loaded (E053, core 0.125,
[#1246](https://git.marcpardo.eu/marcpardo/zenkey/issues/1246)):
`zenkey-model`'s README, "Changes since 0.28".

## Changes since 0.27

- **A packed type may hold a text** (core 0.124,
  [#1236](https://git.marcpardo.eu/marcpardo/zenkey/issues/1236)). A
  generated struct carries it as a `String`. `zenkey-model`'s README,
  "Changes since 0.27", has the format and its refusals.
- **A `config.v2` owner serves enum, fixed-point and text parameters**
  (`config.v2` 0.7 and 0.8,
  [#1235](https://git.marcpardo.eu/marcpardo/zenkey/issues/1235), #1236).
  It rounds a fixed-point value to its code, and refuses a text longer
  than its bound `invalid_request`. A sensitive text has no bits in the
  record.
  - A `config.v1` owner refuses to start with an enum, a fixed-point or a
    bounded text parameter: its wire names none of them.
  - **Breaking:** `config::Kind::Text` is now `Kind::Text { max_bytes }`.
    A `config.v1` schema writes `Kind::text()`.

## Changes since 0.26

- **Across a face whose clocks agree, a put with no time confirms
  nothing of a member its heartbeat vouches for** (`freshness.v2` 0.16
  §2.5, `freshness.v1` 0.8 §2.5, [#1213](https://git.marcpardo.eu/marcpardo/zenkey/issues/1213)): a put with
  no Zenoh timestamp says nothing of when it was written, so a face
  could hold one for an hour and its member read fresh on arrival.
  - **Who it changes.** A consumer made `Consumer::across` a face whose
    policy states `clocks_agree = true`, for a member of a collection the
    subscription follows by its heartbeat (`subscribe_heartbeats`). Any
    other consumer, a member with no heartbeat, and a put that carries a
    time read as before.
  - **What such a put does.** It is delivered, with
    `Delivery::unconfirmed` set, and its value is the member's. It
    restarts no age: `Subscription::freshness` judges the member by its
    last confirmation, a heartbeat's or a timed put's.
  - **A first value waits.** A member with no confirmation yet reads
    `Last::Unconfirmed`: unobservable, reason `unconfirmed`, for one ttl
    from its first such put, and stale after. A heartbeat in time that
    vouches for it makes it fresh.
  - **The count.** `Subscription::deliveries_unconfirmed()`.
  - **Breaking:** `Delivery` gains the field `unconfirmed`, and
    `zenkey_model::freshness`'s `Last` and `Reason` each gain a variant.
    A member that 0.26 showed fresh on a put alone now waits for its
    heartbeat, at most half its horizon.
- **A reader across a face repairs a silent subscription two horizons
  sooner** (core 0.123 §8.5, [#1189](https://git.marcpardo.eu/marcpardo/zenkey/issues/1189)).
  A `Consumer::across` a face whose medium repairs no lost frame
  declared a silent subscription again after two horizons, and its
  repair subscription after two more. It now declares the repair beside
  the declaration again. A lost declaration that declaring again cannot
  mend costs a reader two horizons of the key, where it cost four: 10
  minutes on a face whose horizon is 300 s, where it cost 20.
  - **What it costs.** One more declaration the first time a
    subscription is silent for two horizons, held for its life, and
    three in its life as before. An owner silent for two horizons spends
    one of each reader's three.
  - `Subscription::repaired()` counts it at the same check as
    `redeclared()`.

## Changes since 0.25

- **Across a face whose clocks agree, a late delivery confirms nothing**
  (`freshness.v1` 0.7 §2.5, `freshness.v2` 0.15 §2.5, `link.v2` 0.33
  §2.22, [#1213](https://git.marcpardo.eu/marcpardo/zenkey/issues/1213)): for a value a face held through an outage,
  which arrived first when the link returned and read as fresh.
  - **The deployment opts in, per face.** Its link.v2 face policy states
    `clocks_agree = true` in `[face.<name>]`. A consumer made
    `Consumer::across` that face then reads each delivery's own time. A
    policy without the key, and a consumer across no face, read as
    before.
  - **Late** is a time behind the consumer's clock by more than the
    resource's `freshness.ttl_s` plus 500 ms. The time is a heartbeat's,
    a frame's last record's, or a put's or sample's Zenoh timestamp. A
    delivery with one ahead confirms at its arrival. So did every
    delivery with no time, in 0.26.
  - **What a late delivery does.** It is still delivered, with
    `Delivery::late` set: its value is the member's, known to be old.
    It does not make the member fresh and restarts no age, so
    `Subscription::freshness` judges the member by its last
    confirmation, and `last_seen` does not move. A late heartbeat reads
    `HeartbeatSection::Late` and confirms nothing.
  - **The counts.** `Subscription::deliveries_late()` is how many
    deliveries and heartbeats it refused as late.
    `Subscription::deliveries_read_untrusted()` is how many carried a
    time while the consumer could not trust its own clock: each
    confirmed at its arrival.
  - **The consumer's clock.** A `Service::consumer` reads its service's
    clock: unknown after `Minter::set_clock_unknown(true)`, ahead while
    the clock guard holds. A consumer with no service reads the host's
    clock, unknown only after `Consumer::set_clock_unknown(true)`.
  - **A `freshness.v2` put carries no time** on a session without
    timestamping. In 0.26 one a face held still confirmed at its
    arrival. It no longer does for a member whose heartbeat the
    subscription follows: see "Changes since 0.26".
  - **Clocks.** State `clocks_agree` only where the clocks on both sides
    of the face are kept within 500 ms. A reader's clock ahead by more
    than a horizon refuses deliveries that were in time.
  - **Breaking:** `consumer::HeartbeatSection` has a fourth variant,
    `Late`, and a `Delivery` struct literal needs `late`.

- **A call can expire** (core 0.122 §5.1, O8, [#1212](https://git.marcpardo.eu/marcpardo/zenkey/issues/1212)): for an order
  that must not run late, across a face that holds traffic through an
  outage.
  - **A caller** states a deadline with `Client::with_expiry` (void this
    long after the call is made) or `Client::with_deadline` (void after
    an instant), and a `Fleet` likewise. A call to an operation that
    declares `expires_ms` states one without either. A retry keeps the
    first attempt's deadline, and no call is sent once it has passed.
  - **An owner** refuses a call past its deadline `expired` before any
    handler runs, and a call to an expiring operation that states none
    `invalid_request`. `Service::calls_expired` counts the first.
    `Call::not_after` and `CallInfo::not_after` give a handler the
    deadline.
  - **A clock it cannot trust.** While its clock guard holds it ahead, or
    after `Minter::set_clock_unknown(true)`, an owner runs such a call
    all the same, and `Service::calls_run_untrusted` counts it.
  - **The caller's answer** is `Outcome::Refused` with `Refusal::is_expired`,
    never silence. With no mark, the caller's own clock had passed the
    deadline and the call was not sent.
  - **Clocks.** The deadline is the caller's clock's, judged by the
    owner's with a tolerance of 500 ms. Use one only where both are kept
    that close.
  - **Breaking:** `call::Refusal::code` and an `OpError`'s code can be
    `expired`. An owner built on this release refuses a deadline it
    cannot read, where 0.25 ignored every attachment it could not read.

## Changes since 0.24

- **No change of its own.** It takes `zenkey-model` 0.25, re-exported as
  `zenkey::model`, whose `link::FacePolicy` gains a field, `binding_name`:
  that crate's README, "Changes since 0.24".

## Changes since 0.23

- **No change of its own.** It takes `zenkey-model` 0.24, whose link plan
  changed: that crate's README, "Changes since 0.23".

## Changes since 0.22

- **The wire breaks 0.22's: a 0.22 reader does not read a 0.23 owner's
  descriptor.** Move a deployment's readers first, then its owners: a
  0.23 reader reads a 0.22 owner's descriptor, which states minor 0.
  - An entry states its revision's minor only where the owner holds the
    authoring file, and none for a revision from its bundle (core 0.107,
    [#1127](https://git.marcpardo.eu/marcpardo/zenkey/issues/1127)):
    every generated `implementation()` and every standard profile's. A
    0.22 reader requires the member, and refuses the whole descriptor.
  - **The compact descriptor** (core 0.120,
    [#980](https://git.marcpardo.eu/marcpardo/zenkey/issues/980)'s C5): an
    owner on a first hop given a catalog
    (`ServiceConfig::first_hop`, `ServiceBuilder::catalog`) writes its
    descriptor in a few tens of bytes, under `zenoh/bytes`, where the JSON
    form takes some hundreds. `ServiceConfig::compact_descriptor` asks for
    either form; `None`, the default, writes this one there and the JSON
    form elsewhere, and a role keeps the JSON form. Its readers need the
    catalog and every revision it names, held or retrieved, the standard
    contracts this crate embeds always held (`zenkey::standard`, new), so
    a consumer of a first-hop device's own interface reads it with its own
    contract and the catalog: one without reads `presence::Found::Unread`,
    never absent. A 0.22 reader reads
    none, so a first-hop owner moves after its readers, or runs
    `compact_descriptor(false)`.
  - **An archive's attachment** may be compact too (core 0.120, #980's
    C3): `Archive::start_under` writes it where its catalog lists the
    value's revision, and `archive::LastKnown::unresolved` says why one
    was not read.
  - **The ahead time** (core 0.113): an owner whose clock guard holds
    writes its heartbeat's time as ahead, which a reader before 0.113
    refuses.
- **Added: the owner heartbeat**
  ([#1110](https://git.marcpardo.eu/marcpardo/zenkey/issues/1110),
  `freshness.v2` 0.9 to 0.14). An owner given a catalog may confirm
  several interfaces in one put per class of exposure, on
  `…/freshness.v2/stream/heartbeats/<class>`, in place of one heartbeat
  per interface.
  - **`ServiceConfig::owner_heartbeat`**, off unless the deployment sets
    it (`owner_heartbeat: true` in a config file). It needs
    `ServiceBuilder::catalog`: a service with the option and no catalog
    does not start. `Service::owner_heartbeat_cover` lists the interfaces
    covered.
  - **Turn it on once the readers read it.** A consumer subscribes to an
    owner's class keys only when it holds a catalog: `Consumer::with_catalog`
    now holds the one given, and a consumer with none declares no class
    key, so to it every member of a covered interface reads stale.
    `Consumer::with_owner_catalog_timeout` bounds the read that learns the
    catalog an owner names.
  - A descriptor of a `freshness.v2` owner lists the standard contract's
    revision 1.1 (`9e07704d…`).
  - `consumer::HeartbeatRead` gains `group`: the class and the index a
    heartbeat read names.
- **Added: four profiles' second majors,** each opt-in beside its first:
  `health.v2` (`ServiceBuilder::health_v2`, `health_v2_with`;
  `health::Effective::word`), `alarms.v2` (`ServiceBuilder::alarms_v2`),
  `desired.v2` (`desired_author` and `desired_target` over a contract
  that lists it) and `redundancy.v2`, a follower that fences by run
  (core 0.119). `ServiceBuilder::health_with` and `config_v1_with` take
  an implementation of your own.
- **Added: a conditional read** (core 0.110, #986's J1):
  `Consumer::get_conditional` asks with the stamps it holds, and an
  unchanged member is answered by its held stamp alone.
- **zenoh and zenoh-ext 1.10.2**
  ([#1165](https://git.marcpardo.eu/marcpardo/zenkey/issues/1165)), which
  `zenoh = "1.10"` already resolves.
- **Grown or changed, and what to write instead:**
  - `ServiceConfig` gains `owner_heartbeat` and `compact_descriptor`:
    build it with `ServiceConfig::new` and its methods, never a literal.
  - `desired::Written` gains `PutV2` and `DeletedV2`, `desired::Kept`
    `major`, `desired::Document` `inband` and `desired::Seeded` `revision`
    ([#1156](https://git.marcpardo.eu/marcpardo/zenkey/issues/1156)).
    `desired::TargetStartup` gains `word_alone`, `across_face` and
    `hold`: a target holds a new run's versions until its descriptor
    states the run, its author's token appears, or `hold` (10 s) passes
    (PR #1176).
  - `desired::Target::set_reread` returns a `Result`: a period below a
    `desired.v2` read's timeout is refused
    ([#1166](https://git.marcpardo.eu/marcpardo/zenkey/issues/1166)).
  - `presence::Found` gains `Unread`, a descriptor not read (above).
  - `archive::LastKnown` gains `unresolved`.
- **A subscription across a face that re-declaring cannot repair is repaired** (core 0.121 §8.5, [#1185](https://git.marcpardo.eu/marcpardo/zenkey/issues/1185)). Where another reader of the key shares the far router, a re-declaration sends nothing across. The consumer declares a repair subscription on a key new at that router, the last literal chunk with `$*`, at most three for a subscription's life, and filters its samples locally. An event's subscription is re-declared with the others. `Subscription::repaired()` counts them.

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
- **The authoring format** and the canonical form a fingerprint is taken
  over. A contract that builds under 0.33 may need editing under 0.34,
  and its fingerprint may change.

A 0.33.x patch release changes none of them. The rules are the spec's
([`spec/core.md`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/spec/core.md),
its version in its header), and a release implements the spec as it
stood when it was cut.

## Which zenoh

Your build takes the zenoh your own workspace names: crates.io's 1.10.2,
unless you say otherwise. This crate's suite runs on it nightly.

**With a `tls/` link, use a patched one.** 1.10.2 lets a TLS link's read and
write meet inside one rustls connection. The link drops with nothing wrong
with it, and the process can crash
([#1299](https://git.marcpardo.eu/marcpardo/zenkey/issues/1299)). Zenoh's main
branch has the fix, and no release does yet. Until one does, either:
- **patch zenoh**, as this workspace does. Copy the `[patch.crates-io]` table
  that ends its
  [`Cargo.toml`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/Cargo.toml)
  into your workspace's root manifest. Cargo reads no other: a table in a
  dependency is ignored;
- **or run the process on one link thread**, with
  `ZENOH_RUNTIME='(tx: (worker_threads: 1), rx: (handover: tx))'` in its
  environment. All its links are then read and written by one thread, so a
  subscriber's callback that blocks stops the process's writes too.

## Zenoh's unstable API

This crate takes `zenoh` and `zenoh-ext` 1.10 with their `unstable`
feature, so your build's zenoh has it on too. The core (§0) has a
participant use only stable Zenoh API, and names the few places where
one opts into more (§2.4, §2.5); an opt-in never changes a key's shape.
This crate opts into each of them, and into nothing else:

| Unstable in zenoh 1.10.1 and 1.10.2 | Where | Why |
|---|---|---|
| `zenoh_ext::AdvancedPublisher`, `AdvancedPublisherBuilderExt`, `CacheConfig`, `MissDetectionConfig` | `writer` | A resource whose contract declares `history` (core §2.5): the publisher's cache and its sample-miss detection. A resource without `history` is written by a plain publisher. |
| `PublisherBuilder::reliability`, `PublicationBuilder::reliability`, `zenoh::qos::Reliability` | `writer`, `service`, `qos` | The contract's declared `reliability`, on every publisher and every event's put (core §2.4). Without it every sample would go reliable, which §2.4 allows, and a `best_effort` stream would cost what a reliable one does. |
| `SessionInfo::transport_events_listener`, `TransportEventsListener` | `presence` (the watch barrier), `redeclare` | When the session's transport closed or opened: a barrier's round trip stands only for the transport it was asked on (core §8.1), and a silence across a reopen says nothing of a lost declaration (core §8.5). |
| `SessionInfo::links` | `presence::cut_off` | Whether the session still reaches another node (observer §3.5): a presence read, a barrier's round trip or a subscription declared again would go nowhere through a session cut off, so none is made. |

`zenkey-model` and `zenkey-build` use no zenoh API but `zenoh-keyexpr`'s,
which is stable.

## Documentation

- [`docs/zk2/`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/docs/zk2/README.md):
  the design record, what the code generator gives you
  ([`codegen.md`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/docs/zk2/codegen.md)),
  and, for a team on zenkey 0.11, the
  [migration note](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/docs/zk2/migration.md).
- [`spec/`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/spec/README.md):
  the rules, for implementers.
- Issues: [git.marcpardo.eu/marcpardo/zenkey](https://git.marcpardo.eu/marcpardo/zenkey/issues).
  The GitHub repository is a mirror.

zenkey 0.11.x on crates.io is v1, the keyspace-v2 convention, maintained
on the `v1` branch. 0.20 and later share its name and nothing else.

MIT.
