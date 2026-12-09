# Implementing a consumer and a caller from the spec alone

This page is informative. It states no rule, and it changes none. The
texts it points to are the authority: [`core.md`](core.md),
[`observer.md`](observer.md) and each profile's text. Where this page and
a text disagree, the text is right, and the difference is worth a finding
([below](#reporting-a-finding)).

**Who it is for.** Someone who writes a consumer and a caller in another
language, with no Rust linked. The example kept in mind is a process that
sets a radio's configuration and reads its state, written in C or C++. It
calls operations, and it reads state, streams and events. It owns no key.
The Rust implementation is called the reference below.

**What it answers.**
- Which sections bind such an implementation, in the core and in five
  profiles.
- Which fixtures it runs, and who wrote their expected values.
- Where it reports a place the spec left it guessing.

## The two classes

Conformance is claimed by role
([core §12](core.md#12-conformance-classes)). An implementation that
receives an owner's data through a binding plays the consumer role. One
that calls an operation plays the caller role. The process above plays
both, and claims both classes.

Each class holds three kinds of rule:
- **Its role's rules.** [`RULES.md`](RULES.md) lists those stated with a
  keyword, under [Consumer](RULES.md#consumer) and
  [Caller](RULES.md#caller).
- **The static rules,** each where the implementation does what the rule
  governs. Building a key is such an act, and so is parsing an envelope.
  `RULES.md` lists them under
  [Implementation](RULES.md#implementation-the-static-rules).
- **A reader's rules,** where it reads presence, state or the admin space
  and concludes from what it read. They are `observer.md`'s, and
  `RULES.md` marks each one *reader*.

A profile is a class of its own. An implementation claims it by following
the profile's rules for the roles it plays.

`RULES.md` indexes the core and `observer.md`. It lists no profile's
rule, and no rule stated without a keyword. The tables below name
sections, so they reach both.

**Reading the tables.** "yes" means the class reads the section. "if"
means it reads it only in the case the last column names. A dash means
the section is not that class's. A profile's table has one column,
"Who". It names the class: "consumer", "caller" or "both".

## The core

| Section of [`core.md`](core.md) | Consumer | Caller | Why |
|---|---|---|---|
| [§0 Conventions](core.md#0-conventions) | yes | yes | The keywords, the roles and the evidence tags that every other section uses. |
| [§1.1 Key forms](core.md#11-key-forms), [§1.2 Lexical rules](core.md#12-lexical-rules) | yes | yes | It builds the keys it subscribes to, GETs and calls, and parses the keys it receives. |
| [§1.3 Kind tokens](core.md#13-kind-tokens) | yes | yes | A selector with no verbatim chunk delivers no `@state` or `@stream` sample, and reaches no `@op` key. |
| [§1.4 Slugging](core.md#14-slugging) | if | if | A template with parameters: each value is slugged into its chunk, and read back from it. |
| [§1.5 Identity](core.md#15-identity) | yes | yes | What a system, a service and an instance are. A new instance writes under a new run. |
| [§1.6 Namespaces and base-relative keys](core.md#16-namespaces-and-base-relative-keys) | yes | yes | Keys start at `zk2`. A deployment's prefix is the session's namespace. |
| [§1.7 Coexistence](core.md#17-coexistence) | yes | yes | No selector matches two majors of an interface. |
| [§2.1 Patterns](core.md#21-patterns) | yes | yes | The four kinds of resource, and what each is in Zenoh. |
| [§2.2 Templates](core.md#22-templates) | yes | yes | A resource's path is built from its template. A consumer also resolves a received key to its template. |
| [§2.4 QoS](core.md#24-qos) | – | yes | Its last item alone: a call's priority is the caller's to apply. |
| [§2.5 Advanced publication](core.md#25-advanced-publication) | if | – | It reads a resource's history. |
| [§2.6 Events](core.md#26-events) | if | – | It reads events: the replay's filter and its order, and a sample that carries no event. |
| [§3.1 Requirements](core.md#31-requirements), [§3.2 Binding rules](core.md#32-binding-rules) | yes | – | R4 to R7 are a consumer's, with the resolving of `self.system`. R1 and R2 say what its configuration gives it. |
| [§3.3 The descriptor record](core.md#33-the-descriptor-record) | if | if | It reads a descriptor: the GET, the revision an owner names for an interface, and the compact form. |
| [§4.1 Zenoh facts this section relies on](core.md#41-zenoh-facts-this-section-relies-on) | yes | – | What each consolidation does to a GET's replies, and who stamps what. |
| [§4.2 Rules for owners and consumers](core.md#42-rules-for-owners-and-consumers) | yes | – | S4's GET, a late joiner's seed and its merge, snapshots and the omission rule, and a conditional read. |
| [§4.3 Runs and sequence numbers (S7)](core.md#43-runs-and-sequence-numbers-s7) | yes | – | The in-band stamp, and the consumer rule that orders a key's values. |
| [§4.4 Archives](core.md#44-archives) | if | – | It reads last-known state (S5, S6). |
| [§5.1 Rules](core.md#51-rules) | – | yes | The call (O1, O2), retries (O4), silence (O5), a partial fan-out (O6), call metadata and deadlines (O7, O8), and the forms a request and a reply travel in. |
| [§5.2 Errors](core.md#52-errors) | – | yes | The codes, the error form, and telling an owner's error from the transport's. |
| [§7.1 Type identity](core.md#71-type-identity), [§7.2 Encodings and rendering](core.md#72-encodings-and-rendering) | yes | yes | How a contract names a type, and which `Encoding` a sample or a call's form carries. |
| [§7.5 The zk2c envelope](core.md#75-the-zk2c-envelope) | yes | yes | A consumer parses the envelope of each put and delete, a snapshot's page and a held stamp. A caller writes a request, and parses a value or an error. |
| [§7.6 Packed records](core.md#76-packed-records) | if | if | A type it reads or writes is packed. |
| [§7.7 Frames](core.md#77-frames) | if | – | It reads a frame resource: how a reader reads a frame, and each field's state. |
| [§8.1 Tokens](core.md#81-tokens) | yes | yes | Every instance holds an instance token, a pure consumer's included. The timeouts are the caller's own. |
| [§8.4 Contract retrieval](core.md#84-contract-retrieval) | if | if | It retrieves a bundle from the bus, or holds one for others. |
| [§8.5 Constrained faces](core.md#85-constrained-faces) | if | if | It reads or calls across a constrained face: subscriptions by exact key, a subscription declared again with its repair, a state GET across the face. |
| [§8.6 The deployment catalog](core.md#86-the-deployment-catalog) | if | if | It is given a catalog: the epoch a packed `time` counts from, and the index a compact form carries. |
| [§9.5 The canonical form and the fingerprint](core.md#95-the-canonical-form-and-the-fingerprint), [§9.6 Bundles](core.md#96-bundles) | if | if | With §8.4: the steps that verify a bundle, and the fingerprint the last step compares. |
| [§11.1 Grant shapes](core.md#111-grant-shapes) | if | if | Its deployment runs access control: the Consume and Call grants, a snapshot's key, and no subscriber-detection token. |
| [§12 Conformance classes](core.md#12-conformance-classes) | yes | yes | What a class holds, how a static rule binds, and the constrained level. |
| [Appendix E. Fixture formats](core.md#appendix-e-fixture-formats) | yes | yes | Each fixture file's format, in brief. |

A rule that rests on a fact about Zenoh cites Appendix B. Read the cited
fact with its rule: the appendix is not read whole.

### What it can skip

The rules of these sections bind other roles. An implementation that
owns no key, and holds its contracts from its build, does nothing they
govern.

| Section | Whose it is |
|---|---|
| [§2.3 Resource attributes](core.md#23-resource-attributes) | A contract's author and an owner: what a resource declares. |
| [§2.7 The population budget](core.md#27-the-population-budget) | An owner's bound, and a tool's readings of it. |
| [§6 Ownership and serving](core.md#6-ownership-and-serving) | An owner and a deployment. |
| [§7.3 The JSON Schema subset](core.md#73-the-json-schema-subset) | Whoever lints a contract. |
| [§7.4 Shared memory](core.md#74-shared-memory) | An owner and a deployment. |
| [§8.2 Start-up order](core.md#82-start-up-order) | An owner. |
| [§8.3 The presence budget](core.md#83-the-presence-budget) | A deployment. |
| §9.1 to §9.4, [§9.7](core.md#97-history-and-retention), [§9.8](core.md#98-compatibility) | Whoever writes, lints, publishes or classifies a contract. |
| [§10 Extension points for profiles](core.md#10-extension-points-for-profiles) | A profile's author, and a contract's. |
| [§11.2](core.md#112-compiling-grants), [§11.3](core.md#113-facts-a-deployment-designs-around) | A deployment, and the generator of its access control. |
| §13, Appendix A, Appendix C, Appendix D | Open items, rationale, the evidence index and the authoring fields: read on need. |

In the sections it does read, the sentences whose subject is an owner
are not its own either. They say what it will receive.

## `observer.md`

`observer.md` binds a consumer and a caller only where they read
presence, state or the admin space and conclude from it
([observer §0](observer.md#0-conventions)).

| Section of [`observer.md`](observer.md) | Consumer | Caller | Why |
|---|---|---|---|
| [§0 Conventions](observer.md#0-conventions) | yes | yes | Whom the text binds, and what a reader is. |
| [§2 Silence is never a verdict](observer.md#2-silence-is-never-a-verdict) | yes | yes | An empty reply set and a silent GET establish nothing. |
| [§3.1 Handlers](observer.md#31-handlers) | – | if | It makes a liveliness GET on a session that holds a liveliness subscriber. |
| [§3.3 Possibly incomplete](observer.md#33-possibly-incomplete), [§3.5 A session cut off](observer.md#35-a-session-cut-off), [§3.6 Absence](observer.md#36-absence), [§3.7 The watch session](observer.md#37-the-watch-session), [§3.9 What a complete read covers](observer.md#39-what-a-complete-read-covers) | if | if | It waits on presence, or concludes that a provider is absent. Only a complete read shows absence. |

The rest is a tool's: the judgement shape, the admin space, windows and
the budget, split-brain, decoding for display, and what a tool tells a
person.

## The profiles

A profile's rules name the roles they bind, in the core's words. These
five say reader, subscriber or late joiner where a consumer reads.

Each of the five keeps its first major's rules by reference. A section
that names `v1 §n` is read with that section of the profile's `v1.md`.

Every profile text has the same shape: §0 its conventions, §1 its
extension points, §2 its rules, §3 its contract, §4 its vocabulary, and
§5 what a tool may conclude. §1 says how the profile extends the core,
which a contract's author needs first. §5 is written for a tool, and it
is the plainest statement of what a reading establishes. The profiles'
[index](profiles/README.md#index) gives each one's status.

Only `config.v2` declares operations. A caller reads the other four as a
consumer does, or not at all.

### `config.v2`

[`profiles/config/v2.md`](profiles/config/v2.md). A config contract
declares a record, one `set` per settable group, and the operations that
confirm, cancel, extend and persist a change.

| Section | Who | Why |
|---|---|---|
| §0 Conventions | both | Its terms, and how `config.v1`'s rules are read over the record. |
| §2.1 Who implements it | both | How a configurable service and its config interface are found. |
| §2.2 The schema, in the contract | both | The declaration `config.groups`, a group's type, and how a value is spelt and compared. |
| §2.3 The record | both | The state it reads, field by field, and the order in which a reader refuses one. |
| §2.4 The classes | caller | Which groups have a `set`, and when a `set` answers. |
| §2.5 Validating a set | caller | The request, the refusals it can meet and their order, and the error form. |
| §2.6 Changes and their tokens | caller | The token it sends back to confirm, cancel or extend. |
| §2.7 One pending change | both | How the record shows the groups of a pending change. |
| §2.8 The window, the floor, and time | caller | `confirm_s`, the deadline, and times counted from the deployment epoch. |
| §2.9 Applying, and every reply | caller | Every reply is the record, with its as-of mark. A dry run's record is never held as the owner's state. |
| §2.10 Confirm, cancel and extend | caller | The request of the three, and their reply. |
| §2.11 The deadline and the undo | both | The undo at the deadline the record states, where no confirm came. |
| §2.12 A restart is a rollback | both | The instance number tells a restart. |
| §2.13 Persist | caller | The optional operation that makes a change survive a restart. |
| §2.14 Idempotency keys | caller | A retry with the same key and bytes gets the first answer. |
| §2.15 Sensitive values | both | A sensitive parameter is written, and never read back. |
| §2.16 The startup allowlist | both | A group's `writable` bit. |
| §2.17 The change event | consumer | It reads the event `change`: its type, and the order of its edits. |
| §2.19 Constrained faces | both | A caller holds the current record from each reply. Silence is no verdict. |
| §2.21 Access control | caller | Each `set` is one concrete key to grant. |
| §3 The contract | both | The resources, and the derived types `Record`, `Set<T>`, `Control` and `Error`. |
| §4 Vocabulary | both | The closed vocabularies, and how an unknown value is shown. |
| §5 What a tool may conclude | caller | How "did my change land?" is answered from a reply, the record and the event. |

It can skip §2.20 and the two appendices, and §2.18 unless it writes a
desired document. In every section above, the rules whose subject is an
owner are the owner's.

### `freshness.v2`

[`profiles/freshness/v2.md`](profiles/freshness/v2.md). The contracts of
`config.v2`, `health.v2` and `alarms.v2` use it: an owner confirms its
state by a heartbeat, and a reader ages each member from its last
confirmation.

| Section | Who | Why |
|---|---|---|
| §0 Conventions | consumer | Heartbeat, collection, view, confirmation and class. |
| §2.1 to §2.3 | consumer | A resource's horizon, which kinds have one, and a resource that has none. |
| §2.4 The owner's obligation | consumer | For what a heartbeat covers and when it comes. Its rules bind an owner. |
| §2.5 A subscriber's age | consumer | The rule by which a heartbeat confirms a member, a lost or late heartbeat, and the re-read. |
| §2.6 A GET reader's age | consumer | A snapshot's entry aged from its confirmation. |
| §2.7 and §2.8 | consumer | Several observations of one member. Archives only if it reads one. |
| §2.9 Constrained faces | consumer | A fresh heartbeat is liveness evidence across a face. |
| §2.10 Clock ahead | consumer | A heartbeat's time while its owner's clock guard holds. |
| §2.11 Stale is a finding, never "down" | consumer | What it may say of a stale member. |
| §3 Contract | consumer | The two heartbeat keys it subscribes to. |
| §4 Vocabulary | consumer | `freshness.ttl_s`. |

### `health.v2`

[`profiles/health/v2.md`](profiles/health/v2.md). A status, its checks
and a stream of faults, in packed records.

| Section | Who | Why |
|---|---|---|
| §0 Conventions | consumer | Level, record, word and table. |
| §2.1 The levels | consumer | An absent service has no level. |
| §2.2 Aggregation | consumer | Reading the status and the checks as of one instant. |
| §2.3 Who puts what, and when | consumer | For what `since` and `at` say. Its rules bind an owner. |
| §2.4 Freshness, and what a fresh status vouches for | consumer | A stale status, and how a late joiner reads. |
| §2.5 A clock running ahead | consumer | Its reader's half: which heartbeats answer the clock question. |
| §2.6 Unknown levels | consumer | `unknown` and a refused record are never `ok`. |
| §2.7 The tokenless set | consumer | Providers are found by instance tokens and descriptors. |
| §2.8 Constrained faces | consumer | What crosses, and what a far reader may conclude. |
| §2.10 Words | consumer | A reason, a detail and a code as numbers, and the tables that name them. |
| §2.11 What a reader concludes, in order | consumer | The steps that answer "is this service healthy?". |
| §2.12 Beside `health.v1` | consumer | A service is read by the major its descriptor lists. |
| §3 Contract | consumer | The three resources and their packed types. |
| §4 Vocabulary | consumer | A service's own tables. |

It can skip §2.9.

### `alarms.v2`

[`profiles/alarms/v2.md`](profiles/alarms/v2.md). One packed record per
alarm, on a slot, and its words where no table names them.

| Section | Who | Why |
|---|---|---|
| §0 Conventions | consumer | Slot, record, identity, alert key, table and words. |
| §2.1 Who implements it | consumer | A service's alarms are read by the major its descriptor lists. |
| §2.2 Slots | consumer | The key of an alarm's record, and the alert key as its identity. |
| §2.3 The framing, and the sanitizing step | consumer | It derives an alert key from an alarm's words. |
| §2.4 The record, and its words | consumer | The record's fields, and whether a slot's words are its alarm's. |
| §2.5 The lifecycle | consumer | For what each act puts, and `at` as the acknowledgement's identity. Its rules bind an owner. |
| §2.6 Reading transitions | consumer | The state is the record's, read by identity. |
| §2.7 Confirmation: the heartbeat's bit | consumer | The horizon, and which slots a heartbeat confirms. |
| §2.11 Constrained faces | consumer | One snapshot establishes a far owner's alarms. |
| §2.12 References from other interfaces | consumer | It finds an alarm from a reference. |
| §2.13 The tokenless set | consumer | Owners are found by instance tokens and descriptors. |
| §2.14 What a reader concludes of one alarm | consumer | The steps that answer "is this alarm firing?". |
| §2.15 What a reader concludes of an owner's alarms | consumer | When an owner's alarms are known whole, and "is anything firing?". |
| §2.16 Reporting changes | consumer | It reports changes, as a notifier does. |
| §2.17 Beside `alarms.v1` | consumer | A scope names owners, of either major. |
| §3 Contract | consumer | The two resources and their types. |
| §4 Vocabulary | consumer | A service's table of rules and labels. |

It can skip §2.8, §2.9 and §2.10.

### `telemetry.v2`

[`profiles/telemetry/v2.md`](profiles/telemetry/v2.md). A frame's fields
read as metric series. On a resource that is no frame resource,
`telemetry.v1`'s rules hold as written.

| Section | Who | Why |
|---|---|---|
| §0 Conventions | consumer | Series, series field, mirror, sample and width. |
| §2.1 to §2.15 | consumer | Its table says which of `telemetry.v1`'s rules a frame resource replaces. The others are read in `v1.md`. |
| §2.16 The declaration: `telemetry.series` | consumer | Which fields are series, and each one's kind and unit. |
| §2.17 The series | consumer | A series is the frame key and the field. |
| §2.18 Samples, and no value | consumer | Which records are samples. An omitted field is never 0. |
| §2.19 The epoch is the run | consumer | Two samples are of one epoch under one run. A rewind is a reset. |
| §2.20 A counter's width | consumer | A narrow counter is read in its serial window. |
| §2.21 Time, and the rate | consumer | A sample's time, and the time base of a rate. |
| §3 The standard schema | consumer | `telemetry.v1`'s, for a resource that carries a Point. |
| §4 Vocabulary | consumer | `telemetry.series`, beside `telemetry.v1`'s four keys. |

In §2.19, "The owner's obligations" bind an owner.

## The fixtures

A fixture is data: a JSON or TOML file, with the schema files some cases
load. None needs the reference to run. Each JSON fixture states its
format in its `description` member, and core Appendix E gives each
family's in brief. An implementation meets a family when it produces
every `expect` there ([`conformance/README.md`](conformance/README.md)).

Who wrote the expected values differs by family, and this page marks it:
- **Independent.** The tree says the values were written without the
  reference: by hand from the text, or by a reading of the text in Python
  that shares no code with it. The reference's test only compares them.
  A mismatch is then the implementation's reading, or the text's.
- **Blessed.** The reference's test rewrites the values from its own
  output when run with `ZK2_BLESS=1`, and a person reads the diff
  ([`README.md`](README.md)). So the values say what the reference does.
  A mismatch can be the reference's reading too, and is worth a finding
  either way.
- **Not established.** The tree does not say how the values were
  written.

A blessed family is still plain data. The Python implementation was
written from `spec/` and the examples, without the reference's code. It
runs the same files ([`impl/python/README.md`](../impl/python/README.md)).

### The core's families

Every family of [`conformance/README.md`](conformance/README.md) has one
row. A dash in both columns means that neither class needs it.

| Family | Checks | Consumer | Caller | Expected values |
|---|---|---|---|---|
| [`keys.json`](conformance/keys.json) | §1.1, §1.2 | yes | yes | Blessed. |
| [`slugs.json`](conformance/slugs.json) | §1.4 | if: a template with parameters | if: the same | Blessed. |
| [`templates.json`](conformance/templates.json) | §2.2 | yes | – | Blessed. |
| [`contracts/`](conformance/contracts/) | §9.1 to §9.5 | – | – | Blessed. Only an implementation that lints or fingerprints an authoring file runs it. |
| [`bundles/`](conformance/bundles/) | §9.6 | if: it retrieves bundles | if: the same | Blessed. The reference builds the bundle files too, and their refusal tags are written in its test. |
| [`sets/`](conformance/sets/) | §9.2 | – | – | Independent: by hand. A linter's. |
| [`history/`](conformance/history/) | §9.7 | – | – | Independent: by hand. A contract CI's. |
| [`descriptors/`](conformance/descriptors/) | §3.3 | if: `compact/`, where it reads a compact descriptor | if: the same | Mixed. `expect.json`, a checker's codes, is blessed, and neither class needs it. `compact/` is independent: a reading in Python, checked by a second. |
| [`errors/`](conformance/errors/) | §5.2, §7.5 | – | yes | Independent: a reading in Python, checked. |
| [`budget/`](conformance/budget/) | §2.7, observer §5 | – | – | Independent: by hand. An owner's bound and a tool's verdicts. |
| [`seed/`](conformance/seed/) | §4.2, §4.3 | yes | – | Independent. `merge.json` and `inband.json` by hand. `snapshot.json` by a reading in Python, checked by a second. `held.json` by two readings that shared no code, and one later case by hand. |
| [`envelope/`](conformance/envelope/) | §7.5, §5.1, §5.2 | yes: `vectors.json`, `carries.json`, `held.json` | yes: `vectors.json`, `calls.json` | Independent: by hand, or by readings in Python, as each file's description says. `tags.json` is a tool's. |
| [`heartbeat/`](conformance/heartbeat/) | §7.5 | if: a contract it reads uses `freshness.v2` | – | Independent: readings in Python, `times.json` and `owner.json` checked by a second. |
| [`packed/`](conformance/packed/) | §7.6 | if: a type it reads is packed | if: a type it writes or reads is packed | Independent: a reading in Python, checked. |
| [`snapshot/`](conformance/snapshot/) | §7.5 | yes: its `reads` | – | Independent: a reading in Python, and a second agrees. Its `writes` and `pages` are an owner's. |
| [`frame/`](conformance/frame/) | §7.7 | if: it reads a frame resource | – | Independent: a reading in Python, checked. |
| [`catalog/`](conformance/catalog/) | §8.6 | if: it is given a catalog | if: the same | Independent: by hand. |
| [`archive/`](conformance/archive/) | §4.4 | if: it reads last-known state | – | Independent: two readings that shared no code. |
| [`scope/`](conformance/scope/) | observer §7.5 | – | – | Independent: readings in Python, and four cases by hand. A tool's. |
| [`calls/`](conformance/calls/) | §5.1 | – | yes | Independent: two readings that shared no code. |
| [`repair/`](conformance/repair/) | §8.5 | if: it reads across a constrained face | – | Independent: a reading in Python. |
| [`compat/`](conformance/compat/) | §9.7, §9.8 | – | – | Not established. A classifier's. |

**Where each mark comes from.**
- **Independent:** the family's row in `conformance/README.md`, each
  file's `description`, and the comment above its test in
  `zenkey-model/tests/conformance.rs`. They say how the values were
  written, and the test holds no bless branch.
- **Blessed:** that file's tests of the five blessed rows, and of the
  descriptors' `expect.json`, each hold a bless branch. No other test
  there writes a fixture.
- **Not established:** the test of the last row only compares. Neither
  its README nor its `description` says how its classes were written.

Two files are run elsewhere: `tags.json` and the scope's file, by
`zenkey-fleet/tests/choice.rs` and `face_scope.rs`. Both only compare.

### The profiles' directories

A later major's fixtures sit one directory down, in `v2/`. The test
contracts beside some of them are inputs, with no expected value.

| Directory under `profiles/` | Text | Expected values | What a consumer or a caller runs |
|---|---|---|---|
| `config/conformance/v2/` | `config.v2` | Independent: a reading in Python, and a second read every record and request back. | Both: `derive.json`, and the reads of `records.json`. A caller: the error forms of `validation.json`. `window.json`, `lifecycle.json` and `redaction.json` state what an owner does. |
| `config/conformance/` | `config.v1` | Blessed. | Nothing of its own: its files hold the owner's rules that `config.v2` keeps. |
| `freshness/conformance/` | both majors | Mixed. `apply.json` and `late.json` are independent: readings in Python. `horizons.json`, `judgements.json` and `clock-trust.json` are blessed. | A consumer: all five. Each states a reader's judgement. |
| `health/conformance/v2/` | `health.v2` | Independent: two scripts of the text's drafter that share no code, and later cases by hand. | A consumer: every file, for its reads and its judgements. What a case writes is an owner's. |
| `health/conformance/` | `health.v1` | Blessed. | Only `rollups.json`, where it rolls services up as a tool does. |
| `alarms/conformance/v2/` | `alarms.v2` | Independent: two scripts of the text's drafter that share no code. Two cases of `slots.json` by hand. | A consumer: every file, for its reads and its conclusions. What a case writes is an owner's. |
| `alarms/conformance/` | `alarms.v1` | Blessed. | Only what `alarms.v2` cites as v1's: the alert key and a reference. |
| `telemetry/conformance/v2/` | `telemetry.v2` | Blessed. | A consumer: every file, for a frame resource. |
| `telemetry/conformance/` | `telemetry.v1` | Blessed. | A consumer: every file, for a resource that is no frame resource. |

The six other profiles are outside this page's reading list. Their
directories are marked all the same:

| Directory under `profiles/` | Expected values |
|---|---|
| `hostid/conformance/`, `timing/conformance/` | Blessed. |
| `link/conformance/` and its `v2/` | Blessed. Their descriptions name the cases that were written by reading the text. |
| `desired/conformance/` | Blessed, but `slices.json`: its test only compares, and nothing says how it was written. Not established. |
| `desired/conformance/v2/` | Independent: two scripts of the text's drafter, and later cases by hand. |
| `redundancy/conformance/`, `arbitration/conformance/` | Blessed. Their tests' comments say the values were first written from the text. |
| `redundancy/conformance/v2/` | Independent: two scripts of the text's drafter. |

**Where each mark comes from.** `zenkey-model/tests/profiles.rs` runs
every directory but five, and each blessed file's test there holds a
bless branch. The five files under `zenkey-model/tests/profiles/` run the
`v2/` directories of `config`, `health`, `alarms`, `desired` and
`redundancy`, and none holds one. Each of those five directories has a
`README.md` that says how its values were computed. An independent file
of any other directory says so in its `description`.

### The scenarios

A rule that no fixture can check cites a scenario: a network behaviour
with a setup, steps and expected observations. The scenarios are prose,
under [`scenarios/`](scenarios/) and in each profile's `scenarios.md` or
`scenarios-v2.md`. `RULES.md` names the scenario of each rule of the two
classes, in its evidence column.

Nothing under `spec/` runs a scenario for another implementation. That
implementation writes each as a test of its own. The Python implementation runs
some of them against the reference's example owner, used as a black box.

## Reporting a finding

A finding is a place where `spec/` alone was not enough. A sentence
reads two ways. A fixture disagrees with a sentence. A rule gives no way
to check it. A term is used before it is defined.

An implementation reports each finding as an issue on the repository,
one finding per issue. The issue names:
- **the section:** the text and its section number, with the sentence
  quoted;
- **the fixture:** the file and the case, or "none" where no fixture
  reaches the sentence;
- **the two readings:** what the implementation did, and what the
  fixture or the other reading expects, each in one sentence;
- **the implementation,** and the version each text's header stated when
  it was read.

A finding is settled through the text's changelog: an amendment to the
sentence, or a corrected fixture. Its row below then names what settled
it.

The Python implementation keeps its own findings, numbered `F-<n>`, in
[`impl/python/SPEC-FINDINGS.md`](../impl/python/SPEC-FINDINGS.md). They
stay there, and the changelogs cite them by number.

### The record

The findings of every other implementation, one row each. None is
recorded yet.

| Finding | Implementation | Text and section | Fixture | First reading | Second reading | Issue | Settled by |
|---|---|---|---|---|---|---|---|
