# zenkey-build

**zk2's codegen**: typed servers, consumers and clients from
[zk2](https://git.marcpardo.eu/marcpardo/zenkey) interface contracts,
generated from an application's build script for the
[`zenkey`](https://crates.io/crates/zenkey) runtime. For each set of
contracts it:

- runs every lint of [`zenkey-model`](https://crates.io/crates/zenkey-model)
  (stable codes; an error fails the build, a warning is a
  `cargo:warning`);
- with a history, gates each contract against its published revisions: a
  breaking revision fails the build, one to review warns;
- embeds each contract's bundle, built once here and served byte for byte
  at run time;
- generates one module per interface (`thruster.v1` → `thruster_v1`): its
  `IFACE`, `FINGERPRINT` and `BUNDLE`, its types (prost's for protobuf,
  compiled from the bundle's own descriptor sets with no `protoc`;
  typify's for JSON Schema; a struct with a straight-line codec for a
  packed type), and, as the contract has them, the `Handlers` and `Api`
  traits, `Server`, `Consumer`, `Client` and `Fleet`.
  - **A packed type's struct starts from its required fields.** One with
    a required field has `new`, which takes each in the declared order
    and leaves every optional field absent. One whose fields are all
    optional has `Default`. A field is optional when the type declares it
    so, or when it sits behind an extension marker. Neither writes a
    value the owner did not give: 0 may lie outside a field's range, and
    an enum's first value is not its default.

## Starting

```toml
[dependencies]
zenkey = "0.33"

[build-dependencies]
zenkey-build = "0.33"
```

Take `zenkey` and `zenkey-build` at the same 0.x: the generated code names
`zenkey` (and, through it, `prost`). JSON Schema types also need `serde`
and `serde_json` among your dependencies.

```rust
// build.rs
fn main() {
    zenkey_build::Config::new()
        .contracts_dir("contracts")              // *.toml, the authoring format
        .history_dir("contracts/.history")       // optional: the compatibility gate
        .generate()
        .unwrap_or_else(|e| panic!("{e}"));
}
```

```rust
// src/zk2.rs
include!(concat!(env!("OUT_DIR"), "/zk2.rs"));
```

A contract that uses a profile's standard schema names it, and the build
holds the file (core §9.4):

```toml
[schemas.standard]
"config.v2" = "sha256:6819fbf04ab3a42f44164e8496d72ffa62469fd11e47b47574ab66ba20513dd0"
```

A copy listed under `jsonschema` or `packed` gives the same fingerprint.
One that is no revision the profile publishes is a build warning, W109:
no reader takes its types for the profile's.

A service then declares each interface on `zenkey::ServiceBuilder::new`'s
builder with its generated `Server::declare`, and starts
([`zenkey`'s README](https://crates.io/crates/zenkey) has the whole
example). `Config::contract_crate(true)` puts every runtime item behind a
`zenoh` feature, for a crate of contracts whose default build has no
zenoh dependency (`zenkey` with `default-features = false`).

## Changes since 0.32

- **Breaking: a build fails on a service's table that is not in
  `[annotations]`** (E054, core 0.137, authoring draft 7, [#1248](https://git.marcpardo.eu/marcpardo/zenkey/issues/1248)):
  `alarms.rules`, `health.reasons`, `health.details`, `health.codes` and
  `redundancy.election`. Move the key from `[defaults]`. The fingerprint
  changes, and the history gate reads the move as a review.
- **Breaking: a build fails on a contract that lists `link.v2` and exposes a
  resource it does not pack** (`packed_required`, [#979](https://git.marcpardo.eu/marcpardo/zenkey/issues/979)): a JSON Schema,
  protobuf or raw one, or an `@stream`, exposed `link`. Pack the type, or
  keep the resource on the host bus.
- **A contract may declare a table and no resource** ([#1248](https://git.marcpardo.eu/marcpardo/zenkey/issues/1248)). The
  placeholder resource that E053 asked for goes.
- What it generates did not change.

## Changes since 0.31

- **Each generated record has `layout()`** ([#1281](https://git.marcpardo.eu/marcpardo/zenkey/issues/1281)), which `zenkey` 0.32's
  `PackedRecord` requires and `fit` reads.
- **`rate::<EVENT>`**, a constant for each event that states a rate
  ([#1274](https://git.marcpardo.eu/marcpardo/zenkey/issues/1274)).
- **`[schemas.standard]`** names a profile's standard schema by its id in
  place of a copied file (core 0.134 §9.4, authoring draft 6, [#1271](https://git.marcpardo.eu/marcpardo/zenkey/issues/1271)).
  The fingerprint is a copy's. A copy that is no published revision draws
  W109.

## Changes since 0.30

No change of its own.

## Changes since 0.29

No change of its own.

## Changes since 0.28

No change of its own. A build that reads a contract with no resource and
an annotation on `[defaults]` now fails with E053 (core 0.125,
[#1246](https://git.marcpardo.eu/marcpardo/zenkey/issues/1246)).

## Changes since 0.27

- **A `text` field is a `String`** (core 0.124,
  [#1236](https://git.marcpardo.eu/marcpardo/zenkey/issues/1236)). The
  generated writer refuses one longer than its `max_bytes`, and never
  shortens it.
- **A `config.v2` contract may declare an enum, a fixed-point and a text
  parameter** (`config.v2` 0.7 and 0.8). Its `Set<T>` and its view carry
  each as its field's type.

## Changes since 0.26

- **A packed type's struct starts from its required fields**
  ([#1182](https://git.marcpardo.eu/marcpardo/zenkey/issues/1182)). A
  generated packed struct derived no `Default`, so an owner filling a
  frame wrote a literal naming every field. A type with a required field
  now has `new`, which takes each required field in the declared order
  and leaves every optional one absent. A type whose fields are all
  optional has `Default`. Neither invents a value for a required field.
  Nothing generated before is taken away.

## Changes since 0.25

- **Generated callers state a deadline** (core 0.122, O8,
  [#1212](https://git.marcpardo.eu/marcpardo/zenkey/issues/1212)): a generated `Client` and `Fleet` gain `with_expiry` and
  `with_deadline`, beside `with_timeout`. A generated owner's handler
  reads the deadline from its `CallInfo::not_after`. An operation that
  declares `expires_ms` needs neither: the runtime states its deadline.

## Changes since 0.24

- **No change of its own.** Its API and the code it generates did not
  change. It takes `zenkey-model` 0.25, whose `link::FacePolicy` gains a
  field: that crate's README, "Changes since 0.24".

## Changes since 0.23

- **A generated `Server::declare` declares a wide contract on a small
  stack** ([#1194](https://git.marcpardo.eu/marcpardo/zenkey/issues/1194)). In a debug build, an `async fn`'s frame
  holds a slot for every future it awaits, so a contract of a hundred
  resources overflowed a 2 MiB worker's stack. Each writer's and each
  operation's declaration is now made inside a boxed future of its own
  (`__declare_boxed`, private to the generated module), and the frame
  holds one pointer for each. The generated API and what it declares on
  the bus did not change.

## Changes since 0.22

- **This crate's API and the code it generates did not change**
  (`cargo semver-checks` against 0.22.0 finds nothing). What the
  generated code runs on did: take `zenkey` and `zenkey-build` at 0.23
  together. [`zenkey`'s README](https://crates.io/crates/zenkey),
  "Changes since 0.22", has the rest.
- **The wire breaks 0.22's, through the generated code.** A generated
  `implementation()` holds its revision's bundle and not its authoring
  file, so the owner's descriptor states no `minor` for it (core 0.107,
  [#1127](https://git.marcpardo.eu/marcpardo/zenkey/issues/1127)), and a
  0.22 reader refuses that descriptor. On a first hop given a catalog,
  the descriptor is the compact form (core 0.120,
  [#980](https://git.marcpardo.eu/marcpardo/zenkey/issues/980)'s C5),
  which a 0.22 reader does not read either. Move the readers first.
- **The build refuses more:**
  - E051, a packed type declared at layout tag 0, a profile-derived type
    aside ([#1152](https://git.marcpardo.eu/marcpardo/zenkey/issues/1152));
  - in a contract that lists `desired.v2`, an invalid declaration of a
    desired or report resource; in one that lists `health.v2`, an
    invalid table of words; in one that lists `alarms.v2`, an invalid
    table of rules. Each is an error, since an owner would write no word
    of it.
  - A governed interface's invalid declaration, under either major of
    `redundancy` (`value`, and `explicit_stream` under `redundancy.v2`;
    `disagrees` too until 0.33), is a `cargo:warning`: its runtime
    refuses to start it.
- **The authoring format and the canonical form did not move:** a
  contract that builds under 0.22 builds under 0.23, at the same
  fingerprint, unless one of the checks above refuses it.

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
- **The generated API.** What a generated module names, and what its
  types derive, may still change.

A 0.33.x patch release changes none of them. The rules are the spec's
([`spec/core.md`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/spec/core.md),
its version in its header), and a release implements the spec as it
stood when it was cut.

**Zenoh's unstable API:** none. This crate depends on no zenoh crate but
`zenoh-keyexpr`, through `zenkey-model`.

## Documentation

- [`docs/zk2/codegen.md`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/docs/zk2/codegen.md):
  what is generated, and why.
- [`docs/zk2/`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/docs/zk2/README.md):
  the design record; the authoring format is
  [`examples/zk2/README.md`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/examples/zk2/README.md).
- Issues: [git.marcpardo.eu/marcpardo/zenkey](https://git.marcpardo.eu/marcpardo/zenkey/issues).
  The GitHub repository is a mirror.

zenkey-build 0.11.x on crates.io is v1's registry codegen, maintained on
the `v1` branch. 0.20 and later share its name and nothing else.

MIT.
