# zk2 example contracts

These are contracts written in the **zk2 authoring format**: the walkthrough
interfaces of `docs/zk2/architecture.md` (r3.3) and the three adopters'
mappings. They are design artifacts, written in draft 1 and valid in draft 2,
which only adds a spelling. `zenkey-model` (#608)
validates, canonicalizes, fingerprints and bundles every one of them, and
requires each to load without a single finding
(`zenkey-model/tests/examples.rs`). To check one by hand:

```bash
cargo run -p zenkey-model --bin zk2 -- contract lint examples/zk2/walkthrough/nav.v2.toml
```

**Their history.** [`.history/`](.history/) is the history root (`spec/core.md`
§9.7) of every example in this tree, whatever its directory: a contract's
history is `.history/<iface>/`, found by its interface id. The same test
requires every example's current revision to be published there, and to be
`compatible` with every earlier revision of its interface. After an
intended change, publish the new revision:

```bash
cargo run -p zenkey-model --bin zk2 -- contract bundle <file> --history examples/zk2/.history
```

| Directory | What it is | Issue |
|---|---|---|
| [`walkthrough/`](walkthrough/) | The r3 walkthrough interfaces: `nav.v2`, `twist_cmd.v1`, `thruster.v1`, `camera.v1`, `detections.v1`, `mission_plan.v1`, `geo.v1`. `health.v1`, written here first, is a profile's standard contract since #721: [`spec/profiles/health/health.v1.toml`](../../spec/profiles/health/health.v1.toml), published in `spec/profiles/.history/` (its revision 1.0 stays in this tree's `.history/`, which is append-only) | #608 |
| [`tcgui/`](tcgui/) | The pilot: tcgui's v1 `tc.toml`, mapped | #589 |
| [`zenoh-modem/`](zenoh-modem/) | zenoh-modem's management contract, mapped | #623 |
| [`zensight/`](zensight/) | ZenSight's 22 registries, mapped, with a representative cut | #622 |
| [`shapes.md`](shapes.md) | Deployment shapes: natural system/service names (S8 on paper) | #604 |
| [`acl/`](acl/) | Access-control enrollments (spec §11) for the walkthrough's vehicle router and the tcgui pilot: principals, the services, archives and tools they run, their bindings and calls; and the vehicle router's face policy toward the ground (`walkthrough.face.toml`, `link.v1`). `zenctl acl gen` plans them; `*.enrollment.toml` and `*.face.toml` are deployment files, not contracts | #612, #769 |
| [`link/`](link/) | `link.v1`'s scenarios as an example: the `radio.v1` contract, every kind exposed in part, with its enrollment and the lab router's face policy. `zenctl acl gen --face-policy` compiles them into the `access_control` and `downsampling` blocks; `zenctl check face` judges a router's block against them | #769 |

## The authoring format (draft 7, r3.3)

**Draft 1** applies r3.3's decisions (D1–D26, `docs/zk2/architecture.md`
§0.3) to draft 0, which the mappings were first written in. `zenkey-model`
implements it (#608): [`spec/contract.schema.json`](../../spec/contract.schema.json)
is generated from its authoring types, and its lints carry stable codes
(`zenkey_model::diag::CODES`, one fixture per code in
[`spec/conformance/contracts/`](../../spec/conformance/contracts/)). **Changes
from draft 0 are marked ✱.** What implementing it settled is listed
[at the end](#what-implementing-draft-1-settled-608).

**Draft 2** (core 0.57, #937) is draft 1 plus one spelling:
`cardinality = "unbounded"`, the name of the no-ceiling value, marked ✱✱.
It resolves to 4294967295, so a contract that writes it has the canonical
form and the fingerprint of one that writes the number
([`ok-cardinality-unbounded`](../../spec/conformance/contracts/ok-cardinality-unbounded.toml)).
The canonical form did not change, so its `format` tag is still
`zk2-contract/draft-1`, and no published fingerprint moved.

**Draft 3** (core 0.75, #979) adds the `packed` type kind (core §7.6):
`[schemas] packed` lists packed files, strict JSON whose `types` are
records of bit fields, and a type reference reads `packed:Name` or
`packed:stem#Name`. A packed type is a stream's, a state's or an event's,
never an explicit stream's, an attachment or an operation's (E044). A
contract that lists no packed file has the canonical form it had, so the
`format` tag is still `zk2-contract/draft-1` and no example's fingerprint
moved.

**Draft 4** (core 0.83, #981) adds a resource's `frame` table (core §7.7):
a plain stream of a packed type that carries records, each a delta of the
one before it or a full record. It is a plain stream's alone, with no
template parameter (E046) and a packed type (E047), and it is never
defaulted. E048 to E050 bound its values, its deadbands and its timing.

**Draft 5** (core 0.122, #1212) adds an operation's `expires_ms` (core
§5.1, O8): each call is void that long after it is made, and its owner
refuses one that arrives later. An operation's alone, never defaulted
(E052).

**Draft 6** (core 0.134, #1271) adds `[schemas] standard`: a profile's
standard schema named by a revision's artifact id, in place of a copy of
its file (core §9.4). The tools hold the files. A contract that names one
has the fingerprint of the one that listed the copy, so a published
contract can drop its copy with no new revision.

**Draft 7** (core 0.137, #1248) adds `[annotations]`: the contract's own
annotations, which no default resolves onto a resource (core §9.3). A
service's tables are written there: `alarms.rules`, `health.reasons`,
`health.details`, `health.codes` and `redundancy.election`. One of them on
`[defaults]` or on a resource is E054. A contract that writes the table
holds it once in its canonical form, as the member `annotations`, and
states the `format` tag `zk2-contract/draft-2`. It is the first draft to
move the tag ([`ok-annotations-no-resource`](../../spec/conformance/contracts/ok-annotations-no-resource.toml)).

None of them changed the canonical form of a contract that does not use it. A
contract with no `[annotations]` still states `zk2-contract/draft-1`, at the
fingerprint it had.

### One file per interface major

Each interface lives in `<name>.v<major>.toml`, next to the schema sources
it references:

```text
<dir>/
  <name>.v<major>.toml       the contract
  proto/<name>/v<major>/     protobuf sources (package <name>.v<major>, recommended)
  schemas/                   JSON Schema sources (2020-12, the zk2 subset)
```

### `[interface]`

```toml
[interface]
name    = "nav"               # [a-z][a-z0-9_]* segments, dot-separated ("acme.nav"); never ends in .v<int>
major   = 2                   # the key chunk is "<name>.v<major>": nav.v2
minor   = 1                   # an informative label; CI keeps it monotonic; not in the fingerprint
summary = "Navigation solution of one vehicle"   # documentation: not in the fingerprint
uses    = ["freshness.v2"]    # the profiles whose annotations this contract uses (in the fingerprint)
```

### ✱ `[defaults]` and `[defaults.<kind>]` (D2)

```toml
[defaults]                    # every resource
annotations = { "freshness.ttl_s" = 60 }

[defaults.stream]             # every kind = "stream" resource
priority = "data_low"
encoding = "cbor"
```

A resource's own field overrides a default. Defaults are expanded *before*
canonicalization, so the fingerprint is the same whether a value is
defaulted or written out.

### `[annotations]` (draft 7)

```toml
[annotations]                 # the contract's own: merged onto no resource
"redundancy.election" = "claim"
```

What a profile reads of the contract as a whole is written here, once: a
service's alarm rules (`alarms.v2` §4), its health words (`health.v2`
§2.10) and its election (`redundancy.v1` §2.2). The canonical form holds
it once, at the contract's level, so a contract may declare a table and no
resource. One of those keys on `[defaults]` or on a resource is E054, and
so is a resource's key written here (core §9.3, Appendix D).

### `[schemas]`

```toml
[schemas]
protobuf   = ["proto/nav/v2/nav.proto"]   # proto2/proto3 only (no editions yet)
jsonschema = ["schemas/nav.json", "../../../spec/profiles/telemetry/telemetry.v1.json"]   # a profile's standard schema, by its path
packed     = ["packed/sensor.json"]            # draft 3: packed records (core §7.6), stem `sensor`

[schemas.standard]                             # draft 6: a profile's standard schema, by name and revision
"config.v2" = "sha256:6819fbf04ab3a42f44164e8496d72ffa62469fd11e47b47574ab66ba20513dd0"
```

Write a wrong id and the lint (E029) lists the revisions there are, oldest
first. A profile's §3 says what each holds. A copy listed as a file is
still valid. One edited by hand is no revision of the profile's, and draws
W109.

**Type references**, used by `type`, `attachment`, `request`, `response`,
`error` and `summary`:

| Spelling | Means |
|---|---|
| `"nav.v2.Position"` | a protobuf message, fully qualified, defined in a listed `.proto` file. The well-known types (`google.protobuf.Empty`, …) are always available. |
| `"packed:Reading"`, `"packed:sensor#Reading"` | draft 3: `types/Reading` in a listed packed file, unique across them, or in the one whose stem is `sensor` (core §7.6, §9.4). |
| `"json:Status"` | the `$defs/Status` definition. ✱ The name must be unique across the listed files (lint). |
| ✱ `"json:telemetry.v1#telemetry.v1.Point"` | the qualified form: `$defs/telemetry.v1.Point` in the listed file whose stem is `telemetry.v1`. This is how a contract refers to another interface's type, or to a profile's type, which is the profile's by its artifact's id (D7; core §10 point 1, 0.35). The unqualified `json:telemetry.v1.Point` resolves the same when no other listed file defines the name. |
| `{ raw = "image/jpeg" }` | opaque bytes of a media type. Generic tools show the type and size and never decode it. |
| ✱ `{ raw = "video/*", media_param = "codec" }` | a raw family. The sample's `Encoding` carries the concrete subtype, and `media_param` ties it to a template parameter (D6). |

✱ **A cross-file `$ref`** may point only at listed files, which are bundled.
**A type's identity** is (kind, name, artifact sha256).

### `[resources."<template>"]`

The table key is the **resource template**: the resource path below the kind
chunk.
- **Literal chunks** follow v1's charset: `[a-z0-9]([a-z0-9._-]*[a-z0-9])?`.
- **`{name}`** is one chunk. Its value is slugged injectively (v1's `x-` rule).
- **`{name...}`** is a *rest* parameter: one or more chunks, each slugged.
  It may only be the **last** segment.
- ✱ **Uniqueness and precedence (D1).** Two templates under the same kind
  token may not have the same *shape* (literal/parameter positions).
  Overlapping templates are allowed. A key resolves most-literal-first,
  chunk by chunk: literal > `{p}` > `{p...}`. A lint warns when overlapping
  templates carry different types. The same shape under different kind
  tokens is allowed, because their keys differ.
- ✱ **Occurrences are their own kind (D3).** Draft 0's `{occurrence}`
  parameter is gone; use `kind = "event"`.

**Fields for every kind:**

| Field | Values | Notes |
|---|---|---|
| `kind` | `"stream"` \| `"state"` \| ✱ `"event"` \| `"operation"` | The key's kind chunk is `stream`/`@stream`, `state`/✱`@state`, ✱`events`, or `@op`. |
| `doc` | string | Documentation; not in the fingerprint. |
| `params` | `{ <name> = "string" \| "uint" \| "path" }` | Required when the template has parameters. `path` is for `{x...}` only. |
| `cardinality` | integer \| ✱✱ `"unbounded"` | **Required** when the template has a parameter: the contract's ceiling on the population, the most members one instance will hold. ✱✱ `"unbounded"` is no ceiling (core §2.2), the same as writing 4294967295; any other string is refused (E000). ✱ An instance's descriptor may declare a lower one (D8). |
| ✱ `epoch` | parameter name | Per-member continuity epochs: the implementation holds a member token per value of that parameter, cycled on discontinuity (D9). |
| `optional` | bool (default false) | An implementation may declare the resource unavailable. |
| ✱ `gate` | `"build:<n>"` \| `"config:<n>"` \| `"capability:<n>"`, or a list of them (AND) | Only with `optional = true`. Names are `[a-z0-9][a-z0-9_.-]*`. Draft 0's `feature:` is now `build:` (D4). |
| ✱ `deprecated` | `{ since = <minor>, replaced_by = "<template>", reason = "…" }` | Fingerprinted; still served until the next major (D17). |
| `annotations` | table | Keys are `<profile>.<key>`; the profile must be listed in `uses`. |

**Stream, state and event:**

| Field | Values | Default |
|---|---|---|
| `type` | type reference | required |
| `attachment` | type reference | none |
| ✱ `encoding` | `"json"` \| `"cbor"` (jsonschema types only; protobuf is always binary) | `"json"` (D5) |
| ✱ `attachment_encoding` | as `encoding` | the same rule as the payload, from the attachment type's own kind |
| `explicit` | bool, stream ✱and state | false. `true` gives the `@stream` / ✱`@state` token: never on ambient selectors. |
| `reliability` | `"best_effort"` \| `"reliable"` | stream / `@stream`: best_effort; state, event: reliable |
| `congestion` | `"drop"` \| `"block"` | stream / `@stream`: drop; state, event: block |
| `priority` | `real_time` \| `interactive_high` \| `interactive_low` \| `data_high` \| `data` \| `data_low` \| `background` | stream: data; `@stream`: data_low; state, event: data |
| `express` | bool | false |
| ✱ `history` | `false` \| `true` \| `{ depth = <n>, miss_detection_ms = <ms> }` | false. zenoh-ext advanced pub/sub, on plain stream and state only; `true` means depth 1 (D20). |
| ✱ `rate` | `"rare"` (≤ 1/h) \| `"low"` (≤ 1/min) \| `"burst(<n>/h)"` | event only, required |
| `retention` | duration (`"7d"`) | event only, required: how far back a replay GET may reach. The cardinality is rate × retention. |
| `frame` | `{ records = <n>, step_ms = <ms>, jitter_ms = <ms>, keyframe_every = <n>, deadband = { <field> = { delta = "<decimal>", max_records = <n> } } }` | draft 4, a plain stream of a packed type with no template parameter only: none. `records` is 1 to 256, 1 when absent; `step_ms` is given exactly when `records` is above 1; `keyframe_every` is 1 to 65,536, 1 when absent (core §7.7, E048). |

**Operations** (the key is `…/@op/<template>`):

| Field | Values | Default |
|---|---|---|
| `request` / `response` | type reference | required. ✱ A request type SHOULD NOT repeat a template parameter (lint, D21). |
| `error` | type reference | none. The `app` error detail, carried in the core envelope. |
| `idempotent` | bool | false |
| `fanout` | `"forbidden"` \| `"allowed"` | forbidden |
| `serving` | `"exclusive"` \| `"replicated"` | exclusive. `replicated` requires `idempotent = true`. |
| `replies` | `"one"` \| `"many"` | one |
| ✱ `summary` | type reference | none. With `replies = "many"`, each replier ends with one summary reply: partial, scanned, cursor (D10). |
| `timeout_ms` | integer | none (the caller's default) |
| `expires_ms` | integer, 1 to 2^32 − 1 | draft 5: none. Each call is void that many milliseconds after it is made (core §5.1, O8; E052). |
| `priority` | as above | interactive_high (a recommendation; replies inherit the caller's QoS) |

### `[requires.<role>]`

A requirement: data that reaches this interface's implementers from bound
providers (P3, §3.4).

```toml
[requires.cmd]
interface   = "twist_cmd.v1"
resources   = ["cmd"]          # what is consumed (default: everything)
cardinality = "many"           # "one" | "many"
optional    = false
doc         = "Velocity commands, arbitrated by priority."   # ✱ documentation (G23); not in the fingerprint
annotations = { "arbitration.policy" = "priority" }
```

### ✱ Interim profile vocabularies (D19)

Until each profile's spec ships its own table (#613), these are the
annotation keys contracts may use. Each key is `<profile>.<key>`, and its
profile must be listed in `uses`.

| Profile | Keys |
|---|---|
| `freshness.v1`, `freshness.v2` | `ttl_s` (seconds; `0` = never stale). The adopters' contracts and the walkthrough's list `freshness.v2` (#978), whose owner confirms a state by its heartbeat where `freshness.v1`'s re-puts it; `link/radio.v1` keeps `freshness.v1`, as `link.v1`'s scenarios state it |
| `timing.v1` | `period_ms`, `deadline_ms`, `lifespan_ms` (whole milliseconds, meaningful on a stream): published by [`timing.v1`](../../spec/profiles/timing/v1.md) §4 (core 0.53), unchanged from the interim row. A deadline is judged on the reader's monotonic clock, and a lifespan against the owner's stamp only on a clock bound the deployment states, never the HLC's delta |
| `telemetry.v1` | `kind` (`counter` \| `gauge` \| `histogram` \| `text` \| `boolean` \| `binary`), `unit` (UCUM SHOULD, compared byte for byte), `buckets` (iff `histogram`), `semantic`: published by [`telemetry.v1`](../../spec/profiles/telemetry/v1.md) §4 (core 0.35), which also holds the standard schema, `telemetry.v1.Point` among it |
| `link.v1` | `exposure` (`host` \| `link`, default `host`): published by [`link.v1`](../../spec/profiles/link/v1.md) §4 (core 0.29), which dropped `downsample_ms`, a face's rate being its face policy's `interval_s` |
| `arbitration.v1` | `policy`, on a requirement of cardinality `many` (`priority`; `freshest` and `lease` reserved, invalid at 1.0): published by [`arbitration.v1`](../../spec/profiles/arbitration/v1.md) §4 (core 0.54), unchanged from the interim row. A role carrying it is arbitrated: its consumer follows the first eligible provider in the binding's order, eligible while the provider stream's `timing.v1` deadline holds and its interface token is not heard withdrawn, and holds the dead-man when none is |
| `desired.v1` | `target_param` (one template parameter, or two, the first bound to `self.system` and the second to `self.service`; every parameter of the template named): published by [`desired.v1`](../../spec/profiles/desired/v1.md) §4 (core 0.36), which retired `target`, the binding saying which identity fills each, and which also holds the standard schema, `desired.v1.Report` among it |
| `alarms.v1` | none: published empty by [`alarms.v1`](../../spec/profiles/alarms/v1.md) §4 (core 0.34), which dropped `severity_default`, every document carrying its severity. The key recipe is fixed by the profile (§2.2), not annotated |
| `media.v1` | `tiers` (list), `tier_param` (template parameter naming the tier), `frame_clock` (`capture` \| `encode`, or the FrameMeta clock field), `control` and `receiver_report` (bool: mark the stream-control and receiver-feedback operations) |
| `views.v1` | `document` (`sha256:…` of a presentation artifact carried in the bundle's `extras`) |
| `redundancy.v1` | `election` (`claim` \| `external`, default `claim`; written once in `[annotations]`): published by [`redundancy.v1`](../../spec/profiles/redundancy/v1.md) §4 (core 0.39), unchanged from the interim row. An interface whose contract lists the profile in `uses` is governed; its standby is marked in the descriptor (`"standby": true`, core §3.3) |

### What stays out of the contract

- **Deployment facts:** the system and service names, bindings, link face
  policy (`link.v1` §2.1; exposure per principal is not in its text 0.1,
  §2.14).
- **Instance facts:** the capabilities held, the unavailable exceptions, a
  lower cardinality. These are the descriptor's.

### What implementing draft 1 settled (#608)

Writing `zenkey-model` turned these open points into rules. The examples
follow them, and the fixtures pin them.

- **Protobuf sources.** `[schemas] proto_include` lists the import roots,
  relative to the contract (default: `proto/` when it exists, else the
  contract's directory). A message resolves to the *listed* file that
  defines it; a type defined only by an imported file must be listed too.
  `google.protobuf.*` is always available.
- **Encodings exist only for JSON Schema types.** On a protobuf or raw
  type, `encoding` is ignored with a warning (W103), and so is
  `attachment_encoding`. **An operation takes `encoding` too**, and it
  applies to every JSON Schema type the operation names (request,
  response, error, summary).
- **Cross-file `$ref` in a bundle** resolves by the referenced file's stem,
  so stems are unique per contract (E024).
- **`cardinality` is for templates with parameters** (E014 otherwise). On
  an event it bounds the template's own parameters, and the key population
  is cardinality × rate × retention.
- **A rest parameter's type is `path`, and `path` is only a rest
  parameter's** (E012).
- **Defaults apply where their field is legal:** `[defaults] history = true`
  skips `@stream`, events and operations. A field in `[defaults.<kind>]`
  that the kind does not take is an error (E014, E019).
- **Small rules:**
  - `retention` is `<n>s|m|h|d|w`;
  - `history.depth` is at least 1 (E034);
  - `summary` needs `replies = "many"` (E033);
  - `deprecated.since` cannot exceed `minor` (E031);
  - a requirement's `cardinality` defaults to `"one"`, and `resources = []` is refused (E030).
- **Annotation keys are checked** against the interim vocabularies above
  (W105).
