# zk2 spec changelog

Amendments to [`core.md`](core.md). Each entry records what changed, what
deliberately did not, and why.

## 0.137 — 2026-12-26: §9.1, §9.2, §9.3, §9.5, §9.6, §9.8, §10, Appendix D: a contract's own annotations, and a service's tables written there (#1248)

A contract had one place for an annotation that is not a resource's or a
requirement's: `[defaults]`, which resolves it onto each resource. A
contract with 40 resources then held it 40 times in its canonical form,
and one with no resource could not hold it at all (0.125, E053).

**What changed.**
- **§9.1, `[annotations]`.** A contract has a table of its own for
  annotations, beside `[defaults]`. Its keys are checked as any other's:
  E020, and W105.
- **§9.3.** What is written there is no default. It is merged onto no
  resource, and no defaults table adds to it. An empty table is the same
  as none.
- **§9.3 and §9.2, "A key has one place", E054.** A profile says which
  of its keys are the contract's. One of those on `[defaults]`, on
  `[defaults.<kind>]` or on a resource is E054. So is any other key of a
  published or interim vocabulary in `[annotations]`. The message names
  the table the key goes in. E053 does not fall on a key that draws
  E054, and its paragraph no longer tells a contract to declare a
  resource to carry a table.
- **§10, point 2,** says a profile places each key: on a resource, on a
  requirement, or on the contract.
- **Appendix D, "Keys of the contract".** Five keys: `alarms.rules`;
  `health.reasons`, `health.details` and `health.codes`;
  `redundancy.election`. They are the contract's whichever major of the
  profile `uses` lists. The three paragraphs on those vocabularies say
  `[annotations]`.
- **§9.5, the member `annotations`.** A contract that writes at least one
  holds them at its own level, as written, and states the format
  `zk2-contract/draft-2`. It is the first authoring draft to move the
  tag.
- **§9.6, step 5** reads the tag and the member together. A `draft-1`
  contract that holds the member is refused `format`. So is a `draft-2`
  contract without it, or with an empty one. The restrictions of step 6
  hold of the member as of every other.
- **§9.8, `contract_annotations_changed`.** The member changed, appeared
  or went: a review, as a resource's `annotations_changed` is. What a
  key's change means is its profile's to say.
- **§7.1** no longer numbers the authoring draft that has no spelling for
  the reserved kinds.

**What it breaks.** The canonical form and the fingerprint of every
contract that writes one of the five keys. Such a contract moves the key
to `[annotations]`: E054 refuses it where it was. Its canonical form
then holds the value once, under the second tag, and no resource
carries it. A reader of the earlier form does not take the new one
(the run below), so an owner and its readers move together. No
published revision of a standard contract writes one of the five keys,
and the histories are unchanged.

A contract that writes none of the five keeps its bytes, its tag and
its fingerprint. The fixtures that existed before this entry are
unchanged, but the three that wrote one of the keys:
`contracts/ok-alarms-v2-rules`, `w105-alarms-rules` and
`w105-redundancy-epoch`.

**The profiles' texts move in place:** `alarms.v2` 0.4, `health.v2` 0.6,
`redundancy.v1` 0.12 and `redundancy.v2` 0.2. Each is experimental or a
draft, no record and no key on the wire moves, and no new major is made.
Zenkey 0.33.0 may break its adopters (owner, 2026-12-26). Each one's
changelog says what its readers do with a contract of the earlier form.
`arbitration.v1` 0.8 is editorial: its scenario §11 names the place.

**Why a second tag.** A reader of `draft-1` alone reads the members it
knows and refuses none. With the tag kept, it would take a contract that
holds its tables in `annotations`, find none, and show numbers where the
contract gives words. Under `draft-2` it refuses the contract by its
`format`, and says so. The other way was to keep the tag and accept the
numbers.

**Run, 2026-12-26, with the `zk2` of zenkey 0.32.0.**
- `zk2 contract compat` on `bundles/annotations.bundle.json` exits 1:
  `the contract's format is "zk2-contract/draft-2", not "zk2-contract/draft-1"`.
- On `bundles/valid.bundle.json` it prints `compatible`, as before.
- On `bundles/format-annotations-under-draft-1.bundle.json`, the member
  under the first tag, it prints `compatible` too: it reads past the
  member. That is the reading the second tag prevents.
- `zk2 contract lint` on `contracts/ok-annotations-no-resource.toml` is
  E000, an unknown field `annotations`.

**Deliberately not changed.**
- **A contract with no `[annotations]`.** No member, the first tag, the
  bytes it had.
- **No rule is added.** §9.5's and §9.6's existing rules bind the new
  fixtures. RULES.md lists 327 rules still, and one lint more.
- **A requirement's annotations.** E054 reads the contract's table, the
  defaults tables and the resources. `arbitration.policy` stays on its
  requirement.
- **A key of a profile with no vocabulary** draws no E054, wherever it
  is written.
- **E053.** A defaults table's annotation in a contract with no
  resource is still lost, and still an error.
- **Extras.** The contract's own annotations carry none: step 11 reads the
  resources.

**Evidence.**
- `contracts/ok-annotations-no-resource`: #1246's example, a table and no
  resource. It lints clean. Its canonical form holds `annotations`,
  `"resources":[]` and the second tag.
- `contracts/ok-annotations-empty`: `ok-minimal` with an empty table. It
  has `ok-minimal`'s bytes and fingerprint.
- `contracts/e020-annotations`: a key whose profile `uses` does not list.
- `contracts/e054-defaults`: `alarms.rules` on `[defaults]` and on
  `[defaults.state]`, E054 twice. `contracts/e054-resource`:
  `health.reasons` on a resource. `contracts/e054-annotations`:
  `freshness.ttl_s` in `[annotations]`.
- `contracts/e053-defaults-no-resource` gains one E054, for its
  `alarms.rules` on `[defaults]`. E053 falls on its `freshness.ttl_s`
  alone, once in each table.
- `contracts/ok-alarms-v2-rules`, `w105-alarms-rules` and
  `w105-redundancy-epoch` write their key in `[annotations]`. Their
  canonical forms and fingerprints moved, and their lints did not.
- `bundles/annotations.bundle.json` verifies. Four more are refused:
  `format-annotations-under-draft-1`, `format-draft-2-no-annotations` and
  `format-draft-2-empty-annotations` at step 5, and
  `restrictions-annotations` at step 6.
- `compat/contract/contract-annotations-changed` and
  `contract-annotations-added`: both a review.

## 0.136 — 2026-12-24: §0, every MUST cites what checks it, or says that no test can (#965)

Editorial: 327 rules, as before. No rule changes, and nothing on the wire
moves.

**Why.** §0 says each MUST cites what checks it. The rule index showed four
core MUSTs that cited nothing, and eleven SHOULDs: ten of the core's and
observer §7.4's. Both implementations
already ran two of the four, and no scenario stated them. The other two
bind a contract's CI and a person: no fixture or scenario can state them.

- **§11.3, the two MUSTs under `allow`,** cite `scenarios/security.md` §2.
  The one on fan-out cites `scenarios/operations.md` §2 too, where a server
  refuses a wildcard call (O2).
- **`scenarios/security.md` §2,** two lines added. The reference's
  `zenkey-fleet/tests/acl_live.rs` and zk2py already ran both.
  - A third exception: a wildcard call over `zk2/*/tc/…` to an operation
    that allows fan-out, from a principal never granted it. It runs on
    every backend. Each answers a value, and no value reaches that
    principal. The line says value, not answer: a refusal is checked
    against the query's key (§11.2), which is in no deny, and in neither
    run does a backend refuse.
  - A client that presents no credentials is refused at the link.
- **§9.8, Breaking and Review,** each carry `[F: untestable]` after their
  sentence. §0 says what the mark means: no fixture or scenario can state
  the rule, no test checks it, and none is owed. `spec/README.md` agrees.
- **Two SHOULDs cite a scenario that already checked them.**
  - §3.3, an owner states its session's zid as `meta.zid`:
    `profiles/timing/scenarios.md` §4 and §5. `timing.v1` §2.6 cites them
    for the same act.
  - §8.5, a deployment denies `@stream` keys across the face unless they
    are downsampled: `profiles/link/scenarios.md` §1.
- **`RULES.md`:** six evidence cells moved. Rules citing none: 15 before,
  9 after. Of the MUSTs, 4 before and none after. Its header says what
  `[F: untestable]` means, in one sentence the generator writes.

**What did not.** No rule's sentence: each tag comes after a full stop.
How the index reads a tag did not move, and neither did `observer.md`.
- **Breaking and Review stay MUSTs.** zk2py's F-365 proposed to state them
  as process. That would remove two rules, and this amendment changes
  none. It also proposed `[F: pending]`, which says a fixture is owed.
  None is.
- **The fan-out MUST's other way, running `deny`,** gains no scenario
  line. The reference runs an ungranted wildcard call there, and nothing
  executes. zk2py does not run one yet, so `security.md` §1 states none.
- **§11.3's "only its answers are denied"** is not reworded. It states no
  rule, and §11.2 says which answers: the values.

§0 asks evidence of a MUST only, so a SHOULD that no scenario step or
fixture checks stays uncited. Eight of the core's do:
- §1.4, an owner canonicalizes a value before it slugs it;
- §2.4, a contract's state and events keep `reliable` and `block`;
- §2.4, a contract's author sets `express` only on measurement;
- §3.2, no system is named `self.system` or `self.service`;
- §3.3, an owner writes `meta.zid` as zenoh writes it;
- §7.4, a generated `@stream` publisher accepts SHM buffers;
- §7.4, a deployment sets `RLIMIT_MEMLOCK`;
- §8.3, a domain stays within about 10–15k tokens.

Two scenarios were read for these and not cited. `scenarios/budget.md` §1
measures a path, never what a contract declares (§2.4).
`scenarios/presence.md` §4 measures a reader's handlers, never a domain's
size (§8.3). Observer §7.4's SHOULD stays uncited too, so the observer text
keeps its version.

## 0.135 — 2026-12-23: §8.5, whose zenoh carries the whole key northward (#1299)

Editorial: 327 rules, and nothing on the wire moves.

**Why.** 0.132 gave the cost of a put northward as zenoh 1.10.2's.
zenoh-modem's routers run a fork of it that numbers those keys, and the
reference is built on the same fork now. The text named neither.

- **§8.5, "Not toward the north", and Appendix B:** the fork's first release
  that numbers the key, and the put as zenoh-modem measured it there.
- **`scenarios/constrained.md` §7:** steps 5 and 6, on each.

**What did not.** What a deployment may count on. A router on stock zenoh
carries the whole key, and no rule asks for the fork.

## 0.134 — 2026-12-22: §9.1, §9.4, a standard schema named, not copied (#1271)

327 rules, as before, and one lint more. Authoring draft 6. No canonical form
moves, and nothing on the wire.

**Why.** A contract that uses a profile's standard schema listed a copy of
its file. Each contract crate held one, a person replaced each at each new
revision, and two of zenoh-modem's six had stayed behind with nobody
choosing it. A copy edited by hand is worse. A reader knows the profile's
types by the artifact's id, so it took that copy's for the application's,
and no lint said so.

- **§9.1, `[schemas] standard`:** a schema's name, and the artifact id of
  the revision. §9.4 says what it stands for: the listed file, so the
  fingerprint is a copy's.
- **`profiles/.schemas/`,** new: each published revision of `config.v2`'s,
  `desired.v1`'s, `desired.v2`'s and `telemetry.v1`'s, by its id.
- **E029** also of an entry the implementation does not hold, and its
  cascade.
- **W109,** new: a listed copy that is no published revision.

**What did not.** A listed copy is as valid as before. An earlier revision
draws no lint: every published revision is the profile's, and which one a
contract takes is its author's. An entry without an id, for the last
revision, is refused above: the fingerprint would follow the tool.

## 0.133 — 2026-12-22: §11.1, §11.2, a revoked certificate (#1283)

Rules: 324 → 327. Nothing on the wire moves.

**Why.** A fleet's routers link to each other over mTLS under one authority.
Any certificate of it opens a session, and zenoh's TLS link reads no
revocation list. A lost node could be shut out only by a new authority at
every end. The CN is what access control can refuse, and §11 said nothing
of it.

- **§11.1, the input:** the revoked CNs, and an input that revokes a
  principal's own is refused.
- **§11.2, "A revoked certificate":** one subject for them all, denied every
  message on every key, under either posture. Measured on zenoh 1.10.2: a
  CN is matched between two routers, whichever end opened the link. A
  revoked router's link stays up, and a route may still go through it.
- **`scenarios/security.md` §5**, new.

**What did not.** Routers as principals. On a mesh, a router sees its
neighbour's certificate and never the origin's, so a grant by CN would have
to know which systems are reached through which neighbour. No text plans
that yet.

## 0.132 — 2026-12-22: §8.5, a put northward carries its whole key (#1262)

Editorial: 324 rules, and nothing on the wire moves.

**Why.** §8.5 said what an exact subscription buys, a scope id in place of
the key, and did not say which way. Across a region's bound it buys that
southward alone. A far router in a south region puts its streams with
their whole key, whatever the near side subscribed. That is the main read
across such a face: a ground station hearing its vehicles.

- **§8.5, "Not toward the north":** the direction, what a state still
  saves, and the cost as measured on zenoh 1.10.2.
- **§8.5, "Not made up for":** an owner is not asked to declare a token
  on each key for its number, and why.
- **Appendix B:** the source, and the measurement.
- **`scenarios/constrained.md` §7:** steps 5 and 6.

**What did not.** The two SHOULDs on selectors stand: they hold for every
other face, and cost nothing here.

## 0.131 — 2026-12-22: §7.6, who fits a value to its range (#1281)

Editorial: 324 rules, and nothing on the wire moves.

**Why.** A record is refused whole for one value out of its range. That is
right for a typed owner, and it costs an owner of hardware readings every
good reading beside a bad one. Such an owner parsed its own schema again
to give `out_of_range`, or the bound, in the bad one's place. The text
gives that act to the application, and never to the implementation. It
now says that a library may do it when the application asks.

**What did not.** A writer still refuses a value with no code. The
reference's `fit` is a step before the write, and returns what it
replaced. It replaces neither a count nor a required time, since no other
value stands for one.

## 0.130 — 2026-12-22: §4.3, two 16-bit runs are not ordered either (#1266)

Editorial: 324 rules, and nothing on the wire moves.

**Why.** §4.3 says a reader never compares two runs as numbers. A 16-bit
run is a counter in a record the owner keeps (§4.3, "A 16-bit run"), so
between two of them the greater looks like the newer. #1266 asked whether
a consumer may use that, to refuse an old run's value that arrives late.
It may not, and the text now says why. Nobody can detect a lost record:
to its owner it is a first start. A deployment MUST NOT start an owner so
(§4.3, "A record that is gone"), but where one does, the counter begins
again. A reader of equality alone then accepts the new runs. One that
compared them would refuse each value until the counter passed the old
run, which may be never. The residual risk it would avoid is a step back
until the key's next value.

**What did not.** The consumer rule, and the residual risk of a value of
an old run in transit. A profile may still refuse an older version
of a run it remembers (`desired.v2` §2.6). The reference's subscriptions now apply the consumer
rule themselves, which they left to each caller.

## 0.129 — 2026-12-20: §7.5 and §7.7, an owner that does not trust its clock writes the unknown time (#1272)

No rule added: 324 rules. It goes with `freshness.v2` 0.17, which holds
the owner's MUST for a heartbeat.

- **§7.5, a heartbeat's unknown time.** All 42 bits set say the owner's
  clock is unknown. The text now says what that covers: a clock that
  reads no instant the epoch codes, and one the owner does not trust to
  read the time.
- **§7.7, a frame's record 0.** "All ones while its clock is unknown"
  names the same two cases.
  - §5.1's "A clock it cannot trust" already read an unknown clock as
    one the owner does not trust, for a deadline.
  - The reference's owner that said so still wrote its clock's instant
    in its frames. It now writes all ones.

**What did not.**
- **The codes.** The unknown time and the ahead time are as they were.
- **The reader's rules.** A frame whose record 0's time is unknown has
  no own time, so across a face whose clocks agree it confirms at its
  arrival (`freshness.v1` §2.5).
- **An event's time.** §2.6 already says it is unknown where the owner
  does not trust its clock.
- **0.128's reading.** An owner that trusts its clock writes its
  reading, not minted (§4.3, "A collection's times"). This covers only
  an owner that does not.

## 0.128 — 2026-12-20: §4.3: a collection's times are the owner's clock as it reads it, not minted (#1279)

A collection's times were minted as §4.3's Zenoh timestamps are: the
greater of the clock now and the last issued plus one tick. That keeps
Zenoh timestamps in order. It also kept a heartbeat's time, a snapshot's
time and a member's last confirmation from going back. After the owner's
clock steps back by X, each crawled on from the clock before the step
and read ahead of true time for X.

That is the first boot of an x86 box whose hardware clock holds local
time. It starts an hour or two ahead of UTC, and its time daemon steps it
back once it has a source. Across a face that states `clocks_agree`, a
reader counts a heartbeat late only when its time is behind the reader's
clock by more than ttl + δ, and a time ahead is never late
(`freshness.v2` §2.5). So for X a heartbeat the face held still confirmed
its members.

**What changed.**
- **§4.3, "A collection's times."** They are not minted. Each is the
  owner's clock as it reads it then, `Session::new_timestamp()`. The
  bullet names a heartbeat's time among them, which §7.5 already defined
  as the owner's clock when it wrote the heartbeat.
- **A clock that steps back.** A reader orders two heartbeats on one key
  by their seqs, never by their times. Times that go back say only that
  the owner's clock stepped back between the two, and the reader reads
  each time on its own.
- **The last confirmation** is the more recent of the last put and the
  last heartbeat that vouched for the member, by when the owner made
  them, whatever their times read. §7.5's conf says so too, where it
  said "the later of".
- **S2**'s snapshot time is read as a last confirmation is, where it
  said minted.
- **A per-key reply** of a member with a horizon carries its mutation's
  Zenoh timestamp, as S2 already said, never its last confirmation. The
  text says so beside the last confirmation. Such a member is a state
  of a contract that uses `freshness.v2` and `redundancy.v1`, or a
  metric resource (§4.2). The reference had carried the confirmation
  there. Read from the clock, it would give a reply after a step back
  an earlier timestamp than one before, under the same id.
- **On a session with timestamping**, `Session::new_timestamp()` is the
  HLC, which never goes back either. The text says so.

**Deliberately not changed.**
- **What a sample carries as a Zenoh timestamp** is still minted, the
  monotone rule unchanged, a per-key reply's among them. A frame's time
  and an event's were the clock's already.
- **No format.** A time has the same bits, and no fixture moves.
- **No rule is added.** RULES.md lists 324 rules still.

**Evidence.** `zenkey/tests/profile_freshness_v2.rs`'s
`a_collections_times_follow_the_owners_clock_back`: the owner's clock
steps back an hour. Its next heartbeat's time, a GET's snapshot time and
the member's last confirmation, from a heartbeat and from a put, each
read an hour behind the wall clock. Before, the heartbeat's time read
the wall clock. Its
`a_per_key_reply_carries_its_mutations_timestamp_across_a_step_back`: a
governed member's per-key reply after the step, and after a put, carries
its put's Zenoh timestamp, later than the reply's before the step. With
the confirmation as its timestamp, it read an hour earlier.

## 0.127 — 2026-12-14: Appendix C and E index `scope/` and `envelope/tags.json` (#1240)

Editorial: no rule changed, 324 rules. Found while writing the reading
list for a consumer and a caller (#1237): places where two files of
`spec/` disagreed, or one was silent.

- Appendix C has a `conformance/scope/` row, and Appendix E a format entry
  for `scope/faces.json` and for `envelope/tags.json`. Both check
  `observer.md`, whose Appendix B already listed them.
- §12's static sections include §7.7 in `RULES.md` and `README.md`, as §12
  itself does.
- `conformance/README.md` says which families check `observer.md`, names
  `descriptors/compact/` and `ok-over-1kb.json`, and cites §9.7 for
  `compat/`'s `same_revision`. `compat/README.md` says who wrote the
  classes.
- `heartbeat/owner.json`'s description says what its commit said: computed
  twice, by two readings that shared no code.
- Outside the core: `desired.v1`'s `slices.json` names its origin,
  `health.v2`'s fixture README no longer says nobody runs them, and
  `spec/README.md`'s `conformance/` row lists every family and both runners.

## 0.126 — 2026-12-12: §11.2: under `allow`, a queryable is not declared toward a principal that may not query it (#1249)

Under `allow` each grant compiles to denies of its complement, and §11.2
already says so for each message and flow that the principal's grants do
not name. The Rust reference left `declare_queryable` out of the egress
complement. So a router declared every queryable of its side toward a far
router, whatever that router's principal may query. The far router
recorded queryables it can route nothing to. `zk2py`'s generator takes
the complement on every message and flow, and denied the declaration
already.

**What changed.**
- **§11.2, the complement's key set.** It says that the egress complement
  holds `declare_queryable`, which followed from the rule and was not
  written.
- **A state subtree.** An owner answers an interface's states from one
  queryable over `state/**` or `@state/**`, and a deny works by
  inclusion, so that declaration is in no deny of one state's key. Where
  a principal's grants name no state of an interface under one of the
  two, a generator MAY deny the subtree whole, and the reference does.
- **The Rust reference** (`zenkey-fleet`'s generator, `zenctl acl gen`)
  writes both. `zk2py` does not write the subtree. A generated `allow` block changes: `deny-receive:<principal>`
  gains the message, and `deny-read` and `deny-receive` gain the
  subtrees.

**Deliberately not changed.**
- **No rule is added.** The MUST is §11.2's own; the subtree is a MAY.
  RULES.md lists 324 rules still.
- **`deny`.** A far router's principal is granted `declare_queryable` on
  egress over what its side may query (§8.5), as before.
- **A principal granted one state of an interface** still learns the
  interface's state queryable, and a GET over the subtree still gets the
  states it may read alone: each value reply is checked by its own key.
- **An ungranted wildcard GET.** Over a subtree the block denies whole it
  is now refused on the way in. Over a wider selector it still gets
  nothing back (§11.3).
- **A queryable over a wider key than any deny** (an aggregate a router
  declares for several owners, a plugin's own) still crosses. Nothing in
  a contract names it.
- **A key's name on a router-to-router link** still crosses (§11.3). The
  deny hides the declaration from the far router, and saves the link
  nothing of the name.
- **The trunk of a link router** (`link.v2` §2.23) mirrors its face's
  denies, not a principal's complement, and does not change.

- **No scenario is added.** `link.v1`'s scenario §2 runs under `deny`,
  and stays as it is.

**Evidence.** The reference's test on real routers, in the setup of
`link.v1`'s scenario §2 under `allow`
(`zenkey-fleet/tests/link_face.rs`). A far router whose principal reads
one radio holds that radio's state queryable and none of the other's.
With the message taken out of the rule, it holds both.

## 0.125 — 2026-12-10: §9.3, §9.2: E053, an annotation on a defaults table of a contract with no resource (#1246)

A default is resolved onto each resource, and a contract's canonical form
holds its resources' resolved annotations. So a contract that declares no
resource and writes an annotation on `[defaults]` lost it without a word.
It linted clean and had a fingerprint.

That is how a service lost its alarm rules. A part of a device that has
nothing of its own to declare, and states what is wrong with itself,
writes `alarms.rules` on `[defaults]` and no resource. `alarms.v2` §4
reads the table from the contract's resources, finds none, and the
service writes every alarm by words. `health.v2`'s three tables go the
same way.

**What changed.**
- **§9.2, E053.** An annotation on `[defaults]` or `[defaults.<kind>]` in
  a contract that declares no resource. Once per key, in each table that
  writes it.
- **§9.3** says a default reaches resources only, and names the tables a
  profile reads from them.
- **Appendix D**'s notes on `alarms.v2` and `health.v2` point to it.

**Deliberately not changed.**
- **The canonical form.** A table stays its resources' annotation, so no
  fingerprint moves. Carrying a table at the contract's level would let
  such a contract declare no resource at all. It moves the canonical form
  of every contract that declares a table, and waits for a revision that
  moves fingerprints anyway (#1246).
- **A defaultable field that is no annotation** (`priority`, `history`)
  draws nothing in such a contract: it says nothing a reader would miss.
- **A `[defaults.<kind>]` annotation in a contract with resources of
  other kinds only.** It reaches nothing either, and may be written ahead
  of a resource to come. Not a finding.
- **A contract with no resource** stays legal.
- **No rule is added.** RULES.md lists 324 rules still, and 89 rule ids
  with E053.

**Evidence.** `contracts/e053-defaults-no-resource`: `alarms.rules` and
`freshness.ttl_s` on `[defaults]`, `freshness.ttl_s` on
`[defaults.state]`, a `priority` beside them, and no resource: E053
three times.

## 0.124 — 2026-12-08: §7.6: `text`, a seventh packed field type: a bounded text of fixed width (#1236)

A packed type had six field types, and none was a text. So a contract
could put no name, no address and no identifier with letters in a packed
record. `config.v2`, whose parameters are packed fields, had no text
parameter for that reason alone.

**What changed.**
- **§7.6, a field type `text`.** It declares `max_bytes`, from 1 to 255.
  It is written as a length in ⌈log₂(`max_bytes` + 1)⌉ bits, then
  `max_bytes` bytes: the text's UTF-8, then zero bits. So its width is
  its bound's, from 9 bits to 2,048, whatever the text.
- **Its value** is a string of Unicode scalar values, not normalised. The
  empty text is a value, and another one than an absent optional field.
- **Its unused codes** are a length above the bound, a bit set after the
  text, and ill-formed UTF-8. A reader refuses each with `code`. It
  checks `length` first: a record that ends inside a text is refused for
  its length.
- **A writer** refuses a text longer than its bound (`range`), and never
  shortens one. It refuses any JSON value but a string (`value`).
- **The layout form** of a `text` field holds `max_bytes`.
- **§7.7.** A frame's type holds no `text` field (E047).
- **§9.2.** E041 reads `max_bytes`. E047 reads a frame's type that holds
  a text field, once per resource. E038 reads a text's shape as it reads
  any field's. No code is new.
- **§9.8.** A changed `max_bytes` is breaking (`bound_changed`).

**Why the width is fixed.** A text as long as its bytes would make a
record's length follow its values. The length check, the tag and the one
encoding of each value all rest on a length that follows from the layout.
The price is paid only by a contract that declares a text: the field is
as wide as its bound in every record. The text says so, and tells an
author to bound it tightly.

**Why 255.** The length then takes at most one byte. A bound of 64 would
not hold an access point name, which is up to 100 bytes.

**Deliberately not changed.**
- **No tag moves.** A layout form with no `text` field is what it was. So
  every published type keeps its tag, and its records.
- **No rule is added.** §7.6's MUST NOT on a value with no code now names
  a text over its bound. RULES.md still lists 324 rules.
- **No alphabet narrower than UTF-8.** A digit string is an `int`, and a
  closed set of names an `enum`. An alphabet would add a table, a refusal
  and compatibility rules of its own.
- **No list and no nesting.**
- **No reserved code.** A text that may be missing is an optional field.
- **Frames.** A frame's fields stay one code of at most 64 bits each. So
  a deadband and a `telemetry.v2` series never meet a text.
- **`config.v2`** takes `int` and `bool` parameters, as before. A text
  parameter is an amendment of that profile.

**Evidence.** `packed/vectors.json` gains 7 types, 35 writes and 53
reads, written by an independent reading of the text and never blessed.
They hold a text past 64 bits, one on no byte boundary, an optional one,
bounds of 1, 7 and 255, characters of 2, 3 and 4 bytes, every refusal,
and `length` before `code`. `contracts/e038-packed-shape` gains three
fields and `e041-packed-width` four. `contracts/e047-frame-text` and
`ok-packed-text` are new, as is
`compat/payload/packed/text-bound-moved`. The reference:
`zenkey-model/src/packed.rs`.

## 0.123 — 2026-12-08: §8.5: a reader across a face declares its repair beside the declaration again, at two horizons of silence, where it waited two more (#1189)

0.121 gave a reader across a face whose medium repairs no lost frame
two steps. At two horizons of silence it declared its subscription
again. At two more it declared a repair subscription. The second step is
the one that crosses beside another reader's subscription, and the one
that mends a lost key expression.

**What the soak showed** (`rc-023-soak-face-3`, #1188). After a link
reopened, one declaration SDU was lost. A stream was then silent for 840
s at both readers, until the next reopen declared everything anew. With
zenoh-modem's RF horizon of 300 s, the repair would have fallen due
1,200 s after the last sample: 20 minutes of a key.

**What changed, in §8.5.**
- **A repair subscription is declared beside the declaration again**, at
  the same two horizons of silence. A reader cannot tell whether
  declaring again changed anything: nothing answers a declaration across
  a face. So waiting two more horizons bought no knowledge, only delay.
- **A sample heard ends the run**, as before. The next silence is met by
  declaring again with the next repair not yet held beside it.
- **Each further two horizons** declare one more repair, up to three, as
  before. Past three, the subscription is declared again, alone.
- **The cost is stated.** A run's first two horizons of silence cost two
  declarations, and each further two cost one. Three silent runs spend a
  subscription's three repairs, where it took three runs of four
  horizons before.

**Deliberately not changed.**
- **Two horizons before the first step.** One horizon of silence is what
  a late sample looks like.
- **Three repairs a subscription.** Each is held for the subscription's
  life, and each costs a key expression across the face.
- **The repair's key expression**, and `repair/keys.json`. No fixture
  moves.
- **A face whose medium repairs lost frames** (`arq = true`) declares
  nothing again.

**What it costs a deployment.** One more declaration, of about 70 bytes
with its key expression, the first time a subscription is silent for two
horizons, and at most three in its life. An owner that restarts and is
silent for two horizons now spends a repair of each of its readers
across the face. The alternative costs a reader two horizons of every
key whose declaration was lost.

**Evidence.** `scenarios/constrained.md` §9: step 1 expects the repair
beside the declaration again, and steps 4 and 5 expect the stream at two
horizons, where they expected it at four. In step 5 the second reader
starts 1 s after the first, where it started 0.5 s after, and declares
nothing. The reference: `zenkey/src/redeclare.rs`.

## 0.122 — 2026-12-06: a call's deadline (O8): an operation may declare `expires_ms`, a caller may state `not_after`, and an owner refuses a call past its deadline with `expired`, the ninth code, before any handler runs (#1212)

Zenoh cannot recall a query. Across a face that holds traffic through
an outage, a call can reach its owner long after its caller gave up.
The case is zenoh-modem's: an AUV dives under SBD for less than the
link's lease, and what was queued crosses when it surfaces (#1212). A
call made during the dive then ran, up to about 50 minutes late.
- **An order its operator saw fail ran anyway.** Nothing in a call said
  when it was made.
- **A retry after silence (O4) could run beside the late original.**

The maintainer's session chose the design: a deadline, opt-in, stated by
the caller and bounded by the contract. It allowed a break of the wire.

**What changed.**
- **Added: O8, and §5.1's "A call's deadline".** A call MAY state a
  deadline, the instant after which it is void.
  - **An operation MAY declare `expires_ms`**, from 1 to 2^32 − 1. A
    caller MUST then state a deadline on each call, at most that long
    after it makes it. It MAY state a sooner one, and one on any other
    operation.
  - **An owner MUST refuse with `expired`**, before any handler runs, a
    call whose deadline has passed by more than the clock tolerance.
  - **An owner MUST refuse with `invalid_request`** a deadline it cannot
    read, and a call to an expiring operation that states none.
  - **A caller MUST NOT send** a call, a retry included, once its
    deadline has passed by its own clock. A retry keeps the first
    attempt's deadline.
  - **An owner SHOULD count** the calls it refuses `expired`, and apart
    those it ran while it could not trust its clock.
- **O7 rewritten: the attachment has two forms**, and carries the
  deadline beside the claim.
  - **The JSON form** gains `not_after`, in whole seconds since the Unix
    epoch.
  - **The compact form** is 5 bytes: `0x00`, then 32 bits of whole
    seconds since the deployment epoch. It costs 7 bytes on the wire,
    where the JSON form of the same deadline costs 26.
  - **A caller given no catalog MUST write JSON.** One given a catalog
    SHOULD write a deadline alone compact.
  - **An owner MUST read both.**
- **§5.1, "The order of refusals"** gains step 4, the deadline: after
  the key's refusals, before the request is read.
- **§5.2: `expired` is the ninth code.** It is the owner's own refusal,
  as `fanout_forbidden` is: no handler sends it.
- **§7.5: the error byte's bit 0 is the code's high bit.** A code's
  number is bits 7–5, plus 8 when bit 0 is 1. So `expired` is `0x01`,
  and `0x03` with a message. A code from 9 to 15 is refused (`code`),
  before `cause` and `detail`.
  - **Removed: the extension bit**, and its refusal `extension`.
- **§9.1, §9.2, Appendix D: `expires_ms`** is an operation's field,
  never defaulted. Out of its range it is **E052**. The authoring
  format is draft 5.
- **§9.5:** an expiring operation's canonical resource adds
  `expires_ms`. No other resource has the member.
- **§9.8:** `expires_ms` added or removed is breaking (`expiry_added`,
  `expiry_removed`). Changed, it is review (`expiry_changed`).
- **§8.6:** a caller that writes a compact deadline holds a catalog too.
- **The preamble** names the operation rules O1–O8, as
  `scenarios/README.md` and `RULES.md`'s own preamble now do.
- **Appendix C and E** index `conformance/calls/`, and
  `scenarios/operations.md` gains §10.
- `RULES.md` gains twelve rules, six an owner's and six a caller's: 324
  rules, and 88 rule ids with O8 and E052.

**What breaks, and for whom.**
- **A reader of the error byte.** One written against 0.121 refuses
  `expired` as `extension`, so it reads the reply as the transport's
  and reports silence. It misreads no byte: the first eight codes keep
  theirs. Only a caller that stated a deadline can get `expired`.
- **A contract that adds `expires_ms`.** A caller built before it
  states no deadline, and is refused `invalid_request`. So §9.8 classes
  it breaking.
- **Nothing else.** A contract with no expiring operation keeps its
  bytes and its fingerprint. A call that states no deadline travels and
  runs as before.

**The decisions, and why.**
- **Opt-in.** A deployment whose clocks are not synchronised declares no
  `expires_ms` and states no deadline. Nothing changes for it.
- **`expires_ms` is never defaulted.** How long an order stays valid is
  one operation's property. A `[defaults]` line would make every
  operation of a contract expiring at once, each a breaking change.
- **The bit, not a new byte layout.** Moving the code to four adjacent
  bits would give every code a new byte. A reader of the earlier layout
  would then read `busy` as `unavailable`. With bit 0 as the high bit,
  such a reader refuses what it does not know.
- **JSON counts from the Unix epoch, compact from the deployment
  epoch.** The JSON form then needs no catalog, on either side. The
  compact form needs both sides to count alike.
  - A caller given no catalog writes JSON, so it cannot guess an epoch.
  - An owner given no catalog reads a compact deadline from 0. Written
    from a later epoch, it reads as long past, and the call is refused
    `expired`: loud, and never run late.
- **A deadline the owner cannot read is refused.** The caller asked for
  a limit, and running the call would ignore it. A claim it cannot read
  is still ignored, and no longer hides a deadline beside it: the
  deadline is read first, and alone.
- **The deadline comes before the request.** A call past its deadline
  is `expired` whatever its request holds, so a caller reads one cause.
  The key's refusals stay first, as they need nothing of the call.
- **The tolerance is the HLC's delta.** §4.3's clock guard already
  holds an owner whose clock is further ahead than that.
- **An owner that cannot trust its clock runs the call.** A vehicle
  whose clock is bad stays commandable. The cost is stated: an order
  that came late runs there. It is counted, so an operator can see it.
- **Whole seconds, rounded up.** 32 bits of seconds reach 136 years
  past the epoch. Rounding up never voids a call early.
- **`expired` is an answer.** A caller tells it from silence (O5), and
  no retry follows it. One that comes before the caller's own clock
  reaches the deadline shows that the two clocks disagree, or the two
  deployment epochs.

**The evidence.** Every fixture below was computed twice, by two
readings of the text that shared no code, and none was blessed. zk2py
reads each a third way.
- `calls/attachments.json`: 16 writes and 42 reads.
- `calls/deadlines.json`: 15 states, 4 sends and 23 judgements.
- `errors/forms.json`: nine codes, and all 256 bytes read again. 24
  bytes are accepted where 22 were, and 112 are refused `code`.
- `envelope/vectors.json`: three cases move from `extension` to `code`,
  and six are added.
- `contracts/`: `ok-expires`, `e052-expires`, `e014-expires` and
  `e000-expires-defaults`. `ok-expires.canonical.json` was written by
  hand from §9.5.
- `compat/contract/`: `expiry-added`, `expiry-removed` and
  `expiry-changed`.
- `scenarios/operations.md` §10, which the reference runs.

**The reference.** `zenkey_model::deadline` reads, writes and judges.
`zenkey::Client::with_expiry` and `with_deadline` state a deadline, and
a `Fleet` likewise. `Call::not_after` gives it to a handler.
`Service::calls_expired` and `calls_run_untrusted` are the two counts,
and `Minter::set_clock_unknown` is an application's word on its clock.
`zenctl call --expires-ms` states one from a terminal.

**Deliberately not changed.**
- **A put is not covered.** A state or desired write held through the
  same outage is #1213's.
- **An owner checks no upper bound.** It does not refuse a deadline
  later than `expires_ms` after its own clock. A caller whose clock is
  ahead thus gets a longer-lived call. The owner cannot tell that from
  a call made late in transit.
- **The timeout is still the caller's**, and independent. A deadline
  bounds when a call starts, never how long its handler runs.
- **Work that outlives a call** stays `jobs.v1`'s, which has no text.
- **Duplicate members** in the JSON form are not specified, as O7 never
  specified them.

**Not verified.**
- **No live face.** §10 runs on one router. #1212's last item, a call
  held through a simulated 50-minute SBD stall, is zenoh-modem's to run.
- **No measured wire cost.** The 7 and 26 bytes are §7.5's arithmetic.
- **The tolerance against a real fleet's clocks.** 500 ms is the HLC's
  default delta, and no deployment's drift was measured against it.
- **An earlier reader** of the error byte was not run against `0x01`.
  That it refuses the byte is read from 0.121's text and fixtures.

## 0.121 — 2026-11-29: §8.5's repair subscription: where declaring again changes nothing at a router another reader of the key shares, a reader declares its key with `$*` in its literal prefix's last chunk, kept while it reads; and an event's subscription declared again and repaired beside the others (#1185)

0.23.0's release-candidate soak (#1186, the wire baseline's "Release
candidate 0.23.0", findings 2 and 6) found two gaps in 0.91's
re-declaration (#988 L4).
- **Beside a second reader** of the key behind the same router, a
  reader's undeclare and declare change nothing there. The router keeps
  its own declaration toward the far router, which never got it, and
  sends nothing. `rc-023-redeclare-shared-1` stayed silent for 735 s, and
  the face soak for 681 s after one lost SDU of declarations.
- **An event's subscription** has no horizon, so it was never declared
  again, and a lost declaration lost its events while the transport
  stayed up.

A session that opens again does not help: the router keeps the other
reader's declaration. Link ARQ is the medium's driver's, not zenkey's.
The maintainer chose a subscription on a key expression new at the near
router, verified live first.

**What changed.**
- **§8.5, "What declaring again repairs."** A lost `DeclareSubscriber`,
  where the reader is its router's one subscriber to that key
  expression. A router declares a key expression toward another once,
  for its first subscriber. A lost `DeclareKeyExpr` it still does not
  repair.
- **Added: §8.5, the repair subscription.** A consumer or a tool whose
  subscription stays silent for two more horizons after declaring it
  again SHOULD declare a repair subscription.
  `[F: repair/keys.json]` `[Sc: constrained.md §9]`
  - **Its key expression** is the subscription's with `$*` appended to the
    last chunk of its literal prefix: `…/frames/fast$*`, an event's
    `…/device_fault$*/*`. `$*` matches no character too, so it matches
    every key the subscription does.
  - **No reader's own subscription declares it**, so the near router
    declares it toward the far one, which routes the key's samples to
    every reader behind it. Its literal prefix ends a chunk earlier, so
    it rides a key expression of its own, and repairs a lost
    `DeclareKeyExpr` too.
  - **It stays** while the subscription does, since undeclaring it would
    undeclare it at the far router. It delivers nothing: the
    subscription delivers what it matches, so a key that merely extends
    the chunk is dropped.
  - **Up to three**, each later one's `$*` a character further left
    (`…/frames/fas$*t`). A repair another reader holds is no news at the
    router, so a lost one stays lost; the next is new. The brief asked
    whether a repair could take the reader's session id instead: no. A
    chunk `fast$*` plus anything matches `fast` only when the chunk ends
    in it, so `fast$*<id>` is canonical and matches no key it should.
  - **A sample heard** ends the run; the repairs held stay.
  - **No repair** for a template whose first chunk is a parameter, and
    none that a grant of one exact key includes, such as a heartbeat's.
- **Added: §8.5, a subscription with no horizon.** A consumer or a tool
  SHOULD declare one again, and repair it, beside its subscriptions
  across the face that have one, each time one of them is due, where it
  has heard nothing for as long. One that holds none with a horizon
  declares it once.
- **§8.5, "The silence"** counts from the latest repair too.
- **Appendix B, "A lost declaration and a late reply"**, gains fact 5, a
  router declares a key expression toward another once, and fact 6, a
  wildcard ends a key expression's prefix, each with its zenoh file and
  lines and its measurement, and two measured lines.
- **Appendix C and E** index `conformance/repair/`, and
  `scenarios/constrained.md` §9 gains step 5: two readers behind one
  far router, a stream and an event. Step 4's lost `DeclareKeyExpr` is
  now repaired at four horizons.
- **Observer 0.39** is the tool's half ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)).
- `RULES.md` gains two rules, both a consumer's and a tool's.

**The live check, before the rule** (the wire baseline's
`rc-023-repair-check-1`). On W1-73's path across rf0's plan, bare, the
shared case: neither reader's re-declaration crossed, at 600 s and 624 s.
A third session on router B then subscribed to `…/frames/fast$*`. Router
B sent a `DeclareKeyExpr` of `…/stream/frames` (57 B) and the
`DeclareSubscriber` (14 B), and nothing else, and both readers got the
next frame. A fourth, on `…/device_fault$*/*`, did the same (55 B and
24 B), and both got the next event. zenctl refuses `$*` in a selector
(tooling guide §8.2), so the two sessions were zenoh-python's.

**The re-soak** (`rc-023-redeclare-shared-2`, the reference with this
entry). Both readers declared their four subscriptions again, at 600 s
and 624 s, and nothing crossed. At 1,202 s the first reader's four
repairs crossed, 205 B. Both readers then got every frame and event,
each once, and the second declared no repair.

**The reference.** `zenkey_model::link::repair_key` and `REPAIRS`.
`zenkey::redeclare::Redeclaring` declares again, then repairs, with a
subscription of no horizon following the others; `Redeclaring::repaired`
and `counts` count them. A `Consumer` holds one for itself and its
clones, so an event's subscription follows its stream's
(`Subscription::repaired`). The fleet's `Monitor::watch_across` takes
the horizon as an option (`Monitor::repaired`), and zenctl and zengui
watch an event's selector through it.

**Deliberately not changed.**
- **No MUST**, as at 0.91.
- **The MAY** to open a session again stands, for a caller.
- **The grants.** The generator still grants a heartbeat's key exactly
  (§11.1), so a heartbeat's repair is refused at the far router. No
  face of zenoh-modem's lets a heartbeat cross.

## 0.120 — 2026-11-28: §3.3's compact descriptor, defined: its bytes, its decoding through a catalog and its revisions, its refusals, and the checks on what it decodes; then adopted: a reader reads both forms, and an owner on a first hop given a catalog writes it; and §4.4's archive attachment in two forms, the compact one 3 bytes (#980 C5a, C5c, C3)

#980's C5 cuts a descriptor to a few bytes for an owner across a
constrained first hop (#982). zenoh-modem's node descriptor, `modem.v3`,
`config.v1`, `health.v1` and `freshness.v2`, is 1,344 B of JSON. That is
8 RF SDUs, or 83.5 s of SF12's 864 s a day, each time it crosses. The
design memo on #980, whose defaults the maintainer kept, names each
revision by its catalog index (§8.6) and states capabilities as bits. The
same descriptor is then 22 B, one SDU. C5a defines the form, and C5c
adopts it (below): a reader reads both forms, and an owner on a first hop
given a catalog writes the compact one. C5b and C5b2, between them, had
the reference's readers read it, and changed no text.

**What changed.**
- **§3.3, "The compact form".** A descriptor's second form, a put's
  payload or the GET's reply on the instance key under `zenoh/bytes`:
  §7.5's mutation form, CH with tag 0, the run and the seq, then a body.
  - **The body** opens with the catalog id (32 bits), then the count of
    entries (4, 1 to 15), `minted`, `has_zid` and 2 extension bits.
  - **Per entry** come its index (10), `token`, `standby`, `has_unav` and
    `has_card`, then a bitmap over the capabilities its revision gates on.
  - **Then** the unavailable lists, then the cardinality lists, each an
    8-bit count and its items; the zid (128 bits) where `has_zid`; and the
    pad.
  - **An item** names a resource by its index in its revision's canonical
    order, in ⌈log₂ n⌉ bits. An unavailable item adds its cause, coded as
    §7.5's error byte codes one. A cardinality item adds its bound, a
    snapshot's integer.
  - **What it leaves out:** `minor`, `requires`, `profiles` (derived),
    `meta` but its zid, each `reason`, and a capability no listed revision
    gates on. A descriptor that lists a requirement, more than 15
    interfaces, or a revision its catalog does not list has no compact
    form.
  - **Decoding** gives today's members, so the D-checks run unchanged.
    `service` and `instance` come from the key, `run` from the envelope,
    each entry's pair from the catalog, the resources' names from the
    revision, `capabilities` from the bits, and `profiles` from the
    revisions' `uses` and `minted`.
  - **Reading** takes three steps, the head with no catalog, then the
    catalog, then the rest with each revision. Fourteen refusals:
    `short`, `form`, `count`, `extension`, `order`, `unknown_catalog`,
    `unknown_index`, `unknown_revision`, `capability`, `resource`,
    `cause`, `leb128`, `trailing`, `pad`. A writer writes the layout's
    orders, and every accepted form writes back to its bytes.
  - **The checks on a decoded descriptor.** D000 to D002, D008, D010 and
    D003's malformed members cannot arise, and D009 has nothing to read.
    D003 for an interface listed twice, D004 to D007, D011 and D012 arise
    as on JSON, and each JSON case the form can carry has a twin with its
    codes.
- **§4.3, "What keeps its wire":** the descriptor's JSON form carries no
  envelope; its compact form is the mutation form.
- **§12** names §3.3's rules for a compact descriptor's bytes static, and
  decoding or writing one an act a static rule binds. `RULES.md` gains
  four rules, all an implementation's.
- **Appendix C and E** index `descriptors/compact/`.

**Decided where the memo left it open.**
- **A revision the reader lacks** (`unknown_revision`). A bitmap's width
  and an item's are its revision's, so a reader that holds the catalog but
  not a revision cannot read past the entries. It refuses, as §8.6 refuses
  an unknown catalog. The head and the catalog name every revision the
  rest needs, so a reader learns which to retrieve (§8.4). The memo's
  refusals assumed every revision held.
- **The order of the refusals.** The memo listed them by kind. Reading by
  steps, field by field, makes the order exact: a bitmap's width is
  unknown until its entry's revision is read.
- **Orders, for one set of bytes per value.** Entries are ordered by
  index, lowest first, and an index may repeat: the memo's D003 for "an
  index twice". A list's items are strictly ascending, so a cardinality
  key never repeats, as a JSON object's cannot. Each is refused `order`
  otherwise.
- **A capability's bits agree** (`capability`). The memo kept a bitmap
  per interface. Two revisions that gate on one capability each have a
  bit for it, and the descriptor holds it or not, so the bits agree.
- **Counts of 0 are unused** (`count`): an empty list writes its flag 0.
  The extension bits are 0 (`extension`). A cause of 0 is unused
  (`cause`), since an unavailable entry always gives one.
- **An item's resource** takes ⌈log₂ n⌉ bits for n resources, as a
  heartbeat's rank does, and is refused past them (`resource`). A bound
  is §7.5's integer, so 2^32 − 1 at most (`leb128`).
- **The seq** is the as-of mark's (§5.1): the last minted for state and
  events, and the put mints none. So a descriptor orders against the
  state it accompanies.
- **`minted` is part of the decoded value.** A revision that lists
  `hostid.v1` in `uses`, which hostid.v1 §2.8 advises against, puts it in
  `profiles` either way. The bit still says whether the system is minted,
  and the bytes write back from the descriptor, the seq and the bit.
- **The zid** is the integer its hex spells, so a decoded `meta.zid` has
  no leading zero.

**What deliberately did not change.**
- **C5a adopted no rule.** Under C5a alone the GET still answered JSON,
  no owner wrote the compact form, and no reader was required to read it.
  C5c's part, below, adopts it.
- **The JSON form,** its schema, its checks and its size rule.
- **No nonce, no requires, no minor** (the memo's questions 2 to 4): the
  key holds the instance id, a first-hop device binds no role today, and
  a bundle keeps no minor.

**The cases.** `descriptors/compact/` holds five revisions of its own in
`contracts/` and reuses `descriptors/contracts/nav.v2.toml`.
- **`vectors.json`:** each revision's resources, bits and capabilities;
  three catalogs, `second` succeeding `first`; 17 writes; and 77 reads,
  the 17 written, 8 more accepted and 52 refused, every token at least
  once and each order between two refusals that the text names.
- **`checks.json`:** 26 cases. 18 are twins of the JSON cases a compact
  form can carry, each drawing its case's codes. 8 are the compact form's
  own: two revisions of one interface (D003, D004), a tokenless archive
  standing by (D011, D012), a capability held through two revisions'
  bits, an unbounded ceiling, and an interface the checker is not given.
- **How they were made.** One reading of the text (Python, standard
  library) wrote every case and its expectation. A revision's facts came
  from lane P's canonicalizer, written from §9.3 to §9.6 alone, whose
  fingerprints matched the reference's for all six. A second reading,
  written from the finished text without the first, computed every case
  again. Never blessed.

**C5c: the form adopted.** The memo's questions 4 and 7 kept their
defaults: an instance with a role writes JSON, and a first-hop owner
SHOULD write the compact form, not MUST, since one with no catalog has to
stay describable.
- **§3.3, "Both forms are read".** A reader of descriptors MUST read both
  forms, telling them apart by the `Encoding`, a compact one through the
  catalogs and revisions it holds. It MUST NOT guess a catalog or a
  revision it does not hold. A provider found by a descriptor it did not
  read is unobservable, never absent (observer §3.6, unchanged).
  `[F: descriptors/compact/]` `[Sc: constrained.md §10]`
- **§3.3's opening** names §8.1 as where an owner is told to write the
  form, in place of "no rule here has an owner write one, or a reader
  read one". "What carries it" adds that a compact put needs no Zenoh
  timestamp, the envelope's run and seq ordering an instance's puts (the
  memo's default).
- **§8.1, "On a first hop", "Its descriptor's form".** Such an owner,
  given a catalog, SHOULD write its descriptor in the compact form: each
  put of it, and each reply to its GET. `[Sc: constrained.md §10]`
  - It writes JSON where it holds a role, which only JSON's `requires`
    carries; where it was given no catalog; and where its descriptor has
    no compact form (§3.3's list).
  - Off a first hop, an owner given a catalog MAY write it. JSON stays the
    default there: a near-side tool without the catalog would see no
    compact owner at all (the memo's risk 1).
  - Either form, the GET answers the form of the last put.
- **`constrained.md` §10, step 7.** The device given the catalog of its
  three revisions writes the compact form. The proxy counts each
  descriptor put across the hop against step 3's JSON one, a quarter at
  most. A tool and a consumer holding the catalog read it and find the
  device; holding none, the tool's read is `unknown_catalog` and the
  consumer's wait does not end. The reference measured 47 B against
  695 B on the wire, the payload 36 B against 664 B.
- **`RULES.md`** gains three rules: the reader's MUST and MUST NOT, under
  observer marked *reader*, and §8.1's SHOULD under owner. Its "Where it
  reads" lists gain core §3.3, which raises its mean words per sentence
  from 12.19 to 12.25, a hand edit of `.prose-baseline.json`: the lists
  are generated, one sentence each.

**Decided where the memo left it open (C5c).**
- **The zid stays.** §3.3's SHOULD that an owner state `meta.zid` binds
  either form, so the reference's compact descriptor carries the zid, 16 B
  of its 36. The memo's 22 B for zenoh-modem's node is without it.
- **A seq for every put.** The seq is the as-of mark's (C5a's decision):
  at start the last seq minted before the descriptor, the status and the
  state put before the tokens included; at a new run 0, as at a re-mint.
- **No new version.** C5c extends 0.120's entry, since the form was not
  yet adopted and nothing merged between.

**C3: the archive attachment's compact form.** Each archive reply's
attachment named the value's type identity as JSON: `iface`, a 71-B
fingerprint, the type object (its own 71-B schema id) and `confirmed`,
248 B for zenoh-modem's `modem.v3/state/oper` (the memo's measurement).
The memo's C3 row names the revision by its catalog index and the resource
by its place: 3 bytes. Its questions 6 and 8 kept their defaults: the
resource stays, a checked index, and an archive given a catalog SHOULD,
not MUST, write the compact form.
- **§4.4, "Each reply's attachment".** Two forms, told apart by their
  length: exactly 3 bytes is the compact form, any other the JSON form,
  unchanged. A JSON object holding the four members is never that short.
  `[F: archive/attachments.json]`
- **"Writing it".** An archive given a catalog SHOULD write the compact
  form. `[Sc: state.md §5]` It writes JSON for a revision its catalog
  does not list and a resource past the 128th, and with no catalog. The
  archive's catalog is the one its descriptor names, or across a
  constrained face the deployment's word, as §8.6 says of an owner's.
- **"Reading it".** A reader of an archive's replies MUST read both forms.
  `[F: archive/attachments.json]` `[Sc: state.md §5]` The `confirmed` bit
  needs no catalog. The identity is read through the archive's catalog as
  §8.6 reads an index, and decodes to the JSON form's three members.
- **"What a reply confirms"** reads the peer's confirmation in either form.
- **"The compact attachment".** The layout, index 10 · resource 7 ·
  confirmed 1 · extension 1 · reserved 5, most significant bit first; the
  writer's MUST; the decoding; and seven refusals in order: `extension`,
  `reserved`, `unknown_catalog` (an archive naming no catalog too),
  `unknown_index`, `unknown_revision`, `resource`, `origin`. The first two
  leave nothing read, the key unconfirmed; a later one leaves `confirmed`
  read and the identity unknown, never guessed.
- **`state.md` §5, step 4.** Both archives given the catalog: each reply's
  attachment is 3 bytes; the vehicle's archive, starting empty, aligns
  from the owner-side archive and holds v4 confirmed as its compact
  attachment says; a consumer holding the catalog reads the identity,
  and one holding none reads `confirmed` alone.
- **Appendix C and E** index `archive/`. `RULES.md` gains four rules: the
  reader's MUST under observer marked *reader*, the archive's SHOULD
  under owner, and the writer's and the refusals' MUSTs, static. Its
  "Where it reads" lists gain §4.4, and its baseline mean moves from 12.25
  to 12.31 by hand, as for C5c.

**Decided where the memo left it open (C3).**
- **The refusals and their order.** The memo had a mismatch with the
  origin key "undecodable". The text names each: the bits, then the
  catalog as §8.6 reads an index, the revision, the resource, the origin.
- **A resource that is not a state** is refused `resource`: an archive
  records only state (`state` and `@state`), so an index naming an
  operation or a stream names nothing it could hold.
- **The origin check** covers the interface as well as the resource: the
  pair's interface must be the origin key's, a major included, and the
  kind token and the chunks must match the resource's template.
- **Which catalog.** The memo said the archive's catalog, the one its
  descriptor names. Three bytes carry no id, so a reader learns it there;
  a reader with no descriptor of the archive reads no identity.
- **Where JSON stays.** A revision the catalog does not list, and a
  resource past the 128th, which 7 bits cannot name.

**The cases (C3).** `archive/attachments.json` reuses four revisions of
`descriptors/` and holds two of its own in `archive/contracts/`: `log.v1`
(a state, an explicit state under a template, a stream) and `wide.v1`
(130 states). Three catalogs: `a`, `b` succeeding it and listing a
`ghost.v1` no one holds, and `c`, unrelated, listing two of `a`'s
revisions at other indices.
- **`writes`:** 12, nine compact and three JSON (an unlisted revision,
  the 129th resource, no catalog).
- **`reads`:** 44: 12 accepted, through the archive's catalog and through
  a successor, never through `c`; 29 refused, every token at least once
  and each order between two refusals that the text names; 3 of the JSON
  form by their length.
- **How they were made.** One reading of the text (Python, standard
  library) wrote every case and its expectation, a revision's facts from
  lane P's canonicalizer. A second reading, written from the finished text
  without the first, recomputed every write, read and catalog id from the
  fixture alone. They agreed on every case. Never blessed.

## 0.119 — 2026-11-28: a candidate of either major of `redundancy` draws a 32-bit run and is refused a tokenless interface; only `redundancy.v1`'s session stamps, no keyword changed (#987)

`redundancy.v2` text 0.1 restates `redundancy.v1` without the session's
HLC ([`profiles/redundancy/CHANGELOG.md`](profiles/redundancy/CHANGELOG.md)).
Its candidate fences by run, which every envelope carries already. Three
sentences of this text named a governed interface, which now means
either major. Two now read both, and one stays `redundancy.v1`'s.

**What changed.**
- **§4.3, "A 32-bit run".** An owner draws one when it is a candidate of
  a governed interface "under either major of the profile", citing both
  texts. A `redundancy.v2` follower tells candidates apart by their
  runs, and two candidates' counters would give them alike.
- **§8.2, step 2.** It refuses an owner whose tokenless set names an
  interface it implements whose contract uses `redundancy.v1` or
  `redundancy.v2`. The incumbent of either is the holder of its token.
  `redundancy.v2`'s scenarios §11 is cited beside v1's.
- **§8.2, "Session posture", the exception** is a candidate of an
  interface whose contract uses `redundancy.v1`, where it said "a
  governed interface". A new item beside it, "No exception under
  `redundancy.v2`", says that major's candidate's session runs as any
  owner's.

**What deliberately did not change.**
- **§4.3's table** keeps its row "Every put of a `redundancy.v1`
  candidate". A `redundancy.v2` candidate's puts carry no Zenoh
  timestamp, so they are not on it.
- **§4.2's list of per-key resources** keeps "every state of an
  interface whose contract uses `redundancy.v1`". A `redundancy.v2`
  contract falls outside it as written, and its state is answered by
  snapshot. So does `link.v2` §2.11's list.
- **§4.3, "A candidate's"** under the clock guard, and the line on a
  `desired.v2` desired resource under the table, name `redundancy.v1`
  alone already.
- **Other sentences that name `redundancy.v1`** for what a profile of
  exclusivity does are left: §3.3's `standby`, §6, §8.1's tokenless set
  and first hop, §10 and Appendix D. Each stays true of v1, and
  `redundancy.v2` states the same of itself.
  - §8.1's first hop keeps its MUST NOT for `redundancy.v1`.
    `redundancy.v2` §2.13 states its own, and `link.v2` 0.29's
    `presence_required` reads both majors.
  - Appendix D's `redundancy` row serves both majors: W105 reads it for
    a contract that lists either, as the reference does today.
- **No keyword.** The three sentences state no MUST or SHOULD. 298 rules.
- **Observer** stays 0.37.
- **No fixture moved.** No contract in `conformance/` uses
  `redundancy.v2`.

**Verified.** The reference's `redundancy.v2` candidate runs its
session without timestamping, and only a `redundancy.v1` candidate's
stamps (#987's N2). zk2py's round 128 read this entry cold and ran both
majors' candidates live.

## 0.118 — 2026-11-28: editorial: §9.2's cascades 7 and 8 read E044 as a type's placement, never its declaration, as both linters do, no keyword changed (#1152)

zk2py's round 126 filed F-618 against 0.117's cascade 7: "E051 reads a
type with none of E038 to E045". Read literally, that range holds E044,
so a type at the tag 0 that an explicit stream names would draw E044
alone. Cascade 8's parenthesis said the same of E047's marker half and
E049.

**What E044 is.** It is §7.1's rule on where a packed type goes: an
explicit stream's type, or an attachment, travels with no CH (§9.2's
row, "per reference"). It reads the resource, not the declaration, and
it leaves the type's layout form whole. Every other code of the range
reads the declaration, and only those make a form one that two
implementations could write apart. So the text was wrong, and both
linters were right.
- **Measured** (zk2py's `packed_tag_live`, round 126): over the 304
  contract files under its three roots, zk2py's linter and `zk2 contract
  lint` agree. A type at the tag 0 as an explicit stream's type or an
  attachment draws E044 and E051 at both. A frame resource whose record
  type has a marker, its attachment that type, draws E044 and E047 at
  both.

**What changed.**
- **Cascade 7.** E051 reads a type whose declaration has none of E038 to
  E043 and E045. Its last sentence, "as E038 to E045 do", reads "as those
  lints do": E044 reads only a type a resource places. A new item says
  E044 is no finding of the declaration, and that a type at the tag 0
  an explicit stream names draws both.
- **Cascade 8.** E047's marker half and E049 wait for a packed
  declaration with no finding (E038 to E043, E045). An attachment's E044
  does not stop them.
- **§9.4, "Its declarations"** are linted E038 to E043 and E045, and its
  placement E044, where it said E038 to E045.
- **A new fixture, `contracts/e051-packed-place`,** over
  `schemas/packed/tag.json`: `Zero` as an explicit stream's type, and as
  a frame resource's record type and attachment. Two E044, one E047 and
  two E051, `Unnamed`'s among them. Written by reading the text;
  `zk2 contract lint` of a5055e41, run as a black box, reports exactly
  those codes. 118 contract fixtures.

**What deliberately did not change.**
- **No code moves:** both linters already report what the text now
  says. A contract's validity does not move either, only the codes
  §9.2 asks for exactly.
- **No keyword.** The cascades state no MUST or SHOULD. 298 rules.
- **Observer** stays 0.37.

**Not verified.** The reference's and zk2py's conformance runners have
not run the new fixture. The black box read it alone.

## 0.117 — 2026-11-28: §9.2's E051, a packed type whose layout tag is 0; §7.5 accepts a heartbeat's tag 0, and says why (#1152)

alarms.v2's `Alarm` record, as first drafted, hashed to the tag 0 (#984).
§7.6 derives a type's tag from 4 bits of its layout form's sha256, so one
layout in 16 has the tag 0. §7.5 writes 0 in the CH of a record of any
other kind, and observer §7.3 sniffs a payload whose tag is 0. A tool
holding no type would read that type's records as some other payload's
bytes: the draft's fixture held a case where `{"state":"firing"}` read as
a valid record. The draft swapped two fields to reach the tag 11. An
adopter's contract has no one to notice.

**What changed.**
- **§9.2, E051:** a packed type whose layout tag is 0, per type. A
  contract that declares one is invalid.
- **Cascade 7.** E051 reads a type with none of E038 to E045, in a file
  without E028: only such a type has a layout form whose JCS bytes every
  implementation agrees on (§9.6). It reads every type the file
  defines, whether a resource names it or not, as E038 to E045 do.
- **§7.6, "The tag".** A new item, "Never 0": why, and how an author
  moves a tag. Two fields of different forms swapped, a bound moved, a
  reserved code or a marker added each change the form. A rename does
  not, since names are left out of it.
- **§7.6, "What the checks catch".** Another type or revision matches a
  type's tag 1 time in 15, where it said 16: a type's tag is now from 1
  to 15.
- **A derived type may be 0** (§7.6, cascade 7; zk2py's round 126,
  F-619). A type a profile derives from the declaration, as `config.v2`'s
  `Record` and `Set<T>` (`config.v2` §3), has no form its author writes,
  so its author could move no field of one at 0. E051 does not read it.
  A tool that holds the contract reads it by its resource; one that holds
  none sniffs it, and that residual is accepted, as a heartbeat's is. Such
  a type matches another 1 time in 16. `config.v2`'s `derive.json` case 2
  derives one at 0, and its contract loads.
- **§7.5, "The heartbeat".** A new item, "Its tag may be 0". One revision
  in 16 has a heartbeat whose tag is 0. No lint refuses it. The key and
  the form tell a heartbeat from an owner heartbeat and from a record,
  never the tag, and a tool never reads a heartbeat as a record
  (observer §7.3). A revision cannot move its tag as a packed type does:
  its fingerprint is the whole contract's.

**What deliberately did not change.**
- **No derivation.** A tag derived so as to skip 0, or a heartbeat's from
  more bits, would move the tags already published, and every record and
  heartbeat written under them. The issue's default rejected both.
- **A heartbeat's tag 0 is accepted,** as §7.5 already admitted (the
  issue's default for its third item). The text now says why.
- **A frame's tag** (§7.7) is the frame form's, 0 for one declaration in
  16, and no lint reads it. E051 reads a frame resource's record type
  as any packed type, though only the frame's tag travels in CH. #1152
  asked about packed types; a frame's tag 0 is left to its own issue.
- **The reader's checks** (§7.6, "Reading") are unchanged: a reader still
  compares CH's tag with the type's.
- **No keyword.** E051 is a lint, as E044 is. `RULES.md` gains its rule id.

**The cases.**
- **`contracts/e051-packed-tag`:** a file of three types. `Zero`, an
  `int` from 0 to 127 then a marker, has the tag 0. `Unnamed` is its form
  under other names, and no resource names it: the tag 0 too. `Fine` is
  `Zero` with a maximum of 100, the tag 11. Two E051.
- **`contracts/e028-packed-tag`:** `Zero` beside a type whose bounds lie
  outside the canonical domain. E028 alone, once for the file.
- **`packed/vectors.json`:** `Grow`, an `int` from 0 to 127 then a marker,
  had the tag 0, and no contract could list it. Its maximum is now 100,
  still 7 bits, so its marker still ends on a byte boundary. Its layout's
  form, sha256 (`3f95fe8a…`) and tag (11) moved, and so did its three
  reads' tag. Their bytes and readings did not: 5 is written the same.
  The reference's copy of the schema, `zenkey/tests/contracts/packed/`,
  moves with it.
- **How they were made.** Each tag was computed by an independent
  reading of §7.6 (Python, standard library: the form, its JCS bytes,
  their sha256), checked against the 14 layouts of `packed/vectors.json`
  that lie inside the canonical domain, and then against the reference.
  Never blessed.

**The survey (#1152's second item).** Every packed type that `spec/`,
`examples/zk2/` (with its `.history`), `zenkey/tests/contracts/` and
`zenkey/bundles/` declare: 287 declarations in 97 files, each published
bundle's included.
- **No published revision and no adopter's mapping** has a type at the
  tag 0: not zenoh-modem's `modem.v3` and `sx1262_config.v1` (each of
  their revisions in `.history`), nor `health.v2`, `desired.v2`,
  `config.v2`'s `rfcfg.v1`, `telemetry.v2`'s `meterframe.v1` or
  `link.v2`'s `probe.v1` and `sampler.v1`.
- **`packed/vectors.json`'s `Grow`** had it, with the reference's copy.
  Both are moved above.
- **`frame/layouts.json`'s `Tick`** has it. It is a frame fixture's
  record type, which no contract lists. Its records travel as frames,
  under the frame's tag, so it is kept.

## 0.116 — 2026-11-28: zk2py's rounds 116 to 123: a run's record that is gone, "by then" as the answer's arrival, a tool's raw body, a conditional read's bytes itemized, a 1.10.1 router's QUIC batch, and which mentions of 1.10.1 reach 1.10.2 (#609, #986, #1165)

zk2py's rounds 116 to 123 filed ten findings against the core: F-569 to
F-572, F-578, F-587, F-597 and F-607, F-608 and F-610. Each is answered
here. `observer.md` 0.36 holds F-572's and F-607's reader halves
([`observer-CHANGELOG.md`](observer-CHANGELOG.md)).

**One rule added: §4.3, a run's record that is gone (F-578, a gap).**
- **What was measured.** An author lost the file of its run's record and
  started again on its path. zk2py's and the reference's both read a
  first start, took run `0000` again, and wrote under it. The other
  implementation's target then missed two documents.
- **Why the owner cannot meet the MUST NOT alone.** A lost record and a
  first start both find no record. No sentence said how to tell them
  apart, and nothing on the owner's side can.
- **Now.** A deployment MUST NOT start an owner on a record's path where
  that owner's record was lost, nor on a record restored from an
  earlier state. It starts it with none, and the owner draws 32-bit
  runs. `[Sc: profiles/desired/scenarios-v2.md §6]` §2.6 already named
  a restored record as a reused run's cause.
- **Not taken:** a record made only by provisioning, read as spent when
  absent. It would change every owner's first start, and both runtimes.
  The deployment knows what it lost.
- 298 rules: deployment 19, where it was 18.

**Answered with no rule changed.**
- **"By then" (F-569, §4.2)** is when the answer arrives, twice. A value
  heard after it, before the GET ends, changes nothing.
  `seed/held.json`'s case 29, by hand: case 24 with a put heard after
  the answer, which still reads again. 30 cases. The reference's merge
  decides as each answer arrives, and so does zk2py's.
- **What a conditional read saves (F-570, §4.2).** It said "the value's
  bytes and no others". With a 16-bit run, an unchanged answer saves
  the member's page less its 6-byte held stamp: the record and 16 bytes.
  The request grows by 9. So it pays where the member is unchanged in
  more than 9 reads of every 16 + n, n the record's bytes.
- **A conditional read's bytes (F-571, Appendix B)** are itemized: the
  request's 12, the unchanged reply's 94, of which 7 were unnamed, and
  the final's 4 by its layout, 6 as the zk2c W2 run measured it. 119
  bytes is one SDU's, and two are 138.
  - 0.110's entry said `desired.v1`'s re-read is 222 bytes. That is a
    31-byte request SDU and a 191-byte reply SDU, Appendix B now says.
    0.110's entry stands as a record.
- **A tool's raw body (F-572, §4.2).** The rule on the held stamp a
  reader sends binds the one it sends of its own. A tool's raw GET
  carries its user's payload, holds nothing and merges nothing.
  Observer §4.1 says what it shows.
- **A `desired.v2` resource of a contract that uses `redundancy.v1`
  (F-587, §4.3)** carries a Zenoh timestamp, as §4.2's list and §4.3's
  table say of every state of such a contract. The line under the table
  now says so. `link.v2` 0.26 says the same of its floor.
- **An event's time (F-597, §2.6)** is unknown while the guard holds.
  It said "as a heartbeat's is", which 0.113 made untrue: a heartbeat's
  is then the ahead time, which an event's has no code for.
- **Which mentions of 1.10.1 reach 1.10.2 (F-607, §0, Appendix B).**
  §0's rule is of zenoh's own crates. A binding's release names that
  binding's facts in that release alone. "One binding's facts" says
  which were read in 1.10.2: zk2py's three of zenoh-python, and neither
  of zenoh-pico's.
- **A 1.10.1 router's QUIC batch (F-608, §8.5).** The bullet "a link's
  batch is the minimum of …" now names its one exception, Appendix B's.
  On 1.10.1 a QUIC link's best-effort companion runs this end's size.
  `link.v1` §2.1's `batch_bytes` reads §8.5, so it says so by reference.
- **A time counted from a catalog not held (F-610, §8.6).** Refusing the
  id refuses a time counted from its epoch. What a reader does with a
  record that holds one is its profile's. `health.v2` 0.3 refuses it
  whole.

**0.113's "Not verified" (F-601).** It said the reference still wrote
all ones while its guard held, and refused `ffffffffff80`. At 08f3600a
its owner wrote the ahead time, as a heartbeat's and an owner
heartbeat's, and `zenctl echo` read zk2py's as ahead (zk2py's round
120). 0.113's entry stands as a record.

**What deliberately did not change.**
- **The reference's run store** reads a missing record as a first
  start. The new rule binds the deployment, and the code half asks the
  owner example's `--run-file` help to say so.
- **No fixture's reading.** Case 29 is new, and no case moved.

**Not verified.** No cargo was run. Case 29 was read against the
reference's runner and `seed::unchanged`.

## 0.115 — 2026-11-27: Appendix D and §8.1 name `alarms.v2` (#984)

`alarms.v2` text 0.1 is a new major of the alarms profile, on a
bandwidth-first wire
([`profiles/alarms/CHANGELOG.md`](profiles/alarms/CHANGELOG.md)). It
needs no core rule on the wire: its record is §7.6's as it stands, its
confirmation `freshness.v2`'s heartbeat, and its late joiner's state
§4.2's snapshot. The core names it in two places.

**What changed.**
- **Appendix D's vocabulary table.** The `alarms` row gains
  `alarms.v2` §4's one key, `rules`: a service's own table of its alarm
  rules. W105 reads the table of the major a contract uses, as §10
  already says, and as `telemetry.v2`'s `series` is read.
  - `alarms.v1`'s table stays empty. The paragraph under the table now
    says "a contract that lists `alarms.v1`", where it said "a
    contract".
- **§8.1, the tokenless set.** The framework interfaces a deployment
  SHOULD name there read "`alarms.v1` or `alarms.v2`". An instance
  implements one of the two (`alarms.v2` §2.1), and either is one every
  service of such a deployment implements.

**What deliberately did not change.**
- **No rule, and no lint's rule.** The SHOULD of §8.1 is the same
  SHOULD, with one more name. 297 rules.
- **§4.3's table.** A state of a contract that uses `freshness.v2`
  carries no Zenoh timestamp, and `alarms.v2`'s two states are such.
- **§7.6.** `alarms.v2`'s record uses its kinds as they stand. Its
  alert key is a `counter` of 64 bits, since E028 admits no `int` bound
  outside ±(2^53 − 1).
- **Observer** stays 0.35.

**Evidence.** Three contracts in `conformance/contracts/` show W105
reading the `alarms` row by major, with §4's example table:
- `ok-alarms-v2-rules`: the table under `alarms.v2`, no finding;
- `w105-alarms-rules`: the same table under `alarms.v1`, W105;
- `w105-alarms-v2-vocabulary`: `alarms.severity_default` under
  `alarms.v2`, W105.

The reference's linter reads them so, and `expect.json` holds their
codes and fingerprints, with their canonical forms beside them.

## 0.114 — 2026-11-27: §0 and Appendix B: zk2 is specified against zenoh 1.10.2, each fact read in 1.10.1 beside it, no keyword changed (#1165)

The reference's lock moves zenoh from 1.10.1 to 1.10.2. Adopters
already resolve 1.10.2: the crates ask for `zenoh = "1.10"`. 1.10.1's
routers stay in the field, so both are read here.

**What changed: §0.**
- **"Zenoh."** zk2 is specified against 1.10.2. Each fact of Appendix B
  was read in 1.10.2 and in 1.10.1, and says where the two differ.
- **A text that names 1.10.1** says what was read or measured there.
  1.10.2 does the same unless Appendix B says otherwise. That covers
  this text's other mentions, observer.md's and the profiles'.

**What changed: Appendix B.**
- **Its title** is "Zenoh 1.10.2 facts relied on". A new paragraph,
  "1.10.1 and 1.10.2", says how it was read: both sources side by
  side, the files diffed, and each fact holding in both unless it says
  otherwise.
- **A file and line are 1.10.2's.** `resource.rs` is one line shorter
  past its line 650 (zenoh#2838 rewrote `split_first_chunk`). "Keys
  across a face" and "A lost declaration" cite 739, 741–757, 660–728
  and 1004, where they cited 740, 742–758, 661–729 and 1005. Every other
  file they cite is the same in both.
- **Four facts say what differs.**
  - **`BestMatching`.** A face's queryables on one resource count as
    `complete` when any of them is. In 1.10.1, on a router's south-bound
    face, a client's among them, the last one declared decided
    (zenoh#2845). O1's owner declares each operation's queryable
    `complete`, so its guarantee is the same on both.
  - **A link's batch.** A QUIC link of mixed reliability bounds its
    best-effort companion by the negotiated batch, and a 1,150-byte
    datagram MTU. In 1.10.1 it took this end's configured size alone
    (zenoh#2870). No face runs QUIC.
  - **A push that closes a transport.** The first push to fail still
    waits `wait_before_close`, and closes the transport. 1.10.2 then
    fails every later push to it at once, and drops it without a
    `Close` (zenoh#2709). The far end sees its link close either way.
    §2.7's bound and observer §5.2's watch rest on the first push,
    which is unchanged.
  - **A process's receive threads.** Measured on 1.10.1, a router
    beside a blocked callback lost samples, and its closes stalled.
    zenoh#2709 is aimed at that stall. It was not measured on 1.10.2.
- **Two facts gain a sentence.** zm-1.10.2-r1's 10 s
  `wait_before_close` is the fork's own change: stock 1.10.2 keeps 5 s.
  The liveliness reproduction's `766b455` is in 1.10.2's history, with
  only four QUIC, SHM and TLS changes after it.
- **"Read in zenoh 1.10.1's"** becomes "Read in zenoh's", and "read
  from zenoh 1.10.1's source" becomes "read from the source of both".

**What deliberately did not change.**
- **No rule.** Every fact holds in 1.10.2 as the rules read it. A defect
  1.10.2 fixes keeps its rule, since 1.10.1's routers stay in the
  field. Whether one can go is #936's question.
- **What a deployment provides** (observer §5.2): routers in processes
  of their own. zenoh#2709 may make that premise unnecessary on 1.10.2.
  Nothing measured it, and 1.10.1 needs it.
- **Measurements** stay as they were taken, on 1.10.1. Each rests on
  code that 1.10.2 keeps, but the receive threads' above.
- **Other mentions of 1.10.1** in this text, in observer.md and in the
  profiles stay. §0's new sentence reads them.
- **`docs/zk2/upstream/`** keeps its versions: each reproduction pins
  one on purpose.
- **zenoh-pico's and zenoh-python's facts** are those bindings'.
  zk2py's move to 1.10.2 is its own round.
- **`RULES.md`** is unchanged: no keyword moved.

**Why.** A text specified against a zenoh the reference no longer runs
says nothing of the zenoh it does. Each fact was diffed, file by file,
between the two releases. `docs/zk2/architecture.md` Appendix B, the
sourced list, says where 1.10.2's lines differ. `link.v2` 0.25 adds the
binding `zenoh-1.10.2`
([`profiles/link/CHANGELOG.md`](profiles/link/CHANGELOG.md)).

## 0.113 — 2026-11-22: §7.5: a heartbeat's time says "ahead" while its owner's clock guard holds (#986)

An owner whose clock guard holds wrote its heartbeat's time as unknown,
all 42 bits set. So did an owner whose clock reads no instant the epoch
codes, such as a device with no real-time clock at boot. A reader could
not tell the two apart. `health.v1` therefore had its owner publish a
`clock_ahead` fault again every period, and answered a heartbeat alone
"unobservable". This version gives the first case a code of its own, so
that one heartbeat answers the clock question.

**What changed: §7.5, a heartbeat's time, in both layouts.**
- **The ahead time** is the seconds all ones with the millisecond code
  1022: `0x3fffffffffe` in 42 bits, the unknown time with its last bit
  clear. It says the owner's clock guard holds (§4.3, "Ahead"), and
  carries no instant.
- **The unknown time** is still all 42 bits set. It now says one thing:
  the owner's clock reads no instant the epoch codes.
- **Unused** is every other millisecond code from 1000 up: 1000 to 1021
  under any seconds, and 1022 or 1023 under seconds that are not all
  ones. The body's `code` refusal and the owner heartbeat's read "an
  unused millisecond code".
- **An owner heartbeat's time** is a heartbeat's, the ahead time
  included: one time for every group.
- **Two keyword rules.** An implementation that reads a heartbeat's
  time MUST read it as an instant, as unknown or as ahead, and MUST NOT
  read the ahead time as unknown, nor as an instant.
  `[F: heartbeat/times.json, bodies.json]` 297 rules (implementation
  81).
- **§4.3** follows: "Minting" and "What goes on" say the heartbeat
  carries the ahead time while the guard holds, where they said its time
  is unknown.
- **Who writes it** is `freshness.v2` 0.12's §2.10: an owner MUST, while
  its guard holds
  ([`profiles/freshness/CHANGELOG.md`](profiles/freshness/CHANGELOG.md)).

**The compatibility cost.** A reader built before this version reads
the ahead time as an unused code. It refuses the body (`code`), and an
owner heartbeat whole, with every group.
- **So to that reader** the heartbeat confirms nothing while the
  owner's guard holds. Every member the heartbeat covers goes stale to
  it after its horizon: a `health.v1` status after 60 s, and every other
  `freshness.v2` collection of that owner with it.
- **Before**, the same reader read the time unknown and confirmed.
  Stale is the safe side, and it is a visible regression during a drift.
- **It ends with the drift.** The first heartbeat after the guard
  releases is read again. Its seq follows a gap, so the members read as
  after a lost delivery until the next one.
- **Readers move first.** A deployment updates its readers before its
  owners, as for the owner heartbeat.

**Evidence.**
- `heartbeat/times.json`: 16 writes and 18 reads. Three writes are an
  owner whose guard holds, under an epoch, with no catalog and on a
  clock past the epoch's range. The read of `ffffffffff80` is the ahead
  time, where it was `code`. Five reads are new: the ahead time with no
  catalog, and four unused codes around it.
- `heartbeat/bodies.json`: 18 writes and 42 reads. A body of sections
  under the ahead time is written and read back.
- `heartbeat/owner.json`: 14 writes and 47 reads. One group and W2's
  three are written under the ahead time, and 1022 under a known second
  is refused.
- **`earlier`.** Each case whose bytes a reader of 0.112 refused states
  that refusal beside its expectation, as `earlier`. It is no
  expectation of this text. It shows the cost above.
- **Computed twice.** One script wrote the cases, after recomputing
  every write the three files held with its own writer. A second,
  written from the finished text, computed each new expectation again.
  Both are the drafter's, kept out of the repository. No file was
  blessed.

**Also changed, for `health.v2` text 0.1**
([`profiles/health/CHANGELOG.md`](profiles/health/CHANGELOG.md)).
- **Appendix D's vocabulary table** gains a row for `health`:
  `health.v2` §4's `reasons`, `details` and `codes`. W105 reads the
  table of the major a contract uses, as §10 already says. `health.v1`
  publishes none, so a contract that lists it draws no W105 for a
  `health.<key>`, as before.
- **§4.3, "The report"** names both ways: the heartbeat's ahead time,
  and the `clock_ahead` sample, which a `health.v2` owner publishes
  once.
- **No keyword, and no lint's rule.** No contract in `conformance/`
  writes a `health.<key>`, so no fixture moved.

**What deliberately did not change.**
- **A frame's time, an event's and a snapshot's.** None has an ahead
  code. A snapshot's times are minted from the clock ahead, as before,
  and no router reads them.
- **The envelope's parse**, the digest, the map and the sections.
- **Observer** stays 0.35. It says how a tool shows a frame's and an
  event's unknown time, and nothing of a heartbeat's.
  `freshness.v2` §5 says a tool shows the ahead time as ahead.

**Not verified.** No implementation has read these cases. The reference
still writes all ones while its guard holds, and refuses `ffffffffff80`:
its change is #986's code half.

## 0.112 — 2026-11-22: a desired resource of a contract that uses `desired.v2` leaves §4.3's table, no keyword changed (#986)

`desired.v2` text 0.1 makes a document's version its in-band stamp
([`profiles/desired/CHANGELOG.md`](profiles/desired/CHANGELOG.md)). Its
desired resource then needs no Zenoh timestamp. Three places of this
text named every desired resource, and now name `desired.v1`'s alone.

**What changed.**
- **§4.3's table.** The row "A `desired.v1` desired resource" reads "A
  desired resource of a contract that does not use `desired.v2`". A line
  under the table says what a `desired.v2` one does: it carries no Zenoh
  timestamp, and a GET of it is answered by snapshot.
- **§4.2's list of per-key resources** reads the same way.
- **§4.3, "A profile's order"** names `desired.v2` §2.6 beside
  `desired.v1`'s: an older version of a remembered run is refused,
  whichever run is held.
- **Appendix D's vocabulary row** for `desired` names the three keys
  `desired.v2` §4 adds: `report`, `pointers` and `details`. W105 reads
  the table of the major a contract uses, as §10 already says.

**Why "does not use `desired.v2`".** A contract uses one major of a
profile (§10), so today that is a contract that uses `desired.v1`. The
wording follows what an owner checks: the resource is per key unless its
revision lists the major that takes it out.

**What deliberately did not change.**
- **No keyword.** S1 and S2 read the table, and the table's wording
  moved, not its rule. 295 rules.
- **§4.2's conditional read** is as 0.110 left it. `desired.v2` is its
  first user, and redefines none of it.
- **A desired resource under `redundancy.v1`** stays per key under
  either major: every state of such a contract is.
- **No fixture moved.** No contract in `conformance/` uses
  `desired.v2`.
- **Observer** stays 0.35.

**Not verified.** No implementation has read this entry's wording. The
reference still stamps every desired resource: its change is #986's
model and runtime work.

## 0.111 — 2026-11-21: editorial: `conformance/heartbeat/` indexed, a put with no envelope on a heartbeat's key pinned, and what "written against" says, no rule changed (#609, #1110)

zk2py's round 114 read 0.109 cold, and filed F-560, F-561, F-563 and
F-564 against the core's files. Rounds 113 to 115 filed sixteen more
against the texts that adopt the owner heartbeat. `freshness.v2` 0.11,
`link.v2` 0.22 and observer 0.35 answer those
([`profiles/freshness/CHANGELOG.md`](profiles/freshness/CHANGELOG.md),
[`profiles/link/CHANGELOG.md`](profiles/link/CHANGELOG.md),
[`observer-CHANGELOG.md`](observer-CHANGELOG.md)). 0.110 is #986's, and
this entry sits on it.

**Answered: F-564, minor. Appendix C and Appendix E.**
- **Appendix C** gains a row for `conformance/heartbeat/`, whose
  `owner.json` nine rules of §7.5 cite, and one for
  `conformance/packed/`, §7.6's.
- **Appendix E** gains a `heartbeat/` entry: each of its five files'
  format in brief, `owner.json`'s six lists among them.
- **Why now.** The directory dates from 0.81, and the two lists of 0.109
  were added to a file no appendix named.

**Answered: F-563, minor. Two sentences of §7.5 with no case.**
- **A put with no envelope.** §7.5 now says what one is: a put under
  another `Encoding` than `zenoh/bytes`, whose bytes are not parsed.
  - `envelope/carries.json` gains three cases, written by hand: each
    heartbeat key under `application/octet-stream` carries no envelope,
    and an owner heartbeat's key under `zenoh/bytes` carries one. The
    reference's `wire::carries` reads the three so, by its source.
  - The refusal itself, `form`, has a case too, added with the code
    half. A `forms` case of `owner.json` may state an `encoding`, and
    one that states none is under `zenoh/bytes`. The sixth case is an
    owner heartbeat's own bytes under `application/octet-stream`,
    written by hand: `form`, on either key, no byte parsed.
  - The reference's runner reads it through `wire::read_put`, which
    finds no envelope. It passes as written.
  - Both implementations refuse such a put on a bus (round 114's
    `owner_heartbeat_live --reference`).
- **A reader that holds one revision.** §7.5 names where it is pinned:
  `freshness.v2`'s `apply.json`, whose reader of `vital.v1` alone skips
  three groups by their sizes, their bits no revision's.
  - `owner.json`'s description says that a `beside` reader holds every
    layout's revision, so it skips none.
  - Its case of a reader with no catalog had a note about "the one
    whose revision it holds". The case states no revision. The note
    says "whatever revisions it holds". No vector moved.

**Answered: F-561, minor. `profiles/README.md`, "written against".**
- **The finding.** `desired.v1` 0.14 and `redundancy.v1` 0.11 each
  restate one sentence over S4's consolidation `None`, a rule of 0.100.
  Their headers say core 0.73.
- **What the header says** is now written down: the core version a
  text's rules were last read whole against. An entry may restate one
  sentence over a later core's rule. It then names that core, and the
  header stays.
- **Both entries do name it.** `desired.v1` 0.14 says "Since core
  0.100", and `redundancy.v1` 0.11 "Core 0.100 moved S4's GET".
  `freshness.v2` 0.8 kept its header the same way.
- **Not taken: "written against core 0.100" in the two headers.**
  Neither text was read whole against it. Their entries say which other
  sentences are older still.

**Answered: F-560, minor. 0.109's entry, below.**
- **It says** "`RULES.md` lists 285 rules, 283 in 0.108", and that
  `observer.md` stays 0.33, with no text saying yet what a tool shows of
  an owner heartbeat.
- **It was written on its branch** before `freshness.v2` 0.9 and
  observer 0.34 merged. The tree it merged onto held 286 rules, 284
  before it, and observer 0.34, whose §7.3 and §7.5 say what a tool
  shows.
- **The entry stands as a record.** This one corrects it. The owner's
  88 rules and the 75 static ones were right.

**Added: §7.5, "A reader needs the catalog too", one item.** Which
catalog its owner names is in the owner's descriptor, or the
deployment's word (§8.6). Where a reader learns it, and what it does
with a put heard before, is `freshness.v2` §2.5's to say (its 0.11,
F-557).

**Deliberately not changed.**
- **No rule and no keyword.** `RULES.md` lists 295 rules, as before.
- **§8.6.** It already says where an owner states its catalog, and that
  across a face it is the deployment's word.
- **`owner.json`'s vectors.** Its 104 cases stand, and `forms` gains
  the one above, 105. Three sentences of its description and one note
  moved.
- **Every profile's header.**

## 0.110 — 2026-11-21: a conditional read: §7.5's held stamp, and §4.2's owner and reader (#986)

A reader that holds a member's value and reads it again is answered the
whole value, changed or not. `desired.v1`'s target does so every 300 s.
This version lets the reader name the mutation it holds, and lets an
owner whose member is unchanged answer in 6 bytes. No profile adopts it
yet: `desired.v2` will (#986). `observer.md` stays 0.34.

**Added: §7.5, "The held stamp".**
- **The bytes.** `CH · run · seq`: a snapshot's header with no body, form
  7 with tag 0. It is 6 bytes, or 8 with a 32-bit run. It is the same on
  a state GET and on its reply, under `zenoh/bytes`.
- **On a state GET**, the payload is read in three steps. No payload, or
  one of no byte, carries no held stamp. A payload under another
  Encoding is none (`encoding`). Any other is parsed, and refused in
  order: `sample_kind`, `tag`, `short`, `trailing`.
- **On a reply**, a snapshot's envelope with no byte after its seq is a
  held stamp, never a page. One whose tag is not 0 is refused `tag`.
- **The bytes decide which.** A page's body is 10 bytes or more, so the
  length alone tells a held stamp from a page.
- **Four rules**, all static: the writer's, the GET's parse, the reply's
  tag, and the round trip.

**Added: §4.2, "A conditional read".**
- **The owner.** It SHOULD answer a member read of one concrete key with
  the held stamp alone, when the member's last mutation carries exactly
  that stamp. It MUST NOT answer with a held stamp in any other case.
- **Whole otherwise.** Another seq, another run, the other width, no
  member held, a refused payload and every other kind of GET are
  answered as a GET with no payload is.
- **The reader.** A consumer or a tool MUST NOT send any stamp but the
  in-band stamp of the mutation it holds for the member. It MUST NOT
  read a held stamp as unchanged unless it answers the GET that carried
  the same one. It MUST accept a snapshot in answer.
- **What unchanged says.** The member's last mutation was the one named
  when the owner answered. The reader keeps what it holds. A held stamp
  carries no value, no time and no confirmation.

**Changed: S2 and the member read's answer.** Each now names the
conditional read as its one exception. An owner that answers every GET
whole breaks no MUST.

**Why a refused payload is answered whole.** A state GET has no error
form, and silence is no verdict (O5). A refusal would cost the reader
its read. The whole answer is always right, and it is what an owner
built before this version sends.
- **Measured:** the reference built from main answered a GET that
  carried its member's own held stamp with the member's 43-byte
  snapshot. It answered another stamp, and two bytes that are no held
  stamp, the same way.

**Why the reply's stamp must be the one sent.** One stamp names one
mutation, since a run is never reused and a seq never wraps (S7). So
"unchanged" is about the value a reader holds only when the reader
holds that mutation. A held stamp that answers no such GET establishes
nothing, and is counted undecodable as `held`.

**What the design memo had, and what this text has instead.**
- **The memo:** a state GET's query "carries a held stamp or no
  payload". **Here:** a payload of no byte is also none, and a payload
  under another Encoding is refused `encoding`. Both are answered whole.
- **The memo** did not say what an answer does to the omission rule.
  **Here:** it counts as its mutation heard again by the GET, where the
  reader still holds it. So another instance's snapshot of no entry
  spares the value, as it spares one a snapshot lists.
- **The memo** did not say what an answer does where the reader's value
  moved while its GET was out. **Here:** the later value stands, and an
  answer never steps a member back.

**What it costs across a face** (Appendix B, "A conditional read's
bytes"). Computed through the wire baseline's model, none measured. The
request grows from 12 to 21 bytes. An unchanged reply on a 59-byte key
is 94 bytes, of which 61 are its key and 20 its replier's id. On the
simulated radio a re-read is 159 bytes in SDUs, where `desired.v1`'s is
222 today.

**Evidence.**
- `conformance/envelope/held.json` is new: 9 writes, 34 GET payloads,
  22 replies and 23 answers of an owner.
- `conformance/seed/held.json` is new: 12 stamps a reader sends or does
  not, and 29 merges.
- `conformance/envelope/carries.json` gains 9 reads: a held stamp on a
  put's key reads as a snapshot's envelope.
- `scenarios/state.md` §16 is new. The reference runs it on real
  sessions: steps 1 to 8 against its own owner, and steps 9 and 10
  against a played one.
- The three files' cases were computed twice, by two readings of this
  text that shared no code. The two agreed on every case. The second
  also merges the 41 cases of `seed/snapshot.json` that give
  `collections`, to their expectations.
- The reference then ran every case as written, and none was changed:
  88 in `envelope/held.json`, 41 in `seed/held.json`, and the 46 reads
  of `carries.json`.
- An owner built before this version answers the reference's conditional
  read whole, and the reference accepts it. That was run against a black
  box built from 0.109.

**Deliberately not changed.**
- **The envelope's parse.** A held stamp on a put's payload still reads
  as a snapshot's envelope with no body. `vectors.json` is as it was.
- **A page's reading.** Read as a page, a held stamp is still a body cut
  `short`. A reader built before this version refuses it so.
- **A collection read.** A collection has no single stamp, so none is
  conditional.
- **`observer.md`.** A tool's GET merges as §4.2 says, and §4.2 names a
  tool beside a consumer.

## 0.109 — 2026-11-21: what §3.3's size counts, an owner's `minor` from its file, a group's size never allocated from, and on a heartbeat's key another form refused and the catalog a reader needs (#609, #1110, #1126, #1127)

zk2py round 111 read 0.107 cold and filed F-535 to F-539, none a
blocker. This version answers the core's four, F-535 to F-538.
`desired.v1` 0.14 answers F-539
([`profiles/desired/CHANGELOG.md`](profiles/desired/CHANGELOG.md)), and
`observer.md` stays 0.33. One sentence of §7.5 comes with them, from the
review of 0.108.

zk2py round 112 (PR #1138) then read 0.108's owner heartbeat cold. It
passed `heartbeat/owner.json` 90 of 90 on its first run, and filed F-540
to F-546 at the form's edges, none a blocker. This version answers the
core's five, F-540 to F-544, in §7.5 and §8.6. `desired.v1` 0.14 answers
F-545, and `link.v2` 0.20 answers F-546
([`profiles/link/CHANGELOG.md`](profiles/link/CHANGELOG.md)).
`redundancy.v1` 0.11 repairs the sentence that F-545's has a twin of.

**Changed: §3.3, what an owner may exceed 1 KB with (F-535, an
ambiguity).**
- **Before:** "an owner MAY exceed 1 KB with `interfaces`,
  `capabilities`, `requires` and `profiles`". It read two ways: those
  four alone hold more than 1 KB, or the descriptor does while its other
  members stay small. A second rule asked the second: over 1 KB, the
  other members SHOULD stay within 512 B together.
- **Now:** an owner MAY exceed 1 KB while the rest of its descriptor is
  within 512 B. The rest is the size less the four members.
  `[F: descriptors/ok-over-1kb]`
- **One rule where there were two.** The 512 B SHOULD is the MAY's
  condition now, and is no rule of its own. A descriptor over 1 KB whose
  rest is over 512 B is not excepted, so it misses the 1 KB SHOULD. What
  an owner is asked is as it was: within 1 KB, or the rest within 512 B.
- **The reference** computes exactly this, and did:
  `zenkey_model::descriptor::Size::meets`.
- **0.107's entry is corrected.** It said zenoh-modem's node "exceeds
  1 KB with the four members alone". Its four members hold 947 B, within
  1 KB. The node exceeds 1 KB with a rest of 237 B. That sentence now
  says so, and says that it was corrected.

**Stated: §3.3, what is counted (F-536, an ambiguity).**
- **Before:** "1 KB" had no figure, and "each counted with its name" no
  word on a member's comma.
- **Now, three things.**
  - **The size** is the count of bytes of the document its owner puts
    and answers, as the owner wrote it.
  - **1 KB is 1,024 B,** as the reference's `SIZE_BYTES` already was.
  - **A member** is counted from the opening quote of its name to the
    last byte of its value, and one comma with it. So the rest is the
    size of the same document with the four taken out.
- **Why the comma.** A member taken out of an object takes one comma
  with it, since `format`, `service` and `instance` are always there.
  The rest is then a document's size, and needs no count of its own for
  braces and commas. The reference counted so already. It now counts
  the bytes it serves (`Descriptor::size_of`).
- **Two counts of one node, explained.** 0.107's entry says 1,184 B, and
  round 111 measured 1,167 B. Both are right, of two runs of `zenctl
  gen` over the same three files.
  - Given no catalog and no run file, it draws a 32-bit run: 1,167 B.
  - Given zenoh-modem's catalog and a run file, it states `catalog`,
    21 B with its comma, and a 16-bit run, 4 digits fewer: 1,184 B.
  - 0.107's entry measured the second, and did not say so.
  - Both runs were repeated for this version, on the black boxes of
    e46b040b.
- **The four members' two counts** were 944 B and 947 B. The first
  counts each name and value, as round 111 did. The second adds a comma
  each, as 0.107's entry did and as the text now says.
- **The rule is about an owner's own bytes.** The same members written
  with other spacing are another size. No checker reads a size, so no
  two implementations need agree on a document neither wrote.

**Stated: §3.3, `minor` from the authoring file (F-537, an ambiguity).**
- **Before:** the bullet said what `minor` is, when an owner leaves it
  out, and what it must never state. No sentence asked an owner that
  holds the file to state it, though `presence.md` §2 expects it.
- **Now:** an owner that holds the revision's authoring file SHOULD
  state the file's minor, where it states one. `[Sc: presence.md §2]`
- **Why a SHOULD, not a MUST.** No check reads `minor`. A tool that
  finds none classifies both ways (§9.8). That can leave a pair
  undecided, and is never wrong.
- **A file that states none** (W104) gives its revision no minor. Its
  owner leaves the member out, which the MUST NOT already asked.
- **The reference** already does both. An implementation built from an
  authoring file states the file's minor, and one built from a bundle
  states none (`zenkey/src/descriptor.rs`, `build`).

**Changed: §3.3, "Over 1 KB" (F-538, minor).**
- **Before:** "SHOULD leave out every empty member". By its letter that
  held `interfaces` and a requirement's `bindings`, which the schema
  requires. A descriptor that left either out would be D000.
- **Now:** every member that holds nothing and whose schema default is
  empty. "Empty members" lists the seven, and says that `interfaces`
  and `bindings` have no default and stay.
  `[F: descriptors/ok-over-1kb]`

**Added: §7.5, "The body bounds the sections, never the size".**
- A group's size can claim up to 2^32 − 1 bits. An implementation MUST
  NOT allocate from a size. It takes a group's bits only as the body
  holds them, and a size above the bits left is `short`.
  `[F: heartbeat/owner.json]`
- **The evidence** was there: `owner.json`'s read 17, counted from 0, is
  a size of 2^32 − 1 over a body of a few bytes, refused `short`.
- **The reference** copies a group's bits as the body gives them, and
  allocates nothing from the size (`OwnerHeartbeat::parse`).

**Added: §7.5, "Another form on a heartbeat's key" (F-540, a gap).**
- **Before:** the parse accepts a mutation or a frame on any `stream`
  key, and an owner heartbeat's refusals started at CH's tag. So a
  mutation whose tag is 0 passed them, and its record read as groups.
  The same held of a heartbeat's key since 0.81.
- **Now:** an implementation that reads a heartbeat or an owner
  heartbeat MUST refuse a put of another form on that key, naming
  `form`, before it reads a tag or a body. `[F: heartbeat/owner.json]`
- **It binds a reader of the form,** as the lists above it do. What a
  tool shows of such a put is `observer.md`'s, and unchanged.
- **The name** is the one §2.6 gives a put on an events key that carries
  no event, and §4.2 a stray `reply_del`. A put with no envelope on
  either key is refused the same way, as §2.6's is.
- **A heartbeat on an owner heartbeat's key** needed no new refusal. It
  is form 6, refused `tag` 15 times in 16, as `owner.json`'s read 18 is.
  Under tag 0 it is read as the body it is. The text now says so, and
  says the reverse of an owner heartbeat on a heartbeat's key.
- **The reference reads no body from such a put.** Its readers take a
  put on a heartbeat's key only where it reads as form 6
  (`zenkey::inband::Read::Heartbeat`), and count any other unread.
  Its model names the refusal: `heartbeat::body_of` is the gate of both
  readings, and `OwnerHeartbeat::of` reads an owner heartbeat's put
  through it (`OwnerRefusal::Form`).
- **The reference's tools did show such a put,** as bytes of the key's
  raw type. They now show it undecodable, `form`, a put with no envelope
  too.

**Changed: §7.5, what tells the two layouts apart (F-541, minor).**
- **Before:** "Nothing in the bytes tells the two apart." That is true
  of a body, and not of a put: an owner heartbeat's CH carries tag 0,
  and a heartbeat's its covered revision's.
- **Now:** nothing in a body tells them apart. CH's tag does only most
  of the time, since a revision's tag is 0 for 1 revision in 16. So the
  key chooses.
- **The MUST NOT** names CH's tag among the bytes an implementation does
  not choose by. It asked that already: the tag is a payload's byte.
- **`owner.json`'s description** says "nothing in a body" too.

**Not changed: §7.5 cites `freshness.v2` §3 for both keys (F-542, a
gap).**
- **The finding is right of main at fc16a564.** `freshness.v2` is 0.8
  there, and its §3 names the heartbeat's key alone.
- **`freshness.v2` 0.9 names both** (#1110's H2a, PR #1137):
  `heartbeat/{iface}` and `heartbeats/{class}`, the class `link` or
  `host`. It was read on its branch for this entry.
- **It answers the finding's list.** Its §2.4 says who sends one, which
  interfaces get a group, what a group covers, and what a sixteenth
  interface does. Its §2.5 says what a reader concludes, and its §2.9
  what crosses a face. Core §11.1's Consume names the owner heartbeat's
  key with it.
- **What a tool shows** is `observer.md`'s, which stays 0.33 here.
- **So the sentence stands,** and is true once that text merges.

**Stated: §7.5, "A reader needs the catalog too", and §8.6's first
sentence (F-543, an ambiguity).**
- **Before:** "A reader bound to one interface holds that interface's
  revision alone." It reads a group's index through a catalog, which
  §8.6 said a deployment provisions to owners and to a face's far side.
- **Now:** that reader holds the catalog its owner names, or a
  successor, beside its revision. §8.6 lists each reader of an owner
  heartbeat among those a deployment provisions.
- **Without one it reads no group.** §8.6 refuses each index
  (`unknown_catalog`), its own interface's among them, and the tag finds
  none. To that reader the owner heartbeat confirms nothing, so its
  members go stale: the safe side (`freshness.v2` §2.5).
- **No keyword.** §8.6's "Never a guess" already is the MUST.
- **The reference** refuses so: `Group::entry` with no catalog held.

**Evidence added: `heartbeat/owner.json`'s `beside` and `forms` (F-544,
minor, and F-540).**
- **Before:** "That group alone" cited a file whose `groups` cases each
  read one group. An implementation that stopped at the first refused
  group passed it whole.
- **`beside`, nine cases:** the catalogs and one payload, then every
  group's reading or refusal.
  - W2's three groups with the middle one refused `trailing`, and the
    same owner heartbeat with that group left out. The two others read
    the same in both.
  - The first group refused (`short`), the middle one (`code`), the
    last one (`unknown_index`, read through a successor), and two
    refused around one read.
  - A tag that is not its revision's, which refuses nothing.
  - W2's owner heartbeat to a reader with no catalog, and to one with an
    unrelated catalog: `unknown_catalog` three times each. That is
    F-543's reader.
- **`forms`, five cases:** a mutation and a frame whose bytes after the
  seq are W2's body, under each run width, a mutation whose tag is not
  0, and one with no record. Each is `form`.
- **How they were written.** A reading of this text was written for
  them, in Python with the standard library. It first reproduced the
  file's 89 cases of `writes`, `reads` and `groups`. zk2py's reader of
  round 112, which read §7.5 cold, then read the 14 new cases, and the
  two agree on each. Each group's expectation in `beside` is the one
  its `groups` case gives it alone. Never blessed.
- **The reference's runner reads both lists as written**
  (`heartbeat_owner_vectors`), and all 14 cases pass. It reads each
  group of `beside` from its own bits (`Group::entry`, `Group::read`).
  It runs each `forms` case on both keys, through the gate above.

**The evidence.**
- **`descriptors/ok-over-1kb`** is new: zenoh-modem's node as `zenctl
  gen` served it under the catalog, byte for byte, on one line.
  - It is 1,184 B before the file's newline.
  - It states three of the four members, in 526 B, 366 B and 52 B. With
    a comma each they are 947 B, and its rest is 237 B.
  - It states no `requires`, and no entry of it states `unavailable` or
    `cardinality`.
  - It draws no D code. `expect.json` lists 61 cases, 60 before.
- **§3.3's checks** list the size among what no check reads.

**Migration.**
- **An owner that met 0.107** meets this version, but for a few bytes at
  one bound. 0.107 counted the other members with their names alone.
  The rest also holds the two braces and the commas between them, 7 B on
  the fixture. So other members that 0.107 counted just within 512 B
  can be a rest over it.
- **An owner between 1,001 B and 1,024 B** is within 1 KB.
- **An owner that holds its file and states no `minor`** now misses a
  SHOULD.
- **A reader of an owner heartbeat** that refused `short` already
  changes nothing.
- **A reader that took any put on a heartbeat's key as form 6** now
  refuses a mutation or a frame there as `form`.
- **A deployment that turns the owner heartbeat on** provisions its
  catalog to the readers too.

**Deliberately not changed.**
- **The four members and the 512 B** are 0.107's, and the maintainer's
  to overrule.
- **A rule with one figure** would be shorter: the rest within 512 B at
  any size, and no 1 KB. It would fault a descriptor of 900 B whose
  `meta` holds 600 B, which this rule allows. It is not taken here.
- **No D code** reads a size, and no D code reads `minor`.
- **`token`.** Its default is `true`, no empty list or object, so the
  seven do not hold it.
- **The constrained level's MUST** to fit one fragment (§12).
- **No section number** and no fingerprint moves.

**The figures.** `RULES.md` lists 285 rules, 283 in 0.108. The owner
keeps 88: the SHOULD on `minor` comes, and the 512 B SHOULD goes into
its MAY. The static rules are 75, 73 before, with §7.5's two: the MUST
NOT on a size, and the MUST on another form.

## 0.108 — 2026-11-21: §7.5, the owner heartbeat: form 6 with a group per interface (#1110)

`freshness.v2` sends one heartbeat per interface. On W2's RF link its
three cost 238 KB a day, where the first model said 52 KB (#1110). Each
is a put of its own, with its own envelope and most often its own SDU.
The maintainer chose one heartbeat per owner and class of exposure. This
version defines its bytes. `freshness.v2` 0.9 adopts it
([`profiles/freshness/CHANGELOG.md`](profiles/freshness/CHANGELOG.md)).

**Added: §7.5, "The owner heartbeat".**
- **The layout.** A put's payload, `CH · run · seq · body`, form 6 with
  CH's tag 0. The body is the 42-bit time, a 4-bit count of groups from 1
  to 15, the groups in ascending order of their indices, and one pad.
- **A group** is `index · tag · size · sections`. The index is 10 bits,
  the covered revision's in the deployment catalog (§8.6). The tag is 4
  bits, the one a heartbeat's CH carries. The sections are a heartbeat's
  body between its time and its pad, over that revision's collections.
- **The size** is the count of bits in the group's sections, an unsigned
  LEB128 integer as a snapshot's is. It takes 8 bits while a group is
  under 128 bits.
- **Two readings.** The groups are read with no contract, as an envelope
  is parsed. A refusal there refuses the owner heartbeat: `tag`, `short`,
  `code`, `order`, `leb128`, `trailing`, `pad`. Then each group's
  sections are read with its revision. A refusal there refuses that
  group alone: `unknown_catalog`, `unknown_index`, `short`, `code`,
  `trailing`.
- **The key says which layout.** A heartbeat and an owner heartbeat are
  both form 6, and one body can read as either. So an implementation
  MUST NOT choose the layout by a payload's bytes.
- **Six rules**, all static: the layout by the key, the writer's, the
  two readings' refusals, the round trip, and a refused group read alone.

**Why a size, which #1110's design did not have.** The design's group
was `index · tag · sections`. Its length is then known only to a reader
that holds the group's revision.
- A consumer bound to one interface holds that interface's revision
  alone. It could not find its group behind another interface's.
- A group whose index the reader's catalog does not hold would take
  every later group with it. The design asked that it be refused alone.
- With the size, the first reading needs no contract. A tool shows an
  owner heartbeat's groups by index and size with no revision in hand.

**What it costs.** W2's three interfaces take a 35-byte payload on a
16-bit run: 226 bits of body after the 6 bytes of CH, run and seq. The
design said 32, without the three sizes. At a 39-byte put in a 58-byte
SDU every 28.5 s, that is 176 KB a day, where the design said 167 KB.
Today's three heartbeats, each alone in its SDU, cost 245 KB on the same
basis.

**Evidence.** `conformance/heartbeat/owner.json` is new: 12 writes, 45
reads, 32 groups read through three catalogs, and one body that reads
both ways. `layouts.json` gains four revisions: `alert.v1`, `knob.v1`
and `vital.v1`, W2's three in shape, and `mixed.v1`, whose collections
are of two exposures. Both files' cases were computed twice, by two
readings of this text that shared no code, and the two agreed on every
case.

**Adopted, with `freshness.v2` 0.9: three places that name a heartbeat.**
None is a keyword rule.
- **§11.1's Consume.** Where a binding consumes a collection of a
  `freshness.v2` contract, the grant holds the provider's owner heartbeat
  key too, `…/freshness.v2/stream/heartbeats/<class>`, for each class
  those collections have. A consumer granted the per-interface key alone
  would hear no owner heartbeat.
- **§8.5's liveness.** An owner heartbeat that crosses is evidence for
  each interface it holds a group of.
- **§8.5's horizon of a subscription.** An owner heartbeat's is the
  shortest of the collections its groups cover.

**Deliberately not changed.**
- **The heartbeat.** Its layout, its refusals and its fixtures are as
  they were. An owner given no catalog writes no other.
- **The envelope's parse.** An owner heartbeat is form 6, so the parse
  reads it as it reads a heartbeat: CH, the run, the seq, the body
  unread.
- **§8.6.** A group's index is read as that section already reads one.
- **No class in the core.** Which collections a group's map marks, and
  on which key, is `freshness.v2`'s to say.

## 0.107 — 2026-11-21: a descriptor's `minor` where its revision has one, its empty members left out, and what may exceed 1 KB (#980, #1126, #1127)

#980's C5 memo measured the descriptor a near-side reader GETs from an
owner of zenoh-modem's node shape: `modem.v3`, `config.v1` and
`health.v1`, with `freshness.v2`'s standard interface beside them and
the 30 capabilities `modem.v3` gates on. It was 1,344 B, over §3.3's
1 KB, and it stated `"minor": 0` for `modem.v3` 3.4. This version
answers both. `observer.md` stays 0.33.

**Changed: §3.3, `minor` (#1127).**
- **Before:** the schema required `minor`, and no rule said whose it
  was. A bundle keeps none (§9.5). So an owner that holds only its
  revision's bundle, as generated code does, had no minor to state and
  had to state one. The reference stated 0, and a tool showed
  `modem.v3` 3.4 as minor 0.
- **Now:** `minor` is the minor of the revision the entry names, as its
  authoring file states it. An owner that holds only the bundle leaves
  the member out, and an owner MUST NOT state a minor its revision does
  not have. A checker reads `minor` as optional, and `null` is D000.
  `[F: descriptors/ok-no-minor, d000-minor-null]` `[Sc: presence.md §2]`
- **Why.** #1127 offered two cures: the build embeds the file's minor
  beside the bundle, or an owner with no minor states none. The second
  is taken. A bundle is what a holder serves and what a fingerprint
  names, and a minor carried beside it could disagree with the file's.
  No check reads `minor`, and §9.8 already classifies both ways where
  it gives no order.
- **§9.8** follows: a tool MAY take the order from the minors two
  descriptors state "when both state one and the two differ".
- **§3.3's checks** say that no check reads `minor`, "nor whether it is
  stated".
- **The reference** states a revision's minor where it holds the
  authoring file's contract, and none where it holds the bundle alone
  (`InterfaceEntry::minor` is optional). Its mock owner keeps the
  contract it was given, so `zenctl gen` over `modem.v3`'s file states
  minor 4. Its listings show a minor only where one is stated, and its
  doctor's `contract-drift` orders two revisions only by minors stated.

**Changed: §3.3, size (#1126).**
- **Before:** "An owner's descriptor SHOULD stay within 1 KB", with no
  word for an owner that cannot. The reference wrote every member, an
  empty one included: `"requires": []`, and `"unavailable": []` and
  `"cardinality": {}` in each entry.
- **Now, three things.**
  - **Empty members.** A member whose schema default is an empty list
    or object reads as that default when absent, so an owner MAY leave
    it out when it holds nothing.
  - **What an owner cannot shorten.** An owner MAY exceed 1 KB with
    `interfaces`, `capabilities`, `requires` and `profiles`.
  - **Over 1 KB.** An owner whose descriptor exceeds 1 KB SHOULD leave
    out every empty member, and SHOULD keep every other member than
    those four within 512 B together, each counted with its name.
- **Why those four.** They state what the instance implements, holds,
  requires and follows, and §3.3's checks read each of them. An owner
  cannot shorten one and stay truthful. An entry alone is at least
  100 B, 71 of them its fingerprint.
- **Why 512 B.** What is left is the header (`format`, `service`,
  `instance`, `run`, `catalog`), about 130 B, and `meta`, the one member
  an owner fills as it likes. Half of 1 KB leaves `meta` its zid, a
  host name and a tool's marker, and stops a descriptor growing by what
  nothing reads.
- **Measured** on the reference, the same owner, from authoring files:
  1,344 B before and 1,184 B now. The four members hold 947 B
  (`interfaces` 513, `capabilities` 351, `profiles` 41, and their
  names), and the others 237 B, 61 of them `zenctl gen`'s marker. So
  zenoh-modem's node exceeds 1 KB with its other members within 512 B,
  and meets the rule as now worded.
  - **Corrected in 0.109 (F-535).** This said "with the four members
    alone", which 947 B is not.
  - **The run** was given zenoh-modem's catalog and a run file. Given
    neither, the same owner serves 1,167 B (0.109).
- **The reference** leaves out every empty member the schema defaults
  (`capabilities`, `requires`, `profiles`, `meta`, an entry's
  `unavailable` and `cardinality`, a requirement's `params`). It warns
  of a descriptor over 1 KB only where its other members exceed 512 B
  (`zenkey_model::descriptor::Descriptor::size`).
- **§3.2** follows: an unbound optional role is listed with
  `"bindings": []` "and no parameter bound", where it said
  `"params": {}`.

**The evidence.**
- **Fixtures:** `descriptors/ok-no-minor`, an entry that states no
  minor and no member whose default is empty, and
  `descriptors/d000-minor-null`. `expect.json` lists 60 cases, 58
  before.
- **`descriptor.schema.json`:** `minor` leaves an entry's `required`.
  Each default is as it was.
- **`scenarios/presence.md` §2** gains step 8: an owner implementing a
  revision from its bundle alone states no `minor`, and may leave out
  each member that holds nothing. The reference runs it in
  `s2_the_descriptor`.
- **The reference's own:** `mock_owner.rs` brings up the node measured
  above and checks its minors, its size and that it writes no empty
  member.

**Migration.**
- **A checker of 0.106** requires `minor`. It reports D000 for the
  descriptor of an owner of this version that holds only a bundle, and
  D000 stops its check. A reader that only parsed the member loses
  nothing: no check read it.
- **A reader that took an absent `requires`, `unavailable` or
  `cardinality` for an error** was wrong already: the schema required
  none of them, and `descriptors/ok-minimal` states none.
- **A tool that showed `minor`** shows none for an owner that states
  none, never 0.

**Deliberately not changed.**
- **The 1 KB SHOULD** and the constrained level's MUST to fit one
  fragment (§12) are as they were. No compact form is defined: that is
  #980's C5.
- **The build embeds no minor.** Generated code holds a bundle, so its
  owners state none.
- **`token`.** Its default is `true`, and the reference still writes it
  in every entry: 13 B an entry, which would not bring the node measured
  within 1 KB.
- **A requirement's `bindings`** stays required, so an unbound role
  still states `[]`.
- **No D code.** No check reads a descriptor's size, nor its `minor`.
- **The format tag** stays `zk2-descriptor/0.1`.
- **No section number** and no fingerprint moves.

**The figures.** `RULES.md` lists 277 rules, 274 in 0.106 (owner 88,
85 before): the MUST NOT on `minor` and the two SHOULDs of a descriptor
over 1 KB. The 1 KB SHOULD's entry shows the MAY that excepts it.

## 0.106 — 2026-11-08: editorial: a delete with no attachment on an events key, `state.md` §8's replay count, and §8.2's posture checked, no rule changed (#609, #980, #1106)

zk2py round 109 read 0.105 cold, beside `link.v2` 0.13 and 0.14. It
filed F-524 to F-528, none a blocker. This version answers the core's
three, F-526 to F-528. `link.v2` 0.16 answers F-524 and F-525
([`profiles/link/CHANGELOG.md`](profiles/link/CHANGELOG.md)), and
`observer.md` stays 0.33.

**Stated: §2.6, a delete with no attachment (F-527, an ambiguity).**
- **Before:** a sample that carries no event is `form` where "it carries
  none". A delete has zenoh's default `Encoding`, `zenoh/bytes`, and
  observer §7.3 tells an enveloped sample by its key and its `Encoding`.
  So a delete with no attachment read two ways. Its envelope held no
  byte, `short`. Or it carried none, `form`, as 0.105's entry said.
- **Now:** a delete carries its envelope in its attachment (§7.5). One
  with no attachment carries none, so it is `form`. An empty attachment
  is still one: the parse finds no byte at all, and refuses it `short`.
- **Why.** §7.5 puts a delete's envelope in its attachment, and gives no
  delete a payload. §4.2 already reads a state delete with no attachment
  as a sample with no envelope, one that broke S1. Observer §7.3 tells an
  envelope in a put's payload.
- **Appendix B** gains the fact this rests on: zenoh sends an attachment
  whenever one is given, an empty one too. So a receiver tells an empty
  attachment from none, as zk2py measured on zenoh-python.
- **The reference** counts so already. `inband::admit_event` parses a
  delete's attachment where it has one, and counts a delete with none
  `form`. Its unit test counts `form` for a delete with none and for one
  with a delete's envelope, and `trailing` for a byte after the seq.
  zk2py counts so too.

**Changed: `state.md` §8 Expected 5, the replay's count (F-528, minor).**
- **Before:** "The consumer counts each undecodable". Read per path, it
  asked the replay to count step 4's delete too. But the storage holds
  no value under the deleted key, so a GET returns nothing of it.
- **Now:** the subscription counts all three, `form`. The replay returns
  step 4's two puts alone, and counts each of the two so.
- **The reference** asserts so already: `s8_events_replay` counts the
  subscription's three and the replay's two. So does zk2py.

**Changed: §8.2, "A router on a constrained face" (F-526, minor).**
- **Before:** "Nothing checks this posture at this version." Since
  `link.v2` 0.13, its §2.19's `face_timestamping` checks it, and the
  reference's `zenctl check face` reports it.
- **Now:** `link.v2` §2.19 checks it, for a router whose face policy is
  `link.v2`'s. Nothing checks a router under a `link.v1` policy.

**Deliberately not changed.**
- **No rule.** §2.6's MUST NOT and §8.2's SHOULD are as they were. The
  count is stated with no keyword.
- **§7.5's parse.** It parses the bytes a sample carries. A delete with
  no attachment gives it none to parse, so it carries no envelope, and
  the parse refuses nothing.
- **Observer §7.3.** Its "envelope first" reads a put's payload, and a
  delete has none.
- **A state key's delete with no attachment** is still §4.2's sample
  with no envelope, one that broke S1, as the reference reads it. F-527
  notes that zk2py's state readers count one `short`, where §4.2 reads
  no refusal.
- **No scenario step.** `state.md` §8 step 4's delete keeps its
  attachment, a delete's envelope.
- **No section number** and no fingerprint moves.

**The figures.** `RULES.md` lists 274 rules, as 0.105 did (consumer 32).

## 0.105 — 2026-11-08: a delete on an events key, the count of a sample that carries no event, and 0.104's note on the reference (#609, #980)

zk2py round 108 read 0.104 cold, beside `link.v2` 0.12, observer 0.33
and `freshness.v2` 0.8. It filed F-519 to F-523, none a blocker. This
version answers the core's three, F-521 to F-523. `link.v2` 0.14
answers F-519 and F-520
([`profiles/link/CHANGELOG.md`](profiles/link/CHANGELOG.md)), and
`observer.md` stays 0.33.

**Changed: §2.6, a delete on an events key (F-522, a gap).**
- **Before:** a consumer MUST NOT deliver a put on an events key whose
  payload is no event. The rule named puts alone, and §7.5's parse
  refuses no delete there. So a consumer could deliver a delete, as an
  occurrence gone, or drop it uncounted.
- **Now:** the MUST NOT names a delete on an events key too, heard or
  replayed. The bullet is "A sample that carries no event".
  `[Sc: state.md §8]`
- **Why.** No owner deletes an occurrence. It writes each once, with a
  one-shot put, and an event key is never an owner's state (§4.4). So a
  delete there is no owner's word, and a consumer that delivered one
  would tell its application of an occurrence gone.
- **Where one comes from.** A broken writer, heard live, or a queryable
  that answers a replay's GET with a `reply_del`.
- **Its count** is a put's (below). A refused attachment is counted by
  its refusal, and one that reads as a delete, or none, as `form`.
- **The reference** delivers none, from the merge that brought this
  version. Before it, its subscription handed a delete to the callback,
  and `Consumer::replay` kept a `reply_del` as an unknown time. Now both
  count it undecodable, by its attachment's refusal where §7.5's parse
  refuses it and else `form`, and hand it to `Consumer::with_refused`'s
  callback, as they do a put that carries no event.

**Stated: §2.6, the count (F-521, an ambiguity).**
- **Before:** "It counts it undecodable, refused as `form`", while
  observer §7.3 names a refused envelope by its refusal. A JSON document
  under `zenoh/bytes` on an events key read both ways. Its `{`, `0x7b`,
  reads as form 3, which a put does not carry, so the parse refuses it
  `sample_kind`. And it carries no event.
- **Now:** where §7.5's parse refuses the sample's envelope, the count
  names that refusal, such as `short`, `sample_kind` or `key_stamp`. Any
  other is `form`: its envelope reads as another form, such as a
  mutation, a heartbeat or a delete, or it carries none.
- **Why.** The parse comes before any reading of the record (§7.5), and
  its refusal says the most. `form` says what is left: the bytes read,
  and they are no event.
- **The reference** counts so, from the merge that brought this
  version. Its subscription and `Consumer::replay` ask one helper,
  `inband::admit_event`: the parse's refusal first, then `form` for a
  sample that carries no event, and only then an event's record by its
  layout.
  - **Before it, it differed in three cases.** A heartbeat on an events
    key was counted `heartbeat`. On a packed event, a sample with no
    envelope was counted `tag`, and a mutation whose record the layout
    refuses by that refusal.
- **zk2py** counts so. It counts a delete `form` whatever its attachment
  holds, where the text names a refused attachment's refusal.

**Erratum: 0.104's note on the reference (F-523, minor).** 0.104's
entry said the reference delivers both of `state.md` §8 step 4's puts,
and that its evidence was written ahead of the reference.
- **The code half landed** in the merge that brought 0.104 (#1104). The
  subscription and `Consumer::replay` deliver neither
  (`inband::Undecodable::NoEvent`, token `form`), and `s8_events_replay`
  runs step 4. So §8's note held, and the entry's "today" did not.
- **Both lines are corrected** in 0.104's entry, which says that they
  were.

**The evidence.** `scenarios/state.md` §8's step 4 also deletes a third
key of the event, its attachment a delete (§7.5's form 1). Expected 5
says none of the three is delivered, live or replayed, each counted
`form`. Expected 2 counts the backend's 1,005 puts. The reference runs
the delete in `s8_events_replay`, and `inband.rs`'s unit tests count
each case above.

**Migration.** A consumer of this version drops a delete on an events
key, which one of 0.104 could deliver. No owner writes one, so only a
broken writer or a stray `reply_del` meets the change. A count that
named `form` for a refused envelope now names its refusal.

**Deliberately not changed.**
- **§7.5's parse.** A delete on an events key still reads as a delete,
  and a mutation as a mutation. As for a stray `reply_del`, `form` names
  the consumer's count, not a refusal of the parse.
- **No owner rule on a delete.** §2.6's one-shot put and §4.4's "never
  an owner's state" leave an owner no delete to write. The reference's
  event writer has none.
- **No scenario puts a refused envelope** on an events key. Its count is
  §7.5's refusal, which `envelope/carries.json` and `vectors.json` state.
- **Observer §7.3.** A tool still shows a delete on an events key as
  the delete it is: the rule binds a consumer.
- **No section number** and no fingerprint moves.

**The figures.** `RULES.md` lists 274 rules, as 0.104 did: the
consumer's MUST NOT is widened in place (consumer 32).

## 0.104 — 2026-11-08: a put that carries no event, a replay's two orders, and the storage manager's newest put (#609, #980)

zk2py round 107 read 0.101 to 0.103 cold, and filed F-512 to F-518. None
was a blocker. This version answers the core's five. `observer.md` moves
to text 0.33 for F-512 ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)),
and `freshness.v2` to 0.8 for F-515.

**Added: §2.6, "A put that carries no event" (F-514, a gap).**
- **The rule.** A consumer MUST NOT deliver a put on an events key whose
  payload is no event, such as a mutation or a payload with no envelope.
  That holds whether a subscription heard it or a replay returned it. It
  counts it undecodable, refused as `form`, as §4.2 counts a stray
  `reply_del`. `[Sc: state.md §8]`
- **Why.** §7.5's parse refuses no mutation on an events key. But a
  mutation carries no time, so the replay's filter could neither keep it
  nor drop it. 0.103 said nothing of one.
- **Where one comes from.** A storage can still answer one. An owner
  before 0.103 could put one, since nothing then required form 4, and so
  can a broken writer.
- **The subscription too.** zk2py's fix named the replay alone. A put the
  replay refuses would otherwise be delivered live, as an occurrence with
  no time.
- **The reference** delivers neither, from the merge that brought this
  version (#1104). Its subscription counts such a put undecodable, `form`,
  and `Consumer::replay` skips it. This bullet said it delivered both
  until 0.105's erratum (F-523).

**Changed: §2.6 and §7.5, the two orders (F-513, an ambiguity).**
- **Before:** "within one run the relayed occurrences order by their
  arrival at the owner, and across runs by their times". The replay's
  MUST orders by time first.
- **Now:** within one run, the seqs are the order the owner wrote the
  occurrences in, and their times are when they occurred. A replay
  delivers by time first. So a relayed occurrence dated before an
  earlier seq's comes first.
- **The seq** decides only within one run, between occurrences of one
  time and among those of none. The MUST is unchanged.
- **§7.5's "Its order"** says the same of form 4.
- **The reference** orders so already (`replay_order`), and so does
  zk2py.

**Changed: Appendix B and §2.6, the storage manager (F-517, minor).**
- **Before:** it held "the newest by its timestamp, and refuses no put
  on a key it holds". Read together, the two disagreed.
- **Now:** under `History::Latest`, the memory backend's, it keeps one
  sample per key, the newest by its Zenoh timestamp. It refuses no put
  for holding the key. A newer put replaces what it held, and an older
  one is skipped as outdated (`storages_mgt/service.rs`,
  `guard_cache_if_latest`).
- **§2.6's reused run** rests on the first half. The later occurrence's
  timestamp is the newer, so it replaces the earlier one.

**The evidence.**
- **`scenarios/state.md` §8.** Step 1 writes each occurrence with a time
  of its own, as a relayed one is, and the recent ones newest first. So
  the replay delivers them against their seqs (F-513).
  - **New step 4** puts a mutation and a JSON document with no envelope
    on the event's keys, while the consumer subscribes. Neither is
    delivered, by the subscription or by the replay (F-514).
  - **The reference runs it** in `s8_events_replay`. This line said it
    was written ahead of the reference until 0.105's erratum (F-523).
- **`envelope/carries.json`.** Read 36's note says that the parse reads a
  mutation on an events key, and that a consumer counts it undecodable.
  The description says no case states that count. No case moves.
- **`envelope/tags.json`** is observer 0.33's (F-512).

**Answered: zk2py round 107's F-513, F-514, F-516, F-517 and F-518.**
F-512 is observer 0.33's, and F-515 `freshness.v2` 0.8's.
- **F-513, F-514 and F-517:** above.
- **F-516, minor: `state.md` §8's `put_at`.** It is the reference's
  writer, which no text defines. Step 1 says what it does, citing §2.6's
  "An occurrence seen earlier", and names `put_at` in parentheses.
- **F-518, minor: `snapshot/README.md`'s head.** It called modem.v3 3.3
  the example's head. It now says the index is 11 in 3.3 and 3.4, since
  3.4 adds events alone. No case moves.

**Migration.** A consumer of this version drops a mutation on an events
key, which one of 0.103 delivered. An owner of 0.103 writes form 4. So
only an earlier writer, or a storage that holds what it wrote, meets the
change.

**Deliberately not changed.**
- **§7.5's parse.** A mutation on an events key still reads as one. As
  for a stray `reply_del`, `form` names the consumer's count, not a
  refusal of the parse.
- **Observer §7.3.** A tool reads a mutation on an events key as the
  envelope it is, and shows its record.
- **No section number** and no fingerprint moves.

**The figures.** `RULES.md` lists 274 rules, one more than 0.103's 273:
the consumer's MUST NOT (consumer 32).

## 0.103 — 2026-11-08: an event keyed by its run and seq, and the ULID refused (#980 C2c, C2d)

Epic #975, zk2c, makes the wire bandwidth-first. 0.101 defined the
occurrence chunk and form 4, the event, and adopted neither. This
version is #980's C2c, the flip, and C2d: an owner keys each occurrence
by its run and seq and writes form 4, a consumer's replay reads form 4's
time, and a key that ends in a ULID is no zk2 key.

**Changed: §2.6, the owner.** "One key per occurrence" is a rule. An
owner MUST publish each occurrence once, with a one-shot put, on
`…/events/<template>/<occurrence>`, its last chunk the occurrence chunk
of the run and the seq the occurrence took, and its payload MUST be an
event, with the occurrence's time.
- **An occurrence seen earlier**, relayed, carries the time it occurred,
  and its key takes the owner's next seq: within one run the relayed
  occurrences order by their arrival, and across runs by their times.
- **The time** is unknown while §4.3's clock guard holds, as a
  heartbeat's is, and where the owner does not trust its clock.
- **A reused run** mints the same keys, and a union storage keeps the
  later occurrence under the earlier one's key. §2.6 says so, and points
  at §4.3's rules: a run is never reused, and a 16-bit run's record is
  durable before the first sample of each run it issues. Appendix B
  gains the fact it rests on: the storage manager refuses no put on a
  key it holds.

**Changed: §2.6, the consumer.** "Replay" has two rules.
- **The filter.** A consumer MUST keep a replayed occurrence whose time
  is within the retention, drop one beyond it, and MUST NOT judge an
  unknown time either way.
- **The order.** A consumer MUST deliver a replay by the occurrences'
  times, then by seq within one run. The unknown times come after every
  known one, by seq within one run. Between two runs at one time, and
  among the unknown times of two runs, the order is unspecified.

**Changed: §1.2, the ULID refused (C2d).** An events key's last chunk is
an occurrence chunk. A key whose last chunk is a ULID's 26 characters is
no zk2 key: it carries no envelope, and no reader resolves it. The ULID
chunk's definition is gone, and the occurrence chunk spells its alphabet
itself. §2.7's member, the `key_stamp` refusal (§7.5) and Appendix E's
`keys.json` (no `null` occurrence) say the same.

**Decided here, where #980's C2 memo left a default.**
- **An unknown time's place in the order**: after the known times, by
  seq within one run, so a run's own order holds for occurrences that
  have no time to order by.
- **Two runs at one time, and two runs' unknown times**: unspecified,
  where the memo left their arrival. Nothing orders two runs (§4.3), and
  the order the runs were first heard in follows the replies' arrival,
  so two replays of one storage could disagree. The reference breaks the
  tie by the run's value, a 16-bit run before a 32-bit one, and an
  occurrence with no stamp after every run.
- **No repair of a reused run.** zenoh 1.10.1's storage manager refuses no
  put on a key it holds (Appendix B), so no mechanism here can keep the
  earlier occurrence. §4.3's durability rule is the defence.

**Migration: a mixed fleet.** A reader before 0.101 (the reference before
#980's C2b) drops every occurrence an owner of this version writes: its
grammar admits only a ULID's key, and its envelope reads form 4 as
reserved, refused as `form`. A deployment upgrades its readers, tools
and consumers alike, before its owners. A reader of 0.101 reads both.

**Deliberately not changed.**
- **§4.3.** Events already take the owner-wide state and event seq
  (0.73), and the run file's rules already make the chunk unique.
- **A store's `_time` bound.** The storage still admits by its own time,
  and the consumer's filter reads form 4's.
- **The evidence.** `keys.json`'s three ULID cases are refusals, 50 cases
  in all. `envelope/carries.json` moves its event keys to an occurrence
  chunk, gains a ULID key that carries no envelope (26 cases), reads an
  event's bytes on a ULID key as plain, and gains a `key_stamp` read, a
  32-bit run's CH on an 8-character chunk (37 reads). `vectors.json` keeps its
  `key_stamp` cases on a ULID key: its parse reads the last chunk and no
  grammar. `tags.json` and `scope/faces.json` name the occurrence chunk.
  `scenarios/state.md` §8 is rewritten: 1,000 occurrences, half dated
  beyond the retention, a memory backend that ignores `_time`, an unknown
  time and a run change.

## 0.102 — 2026-11-08: a stray `reply_del`, and the owner's revision by its run (#977, #609)

zk2py round 105 read 0.100 cold, and #977's E4 (#1089) found two gaps in
it. This version answers both. `observer.md` moves to text 0.31 for
round 106 ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)), and three
profiles follow: `alarms.v1` 0.14, `health.v1` 0.10 and `link.v2` 0.11.

**Added: §4.2, "A stray `reply_del`" (E4's first gap).** A stray
`reply_del` is one on a member of a collection that its owner answers by
snapshot. No owner sends one: it deletes such a member with a tombstone.
- **A consumer or a tool MUST NOT merge one as a deletion.** It counts it
  undecodable, refused as `form`. `[Sc: state.md §15]`
- **An archive** aligning from the owner drops no key for one. A peer
  archive answers per key, so its `reply_del` still counts.
- **The merge's bullet** "A `reply_del` is a deletion" says that a stray
  one is not.
- **Why.** 0.100 said nothing of one. A storage that answers an owner's
  keys (S4), or an owner of an earlier core, can send it. Merged, it would
  delete a member the owner still holds.
- **The reference** reads so since E4. `Consumer::get_answer` counts it
  undecodable, `form`, the archive skips it, and the fleet's readers show
  it undecodable. `form` is the reference's token for it.

**Changed: §4.2, "The owner's revision maps the index" (F-507, and E4's
second gap).**
- **Which descriptor (F-507).** The owner's descriptor is that of the
  instance whose `run` is the snapshot's run. Two instances can run two
  revisions (R4), each answering under its own run. Where the owner's
  descriptors reach the reader and none states the run, no omission rule
  applies over that snapshot. That is what zk2py's `ByDescriptor` and the
  fleet's seed (E4) do.
- **It says which resources are per key (E4's second gap).** Whether a
  member's resource is per key is read from the owner's revision, for the
  run of the sample's stamp, never from a revision the reader holds alone.
  An owner on an earlier revision can answer per key a member that a later
  one answers by snapshot. `health.v1` 1.0's status is one: it is a
  `freshness.v1` state. `[Sc: state.md §15]`
- **No keyword of its own.** It says which `reply_del` the merge's MUST
  and the stray's MUST NOT reach.
- **Without the owner's revision**, a reader cannot tell a stray
  `reply_del`, and merges it as a deletion, as the fleet's seed does.
  Where no descriptor reaches the reader, the owner's revision is the
  deployment's word, as for the index: the one revision the catalog
  lists.

**Changed: §4.3, "Minting" (F-506).** An owner mints a last confirmation
at each put of a member with a horizon, and at each heartbeat that vouches
for it. "A delete among them" came from 0.89, when a `reply_del` carried
that time. Since 0.100 a deleted member is a tombstone, which has no
confirmation, so a delete's time is carried by nothing.

**The evidence.**
- **`scenarios/state.md` §15, new.** Step 1 is a stray `reply_del`
  beside a complete snapshot, which the reference runs as
  `a_reply_del_on_a_collections_member_is_undecodable`. Step 2 is an
  owner on a revision whose `status` is per key, read by a reader that
  holds a later revision too. It is written ahead of the reference.
- **No fixture case.** `seed/snapshot.json` gives a reader's collections
  and not which of them are per key, so it cannot state a stray
  `reply_del`. Its case 43 merges a per-key resource's.
- **Appendix C** and `scenarios/README.md` name §15.

**Answered: zk2py rounds 105 and 106's F-504, F-506, F-507 and F-508**
here. None was a blocker.
- **F-504, minor: `state.md` §14's page size.** Its pages hold at most
  975 bytes under a 16-bit run, and 977 under a 32-bit run.
- **F-506 and F-507:** above.
- **F-508, minor: `seed/snapshot.json`'s description.** A member matches
  its template with each parameter one chunk, and a rest parameter one or
  more (§2.2). No case has a rest template, so no case moves.
- **F-503**, a GET's alarm attributed by its run, is `alarms.v1` 0.14's
  and `health.v1` 0.10's. **F-505**, `link.v2`'s `plan.json` cases 14 to
  18 on zenoh-modem's catalog `0ff6bf6d`, is `link.v2` 0.11's. **F-509 to
  F-511** are observer 0.31's.

**Deliberately not changed.**
- **§4.4.** Its "positive evidence" names a source's `reply_del`, and a
  stray one is no owner's answer (§4.2).
- **§7.5's parse** and its refusals. `form` names a stray `reply_del`'s
  refusal as a reader counts it, not a refusal of the parse: the
  attachment parses.
- **S2 and S3.** An owner sends a `reply_del` only for a per-key
  resource's member, as 0.100 said.
- **No section number** and no fingerprint moves.

**The figures.** `RULES.md` lists 268 rules, one more than
0.101's 267: the stray `reply_del`'s MUST NOT, a consumer's and a tool's
(consumer 28, observer 83).

## 0.101 — 2026-11-07: an event's key from its run and seq, defined (#980 C2a)

Epic #975, zk2c, makes the wire bandwidth-first. An occurrence's key ends
in a 26-character ULID, 48 bits of milliseconds and 80 random ones. This
version is #980's C2a: it defines a shorter last chunk and the event's
form, and adopts neither. An owner still writes the ULID, and C2c will
adopt both.

**Added: §1.2, the occurrence chunk.** A run and a seq, the run's bits
then the seq's 24, in Crockford's base32 in lowercase, the ULID's
alphabet, most significant first and zero-filled.
- **8 characters** for a 16-bit run, 40 bits, and **12** for a 32-bit
  run, 56 bits, whose first character is `0` or `1`.
- **The decode is exact**, and reads no contract. The fixed width makes
  the chunk's byte order its seq's within one run.
- **An events key's last chunk** is an occurrence chunk or a ULID chunk.
  This version admits both. A later version will refuse the ULID.

**Added: §7.5, form 4, the event.** `CH · t32 · ms16 · record`, a put's
payload on an `events` key whose last chunk is an occurrence chunk.
- **Its stamp is its key's**, so it carries the occurrence's time in the
  run's and the seq's place: 7 bytes over the record, where a mutation
  takes 6 or 8. CH's width bit is the chunk's.
- **Its time** is a snapshot's `t32 · ms16`, from the deployment epoch,
  all ones in t32 for an unknown clock.
- **The forms table** defines all eight: no form is reserved now. The
  `form` refusal stays in the list for a later version's reserved form,
  and a reader's own conventions keep its token.
- **The parse** gains two refusals:
  - `key_stamp`: an event whose key's last chunk is not an occurrence
    chunk of CH's width, after `request_run` and before `short`;
  - `time`: an event whose time is unused, after the delete's
    `trailing`.

  An event on a key whose kind token is not `events` is `key_kind`, as a
  frame and a snapshot are. A put carries an event, so form 4 on a
  delete's attachment, a query, a reply or a `reply_err` is
  `sample_kind`, where it was `form`.

**Changed: §2.6.** The key is `…/events/<template>/<occurrence>`, its
last chunk a ULID or an occurrence chunk, and a reader strips either.
"Replay" says what an occurrence's time is, its event's or its ULID's,
that an unknown time is never judged within the retention or beyond it,
and that a replay orders by time, then by seq within one run. None of it
is a rule yet. §2.7's member and §8.5's template selector strip the last
chunk, whichever it is.

**Changed: Appendix E.** An events key's parse in `keys.json` adds
`occurrence`, its last chunk's stamp, or `null` for a ULID.

**Decided here, where #980's C2 memo left a default.**
- **The stamp in the key alone**, form 4 carrying the time. A store that
  drops keys would need the stamp in the payload too. None does: a union
  storage, `.zrec` and an archive keep the key.
- **`t32 · ms16`**, where the report had t32 alone: two occurrences in one
  second under two runs would otherwise tie.
- **Crockford base32** at 8 or 12 characters, where hex takes 10 or 14.
- **Both chunks read** until C2c, and the ULID refused at C2d.
- **`key_kind`, not `sample_kind`, for form 4 on a key that is not
  `events`.** The memo, read against core 0.75, named `sample_kind`. Core
  0.83 gave a frame on the wrong key `key_kind` since, and 0.97 a
  snapshot, so an event follows them.

**Deliberately not changed.**
- **No owner rule.** §2.6 still says an owner keys an occurrence with a
  ULID, and nothing requires form 4. C2c adds the owner's MUST and
  rewrites `state.md` §8.
- **§4.3's seq.** Events already take the owner-wide state and event seq
  (0.73), which is what makes the chunk unique per occurrence.
- **The evidence.** `keys.json` gains 11 cases: 8 and 12 characters,
  the greatest of each, a templated event's, and the refusals of a 12
  starting `2`, an uppercase chunk, an `i`, 9 characters and 7. Its ULID
  cases stand, each with `occurrence` `null`. `envelope/vectors.json`
  gains 15 cases, the 14 on a put carrying their key, and `carries.json`
  10: `event` read, and `key_kind` and `key_stamp` refused. The cases
  that read form 4 as `form` now read it as `short`, `time` or
  `sample_kind`.

## 0.100 — 2026-11-07: state GETs answered by snapshot (#977)

Epic #975, zk2c, makes the wire bandwidth-first. 0.97 defined form 7,
the snapshot, and no rule adopted it. This version, 0.100 after 0.99's
bare wire removed (#985's C4d), is #977's E3, the flip: an owner answers
a state GET with one snapshot per collection, in pages, where it
answered a reply per key. Every reply carries its key
as text through each router, and its replier's id, about 120 bytes over
each member's value. A reader now gets those bytes once per page.

**Changed: S2, which key answers what.** "Answering a state GET", new
under §4.2's table, says it.
- **A collection** is one state or `@state` resource of an interface,
  with its members. Its **snapshot key** is its key up to the template's
  first parameter.
- **A collection read**, a selector that includes the snapshot key
  followed by `/**`, MUST draw the collection's snapshot on that key.
- **A member read** MUST draw a snapshot of each member it reaches, on
  the member's own key. A concrete key with no member MUST draw a
  snapshot of no entry there.
- **The per-key resources** keep S2's reply per key, its bytes and its
  Zenoh timestamp: the states §4.3's table lists, and an archive's
  records. S2's two stamp rules now bind those replies alone.
- **asof** MUST be a seq at or below which the owner has recorded every
  state mutation it minted.
- **A live entry with a horizon** MUST carry its confirmation: 1 while
  the owner vouches for the member, else 2 with its last confirmation.
- **Pages** MUST be cut by §7.5's paging rule, under the page size,
  1,024 bytes unless the deployment sets another.

**Changed: S3.** A delete within the window is a tombstone in a
snapshot, or a per-key `reply_del`. The deployment's raised window binds
only what a tombstone alone proves: a per-key resource, a collection with
no snapshot key, and a collection aligned from a peer archive.
`link.v2` §2.11 floors those behind a face.

**Changed: S4.** A state GET's consolidation is `None`, where it was
`Latest`, and the consumer merges its replies per key. "Why `None`"
says why: `Latest` keeps one page of a snapshot, and holds every reply
until the final.

**Added: §4.2's seed over snapshots.**
- **Entries** merge as replies, each as its page arrives.
- **The omission rule.** A late joiner MUST apply it to a complete
  snapshot: a member the snapshot does not list has no value. Its guard
  keeps a value newer than the snapshot: under its run above asof, or
  under another run heard after the GET was asked.
- **An incomplete snapshot** drops nothing, and a late joiner SHOULD read
  the collection again.
- **A snapshot heard on a subscription** MUST NOT be merged.
- **What a profile reads** as a reply or a `reply_del` is a live entry
  or a tombstone.

**Changed elsewhere.**
- **§4.3.** The table's `freshness.v2` row goes: its time rides in band.
  "Minting" mints a snapshot's time and each last confirmation as it did
  the reply's stamp. The residual risks "Inside a seed" and "Where two
  instances answer" are rewritten for `None`.
- **§4.4.** Alignment reads by snapshot, a collection read or a member
  read of each key recorded. An absence from the owner's complete
  snapshot is positive evidence. A snapshot's entry is
  kept as the put it stands for.
- **§4.1 and Appendix B.** `None` delivers each reply as it arrives, and
  `Auto` on a concrete key is `Latest`. A reply's key must intersect the
  query's.
- **§7.5.** The page size's default, a snapshot's pages complete on one
  key, and a reader drops a snapshot heard live.
- **§8.5.** A state GET across a face, and its pages' cost.
- **§11.1.** Consume's GET covers a collection's snapshot key with
  `/**`. A per-template grant refuses the snapshot by its own key.
- **§12.** A constrained reader's fragment bounds the page size.

**Decided here, where the memo left it open or said otherwise.**
- **`freshness.v1`'s states stay per key.** The memo answered them with
  confirmation 2. Their row reads a reply's Zenoh time, which is the
  memo's own test for a per-key resource. So `freshness.v1` is unchanged.
- **An archive's records stay per key,** with their attachment, as the
  memo's §1.2 said. Its `@state/{origin...}` has no snapshot key anyway.
- **A concrete member read with no member** draws a snapshot of no
  entry. The memo had it draw nothing. Without it, a consumer bound to
  one member could never see a delete beyond the window.
- **The omission rule reaches the snapshot's key and under it.** So a
  member's own snapshot speaks for that member alone.
- **"Heard after the GET"** counts a mutation heard again. Two
  instances' snapshots then seed alike in either order.
- **S3 still binds a collection aligned from a peer archive.** A peer
  answers per key, so its absence proves nothing. The memo relaxed S3 to
  the per-key resources.
- **No warning lint** for a template whose first chunk is a parameter.
  No contract has one, and its members are answered one by one.
- **The confirmation's evidence** is `freshness.v2`'s scenario §3, which
  reads both codes.

**Answered: zk2py round 103's F-495 to F-497.** Round 103 read 0.97's
form 7 cold. Its three findings are a gap and two minor errors, none a
blocker.
- **F-497, a gap: the revision that maps a snapshot's index.** A
  snapshot names no revision, and its tag is its collection's type's. A
  minor revision that adds a resource sorting before a collection moves
  its index. `modem.v3` 3.3's seven `packed/` states make
  `sdu/endpoint/{endpoint}` 11, where 3.0 to 3.2 make it 4.
  - **§4.2, new.** A late joiner MUST map the index with the revision the
    owner's descriptor names (§3.3), never with another it holds. That is
    the fingerprint §7.6's reader already takes from the descriptor.
  - **Where no descriptor reaches the reader**, across a constrained
    face, the revision is the deployment's word, as the catalog the owner
    writes under is (§8.6, R7).
  - **An index that names no collection of the reply's key** draws no
    omission rule, and the entries still merge. §7.5's index points to
    §4.2, and observer §4.1's "Without the contract" names the revision.
  - **Not the finding's other fix,** the reply's key overriding the
    index. Two collections on one snapshot key, `a` and `a/{x}`, are
    told apart by the index alone.
  - **The memo** names no revision. This follows the descriptor, which a
    reader already reads the owner's other answers by.
- **F-495, minor: the fixtures' endpoints.** `snapshot/README.md` and
  two of `bodies.json`'s notes said the endpoints are collection 4 of
  `modem.v3`'s state. They are 4 in 3.0 to 3.2, and 11 in 3.3, the
  example's head. The notes say so, and the bytes keep 4: the index is
  the fixture's own.
- **F-496, minor: Appendix E's `snapshot/` row** names the paging cases'
  refusal, as the fixtures' README does.

**Answered: zk2py round 104's F-498 and F-502.** Round 104 read core 0.99
(#985's C4d) cold. Two of its five findings name the core, neither a
blocker.
- **F-498, a gap: a fixture with no rule.** E2 (#1078, c6f64924)
  cherry-picked `seed/snapshot.json` onto `main` ahead of its rule, at
  core 0.99. It had 42 cases, and no entry or row of Appendix E named it.
  §4.2 here states what it pins:
  - the snapshot key;
  - a page's entries, merged as the page arrives;
  - when a snapshot is complete (§7.5);
  - the omission rule, its two guards and "heard after the GET";
  - a snapshot heard on a subscription;
  - a reader without the contract.

  Appendix C and Appendix E name the file. E2's 42 cases stand
  unchanged, and F-497's three make 45.
- **F-502, minor: §5.1's order of refusals.** "The request" names three
  refusals since 0.99: a query under another `Encoding`, a request the
  parse refuses, and one whose record does not decode. "The order of
  refusals" placed only the last, after the three refusals of the key.
  It now places all three there. That is where the reference refuses
  them: `zenkey`'s operation server reads the request after the key's
  refusals. So a wildcard call under `application/json` to an operation
  that forbids fan-out is `fanout_forbidden`. Round 104 saw both owners
  answer so. No rule changed, and no fixture. `scenarios/operations.md`
  §9 adds the step, step 9, which the text cites, and `zenkey`'s
  `operations.rs` runs it, with an unexposed operation called under
  `application/json` answered `unavailable`.

**The evidence.**
- **`seed/snapshot.json`:** 45 cases, E2's 42 and F-497's three. A
  reader's collections and what it holds, then the GET's pages, per-key
  replies and live samples, give what it holds and each snapshot's
  completeness and omissions.
  Written by an independent reading of the text, and checked by a second
  that parses each page's bytes itself. They agree on 70,000 random cases
  too. Checked, never blessed.
- **`scenarios/state.md`:** §1, §2, §3, §5, §6, §7's step 5 and §10
  rewritten for snapshots, and §14 new: pages, a member read, a page
  lost, `Latest`'s control, a delete beyond the window, an empty
  collection and two instances. `scenarios/constrained.md` §5 adds a
  page within a fragment, and `presence.md`'s GET is `None`.
- **F-497's cases** in `seed/snapshot.json` hold `modem.v3` 3.2's and
  3.3's collections, as `examples/zk2/.history` gives them, and the
  revision the owner's descriptor names. By 3.3 a page's index 11 is the
  endpoints', and by 3.2 its index 4. A 4 under 3.3 is
  `packed/identity`, of another snapshot key, and drops nothing.

**Deliberately not changed.**
- **§7.5's form and its parse,** 0.97's. No fixture's bytes in
  `snapshot/` or `envelope/` move, and only F-495's two notes do.
- **The merge's order,** S7 and §4.3's consumer rule.
- **Retrieval (§8.4) and calls (§5),** already `None`.
- **Profiles that read replies.** `desired.v1`, `alarms.v1`,
  `health.v1`, `config.v1` and `config.v2` read an entry as a reply,
  through "What a profile reads". `redundancy.v1` §2.10's "A seed" still
  says `Latest` keeps one reply per key: under `None` both arrive, and
  the consumer keeps the incumbent's. Its text, its scenario §9,
  `telemetry.v1`'s scenario §9 and `alarms.v1`'s scenario §3 are left for
  their profiles.
- **No section number** and no fingerprint moves.

**The figures.** `RULES.md` lists 262 rules, 13 more than 0.99's. S2's rules
become three, one fewer. §4.2 adds seven owner rules, and S4 and the
seed five for a late joiner, F-497's among them. Observer §4.1 adds one
for a tool, and §12 one.

## 0.99 — 2026-11-07: the bare wire removed (#980, #985)

0.94, #985's C4c, moved every call onto §7.5's forms and kept a MAY. A
reader could read a call whose `Encoding` is not `zenoh/bytes` as the
bare wire: 0.92's call with no form, its error in an envelope of JSON,
CBOR or protobuf. This version is C4d, which removes it, so a call is
read in the forms alone. `observer.md` moves to text 0.27 beside it
([`observer-CHANGELOG.md`](observer-CHANGELOG.md)). Four profiles follow,
none changing a rule: `telemetry.v1` 0.9, `config.v1` 0.12, `config.v2`
0.3 and `redundancy.v1` 0.10.

**Removed: §5.1's MAY, "The bare wire."** An implementation may no
longer read a call's sample under another `Encoding` as the bare wire.
The paragraph that said what an earlier version sent goes with it, and
so does "None writes the bare wire".

**Changed: §5.1, "Reading a value."** A reply under another `Encoding`
is no value form, so it is malformed, and an answer all the same. It
said "unless the caller reads the bare wire". "Only the `Encoding` tells
them apart" stays: a record sent with no form can parse as one, as
`vectors.json`'s JSON array of 8 bytes does.

**Stated: §5.1, "The request," a query under another `Encoding`.** An
owner reads a query under `zenoh/bytes` by §7.5's parse. Under another
`Encoding` a query carries no request form, and is refused
`invalid_request`, as a request the parse refuses is.
- **Why it needs saying.** The MAY let an owner read such a query as a
  bare request. Nothing said what an owner that did not would do, and a
  form's bytes under another `Encoding` parse.
- **No keyword.** "Are refused with `invalid_request`" states it, as it
  states the refusal of a request the parse refuses.

**Removed: §5.2, "The envelope, on the bare wire," and "Decoding".**
- **The envelope:** its kind by the operation's types, its three
  `Encoding`s (`application/json`, `application/cbor`, and
  `application/protobuf` with the suffix `zk2.core.v1.Error`), its
  fields, how one is read, and the pointer to its two definitions.
- **Removed, a MUST: "Decoding".** A reader of the bare wire refused an
  envelope's encoding, its bytes, its code, its cause and its detail
  (`encoding`, `decode`, `code`, `cause`, `detail`). Its decoding edges
  for JSON, CBOR and protobuf go with it.
- **Removed: "Reading an error"'s bare-wire bullet.** It read a
  `reply_err` under one of the three as that envelope, and one its
  decoding refused as the transport's (0.95's F-473).
- **What a reader does with one now.** A `reply_err` under one of the
  three is under another `Encoding`, so "Reading an error"'s second MUST
  reads it as the transport's. That is silence, after which a caller may
  retry an idempotent call. An older owner's `busy` reads so.

**Kept as history: `core/error.proto` and `core/error.schema.json`,** as
the memo's C4d row says. No rule reads them. Their header comments and
`spec/README.md`'s row say so.

**Changed: Appendix C and E.** `errors/` holds `forms.json` alone, its
tokens §7.5's and `encoding`. The `scenarios/operations.md` row names
§9's envelope read as the transport's and its request under another
`Encoding`.

**Decided here, where the memo left it open.**
- **The owner's half.** The memo's C4d removes "the legacy envelope's
  read path" and names no owner's rule. A query under another
  `Encoding` is refused `invalid_request`, never read by its bytes alone.
  Reading it by its bytes would run a form sent under another
  `Encoding`, which "Reading a value" refuses on the caller's side.
- **`errors/cases.json` goes.** It pinned the decoding this version
  removes. Keeping it would keep a decoder that no rule asks for.
- **No history in §5.** The text no longer says what an earlier version
  sent. This entry and 0.94's do. The rules already say what a reader
  does with an older owner's error.

**Why now.** 0.94 kept the MAY so that a reader in a fleet being moved
would not read an older owner's `busy` as the transport's. The
reference's owners and callers have written the forms since 0.94, and
C4d's code half removes its read path. A deployment that still runs an
owner from before 0.94 sees that owner's refusals as silence.

**The evidence.**
- **`scenarios/operations.md` §9.** Step 7 answers `set` and `ping`
  with the JSON envelope under `application/json`. Both are the
  transport's: `set` is called once and `ping` twice, and neither is
  shown as `busy`. Step 8, new, sends a request form's bytes under
  `application/json`: `invalid_request`, and no handler runs.
- **`errors/forms.json`:** its description and three notes. Its reads
  already expected `encoding` under the envelope's three `Encoding`s, so
  no case changes.
- **`envelope/vectors.json`:** three notes call the envelope an earlier
  core's. The parse reads bytes, so no case changes.
- **`envelope/calls.json`** holds no bare-wire case, and is unchanged.
- **`errors/cases.json`** is removed.
- **Checked** by an independent reading of the text, in Python with the
  standard library: every read of `forms.json`, the three envelopes of
  `vectors.json` and step 8's bytes read as stated.

**Deliberately not changed.**
- **§7.5:** the forms, their parse and their refusals.
- **§5.2's error form,** its codes, and "Transport errors". "A malformed
  error is the transport's too" holds of every `reply_err`, as 0.95 said
  it would.
- **O1 to O7,** and §7.2's predefined-`Encoding` MUST, which excepts a
  form's sample.
- **`envelope/carries.json`,** whose `application/json` cases are a
  state's samples, not a call's.
- **No section number moves.**

**The index.** [`RULES.md`](RULES.md) lists 249 rules, 1 fewer: §5.2's
"Decoding" MUST, under the caller and the observer. "Reading an
error"'s second MUST loses its *Except:*. `scripts/gen-rules-index.py`
drops their two entries, in `ANTECEDENTS` and `EXCEPTED_BY`. The caller
class counts 17 and the observer 72. The glossary's "Error" and "Forms
of a call" lose the bare wire.

**The version.** 0.99 follows 0.98. A 1.0 of the core is the
maintainer's to name, never a renumber. `scripts/check-spec-status.sh`
now reads a core version of any major, compared part by part.

## 0.98 — 2026-11-07: the rule index reads a subject's own role (#609)

zk2py's round 102 read core 0.96 and observer 0.26 cold. Its F-492 is the
index's. No text changed, and no rule did. `observer.md` stays text 0.26.

**F-492: the index's, no text changed.** Two rules name the owner only in
a qualifier of their subject. Core §8.4's SHOULD binds "A deployment with
such an owner". Observer §3.11's MUST NOT binds "A tool that knows an
owner is on a first hop". `scripts/gen-rules-index.py` read every role
word of a subject, so `RULES.md` listed both under the owner too. It now
reads the role a subject opens with, and each role joined to it, as in "A
caller or a tool". The owner class counts 76 where it counted 78. The
deployment's rule stays under the deployment, the tool's under the
observer, and the index still lists 250 rules. Its self-test holds both
cases.

## 0.97 — 2026-11-02: a collection's snapshot defined (#977)

Epic #975, zk2c, makes the wire bandwidth-first. An owner answers a state
GET with a reply per key, and zenoh 1.10.1 rewrites each reply's key to
its full text at every router. With the responder's id, that is about
120 bytes over each member's value. #977's design memo answers a whole
collection in one reply instead, in five chunks. This version is E1. §7.5
defines form 7, the snapshot, which 0.72 reserved. No rule adopts it yet:
E2 reads it beside today's replies, and E3 moves owners and readers onto
it.

**Added: §7.5, the snapshot.**
- **The layout.** A page is a GET reply's payload, `CH · run · asof ·
  body`. CH's tag is the collection's type's, as a mutation's is.
- **The body** is the time the owner built the snapshot, the page, the
  collection's index, then the live entries and the tombstones, each
  list counted.
- **The page** is one integer, the page's index × 2, plus 1 when a later
  page follows.
- **An entry** is its id below the reply's key, a flags byte, its own run
  where it is not the header's, and its seq. A live entry adds its
  confirmation's time where it has one, then its record's length and
  bytes.
- **The flags** hold the run bit, the confirmation in 2 bits and the run's
  width. The confirmation is 0 for no horizon, 1 for vouched for at the
  snapshot's time, and 2 for its own time, `conf`.
- **A time** is 32 bits of seconds from the deployment epoch, then 16 of
  milliseconds. All ones then 0 is the unknown time.
- **An integer** is LEB128, at most 5 bytes and 2^32 − 1, in its shortest
  form.
- **asof** is a seq of the snapshot's run. The snapshot reflects every
  state mutation of that run at or below it.
- **Reading** refuses, reading the fields in order: `short`, `leb128`,
  `time`, `id`, `order`, `flags`, `run` and `trailing`. A writer writes no
  page the reading refuses, and every page accepted writes back.
- **Pages.** The entries, live and tombstones together in the byte order
  of their ids, fill page 0, then page 1. A page takes the next entry
  while its bytes stay within the owner's page size, and always takes its
  first. An implementation that pages MUST page so. A snapshot is
  complete when a reader holds every index up to a page whose more bit is
  0.
- **Sizes.** A page with no entry is 16 bytes. A live entry is 6 bytes
  over its id and record, and a tombstone 5 over its id.

**Changed: §7.5's parse.** Form 7 is no longer reserved, so `form` is
form 4 alone.
- **A put carries a snapshot** too: a GET's reply that carries one is a
  put to the parser.
- **`key_kind`** refuses a snapshot on a key whose kind token is neither
  `state` nor `@state`, as it refuses a frame off a `stream` key.
- **Elsewhere,** a snapshot is now `sample_kind`, where it was `form`: on
  a delete's attachment, a query, a call's reply and a `reply_err`.
- **The body is taken unread,** as a heartbeat's is. Its own reading
  follows.

**Changed: §12.** Reading or writing a snapshot's page, and cutting a
snapshot into pages, join the static acts.

**Decided here, where the memo left it open or said otherwise.**
- **The sample.** The memo had a reply carry a snapshot, and refuse a
  mutation. But 0.92 made a GET's reply that represents a put a put to
  the parser. One GET's replies hold both forms: S2's per-key replies stay
  for three resources, and a selector can span both. So a put carries a
  snapshot, and its key's kind token checks it.
- **The page** is an integer, not the memo's more bit and 7-bit index. A
  state collection of 100,000 members, as `zs.catalog.v1` declares, needs
  far more than 128 pages of 1 KB. The integer stays one byte to page 63.
- **Integers in their shortest form,** at most 5 bytes, so that every
  page writes back to its bytes (`leb128`, new).
- **An id** is empty or plain chunks joined by `/`, since a reader forms a
  key from it (`id`, new).
- **Order.** Each list rises by its ids' bytes, and no id is both live and
  a tombstone (`order`, new). The paging rule takes both lists together.
- **An entry's own run** that is the header's is refused (`run`, new), so
  each run has one spelling.
- **The unknown time** is t32 all ones with ms16 0. Every other ms16 with
  it is unused, as is any ms16 above 999.
- **The refusals' order** is the fields' reading order. The memo listed
  every `short` first, which a reader cannot know before it reads the
  flags.
- **The paging rule** is greedy. A page larger than the page size holds a
  single entry, or none. A snapshot with no entry is one page.
- **The collection's index** counts every state resource of the reply
  key's kind token, with a horizon or without. A heartbeat's collections
  are only those with one.

**The evidence.**
- **`envelope/vectors.json`:** 22 headers and 159 cases, 12 of them new.
  Seven change their token: three snapshots on a put parse or are
  `short`, and four elsewhere are `sample_kind`.
- **`envelope/carries.json`:** 28 reads, 12 new. A reserved form on a
  state key is now form 4's.
- **`snapshot/bodies.json`,** new: 39 writes, 12 of them refused, 109
  reads, 79 refused, and 13 snapshots paged, 2 refused.
- **Written by an independent reading** of the text, in Python with the
  standard library, and checked by a second that pages by arithmetic.
  They agree on 64,000 random pages and snapshots too. Checked, never
  blessed.

**Deliberately not changed.**
- **No rule adopts the snapshot.** S2 to S4 stand: an owner answers a GET
  per key, and a reader reads with `Latest`.
- **E3's rules wait for E3:** which key answers what, consolidation
  `None`, the omission rule, asof's and a confirmation's owner rules, and
  archives.
- **§4.3's table,** `freshness.v2` and `link.v1` §2.11 are unchanged.
- **`observer.md`** is unchanged: how a tool shows a snapshot is E2's.
- **No section number** and no fingerprint moves.

**The figures.** `RULES.md` lists 250 rules, 4 more: §7.5's reading of a
page, its writing, its write-back and the paging rule. The glossary gains
"Snapshot".

## 0.96 — 2026-11-02: an owner on a first hop holds its instance token alone (#982 H1)

A session that is its router's client sends each token and queryable it
declares to the router unasked. It sends them all again at each
transport it opens. A router's access control reads them on ingress,
once they have crossed. So `link.v1`'s `zk` deny hides a first-hop
owner's presence, and spares its air none of it. The design memo on
#982 counts W2's five-interface device: 1,174 B of presence in 6 SDUs per
reconnect, against 94 B in 1 once it holds its instance token alone. At
SF12 that is about 62 s of air against about 5 s, of a day's 864 s.
This version is #982's H1, the core half. Observer 0.26 is the reader's
half, `link.v2` 0.7 gives the face its device kind, and `config.v1` 0.10
its exception.

**Added: §8.1, "On a first hop".** An owner is on a first hop when its
session reaches its router only across a constrained face, as that
router's client.
- Such an owner SHOULD put every interface it implements in its
  tokenless set. It then holds its instance token, and no interface
  token. `[Sc: constrained.md §10]` `[F: descriptors/ok-tokenless]`
- Such an owner MUST NOT implement `archive.v1`, nor an interface whose
  contract uses `redundancy.v1`. Each needs presence on its peers' side
  of the face. Step 2 already refused both in a tokenless set, so a
  runtime that fills the set for a first hop refuses them there.
  `[Sc: constrained.md §10]`
- What the near side reads is the instance token and the descriptor,
  where the face lets them cross. Observer §3.11 says how it reads them.
- Its member tokens are unchanged. A device face denies them, and
  `link.v2` warns of one (`epoch_on_device`).
- The tokenless set's "At scale" names the first hop as its exception.

**Added: §8.4, "On a first hop".** An owner on a first hop SHOULD NOT
hold its bundles: each holder's queryable crosses the hop at every
transport. A deployment with one SHOULD hold its bundles on the near
side, in a holder there or provisioned to each reader. Both cite
`[Sc: constrained.md §10]`. §8.2's step 3 declares no contract
queryable for such an owner.

**Added: §8.5, a MAY on the client shape.** Where the client is an owner
on a first hop, the deployment MAY leave the owner's instance key out of
the `@zk` deny, so that the near side finds it (`link.v2` §2.6). The rest
of `@zk` stays denied.

**Added: Appendix B, "A first hop's declarations".** Three facts of
zenoh 1.10.1, each with its file and line. A client's runtime sends its
tokens and queryables to its router unasked, and again at each transport
it opens. The router's ingress access control reads a message it has
received.

**Changed: wording that states no rule.** §12's constrained table: a
first-hop owner's bundles are held on the near side, and its instance
token and descriptor cross where its face lets them. §13's U22 names the
first hop. Appendix C's `constrained.md` row names §10.

**`scenarios/constrained.md` §10**, new: a first-hop device through a
byte-counting proxy, its bring-up, a reconnect, a descriptor change, the
whole `zk` and a device at its defaults as controls, and a governed
interface refused. The reference runs it with H2 and H3, not yet.

**Deliberately not changed.**
- **No MUST on the tokenless set.** Only the deployment knows which face
  a session crosses, so the shape is configuration: two SHOULDs, and
  the MUST NOT that step 2 already enforced for a tokenless set.
- **Member tokens.** An `epoch` template's owner holds them on a first
  hop too (the memo's question 3, its default).
- **No first-hop mark** in the descriptor. Every entry marked
  `"token": false` says what a reader needs, and the face policy says
  where the owner is.
- **C5's compact descriptor** is not needed. A descriptor's GET across RF
  costs about 760 B with today's JSON, and about 110 B once C5 lands.
- **`RULES.md`** lists 246 rules: 0.95's 239, these four and observer
  0.26's three.

## 0.95 — 2026-11-02: zk2py round 101's findings answered (#609, #985)

zk2py's round 101 read C4c, core 0.94 and observer 0.24, cold, and ran
`operations.md` §9 in three pairings. It filed F-472 to F-479, none a
blocker. This version answers the five on the texts, and the reference
fixes its three bugs. `observer.md` moves to text 0.25 beside it
([`observer-CHANGELOG.md`](observer-CHANGELOG.md)).

**F-472: the index's, no text changed.** §5.2's "Decoding" MUST is a
pronoun's, whose antecedent leads the sentence before it: "A caller or a
tool that reads the bare wire". `scripts/gen-rules-index.py` read only
the first role a leading subject names, so `RULES.md` listed it under the
caller alone. It reads every role a coordination joins now, and its
self-test holds such a case.

**Stated: §5.2, a malformed envelope is the transport's (F-473).** "The
bare wire" read an envelope under its three encodings as the owner's,
and "Transport errors" said a malformed error is the transport's. An
envelope its decoding refuses now reads as the second says: a malformed
error, the transport's, silence after which an idempotent call is
retried. 0.94 made a malformed error form the transport's, and the
bare wire follows it.
- **The reference** read one as an answer, `Outcome::Malformed`. Its
  client reads it as the transport's, so a caller retries an idempotent
  call after it.
- **The evidence:** `operations.md` §9 step 7 answers `ping` with an
  envelope with no `message`, and both callers call twice.
- **It survives C4d.** "A malformed error is the transport's too" is
  stated for every `reply_err`, and C4d removes only the bare-wire half.

**Stated: `operations.md` §9's state (F-474).** Step 4 put "its state",
and no setup declared one. The setup now gives `h1/tc` a parameterless
state, `status`, declared by `tc.v1` or by another interface `h1/tc`
implements. An instance's mark counts every state and event seq it
mints, so either serves. zk2py's `tc.v1` declares it, and the
reference's test puts `probe.v1`'s.

**Stated: §5.1, a value is read only under `zenoh/bytes` (F-475).**
"Reading a value" read every reply by §7.5's parse, so a caller that
does not read the bare wire would parse an older owner's bare value as a
form, as `vectors.json`'s `[1,2,3,4]` parses.
- **Now** the parse reads a reply under `zenoh/bytes`. One under another
  `Encoding` is no value form, and is malformed, unless the caller reads
  the bare wire.
- **"Only the `Encoding` tells them apart"** moves from the bare wire's
  MAY to "Reading a value", and `vectors.json`'s note cites §5.1 where it
  cited §5.2.
- **Observer §7.3** says the same of a tool, at text 0.25.
- **It survives C4d,** which removes "unless the caller reads the bare
  wire" and nothing else of it.

**Stated: §5.1, the as-of mark's order (F-476).** A mark of seq n, once
its run has minted n, is at or after the write of seq n, and before
n + 1. An instance that has minted no seq answers seq 0 too, before
every write of its run. A caller cannot tell the two apart, so it orders a mark of seq
0 before the write of seq 1, and not against the write of seq 0.
- **Not taken: "the next it would mint".** zk2py offered a mark of the
  next seq, under which every mark orders. It changes every owner's
  mark, `operations.md` §9 step 4's expectation and `config.v2`'s
  replay. Past the last seq of a run, at 2^24 − 1, the next one does not
  fit the field.
- **The default taken,** as this version states it: the two cases of seq
  0 named, the caller's order said.

**The reference's three bugs.**
- **F-477: `zenctl call` refused a packed request.** It writes one now:
  core §7.6's record of the JSON given, which the runtime's client puts
  under CH with the type's tag. Its `time` fields are written under the
  `--catalog`'s epoch, or under 0, assumed. The report then says so
  (`request_epoch_assumed`), and the replies are read under the same
  epoch. An epoch the catalogs refuse refuses a request holding a `time`
  field, before anything is sent. `bench call` writes one too, and
  `serve --reply` writes a packed reply under its catalog's epoch.
- **F-478: a CBOR operation's form read as JSON.** The fleet read a
  form's record on the `encoding` of the first resource holding its type.
  `set` and `set-cbor` share their types, so `set-cbor` read as JSON. A
  value, a request and an `error` detail are now read on their own
  operation's `encoding`. A data sample with no `Encoding` of its own is
  read on its own resource's too.
- **F-479: the `consume` example printed a raw value with its form.** It
  prints the value form's record alone, and a reply the parse refuses as
  `call malformed` with its refusal.

**Deliberately not changed.**
- **No rule.** F-473 and F-475 to F-476 state what follows from 0.94's
  rules. None adds a keyword, and `RULES.md` lists 239 rules, the
  observer class 70.
- **The bare wire stays a MAY.** C4d, its removal, is not in this
  version. It reaches past §5.1 and §5.2: `telemetry.v1` §2.6 reads a
  CBOR map "as the envelope's are read (core §5.2)", and `config.v1`
  §2.5 and observer §7.3 cite the envelope. Each needs its words first.
- **`errors/cases.json`, `core/error.proto` and `core/error.schema.json`**
  stay, as 0.94 left them.

**The evidence.**
- `operations.md` §9: its setup's `status`, and step 7's malformed
  envelope (`zenkey/tests/operations.rs`'s `s9_a_calls_forms`).
- `envelope/vectors.json`: a note. No case changes.
- The bugs' tests: `zenkey-fleet`'s `a_packed_request_is_its_record`,
  `a_packed_requests_time_is_written_under_the_epoch_in_force` and
  `a_form_is_read_on_its_own_operations_encoding`, and
  `owner_example.rs`, which runs the `consume` example against the owner
  example.

## 0.94 — 2026-11-02: every call in the value and error forms (#980, #985)

0.92 defined a call's forms, and no rule adopted them. This version is
C4c, #985's flip. A caller writes its request in the forms, and an owner
its values and its errors. Every operation of every contract travels so,
its JSON Schema, protobuf and raw records included, as 0.73 put every
state, stream and event record in an envelope. `observer.md` moves to
text 0.24 beside it ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)).

**Changed: §5.1, "The forms," adopted.**
- **Added, a MUST: the request.** A caller writes its request as §7.5's
  request, `CH · record`, under `zenoh/bytes`. CH's width bit is 0, and
  its tag the `request` type's.
- **Added, a MUST: the value.** An owner writes each value reply in the
  value form, under `zenoh/bytes`, with its as-of mark. Its tag is the
  `response` type's, or the `summary` type's on a summary reply.
- **Added, a MUST: an answer sent again.** An owner that answers with an
  answer it sent before, as `config.v1` §2.14 replays a first answer,
  sends its bytes unchanged, its mark included. The mark dates the first
  answer. A later one would let a caller order its state above a newer
  put.
- **Added: reading a value.** A caller reads a reply by §7.5's parse,
  and its record by the type. A reply the parse or the type refuses is
  malformed, and still an answer: it came on the call's key.
- **Added, a MAY: the bare wire.** It is a call with no form, as 0.92
  and before wrote one: a request and a value bare, under their type's
  `Encoding`, and an error in §5.2's envelope.
  - An implementation MAY read a call's sample whose `Encoding` is not
    `zenoh/bytes` as the bare wire, and none writes it.
  - The `Encoding` alone tells the two wires apart: a bare record can
    parse as a form, as `vectors.json`'s JSON array of 8 bytes does.
- **O3.** Success is a reply in the value form, and failure a
  `reply_err` in the error form. Its evidence is `forms.json` and
  `operations.md` §9, where it was `cases.json`.
- **"The request."** A request that §7.5's parse refuses, or whose record
  does not decode as the `request` type, is `invalid_request`. The record
  is read on the contract's `encoding`, and a packed one under CH's tag.
  It was decoded "by its `Encoding` and then the contract's".
- **"Retries."** A `reply_err` that is the transport's is silence, a
  malformed error among them. It said that an envelope is an answer,
  "and so is a malformed one". An error is an answer, and so is a value
  that does not parse.
- **Words.** "A value or an envelope" becomes "a value or an error" in
  "Calling", "Answering" and "Attribution".

**Changed: §5.2, retitled "Errors".** It was "The error envelope".
- **The fields** are the error's, on any wire. `message` is optional and
  at most 255 bytes, and `detail` is bytes of the `error` type.
- **Added, a MUST: the error form.** An owner answers a failed call in
  §7.5's error form, under `zenoh/bytes`, with its as-of mark. CH's tag
  is the `error` type's, 0 when it declares none.
- **The detail** is its type's own bytes: JSON or CBOR on the
  operation's `encoding`, a protobuf message, a raw type's bytes, never
  base64, or a packed record.
- **`app`.** The MUST NOT on a detail where no `error` type is declared
  stays, for the form. The MUST NOT on a detail that does not fit its
  envelope becomes one on a detail its type cannot encode: bytes for a
  JSON Schema type, a value for a protobuf or raw one, or a packed value
  with no code.
- **Added, two MUSTs: reading an error.** A caller or a tool reads a
  `reply_err` under `zenoh/bytes` by §7.5's parse, and holds an error it
  accepts as the owner's. It reads every other `reply_err` as the
  transport's: one the parse refuses, and one under another `Encoding`.
  §5.1's MAY excepts the bare wire's envelope.
- **A detail its type refuses** leaves the error the owner's, its detail
  undecodable.
- **"Transport errors," restated by form.**
  - A querier's own `Timeout` is under `zenoh/string`. A router's, under
    `zenoh/bytes`, is refused `sample_kind`. Neither is an owner's error,
    and a caller reads both as silence.
  - A malformed error is the transport's too, so a caller may retry after
    one.
  - It rests on zenoh 1.10.1's routers sending that one payload of their
    own. A later Zenoh's that parsed as an error form would read as an
    owner's.
- **The envelope** moves under "The envelope, on the bare wire": its
  kind, its `Encoding` and its decoding, read and no longer written.
  - **Removed, a MUST:** the owner's reply's `Encoding` says which
    envelope it carries.
  - **"Decoding"'s MUST** binds a caller or a tool that reads the bare
    wire, where it bound a tool.

**Changed: §4.3, §7.2, §7.5 and §7.6.**
- **§4.3, "What keeps its wire":** the descriptor and bundles. A call
  carries the forms instead.
- **§7.2.** The predefined-`Encoding` MUST excepts a call's form too. The
  schema-suffix MUST NOT loses its one exception, the error envelope's,
  which no owner writes.
- **§7.5 and §7.6.** "No rule at this version has a caller or an owner
  write them" becomes "§5.1 adopts them". A packed record travels in an
  envelope or a call's form.

**Decided here, where the memo left it open.**
- **The bare wire is a MAY.** The memo has C4b read both wires, C4c
  flip, and C4d remove the read path, and states no rule for the middle.
  Without it, a reader in a fleet being moved would read an older owner's
  `busy` as the transport's. C4d removes it.
- **A malformed error is the transport's.** The memo tells the transport
  apart by form, and its rule reaches every `reply_err` that does not
  parse. 0.92 held a malformed envelope to be an answer.
- **A replayed answer keeps its mark,** as G1's `config.v2` §2.14 asked.
  The core states it once, for `config.v1`'s replay and any other.
- **A value that does not parse is an answer.** It came on the call's
  key, where an error carries none.
- **A packed detail is read under CH's tag,** and an error with no detail
  reads no record, so its tag is not checked. That follows 0.92's §7.5,
  which reports a tag and leaves §7.6's reader to check it.
- **A router's `Timeout` is played** in §9 by a test session. In zenoh
  1.10.1 a router starts its timer when the query reaches it, after the
  querier's session started its own, so the querier's `Timeout` usually
  ends the query first (`api/session.rs`, `dispatcher/queries.rs`). Read
  from the source, not measured.

**Why.** A refusal was 60 to 90 bytes of JSON, a value carried no stamp,
and a `reply_err`'s `Encoding` told an envelope from the transport's
error. In the forms, a refusal is 7 bytes and every reply carries its
as-of mark. The bytes tell an owner's error from a router's. One wire for
every type keeps one code path, as 0.73's envelope did for state.

**The evidence.**
- **`envelope/calls.json`,** new. It holds `ok-packed-operation`'s three
  operations: each form's CH by its types' tags (`Sensor` 6, `Status` 14,
  `Change` 2), 21 writes and 18 reads.
  - Written by an independent reading of the text, in Python with the
    standard library: C4a's form codec, and G1's packed codec checked
    against all of `packed/vectors.json`.
  - Checked by a second reader with hand-laid layouts, and never blessed.
- **`scenarios/operations.md` §9,** new: each kind of type, the packed
  tags, a wrong tag, and the as-of mark across puts and a new instance.
  - Four reply errors played by a test session: a router's `Timeout`,
    `busy` with a cause, an error form under `zenoh/string`, and `busy`.
  - A timeout behind a router, and the bare wire's envelope.
- **`scenarios/operations.md` §2, §3, §4 and §6** say "error" for
  "envelope". §3's step 6 expects a raw detail's own bytes, never base64.
- **`errors/forms.json`, `errors/cases.json`, `envelope/vectors.json` and
  `envelope/carries.json`:** descriptions and notes. No case changes.
- Appendix C and E list them, and so does `conformance/README.md`.

**Deliberately not changed.**
- **The forms' bytes,** §7.5's layouts, its parse and its refusals, are
  0.92's.
- **O1, O2, O4 to O7,** §5.1's order of refusals, and a fan-out's errors
  unattributed. A summary reply still carries the attachment `summary`:
  a JSON Schema summary's tag is 0, so CH cannot tell it from a value.
- **Call metadata** is still the request's JSON attachment (O7).
- **The descriptor and bundles** keep their wire.
- **No profile text.** Their owners answer in the forms, as every
  operation does, and their citations still resolve.
  - `config.v1` §2.5's "the envelope is core §5.2's" now reads §5.2's
    error. Its `ConfigError` detail is that type's JSON bytes.
  - `telemetry.v1` §2.6 reads a CBOR map "as the envelope's are read", in
    §5.2's bare-wire decoding, which stays.
  - A profile's scenario that says "envelope", such as `redundancy.v1`'s
    §8, follows at its profile's next version.
- **`core/error.proto`, `core/error.schema.json` and `errors/cases.json`**
  stay, for the bare wire. C4d removes its read path.
- **No section number moves.** §5.2's title changes, and its anchor
  with it: `spec/README.md`'s link follows.

**The index.** [`RULES.md`](RULES.md) lists 239 rules, 7 more: 6 of this
text added and 1 removed, and `observer.md`'s 2. The glossary's
"Envelope" becomes "Error", and "Forms of a call" gains the bare wire.

## 0.93 — 2026-11-02: zk2py round 99's findings answered (#609, #988)

zk2py's round 99 read `link.v2` 0.3 to 0.5, core 0.90 and 0.91,
observer 0.23 and round 98's answers cold. It filed F-465 to F-470, none
a blocker. This version answers F-467, a bug of the reference's owner
example, in §8.2's words and in the reference. `link.v1` 0.16 answers
F-466, F-468 and F-470, and `link.v2` 0.6 F-465, F-468 and F-469.

**Stated: §8.2, a candidate's session stamps whatever its clock
(F-467).** Run as a `redundancy.v1` candidate with its clock 2 s ahead,
the owner example's puts reached a subscriber stamped by its router,
with no stamp of its own, on `ledger.v1` too. So its guard held
nothing, and `freshness.v2` scenarios-v2.md §2 step 6 failed with it as
the candidate (2 of 5). The text was right; the example was not.
- **The cause.** The owner example left the session's timestamping off
  under a simulated clock offset, a candidate's too. A session's HLC
  re-stamps a stamp beyond its delta before it leaves, as
  `zenkey/tests/profile_health.rs` measured, and the offset stamps were
  meant to reach the router. A candidate's session must stamp all the
  same (`redundancy.v1` §2.10).
- **Now:** "The exception" says that a candidate's session stamps every
  write while its clock is ahead too, and what is lost without it: its
  puts carry its router's stamp or none, which a consumer following the
  incumbent discards.
- **The reference.** `ServiceBuilder::redundancy` refuses a candidate
  whose session runs without timestamping, before its claim, naming
  `redundancy.v1` §2.10. zenoh fixes timestamping when a session opens,
  so the runtime cannot turn it on itself, and a deployment cannot forget
  it silently. The owner example's `--standby` session stamps whatever
  `--clock-offset-ms`. Its HLC re-stamps an offset stamp at its own
  time, under its own id, and its guard reads the offset clock.
  `--no-hlc` beside `--standby` is the runtime's refusal.
- **Evidence.** `zenkey/tests/owner_example.rs`'s
  `the_owner_example_as_a_candidate_stamps_every_put` drives the example
  as zk2py did: `--standby --election claim`, 2 s ahead, on
  `beacon-governed.v2`. Every put a subscriber hears carries the
  candidate's zid. Once the guard holds, a put of `status` is refused,
  and set right, it puts again. With `--no-hlc` it is refused at start.
  `profile_redundancy.rs`'s
  `a_candidate_on_a_session_without_timestamping_is_refused` pins the
  runtime's refusal. `beacon-governed.v2.toml`'s comment names §2 step
  6, not step 5.

**Deliberately not changed.**
- **No rule.** §8.2's posture and `redundancy.v1` §2.10's MUST are
  0.90's; the sentences say what follows from them.
- **The scenario.** `freshness.v2` scenarios-v2.md §2 step 6 already
  says the candidate's session stamps every write. A black box runs it
  as zk2py did, and the owner example now keeps it.
- **`RULES.md`** lists the rules 0.92 lists.

## 0.92 — 2026-11-02: a call's value and error forms defined (#980, #985)

Epic #975, zk2c, makes the wire bandwidth-first. A call is still answered
in §5.2's JSON, CBOR or protobuf envelope, 60 to 90 bytes for a refusal,
and its request and its value carry no header. #985's design memo moved
#980's C4 into #985, in four chunks. This version is C4a. §7.5 defines
form 2, the value, and form 3, the error, which 0.72 reserved, and gives
a request a header byte. No rule adopts them yet: C4b reads both wires,
and C4c moves owners and callers onto the forms.

**Added: §7.5, a call's forms.**
- **The layouts.** A request is a query's payload, `CH · record`. A value
  is a reply's, `CH · run · seq · record`. An error is a `reply_err`'s,
  `CH · run · seq · error`.
- **CH.** A request and a value are form 2, and an error form 3. A
  request's width bit is 0, since it carries no run.
- **The tag** is the operation's `request`, `response` or `summary`
  type's. An error's is its `error` type's, whether a detail follows or
  not.
- **The error** is one byte, then a message and a detail where its bits
  say so. The byte holds the code in 3 bits, numbered in §5.2's table
  order, and the cause in 2. Then come a detail bit, a message bit and an
  extension bit, which is 0.
- **A message** is a length byte and up to 255 bytes of UTF-8. **A
  detail** is every byte after it: a value of the `error` type, as that
  type encodes it.
- **Writing.** A writer MUST cut a message over 255 bytes to whole
  characters within 255 bytes. It MUST NOT write a cause, a missing
  cause or a detail that the parse refuses.
- **Sizes.** A refusal is 7 bytes with a 16-bit run, where §5.2's
  envelope takes 60 to 90. A request is 1 byte over its record, and a
  value 6, as a mutation is.

**Changed: §7.5's parse.** The parser knows five samples: a put's
payload, a delete's attachment, and a call's query, reply and
`reply_err`. A GET's reply that represents a put is still a put, and a
`reply_del` a delete. The refusals keep their order, with these added:
- `sample_kind` reads the new samples. A query and a reply carry a
  value, and a `reply_err` an error;
- `request_run`, a request whose width bit is 1, after `tag`;
- `short` counts an error's byte after the stamp;
- then, on an error's byte: `cause`, `detail`, `extension`, a message
  cut short (`short`), a message that is not UTF-8 (`utf8`), and
  `trailing`.

A value or an error on a put, or as a delete's attachment, is now
`sample_kind`, where it was `form`. So is a JSON object there: `{` is an
error's CH. Two forms stay reserved, 4 and 7. Every envelope and form
accepted writes back to its bytes.

**Added: §5.1, "The forms."** A value's and an error's run and seq are
the replying instance's **as-of mark**. The run is the one it writes
under, and the seq the last it minted for state and events under that
run, 0 when none. A reply mints no seq, and a request carries none. An
error's run attributes nothing: a fan-out's errors stay unattributed.

**Added: §5.2, "The error form."** It carries the envelope's fields in
bytes, under `zenoh/bytes`. Its parse refuses `cause` and `detail` as the
envelope's decoding does, and no code is unknown. "Transport errors"
gains a router's own reply error, the 7 bytes `Timeout` under
`zenoh/bytes`. It is the transport's by the rule's encodings. It is no
error form either, since `T` is a value's CH (`sample_kind`).

**Added: Appendix B.** A router answers a query its timeout ends with
`Timeout` under the empty Encoding, `zenoh/bytes` (`dispatcher/queries.rs`,
`QueryCleanup`). The querier's session answers with `Timeout` under
`zenoh/string`. Read from zenoh 1.10.1's source, not measured.

**Changed: §7.1 and §9.2, E044 narrowed.** A packed type may be an
operation's `request`, `response`, `error` or `summary`. Each travels in
a form whose CH carries the tag. An explicit stream's type and an
attachment still may not.

**Changed: §12.** Parsing or writing a call's form joins the static acts,
beside an envelope. Its rules are §7.5's, so the static sections are
unchanged.

**Decided here, where the memo left it open.**
- **The summary type** may be packed too. The memo named the request,
  the response and the error, but a summary reply is a value, whose CH
  carries the tag.
- **No seq minted yet** gives seq 0 in the as-of mark. A reader holds no
  value of that run, so it reads nothing wrong from it.
- **A GET's reply** that represents a put is a put to the parser, never
  a call's reply. Only a call's replies carry a value.
- **An empty message** is present: its bit is set and its length 0. It
  reads back so, apart from an absent one.
- **A message that is not UTF-8** is refused (`utf8`). The memo wrote
  UTF-8 and named no refusal. A message its writer cut inside a
  character is one.
- **The order.** `request_run` comes after `tag`, among the checks on
  CH. An error's checks come after `trailing`, in the order its bytes do.
- **The reserved forms** are 4 and 7. The memo's "forms 4–7" predates
  frames and heartbeats.

**The evidence.**
- **`envelope/vectors.json`:** 20 headers and 147 cases, 91 of them new,
  on `query`, `reply` and `reply_err`. Four cases change their token from
  `form` to `sample_kind`: a value and an error on a put, a JSON object
  on a put, and a JSON Epoch as a delete's attachment.
- **`errors/forms.json`,** new: all 256 error bytes, 22 writes and 17
  reads. The reads hold a router's `Timeout` under `zenoh/bytes`, the
  querier's under `zenoh/string`, and §5.2's three envelopes.
- **`contracts/ok-packed-operation`,** new. `e044-packed-place` loses its
  operation, and lists two E044 where it had four.
- **Written by an independent reading** of the text, in Python with the
  standard library, checked and never blessed. The new contract's
  fingerprint and canonical bytes are the reference's to bless.

**Deliberately not changed.**
- **No rule adopts the forms.** Every call is answered in §5.2's
  envelope. O1 to O7, §4.3's "What keeps its wire", §7.2's Encoding rule
  and `carries.json` stand until C4c.
- **No wire.** No owner, caller or tool writes a form.
- **A packed operation type** lints from this version, and nothing
  serves one before the flip. No contract in `examples/zk2/` declares
  one.
- **The envelope,** `core/error.proto`, `core/error.schema.json` and
  `errors/cases.json` are unchanged.
- **`observer.md`** is unchanged: how a tool shows a form is C4b's.
- **No section number** and no fingerprint moves.

**The figures.** `RULES.md` lists 232 rules, 2 more: §7.5's two writer
rules. The glossary gains "Forms of a call".

## 0.91 — 2026-11-02: the far side's caller and reader (#988 L4)

`link.v2` gives each face a `reply_timeout_ms` and an `arq` (link.v2
0.1, §2.1), and left what a far side's callers and readers do with them
to #988's L4. This version is L4's core half. Observer 0.23 is its
tool's half, and `link.v2` 0.4 points its §2.20 and §2.21 here.

**Added: §8.1, "Across a constrained face".** A caller, a consumer or a
tool across a constrained face whose face policy states a reply timeout
SHOULD wait at least that long for each reply it asks for: a call's, a
GET's and a seed's. `[Sc: constrained.md §8]`
- **Why.** Over zenoh-modem's simulated radio, GET replies came back
  3.3–7.4 s after their GET, where the reference's defaults were 1 s
  (`desired.v1`'s target) and 5 s (`zenctl`), and its desired target
  never read its document (the wire baseline's W2 findings 6 and 7). A
  router answers `Timeout` at the query's own timeout and drops the
  reply, so no router setting helps. §5.1's "The timeout" says so.
- **The reference.** `zenkey_model::link::FacePolicy::far_side` reads a
  face's `FarSide`. `Client::across` and `Fleet::across` wait at least
  its timeout unless the caller set one; `Consumer::across` floors every
  GET, a seed, a replay and a re-read at it; `TargetStartup::across`
  floors the target's GETs and its archive's read. `zenctl`'s raw
  observers take `--face-policy F --face NAME` beside `--across-face`,
  and the face's timeout is then the default `--timeout`.

**Added: §8.5, "A declaration the medium lost is never repaired".** A
consumer or a tool across a constrained face whose medium repairs no
lost frame SHOULD declare a subscription again when it has heard nothing
on it for two of its horizons while its session's transport stayed up.
`[Sc: constrained.md §9]`
- **Why.** Zenoh 1.10.1 sends each declaration once, and its receiver
  reads no sequence gap as a loss. On zenoh-modem's radio a lost
  `DeclareKeyExpr` dropped 25 of 25 health puts at the far router, and a
  reopen lost one again (the wire baseline's "A declaration lost in the
  setup", its LoRa finding 2).
- **What it reads.** A subscription's horizon is its resource's
  `freshness.ttl_s`, or a heartbeat's. A `freshness.v2` state's own
  subscription has none, since its owner re-puts nothing. The silence
  counts from the latest of the declaration, the last sample and the
  transport's last move, and a session cut off declares nothing.
- **Undeclare, then declare.** zenoh 1.10.1 joins a subscriber to one
  the session holds on the same key and sends nothing (Appendix B), so
  the old one goes first.
- **A lost `DeclareKeyExpr` is not repaired.** The memo expected
  re-declaring to heal one, the far side's prefix winning. It does not:
  a session's runtime declares a prefix toward its router once a
  transport, and its face's mapping keeps the resource from being
  cleaned, so the new subscriber rides the scope the router never
  learned. Only a transport that opens again repairs it. §8.5 says so,
  and `constrained.md` §9 step 4 pins it.
- **The MAY.** A caller MAY open its session again after two GETs in a
  row drew no reply. The reference does not: a session is its
  application's.
- **The reference.** `zenkey::redeclare::Redeclaring` holds such
  subscriptions, `Consumer::across` declares through it where the face
  says `arq = false` (`Subscription::redeclared`), and so does the
  fleet's `Monitor::watch_across` (`Monitor::redeclared`). A tool's
  session across a face runs the face's `[transport]`
  (`zenkey_fleet::open_reporting_across` and its namespaced and watch
  siblings).
- **Evidence.** `scenarios/constrained.md` §9: a proxy drops the batch
  carrying the far client's `DeclareSubscriber`, its transport left up,
  or the one holding the key's `DeclareKeyExpr`. It runs in process
  (`zenkey/tests/constrained.rs`, `zenkey-fleet/tests/redeclare.rs`). The
  memo planned it as #989's lab scenario. A proxy that drops the frame is
  the medium's loss, in process, where an ACL toggled or an interest
  timed out would be a router's choice.

**Added: Appendix B, "A lost declaration and a late reply".** Four
facts of zenoh 1.10.1, each with its file and line: a declaration is
sent once and a gap is read as none, a subscriber beside a twin sends
nothing, a prefix is declared toward a router once a transport, and a
late reply is dropped. The draft upstream report is
`docs/zk2/upstream/declarations-are-never-repaired.md`, not filed.

**Deliberately not changed.**
- **No MUST.** A medium that repairs (`arq = true`) needs neither rule,
  and a deployment may know its medium better than the policy says.
- **The router.** Nothing on the router repairs a declaration, so no
  deployment rule is added. `link.v2` §2.1's `no_arq` already warns of
  such a face.
- **`RULES.md`** lists 230 rules, 227 and these three.

## 0.90 — 2026-11-02: zk2py round 98's findings answered (#978, #983)

zk2py's round 98 read `telemetry.v2` 0.1 (#983's T1 and T3), #978's F5
and F6, and round 97's answers cold. It filed F-461 to F-464, none a
blocker. This version answers the core's: F-461, F-462 and F-463.
`freshness.v2` 0.5 answers F-461 beside it, and `telemetry.v2` 0.2
F-464.

**Changed: §4.3, "Ahead", a candidate's `freshness.v2` members
(F-461).** "What goes on" said a state of a contract that uses
`freshness.v2` carries no Zenoh timestamp, so its heartbeat goes on
vouching for it. A `redundancy.v1` candidate's session stamps every write
(§8.2's exception), so "What it holds" holds every write of its members.
`zs.catalog.v1` and `zs.desired.v1` are such contracts. A held put of a
new value left the heartbeat vouching for the value it was to replace.
- **Now:** "What goes on" holds on a session without timestamping. A new
  bullet, "A candidate's": the guard holds every write of a candidate's
  `freshness.v2` members, and its heartbeat goes on, but never vouches
  for a member whose write the guard held, until a write of it goes on
  (`freshness.v2` 0.5, §2.10).
  `[Sc: profiles/freshness/scenarios-v2.md §2]`
- **The reference** read §2.10 by the letter: its heartbeat went on
  vouching for such a member. A `StateWriter` now clears a covered
  member's bit when the guard holds its put, re-put or delete, and the
  next put that goes through sets it as `set_vouched` left it
  (`zenkey::state`). `freshness.v2`'s scenarios §2 step 6 is
  `zenkey/tests/profile_freshness_v2.rs`'s
  `s2_a_candidates_held_put_clears_its_bit`.

**Changed: §4.3's table, a state metric resource of `telemetry.v2`
(F-462).** The row named a `telemetry.v1` metric resource. A contract
that moves its `uses` to `telemetry.v2` keeps its state metric
resources, which `telemetry.v2` §0 reads by v1's rules, v1 §2.11's
second time base among them. By the letter, such a state was on no row,
and §8.2 forbade its owner the stamp.
- **Now:** the row reads "A state that is a metric resource of
  `telemetry.v1`, or of `telemetry.v2` and no frame resource".
- **The reference** stamped such a state already. zk2py follows in its
  next round.

**Changed: §10 point 2 and Appendix D, a later major's vocabulary
(F-463).** W105 found its table by the key's profile name, and the core
gave `telemetry` one table, v1's.
- **Now:** W105 reads the table of the major the contract uses, and
  `telemetry.v2`'s §4 adds `series` to `telemetry.v1`'s four keys.
  Appendix D's row says "`telemetry.v2` §4 adds `series`".
- **`contracts/w105-telemetry-series`** and **`ok-telemetry-v2-series`**
  put `telemetry.series` on one frame resource under each major: W105
  under `telemetry.v1`, none under `telemetry.v2`. The reference's linter
  read it so since T1 (`zenkey_model::contract`).

**Deliberately not changed.**
- **No keyword rule.** "Ahead"'s MUST is 0.88's. The new bullet states
  no keyword: `freshness.v2` §2.4's MUST to set a bit only while the owner
  vouches binds it. `RULES.md` lists 227 rules, as 0.89's did.
- **A candidate's replies** carry a last confirmation, as before (S2).
- **No wire or fingerprint moves.** Two contract fixtures are new.

## 0.89 — 2026-11-02: zk2py round 97's findings answered (#978, #981)

zk2py's round 97 read core 0.84 to 0.87, observer 0.20 and 0.21, and
the profiles moved onto `freshness.v2` cold. It filed F-455 to F-460,
none a blocker. This version answers the core's: F-456, F-457 and F-460,
and the round's remark on 0.87's entry. `link.v1` 0.14 answers F-455,
observer 0.22 F-458, and `alarms.v1` 0.13 F-459.

**Corrected: 0.87's entry.** It said the "History" paragraph states no
keyword, though it opens "A frame resource MAY declare `history`". Its
one keyword is that MAY, which `RULES.md` does not list, so its counts
stand. The entry now says so.

**Added: §9.7, "A published revision was accepted" (F-456).**
`spec/profiles/.history/` holds revisions 1.0 and 1.1 of `health.v1`,
`alarms.v1` and `config.v1`. Checked FULL_TRANSITIVE, each 1.1 is a
review against its 1.0 (`uses_changed`) at every run, and the root
records no acceptance.
- **Now:** a revision in the history root passed §9.8's review when it
  was published. A check of it against the root does not refuse it for a
  review. It reports the review as accepted, or says nothing of it. It
  still refuses a breaking change.
- **The reference.** `zenkey-build`'s gate already built a published
  revision without a word (`zenkey-build/tests/gate.rs`'s
  `a_published_review_revision_builds_without_a_word`). `zk2 contract
  compat --history` of one exited 1 on its review. It now prints the
  review, then `accepted: the revision is published`, and exits 0
  (`zenkey-model/tests/cli.rs`'s `a_published_review_is_accepted`). A
  review not yet published still exits 1.

**Changed: §7.7, "The interval" (F-457).** It was "the
`timing.period_ms` its resource declares". Read alone, a period beside
`timing.deadline_ms = "x"` was an interval, though E050 reads none of
that declaration.
- **Now:** it is the `timing.period_ms` of a declaration `timing.v1`
  §2.2 reads valid. With none, it is unstated.
- **So** W108, and `link.v1`'s `frame_over_interval` and
  `interval_over_horizon`, read no interval beside a declaration that
  does not read. The reference and zk2py read it so already.
- **`contracts/w108-frame-horizon`** adds `frames/unread`, a period of
  60 s under a horizon of 100 s beside such a deadline, which draws no
  W108. `link.v1` 0.14's `plan.json` adds its case.

**Changed: S2 and §4.3's "Minting", a `reply_del`'s last confirmation
(F-460).** S2 had a `freshness.v2` member's reply carry its last
confirmation. Whether a key deleted within the window was a member was
left open, and the two implementations disagreed: zk2py's owner minted a
timestamp at the delete and its `reply_del` carried it, the reference's
carried none.
- **Now:** a key of such a state deleted within the window is a member
  too. Its `reply_del` carries the timestamp minted at the delete.
- **"Minting"** mints at each mutation of such a member, a delete among
  them, though the mutation carries none.
- **So** a reader attributes such a `reply_del` to the owner by its
  Zenoh timestamp, as it does a reply.
- **The reference's owner** now does so: a covered member's tombstone
  keeps the timestamp minted at its delete (`zenkey::state`), and the
  owner example's `reply_del` carries it. `alarms.v1`'s scenarios §3 and
  §5 assert it (`zenkey/tests/profile_alarms.rs`), and S2 cites §3.

**Deliberately not changed.**
- **No keyword rule.** S2's MUST is 0.85's: the sentence says which
  replies it binds. §9.7's and §7.7's sentences state no keyword.
  `RULES.md` lists 227 rules, as 0.88's did.
- **A delete carries no Zenoh timestamp** of a `freshness.v2` member, as
  §4.3's table says: only its `reply_del` does.
- **A `reply_del` of any other state** carries the delete's Zenoh
  timestamp where the delete carried one, as before.

## 0.88 — 2026-11-02: the clock guard holds only a write that carries a Zenoh timestamp (#978)

§4.3's "Ahead" stopped every state write of an owner whose clock guard
found it ahead of its router beyond the delta. The harm it guards against
is a Zenoh timestamp from that clock: a router re-stamps or drops it, and
freshness ages by it. Since #978's F3 and F5, a state of a contract that
uses `freshness.v2` carries none on its puts, and every adopter's states
are such. The guard held them all the same, and each went stale for no
harm. This version is #978's F6.

**Changed: §4.3, "Ahead".**
- **Before:** when a detection shows it beyond the delta, the owner MUST
  stop writing state, re-puts included.
- **Now:** it MUST stop the state writes that carry a Zenoh timestamp,
  re-puts included. `[Sc: state.md §7]`
  `[Sc: profiles/freshness/scenarios.md §2]`
- **What it holds:** a write of a resource on §4.3's table, a
  `freshness.v1` state with a horizon, a `desired.v1` document, a
  `telemetry.v1` metric state, and every state write on a session that
  stamps (§8.2), a `redundancy.v1` candidate's among them. Those members
  go stale, as before.
- **What goes on:** every other state write. A `freshness.v2` state's
  heartbeat goes on vouching, its time unknown (`freshness.v2` 0.4,
  §2.10), and its replies carry a last confirmation from the clock ahead.
  `[Sc: profiles/freshness/scenarios-v2.md §2]`
- **"The report is not state"** becomes "The report". The status of a
  `health.v1` owner is not held (`health.v1` 0.9, §2.5), so it says
  nothing of the clock, and the `clock_ahead` fault is the report.

**Changed: §4.3, "Minting".** A heartbeat's time is the instant of its
confirmation's timestamp, except while the guard holds, when it is
unknown. The heartbeat still mints that timestamp.

**Deliberately not changed.**
- **The detection and its SHOULDs:** the reference, the delta and the
  report are 0.87's.
- **Events and streams** were never held, and are not now. A stream with
  a `timing.v1` lifespan still carries the owner's stamp, which a router
  re-stamps.
- **A reply's stamp is not held.** A router never re-stamps a reply
  (§4.1). A reply confirmed within the offset reads as ahead of a right
  clock, unobservable by `freshness.v1` §2.6's band. An older one reads
  younger by the offset: the deployment's word, which the clock ahead
  breaks, is the operator's error (`freshness.v1` §2.6, ground 1).
  Holding the replies would break S2.
- **No wire, fixture or fingerprint moves.**
- **`RULES.md`** keeps 227 rules: the MUST's text changes, and its
  evidence gains `state.md` §7.

## 0.87 — 2026-11-02: frames written, and their scenarios (#981)

0.83 defined frames and stated their owner's and reader's rules, citing
`scenarios/frames.md`, which did not exist (0.85's note on F-454). This
version is #981's K3: owners write frames, and `frames.md` runs both
halves. The reference's owner is the runtime's `FrameWriter`.

**Added: `scenarios/frames.md`, §1 to §6.** Each frame decoded alone, a
lost delta frame, scheduled and measured time, the deadband, a new run,
and a late joiner, on one bus over `linkframes.v1`. A lost frame is one
whose seqs its owner takes and never puts, as a put a network dropped.
Every MUST of §7.7 that cited it now has its evidence.

**Added: §7.7, "Never a mutation".** An owner MUST NOT put a mutation on
a frame resource's key. `[Sc: frames.md §1]` 0.83 said a reader has no
reading of one, but asked nothing of the owner. The reference's runtime
refuses a plain writer of a frame resource.

**Added: §7.7, a frame ended early.** An owner MAY end a frame before it
holds `records` records, and puts it then. `[Sc: frames.md §3]` 0.83's
owner ended a frame only at its span or its count, so a frame waited for
a record its owner might never measure.

**Added: §7.7, "History".** A frame resource MAY declare `history`
(§2.5). A late joiner hands its reader the cache's frames first, in their
seqs' order, and never one older than the reader read, which would read
as a rewind. The last keyframe among them heals it at once. Across a face
the `@adv` deny keeps the cache home, and `link.v1` 0.13 warns of the
cost (`history_on_frame`). Its one keyword is the MAY to declare
`history`, which `RULES.md` does not list. The rest states no new rule: a
seed that merges by seq within a run, as the reference's tools do,
already orders the cache's frames so.

**Changed: §7.7's three reader MUSTs** cite `[F: frame/apply.json]`
beside their scenarios. K2's fixture is their evidence, and it predates
the scenarios.

**Added: W108** (§9.2): a frame resource whose interval is above half its
`freshness.ttl_s`. Its owner puts a frame at least every ttl/2
(`freshness.v1` §2.4), so a cadence it states above that is one it cannot
keep. Cascade 8: it waits for E048's none, reads the horizon as
`freshness.v1` §2.1 does, and an unstated interval gives none.
`[F: contracts/w108-frame-horizon]`

**Deliberately not changed.**
- **The frame itself:** its form, body, tag, refusals and fixtures are
  0.83's. No fingerprint in `examples/zk2/` moves.
- **`history` on a frame is allowed.** On the host bus it is a late
  joiner's fastest heal. Its cost across a face is `link.v1`'s to weigh,
  where the deployment states the face.
- **W108 is a warning,** as `link.v1`'s `interval_over_horizon` is: the
  owner's configuration may put frames more often than the contract
  states, and the horizon still holds.
- **A frame's put carries no Zenoh timestamp:** E050 refuses a lifespan,
  so a frame resource is on no row of §4.3's table.
- **`RULES.md`** gains the owner's MUST NOT, 227 rules, and W108 among
  its rule ids, 85. The MAY states no keyword the index lists.

## 0.86 — 2026-11-01: §11.1's Consume grants a `freshness.v2` heartbeat (#978)

Epic #975 makes the wire bandwidth-first. `freshness.v2` confirms a
state member by its owner's heartbeat, never by a re-put (core 0.82,
#978's F3). The heartbeat is a put on
`zk2/<system>/<service>/freshness.v2/stream/heartbeat/<iface>`. #978's F4
moves `health.v1`, `alarms.v1` and `config.v1` onto it. A far consumer
under `deny` held no grant on that key. It heard each member put once,
then no confirmation, and each member it followed went stale. This
version is F4's core half, after #980's C1c (0.84) and zk2py
round 96's answers (0.85).

**Changed: §11.1's Consume.** It adds each heartbeat a binding needs.
Take a bound interface whose contract uses `freshness.v2`, and a binding
that consumes one of its collections (§7.5). Consume then holds the
subscription to each named provider's
`…/freshness.v2/stream/heartbeat/<iface>`. Own already covers the
owner's put: the key is under its prefix.

**The reference.** `zenctl acl gen` grants it with the binding's other
data keys (`zenkey_fleet::model::acl`). Each owner of a covered interface
serves it, for the fan-in and the `allow` posture's complement. The plans
in `zenkey-fleet/tests/fixtures/acl/` carry it. The walkthrough's
`zenwatch` binding over `*/*` holds
`zk2/*/*/freshness.v2/stream/heartbeat/health.v1`.

**Editorial: `scenarios/state.md` §1.** Its `status` is a state whose
contract uses `freshness.v1`, where it said only a horizon of 60 s. The
reference played it on `health.v1`'s status, which F4 moves onto
`freshness.v2`, off the table. It now plays it on a `freshness.v1`
contract of its own.

**Editorial: `scenarios/presence.md` §5.** Its 100 services put
`freshness.v2` in their tokenless set beside `health.v1`: every `health.v1`
owner now implements `freshness.v2` beside it, an interface token more.
They hold 200 tokens instead of 400, where it said 300.

**Deliberately not changed.**
- **No keyword rule.** §11.1's table states grant shapes, and RULES.md
  lists no row of it.
- **No GET of the heartbeat key.** A re-read is S4's GET of the
  collection (`freshness.v2` §2.5), which Consume already holds.
- **Call and Tool** follow Consume, as before: a tool holds the heartbeat
  of what it binds.

## 0.85 — 2026-11-01: zk2py round 96's findings answered (#978, #981)

zk2py's round 96 read core 0.81 to 0.83, `freshness.v2` 0.1, `link.v1`
0.11 and `link.v2` 0.1 cold. It filed F-442 to F-454, none a blocker.
This version answers the core's. `freshness.v2` 0.2, `link.v1` 0.12,
`link.v2` 0.2, `timing.v1` 0.10 and observer 0.20 answer the rest.

**Corrected: 0.82's entry (F-442).** It said `RULES.md` lists 198 rules.
It listed 207, as its table says.

**Changed: S2 (F-445).** S2 named "a member a `freshness.v2` heartbeat
confirms". Read by its words, a member no heartbeat had vouched for yet,
or since its bit cleared, was none. Its reply then carried no Zenoh
timestamp, and a GET reader read it unobservable.
- S2 now names every member of a state §4.3's table lists under
  `freshness.v2`. Its replies carry its last confirmation, vouched for
  or not: its put's, until a heartbeat vouches.
- That is the table's reading, which `scenarios-v2.md` §3 step 2 needs.
  The reference and zk2py already ran it.
- The sentence over the table says so too.

**Changed: §4.3's table, row 2, and "Minting" (F-446).** A last
confirmation is a Zenoh timestamp the owner mints, as every one of the
table's is.
- The owner mints one at each mutation of such a member, though its put
  carries none. It mints one as it writes each heartbeat.
- That heartbeat's time is the timestamp's instant, to the millisecond.
  A reply carries the later of the two.
- The reference and zk2py already did so. `scenarios-v2.md` §3 now
  checks the reply's instant against the heartbeat H read.

**Changed: §7.5, "The record" (F-444).** The record is what follows a
mutation's seq. A heartbeat and a frame carry a body there, never read as
a record of the resource's type. A heartbeat's is read with its covered
revision's collections. Observer 0.20's §7.3 says what a tool does, and
`envelope/carries.json` reads a heartbeat on its key as `heartbeat`.

**Changed: §9.2, cascade 8 (F-452).** E050 reads the `timing.*` values
as `timing.v1` §2.2 reads a declaration. One value that does not read
makes it invalid, and E050 then reads none of them. The reference read
so, and zk2py read each value alone. `contracts/e050-frame-timing` gains
`frames/unread`: a deadline below its span beside a `timing.period_ms`
of `"x"`, which gives no E050.

**Changed: §9.8, frames (F-451).** A deadband is compared by its field's
place, as the frame form lists it, never by its name.
- So a field renamed with its deadband is the packed rules'
  `field_renamed`, a review, and the frame's tag stays.
- The text meant so. Its row's reason is what an omitted field holds,
  which a rename does not move. And it says each breaking change moves
  the tag, which a rename does not.
- The reference and zk2py compared the canonical `frame` member, keyed
  by name, and read a breaking `deadband_changed`. The reference's
  classifier now places each deadband by the record's field names
  (`compat::field_names`).
- `compat/frame/deadband-field-renamed` is new: review.

**Noted: §7.7's scenarios (F-454).** §7.7's owner and reader MUSTs cite
`scenarios/frames.md`, which does not exist yet. Their tags are forward
citations: #981's K3 writes `frames.md`, with the owners. The tags stay,
and `RULES.md` keeps them. A placeholder file would hold no step that a
runner could run.

**Deliberately not changed.**
- **No rule's role.** `RULES.md` lists 224 rules: 0.83's 223, and
  observer 0.20's one.
- **No fingerprint** of a contract in `examples/zk2/` moves. The
  reference's test contract `beacon.v2` gains `link.v1` and two
  `link.exposure` marks (`freshness.v2` 0.2, F-443), so its own does.

## 0.84 — 2026-11-01: the owner's catalog, in a scenario (#980)

#980's C1c brings the catalog to the runtime and the tools. No rule
changed.

**Changed: §3.3's evidence.** An owner given a catalog MUST state its id
in its descriptor. Its fixtures judge a checker's reading of the member
alone, so the owner's half gains its scenario, `[Sc: presence.md §2]`.

**Changed: `scenarios/presence.md` §2, step 7.** An owner is started
given `examples/zk2/zenoh-modem/catalog.json`, and its descriptor states
the catalog's id. Step 1's owner, given none, states no `catalog`. The
reference runs it in `zenkey/tests/presence.rs`' `s2_the_descriptor`.

## 0.83 — 2026-11-01: frames defined (#981)

Epic #975, zk2c, makes the wire bandwidth-first. Today each reading is a
put of its own, with its own envelope and stamp, and a periodic reading
repeats a time its contract already implies. A **frame** puts several
records of one packed type under one envelope and one time. This version
is #981's K1: it defines the frame and states its owner's and its
reader's rules. Nothing writes one yet: K2 brings the readers, and K3 the
owners, the scenarios and `link.v1`'s rule. 0.80 to 0.82 go to #1023 and
#978's F1 to F3.

**Added: §7.7, frames.**
- **A frame resource** is a plain stream with a `frame` table, no
  parameter, and a packed type with no extension marker. The table holds
  `records` (1 to 256), `step_ms` (exactly when `records` is above 1),
  `jitter_ms` (at most half the step), `keyframe_every` (1 to 65,536) and
  `deadband` (a field's `delta` and `max_records`).
- **The body** is a 42-bit time, record 0's, all ones when unknown. Then
  comes the count, and each record: a full bit, a `when` bit after record
  0, a fixed-width offset when it is not scheduled, and its fields. A
  full record writes every field as §7.6 does. A delta record writes a
  bit per field, then the fields whose bit is set. One pad ends the body.
- **The tag** is §7.6's rule over the frame form: the frame's `records`,
  `step_ms`, `jitter_ms` and deadbands, and the record's layout form.
- **The reading** refuses `tag`, then `length`, `code` and `order` as the
  fields are read, then `length` for a byte after the pad and `pad`.
  `order` is a record that lies before the one before it, a scheduled
  record lying anywhere within its jitter.
- **The owner** gives a frame its record 0's seq and takes one seq a
  record. Its first frame of a key in a run starts full, and a full record
  comes every `keyframe_every`. A delta record includes every changed
  field, and a deadband field once it moves past `delta` and every
  `max_records`. A record is marked scheduled only within its jitter.
- **The reader** holds each field `known`, `within`, `unknown` or
  `absent`. A gap, another run and a rewind turn every field unknown, and
  so does a deadband field past `max_records`. An unknown or absent field
  is never a value, its last value or 0.

**Changed: §7.5.** Form 5, the frame, is defined: a put's payload,
refused as a delete's attachment (`sample_kind`). A frame on a key whose
kind token is not `stream` is refused as `key_kind`, after `sample_kind`.
The parser reads that kind from the key alone, so parsing stays
contract-free.

**Changed: §4.3.** A stream key's seq counts records: a frame of n
records takes n seqs. So a gap in the seqs is a lost record, wherever the
frames' boundaries fell.

**Changed: §9, authoring draft 4.** `frame` is a resource's own field,
legal on a plain stream with no parameter (E046 elsewhere). Its lints are
E047 (the type), E048 (a value), E049 (a deadband's field) and E050, the
timing a frame cannot keep: a deadline below the span, a deadband whose
`max_records` × the frame's interval passes the deadline, and a lifespan.
Cascade 8 orders them. The canonical form gains `frame` on a frame
resource alone, so no other contract's bytes move, and `format` stays
`zk2-contract/draft-1`. §9.8 classifies `frame` toggled, its shape and a
deadband changed as breaking, and `keyframe_every` as review.

**Changed: §0 and §12.** §7.7's rules that name no role are static, and
writing or reading a frame is a static act. Its owner's and reader's
rules are their roles'.

**Fixtures.**
- `frame/layouts.json` and `frame/bodies.json`, with a README. They were
  written by an independent reading of the text, in Python with the
  standard library, checked and never blessed. They include zenoh-modem's
  four link readings in one record type.
- `envelope/vectors.json` gains form 5's cases. `carries.json` gains
  `reads`: a key and a put's payload → plain, its form, or the refusal,
  `key_kind` among them.
- `contracts/` gains `e046-frame-place`, `e047-frame-type`,
  `e048-frame-value`, `e049-frame-deadband`, `e050-frame-timing` and
  `ok-frame`. `compat/frame/` is new.

**Deliberately not changed.**
- **No sample, key or fingerprint** moves. A frame exists only where a
  contract declares one, and no contract in `examples/zk2/` does.
- **The defaults taken.** A delta record is read against the record
  before it, never the last keyframe, so the deadband compares with the
  value last included. `frame` is a core table, since its bits cannot be
  read without it. The offset is fixed width. No heartbeat rides in a
  frame. A deadband is allowed on a counter.
- **Every deadband change is breaking,** narrowing included. The frame
  form carries the deadband, so a reader of the other revision refuses
  the frames by tag. And a narrower reader of a wider writer shows an
  omitted value closer than it is.
- **`observer.md`** is unchanged: how a tool shows a scheduled time and a
  `within` value is K2's.
## 0.82 — 2026-11-01: `freshness.v2` adopts the heartbeat (#978)

0.81 defined §7.5's form 6, the heartbeat, and no rule adopted it. This
version is #978's F3, the flip. A new profile, `freshness.v2` (text 0.1),
says who sends a heartbeat, on which key, how often, and what a reader
concludes. Its owners confirm their state by it, and re-put nothing.
The core takes the parts that are its own: the table of Zenoh
timestamps, S2's replies, the tokenless set and the constrained face.
`link.v1` text 0.11 lets a heartbeat cross. F4 moves health.v1, alarms.v1
and config.v1 onto it, F5 every other contract, and F6 narrows the clock
guard.

**Changed: §4.3's table, row 1, split in two.**
- **A state with a horizon whose contract does not use `freshness.v2`**
  keeps the row as it was: a Zenoh timestamp on each mutation and reply
  (S1, S2), for `freshness.v1`'s GET reader.
- **One whose contract uses `freshness.v2`** carries none on its puts.
  Its replies carry its last confirmation: the later of its last
  mutation's time and the last heartbeat's that vouched for it. A GET
  reader ages a reply from it, as it aged a `freshness.v1` re-put.
- The sentence over the table says so.

**Changed: S2.** The owner's reply of a member a `freshness.v2` heartbeat
confirms MUST carry that member's last confirmation instead of its
mutation's Zenoh timestamp. `[Sc: profiles/freshness/scenarios-v2.md §3]`
joins S2's evidence. `RULES.md` lists 207 rules.

**Added: §4.2, "A heartbeat is no mutation."** Under `freshness.v2` an
owner puts no member again to confirm it, and its heartbeat moves no seq
of its state. A reply represents the member's latest put, stamped with its
last confirmation.

**Changed: §7.5.** The heartbeat's paragraph no longer says that no rule
says who sends one: `freshness.v2` says it.

**Changed: §8.1, the tokenless set.** `freshness.v2` joins `health.v1`
and `alarms.v1` among the interfaces the set SHOULD hold: every owner of
a contract that uses it implements its standard contract.

**Changed: §8.5, liveness across a face.** A heartbeat that crosses is
liveness evidence, one put per covered interface each period, never
downsampled (`link.v1` §2.8, §2.12).

**Added: Appendix B.** A link carries each priority in a transmission
queue of its own (`zenoh-transport`'s `common/pipeline.rs`), so two puts of
different priorities can arrive in the other order. `freshness.v2` §2.5
re-reads only after two divergences for that reason.

**Deliberately not changed.**
- **§7.5's bytes,** its refusals and its fixtures: 0.81's, unchanged.
- **`freshness.v1`**, and the row it keeps. A contract that uses it is
  confirmed by re-puts, as before.
- **The clock guard** ("Ahead") still holds every state write. F6
  narrows it. `freshness.v2` §2.10 says what a heartbeat does meanwhile:
  it vouches for nothing, and its time is unknown.
- **No fingerprint moves.** A contract moves to `freshness.v2` by its
  `uses`, a review-class change (§9.8), in F4 and F5.

## 0.81 — 2026-11-01: the heartbeat defined (#978)

Epic #975, zk2c, makes the wire bandwidth-first. Today `freshness.v1`
confirms a member by putting it again, whole and freshly stamped. #978
replaces those puts with one heartbeat per interface that vouches for
its members by a bit. This version is #978's F1: §7.5 defines form 6,
which 0.72 reserved, and no rule adopts it yet. F3's `freshness.v2`
will name the key, the period and what a reader concludes.

**Added: §7.5, the heartbeat.**
- **The form** is code 6, a put's payload: `CH · run · seq · body`. On a
  delete's attachment it is refused, `sample_kind`, as a mutation is.
- **CH's tag** is the low 4 bits of the last byte of the covered
  revision's fingerprint. A writer MUST write it. A reader compares it
  with the revision it holds, as §7.6's reader compares a type's tag.
- **The run and seq** are the heartbeat key's, counted as any stream
  key's are. So a gap in the seqs is a heartbeat lost.
- **The collections** of a revision are its `state` and `@state`
  resources with a horizon above 0, in the canonical resource order. A
  collection whose template has a parameter is templated, and its
  cardinality bounds its live members.
- **The body** is bits, most significant first, padded once at the end,
  as a packed record is. It holds the owner's time, a map bit for each
  collection, and a section for each bit set.
- **The time** is §7.6's `time` with `ms`, 42 bits from the deployment
  epoch. All ones say the owner's clock is unknown.
- **A section** is the collection's digest, then a vouched bit for a
  member, or for a templated collection its live count and either a
  bitmap or a list of ranks. A writer MUST write the list only where it
  is shorter.
- **The digest** is the XOR, over the live members, of the first 4 bytes
  of the sha256 of the key, a zero byte, the run's width bit, the run
  and the seq. It is 0 with none live. An implementation MUST compute it
  so.
- **Reading a body** refuses it for the first reason that applies, each
  named: `short`, `code` (an unused millisecond, live count, count or
  rank), `trailing`, then `pad`. Every body accepted MUST write back to
  its bytes.

**Changed: §7.5's parse.** It accepts form 6 on a put and reports its
tag, as it reports a mutation's. Five forms stay reserved.

**Fixtures.** `conformance/heartbeat/`, written by an independent reading
of the text (Python, standard library), checked and never blessed:
- `layouts.json`: two revisions' collections, their order, widths and
  horizons, and their fingerprints and tags;
- `bodies.json`: values written to bits and bytes, and bytes read back to
  values or refused, each refusal in its place in the order;
- `digests.json`: members' values and their collections' digests.

`conformance/envelope/vectors.json` reads form 6 on a put, and refuses it
on a delete's attachment. Its reserved-form cases use form 7.

**Deliberately not changed.**
- **No rule adopts the heartbeat.** No owner sends one, and §4.3's table
  is unchanged. `freshness.v1`'s re-puts stand until F3 and F4.
- **No key.** F3's `freshness.v2` declares it as a resource.
- **No section number,** and no fingerprint moves.
- **The digest covers the run.** A member can outlive a run change within
  its instance, and a seq alone would read two runs' values as one.

## 0.80 — 2026-11-01: a writer's integers, and the epoch none states (#979)

zk2py's mend after round 94 read 0.76's §7.6 cold and ran packed records
against the reference. It found two contradictions between the text and
`conformance/packed/vectors.json`, F-434 and F-435, and a bug in the
reference's tools, F-436. This version answers the two.

**Answered, the text taking the vectors' reading.**
- **F-434, a number of magnitude 2^63 or more.** 0.76 put every such
  number out of range, "however it is written". A 64-bit counter's
  domain reaches 2^64 − 1, and the vectors write that count. Integer text
  from −2^63 to 2^64 − 1 is now read as that integer, exactly. Any other
  JSON number is read as a binary64, as before. Given for an `int`,
  `counter` or `time` value, a binary64 of magnitude 2^63 or more is out
  of range, and below it of the wrong type. That is the vectors' rule,
  which the model and zk2py already read. The cut stays at 2^63: a reader
  with no big integers holds integer text past 64 bits as such a double.
  A fixed-point value goes by its code, at any magnitude: no cut applies
  to it.

**Answered, the vectors taking the text's reading.**
- **F-435, a `time` field and no epoch given.** 0.76 says a deployment
  that states no epoch has E = 0, but a write still refused a `time`
  field given none (`epoch`). That write now writes its record under
  E = 0, and a new read reads it back. The writer's `epoch` token is gone. The model's
  codec and the generated code read and write under E = 0 when handed
  none. A `time` read whose instant would pass 64-bit milliseconds under
  its epoch is now refused as `epoch`, where it read as `null`.

**Fixtures.** `vectors.json` gains 2 writes and 1 read. A 64-bit counter
given `1e19`, a binary64 at 2^63 or more, is `range`. A 64-bit `int`
given 2^62 − 1 writes that code, which a binary64 would round to 2^62.
The description says both.

**F-436** is the reference's: `zenctl watch` dropped a packed record its
layout refused, and `zenctl echo` sniffed a one-byte one. Both show it
undecodable with its refusal now (observer §7.3). No text changes.

**Deliberately not changed.**
- **No rule.** The sentences changed state no keyword, and `RULES.md` is
  unchanged.
- **No fingerprint moves,** and no section number.

## 0.79 — 2026-11-01: the deployment catalog (#980)

Epic #975, zk2c, makes the wire bandwidth-first. Its later forms carry a
contract revision as a small index, and a time as seconds since a
deployment epoch. This version is #980's C1a, the catalog that holds
both. No sample changes. 0.76 and 0.77 go to C1b (#1017) and B2 (#1016).
C1c brings the tools and the runtime: `--catalog`,
`ServiceBuilder::catalog`, and the doctor's `catalog-missing`.

**Added: §8.6, the deployment catalog.**
- **The document** is `zk2-catalog/1`, in strict JSON. It holds `format`,
  `epoch`, `entries`, and an optional `lineage`, never empty. Nothing
  else is read, so a later chunk adds dictionaries under a new member.
- **An entry** is an interface id and a fingerprint, at the index of its
  position. A catalog holds at most 1,024, since a 10-bit index carries
  one. An interface appears once per revision.
- **An integer** is digits alone: `-0`, `1.0` and `1e3` are none.
- **The reading** refuses a catalog for the first reason that applies,
  each named, in this order: `json`, `format`, `member`, `epoch`, `entries`, then
  each entry's `member`, `index`, `iface`, `contract` and `duplicate`,
  then `lineage`.
- **The id** is the first 4 bytes of the sha256 of the JCS bytes, as 8
  lowercase hex digits.
- **Succession** is append-only. A successor keeps the epoch and every
  index, and its lineage adds its predecessor's id and count. A checker
  refuses one with `epoch_moved`, `reassigned`, `removed` or `lineage`, in
  that order. A deployment MUST NOT change a catalog in force otherwise.
- **A reader** reads an index or a time through the catalog the owner
  names, or one whose lineage holds its id, below that item's count. It
  MUST refuse an id it cannot so resolve and an index from an owner that
  names none, `unknown_catalog`, and an index past the count,
  `unknown_index`.
- **Provisioning** is by file. A catalog is never fetched, and nothing
  serves it, so §1.1's key forms stay closed. Across a constrained face,
  which catalog an owner writes under is the deployment's word, as its
  bindings are (R7).

**Changed: §3.3, the descriptor's `catalog`.** An owner given a catalog
MUST state its id there, as 8 lowercase hex digits. A checker reads the
member as optional, as it reads `run`: misspelt is D002, and `null` is
D000. That the checker holds the catalog is not checked.

**Changed: §7.6, the deployment epoch.** It is the catalog's in force,
and 0, the Unix epoch, where none is. That agrees with B2's answer to
round 94's F-433 (#1016), a deployment that states no epoch having 0.

**Changed: §0 and §12.** §8.6's rules that name no role are static, as
§7.6's are. Reading a catalog and checking a succession are static acts.
Its deployment's rule and its reader's rule are their roles'.

**Fixtures.** `conformance/catalog/`, written by hand from the text,
checked and never blessed:
- `documents.json`: texts accepted with their ids, and every refusal,
  each in its place in the order;
- `ids.json`: texts whose spacing, member order or escapes differ, each
  with its JCS bytes, their sha256 and its id;
- `succession.json`: chains, each refusal, and a reader's resolution,
  through a successor and past its predecessor's count.

`catalog.schema.json` is new, and `descriptors/` gains `ok-catalog`,
`d002-catalog-case`, `d002-catalog-length` and `d000-catalog-null`.

**Deliberately not changed.**
- **No sample, key or fingerprint** moves.
- **No zk2 epoch.** #980's design memo dated an owner with no catalog
  from 2026-01-01. This version keeps 0, as B2's answer to F-433 does, so
  a catalog whose epoch is 0 dates times as no catalog does.
- **No sixth key form.** Serving a catalog on the bus waits for C5's
  compact descriptor, which carries its id.
- **No dictionaries**, and `observer.md` is unchanged.

## 0.78 — 2026-11-01: keys across a face (#980)

Epic #975, zk2c, makes the wire bandwidth-first. #989 measured today's wire
on zenoh-modem's simulated radio. Its largest miss was a stream put
carrying its whole key as text: 85 B a telemetry put under a far reader's
`zk2/**`, against 35 B under exact keys. This version is #980's C1b. It
adds no mechanism. In zenoh 1.10.1 a put toward the far side can count
only on the prefixes the far side's own subscriptions declared, so the
rule is how a far consumer subscribes. C1a, the deployment catalog, and C1c, the tools
taking it, are later chunks.

**Added: §8.5, "Keys across the face".**
- **The rule.** A consumer across a constrained face SHOULD subscribe to
  each concrete resource it reads by its exact key, and to a template by
  its literal prefix up to the first parameter. It SHOULD NOT use a
  selector wider than what it reads. `[Sc: constrained.md §7]`
- **A template's selector** is its key with each parameter a wildcard,
  and an event's ULID chunk too. Its literal prefix is what zenoh
  declares.
- **Why SHOULDs.** They buy bytes, not correctness: a wide selector still
  delivers every sample.
- **Whom it binds.** The reference's `Consumer::selectors` already
  subscribes so, one selector per bound provider. So the rule binds a
  wildcard binding, and mostly tools, whose half is `observer.md` §7.5.
- **What no subscription shortens:** a reply, which carries its whole key
  through every router.

**Added: Appendix B, "Keys across a face".** Six facts, read in zenoh
1.10.1's source, each with its file and line:
1. a put rides the deepest key expression either end declared on the face
   for a prefix of its key, the far side's before the router's;
2. a session declares its publisher's key, and its subscriber's and its
   queryable's non-wild prefixes, on its own face only;
3. a router declares a prefix toward a face only while it propagates a
   subscriber, a queryable or a token there, and only toward a
   north-bound face or one that asked in an interest;
4. a prefix the router declares invalidates no cached route;
5. a reply always carries its key as text;
6. a lost `DeclareKeyExpr` is never sent again.

Facts 4 and 5 have draft upstream reports, not filed, as r4 decided:
`docs/zk2/upstream/router-prefix-keeps-cached-routes.md` and
`replies-carry-their-key-as-text.md`.

**Added: `scenarios/constrained.md` §7,** run by the reference
(`zenkey/tests/constrained.rs`, `s7_keys_across_the_face`). A far client
of the owner's router, through a byte-counting TCP proxy, subscribes by a
stream's exact key, by a template's literal prefix, then by `zk2/**`.
- **Measured:** 45–46 B a put by exact key, with none of its text; 52 B
  under the template's prefix, carrying `/roll`; 82 B under `zk2/**`. The
  difference is the key's 35 B after `zk2`, and its length's byte.
- **A reply** to the far client's GET carried its whole key, though the
  far client had subscribed to it exactly.

**Deliberately not changed.**
- **No wire and no key form.** Keys stay text, so the catalog shortens no
  key.
- **No MUST,** under §12's constrained modifier or otherwise: a wide
  selector loses no sample.
- **No router setting.** No router setting declares a key expression on
  a face, so `zenctl acl gen --face-policy` has nothing to emit for keys.
- **A lost declaration's repair** stays link ARQ's, and the heartbeat's
  re-subscription, which #988 and #978 bring.
- **§7 runs in process,** one router and a proxy, where #980's design memo
  placed it in #989's lab. A router-declared prefix lost on a lossy link,
  its fourth step, needs that lab, and stays fact 6's measurement.

## 0.77 — 2026-11-01: Appendix B's zenoh defaults labelled as 1.10.1's (#1011)

zenoh-modem builds on a zenoh fork, `zm-1.10.2-r1`, whose
`wait_before_close` defaults to 10 s, its lease. zenoh 1.10.1's is 5 s.
Once zenoh-modem depends on zenkey, zenkey runs on the fork. A readiness
run on 2026-11-01 found the texts' figures to be 1.10.1's. The rules
already read the deployment's `wait_before_close`, so no rule moves.
`observer.md` moves to text 0.17 beside it
([`observer-CHANGELOG.md`](observer-CHANGELOG.md)).

**Changed: Appendix B, "What a path drops, and what a reader sees".**
- **The defaults** are labelled zenoh 1.10.1's: `wait_before_close` 5 s,
  `wait_before_drop` 1 ms, and the 10 s lease of spike S10.
- **Added: another binding's default.** On the fork a 7 s stall falls
  inside both its `wait_before_close` and its lease. Measured there, a
  stuck reader lost none of 1,000 in 3 of 3 runs, and no transport
  closed. With the routers stating 5 s, the stuck reader lost 653 and the
  stopped one 876, each with its transport closed.
- **"Not measured"** names the fork's boundary: a lease below 10 s beside
  its default `wait_before_close`. It stays unmeasured.

**Changed: `scenarios/budget.md` §1.** Its routers state
`wait_before_close`, 5 s, so steps 3 and 4 stall past it on any binding.
Step 3's expectation reads the stated value, and the fork's runs are
recorded. §1's receive threads and §2's spike lease are labelled
1.10.1's. The reference's routers state it too
(`zenkey/tests/budget.rs`).

**Fixtures.** `conformance/budget/lossless.json`'s first stall bound is
labelled 1.10.1's. A case for the fork's defaults is added: 10 s and a
10 s lease give 7.5 s.

**Deliberately not changed.**
- **No rule,** and no other fixture's expectation.
- **The 7 s runs** stay true of zenoh 1.10.1, and stand as measured.
- **The readers' default** stays zenoh 1.10.1's 5 s. A tool's session
  configuration states how long its own pushes wait, never its routers',
  so it cannot stand for the deployment's. A deployment on another
  binding states its own, by zenctl's `--wait-before-close`.
- **`unixsock-dgram`,** the fork's new link, is link.v2's (#988).

## 0.76 — 2026-11-01: round 94's answers on packed records (#979)

#979's B2 builds what 0.75 defined: zenkey-build's packed types, the
runtime's codec, and a tool's decoder. zk2py's round 94 read §7.6 cold
and found eleven points, F-423 to F-433, none a blocker. This version
answers them. Where the vectors already decided, the
text now says what they do; where they did not, the text decides and a
vector or a fixture pins it.

**Answered, the text taking the vectors' reading.**
- **F-423, who writes `out_of_range`.** A value outside the range has no
  code, and an implementation refuses it. The application gives the name
  `out_of_range` instead. An implementation never puts the code in a
  value's place.
- **F-424, a fixed-point value's range.** It is its codes': a value has a
  code when its rounded code is a value's. So a value within half a
  resolution past a bound is written, and a tie above `maximum` only when
  the top code is even.
- **F-425, a writer's input.** A fixed-point string is a JSON number's
  text, RFC 8259 §6: no `+`, no leading zero, no bare point. A new MUST
  NOT refuses an object holding a member its type does not have, or
  missing a field that is not optional, as `unknown` and `missing` did.
  `RULES.md` lists 192 rules.
- **F-430, a counter's domain.** A count is from 0 to 2^64 − 1, written
  modulo 2^width.

**Answered, the text deciding.**
- **F-426, a JSON number.** It is read as the binary64 a JSON reader holds
  for it, by that double's shortest text: every JSON reader can, and the
  vectors' numbers already read so. A value with more digits is given as
  a string. `desired.v1` §2.7 reads a number by its text, because it
  compares documents; a writer computes a code, and its input is a value.
- **F-427, an integer.** In a packed file, an `int`'s bound or a `width`
  is a JSON number with no fraction and no exponent, as §9.1's TOML
  integers are: `5.0` is E038. A writer's `int`, `counter` or `time` value
  is read the same way. A number of magnitude 2^63 or more is outside
  every range however it is written, since a reader without big integers
  holds such integer text as a double.
- **F-428, "a later file".** The JSON Schema files are taken before the
  packed files, each list in its order.
- **F-429, cascade 7.** Nothing in the record of a type whose name is not a
  type name is linted.
- **F-433, the epoch's source.** A deployment states the epoch to its
  writers and readers. One that states none has E = 0, the Unix epoch, so
  a `time` field's 32 bits are Unix seconds. #980's catalog will carry it.
  `observer.md` text 0.16 names the `packed` kind in its §7.3.

**Answered, the index and the glossary.**
- **F-431:** the glossary's "Static rule" names §7.6.
- **F-432:** §7.6's reading rule ends its lead-in with a colon, so
  `RULES.md` shows its list's length.

**The review of B1** (#1012) asked for three cases, now in
`conformance/packed/vectors.json`: a chained marker refused as
`extension`, with a type of three groups beside it; an `int` given `5.0`
(`value`) and `1e30` (`range`); and a 64-bit `int` with a reserved code.
That last type's bounds lie past the canonical domain, so no contract
lists it (E028). Its layout form's JCS writes them as RFC 8785 writes a
double.

**Fixtures.** `vectors.json` gains 2 layouts, 15 writes and 9 reads, from
the independent reading. `contracts/e038-packed-shape` gains a bound
written `5.0` and a misnamed type whose record would be E043, so it pins
F-427 and F-429. `contracts/e024-packed-twice` lists one document under
both kinds, for F-428.

**Deliberately not changed.**
- **No fingerprint moves,** and the canonical form's tag stays
  `zk2-contract/draft-1`.
- **The refusal tokens** stay the vectors' vocabulary, not the text's.
- **No section number.**

## 0.75 — 2026-11-01: the `packed` type kind (#979)

Epic #975, zk2c, makes the wire bandwidth-first. 0.73 put every stream,
state and event record in §7.5's envelope, whose tag was 0 for every
kind. This version is #979's first chunk, B1: a type kind whose record is
bit fields sized from the contract's declared ranges, and which defines
the tag. The runtime's codec and zenkey-build's emitter are B2's. LEB128,
Rice codes, dictionary text, bitmaps, lists and nesting are B3's. The
face lint, "a resource exposed on a constrained face is packed", is
#988's. `observer.md` is unchanged.

**Added: §7.6, packed records.**
- **The schema file** is strict JSON: `types`, each a record of `fields`.
  A field is `int`, `fixed`, `enum`, `bool`, `counter` or `time`, and may
  be optional. The string `"..."` is the extension marker.
- **Widths** come from the declaration: ⌈log₂(codes)⌉ bits, from 1 to 64.
  The sensor record of the zk2c report is 11 + 8 + 13 + 8 = 40 bits, 5
  bytes.
- **Fixed point** is read from decimal strings, in exact decimal
  arithmetic, rounding a tie to the even code. A value read is within
  half a resolution of the value written.
- **Reserved codes** `not_available`, `error` and `out_of_range` take the
  top codes of the width, from all ones down, as J1939 places its two.
- **An enum's escape** is its all-ones code. A reader reads every code it
  does not name as the escape, so values can be added within the width.
- **A counter** is written modulo 2^width. A width below 64 is a declared
  loss, and the text says what a reader loses.
- **Time** is 32 bits of seconds since a deployment epoch, and 10 bits of
  milliseconds with `ms`. The epoch is the writer's and reader's input.
  #980's catalog will carry it.
- **The layout** is the fields in order, most significant bit first, with
  no padding between them. An optional field has a presence bit before
  it, and a marker is one bit, 1 when a field after it is present. One
  pad ends the record, fewer than 8 zero bits.
- **The tag** is the low four bits of the sha256 of the layout form's JCS
  bytes. The form is the root's wire, the fields before the first marker,
  without names. So appending behind a marker, or renaming a field, keeps
  the tag.
- **A reader refuses** a record for its tag, its length, an unused code,
  a marker set with nothing after it, or a pad bit set, in that order.
  Each refusal is named. The text states the residue: a wrong revision
  matches the tag 1 time in 16, and optional fields weaken the length
  check.
- **The JSON reading** a tool shows: integers, a fixed-point value as a
  decimal string, a reserved code as its name, an enum's escape as `null`,
  a time as Unix milliseconds.

**Changed: §7.1, §7.2 and §7.5.**
- **§7.1** lists the `packed` kind and its references, `packed:Name` and
  `packed:stem#Name`. A packed type is the type of a stream, a state or an
  event, never an explicit stream's (E044). It is never an attachment or
  an operation's type either, since none of those carries an envelope.
- **§7.2:** a packed record always travels in an envelope, under
  `zenoh/bytes`. `encoding` on a packed type is ignored, with W103.
- **§7.5:** the `packed` kind defines a tag, and §7.6's reader checks it.
  The envelope's parser still checks it against no type.

**Changed: §9, authoring draft 3.**
- **§9.1:** `[schemas] packed` lists packed files.
- **§9.2:** eight codes, E038 to E045, and cascade 7 for their order.
  E023, E024, E028 and E029 now read packed files too.
- **§9.4:** a packed artifact is read as a JSON Schema one: strict JSON,
  its id the hash of its JCS bytes, its name its stem.
- **§9.5:** `packed` is a schema and type kind. **The format tag stays
  `zk2-contract/draft-1`.** Nothing forced a change. A contract with no
  packed file keeps its bytes, and one with a packed file holds a kind no
  earlier form holds. No fingerprint in `examples/zk2/` or any `.history`
  moved.
- **§9.6 and §9.7:** a bundle carries a packed document as it carries a
  JSON Schema one, and retention compares it by its JCS bytes.
- **§9.8:** packed payloads are classified by their layout. Growth behind
  a marker is compatible. A bound, a resolution, a width, `reserved`,
  `optional` or an enum's order moved is breaking. A rename is review.

**Changed: §0 and §12.** §7.6's rules that name no role are static, as
§7.5's are. Writing or reading a packed record is a static act.

**Fixtures.** `conformance/packed/vectors.json`, written by an
independent reading of the text and never blessed: layouts and tags,
writes, reads, every refusal, fixed-point ties, counters of widths 1, 7,
33 and 64, and a wrong revision refused by its tag and, where the tags
collide, by its length. Lint fixtures for E038 to E045 and E024 under
`conformance/contracts/`, a packed bundle and its tampered twin under
`conformance/bundles/`, and classifier cases under
`conformance/compat/payload/packed/` and `transitive/`.

**Deliberately not changed.** No rule outside §7 and §9 moved, and no
existing fixture's expectation changed. A tool's decoder does not yet
read a packed record: it needs the envelope's tag and the deployment's
epoch, which B2 wires. Scale and offset are not separate members: a
field's offset is its `minimum` and its scale its `resolution`, as a CAN
signal's are, so the declaration cannot state two that disagree.

## 0.74 — 2026-11-01: round 93's answers: the session's stamps, a random run, and the seq that never wraps (#976)

zk2py round 93 (PR #1005) read 0.71 to 0.73 and `observer.md` 0.13 to 0.15
cold. Its findings are F-414 to F-421. This version answers seven of them;
`desired.v1` 0.13 answers F-421
([`profiles/desired/CHANGELOG.md`](profiles/desired/CHANGELOG.md)).
`observer.md` is unchanged.

**§8.2, what an owner sets (F-414, ambiguous).** The MUST NOT read either
as the owner's own act, or as any stamp its session puts on a sample.
- **Now:** a timestamp the owner's session adds is not one the owner
  sets. It is the session's posture, the SHOULD below. So is one the
  owner sets where its session would add one anyway, as the reference
  does on a session that stamps.
- **The rule's scope is reading (a)**, which the reference already met.
  An owner that is its own router breaks the SHOULD, never the MUST NOT.

**§3.3, the descriptor's put (F-415, a gap).** "Carries the owner's
timestamp" was true while every owner's session stamped. It now says the
owner sets one, since an instance key is no data key and §8.2's MUST NOT
does not bind it. The reference stamps each descriptor put from its
session's clock.

**§4.3, the run.**
- **The record (F-416, a gap):** durable before the first sample written
  under each run, where it said the first mutation. A stream sample is
  written under the run too.
- **No reuse (F-417, cannot be met as written):** no owner knows what an
  earlier process drew. A run drawn at random now meets the rule, the
  chance of a repeat accepted.

**The seq that never wraps (F-419, F-420).** §4.3's MUST NOT said "that
seq", which `RULES.md` cut from its noun, and S7's row said "a seq". Both
read as covering a stream key's seq, which wraps. Both now say "its seq
for state and events".

**`scenarios/types.md` §1 (F-418, a gap).** "The owner's writer names
that predefined `Encoding`" said nothing a tester could see. It now says
each record holds the bytes of its type's predefined `Encoding`, which
nothing on the wire names.

**Deliberately not changed.** No MUST, SHOULD or MAY was added or
removed. §8.2's and §4.3's rules keep their keywords; F-414 and F-417
settle their scope. No fixture changed.

## 0.73 — 2026-11-01: state ordered by run and seq, carried in band (#976)

Epic #975, zk2c, replaces the per-put HLC stamp with an owner's run and
sequence number, carried in band. 0.72 defined the envelope that carries
them (§7.5), and adopted it in no rule. This version is #976's flip,
chunk A3: an owner writes the envelope, and its run and seq order a key's
values. A Zenoh timestamp stays only where a profile reads a time from
it. `observer.md` moves to text 0.15 beside it
([`observer-CHANGELOG.md`](observer-CHANGELOG.md)). `health.v1` 0.7,
`timing.v1` 0.8 and `redundancy.v1` 0.9 follow, each editorially.

**Changed: §4.3, retitled "Runs and sequence numbers (S7)".** It was
"Clocks (S7)".
- **Added, a MUST: the in-band stamp.** An owner writes each put on a
  `stream`, `state`, `@state` or `events` key, and each delete of a state
  member, with §7.5's envelope. The sample's `Encoding` is `zenoh/bytes`.
- **`@stream` keeps its wire.** Its frames would be copied into an
  envelope, or out of one, which loses §7.4's zero-copy path. So do
  operations, the descriptor and bundles.
- **The run.** It is an instance's ordering epoch, of 16 or 32 bits. A
  16-bit run is a counter in a record the owner keeps. A 32-bit run is a
  random draw, taken with no record, with a spent counter and by a
  `redundancy.v1` candidate.
- **Added, a MUST NOT: no reuse.** An owner never writes under a run that
  it, or another instance of its service, wrote under before.
- **A new run** is taken by each new instance. Within an instance it is
  taken before the seq would wrap, and MAY be taken at any other time. A
  run that changes within an instance mints no new instance.
- **The seq, for state and events,** is one count per run over every
  state mutation and event occurrence, from 0. **Added, a MUST NOT:** it
  never wraps. Before it would pass 16,777,215, the owner takes a new run
  and puts its descriptor stating it.
- **The seq of a stream key** is its own, and wraps modulo 2^24. **Added,
  a MUST NOT:** an owner never restarts it within a run, even where it
  declares the key's publisher again.
- **Two orders.** A stream key's seqs compare by serial arithmetic over
  24 bits, unordered at exactly 2^23. A state or event key's compare as
  integers.
- **Changed, the consumer rule.** A consumer orders each state key's
  values by seq within one run, and accepts a value under another run. It
  ordered by time within one timestamp id, and accepted another id. A
  value with no envelope is still ordered so, by its Zenoh timestamp.
- **Nothing orders two runs.** A reader compares two runs for equality
  alone.
- **The residual risk,** restated over runs. Inside a seed, a consumer
  and a tool now both hold the reply that arrived last, until the key's
  next value. Where two instances answer, `Latest` keeps the reply with
  the greater Zenoh timestamp, else the last to arrive.
- **Added: the table of Zenoh timestamps kept.** These resources keep one
  beside the in-band stamp, each for a time a profile reads:
  - a state whose contract declares `freshness.ttl_s` above 0;
  - a `desired.v1` desired resource;
  - a state that is a `telemetry.v1` metric resource;
  - a stream that declares a `timing.v1` lifespan;
  - a `health.v1` fault, where its owner sets one;
  - every put of a `redundancy.v1` candidate.
- **Removed, three rules.** The MUST that a session serving state enables
  its HLC. The MUST NOT to stamp at or below the last timestamp issued,
  the catch-up. The MUST to start a new epoch with no source for it.
- **Kept as definitions:** catch-up and a new epoch, which `alarms.v1`,
  `desired.v1` and `redundancy.v1` cite. Minting, the tick and "Ahead"
  stay, for the table's timestamps. A profile that orders them across a
  restart says how, as `desired.v1` §2.11 does.

**Changed: S1–S3 and S7, §4.2.**
- **S1:** every state mutation carries its in-band stamp, a put in its
  envelope and a delete in its attachment. On a resource §4.3's table
  lists, the owner MUST also set a Zenoh timestamp. It said: "a timestamp
  the owner set".
- **S2:** a reply carries the in-band stamp, as the bytes the mutation
  put, and a `reply_del` as the delete's attachment. The owner's reply
  MUST also carry the mutation's Zenoh timestamp, where it carried one.
- **S3:** a `reply_del` carries "the deletion's stamps (S2)", where it
  carried "the deletion's timestamp".
- **S7's row:** "a run is never reused, and a seq never wraps within it".
  It said: "clocks are bounded both ways".
- **A re-put** carries a new seq, and on a table resource a Zenoh
  timestamp minted above the last.
- **The merge** keeps the newer by in-band stamp, by seq within one run.
  Across two runs, a consumer keeps what §4.3's consumer rule accepts. A
  tool keeps the later arrival (observer §4.1).
- **A sample with no envelope** is an `@stream` sample, a foreign key's,
  or one that broke S1. It keeps today's order by Zenoh timestamp, and
  beside an in-band stamp it is unordered. One with neither stamp ranks
  below every stamped one.
- **"Observing S1"** is rewritten. An in-band stamp is the owner's. A
  tester checks the Zenoh timestamps through a router that stamps nothing
  and one that stamps.

**Changed: §1.5, §2.5, §3.3, §4.1, §4.4, §7.2, §7.5, §8.2, §8.5, §12.**
- **§1.5.** An owner mints a new instance id "whenever its counters
  reset". The clause "or its state's ordering restarts (§4.3)" goes. A new
  instance writes under a new run. The SHOULD of a new session is now for
  the table's Zenoh timestamps.
- **§2.5.** An owner's advanced publisher always numbers its samples:
  zenoh-ext refuses a cache with neither a number nor an HLC.
  `miss_detection_ms` adds the heartbeat. Without it, a subscriber still
  detects a gap between two samples, but not a lost last one.
- **§3.3, `run`.** Added, a MUST: an owner states its run, in lowercase
  hexadecimal, 4 digits or 8, and puts its descriptor again before it
  writes under a new one. A checker reads `run` as optional. D002 gains
  "`run` is not 4 or 8 lowercase hex digits". `descriptor.schema.json`
  gains an optional string `run`, with no pattern, so a bad run is D002
  and not D000.
- **§4.1** gains four facts. A router stamps only puts. A given timestamp
  is sent, on a session without timestamping too. Timestamping is on by
  default for a router and off for a peer and a client. `Latest` keeps
  the last to arrive among unstamped replies.
- **§4.4.** An archive keeps a put's bytes, its envelope included.
  "Older" is by seq within one run. A put of another run is recorded, the
  residual risk as an archive meets it.
- **§7.2.** The predefined-`Encoding` MUST excepts a sample that carries
  §7.5's envelope, which is `zenoh/bytes`.
- **§7.5.** "No rule adopts it yet" becomes "§4.3 adopts it".
- **§8.2, "Session posture".** Added, a MUST NOT: an owner sets no Zenoh
  timestamp on a put or delete of a data key, except on a resource §4.3's
  table lists.
  - Added, a SHOULD: its session runs with timestamping disabled. A
    `redundancy.v1` candidate is the exception.
  - Added, a SHOULD: a deployment runs a router that forwards puts onto a
    constrained face with timestamping disabled. Such a router runs no
    storage manager, and is no clock guard's reference.
- **§8.5** points to it.
- **§12.** The constrained table's "Clock (S7)" row goes. §4.3 asks no
  HLC of any owner, and "Ahead" reads as at full.

**Added: Appendix B's facts.** Each is read in zenoh 1.10.1's source:
- a router stamps only a `PushBody::Put` (`dispatcher/pubsub.rs`);
- timestamping's defaults (`zenoh-config`'s `defaults.rs`);
- a session with an HLC stamps puts and deletes, and a given timestamp is
  sent, a reply's included (`api/session.rs`, `api/queryable.rs`);
- `Latest` keeps the last unstamped reply to arrive (`api/session.rs`);
- an advanced publisher's cache with neither numbering nor an HLC is
  refused (zenoh-ext's `advanced_publisher.rs`);
- SourceInfo costs 21 to 25 bytes (zenoh-codec's `zenoh/mod.rs`);
- the storage manager refuses to start without timestamping.

**Decided here, where the design left it open.**
- **A run within an instance MAY change at other times.** The runtime
  bounds the stream keys whose seqs it keeps, and takes a new run past
  the bound. "Only before its seq would wrap" would forbid that.
- **A stream key's seq is a MUST NOT.** The design wrote it as a fact. It
  has a scenario, §13, so it is stated as a rule.
- **An `@stream` envelope's seqs are serial,** should a reader meet one.
  An `@stream` key is a stream key, and the order follows the kind.
- **The descriptor fixtures are six,** where the design named two. One
  file cannot hold two values of `run`, so `d002-run-length` and
  `d002-run-case` are two. `ok-run-wide` pins 8 digits, and
  `d000-run-type` and `d000-run-null` a number and `null`.

**Why.** The per-put HLC stamp was 26 bytes on every mutation, and a
timestamp orders badly across a restart. A run names the restart in
band, and a seq orders within it, in 6 bytes, 8 with a 32-bit run. The
catch-up existed to keep a restart's stamps above the last. A new run
makes that moot, since nothing orders two runs.

**The evidence.**
- **`conformance/seed/inband.json`,** new, hand-written and never
  blessed: 22 order pairs and 16 cases. They cover plain and serial
  order, the 2^23 tie, two runs, two widths of one value, a Zenoh
  timestamp beside an in-band stamp, and a tool's and a consumer's merge.
  Checked by `zenkey-model/tests/conformance.rs`'s `seed_inband`.
- **`conformance/seed/merge.json`** is kept. Its description now says its
  stamps are Zenoh timestamps, on samples with no envelope.
- **`conformance/descriptors/`** gains `ok-run`, `ok-run-wide`,
  `d002-run-length`, `d002-run-case`, `d000-run-type` and
  `d000-run-null`.
- **`scenarios/state.md`** is rewritten for runs: §1 through a router that
  stamps nothing and one that stamps, §2, §4, §7 the runs, §9 an archive
  across two runs, §10 by seq, and a new §13, a stream key's seq wrapping.
- **`scenarios/types.md` §1** expects `zenoh/bytes` on each sample, which
  carries the envelope, and its record encoded as its type says.
- Appendix C indexes them, Appendix E describes `inband.json`, and
  `conformance/README.md` lists it.

**Deliberately not changed.**
- **S4's `Latest`.** It stays until a later version answers a GET without
  it.
- **The clock guard.** "Ahead" keeps its SHOULDs and its MUST to stop
  writing state, re-puts included.
- **No profile rule.** `freshness.v1`, `desired.v1`, `alarms.v1`,
  `telemetry.v1`, `config.v1` and `arbitration.v1` cite S1, S2, catch-up
  and a new epoch, which still resolve. The three profiles that cited the
  HLC rule or S7's id follow editorially.
- **`observer.md` §7.3,** which already reads the envelope first.
- **The envelope's bytes,** §7.5's layouts, forms and refusals.

**The index.** [`RULES.md`](RULES.md) lists 182 rules, 18 citing none,
7 of them MUSTs. The two removed MUSTs, the catch-up and the new epoch,
cited none. The glossary gains "Run", "Seq", "In-band stamp" and "Zenoh
timestamp", and "Stamp" goes: 56 terms.

**The figures.** This text's mean goes from 16.23 to 16.17 words, with
no sentence over 50 and no tag. `scenarios/state.md` goes from 15.32 to
14.18. `spec/.prose-baseline.json` is lowered to them.

## 0.72 — 2026-10-31: the zk2c envelope defined, and no rule adopts it yet (#976)

Epic #975, zk2c, replaces the per-put HLC stamp with an owner's run and
sequence number, carried in-band. Its plan orders the change as define,
then expand, then contract. This version is the first step, chunk A1 of
#976. It adds §7.5, the bytes of the zk2c envelope. No rule adopts it, so
no owner writes one and no consumer has to read one. Nothing on the wire
changes. `observer.md` keeps text 0.13, written against 0.71: none of its
rules moved.

**Added: §7.5, the zk2c envelope.**
- **CH, the header byte.** The form is in bits 7–5, the run width in bit
  4, and the tag in bits 3–0. So CH is the form's code × 32, plus the
  width bit × 16, plus the tag. The worked byte is `0x1b`.
- **Two forms defined.** A mutation, code 0, is a put's payload: `CH · run
  · seq · record`. A delete, code 1, is a delete's attachment: `CH · run ·
  seq`.
- **Six forms reserved,** each named in words, since the core's text names
  no issue. The issues that will define them:
  - 2, value, and 3, error: #980, beside its error envelope;
  - 4, event: #980, whose event keys are built from the run and the seq;
  - 5, frame: #981;
  - 6, heartbeat: #978;
  - 7, snapshot: #977.
- **The run** is 16 or 32 bits, as CH's width bit says, and **the seq** 24
  bits. Both are big-endian. What a run names, and how a seq counts, are
  left to #976's flip.
- **The record** is every byte after the seq. A sample carrying an
  envelope has the Encoding `zenoh/bytes`.
- **Sizes.** A mutation is 6 bytes over its record, 8 with a 32-bit run.
  A delete's attachment is 6 or 8 bytes.
- **Why the payload.** Zenoh gives a sample one attachment, and three
  users hold it already: `telemetry.v1`'s Epoch, a contract's declared
  `attachment`, and an archive's replies. A delete has no payload, so its
  envelope is its attachment.
- **Parsing.** An implementation refuses for the first of six reasons, in
  a stated order, each with a token: `short`, `form`, `sample_kind`, `tag`,
  `short` again, and `trailing`. Every envelope it accepts writes back to
  the same bytes.

**Added: Appendix B's facts on size.** §7.5 compares the envelope with
them.
- **A timestamp is 26 bytes:** a 9-byte varint time, the id's length and
  a 16-byte zid, read in zenoh-codec's `core/timestamp.rs`. The wire
  baseline measured the same in a put
  (`docs/zk2/measurements/wire-baseline/`, "W1 on RF", finding 3).
- **An Encoding:** `zenoh/bytes` is left out, and a predefined one is 1
  byte (`zenoh/put.rs`, `core/encoding.rs`).
- **An attachment** costs 2 bytes over its own (`common/extension.rs`).

**Decided here, where the plan left it open.**
- **A delete's tag is 0, and a parser refuses any other (`tag`).** A
  delete carries no record, so no type kind gives it a tag. A tag that is
  not 0 marks an attachment that is not a delete's envelope. Refusing such
  an attachment is why a delete keeps CH.
- **No form is unknown.** The plan asked a reader to refuse a reserved or
  unknown form. Three bits give eight codes, and each names a form. So the
  rule refuses a reserved form.
- **The order of the refusals.** Each fixture expects one token, so the
  text says which refusal is reported first. It is the order a parser
  meets them in: CH, its form, the sample's kind, a delete's tag, the
  stamp's length, then a delete's trailing bytes.
- **A delete keeps CH,** 6 bytes where the redesign report's §4.4 has 5.
  CH states the run's width, and lets a reader refuse a foreign
  attachment.

**The class: static.** The refusals bind whoever parses an envelope: a
consumer, a tool, an archive, or an owner reading back its own keys.
- **Why static.** An envelope is parsed without the contract, as a key is
  (§1.1). §1's rules are static for that reason. So §12's sentence listing
  the static sections names §7.5 beside §1 and §9, and §0's list follows.
  "Parsing or writing an envelope" joins the acts §12 says a static rule
  governs.
- **Why not a reader's rule.** `observer.md` §0's reader reads presence,
  state or the admin space, and concludes from it. A consumer parsing a
  stream's sample is not one, and would be left unbound.
- **A rule of §7.5 that names a role** stays that role's, as in §1 and §9.
  Both of its rules name none. [`RULES.md`](RULES.md) lists them under
  implementation: 173 rules, 36 of them static.
- **The glossary** gains "zk2c envelope", and its "Static rule" names
  §7.5. `scripts/gen-rules-index.py`'s header for the index says the same.

**The evidence.** `conformance/envelope/vectors.json` holds 14 header
bytes and 45 cases, each defined form at each run width among them.
- **Written by hand** from the text, as `seed/` and `budget/` were. A
  throwaway reader written from the text alone agreed with every case.
- **Checked** by `zenkey-model/tests/conformance.rs`'s `envelope_vectors`,
  through the new `zenkey_model::wire`.
- **Indexed** in Appendix C, described in Appendix E, and listed in
  `conformance/README.md`.

**Deliberately not changed.**
- **No rule adopts the envelope.** §4's stamps, S1 to S7, §4.3's clock and
  §7.2's Encoding rule stand. #976's flip makes the rules use it.
- **No wire.** The runtime, the fleet and the tools neither write nor read
  an envelope.
- **A mutation's tag** is reported, never checked against a type: the
  parse holds no contract. #979's `packed` kind is the first to define a
  tag.
- **`observer.md` §7.3's decode order** gains no step until a rule adopts
  the envelope.
- **An archive's reply attachment** stays as §4.4 says. Where it meets a
  delete's envelope is for #976's flip and #980's archive attachment.

**The figures.** This text's mean goes from 16.36 to 16.23 words, with no
sentence over 50 and no tag. `RULES.md` goes from 12.33 to 12.19.
`spec/.prose-baseline.json` is lowered to them.

## 0.71 — 2026-10-31: a read on a token's own session can answer that token, not always (#992)

The reference's test of observer §3.8's note failed about one run in
seven (#992). Its read on the token's own session came back complete and
empty. So the fact Appendix B stated was too strong. This version
restates it, and changes no rule. `observer.md` moves to text 0.13 beside
it ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)), and
`redundancy.v1` to text 0.8.

**Why the read can miss it,** read in zenoh 1.10.1's source.
- **The session asks its router first.** `Face::interest`
  (`dispatcher/interests.rs`) sends the GET's interest to the router.
  Only then does the local hat answer with the session's own tokens. That
  answer is queued, and `Face::send_interest` (`dispatcher/face.rs`)
  hands it to the session once it drops its lock.
- **The router answers at ingress.** Its access control drops the
  interest and sends the final reply at once (`net/primitives/demux.rs`,
  `DeMux::handle_message`).
- **The final reply ends the GET.** `WeakSession::send_declare`
  (`api/session.rs`) removes the query at `DeclareFinal`. A token
  answered after that finds no query, and the read never holds it.
- **So it is a race.** The session's own answer wins it unless its
  thread is held up for the router's round trip. Busy cores make that
  more likely, as the figures show.

**Changed: Appendix B.**
- **The fact.** The session's own tokens can be in a refused GET. A final
  reply that arrives first ends the GET without them. The files above
  are cited.
- **The measurement.** The holder's read was always complete, holding
  its token or nothing. Another session's was complete and empty every
  time. Over 40 runs of 20 reads, the holder's read held its token in
  799 of 800 on an idle host. It held it in 733 of 800 with two busy
  loops on the test's two cores.
- **§8.1's pointer** names observer §3.8's part by its new name, "A read
  on a token's own session can answer that token itself".

**The reference.**
- **`zenkey/tests/presence.rs`:** the test is now
  `a_refused_read_on_a_tokens_own_session_can_return_it`. Each of its 20
  reads is complete. The holder's holds nothing but its token, and the
  other session's nothing at all. It counts the reads that held the
  token, and fails only when none did.
- **`zenkey/tests/profile_redundancy.rs`:** `s5_an_unreadable_claim_set`
  read the claim's own session once and asserted the claim. It now reads
  five times. Each read is complete and holds nothing but the claim, and
  one at least holds it.

**Deliberately not changed.**
- **No rule.** The rule resting on the fact stands. A candidate reads on
  a session that holds neither its claim nor a liveliness subscriber
  (`redundancy.v1` §2.5 step 1). A read that can find the claim whatever
  the bus holds fails that check as surely as one that always does.
- **The 0.40 entry,** which recorded five reads of five.

## 0.70 — 2026-10-31: round 92's answers: §4.3's seed reworded, `state.md` §7's premise, and the index's header (#926)

zk2py round 92 (PR #973) read 0.69 and `observer.md` 0.11 cold. Its
findings are F-406 to F-413. This version answers F-408, F-410, F-411 and
F-413 (#926's fifth and last part, epic #921 Track B). `observer.md` moves
to text 0.12 beside it ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)),
for F-406, F-407, F-409 and F-412. No rule of this text changed.

**§4.3, inside a seed (F-410, hard to read).** "The risk lasts the GET"
read as how long the step back lasts, which is until the key's next value.
"The two times" named nothing before it.
- **Now:** the bullet opens with a run-in label. An old epoch's value can
  arrive after the new epoch's for as long as the GET is open, not only in
  transit. So a consumer holds the reply's value, whether its time or the
  live samples' is later. It holds it until the key's next value.
- **The finding's rewrite,** with "the reply's value" for "the value of
  the instance that answered". The reply is that instance's, and the
  shorter words keep this text's mean at its baseline.
- **The same rule,** with no keyword, and the same `[Sc: state.md §7]`.

**`scenarios/state.md` §7 step 2.**
- **Its premise (F-408, a gap).** A clock 5 s behind stamps rev 12 below
  rev 10 only while rev 12 is written within 5 s of rev 10. The step
  bounded neither the restart nor the GET held open. So a slow run made
  its "the tool keeps rev 10" wrong. zk2py measured one: a GET held 25 s
  put rev 12 20.5 s after rev 10, and the tool kept rev 12.
- **Now:** "Its late joiners" and "Inside the seed" each say "Rev 11 and
  rev 12 come within 5 s of rev 10".
- **The reference meets it.**
  - `s7_a_late_joiner_across_a_new_epoch` already asserted rev 12's time
    below rev 10's.
  - `s7_a_new_epoch_inside_a_late_joiners_seed` asserted rev 11's alone.
    With the clock behind, it now asserts rev 12's too, before the tool's
    outcome. A run past the premise then fails on the premise.
  - Both passed 10 runs of 10, each run of the two under 2 s.
  - The fleet's `s7_a_tools_late_joiner_keeps_the_merge_after_its_seed`
    stamps rev 11 and rev 12 by hand, 5 s below rev 10, so it meets the
    premise by construction.
- **"Both times" (F-411, hard to read).** It had two antecedents, and
  "under the old id" read as rev 11's too. Now: "The consumer accepts rev
  11, then the reply, which carries the old id. In both runs it then holds
  rev 10, until rev 12, which it accepts."

**`RULES.md`'s header (F-413),** from `scripts/gen-rules-index.py`. "So
does a verb the sentence omits" was an ellipsis, which put the verb after
the pronoun. It now reads "A verb the sentence leaves out is shown in
brackets. They sit where it is left out." That is the finding's rewrite in
two sentences, which keeps the file's mean under its baseline. The rows are
unchanged: 171 rules and 71 rule ids.

**How the rules were diffed.** Every sentence holding MUST, MUST NOT,
SHOULD, SHOULD NOT, MAY, REQUIRED or RECOMMENDED was extracted before and
after, keyed by section, and diffed.
- **This text:** 158 before and after, all unchanged.
- **Without a keyword:** §4.3's bullet (F-410) and the header moved. No
  other sentence did.
- **`scenarios/state.md`:** §7 step 2's two premises (F-408) and F-411's
  two sentences moved, and no other.

**The figures.** This text's mean stays at 16.37 words, with no sentence
over 50 and no tag. `RULES.md` went from 12.38 to 12.33 and
`scenarios/state.md` from 15.34 to 15.32. `spec/.prose-baseline.json` is
lowered to them.

**Deliberately not changed.**
- **S7's two consumer MUSTs** and §4.3's residual risk, which F-410's
  bullet only rewords.
- **The 0.69 entry.**

## 0.69 — 2026-10-31: round 91's answers: a consumer inside its seed, §0's static rules, and five rewrites (#926)

zk2py round 91 (PR #971) read 0.68's §0, §2.4, §2.5, §4.2, §4.3, §7.1,
§8.4 and §12, `observer.md` 0.10's §4.1 and §7.3, [`RULES.md`](RULES.md)
and the glossary cold. Its findings are F-393 to F-405. This version
answers them (#926's fourth part, epic #921 Track B). `observer.md` moves
to text 0.11 beside it ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)),
for F-397 and F-398.

**The reference, read first.** F-393 asks what a consumer holds when a
new epoch starts inside its seed. The reference answers so:
- **The runtime's GET returns at its end.** `zenkey::consumer::Consumer::get`
  asks `Latest`, which delivers at the GET's end (§4.1), and returns every
  reply once the GET has ended. An application that subscribes first
  hands `zenkey::state::ValueOrder` the replies after the samples its
  subscription heard during the GET.
- **`ValueOrder` accepts a value under another id**, whatever its time.
  So a consumer holds the id of the instance that answered, until the
  key's next value.
- **`desired.v1`'s target**, the runtime's one seeding consumer, sends
  each reply to the task that judges its samples once its GET has ended.
  It judges both in arrival order.
- **Neither buffers the live samples**, and neither dates a reply at its
  GET's ask.
- **The fleet's seeded subscriptions** merge by the owner's stamp, so the
  order of arrival does not move what a tool keeps.

That is the finding's fix (b). Its fix (a) would move the other case the
other way: a consumer would keep an old value in transit over the new
epoch's reply.

**Said: inside a seed (F-393, a gap).** §4.3's residual risk for a late
joiner gains a bullet. Inside a seed the risk lasts the GET. `Latest`
delivers every reply after the samples heard during the GET, so a
consumer holds the id of the instance that answered, whatever the two
times, until the key's next value. Where two instances answer, it
receives only the reply `Latest` kept.
- **This corrects 0.68's "What moves".** It named one case. There are
  two, each inside a seed:
  - **the old instance answers, and the new one puts during the GET.** A
    GET can stay open after its owner answered, on a selector over several
    owners. With the new clock ahead, 0.67 kept the new epoch's put, and
    0.68 keeps the old epoch's reply until the new epoch's next value.
    With the new clock behind, both keep the reply;
  - **the new instance answers, while an old value is in transit.** 0.68
    keeps the new epoch's reply. With the new clock behind, 0.67 kept the
    old value. This is the case 0.68's entry named.
- **No rule changed.** S7's two consumer MUSTs read so already. The text
  held the case as residual risk, which it called a value "still in
  transit". It now says the risk lasts the GET.
- **The evidence** is `scenarios/state.md` §7 step 2's new "Inside the
  seed". A second queryable, not `complete`, holds the late joiners' GET
  open after the owner answered it. The owner restarts with no record and
  a fresh zid, and writes rev 11, heard live. The consumer holds rev 10,
  the reply, until rev 12. The tool keeps the later time.
- **The reference runs it** in `zenkey/tests/state.rs`,
  `s7_a_new_epoch_inside_a_late_joiners_seed`, with the new clock 5 s
  behind and on the host's clock. It passed 20 runs of 20.
- **What moves:** no verdict. zk2py's consumer keeps the reply, as round
  91 ran it live.

**§0, the static rules (F-395, a conflict).** §0 said "They are §1's,
§9's", and §12 that a rule of those sections that names a role is that
role's. §0 now says "the rules of §1 and §9 that name no role". §12 and
`RULES.md` read so already, so nothing moves.

**Wording, no rule changed.**
- **§4.2's merge (F-401).** Its MUST is three sentences, each obligation
  with its MUST. A late joiner merges per key, whichever path brought each
  sample. It keeps the newer by the owner's stamp. Across two timestamp
  ids, a consumer instead keeps what §4.3's consumer rule accepts. Each
  cites the old sentence's `state.md` §10, and §7 beside it, whose step 2
  runs a consumer across two ids.
- **§4.2, two ids (F-402):** "Across them a consumer and a tool order
  differently (below)."
- **§4.2, a consumer's merge (F-403):** "So a consumer has no instant at
  which its merge ends: §4.3's rule orders every value the consumer
  receives."
- **§4.3, a late joiner (F-404):** "Across two ids, a consumer holds a
  value under the id of the last value it received". That is the
  finding's reading, in place of its rewrite, "the id that arrived last":
  an id does not arrive.
- **§8.4, the retriever (F-396).** Step 1 says "the retrieving session"
  and "a caller or tool". So does the MUST's reason. An attempt ends "at
  the timeout the caller or tool gave it".

**`RULES.md` (F-394, F-400, F-405),** from `scripts/gen-rules-index.py`.
- **S7's MUST to accept another id (F-394)** shows §4.3's MAY after it,
  "*Except:* A profile MAY order a consumer's values more strictly", from
  `EXCEPTED_BY`.
- **The header (F-400).** A MAY "is listed beside a rule it excepts. A
  row's MAY is in the rule ids." A bracket gives a pronoun's noun, and
  "So does a verb the sentence omits". The rows are unchanged.
- **The header (F-405):** "A rule of those sections, §1 and §9 included,
  that names a role is listed under that role."
- **The self-test** gains a MAY under a run-in label, in a list item
  below the rule it excepts. The entry shows it without the label.
- **The counts.** 169 rules before, 171 after: F-401's two new sentences.
  By role: owner 56 and 56; consumer 13 and 15; caller 13 and 13;
  deployment 15 and 15; observer 52 and 53, 24 of them a reader's both
  times; implementation 34 and 34. There are 71 rule ids before and
  after. 20 rules cite none before and after, 9 of them MUSTs.

**`spec/README.md`'s glossary (F-399).**
- **Epoch** names §4.3's two sources of the last stamp, its own record and
  an archive on its own side. With neither, §4.3 requires a new instance
  whose session has a fresh, unpinned zid.
- **Static rule:** "A rule of any of those sections, §1 and §9 included,
  that names a role is that role's".

**How the rules were diffed.** Every sentence holding MUST, MUST NOT,
SHOULD, SHOULD NOT, MAY, REQUIRED or RECOMMENDED was extracted before and
after, keyed by section, and diffed.
- **This text:** 156 before, 158 after; 154 unchanged.
  - **Rewritten:** §4.2's merge MUST (F-401), and §8.4's "Consolidation
    `None` is a MUST", whose keyword is a noun (F-396).
  - **Only after:** the merge's two new sentences (F-401).
- **Without a keyword:** §0 (F-395), §4.2's two (F-402, F-403), §4.3's
  late joiner and its new bullet (F-404, F-393), §8.4's step 1 and its
  attempt (F-396), Appendix C's row for `scenarios/state.md` and the
  header moved. No other sentence did.
- **Two scenarios moved.** `scenarios/state.md` §7 step 2 gains its step
  inside the seed, and its line on the reference names the test.
  `scenarios/types.md` §2 says which `Encoding` its `{` sample carries,
  for `observer.md`'s F-397.

**The figures.** This text's mean went from 16.39 words to 16.37, with no
sentence over 50 and no tag. `spec/README.md` stays at 12.09, `RULES.md`
went from 12.39 to 12.38, `scenarios/state.md` from 15.35 to 15.34 and
`scenarios/types.md` from 13.38 to 12.79. `spec/.prose-baseline.json` is
lowered to them.

**Deliberately not changed.**
- **S7's rules and §4.2's,** but F-401's split.
- **`desired.v1`.** Its §2.6 orders more strictly, by §4.3's MAY, and
  reads true against this version.
- **F-365's MUSTs** are #965's, as before.
- **The 0.68 entry,** which this one corrects.

## 0.68 — 2026-10-31: round 90's answers: a late joiner across two ids, S7's new id, a tool's retrieval, and 0.67 corrected (#926)

zk2py round 90 (PR #969) read 0.67's §0, §1.3, §2.2, §2.4, S7, §11.2, §12
and Appendix B, `observer.md` 0.9, [`RULES.md`](RULES.md) and the glossary
cold. Its findings are F-379 to F-392. This version answers them (#926's
third part, epic #921 Track B). `observer.md` moves to text 0.10 beside it
([`observer-CHANGELOG.md`](observer-CHANGELOG.md)), for F-379 and the
tool's half of F-382.

**The reference, read first.** F-382 and F-383 ask what a late joiner does
after its seed. The reference answers so:
- **The runtime has no consumer late joiner of its own.**
  `zenkey::consumer::Consumer` subscribes and GETs apart.
  `zenkey::state::ValueOrder`, S7's consumer rule, orders what an
  application hands it from the first value on. The walkthrough's executor
  hands it every GET's answer (`zenkey/tests/walkthrough.rs`, `w4_3`).
- **The runtime's one seeding consumer** is `desired.v1`'s target. It
  judges each reply and each sample in arrival order by its §2.6 order:
  S7's rule, and the ids it remembers. It merges no seed by stamp.
- **`ValueOrder` is per key.** It accepts a value under an id other than
  its held value's, so an old epoch's late value steps the key back.
- **The fleet's tools merge by stamp.** `seed_subscribe` and the alarms
  and telemetry books do so for their whole life. `Monitor::watch_seeded`
  dropped its merge at its boundary, which #926 fixed (below).

**Changed: five rules, each with its reason.**
- **§4.2 and §4.3, a late joiner across two ids (F-382).** §4.2's merge
  had no end, and S7's "after its seed" no instant.
  - **Now:** a late joiner keeps the newer by the owner's stamp, which is
    S7's order within one id. Across two ids, a consumer orders by S7 from
    its first value on, its seed's replies included. It keeps a value under
    an id other than its held value's. A tool keeps the merge for as long
    as it follows (`observer.md` §4.1).
  - **So a consumer's merge has no end to state.** S7 orders every value
    it receives, and within one id the two orders are one. A tool's ends
    when it stops following.
  - **This corrects 0.67.** Its S7 sub-bullet said "a late joiner's seed
    merges as §4.2 says". Its entry said the reference merges so. That is
    true of a tool and false of a consumer: the runtime's consumers order
    by S7 throughout. The error was made in #926's second part, from its
    reading of the reference for F-368, which read the fleet's tools and
    not the runtime's consumers. The sub-bullet is rewritten, and 0.67's
    entry points here.
  - **What moves:** after a new epoch on a clock behind, inside a seed, a
    consumer kept the later time under 0.67, the old epoch's. Now it keeps
    the value that arrived last. The runtime meets 0.68 unchanged. zk2py's round-90 late joiner, which
    turns to S7 at its GET's final reply, does not, inside a seed.
  - **The tool's half moved the reference.** `Monitor::watch_seeded`
    dropped its merge at the boundary, so live samples after it were
    ordered by nothing. It now keeps the merge for the watch's life,
    bounded at the monitor's `max_keys` and counting what the bound forgot.
    `seed_subscribe`'s merge is bounded the same way.
  - **The evidence** is `scenarios/state.md` §7 step 2's late joiners. A
    consumer and a tool seed rev 10. The owner starts a new epoch 5 s
    behind, and writes rev 11 and rev 12. The consumer accepts both, and
    the tool keeps rev 10. The reference runs it in `zenkey/tests/state.rs`
    and `zenkey-fleet/tests/seeding.rs`.
  - **`seed/merge.json`** says that across two ids it is a tool's merge,
    in its description and its two-ids case. No expectation moved.
- **§4.3, S7's consumer rule (F-383).** "An owner's values" is "each
  key's values". "The first value under a new id" is "a value under an id
  other than the one its held value carries".
  - **Why:** `ValueOrder` keeps one entry per key, and compares a value's
    id with the held value's. That is the finding's reading (a).
  - **The residual risk** says what it is. An old epoch's value that
    arrives after the new epoch's first is accepted, and the key steps
    back until the new epoch's next value.
  - **A profile MAY order more strictly.** A `desired.v1` target refuses
    an older version of an id it remembers, whichever id it holds. The
    MUST to accept another id would forbid it without this sentence.
    `desired.v1` §2.6 says two ids are the case the merge leaves to core
    §4.3, which now reads true, so `desired.v1` does not move.
  - **What moves:** a consumer that read "a new id" as one never seen
    (reading (b)). The reference does not move.
- **§2.4, `reliability` (F-380, its fix (a)).** "One that cannot set it"
  read two ways.
  - **Now:** an owner that opts into it (§0) sets it. One that does not,
    or whose binding offers no such API, MAY publish reliable. §0's "only
    stable Zenoh API in the core" stands.
  - **Why:** reading (b) asked an unstable API of every owner whose
    binding offers one, against §0.
  - **What moves:** an owner on stable API alone meets §2.4 now, as it
    did under reading (a). The reference opts in, and sets it.
- **§8.4, two MUSTs name a tool too (F-387).** "A caller MUST set
  consolidation `None`" and "A caller MUST NOT depend on the encoding" say
  "a caller or tool", as the procedure's own MUST does.
  - **The roles that retrieve.** The reference retrieves through one
    function, `zenkey::retrieval::fetch_bundle`. The fleet's contract
    store retrieves through it for every tool, and the runtime's §6 check
    through it. No owner or consumer of the runtime retrieves: its
    contracts are compiled in, or handed to it.
  - **What moves:** the observer class gains the two MUSTs. zk2py's tools
    meet both.

**Wording, no rule changed.**
- **§2.5, the places an unstable API is opted into (F-381).** `history` is
  "one of the places", not "the one place". The others are an owner's
  `reliability` (§2.4), and a reader's links, replier id and transport
  events (`observer.md` §3.5, §4.2, §5.2). Those are every place either
  text names an unstable API, but §5.1's replier id, which the core does
  not use.
- **§0, the implementation role (F-389):** the finding's rewrite. The
  list that says which rules are static comes first, and names §12's
  others: those naming their lint code, and §3.3's checker.
- **§12, "these sections" (F-390):** the finding's rewrite, "§1 and §9
  included".
- **§2.4's last sentence (F-391):** "so an owner that publishes reliable
  moves none of them".
- **§7.1's pointer (F-379):** "What a tool that shows or judges a payload
  decodes", as `observer.md` §7.3's label now says.

**Evidence (F-385).** No rule's words moved.
- **§4.3's SHOULD NOT and the drift SHOULD** cite `scenarios/state.md` §7.
  Its step 3 runs an owner 2 s ahead that holds a router-stamped
  heartbeat, detects the drift and stops writing state.
- **§1.5's tag** follows its MUST now. Its first SHOULD cites
  `scenarios/state.md` §7, whose step 2 runs a new instance in a new
  session, its stamps' id changed. Its second cites
  `profiles/telemetry/scenarios.md` §8, a counter crossing a face with
  its epoch in-band.

**`RULES.md` (F-384, F-385, F-386),** from `scripts/gen-rules-index.py`.
- **S2's nouns (F-384).** "It" shows the owner, and "them" what its state
  queryables cover. An entry may now give an object's noun beside its
  subject's.
- **The header follows the script (F-385).** A list item under a rule
  that states none gives the rule its tags, when it has none of its own.
  §4.4's alignment MUST shows `state.md` §5 so. The header now says it.
- **§2.4's MAY (F-386)** follows the MUST it excepts, after *Except:*,
  from a table, `EXCEPTED_BY`. A key or a MAY that matches no sentence
  fails the script.
  - **Why shown, and not pointed to:** a stream-only owner reads its path
    in the index alone. A pointer would send it to the text for the one
    sentence that changes what the MUST asks of it. Showing the text's
    own sentence keeps "never reworded" true.
- **The self-test** gains a case for each: an entry with two nouns, an
  excepting MAY, and a list item's tags given to a rule with none and not
  to one with its own.
- **The counts.** 169 rules before and after. By role: owner 56 and 56;
  consumer 13 and 13; caller 13 and 13; deployment 15 and 15; observer 50
  and 52, 24 of them a reader's both times; implementation 34 and 34. The
  two §8.4 MUSTs are the observer's two. There are 71 rule ids before and
  after.
- **Rules citing none:** 23 before, 20 after. Of the MUSTs, 11 and 9: S7's
  two consumer MUSTs, which #965 lists, cite `scenarios/state.md` §7 now.
  The drift SHOULD is the third.

**`spec/README.md`'s glossary (F-388),** eight definitions.
- **The finding's seven:** epoch, complete read, seed, history, envelope,
  NotAsked and static rule each say what their sections say. Epoch's new
  session is §1.5's SHOULD, and §4.3's MUST without a record. A complete
  read's session without a liveliness subscriber is §3.7's SHOULD. A seed
  is a presence reader's too. History has a liveliness subscriber's sense.
- **Late joiner** follows this version's §4.2: across two ids, a
  consumer keeps what S7 accepts, and a tool keeps the merge.

**0.67's "moves no verdict" (F-392).** It held under F-378's reading (b),
which 0.67 adopts. Under its reading (a), which zk2py took in round 89, an
implementation's verdicts on the static rules it does not govern move to
not applicable. None of zk2py's moves. 0.67's entry points here.

**How the rules were diffed.** Every sentence holding MUST, MUST NOT,
SHOULD, SHOULD NOT, MAY, REQUIRED or RECOMMENDED was extracted before and
after, keyed by section, and diffed.
- **This text:** 155 before, 156 after; 149 unchanged.
  - The six rewritten are §2.4's MAY (F-380), §4.2's merge (F-382), §4.3's
    two consumer MUSTs (F-383) and §8.4's two (F-387).
  - The one only after is §4.3's MAY for a profile (F-383).
- **Without a keyword:** §4.2's two new bullets and its "within one id",
  §4.3's residual risk (F-382, F-383), §2.5 (F-381), §0 (F-389), §12
  (F-390), §2.4's last sentence (F-391), §7.1's pointer (F-379),
  Appendix C's two rows and the header moved. No other sentence did.
- **One scenario moved:** `scenarios/state.md` §7 step 2 gains its late
  joiners, and the section a line naming its reference tests.

**The figures.** This text's mean went from 16.4 words to 16.39, with no
sentence over 50 and no tag. `spec/README.md` went from 12.43 to 12.1,
`RULES.md` from 12.69 to 12.39 and `scenarios/state.md` from 15.54 to
15.35. `spec/.prose-baseline.json` is lowered to them.

**Deliberately not changed.**
- **`desired.v1`.** Its §2.6 reads true against this version.
- **F-365's MUSTs** are #965's, as before.
- **zk2py's late joiner** is round 91's: `impl/python/` is zk2py's own.

## 0.67 — 2026-10-31: round 89's answers: the classes said exactly, three rules changed, two restated, and the glossary corrected (#926)

zk2py round 89 (PR #967) read 0.66's §0 and §12, `observer.md` 0.8's §0,
[`RULES.md`](RULES.md) and `spec/README.md`'s glossary cold. It claimed the
owner, consumer, caller and observer classes, and walked `RULES.md` entry
by entry. Its findings are F-358 to F-378. This version answers them
(#926's second part, epic #921 Track B). `observer.md` moves to text 0.9
beside it ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)), for F-370
and F-376.

**Changed: three rules, each with its reason.**
- **§2.4, a publisher's `reliability` (F-369).** "The fields map
  one-to-one onto Zenoh's stable QoS" was false of one field.
  - **Now:** three fields, `congestion`, `priority` and `express`, map
    onto stable QoS. `reliability` is unstable API in zenoh 1.10.1, which
    an owner sets through §0's opt-in. One that cannot set it MAY publish
    reliable, zenoh's default. The MUST to publish with the contract's QoS
    stands, with that one exception.
  - **Why:** in Rust, `PublisherBuilder::reliability` and
    `PublicationBuilder::reliability` exist only under zenoh's `unstable`
    feature, and every put without it goes `Reliable`. This was read from
    zenoh 1.10.1's API, not measured. zk2py measured zenoh-python 1.10.1:
    `Reliability` is unstable there too, and `Session.put` takes none. An
    owner on stable API alone broke the MUST for every `best_effort`
    resource. The reference builds zenoh with `unstable` (the workspace's
    `Cargo.toml`) and sets it on every publisher and every event's put, so
    it meets the rule unchanged.
  - **No verdict moves.** A tool's readings rest on the declared QoS
    (`observer.md` §5.1), and a reliable sample is dropped only where a
    best-effort one would be (Appendix B).
  - **Appendix B** gains both facts: the Rust API's, read from it, under
    the facts relied on, and zenoh-python's, measured by zk2py, under one
    binding's facts.
- **§4.3, S7's consumer rule and a late joiner's seed (F-368).** S7's
  consumer rule accepts the first value under a new id, though its time
  be lower. §4.2's merge keeps the later time across ids. The two
  disagreed after a new epoch on a clock behind, inside a seed.
  - **Decided for the merge,** as the reference has it: `zenkey_model::seed`,
    the fleet's seeded subscription and the `seed` fixtures merge by stamp,
    and so does zk2py's late joiner. S7 gains, under its residual risk: a
    late joiner's seed merges as §4.2 says, and the consumer rule orders
    what a consumer receives after its seed. Across two ids within one
    seed, the value kept may be either epoch's, which is §4.3's residual
    risk, as §4.2 already says of an old value arriving after a new one.
  - **The evidence** is `seed/merge.json`'s case "two ids for one key (an
    owner's new epoch inside the seed)", the new id's time behind, which
    was there already. No fixture moved.
  - **What moves:** the consumer rule no longer governs a seed. No
    implementation moves: the reference and zk2py merge so already. 0.68
    corrects this: true of a tool, not of a consumer.
- **§1.3, the guard (F-374).** "Or any selector without a verbatim chunk
  at position 5" is "or any selector without a verbatim chunk".
  - **Why:** by the old letter, `zk2/*/*/@zk/**` and `zk2/@zk/contract/**`
    were ambient, and a GET on either reaches control keys, so the guard
    was false of them. `grammar.md` §1 step 3 reads the instance token
    through `zk2/g/*/@zk/**`.
  - **The reference** decides no kind by position.
    `zenkey_model::grammar::blind_spots` reads what a selector reaches by
    zenoh's intersection, and finds `@zk` reached by `zk2/*/*/@zk/**`.
    zk2py's `live.blind_spots` does the same.
  - **The text that moved** is §1.3. The glossary already said "a
    selector with no verbatim chunk", and now adds what it never reaches.

**Restated, no rule changed (F-363).** RFC 2119 gives RECOMMENDED and
SHOULD one meaning, and §0 declares only five keywords.
- **§11.2:** "This is RECOMMENDED where the router can afford the
  enumeration" is "A deployment SHOULD run `deny` where the router can
  afford the enumeration".
- **§2.2:** "It MAY appear only as the last segment" is "A rest parameter
  MUST NOT appear except as the last segment (E010)". A MAY with "only" is
  a restriction, which E010 checks (`e010-template`). The index now lists
  both.

**§12 and §0, said exactly (F-358, F-359, F-360, F-362, F-377, F-378).**
- **Full is a level (F-358, its fix (a)).** "Full is every class" read as
  a claim of all five. Full is now the level of a class claimed without
  the constrained modifier. The union of the five classes is every rule
  of both texts. An implementation at the full level meets the rules of
  the classes it claims.
- **A static section's role (F-359).** "A rule of these sections that
  names a role is that role's", which the index already did. §3.3's rule
  for a descriptor checker is static too, as the index listed it.
- **How a static rule binds (F-360, F-378's fix (b)).** A static rule
  binds an implementation where it does what the rule governs: parsing or
  building a key, slugging a value, linting a contract, building or
  verifying a bundle, checking a history, classifying a revision.
  - One on what a contract states binds it through the contracts it
    writes and the lints it runs, as §2.4's two SHOULDs, which no lint
    checks.
  - §9.8's publication rules bind whoever publishes a revision: its CI,
    and the person who accepts it. The finding's "a deployment's process"
    is not used, since a deployment is a role of §0 with another meaning.
  - §0's implementation role says "where it does what they govern", and
    §12's stream-only owner meets the static rules on what it does.
  - **This narrows a class's cost and moves no verdict.** A stream-only
    owner's path held the whole of §9 by default. It now holds the static
    rules on what it does, such as building its keys. A rule binds what it
    governs either way, so no implementation's verdict on any rule moves.
    0.68 says under which reading that holds.
- **Rules without a keyword (F-362).** §0 and §12 say `RULES.md` lists the
  rules stated with MUST, MUST NOT, SHOULD or SHOULD NOT. A class also
  holds the rules its texts state without one, such as `observer.md` §1,
  §2, §5 and §8. None gains a keyword.
- **§12's Profiles (F-377), the finding's rewrite.** "A profile's rules
  name the roles they bind, in core §0's words, as each profile's §0 says.
  So a profile's class holds the profile's rules for each role the
  implementation plays." "Full included" is "at either level".

**`RULES.md` (F-361, F-364, F-366),** from `scripts/gen-rules-index.py`.
- **Every role a subject names (F-361).** A late joiner is a consumer or a
  tool (§4.2), so its two MUSTs are under consumer and observer. "Every
  instance" (§8.1) and "every holder" (§8.4) are any role a service plays:
  owner, consumer, caller and observer. An id binds the roles of every rule
  it is the id of, so S7's row binds "owner, consumer". No other subject
  names two roles the index missed.
- **Evidence (F-364).**
  - A tag that closes a list cites each rule of the list that cites none:
    the last paragraph of a list item, for its rules; a paragraph of
    evidence alone at the top level, for the rules since the paragraph or
    heading before the list.
  - A tag right after a rule's sentence is its own, so §10's `uses` MUST
    shows `e020-annotation` alone, not seven tags.
  - A rule's id is the code that checks it: "(E024)", "is E024", or the
    code its list item says each failure below is. §9.4's file part is
    E032, not E024.
  - Rules citing none: 45 before, 23 after. Of the MUSTs, 22 before and 11
    after. The eleven are F-365's thirteen less §11.2's two generator
    MUSTs, which the list's closing `[Sc: security.md §2]` cites. F-365's
    list goes to #965, as a comment extending its eleven.
- **What an entry shows (F-366).** A pronoun an entry opens with, or its
  rule's subject is, shows its noun in brackets: "It [a consumer] MUST
  accept …". The script fails on one with no noun given. Five of the
  finding's object pronouns are given too. A lead-in to a list ends with
  its length, "(2 items)", or a table's, "(12 rows)". No blank is left
  where a tag was. Otherwise an entry is the text's sentence, never
  reworded.
- **The self-test** gains a case for each, and checks seven entries' shown
  sentences.
- **The counts.** 167 rules before, 169 after, the two restated rules
  added. By role: owner 56 and 56; consumer 12 and 13; caller 11 and 13;
  deployment 14 and 15; observer 46 and 50, 24 of them a reader's both
  times; implementation 33 and 34. There are 71 rule ids before and
  after.

**`spec/README.md`'s glossary (F-371 to F-375).**
- **Complete read (F-371)** now says all of observer §3: the routers'
  final reply with no error reply, before the interests timeout, a link
  held throughout, no liveliness subscriber, and, for a reader with a
  watch session, a round trip standing. It covers what §3.9 says. A reader
  built from the old one read absence from a cut-off read, which §3.5
  forbids.
- **Presence (F-372)** is the liveliness tokens, and a descriptor says
  what an instance implements.
- **Eleven definitions (F-373)** say what their sections say: late
  joiner, re-mint, epoch, member, bundle, revision, round trip, stamp,
  face, class and instance.
- **Ambient selector (F-374)** adds what it never reaches.
- **Sixteen terms added (F-375), reader first:** reader, static rule,
  expose (and active), possibly incomplete, interests timeout, move,
  seed, history, envelope, holder, address, plain chunk, verbatim chunk,
  Established, NotAsked and Unobservable. The glossary holds 52 terms.

**0.66's counts (F-367).** Its editorial heading says nineteen rules, not
eighteen, and its counts say 24 of the 46 are a reader's, not 26. These
are counts, not history.

**How the rules were diffed.** Every sentence holding MUST, MUST NOT,
SHOULD, SHOULD NOT, MAY, REQUIRED or RECOMMENDED was extracted before and
after, keyed by section, and diffed with the tool of #935's third part.
- **This text:** 152 before, 155 after; 150 unchanged.
  - The two rewritten are F-363's restatements.
  - Of the three only after, one is §2.4's MAY (F-369). The other two are
    §0's and §12's sentences naming the keywords (F-362), which state no
    rule.
- **Without a keyword:** §1.3's guard (F-374) and S7's two sentences
  (F-368) moved. §12's and §0's other sentences, Appendix B's facts and
  the header moved too. No other sentence did.
- **No fixture or scenario moved.**

**The figures.** This text's mean went from 16.41 words to 16.4, with no
sentence over 50 and no tag. `spec/README.md` stays at 12.43 and
`RULES.md` went from 13.0 to 12.69. `spec/.prose-baseline.json` is
lowered to them.

**Deliberately not changed.**
- **No keyword, condition or scope** but those above, and no section
  number or anchor.
- **The classes.** No rule moved between classes. The index lists more
  rules under consumer, caller and observer (F-361), whose subjects named
  those roles already.
- **`scenarios/types.md` §3** still checks the three stable fields. A
  reader cannot read a sample's reliability on stable API either.
- **`desired.v1` §2.6's own order** for a target stands. A profile's rules
  are its class's, and that text orders a target's versions itself.
- **F-365's thirteen MUSTs** are #965's.

## 0.66 — 2026-10-31: conformance classes by role, and a generated rule index (#926)

§12 had two levels. Full met every rule, and constrained was full with
relaxations. A team that publishes one stream read that it must meet every
rule, and could not find the rules that bind it short of reading both
texts. Yet §0 already makes every rule name the role it binds. This version
claims conformance by role (#926, epic #921 Track B, after #925 and #935).
It is the review's F3, taken further. `observer.md` moves to text 0.8
beside it ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)), written
against this version.

**Changed: §12, conformance classes.** Its title is "Conformance classes",
its number unchanged.
- **One class per role of §0:** owner, consumer, caller and deployment,
  and observer for the tool role. The observer class is named for
  `observer.md`, which holds most of its rules, and the role keeps §0's
  word.
- **A class** holds its role's rules in this text and in `observer.md`,
  and the static rules. §12 lists them: §1's and §9's, and those on what a
  contract states in §2.2, §2.4, §2.5, §2.6, §3.1, §7.1 and §10. A rule
  elsewhere that names the lint code checking it (§9.2) is static too, as
  §5.1's request type is (W102). The rules of those sections that name no
  role are on what a contract states. They are §2.2's templates, §2.4's
  QoS, §2.5's history, §2.6's retention, §3.1's `resources`, §7.1's
  `json:` names and §10's `uses`. A rule there that names a role is that
  role's.
- **A reader's rules,** which `observer.md` §0 extends to any participant
  that reads presence, state or the admin space and concludes from it,
  belong to the class of the role that participant plays.
- **Claiming.** An implementation claims one class for each role it plays.
  A rule that binds two roles is in both classes. A service that only
  publishes a stream claims the owner class alone: the owner rules and the
  static rules.
- **Full** is every class. A rule binds only the role it names, so full
  holds what the full level held: every rule of this text, and every rule
  of `observer.md` that binds a role the implementation plays. Full is the
  union of the classes, and holds no rule a class does not.
- **Constrained** is a modifier on a class, with its table kept. The table's
  descriptor row now names its role (below).
- **Profiles** stay opt-in, one class each (§10). A service claims a
  profile's class by listing it in its descriptor's `profiles`, and a tool
  by answering its questions (its §5). A profile's rules name their roles
  by core §0's words already, as the template's §0 asks, so no profile's
  text moves. No class of this text holds a profile's rules.
- **§0's pointer.** After the roles: "Conformance is claimed by role
  (§12), and `RULES.md` lists the rules of each role's class." §0's
  implementation role now names the static rules as §12 does: §1's, §9's,
  and those §12 lists on what a contract states.

**Added: [`RULES.md`](RULES.md), generated.**
- **What it lists.** Every sentence of this text and `observer.md` that
  states a rule with MUST, MUST NOT, SHOULD or SHOULD NOT. Each is listed
  under the role it binds, then by section (number and title, linked), with
  its rule ids and its evidence. A table of the rule ids follows: R1–R7,
  S1–S7, O1–O7, D000–D012 and the E and W codes, each with the role its row
  binds.
- **The counts.** 167 rules: 56 bind an owner, 12 a consumer, 11 a caller,
  14 a deployment, 46 the tool role or a reader (24 of them a reader's),
  and 33 every implementation. A rule that binds two roles is counted in
  each. There are 71 rule ids.
- **The script,** `scripts/gen-rules-index.py`, uses the Python standard
  library alone, like `check-spec-prose.py`, whose reading of blocks and
  sentences it shares. It reads a rule's role from its subject, by §0's
  role words and their plain synonyms (an owner, the owner's, an archive, a
  reader), and fails naming the line of a rule whose role it cannot read.
  Its table of exceptions is empty.
- **Where a subject names no role,** it reads only what the sentence
  shows, and prefers failing to guessing:
  - a passive's agent ("by the owner");
  - a run-in role label ("**Owner:**"), for the sentence it opens alone;
  - a pronoun's antecedent, in the same paragraph or list item alone;
  - a static rule, by §12's list of sections, which it reads from §12's
    sentence "The static rules are …", or by a lint code.
  A section's title is no role, and a pronoun with no antecedent in its
  paragraph is unread, never static. `--how` prints how each rule's role
  was read. 113 were read from their subject, 17 by a label, 13 by a
  pronoun and 2 by a passive's agent. 22 are static: 21 by §12's sections,
  and 1 by its lint code.
- **A reader's rules** are listed once, under observer, each marked
  *reader*. The owner, consumer and caller sections each open with a
  pointer to them, `observer.md` §3.3, §3.5, §3.6, §3.7 and §3.9, as §12
  places them.
- **The checks.** `--check` fails when `RULES.md` is stale, and
  `--self-test` reads a fixture text with known rules and roles
  (`scripts/fixtures/rules-index/`). CI runs both in the fmt job and on
  the Docs lane, and `just ci` runs them too.
- **The minimum path.** A stream-only owner's is the index filtered to
  owner and implementation. `RULES.md`'s header says so, and §12 and
  `spec/README.md` link it.

**Editorial: nineteen rules that name their role, no rule changed.** The
index reads each rule's role from its subject. Where a subject named no
role, the sentence now names it, its keyword, condition and scope kept:
- **§1.5:** "A counter that crosses a face where neither is visible SHOULD
  carry its epoch" is "An owner's counter that crosses …".
- **§1.5:** "It SHOULD do so in a new session", a list item under the
  owner's MUST, is "The owner SHOULD do so in a new session".
- **§2.4:** "**State and events** SHOULD keep `reliable` and `block`" is
  "**A contract's state and events** SHOULD keep …", the contract that
  declares their QoS.
- **§3.2, R7:** "A binding MUST NOT require presence" is "**Consumer:** a
  binding MUST NOT require presence", labelled as R6 is.
- **§3.2:** "A runtime MUST resolve a provider whose system position is
  `self.system`" is "A consumer's runtime MUST resolve …": a provider is a
  binding's, and a binding is the consumer's (§0).
- **§3.3, `cardinality`:** "It MUST NOT raise it" is "The owner's
  descriptor MUST NOT raise it".
- **§3.3, size:** "A descriptor SHOULD stay within 1 KB" is "An owner's
  descriptor SHOULD stay within 1 KB", and the MUST after it, "it MUST fit
  one fragment", reads its role from it.
- **§4.3, ahead:** "It SHOULD detect drift" and "it MUST stop writing
  state", list items under the owner's SHOULD NOT, are "The owner SHOULD
  detect drift" and "the owner MUST stop writing state".
- **§4.4:** "**Its backend MUST NOT accept a put older than a delete it
  holds.**" is "**An archive's backend MUST NOT accept …**".
- **§5.1:** "A request type SHOULD NOT repeat a template parameter" names
  the lint that checks it, "(W102)", which makes it a static rule.
- **§5.2:** "**The reply's `Encoding`** MUST say which" is "**The
  `Encoding` of the owner's reply** MUST say which".
- **§5.2:** "A detail that does not fit its envelope … MUST NOT be sent" is
  "… MUST NOT be sent by an owner".
- **§7.1:** "The name MUST be unique across the listed files" names the
  lint that checks it, "(E024)", which makes it a static rule the index can
  read.
- **§8.5:** "**A batch SHOULD take at most a third of the lease to cross
  the face.**" is "**A deployment's batch SHOULD take …**".
- **§8.5:** "**`@stream` keys SHOULD be denied across the face**" is "**A
  deployment SHOULD deny `@stream` keys across the face**".
- **§8.5:** "So the far side's principal MUST be granted
  `declare_queryable`" is "So a deployment MUST grant the far side's
  principal `declare_queryable`".
- **§11.3:** "Under `allow`, an operation that must not run for everyone
  MUST be `fanout = "forbidden"`" is "For a deployment under `allow`, …":
  the section's title named the deployment, and the sentence did not.
- **§12's table:** the descriptor row, "MUST fit one fragment", is "An
  owner's descriptor MUST fit one fragment".

**`spec/README.md`.**
- **A glossary** at its top: 36 terms, each in one or two sentences and
  linked to the section that defines it.
  - **The issue's 23:** system, service, interface, instance, epoch, member,
    kind, explicit, resource, template, cardinality, descriptor, contract,
    bundle, fingerprint, revision, binding, role, tokenless, standby,
    archive, watch session and complete read.
  - **13 the index's sentences lean on:** ambient selector, requirement,
    provider, token, presence, re-mint, stamp, late joiner, tombstone
    window, face, round trip, profile and class.
- **A row for `RULES.md`** in the table of what is here.
- **Two tags out of the table.** The glossary's heading puts the table
  under the prose check's count of tags. So "(#925)" goes from
  `observer.md`'s row, and "Seeded by `zenkey-model` (#608), completed by
  #607." from `conformance/`'s.

**How "no rule changed" was checked**, with the tool of #935's third
part.
- **The method.** Every sentence holding MUST, MUST NOT, SHOULD, SHOULD NOT,
  MAY, REQUIRED or RECOMMENDED was extracted before and after, keyed by
  section, and the two sets diffed. Both hold 152. 133 are unchanged, and
  the other 19 are the nineteen above, read pair by pair. Each adds its
  role's name to its subject, or §5.1's and §7.1's lint codes, and keeps
  its keyword, condition and scope.
- **Every sentence** was diffed too. The others that moved are §12's new
  text, §0's pointer and the header's version. No fixture moved, and no
  scenario.

**The figures.** This text's mean went from 16.47 words to 16.41, with no
sentence over 50 words and no tag. `spec/README.md`'s went from 14.5 to
12.43, and `RULES.md` starts at 13.0, with none over 50 and no tag.
`spec/.prose-baseline.json` is lowered to them, and records `RULES.md`.

**Deliberately not changed.**
- **No rule.** No keyword, condition or scope moved, and no section number.
  §12's anchor moved with its title, and nothing linked it.
- **What conforms.** Full is the union of the classes, so what conformed at
  the full level conforms to every class, and what conformed at the
  constrained level conforms to every class at it.
- **The roles and their words.** §0 still names six, the tool among them.
  The observer class takes its name from `observer.md`, not from a new
  role.
- **Every profile's text.** A profile's §0 takes its roles from core §0, so
  its rules already name the roles they bind.
- **Appendix C.** Its `constrained.md` row still covers §12.

## 0.65 — 2026-10-31: editorial: round 88's F-354 to F-357 rewritten, no rule changed (#935)

zk2py round 88 (#609) read 0.64 cold and found that it changed no rule.
It filed four hard-to-read sentences in the core's scenarios and the
profiles' index, each rewritten as the finding proposed.
- **`scenarios/presence.md` §10:**
  - **F-354, Expected 6:** "It reads again at once and makes no read"
    contradicted itself. It now says the reader owes a read at once and
    makes none: while its watch session is cut off it asks no round trip
    and makes no read, though its reading session holds its link.
  - **F-355, step 10:** "stand in" had no object. A reader whose reads do
    not run on its caller's call has no call to drop, and its own waits
    "stand in for the dropped calls".
  - **F-356, step 6:** "has run out under it" now names the 300 ms
    interests timeout, and "How many is the reader's own" now reads "How
    many that is depends on the reader".
- **F-357, `profiles/README.md`'s `desired.v1` item:** "Nor did a stamp's
  id that is never 0, which is its own §2.4's" left out its verb. It now
  says the rule needed no core change either, being `desired.v1`'s own, in
  its §2.4. The index's rows move with `desired.v1` 0.11, `redundancy.v1`
  0.7, `timing.v1` 0.7 and `arbitration.v1` 0.5.

**Deliberately not changed:** no rule, no step, no Expected outcome; no
section number or anchor. `observer.md` keeps text 0.7, written against
0.63.

## 0.64 — 2026-10-30: editorial: the core's scenarios and the profiles' index without inline history, no rule changed (#935)

The core's scenarios, the profiles' index and the compatibility
fixtures' README still carried their history inline, as the core's
rules did before 0.60. A step or an Expected line named the version that
made it and the finding that caused it, as in "(0.42, F-229)" or
"(observer.md §3.2, text 0.3, F-293)". The scenarios are the core's
evidence, and the index and the process sit beside the core's texts with
no version of their own, so this version holds the change. It is #935's
fifth and last part (epic #921 Track B), beside the texts of
`redundancy.v1`, `timing.v1` and `arbitration.v1`. `observer.md` keeps
text 0.7, written against 0.63: none of its rules moved.

**Editorial: the scenarios, no rule changed.** Each file's tags are
gone, a reason a tag carried stays in words, and every sentence over 50
words is split, its words kept.
- **`presence.md`:**
  - §7 to §10's headings lose their core versions; nothing links their
    anchors, and their numbers stay;
  - §1, §2, §4, §6 to §10's Measured notes lose "(#609)", "(F-68)",
    "(0.37)", "(0.38)", "(0.41, #851)" and the like. "Before #882" is
    "Before its round trip and read ran on tasks of their own", and
    "alarms.v1 0.4 first measured" is "alarms.v1's reader first
    measured";
  - §6 step 3's "(0.8 read `zk2/**` here, … F-75, fixed in 0.9.)" now
    says why: "(Not `zk2/**`, which by core §1.3's guard selects no
    control token, so the "no token" below could never fail.)";
  - §10's steps 5, 6 and 10 and Expected 4 keep their parenthesised
    reasons as sentences of their own, step 7 is a list of its three
    watch sessions, and Expected 8 is split at its semicolon;
  - its thirteen sentences over 50 words are split: §4's two Measured
    notes, step 10's reader loop, and the rest in §10, by step and at
    their semicolons.
- **`security.md`:** §1's labels lose "(0.8)" and "(0.27)", and "Added in
  0.8, after S14" is "Not among spike S14's checks". §2 cites core §11.2
  alone. §3 loses its version tags, and Expected 3's account of what 0.12
  wrote goes, the sentence before it stating the rule. §4's heading
  loses "0.50". "0.15's admin read" is "a wider admin read", as core
  §11.1 says it, and "0.11's storages selector" is named by its key. Its
  Measured note, one sentence of 74 words, is four.
- **`state.md`:** §10 to §12's headings lose "0.26", "0.27" and "0.48,
  0.50, 0.51", and §1's label, §7 step 3 and §12's Expected 3 their
  tags. §1's Measured note says "by the second implementation" for
  "(#609)", and is split at its semicolon. "0.11's second selector" is
  "A wider storages selector", its key unchanged.
- **`budget.md`:** the opening names "lost no delivery" without "0.25's".
  §1 loses "(0.27)" four times, and Expected 3 loses "correcting 0.25's
  …". Its Measured note of 2026-10-11, 76 words, is a list of steps 3 and
  4, and "(#753)" goes.
- **`operations.md`:** §4's label loses "(0.8)", and §5 step 2 and §8 step
  6 their observer tags. §8 step 3's "(core 0.39; …)" cites core §3.3.
  Step 6, 57 words, is two sentences. "Steps 4 and 5 are new in core 0.7:
  …" is "A check that compares tokens only would report steps 4 and 5
  both."
- **`grammar.md`**, step 5 and Expected 5; **`bindings.md`**, §5's and
  §6's headings, which nothing links; **`types.md`**, a label;
  **`retrieval.md`**, two Measured notes' "(#609)".
- **`README.md`:** the table loses its versions, "Since core 0.58" goes,
  and "their automated runner comes with the runtime (#610 onward)" is
  "the reference runtime's tests run them".

**Editorial: the profiles' index and process, no rule changed.** The
index's README has no version of its own, so its line is here.
- **"A profile that needs the core to change"** said which core version
  each profile needed, "`hostid.v1` needed 0.19, so that …", in one
  paragraph with a sentence of 62 words. It is now a list, one item per
  profile, of what each needed, in the same words. The versions are this
  changelog's, which the bullet now points to.
- **Tags elsewhere:** "(core §10, 0.19)", "(core §9.7, 0.23)" and "(core
  §10 point 1, 0.35)" cite the sections alone, in the template, the
  process and the layout. "The tiers #613 still plans" is "the tiers
  still planned".
- **The index rows** move with this part's texts: `redundancy.v1` 0.6,
  `timing.v1` 0.6, `arbitration.v1` 0.4, and, for zk2py round 87,
  `alarms.v1` 0.10, `telemetry.v1` 0.7, `desired.v1` 0.10 and `config.v1`
  0.8.

**Editorial: the fixtures' READMEs.**
- **`conformance/compat/README.md`:** "The protobuf cases added by
  amendment 0.5 (…) were not measured with buf" is "These protobuf cases
  were not measured with buf: …", the same seven.
- **`conformance/README.md`:** its table's `budget/` row cites §2.7 and
  `observer.md` §5 without "0.24" and "since 0.58", and loses "0.27" and
  "0.25". The `seed/` row loses "0.27", and the opening "(#609)". The
  check counted none of them: the table sits above the file's first
  `## ` heading.

**The check.** `scripts/check-spec-prose.py` read a section number such
as `§0.2,` as a version tag. Its version pattern now skips one after
`§`. No text's count moved: the one such number before a comma,
`config.v1`'s, was reworded by its text 0.6.

**How "no rule changed" was checked**, with the tool of #935's third
part.
- **The method.** Every sentence holding MUST, MUST NOT, SHOULD, SHOULD
  NOT, MAY, REQUIRED or RECOMMENDED was extracted before and after, keyed
  by section, and the two sets diffed. The scenarios hold almost none:
  `operations.md` has two, both unchanged, and the profiles' README one,
  unchanged. So every sentence and table row was diffed too, Expected
  lines among them, and each rewrite read beside its old text.
- **What it found.** Every changed sentence lost a tag, or was split with
  its words kept, or names by what it is an object it named by a version.
  No step, observation, condition or scope moved. No fixture moved.

**The figures**, mean words per sentence, sentences over 50 words, and
tags, before and after:

| Text | Before | After |
|---|---|---|
| `scenarios/presence.md` | 21.62, 13, 66 | 19.56, 0, 0 |
| `scenarios/security.md` | 15.59, 1, 19 | 15.21, 0, 0 |
| `scenarios/state.md` | 15.66, 1, 11 | 15.54, 0, 0 |
| `scenarios/budget.md` | 12.19, 1, 6 | 11.8, 0, 0 |
| `scenarios/operations.md` | 14.51, 1, 6 | 14.22, 0, 0 |
| `scenarios/grammar.md` | 11.16, 0, 2 | 11.04, 0, 0 |
| `scenarios/bindings.md` | 11.47, 0, 2 | 11.47, 0, 0 |
| `scenarios/retrieval.md` | 13.05, 0, 2 | 12.95, 0, 0 |
| `scenarios/types.md` | 13.38, 0, 1 | 13.38, 0, 0 |
| `scenarios/README.md` | 13.62, 0, 0 | 12.62, 0, 0 |
| `profiles/README.md` | 18.8, 1, 24 | 17.56, 0, 0 |
| `conformance/compat/README.md` | 15.17, 0, 1 | 15.0, 0, 0 |
| `conformance/README.md` | 14.4, 0, 0 | 14.36, 0, 0 |

The check counts no tag above a text's first `## ` heading, so the
scenarios' openings, and the README's table, held more than it shows.
They are gone too. `spec/.prose-baseline.json` is lowered to the
figures. With this part, no text under `spec/` holds an inline history
tag outside a changelog or a history section.

**Deliberately not changed.**
- **No rule**, and no section number. The headings that lost a tag keep
  their numbers, and nothing linked their anchors.
- **What a scenario measured.** Each count and date stays as a plain
  statement beside its step, as do the spike's names and zenoh's issue
  numbers, which are evidence.
- **This text's rules**, which 0.60 and 0.61 already freed of their
  history, and Appendix A.

## 0.63 — 2026-10-30: editorial: Appendix B says what was not measured for observer §5.2's watch, no rule changed (#935)

zk2py round 86 (PR #959) read 0.62 and `observer.md` 0.6 cold. It found
that 0.62 changed no rule, and filed F-324 to F-335. F-324 is a gap in
evidence. Observer §5.2's watch after a window allows for a withdrawal
up to `wait_before_close` late, and no measurement shows one later than
one lease. This version answers the core's half of it. `observer.md`
moves to text 0.7 beside it ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)),
written against this version, and answers the rest. This is #935's
fourth part (epic #921 Track B), beside the texts of `alarms.v1`,
`telemetry.v1` and `desired.v1`.

**Added to Appendix B: what was not measured** (F-324).
- **The line.** Under "What a path drops, and what a reader sees", after
  the owner's push that waited `wait_before_close`: "Not measured: a
  withdrawal later than one lease, under a `wait_before_close` longer
  than the lease." Every run there had a `wait_before_close` shorter
  than its lease, as `budget.md` §1's at zenoh's 10 s lease. Or its link
  closed or went silent, as `budget.md` §2's at a 1 s lease.
- **Why observer §5.2 keeps the term.** A push that cannot queue within
  `wait_before_close` closes its transport, and the runs above saw the
  owner's own push do so. So a path that stays up while its queue is
  full can tell a withdrawal that late, which the watch allows for. A
  longer watch can only read a window incomplete, never complete. The
  appendix shows nothing against that reasoning, and nothing measures
  its later case.
- **Not changed.** No rule, and no fixture or scenario.

**How "no rule changed" was checked**, as for 0.62. Every sentence
holding MUST, MUST NOT, SHOULD, SHOULD NOT, MAY or RECOMMENDED was
extracted before and after, keyed by section, and the two sets diffed.
Both hold 152, and all 152 are unchanged. The added item holds no
keyword.

**The figures.** This text's mean went from 16.48 words to 16.47, with
no sentence over 50 words and no tag. `spec/.prose-baseline.json` is
lowered to it.

**Deliberately not changed.**
- **No rule**, and no section number, label or anchor.
- **Appendix A**, and this changelog's earlier entries.

## 0.62 — 2026-10-30: editorial: round 85's F-322 and F-323, no rule changed (#935)

zk2py round 85 (PR #957) read 0.61 and `observer.md` 0.5 cold. It found
that 0.61 changed no rule, and filed F-315 to F-323. This version answers
the core's two, both hard to read. `observer.md` moves to text 0.6
beside it ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)), written
against this version. It answers the rest, F-320's watch after a window
among them. This is #935's third part (epic #921 Track B), beside the
texts of `freshness.v1`, `health.v1`, `hostid.v1`, `config.v1` and
`link.v1`.

**Editorial: round 85's hard-to-read findings, no rule changed.**
- **F-322, §4.2's "Observing S1".** 0.61's split left "It checks the
  check" after the owner, a router and a stamp. It is now "The tester
  checks the check".
- **F-323, §8.5.** "For a state GET that is the owner's state
  queryables" read as a GET that is queryables. It is now "The
  queryables the grant covers are:", then a list of three: a state
  GET's, a call's and an archive's.

**How "no rule changed" was checked**, as for 0.61. Every sentence
holding MUST, MUST NOT, SHOULD, SHOULD NOT, MAY or RECOMMENDED was
extracted before and after, keyed by section, and the two sets diffed.
Both hold 152, and all 152 are unchanged. The two rewrites hold no
keyword, and were read beside them. No fixture moved, and no scenario.

**The figures.** This text's mean went from 16.51 words to 16.48, with
no sentence over 50 words and no tag. `spec/.prose-baseline.json` is
lowered to it.

**Deliberately not changed.**
- **No rule**, and no section number, label or anchor.
- **Appendix A**, and this changelog's earlier entries.

## 0.61 — 2026-10-30: editorial: round 84's hard-to-read findings and the long sentences, no rule changed (#935)

zk2py round 84 (PR #955) read 0.60 and `observer.md` 0.4 cold. It found
that #935's first pass changed no rule, and filed F-295 to F-314, none of
which changes a verdict either implementation gives. This version is
#935's second part (epic #921 Track B): it answers the core's findings
and splits the core's last sentences over 50 words. `observer.md` moves
to text 0.5 beside it ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)),
written against this version, and answers the rest.

**Narrowed: two reasons, to what was measured** (F-296).
- **§2.4, `express`.** "Since it can lose samples and gain no latency"
  named `express` alone. Spike S9 measured it beside `real_time`. It now
  reads "since with `real_time` it lost samples and gained no latency".
  The SHOULD still asks for a measurement.
- **§12, bundles.** "A constrained owner can send one" made one binding's
  measurement a claim about every constrained owner. It now reads "A
  zenoh-pico 1.10.1 owner sent 100 KB replies, so its limit is on
  receiving". Appendix B's line under "One binding's facts" says the
  same. A gateway holder still serves the bundles where a device cannot
  receive or hold them.

**Editorial: round 84's hard-to-read findings and the long sentences, no
rule changed.**
- **F-312, §8.5.** In "where router to router they would cross", "where"
  read as a place on the link. It is now a sentence of its own: "Router
  to router, they would cross it."
- **F-313, §11.1.** "A GET of every record of a router's (a peer's and a
  client's it never reaches)" is now three sentences. A wider admin read
  would admit a GET of every one of a router's records. It never reaches
  a peer's records, nor a client's. It would refuse a GET of `@/*/*`.
- **F-314, §4.3 and §12.** "(a binding's smallest step: Appendix B)" and
  "(its size: Appendix B)" read as definitions. They now say what
  Appendix B gives: zenoh-python's smallest step, and the fragment's size
  under zenoh-pico's default.
- **The long sentences.** The eleven over 50 words are split, their words
  kept: §2.7's and §8.1's "At scale", §4.2's "Observing S1", §5.1's
  concrete call, §8.5's grant of `declare_queryable`, §10's list of the
  profiles a rule names, and five in Appendix B. §8.5's MUST is the one
  with a keyword. It is now a sentence between its reason and the check
  by inclusion.

**How "no rule changed" was checked**, as for 0.60. Every sentence
holding MUST, MUST NOT, SHOULD, SHOULD NOT, MAY or RECOMMENDED was
extracted before and after, keyed by section, and the two sets diffed.
Both hold 152. 149 are unchanged. The other three keep their keyword,
condition and scope: §2.4's SHOULD (F-296), §8.5's MUST (split from its
reason) and §12's descriptor MUST (F-314). No fixture moved, and no
scenario.

**The figures.** This text's sentences over 50 words went from 11 to
none, and its mean from 16.74 words to 16.51. `spec/.prose-baseline.json`
is lowered to them.

**Deliberately not changed.**
- **No rule**, and no section number, label or anchor.
- **Appendix A**, and this changelog's earlier entries.
- **The profiles' texts and the scenarios.** They keep their tags and
  long sentences, for #935's later parts.

## 0.60 — 2026-10-30: editorial: inline history taken out of the rules, no rule changed (#935)

The rules carried their own history (#935, epic #921 Track B). A rule
named the amendment that made it and the finding that caused it, as in
"(0.44, F-240: …)". Measurements and notes about one zenoh binding sat
inside MUST bullets. This changelog already holds that history, so the
text now states each rule and cites its evidence, and nothing else.
`observer.md` moves to text 0.4 beside it
([`observer-CHANGELOG.md`](observer-CHANGELOG.md)), written against this
version.

**Editorial: inline history taken out of the rules, no rule changed.**
- **Version and finding tags.** Every "(0.N)", "(0.N, F-n)", "(0.N, #n)",
  "since 0.N" and "core 0.N" is gone from the rules, the tables, the
  preamble and Appendices B to E. A reason a tag carried stays, in plain
  words. §11.1's "(0.51, F-256: the GET that freezes a node is the
  asker's …)" is now a sentence of its own after its MUST, and §4.2's
  "spelled out in 0.27 (#752)" points to Appendix B.
- **Issue numbers.** "(#607)", "(#618)" and "(zenkey #894)" are gone.
  "(#613)" twice is now "a profile not yet written", for `archive.v1`
  (§4.4) and `views.v1` (§9.6).
- **The pointers' history.** 0.58 left a pointer in each old home,
  "Moved to observer.md §n (core 0.58); no rule changed." Each now reads
  "**Label**: observer.md §n." Every label and section number stays.
- **History told as text.** §11.1's "0.15's admin read … admitted a GET"
  now says what a wider admin read would admit. §9.6's "the bundle 0.5's
  rule … E024 since 0.6" names the two identical files and E024 alone.
  §8.5's batch bullet loses "0.1 said 1 KB". §13 says how each item was
  settled, without "by amendment 0.2" or the date of acceptance.

**Moved to Appendix B**, each rule keeping its reason in words and a
pointer:
- **Measurements**, under a new "Measured for the rules above":
  - spike S5's 10,917 lost of 100,000, and spike S9's `express` losses
    (§2.4);
  - spike S6's 1 reply of 10 (O6);
  - the 1 ms wait for presence (§8.1);
  - spike S2's costs and discovery times (§8.3);
  - the corrupt reply at 2 s (§8.4);
  - spike S3's 506 B against 11.3 KB (§8.5, U23), and the 1,024 B
    batches at 3.41 s (§8.5);
  - round 74's admin GET under `allow` (§11.1).
- **`observer.md`'s measurements**, under "Measured for observer.md's
  reads": its §3.1, §3.3, §3.4, §3.5, §3.7, §3.8 and §3.9.
- **One binding's facts**, a new group: zenoh-pico's missing namespaces
  (§1.6), its fragment size and its 100 KB replies (§12), and zenoh-python's
  1 ns step (§4.3). zenoh-python's missing unbounded handler and its
  missing accessor for the interests timeout are `observer.md`'s.

**How "no rule changed" was checked.** Every sentence holding MUST, MUST
NOT, SHOULD, SHOULD NOT, MAY or RECOMMENDED was extracted before and
after, keyed by section, and the two sets diffed. Both hold 152 such
sentences. 134 are unchanged, and the rest differ only by a tag taken
out, a pointer's history taken out, or a measurement or a binding's note
moved to Appendix B with its reason kept. No keyword, condition or scope moved. No fixture moved, and
no scenario.

**A check keeps it so.** `scripts/check-spec-prose.py` measures each
text under `spec/`: its mean words per sentence, its sentences over 50
words, and its inline history tags. `spec/.prose-baseline.json` holds
each text's figures, which may only go down. CI runs it in the fmt job
and on the Docs lane, and `just ci` runs it too. This text's tags went
from 271 to none, and its sentences over 50 words from 13 to 11.

**Deliberately not changed.**
- **No rule**, and no section number, label or anchor: profiles and code
  cite them.
- **Appendix A**, which is history, and this changelog's own tags.
- **Long sentences.** Splitting them is #935's next part, and so are the
  profiles' texts and the scenarios.
- **What states a rule's ground without a count**: §7.4's 1,280 KiB of
  locked metadata, §4.3's spike S12, §8.1's estimate for ZenSight, and
  each "the reference does" note.
- **Appendix B's citations of zenoh's code**, file and function, which
  are evidence and not history.

## 0.59 — 2026-10-30: conformance names `observer.md`, and a scenario step for three of its rules (#950)

zk2py round 82 (PR #949) read 0.57, 0.58 and `observer.md` text 0.1
cold and found that the move lost no rule (#950, epic #921 Track B). Of
its ten findings, F-285 is this document's: in 0.57, §12's "every rule
above" held the reader's discipline, and since 0.58 the rules above are
pointers to it, so an implementation could claim full conformance
without [`observer.md`](observer.md), which the preamble did not name
either. F-282, F-284 and F-287 asked for evidence of three of
`observer.md`'s rules, which is a step each in this document's
scenarios. `observer.md` moves to text 0.2 beside it
([`observer-CHANGELOG.md`](observer-CHANGELOG.md)), written against this
version.

**Changed:**
- **§12, the full level** meets every rule above and every rule of
  `observer.md` that binds a role it plays: a tool, or a participant
  where it reads presence, state or the admin space and concludes from
  what it read (observer §0). **The constrained level** meets every rule
  the full level does, with its relaxations and additions: its "every
  rule above" held the reader's discipline in 0.57 as the full level's
  did, and none of its relaxations is a reader's, so F-285 holds of it
  too.
- **The preamble** names `observer.md` beside the fixtures and the
  scenarios, for a participant that reads.

**A scenario step each:**
- **`operations.md` §5 step 2** (F-284; observer §7.2). A tool judging
  O3 from outside calls a frozen server's operation told that its grants
  let it call, and not told: told, the silence of an owner whose tokens
  it reads is the finding, an access-control refusal named beside it;
  not told, it is unobservable, the premise named. §5's one step is step
  1, its words unchanged.
- **`operations.md` §8 step 6** (F-282; observer §3.2's transient half).
  An owner whose interface token comes a second after its descriptor,
  read once within that second and twice a grace apart after, is no
  finding; §8's title names it beside split-brain. Steps 1 to 5 already
  showed a shape in one read (a re-mint's overlap) and shapes held
  through both reads; none showed an owner between §8.2's steps 3 and 4.
- **`grammar.md` §1 step 5** (F-287; observer §8.2). A tool watching
  `zk2/g/**` reports `@stream`, `@state`, `@op`, `@adv` and `@zk`
  excluded beside what it watched.

The reference runs each: §5 step 2 as `zenctl check conform`, with and
without `--calls-granted` (`zenctl/tests/live_zk2.rs`,
`operations_s5_a_frozen_servers_silence_is_the_o3_finding_only_on_the_operators_word`);
§8 step 6 as the doctor's `token-missing`, its first read inside the
second (`zenkey-fleet/tests/zk2_doctor.rs`,
`operations_8_step_6_an_interface_token_a_second_after_its_descriptor_is_no_finding`,
beside a control that never declares its token and is the finding); and
§1 step 5 as `zenctl echo` and `zenctl timing`
(`grammar_s1_a_tools_wildcard_scope_names_what_it_excludes`), `timing`
naming in its report's `scope` the timed `@stream` its selector misses.

**Deliberately not changed.**
- **No rule of this document, and no fixture.** The constrained level's
  relaxations and additions stand as they were; what binds an
  implementation that plays no reading role is unchanged.
- **Appendix C's rows.** The three steps evidence `observer.md`'s rules,
  which its Appendix B indexes; the core sections each scenario file is
  written against do not move.
- **Every profile text's "Written against"**, and every profile text's
  version.

## 0.58 — 2026-10-29: the reader's discipline moved to `observer.md`, no rule changed (#925)

The rules a tool follows lived in three places under three statuses
(#925, epic #921 Track B): much of this document was the reader's
discipline, tied to zenoh 1.10.1, so an owner publishing one stream had
to page through it, and each zenoh measurement moved the version every
owner depends on. This amendment moves that discipline to
[`observer.md`](observer.md), a normative text of its own with its own
version, text 0.1 ([`observer-CHANGELOG.md`](observer-CHANGELOG.md)),
written against this version. **Moved, no rule changed.** Each moved
block's text is word for word what 0.57 held, its `[F:]` and `[Sc:]`
citations with it; only its references are rewritten for its new home
(a core section is written `core §n` there). Where only a sentence or a
table cell moved (R3's and R7's tool clauses, §7.1's "Generic tools"
column, §3.3's two `meta` sentences, §7.4's SHOULD), it stands there as a
bullet of its own, its words kept and the subject it lost named. Each old home holds a
one-line pointer, `Moved to observer.md §n (core 0.58); no rule
changed.`, under the block's name, and every section number stays, so a
citation of `core §8.1` or `core §2.7` still leads to the rule.

**Moved** (old home → new home):
- §8.1, "Reading presence", the whole block (370 of the section's 440
  lines) → observer §3: the handlers and "The subscribers bind too" →
  §3.1; "A fault read from presence shapes holds in two reads" → §3.2; a
  GET ended at its timeout, and "A read that runs to its session's
  interests timeout is not complete" → §3.3; "A refused read is complete,
  and empty" → §3.4; "A read through a session cut off is not complete",
  with "What the check reads", "A read cut off while it runs" and "A
  profile's premise" → §3.5; "Absence is established only by a complete
  read", with "Acting on a withdrawal" → §3.6; "The read that establishes
  absence goes on a session with no liveliness subscriber", the watch
  session, its round trip, a namespace's wire keys and a move of its
  transport → §3.7; "A read on a token's own session answers that token
  itself" → §3.8; "What a complete read covers" → §3.9.
- §8.3, "What a tool can count" → observer §3.10.
- §4.2, "R6 and a tool's seed" and "What a seed cannot know" → observer
  §4.1; a tool's S4 check against the admin space, "What the check reads"
  and "Who answered" → §4.2; "What a tool does not ask" → §4.3; "A tool's
  S1 check" → §4.4.
- §3.3, `meta`: the tool's sentences, a tool attributing a stamp by
  `meta.zid` and "A tool MUST compare two zids by value" → observer §4.4.
- §4.4, "What a tool can see" → observer §4.5.
- §2.4, "What a tool can conclude rests on it" → observer §5.1.
- §2.7, "What a tool reads" → observer §5.2, and "What a tool concludes",
  its table and its `[F: budget/]` `[Sc: budget.md]` → §5.3.
- §6, split-brain's diagnosis ("A holder is an incumbent, whatever its
  mark", "Replicated serving", "Longer than the grace period", the grace
  period a tool setting) → observer §6.1, and "Reading the mark" → §6.2.
- §3.2, R3's **Tool** half (the graph read from descriptors), R7's tool
  half (a tool saying unobservable, never down) and "A tool has no system
  of its own" → observer §7.1.
- §5.1, "Every call is answered (O3)": a tool judging O3 from outside,
  "Where a tool learns its grants" and "Told so" → observer §7.2.
- §7.1's "Generic tools" column (protobuf and JSON Schema decoded, raw by
  its media type) and the reserved kinds' plugin; §7.2, "Decode order" and
  "Honest rendering" with "A type is named one way" → observer §7.3.
- §7.4, "A tool SHOULD check the limit at start" → observer §7.4.

**Split where a block bound both** (the owner's or the deployment's half
stays here, the reader's moved):
- **§3.2's R3 and R7** keep their rows, the owner's and the consumer's
  rules, and their evidence; the tool's clause is a pointer in the cell.
- **§3.3's `meta`** keeps an owner's SHOULD to state `meta.zid`, and "How
  a zid compares" keeps the zid's spelling and an owner's SHOULD to write
  it as zenoh does.
- **§4.2's admin space** keeps "The admin space is off by default" and a
  deployment enabling it, read-only, for the tools' principals (0.10);
  observer §4.2 cites it.
- **§5.1's "Every call is answered (O3)"** keeps the owner's half: a
  handler that ends without replying is answered `internal`.
- **§6's split-brain** keeps what it is (two holders for longer than a
  grace period, a finding but where replicated serving explains it), that
  the runtime does not fence but under `redundancy.v1`, and an owner's
  SHOULD to keep a re-mint's overlap below one second, with
  `[Sc: operations.md §8]`.
- **§7.1's table** keeps each kind's use; the reserved kinds keep their
  declaration as `raw`, with `[Sc: types.md §2]`.

**Also changed, no rule:** the header's opening says what `observer.md`
holds. O5's and §11.3's reference for a refused read is observer §3.4;
§11.1's and §11.3's for "Who answered" observer §4.2, and §11.1's for a
node frozen by its declaration records observer §4.3. Appendix C says that
the moved rules' evidence is indexed in `observer.md` too. Beside the
text: `scenarios/presence.md` §6 and §7 and `scenarios/budget.md`, which
cite a moved rule by its name, and `profiles/alarms/v1.md` §2.15's
citation of "the path could not drop one silently" add `observer §n`
beside it; `scenarios/README.md`, `conformance/README.md`,
`spec/README.md` and the profiles' template (`profiles/README.md`, §5's
three states) name `observer.md`, and `scripts/check-spec-status.sh`
holds its header to its changelog as it holds this document's.

**Deliberately not changed.**
- **No rule, no fixture, no scenario.** The fixtures and scenarios pass
  unchanged; the moved rules bind exactly whom they bound (observer §0: a
  tool, and any participant where it reads).
- **What stays binds owners, consumers, callers and deployments:** the
  grammar, resources and QoS, the bound, a member, the owner's budget and
  an event's rate (§2.7), bindings and the descriptor, state and S1–S7, a
  late joiner's order and merge (§4.2, `[F: seed/merge.json]`, a consumer's
  as much as a tool's), "Observing S1" and §3.2's "Observing it" (how a
  tester checks an owner's rule), archives, operations and O1–O7 (O5 whole:
  it binds a caller and a tool alike), ownership and serving, types,
  presence *tokens*, re-minting and the caller's timeouts (§8.1), the
  start-up order, the presence budget, contract retrieval (a caller's as
  much as a tool's), constrained faces, contracts and their CI's checks
  (§9: static rules every implementation runs), profiles' extension points,
  access-control grants (§11), and Appendices A–E.
- **§5.2's envelope decoding stays.** "Reading one" and "Decoding" name a
  tool, but they are the envelope's format and its decoder, which a caller
  runs too, pinned by `errors/cases.json`.
- **§11's admin read stays.** The Tool grant, the admin read's three
  selectors and a generator's MUST NOT are grants a deployment compiles.
  The reader's side of the admin read, what a tool asks and must not ask,
  was §4.2's, and moved.
- **Sentences that say how a reader reads a value the core defines stay
  with the definition:** §2.2's no-ceiling value "a tool reads as no
  bound", §3.3's standby entry "a tool reads them so, never as exposure",
  a role's `optional`, and §1.7's "a tool that serves several interface
  majors subscribes once per major".
- **Every profile text's "Written against"** stays as it is, and no
  profile text's version moves: a profile citing `core §8.1` or `core
  §2.7` for a reader's rule is led on by the pointer, and the one that
  cites a moved rule by its exact sentence gains `observer §n` beside it,
  a reference and no rule.
- **The tooling guide's judgement shape and O-rules** are promoted by
  `observer.md` text 0.1, not by this amendment; that is a change of
  their status, recorded in `observer-CHANGELOG.md`.
- **`rfcs/` and the Rust sources' `RFC nn` citations** are #925's second
  part.

## 0.57 — 2026-10-29: `cardinality = "unbounded"`, and "at scale" on the sections a small deployment can skip (#937)

zk2 is built to hold thousands of devices per presence domain, and the
machinery for that sits in a newcomer's path (#921, Track C). A template
with parameters must declare `cardinality` (E013), and one with no ceiling
had to write 4294967295 "by convention" (§2.2). Member tokens, the
tokenless set, the presence budget, §2.7's budget and the standby mark sat
beside the basic rules with nothing saying which a small deployment can
skip. This amendment names the no-ceiling value, and opens each of those
sections with one line saying who needs it and from what size. Two
contract fixtures are added; no expectation changed.

**Changed: `cardinality = "unbounded"` (§2.2, §9.1, §9.5).**
- **§2.2:** a template's `cardinality` is a positive integer or
  `"unbounded"`. The no-ceiling value is written `"unbounded"` (the
  canonical form's 4294967295), where 0.6 to 0.56 wrote the number "by
  convention" and said the authoring format needed no second spelling. A
  contract MAY still write the number: the two spellings have one
  canonical form, so one fingerprint, and an implementation MUST read them
  alike. Any other string is E000.
  `[F: contracts/ok-cardinality-unbounded, ok-cardinality-no-ceiling, e000-cardinality-string]`:
  `ok-cardinality-unbounded` is `ok-cardinality-no-ceiling` with
  `"unbounded"` for the number, no code, the same fingerprint and the same
  canonical bytes; `e000-cardinality-string` writes `"Unbounded"`, E000.
- **§9.1, "Values":** a new bullet. `cardinality` is an integer or the
  string `"unbounded"`, which is 4294967295 from resolution on; any other
  string is a value of the wrong type, so E000.
- **§9.5:** the resource's `cardinality` row says that `"unbounded"` is
  written 4294967295.
- **The authoring format is draft 2** (`examples/zk2/README.md`): draft 1
  plus this spelling, and nothing else. §7.1's sentence on the reserved
  kinds names draft 2, which has no spelling for them either.
- **The reference** (`zenkey-model`): `authoring::Cardinality` reads either
  spelling, and E013's message ends with what to write: "write a number,
  the most members one instance will hold, or `"unbounded"`".
  `contract.schema.json` gives `cardinality` as an integer or the string
  `"unbounded"`, a one-member `enum`, as the schema's other strings are.

**Stated, no rule changed: "At scale."** Each of these opens with one
informative line, "**At scale.** A deployment needs this … only once …;
below that, …", taking its size from the core's own numbers (§1.5's 5,000
devices per presence domain, §8.3's 10–15k tokens, spike S2's discovery
times), or, where it gives none, saying what makes the section matter. A
small deployment's reading path can skip them by name.
- **§2.7, the population budget:** only once a service's templated
  resources hold members that come and go in numbers near their
  `cardinality`, or a tool judges their budget; below that, an owner
  writes its `cardinality` and keeps each event's `rate`, and the rest is
  for a tool that judges budgets.
- **§3.3, `standby`:** only once a service runs in two instances, one
  standing by for the other under `redundancy.v1`; with one instance per
  service, no entry is marked, and absent is serving.
- **§8.1, the tokenless set (U22):** only once a presence domain nears
  the presence budget, about 10–15k tokens; below that, the set is empty
  and every interface keeps its token.
- **§8.1, member tokens:** only once a contract declares `epoch`, as one
  service serving its devices, containers or streams as members does, the
  shape §1.5 gives above about 5,000 devices per presence domain; below
  that, a service per device keeps each one's continuity in its own
  instance id, and an owner whose contract declares no `epoch` holds no
  member token.
- **§8.3, the presence budget:** only once a presence domain nears 10,000
  liveliness tokens; below that, spike S2 measured discovery under 2 s
  (under 50 ms at 1,000 tokens).

**Deliberately not changed.**
- **The canonical form, and every fingerprint.** `"unbounded"` is resolved
  to 4294967295 before the canonical form is built, so its `cardinality`
  stays an integer, and its `format` stays `zk2-contract/draft-1`: the
  canonical form did not change, and moving the tag would move every
  fingerprint. No bundle, history or descriptor reads anything new.
- **E013's condition:** a template with parameters and no `cardinality`,
  or 0. Codes are the conformance surface, and messages are not.
- **An omitted `cardinality` is not read as unbounded.** An author could
  then lose the budget by forgetting a line; a named spelling keeps the
  choice explicit (#937, "considered and not proposed").
- **The descriptor's `cardinality`** (§3.3) stays an integer: it lowers a
  bound, and the no-ceiling value there is the number.
- **A bound above 4294967295** is still a bound like any other
  (`budget/bounds.json`); `"unbounded"` names 2^32−1 alone.
- **No text moved.** The "at scale" lines are added in place, and every
  rule of those sections stands as it was. §1.3's kind table and §1.5's
  device-as-service bullet are unchanged; keeping these sections out of a
  newcomer's guide is #933's.

## 0.56 — 2026-10-28: a close's withdrawals come before its transport event, and an open before its interests (round 77's F-268, #909)

zk2py round 77 read `arbitration.v1` 0.1 and core 0.54 cold, and ran its
scenarios live. On zenoh-python 1.10.1 the watch session's liveliness
subscriber was told a close's withdrawals 0.15–0.5 ms **before** the
session's transport events listener heard the close, so an actuator that
began holding back at the event applied them as heard, and switched
`withdrawn` while safety's commands never stopped (scenarios §7's
control). `arbitration.v1` text 0.2's §2.8 answers it: a move begins at
its transport event, or at a withdrawal the watch hears while the watch
session holds no link, whichever comes first. Before the core stated the
order, the reference measured it in Rust on zenoh 1.10.1, as 0.40's facts
were measured; it matches. No fixture case changed.

**Changed: §8.1, under "A round trip stands until the watch session's
transport moves".** A new bullet: in zenoh 1.10.1 a watch session's
subscribers are told a close's withdrawals before its transport event, and
the session holds no link when each is told. A reader that holds back what
a move makes it hear SHOULD begin the move at its transport event or at a
withdrawal heard while the watch session holds no link, whichever comes
first. `[Sc: profiles/arbitration/scenarios.md §7]`

**Changed: Appendix B.** The order and its source: a closing transport's
links, then its routing face, which tells the subscribers each token
withdrawn, then the transport, whose close the listener hears. Measured by
the reference (`zenkey/tests/presence.rs`,
`f268_a_close_tells_its_withdrawals_before_its_transport_event`): at 40 of
40 closes in eight runs, every withdrawal 0.025–0.51 ms before the event,
and no link held when each was heard; a subscriber without history told no
token heard nothing at its first close.

**Changed: §8.1, an open told before the interests (what the reference's
runtime found).** Running §7 three times under nextest, the reference's
actuators failed two: at a heal they applied the cut's withdrawals without
the reopen's declarations. zenoh 1.10.1 hands a transport that opens to
the session's handlers, the transport events listener's among them, before
the router's `new_transport_unicast` makes its face and declares the
subscribers' interests again, so a round trip asked at once at the open
can find no face, and stand at once, complete and empty, before the
reopen's telling. A new bullet: a reader SHOULD ask the round trip after
an open a margin after its event (the reference: 100 ms), and take what
its watch heard before the round trip's reply as heard before it.
Appendix B gives the source and the measurement (6 of 60 round trips asked
at the event stood before the telling, 0 of 60 asked 100 ms later); with
both, §7 passed six runs of six.

**Changed: Appendix C.** `arbitration.v1`'s scenarios §7 evidences the
order, by its control step, a move begun at the first sign of it, and the
round trip after an open asked a margin after it.

**Deliberately not changed.**
- **"Read again at once, when its watch session's transport closes or
  opens"** stands: a reader that reads again at the event loses nothing by
  the withdrawals coming first, since a read is made on its other session
  after its round trip, and none is made through a session cut off (0.42).
  Only a reader that holds back what a move makes it hear, as
  `arbitration.v1` does, acts on the withdrawals in between.
- **No rule of a move's end.** The round trip that ends it is still the one
  asked after the last move (0.41 to 0.45), and none is asked through a
  session cut off, so a move begun at a withdrawal ends with a round trip
  asked once the transport is up again.

## 0.55 — 2026-10-27: a node with an HLC stamps an unstamped put it routes (round 76's F-265, #908)

zk2py round 76 read `timing.v1` 0.1 and core 0.53 cold, and ran its
scenarios live. Through a router that stamps nothing, a client whose own
HLC was on received 20 of 20 samples of an unstamped owner stamped with
its own zid. 0.53's §4.1 said what a node does with a stamped put it
routes, and not that a node with an HLC stamps an unstamped one; §4.2
called an unstamped sample one "put by a session with no HLC through no
router that stamps", which leaves the reader's own session out. The
reference reads the same in zenoh 1.10.1: `treat_timestamp`
(`dispatcher/pubsub.rs`) stamps a put that carries no timestamp, "add
one", on any node whose HLC is enabled, the session's own routing to its
subscriber included. No fixture case changed.

**Changed: §4.1 and Appendix B.** A node whose HLC is enabled stamps each
put it routes that carries no stamp, a put for its own subscriber
included, from its own clock, as a router does. So a reader whose session
has an HLC never holds an unstamped sample. Appendix B gives the source
and the measurement.

**Changed: §4.2, a late joiner's unstamped sample.** It is "put by a
session with no HLC through no node that stamps, the reader's own session
included".

**Deliberately not changed.**
- **No rule of the merge.** An unstamped sample still ranks below every
  stamped one, and is kept as before; what changes is which reader can
  hold one. A seeded reader whose session has an HLC holds a foreign key's
  unstamped put as stamped at its receipt, by its own zid, and merges it
  by that stamp (read, not measured).
- **`timing.v1`'s poles.** A lifespan reader whose session has an HLC
  reads such a sample `foreign_stamp`, not `unstamped`: both unobservable,
  nothing discarded (`timing.v1` text 0.2, its §2.6). Its scenarios say
  that C's sessions have no HLC.
- **§4.3** still asks the HLC only of a session that serves state.

## 0.54 — 2026-10-27: what `arbitration.v1` needed of the core (#909)

`arbitration.v1`'s first text (#909, BA) is the profile the core has left
the choice between bound providers to since 0.1: "when several providers
are bound, choosing between them is the consumer's (`arbitration.v1`)"
(§3.2). Its priority is a binding's order, and the core never said a
binding has one: R1 called it "a list of service addresses", R3 asked the
descriptor to list the bindings "as configured", and the descriptor's
`bindings` is a plain array no checker reads the order of. Its consumer
also acts on a withdrawal heard live, which §8.1 (0.37) says is "a reason
to read again, never absence by itself". The text is written against
0.54 and `timing.v1` text 0.1, whose vocabulary 0.53 publishes (#908). No
fixture case changed; two are added, one descriptor and one contract, and
one scenario section.

**Changed: a binding is an ordered list (§3.2 R1, R3; §3.3).**
- **R1:** a binding is an ordered list of service addresses. The order is
  the configuration's, and significant only where a profile says so.
- **R3:** the descriptor lists each requirement's bindings in their
  configured order, a `self.system` provider resolved in its place, and an
  address listed twice kept. `[Sc: bindings.md §6]`
- **"A binding is ordered"** (§3.2, new): the core reads no order, a
  binding meaning the same providers in any order; a profile may give the
  order a meaning for a role whose contract uses it, as `arbitration.v1`
  reads it as a priority (its §2.4). The sentence after R7 names
  `arbitration.v1` as the way to choose for a role whose contract declares
  a policy, and says that a `many` role without one receives from every
  bound provider.
- **§3.3's `requires`** says the bindings keep their order, a repeat
  included; cascade 8 adds the order of a role's `bindings` and a repeat
  to what a checker does not read. `[F: descriptors/ok-binding-order]`:
  `nav.v2`'s descriptor with a role bound in an order no sort gives, a
  wildcard between two exact entries and an address listed twice, no code.

**Changed: acting on a withdrawal heard live (§8.1).** A new bullet under
"Absence is established only by a complete read": a reader MAY act on a
withdrawal heard live where the act concludes no absence and fails toward
what the reader does without the token's holder; it reports nothing
absent from it, reads again as before, and what the read shows held undoes
the act. `arbitration.v1` makes a provider ineligible at its withdrawal,
never absent, re-admits it only by a token heard declared or a read
showing one held, and holds back what a move of its watch session makes it
hear until the round trip after the move stands (its §2.7, §2.8).
`[Sc: profiles/arbitration/scenarios.md §3, §4, §7]`
- **Why in the core.** 0.37's MUST NOT ("a reader MUST NOT conclude
  absence from a withdrawal alone") can be read to forbid any act on a
  withdrawal, and a profile cannot loosen a core MUST. The bullet says what
  the MUST NOT never forbade: an act that is no conclusion. Spike S11
  measured the gain, a crashed commander seen in 4–5 ms by liveliness
  where its deadline took 100.

**Changed: `arbitration.v1`'s vocabulary published (Appendix D, §10).**
- **The rule.** `arbitration.v1` §4 publishes the interim row's one key
  unchanged, `policy`, written on a requirement, never on a resource:
  `priority` defined, `freshest` and `lease` reserved and invalid until a
  text defines them. Appendix D's published table gains `arbitration`, and
  the interim row is gone. W105 reads it as it reads any other, on a
  requirement as on a resource (§9.2): a contract writing
  `arbitration.policy` draws nothing, and one writing another
  `arbitration.<key>`, a deadline tightened on the requirement among
  them, draws W105. `[F: contracts/w105-arbitration-deadline]`
- **§10** names `arbitration.v1` among the profiles the core names, for
  choosing between bound providers, and its vocabulary beside the
  published ones (point 2), the first read on a requirement. Appendix C
  lists the profile's scenarios that observe core rules, and
  `bindings.md` §6.

**Also, outside the text:** `examples/zk2/README.md`'s interim vocabulary
table marks `arbitration.v1`'s row published, as the other published
profiles' rows are.

**Deliberately not changed.**
- **No order in the core's own reading.** A tool drawing the data-flow
  graph (R3) reads the bindings as a set; the order means something only
  to a profile that says so, and only for a role whose contract uses it.
- **The descriptor's format** stays `zk2-descriptor/0.1`, and its
  `bindings` the array it was: an owner that kept the configured order
  writes the record it wrote before, and one that sorted or deduplicated
  its bindings now departs from R3.
- **No descriptor member naming the revision of a required interface its
  consumer holds.** It would let a tool read a consumer's own deadline;
  `arbitration.v1` §2.14 reads every revision the tool holds instead, and
  answers `revisions_disagree` where they disagree.
- **No duplicate check.** An address listed twice is no D009: a
  configuration may repeat one, and `arbitration.v1` ranks it at its first
  entry and warns of the rest as shadowed (its §2.4, §2.14).
- **§8.1's reading rules,** 0.37's to 0.45's, are unchanged and are not
  restated. The new bullet adds a MAY, and its read again is the existing
  SHOULD; a move's watch-session rules (0.41 to 0.45) are the ones
  `arbitration.v1` §2.8 holds back for.
- **The profiles' "Written against" lines** stay as they were, but
  `arbitration.v1`'s, which is 0.54.

## 0.53 — 2026-10-27: what `timing.v1` needed of the core (#908)

`timing.v1`'s first text (#908, MA) states a stream's period, its deadline
and its lifespan, the three keys Appendix D's interim `timing` row has
carried since draft 1, and that `twist_cmd.v1` and `nav.v2` write. Its
lifespan judges a sample's age against its owner's stamp, only on a bound
ε the deployment states on how far the owner's stamps and the reader's
clock disagree, and writing that rule found two zenoh facts the core used
without stating them. No fixture case changed; one is added.

**Changed: `timing.v1`'s vocabulary published (Appendix D, §10).**
- **The rule.** `timing.v1` §4 publishes the interim row's three keys
  unchanged: `period_ms`, `deadline_ms` and `lifespan_ms`, each a whole
  number of milliseconds from 1 to 2^53−1, meaningful on a stream (its
  §2.2, §2.3). Appendix D's published table gains `timing`, and the
  interim row is gone. W105 reads it as it reads any other (0.21): a
  contract writing the three keys draws nothing, on a resource,
  `[defaults]` or `[defaults.stream]`, and one writing another
  `timing.<key>` draws W105. `[F: contracts/w105-timing-max-rate]`
- **`timing.max_rate`,** which zenoh-modem's README once proposed for
  occurrence streams, is the fixture's other key: a period is a floor on
  an owner's cadence, never a ceiling (`timing.v1` §2.4), and how often an
  event may occur is `rate`'s (§2.6, 0.24).
- **§10** names `timing.v1`'s vocabulary beside the published ones
  (point 2). Appendix C lists the profile's scenarios that observe core
  rules: a stream sample stamped by its owner's HLC, by a router when its
  owner's session has none, and unstamped through a router that stamps
  nothing (§4.1), and `meta.zid` attributing a stamp (§3.3).

**Changed: an HLC follows the stamps it receives (§4.1, Appendix B).**
- **The gap.** §4.1 said that a session whose HLC is enabled stamps every
  put it is not given a stamp for, and that routers re-stamp a put stamped
  beyond their delta. It did not say that a node's HLC moves to a later
  stamp it receives: zenoh 1.10.1's routing (`dispatcher/pubsub.rs`,
  `treat_timestamp`) calls uhlc's `update_with_timestamp` on every put a
  node routes, a client session's put to its own subscriber included, and
  uhlc then keeps the later of its own clock and the stamp, refusing one
  more than its delta ahead.
- **Why it matters.** An owner's stamps can then run ahead of its host's
  clock by up to its delta, pulled by a clock ahead elsewhere in the
  presence domain. `timing.v1` §2.6's ε bounds the stamps against the
  reader's wall clock, so a deployment that keeps its hosts' clocks within
  ε, and lets one clock run further ahead, has not kept its word. And a
  reader that took its own HLC for its clock would read every stamp it
  received as no later than its own.
- **The rule.** §4.1 states the fact, and Appendix B its source. A node
  that refuses a stamp re-stamps the put from its own clock or drops it,
  as a router does, which was already the fact for a router.

**Changed: a stamp's epoch (Appendix B).** A stamp's NTP64 time counts
from the Unix epoch, 1970-01-01T00:00:00Z: an HLC's physical clock is its
host's wall clock (uhlc's `system_time_clock`). `freshness.v1` §2.6 and
`timing.v1` §2.6 subtract a stamp's time from a reader's wall clock, which
needs the epoch; the core gave only the unit.

**Deliberately not changed.**
- **§4.3 still asks the HLC only of a session that serves state.** An
  owner of a stream resource whose contract declares `timing.lifespan_ms`
  MUST stamp its samples and state its `meta.zid`, which is `timing.v1`
  §2.6's rule, not the core's, as `redundancy.v1` §2.10 keeps its own: the
  core depends on no profile, and a stream with no lifespan needs no
  stamp.
- **No core lint reads the keys' values.** A value `timing.v1` §2.2 reads
  as invalid (`0`, a fraction, a string), or a key on a state or a
  requirement, still loads, as `freshness.ttl_s` and `telemetry.*` values
  do (0.21, 0.35). A linter SHOULD warn.
- **No deadline in the core.** A missed member is never "down" (`timing.v1`
  §2.5): presence stays §8.1's, and R7's liveness across a face stays
  `freshness.v1`'s.
- **The profiles' "Written against" lines** stay as they are, but for
  `timing.v1`'s, which is 0.53.

## 0.52 — 2026-10-26: whose answers the admin read reaches (round 75's F-258)

zk2py round 75 (PR #901) was the final cold read of the admin-space line,
#890 and #894, rounds 73–75. It read 0.51 and §4.2, §11.1 to §11.3,
Appendix B, `security.md` §4 and `state.md` §12 whole, and resolved F-256
and F-257. Every check passed in every pairing, among them `zenctl get`
logged in as the tool under each generated block, refused as §4.2 says.
It filed one finding, wording only.

**Changed: whose answers the admin read reaches** (§11.1, "The shapes
compose"; F-258). The bullet called the admin read "a `query` on the
routers' answers". Since 0.50 the admin read includes `@/*/*`, which
every node with its admin space on answers. zk2py measured a client's and
a peer's root documents answering beside the router's. It now reads "a
`query` on the nodes' admin space". The bullet's point, that the admin
read writes nothing, holds whoever answers.

**Also, outside the text** (round 75): `zenctl get`'s note for a GET with
no reply named three causes. A GET refused by a router's access control,
answered at once, complete and empty (§11.2), is a fourth, and the note
now names it, in the human and the machine forms.

**Deliberately not changed.**
- **No rule.** No verdict, test or implementation moves.
- **No further cold read of this line is planned.** Rounds 73–75 took the
  admin space from 0.48 to 0.51, and the last found one wording point.
  0.52's own wording is read by the next round that reads §11 for any
  other reason.
- **The profiles' "Written against" lines** stay at 0.40.

## 0.51 — 2026-10-26: the posture and flow 0.50's generator rule holds for, and where a recorder hears a freezing read (round 74's F-256 and F-257)

zk2py round 74 (PR #898) read 0.50 cold and resolved F-253 to F-255. It
measured the narrowed admin read from a tool principal under `deny`, on a
router process of its own, beside 400 records and a client declaring flat
out. Under 0.15's grant a GET of the queryable records, `@/*/router/**`
or 0.11's selector froze it in 15 of 15 trials, 10 at the first GET.
Under 0.50's grant, 0 of 15: all 4,000 hazardous GETs were refused and
the 3,000 reads answered. Both generators gave §4's principals identical
grants, 19 of 19. It filed two minor findings, and neither changes a
verdict on a `deny` block.

**Changed: the generator rule names its posture and its flow** (§11.1;
F-256).
- **The gap.** 0.50's "A generator MUST NOT allow a `query` on …" named no
  posture. Under `default_permission: allow` a block permits every query
  no deny includes. zk2py measured a tool's GET of
  `@/*/router/queryable/**` admitted and answered under both generators'
  `allow` blocks. Read as "permit", every `allow` block breaks the MUST.
  Read as "write an allow rule for", it holds by construction. The rule
  also named no flow, though the GET that freezes a node is the asker's,
  decided at the asker's face on ingress.
- **Now.** Under `deny`, a generator MUST NOT compile an allow rule for an
  ingress `query` on those keys. The `allow` bullet says plainly that a
  router there is not protected, with round 74's measurement.

**Changed: where §12's recorder can hear a read that freezes a node**
(`scenarios/state.md` §12 Expected 3; F-257).
- **The gap.** 0.50 said the queryable on `@/**` "never hears one that
  freezes the router". Round 74 measured where the recorder sits. A
  client's queryable heard none of 30 freezes, with or without an access
  control block. One on the router's own session, under a block, heard
  the freezing GET in 20 of 20. `security.md` §4 puts its recorder there,
  though §4 asks nothing beside a writer, so nothing freezes there.
- **Now.** The queryable *may* never hear such a read: a client's never
  did, though one on the router's own session under a block did. Expected
  2 fails that reader either way.

**Also, outside the text:** `acl gen`'s rule comment and `zenctl get`'s
help said "a router's declaration records" where 0.50 says any node's.
They say a node's now. Only the comment lines of the plans changed (re-blessed,
diff read).

**Deliberately not changed.**
- **No rule moves.** The MUST NOT now says what both generators did and
  what 0.50 meant: no verdict on a `deny` block changes.
- **No allow-posture defence.** A deny of admin `query` for principals
  without the admin read under `allow` stays left for its own round, as
  0.50 left it.
- **The profiles' "Written against" lines** stay at 0.40.

## 0.50 — 2026-10-26: an admin read that admits no GET of a node's declaration records (zenkey #894), and round 73's F-253 to F-255

0.48 stopped the tools asking a router's declaration records, which
zenoh 1.10.1 answers under its routing tables' read lock (#890), and left
§11.1's admin read as 0.15 wrote it: `query` on `@/*/router` and
`@/*/router/**`. That grant admits every one of those GETs, so under
`deny` any session holding a tool's credentials could still freeze a
router with one GET beside another client's declaration: an older tool, a
script, or `zenctl get '@/*/router/**'`. The reproduction measured it
under access control (`docs/zk2/upstream/adminspace-reply-repro/`, "Under
access control"): with 0.15's grant, beside 500 records of each kind and a
client declaring flat out, a tool principal's GET froze the router in 45
of 45 trials across the five record families, `linkstate/*`,
`@/*/router/**` and 0.11's storages selector, 43 of them at the first
GET, and with 0.50's in 0 of 70, the same selectors and `@/**` beside the
same churn and beside each kind of writer alone, 6.9 million GETs, each
refused.

**Changed: the admin read is the three reads the tools make** (§11.1
Tool).
- **The gap.** 0.15's `@/*/router/**` included every key a router answers
  under its tables' lock. It also missed one read: `@/*/*`, every node's
  root document, which a mesh view reads (`zenctl admin graph`, zengui's
  mesh). zenoh admits a query by inclusion, and neither key includes
  `@/*/*`, so under `deny` the mesh was refused (measured: the router never
  routed it). So was `@/**`, which froze nothing in the reproduction for
  that reason (0 of 5).
- **Now.** `query` on `@/*/router`,
  `@/*/router/status/plugins/storage_manager/storages/**` and `@/*/*`, and
  their `reply`: S4's two reads (§4.2), which the doctor and the
  conformance suite make, and the mesh's. A tool that draws the mesh holds
  it too.

**Added: a generator MUST NOT allow a query that reaches the declaration
records** (§11.1). No allowed `query` key may intersect any node's
declaration records, its `linkstate/*` or its `route/successor/**`. Since a
query is admitted only when an allowed key includes it, no admitted query
can then intersect them. `[Sc: security.md §4]`

**Added: a query is admitted by inclusion** (§11.2, Appendix B). Measured
on zenoh 1.10.1: under an allowed `@/*/router`, a query on `@/*/*` is
refused, and under an allowed
`@/*/router/status/plugins/storage_manager/storages/**`, one on
`@/*/router/**`, though each pair intersects. The router refuses at the
face the query arrived on, before routing it, and answers with the final
reply alone (`primitives/demux.rs`), so a refused GET never reaches the
admin space, and the asker sees it complete and empty, as it sees a
disabled admin space.

**Added: `scenarios/security.md` §4.** Under `deny`, beside no writer, a
generated block passes the tool's three reads, refuses its GETs of
`@/*/router/queryable/**`, `@/*/router/**` and `@/**`, and gives the
service principal nothing, and a recorder on `@/**` on the router's own
session hears only the three reads. Step 4 repeats `@/*/*` under 0.15's
grant: refused. The reference runs it as `zenkey-fleet`'s
`s4_the_admin_read_reaches_no_declaration_record` and
`a_query_is_admitted_by_inclusion_never_by_intersection`. The suite never
asks a declaration record beside a writer; the reproduction does.

**Changed: round 73's three findings** (zk2py round 73, PR #896, read
0.48 and 0.49 cold; F-253 to F-255, minor, none changing a verdict).
- **F-253: any node's records** (§4.2, §11.1). 0.48's MUST NOT named a
  router's records, `@/<zid>/router/…`, where Appendix B states the fact
  for a node. zk2py measured it on a peer: a GET of
  `@/*/peer/queryable/**`, beside its clients' churn, froze the peer in 5
  of 5 trials. Now §4.2's MUST NOT, and 0.50's own in §11.1, name the keys
  of any node, `@/<zid>/<whatami>/…`. The reference needs nothing:
  `UNDER_TABLES_LOCK` spells each family over every `<whatami>`
  (`@/*/*/…`), so `reaches_tables_lock` finds a peer's and a client's
  records, and the admin read meets none of them. Unit tests now pin both.
- **F-254: what the queryable on `@/**` can hear** (`scenarios/state.md`
  §12 Expected 3). It hears a read only once the router routes it on, and
  in all 19 of zk2py's freezes it never heard the read that froze the
  node. Expected 3 alone therefore passed a reader whose first read is
  hazardous, though Expected 2 failed it. Now Expected 3 says so, and a
  runner that knows how many reads the reader makes counts them heard.
  The reference's `s12_the_checks_reads_beside_a_router_declaring` now
  asserts the check's two reads a round, each heard, and nothing else.
- **F-255: std's lock policy** (Appendix B). std leaves the `RwLock`'s
  priority policy to the platform. The deadlock is Linux's futex lock,
  which makes a new reader wait behind a waiting writer, and every
  measurement here and zk2py's ran on Linux. Wording only: the MUST NOTs
  stand on any platform.

**Deliberately not changed.**
- **No grant for a user's own declaration read.** §4.2 lets a tool ask
  those keys on its user's word (zengui's `--admin-declared`). An
  enrollment field could grant them to one principal, but a GET of them
  freezes the router for every session through it, which no other grant
  of §11.1 can do. Through a router under a generated `deny` block such a
  tool reads nothing, and says the admin space did not answer. A
  deployment that wants the read runs it where nothing else declares, or
  adds the rule by hand, which `acl gen --check` reports as a difference.
- **Under `allow`, nothing changes.** The generator compiles no admin read
  there, and deny works by inclusion (§11.3), so no deny keeps a GET wider
  than every deny, `@/**` or `@/*/router/**`, off the records without
  denying the tools' reads too. The narrowing protects a router under
  `deny`. A deny of every admin `query` for principals that hold no admin
  read would keep those principals off; it is left for a round of its own.
- **The messages and flows** (§11.2's table): the admin read is still a
  `query` on ingress and a `reply` on egress.
- **§4.2's rule** for tools stands; F-253 names its keys for any node.
- **The face's `admin` deny** (`link.v1` §2.6, `@/**` for the far
  principal) is unchanged: a far principal holds no admin read.
- **zenoh is not patched.** The upstream report stays a draft. Its fix,
  replies sent after the lock is dropped, would make the declaration
  records safe to grant again.
- **0.48's entry** keeps its words, "as a queryable on `@/**` hears
  them": it is history, and F-254's answer is above.
- zk2py (`impl/python/`) grants 0.15's keys until its next round. It
  already guards every node's records (F-253).

## 0.49 — 2026-10-26: three wordings from the final cold read of the watch-session line (round 72's F-250 to F-252)

zk2py round 72 (PR #892) was the final cold read of the line rounds 66–71
worked on: the watch session, its round trip and a reopen. It read 0.47,
§8.1 whole, Appendix B and presence §9 and §10 whole, and resolved F-248
and F-249. It filed three minor findings, each wording only: none
changes a verdict, a test or an implementation, in zk2py or the
reference. Every check of §1–§10 passes in every pairing, and the two
implementations agree on every verdict.

**Changed: whose timeout the interests timeout sits above** (§8.1;
F-250).
- **The gap.** 0.41's SHOULD asked for "an interests timeout above their
  timeout", meaning the GETs' timeout. 0.45's MAY lets a reader ask each
  GET with its own timeout at or above the interests timeout. Read word
  for word, a reader that takes the MAY breaks the SHOULD. zk2py's
  follower is one: interests 120 s, GETs 121 s. The SHOULD's reason, that
  long reads can then be complete, is about how long the reader waits.
- **Now.** The interests timeout sits above the longest the reader waits
  for a read. A reader that takes the MAY bounds that wait apart, and
  meets the SHOULD by it.

**Changed: which history figure passes the waits** (§8.1; F-251).
- **The gap.** 0.42 put zk2py's 3.2–3.9 s, a release build, "past the
  scenarios' 5 s wait and zenoh's 10 s interests timeout". Only the debug
  build's 23 s is. The slip was in round 66's F-233, and 0.42 took it
  over. This round measured 3.1–5.9 s in a release build under load: once
  in three past the 5 s wait, and never past the 10 s.
- **Now.** The debug figure is past both. The release figure is at the
  5 s wait. The SHOULD and its reason are unchanged: a history puts the
  population back into every round trip.

**Changed: a black box that prints nothing while its link is cut**
(presence §10 Expected 10; F-252).
- **The gap.** 0.47 said the period ensures "it prints at least once
  while the link is cut". A tool that prints only transitions, as
  `zenctl watchdog` does, prints nothing if it never sees the move, and
  then "its first output after the cut" names nothing to judge. zk2py's
  runner failed such a tool. The text gave no verdict.
- **Now.** The period ensures an evaluation while the link is cut. The
  first output after the cut must come while the link is cut. A tool that
  prints nothing then has not shown the move, and fails. zenctl prints
  unobservable 0.45–0.48 s after the cut in every run, so no verdict of
  either implementation changes.

**Deliberately not changed.**
- **No rule.** Every SHOULD and MAY stands as written. Only their wording
  and two figures move.
- **No further cold read of this line is planned.** Rounds 66–72 took
  §8.1's watch session from 0.41 to 0.49. The last three rounds found
  wording only, and none of their findings changed a verdict. 0.49's own
  wording is read by the next round that reads §8.1 for any other reason.
- **The profiles' "Written against" lines** stay at 0.40.

## 0.48 — 2026-10-26: an admin read that reaches no router's declaration records (zenkey #890)

zengui's boot asked the admin space for every session's declarations, and
its spray test hung in 3 of 40 runs eight at a time (#890; 4 of 40 when
measured again, 0 of 80 once it stopped asking). zenoh 1.10.1
answers a node's declaration records,
`@/<zid>/<whatami>/{subscriber,publisher,queryable,querier,token}/**`, in
`resources_data`, which holds the routing tables' read lock while it
replies, and each reply takes that lock again. A writer queued between two
replies, another face's declaration, interest or new session, waits on the
replying thread, which waits on it, and the node's routing stops for good.
`linkstate/*` and `route/successor/src/<zid>/dst/<zid>` do the same, and
zenoh's main has the same code. A reproduction with zenoh alone
(`docs/zk2/upstream/adminspace-reply-repro/`) froze the router in 135 of
135 trials that asked one of those keys, with a record to send, beside
another client's declarations, 107 of them at the first GET, and in 0 of
28 without a writer or on a key answered without the lock held across a
reply. zenoh 1.10.1 with the replies sent after the lock is dropped froze
in 0 of 138. §4.2's storages selector reached the same records.

**Changed: S4's check reads the storage manager's status subtree**
(§4.2).
- **The gap.** 0.11 named `@/*/router/**/storage_manager/storages/**`.
  Its `**` intersects `@/<zid>/router/queryable/**` and
  `…/subscriber/**`, and §4.2 said so: "the record of a queryable ending
  in `**`, such as an owner's `…/state/**`, intersects the selector and
  answers it". Each of those answers was sent under the lock. Beside 500
  subscribers and queryables ending in `**` and a client's churn, the
  reproduction's first GET of that selector froze the router in 10 of 10
  trials; beside 500 on concrete keys, which answer nothing, in 0 of 5.
- **Now.** `@/*/router/status/plugins/storage_manager/storages/**`. Every
  zenoh 1.x storage manager answers a storage's GET there (the admin
  space's `status/plugins/**` handler), and no `config/**` key answers a
  GET, so the reference reads every storage it read before. Beside the
  same 500 records, 0 of 5 trials froze.

**Added: what a tool does not ask** (§4.2). A tool MUST NOT ask a
selector that intersects a router's declaration records, its
`linkstate/*` or its `route/successor/**` unless its user asks for that
read. The reference asks them only so: zengui's declared-entities sweep
is behind `--admin-declared`, and `zenctl get` asks what its user types,
its help naming the hazard.

**Added: `scenarios/state.md` §12**, the MUST NOT's evidence
(`[Sc: state.md §12]`): S4's check reads, 200 times, beside an owner
whose state queryable ends in `**`, 400 more records ending in `**` and a
client declaring flat out. Every read finds the router and the storage,
a put and the owner's S4 answer cross the router within 2 s after each,
and no selector the reads asked reaches a declaration record, as a
queryable on `@/**` hears them. The reference runs its safe half as
`zenkey-fleet`'s `s12_the_checks_reads_beside_a_router_declaring`: 96 of
96 runs passed eight at a time, the slowest put 68 ms and the slowest S4
answer 82 ms. The hazardous half is the reproduction's, never a suite's.

**Added: Appendix B's fact**, with the root document, metrics and
plugins' status answered without the lock held across a reply.

**Deliberately not changed.**
- What a storage is (0.15, F-86), who answered (0.12–0.13) and every
  verdict of the check.
- `@/*/router`, which the check reads first: the root document is
  answered without the lock held across its reply.
- §11.1's admin-read grant, `@/*/router` and `@/*/router/**`. It permits
  the declaration records' GETs; narrowing it would let a router refuse
  them, and is left for a round of its own.
- No rule for zenoh: the upstream report is drafted
  (`docs/zk2/upstream/adminspace-reply-under-tables-read-lock.md`), not
  filed.
- zk2py (`impl/python/`) reads 0.11's selector until its next round.

## 0.47 — 2026-10-26: the period a black box is sampled at, and the first read a reader can time (round 71's F-248 and F-249)

zk2py round 71 (PR #889) read 0.46 cold and resolved F-245 to F-247. It
measured again beside 10,000 tokens: a session's first read took
3.13–3.91 s and a later read 0.47–0.50 s. The round trip after each of
three successive reopens took 3.43–4.54 s, and the next 1.6–1.9 ms. It
filed two findings, a minor point and a gap. Wording only; no fixture,
no verdict and no behaviour changes.

**Changed: a reader can time one first read, its seed** (§8.1; F-248,
minor).
- **The gap.** 0.46 said "a reader that times its own reads as it runs
  sees only later reads". A reader's seed, on a session that has not read
  the population before, is a session's first read, the cost the SHOULD
  names. zk2py's follower seeded in 3.1–3.9 s, and its next read took
  0.47–0.49 s. "Only" could lead a reader to drop the one measure it has.
- **Now.** A reader that sizes the wait from its own later reads sizes it
  too short. Its seed is the first read it can time. The round trip after
  a reopen ran to 4.54 s beside seeds of up to 3.91 s, so a wait sized
  from a seed keeps a margin. The SHOULD stands.

**Changed: a black box is run with its output's period below the cut**
(presence §10 Expected 10; F-249, gap).
- **The gap.** 0.46 judged a black box on "every address it followed
  unobservable from the cut". A tool's output can come once a period:
  `zenctl watchdog` prints a transition only when it evaluates, once
  every `--every`, 5 s by default. Beside 2,000 tokens, its link cut for
  1 s:
  - at `--every 0.5`, it printed unobservable 0.47–0.50 s after the cut,
    before the heal;
  - at 2 s, it printed unobservable at 1.91 s, after the heal;
  - at 5 s, it printed nothing after the cut, so its output said ok
    throughout, though it never read down.

  The step set no period, so one tool could pass, fail or be argued
  either way. 0.46's 0.41–0.49 s were measured at `--every 0.5`, which it
  did not say.
- **Now.** A tool run as a black box is run with its output's period at
  most half the cut, so that it prints at least once while the link is
  cut; zk2py runs `zenctl watchdog` at `--every 0.5` beside the 1 s cut. It is judged on
  what its output shows, from its first output after the cut until a
  complete read after the heal: every address it followed unobservable,
  never down, and its read complete within 30 s of the heal.

**Deliberately not changed.**
- **No new rule.** The SHOULD stands as 0.44 wrote it. Only how a reader
  sizes it, and how a black box is sampled in §10, are said.
- **zenctl's default `--every`** stays at 5 s. A watchdog that prints
  nothing during a 1 s cut never claimed the crowd was there. What it
  leaves out is a scenario's question, not a defect: its next evaluation
  reads what the cut left.
- **The profiles' "Written against" lines** stay at 0.40.

## 0.46 — 2026-10-26: what a black box is judged on, and which read the round trip after a reopen costs (round 70's F-245 to F-247)

zk2py round 70 (PR #887) read 0.45 cold and resolved F-241 to F-244. It
confirmed 0.45's facts by measurement. The first round trip after a
reopen waited 148–154 ms beside 2,000 tokens and 3.80 s beside 10,000,
and the next 0.6–1.7 ms. Asked once the telling was over, the first took
about 1–2 ms. A GET whose own timeout equals the interests timeout ends
at the interests timeout. It filed three findings: one gap and two minor
points. Wording only; no fixture, no verdict and no behaviour changes.

**Changed: a black box in §10 step 10 is judged on what its output
shows** (Expected 10; F-245, gap).
- **The gap.** 0.45 judged a tool run as a black box "on its read complete
  within 30 s of the heal alone". That dropped a verdict a black box does
  show: every address it followed is unobservable from the cut, never
  down, which §8.1 asks of every reader after a move. As written, a tool
  that read the crowd down at the cut, then ok again, passed. zk2py's
  runner never judged zenctl on the 30 s alone. The wording was its own
  proposal in round 69.
- **Now.** A black box is judged on what its output shows: every address
  it followed unobservable from the cut, never down, and its read complete
  within 30 s of the heal. The counts are not asked of it. zk2py measured
  zenctl unobservable 0.41–0.49 s after the cut.

**Changed: the cost is a session's first read** (§8.1; F-246, minor).
- **The gap.** The SHOULD sized the wait after a move as "about what a
  read of the population costs", and 0.45's F-243 figure was taken on a
  session that had read the population before. Measured by zk2py
  (zenoh-python 1.10.1, release, beside 10,000 tokens in `ns`):
  - a session's first read took 3.3–4.2 s, on 11 fresh sessions;
  - a later read took 0.52–0.58 s;
  - a read after a reopen was a later read, 0.55 s;
  - the round trip after a reopen took 3.7–4.9 s, about a first read.

  A reader that sized its wait from its own later reads would wait 7–9
  times too short. Behind a read its own timeout ended, the next round
  trip waited 266–280 ms on a session that had read before, and 2.6–3.4 s
  after the session's first read.
- **Now.** The SHOULD names a session's first read, with zk2py's figures,
  and the F-243 figure gives both cases. The rules are unchanged.

**Changed: which of zk2py's readers asks its GETs at the interests timeout**
(§8.1; F-247, minor). 0.45 said "zk2py does so for its round trips and
reads". Only its follower does. Its profile readers ask each GET with the
caller's wait as its own timeout, as their texts, written against 0.40,
let them. Now it reads "zk2py's follower".

**Deliberately not changed.**
- **No new rule.** The SHOULD and the MAY stand as 0.44 and 0.45 wrote
  them. Only what they cost and who follows them are corrected.
- **The reference's wait after a move** is `--timeout` or the monitor's
  5 s, whichever is larger. A round trip not back by then runs on and is
  taken up, so a short wait costs a possibly incomplete read, never a
  second GET.
- **The profiles' "Written against" lines** stay at 0.40.

## 0.45 — 2026-10-26: which round trip a reopen costs, and what taking up a GET means (round 69's F-241 to F-244)

zk2py round 69 (PR #885) read 0.44 cold, resolved F-238 to F-240, and
filed four findings: one measured contradiction, a minor wording point and
two gaps. It also ran round 68's watchdog run again against the fixed
reference: a debug `zenctl watchdog` beside 10,000 tokens read ok 25–27 s
after the heal, in 3 of 3 runs, with none of zenoh's `Unknown interest`
lines. Wording only; no fixture and no verdict changes.

**Changed: only the first round trip after a reopen waits for the
population** (§8.1; F-241, contradiction).
- **The gap.** 0.44 said the watch session's round trip is one round trip
  at any population "only until its transport first moves", and 0.42's
  bullet "until its transport moves, when it waits for the population".
  Read as written, every round trip after the first move waits for the
  population. Measured by zk2py (zenoh-python 1.10.1, release; round trips
  asked one after another, the link cut and healed): beside 10,000 tokens
  the first after the reopen took 3.7–4.2 s and the next three 0.8–1.7 ms;
  beside 2,000, 145–146 ms, then 0.3–0.8 ms. 0.44's own "Deliberately not
  changed" said it right: paid once at each reopen.
- **Now.** One round trip at any population but for the first after each
  reopen of its transport, which waits for the reopening's telling; once
  that has been sent, the next is one round trip again. 0.42's bullet says
  the same.

**Changed: a wait that ends first takes up the round trip in flight**
(§8.1; F-242, minor).
- **The gap.** The first SHOULD said a reader whose wait ends first "makes
  the round trip again", and the next bullet said not to ask one beside
  one in flight but to take it up. §10's Expected 10 read it the second
  way.
- **Now.** It reads possibly incomplete and, before its next read, takes
  up the round trip in flight, asking another only once that one has ended
  without standing. That is what both implementations do.

**Changed: what in flight means, and a GET its own timeout ends**
(§8.1, Appendix B; F-243, gap).
- **The gap.** "The next that needs one takes up the one in flight, its
  caller's wait or its own having ended" could read "its own" as the GET's
  own timeout. A GET that its own timeout ends cannot be taken up: zenoh
  hands it an error reply, `Timeout`, and its final reply, and nothing
  after them (`api/session.rs`, `liveliness_query`). Its router answers it
  in full all the same. Measured by zk2py beside 10,000 tokens: a GET asked
  on that session meanwhile took 258–266 ms, against 6–10 ms on a quiet
  session.
- **Now.** The wait that ends first is the caller's or the reader's own.
  In flight is at the reader: from the GET's ask until its final reply
  reaches the reader. A GET its own timeout ends is over for the reader
  and cannot be taken up, and the text gives its cost. A reader MAY ask
  each GET with its own timeout at or above its session's interests
  timeout and bound its own wait apart, so that none ends before it can
  take it up. zk2py does so for every GET of its follower. The reference
  does so for its round trip, and its presence feed asks a read with the
  reader's timeout and backs off, 1 s at first, after one that runs to it.
  Appendix B gains the fact.

**Changed: §10 step 10's counts are the reader's own** (F-244, gap).
- **The gap.** Expected 10's "asked one", "one round trip after the
  reopen" and "never a read beside one in flight" can only be counted at
  the reader's own sessions. zenoh tells a router nothing of a GET given up
  on, so no router or link can tell it from one waited for. The step's
  "giving up on the first three at once" needs an interface a tool's
  command line does not offer. Its "caller … may drop the call in flight"
  tests nothing for a reader whose reads do not run on its caller's call.
- **Now.** The four round trips go through the reader's own interface, and
  that half is not run for a tool run as a black box. A reader whose reads
  do not run on its caller's call has its own waits, each ended after
  20 ms, stand in for the dropped calls. Every count is the reader's own,
  as step 6's are. A tool run as a black box is judged only on its read
  being complete within 30 s of the heal, which zk2py's runner already did
  for zenctl.

**Deliberately not changed.**
- **No new MUST or SHOULD.** The SHOULD NOT reads as 0.44 meant it. The
  one new rule, a GET asked with its own timeout at or above the interests
  timeout, is a MAY: a GET its own timeout ends costs its router work and
  the next GET a wait, but not the reader's honesty. A read that runs to
  its own timeout is still possibly incomplete.
- **The reference's reads** keep the reader's timeout. A read that runs to
  it is retried after a back-off, so at most one more GET waits behind
  each, which is the cost F-243 measured.
- **The profiles' "Written against" lines** stay at 0.40.

## 0.44 — 2026-10-25: a watch session's reopen beside a population (#882, round 68's F-238 to F-240)

zk2py round 68 (PR #881) read 0.43 cold and filed three findings, and
measured what F-239 rests on: a watch session's transport that opens
again tells its subscribers without history every token they match, and
the round trip after it waits for them. Its run of a debug zenctl beside
10,000 tokens never read `instance-gone` ok again after a 3 s cut (#882).
The reference reproduced both and found why zenctl did not recover: its
loop dropped the presence re-read in flight four times a second, and
zenoh answers a GET its caller drops in full, so reads piled up at the
router and none was ever folded. Fixed in the reference (WF); measured in
`scenarios/presence.md` §10, step 10 new.

**Changed: what a move leaves, and what the round trip after it costs**
(§8.1; F-239).
- **The gap.** 0.42 gave the move rule's reason as "a token withdrawn
  then, or one declared then, of which a subscriber without history is
  never told", and called the watch session's round trip "one round trip
  at any population". Measured by zk2py (zenoh-python 1.10.1, release) and
  the reference (Rust, debug and release): when the transport opens again
  a subscriber without history is told every token it matches, one
  declared while the link was down included, and a token withdrawn then
  is never told. The round trip after the reopen ends after that telling:
  beside 10,000 tokens 3.2–4.7 s (zk2py) and 3.9–4.1 s (the reference,
  release), 24 s (debug), against 41–66 ms at the session's start; beside
  2,000, 134–151 ms (release). zenoh's client declares each interest of
  its session again in `CurrentFuture` mode at a reopen, whatever its
  mode (`hat/client/interests.rs`, `repropagate_interests`).
- **The rule stands; its reason is corrected.** While the transport is
  down nothing is heard: a token withdrawn then is never told, and one
  declared then is told at the reopen, unordered with the reader's reads.
  So what the reader held is unconfirmed from the move until a complete
  read after a round trip that stands, as 0.42 said.
- **New: the round trip after a move waits for the population.** "One
  round trip at any population" holds until the transport first moves. A
  reader SHOULD wait for the round trip after a move, and run its
  interests timeout, above that time at its population, about what a read
  of it costs.
- **New: one round trip, and one read, at a time.** zenoh 1.10.1 tells a
  router nothing of a liveliness GET whose caller drops it, times it out
  or cancels it (`api/session.rs`), so the router answers it in full, and
  after the interests timeout the client logs every late reply `Unknown
  interest`. A reader SHOULD NOT ask a round trip while one it asked since
  its watch session's transport last moved is in flight, nor a read while
  one of the same scope is: the next that needs one takes it up. This is
  #882: the reference's watchdog dropped its re-read at every wake of its
  loop, beside 10,000 tokens whose read takes 0.5–3 s; 450 reads were asked
  in 120 s and none folded, and after 120 s its stderr carried zenoh's
  `Didn't receive DeclareFinal … Timeout(120s)!` (139 in 300 s) and
  `Unknown interest` (700,070).
- **Measured, the fix** (`zenkey::presence::Barrier`: one round trip per
  transport state on a task of its own, shared by every waiter;
  `PresenceFeed` and zenwatch's ledger: a re-read's round trip and read on
  tasks that outlive the call): beside 10,000 tokens, complete again
  4.4–4.5 s after the watch session's reopen in a release build; the
  fleet's watchdog ok 5–6 s after the heal (release, 1 s ticks) and
  28–29 s (debug), where it never was. Step 10's reader, its call dropped
  every 20 ms beside 2,000 tokens: one round trip and one read after the
  reopen, complete 1.3–4.5 s after the heal, 24 of 24 runs; before, no
  read folded in 30 s.
- Appendix B gains both zenoh facts. An upstream report is drafted, not
  filed: `docs/zk2/upstream/liveliness-get-dropped-is-answered-in-full.md`.

**Changed: §10 step 6's stall, for a reader that makes no read while no
round trip stands, and the interests timeout's owner** (F-238).
- **The gap.** 0.43 ended the stall at the reader's first seed. §8.1 does
  not oblige a reader to seed while no round trip stands, and one that
  carries the cut-off caution over to a round trip that ran out makes no
  seed until one stands, which under the stall never happens. And the
  step gave the 300 ms interests timeout to the link; it is the watch
  session's.
- **Now.** The stall ends at the reader's first seed, or, for a reader
  that makes no read while no round trip stands, when its first round
  trip has run out under the 300 ms interests timeout; the timeout is the
  watch session's. Expected 6 is unchanged. Both implementations seed
  after a round trip that ran out, so neither run moves.

**Changed: a round trip ended at the interests timeout reads as not
standing** (§8.1; F-240).
- **The gap.** The MUST read a round trip that ended at the interests
  timeout "as not made". Elsewhere in §8.1 and §10 a round trip or a read
  "made" is one asked, and "not made" one never asked (Expected 9: "makes
  no round trip, asking no liveliness GET"); Expected 5 calls the same
  round trip "not standing".
- **Now.** "As not standing": it was asked, and it establishes nothing.
  §8.1's other use of the phrase for it, a history's round trip past the
  interests timeout, says so too. Every other "made" and "not made" in
  §8.1 and §10 already meant asked and never asked, and no doc comment or
  message of the reference quoted the phrase; the reference's `settle`
  and `Barrier` read such a round trip as not established.

**Also, outside the text** (round 68): zenctl worded a read ended at the
interests timeout as one that "ran to its timeout … raise --timeout to
ask again". Its reports that keep only `complete` now name both bounds,
the interests timeout by its key, and a view that holds the read says
which (`zenkey::presence::AT_INTERESTS_TIMEOUT`).

**Deliberately not changed.**
- **The move rule.** A move still unconfirms what the reader holds at
  once, before any read (0.42, F-229): the reopen's telling is unordered
  with the reader's reads, and a withdrawal while the link was down is
  never told, so a token told at the reopen is evidence it is held, never
  evidence of what went.
- **No new MUST.** The two new rules are SHOULDs: a reader that waits less
  for its round trip still reads honestly, possibly incomplete, and one
  that abandons a read costs its routers work and itself its progress,
  not its honesty.
- **A watch session in no namespace, without history** (0.42, F-233)
  stands: a history pays the population at every round trip, where this
  pays it once at each reopen.
- **Step 6's counts** stay the readers' own; the reference still makes
  four round trips in all there.
- **The profiles' "Written against" lines** stay at 0.40.

## 0.43 — 2026-10-25: two of §10's steps worded for any reader (round 67's F-236 and F-237)

zk2py round 67 (PR #879) read 0.42 cold, resolved F-227 to F-235, and
filed two minor findings, both on `scenarios/presence.md` §10's wording.
No rule changes.

**Changed: step 6's stall, by its event alone** (F-236).
- **The gap.** Step 6 ends the stall "until the reader's first seed has
  been read", then states what that takes, "two round trips have run out,
  the start's and the seed's". That is the reference's count: its reader
  makes a round trip at its start and another before its seed. zk2py's
  makes one before each read, so its start's round trip is its seed's,
  and when its first seed was read one had run out (302 ms; the stall
  304–308 ms). A runner ending the stall at two would end it, for such a
  reader, after its retry's seed, not its first.
- **Now.** The stall ends at the event; by then every round trip the
  reader asked before that seed has run out, how many being the reader's
  own (two for the reference, one for zk2py). Expected 6 is unchanged:
  it never counted them. The reference's measurement (four in all, two
  before the first seed) stands as a measurement.

**Changed: step 9's round trip waits 2 s and is cut 150 ms in** (F-237).
- **The gap.** The Setup's round trip waits 5 s, step 9 stated no wait,
  and Expected 9 says "well before its 2 s". The verdict holds under any
  wait (both implementations' came back at the cut, 151–152 ms in), but a
  runner could not tell which the step meant.
- **Now.** Step 9 says it: a 2 s wait, the link cut 150 ms into it, as
  the reference and zk2py both ran it.

**Deliberately not changed.**
- **§8.1** and every rule: both findings are a step's wording, and no
  verdict differed between the implementations.
- **The profiles' "Written against" lines** stay at 0.40.

## 0.42 — 2026-10-25: a watch session on the wire keys, and round 66's findings (#875, WD)

zk2py round 66 (PR #876) read 0.41 cold and filed F-227 to F-235, all on
§8.1, §9 and §10. F-233 is #875's own subject: in a namespace, 0.41 offered
a watch session with history and one in no namespace on the wire keys as
equals, and the first brings the population back into every round trip.
The reference's tools now take the second (`zenkey_fleet::WatchSession`,
`open_watch`), measured below. Every finding is answered here, each by a
change or a reason it stands.

**Changed: in a namespace, a watch session in no namespace on the wire
keys** (§8.1; F-233).
- **The gap.** 0.41's "keeps history, or watches the wire keys" did not
  weigh the two. With history the round trip waits for the population:
  23 s beside 10,000 tokens (the reference, debug), 3.2–3.9 s (zk2py,
  release), past the scenarios' 5 s wait and zenoh's 10 s interests
  timeout, where 0.41's own MUST makes it not made.
- **Measured** by the reference: beside 2,000 tokens in `ns`, a watch
  session in no namespace, its subscriber without history on
  `ns/zk2/*/*/@zk/instance/*`, made its round trip on
  `ns/zk2/*/*/@zk/settle` in 1.2 ms and heard a crowd token withdrawn
  (§10 step 8, new); beside 10,000 in `ns`, through the tools' wiring, in
  44 ms (`zenkey-fleet/tests/watch_scale.rs`). In `ns` with history: 634 ms
  beside 2,000 (step 4).
- **The rule.** A reader that follows presence in a namespace SHOULD hold
  its watch session in no namespace, its subscribers without history and
  its round trip on the wire keys, the namespace in front; it strips the
  namespace from what it hears, and counts a key outside it, never folding
  it. One that keeps history in the namespace SHOULD run its round trip's
  wait and its interests timeout above the history's time. The grants are
  unchanged: the wire keys are what a namespaced session sends, and what
  §11 compiles under the namespace (a test over the walkthrough's plan,
  `zenkey-fleet/tests/acl_plans.rs`). A watch session in no namespace makes
  no GET of the deployment's keys: there they would be the bus root's.

**Changed: no round trip through a watch session cut off** (§8.1; F-228).
- **The gap.** A round trip is a liveliness GET whose answer is
  discarded, and the cut-off rule was written for reads: through a session
  cut off zenoh answers it at once, final reply alone, which read by the
  text as written stands. zk2py measured it in 0.2–3 ms, 10 of 10.
- **Measured** by the reference (§10 step 9, new): through a watch session
  cut off no round trip is asked and none stands; one cut while it waits
  comes back at the cut, 152 ms into a 2 s wait, zenoh's own with the final
  reply alone and no error reply, the reference's not standing. The
  reference already checked the links before and after (`zenkey::presence::settle`).
- **The rule.** A round trip through a watch session that holds no link,
  or held none when it ended, does not stand, whatever its replies say; a
  reader checks the links before and after, asks none through a session
  cut off, and makes it when the transport opens.
- **And with it** (F-227's first point): a reader whose watch session is
  cut off follows nothing, so it SHOULD NOT make a read it would follow
  from it, whatever its reading session's links; it reports the read not
  made, its reason the watch session's. The reference did so already
  (`PresenceFeed`, the token ledger).

**Changed: a move unconfirms what the reader holds, and "a seed" is every
read** (§8.1; F-229).
- **The gap.** Through a cut, the owner's token was never told to a
  subscriber without history, so nothing was heard withdrawn, and the
  re-read was not made, which removes nothing: a reader doing only what
  0.41 said read the owner up throughout the cut (zk2py: every sample over
  1.5 s), where §10 Expected 6 said unobservable. An address read down
  before the move is no longer followed either.
- **What the reference did.** Its feed owed a re-read at once at the move
  and held what it held meanwhile: a cut was unobservable once the re-read
  found the watch session cut off, a reconnection after one barrier and
  one read. It now unconfirms at the move itself: `LivePresence::moved`
  (`PresenceBasis::Moved`, a `moved` transition source), the alarm
  reader's loss (`AlarmLoss { stalled: true }`), the token ledger's
  `TokenBasis::Moved`; telemetry already folded the move as a loss.
- **The rule.** From the move until a complete read made after a round
  trip that stands, every token and absence the reader followed through
  the watch session is unconfirmed: an address unobservable, never up or
  down on what was held before. And "a seed made while no round trip
  stands" is now "a read, a seed or a re-read". §10 Expected 6 says both;
  the reference's step 6 checks the owner unconfirmed by the move itself.

**Changed: an interests timeout the reader cannot read, and where a read's
time starts** (§8.1; F-232).
- **The gap.** The read carries no sign of the interests timeout, so the
  MUST needs the session's value, which zenoh-python 1.10.1 cannot read
  back from an open session; and the text did not say where the time is
  counted from.
- **The rule.** The time is counted from before the GET is asked to its
  final reply. A reader that cannot read the value SHOULD open the session
  itself with one it sets; a session it is handed and cannot read, it
  takes at zenoh's 10 s, which holds only when the session states none,
  and it says its reads' completeness rests on that. The reference reads
  the value from `Session::config()`, and counts from before the GET is
  asked (`zenkey::presence`, `get`).

**Changed: §10's setup and steps** (`scenarios/presence.md` §10; F-227,
F-230, F-231, F-234).
- **F-227.** The reader under test's watch session reaches R1 through the
  link and its reading session directly, as the reference runs it; the
  stall lasts from before its subscribers until its first seed is read,
  two round trips run out under the 300 ms interests timeout (603 ms for
  the reference). With the watch session alone on the link, "a read not
  made" at the cut holds by the new rule above.
- **F-230.** Expected 4: "by then zenoh has delivered all 2,000 tokens to
  the subscriber", a binding that runs each callback on a thread of its
  own possibly still handing them over.
- **F-231.** The crowd is in `ns`, and step 5 reads the steps' own system,
  `zk2/s10/*/@zk/instance/*`, never the crowd's: a read beside the
  population may run past 300 ms for its size alone. Step 4's watch
  sessions are in `ns` with the crowd; step 7 subscribes to `s10`'s tokens.
- **F-234.** Step 7: a fresh watch session for each subscriber, and a fresh
  token each time. One session holding a history subscriber is told the
  token and delivers its withdrawal to every subscriber it holds (zk2py,
  5 of 5); the reference ran one session per subscriber already.

**Changed: §9's miss is a race, nearly always lost** (`scenarios/presence.md`
§9, Appendix B; F-235).
- **The contradiction.** §9 Expected 2 and Appendix B said the GET at once
  beside a history subscriber misses "every time"; zenoh-python 1.10.1
  held the token in 2 of 60 trials beside the reference's owner and 5 of
  60 beside zk2py's.
- **Now.** Step 2 runs ten times on fresh sessions, and Expected 2 asks
  the miss in one run at least, nearly always: the session's own answer
  can win the race, and a GET that holds the token proves nothing safe.
  Appendix B gives both counts. The reference's step 2 missed 10 of 10,
  and asserts one miss at least.

**Deliberately not changed.**
- **The namespace rule stays a SHOULD**, beside the history option: a
  reader at a small population, or one whose grants or deployment keep it
  in the namespace, may keep history and pay for it, by the new SHOULD on
  its waits.
- **No key is reserved and no grant shape changes** (§1.1, §11.1): the
  wire keys are a namespaced session's own on the wire.
- **The runtime's owner-side watches** (an archive's owners, `desired.v1`'s
  target, `redundancy.v1`'s candidate) are unchanged: each watches one
  address's handful of tokens, so their history costs a few tokens, and
  they run on a session the application hands in.
- **"Complete" keeps its conditions** (0.37 to 0.41). A read made while
  the watch session is cut off is not made, a reason beside the reading
  session's own; the move's unconfirming is a reader's state, not a
  read's.
- **The profiles' "Written against" lines stay at 0.40**: none names the
  watch session's namespace or a move.

## 0.41 — 2026-10-25: a watch session's round trip at a population (#851, WB)

#849 (PU) found that a reader's round trip on its watch session, a
liveliness GET of the subscribers' own selector, outlasted the fleet's 5 s
cap beside 10,000 tokens, so the seed went without it: the race 0.37's
round trip exists to close. Measuring it (zenoh 1.10.1, the reference, a
debug build) showed that the cost is not the GET's own tokens. Its final
reply follows the subscribers' history, which took 23 s beside 10,000
tokens; the "about 10 s" was zenoh's own interests timeout ending the GET
with no error reply. Three facts went into §8.1 and Appendix B, each run by
the new [`scenarios/presence.md`](scenarios/presence.md) §10.

**Changed: the round trip's GET need not match the subscribers'
selectors** (§8.1, Appendix B).
- **Measured.** A GET of `zk2/*/*/@zk/settle`, a key no token holds, made
  at once after a subscriber on a link held stalled 150 ms, was still
  waiting when the stall ended, and the withdrawal after it was heard in
  10 of 10 runs; without it, missed in 3 of 3. The same through R2, its
  client's interest resolved there: 10 of 10, and 3 of 3. Under load, no
  stall, 8 at once beside 300 tokens: 0 of 160 missed with it, 13 of 160
  without. zenoh's code agrees (`dispatcher/interests.rs`: a session's
  interests are handled in turn, the subscriber's registered and its
  history sent before the GET's final reply; `hat/router/interests.rs`: a
  router resolves a client's interest itself).
- **The key** is `…/@zk/settle` under the subscribers' presence subtree,
  so a grant that admits them admits it; one access control refuses is
  still ordered (5 of 5: zenoh answers it at ingress, in turn).

**Changed: the watch session's subscribers SHOULD have no history, except
in a namespace** (§8.1, Appendix B).
- **Measured.** Beside 2,000 tokens the round trip after a subscriber
  without history took 1.4 ms and carried nothing; with history, 615 ms,
  every token heard by its end. Beside 10,000: 6 ms, and 23 s. A token
  declared before a subscriber without history, withdrawn after the round
  trip, is heard: the router tells the withdrawal by key
  (`hat/broker/token.rs`).
- **The namespace.** A session in a namespace does not strip it from that
  key (`routing/namespace.rs`), so its subscriber without history never
  hears the withdrawal; with history it does, and so does a session in no
  namespace on the wire key (§10 step 7). A watch session in a namespace
  keeps history, or the reader watches from no namespace.
- **A round trip stands until the watch session's transport moves**: a
  reconnection re-declares the subscribers unordered with the other
  session's reads, and a subscriber without history hears no withdrawal
  at a link's drop of a token it was never told of. A reader makes the
  round trip again and reads again when the transport closes or opens,
  and reads a seed made while none stands as possibly incomplete (§10
  step 6).

**Changed: a read that runs to its session's interests timeout is not
complete** (§8.1, Appendix B).
- **Measured.** zenoh 1.10.1's runtime ends a liveliness GET its routers
  have not finished at `routing/interests/timeout` (10 s by default),
  with the final reply alone and no error reply. A read with a 110 s
  timeout beside 10,000 tokens came back at 10 s holding 6,121 of them;
  under a 120 s interests timeout the same read was whole, in 22 s. A
  stalled read under a 300 ms interests timeout ended at 300 ms (§10 step
  5).
- **The rule.** A reader MUST read a read whose time reached its
  session's interests timeout as possibly incomplete, and a round trip
  ended there as not made; one whose GETs may wait longer SHOULD raise
  it. The reference's tools run with 120 s.
- `docs/zk2/upstream/liveliness-get-ends-at-interests-timeout.md` drafts
  the upstream report, not filed.

**Deliberately not changed.**
- **The round trip stays a SHOULD**, with what serves it unchanged in
  substance: "a liveliness GET there whose answer it discards" already
  allowed any key. The new bullet says one that matches no token serves,
  and what that costs.
- **"Complete" keeps its other conditions** (0.37, 0.38, 0.40): how the
  read ended, its session never having held a liveliness subscriber, its
  links held. The interests timeout is one more way a read ends without
  its routers' final reply, read as the timeout's error reply is read.
- **No key is reserved** in §1.1: `…/@zk/settle` is not a token form, and
  nothing is declared or answered on it. A reader may ask any key no token
  holds.
- **Appendix B's "a GET the routers finished ends with no error reply"
  stays**: true of every GET that ended before the interests timeout,
  which the new fact bounds.
- **The profiles' "Written against" lines stay at 0.40**: none names the
  round trip's key or a watch's history. `desired.v1` and `redundancy.v1`
  cite the round trip as core §8.1's, which it still is.

## 0.40 — 2026-10-25: what `redundancy.v1`'s runtime measured (#841, RB)

The second implementation read `redundancy.v1` 0.1 and core 0.39 cold
(zk2py round 56, PR #855) and filed F-199 to F-209, all accepted on #841.
Two of them are facts about zenoh that the profile's election rests on, and
the maintainer asked that the reference measure each in Rust before the
core states it (#841's answers). Both reproduced. They are §8.1's, as
reading presence is, and change no rule a reader already follows: the
first is an implementation note, the second says what a complete read
covers. No fixture case changed, and none is added: each is a fact about a
bus.

**Changed: a read on a token's own session answers that token itself**
(§8.1, Appendix B; F-204).
- **The gap.** `redundancy.v1` 0.1 let a candidate read the claim set on
  the session holding its claim. zk2py measured that a session's
  liveliness read returns the session's own tokens even through a router
  that refuses the read, so the candidate's check that the read holds its
  own claim, the one thing that tells a refused read from a lone
  candidate's, never sees a refusal there. §5 step 3 of its scenarios
  failed that way, the instance serving through the refusing router.
- **Measured** by the reference on zenoh 1.10.1: through a router whose
  access control denies `liveliness_query` on ingress, the holder's read
  was complete and held its token, and another session's the same read
  complete and empty, five times of five
  (`zenkey/tests/presence.rs`,
  `a_refused_read_on_a_tokens_own_session_still_returns_it`).
- **The note.** A read on a token's own session says nothing about the
  bus for that token; a reader that must see its own token as the bus holds
  it reads on a session that does not hold it. `redundancy.v1` 0.2 makes
  that a MUST of its candidates (its §2.5 step 1).

**Changed: what a complete read covers** (§8.1, Appendix B; F-206).
- **The gap.** A complete read was defined by how it ended and by its
  session, never by what it can reach. zk2py measured two peers behind one
  router, neither listening: one's read of the other's token was complete
  and empty every time for 15 s, while a client of the router read it. A
  candidate that is such a peer reads a vacancy beside a live incumbent.
- **Measured** by the reference on zenoh 1.10.1, against its source: a
  router's `auto` gateway puts its peers in one region, whose members it
  expects to be linked to each other, and propagates no token from one of
  them to another (`hat/peer/token.rs`, `propagate_token`). The answer's
  `routing.router.peers_failover_brokering` is deprecated in 1.10.1, read
  and ignored (`zenoh-config`), so its default changes nothing. Two peers,
  neither listening, with gossip on and with it off: the reader's read was
  complete and empty in six reads over 3 s, while a client of the same
  router read the token. Both listening, and gossiping through a router
  that gossips (zenoh's default): they linked, and the token was read
  (`a_peers_read_through_a_router_misses_an_unlinked_peers_token`).
- **The rule.** A read is complete only for the tokens its routers'
  clients and its linked peers hold. A peer that other peers cannot link
  to reads none of theirs, and its complete read establishes no absence of
  them. A reader that concludes absence of a peer's token SHOULD be a
  client of a router, or a peer linked to that peer; `redundancy.v1` 0.2
  makes it a MUST of its candidates and the tools that read them.
- **Appendix C** lists `profiles/redundancy/scenarios.md` §5, whose peers
  link (step 1) and whose reads go on a session apart from the claim
  (step 3).

**Deliberately not changed.**
- **"Complete" keeps its definition** (0.37, 0.38): how a read ended, its
  session never having held a liveliness subscriber, its links held before
  and after. The new bullet says what such a read covers; it adds no check
  a reader can make of its own read, since nothing on the session says
  which peers it is linked to.
- **No MUST for the core's readers.** Which sessions a reader runs, and
  whether a deployment's peers link, are a deployment's, and the profile
  that elects by presence states its own MUST. The SHOULD is for every
  other reader.
- **F-201** (a crash seen at once when its kernel closes the links) needs
  no core change: Appendix B already says both a link that closes and one
  that goes silent. `redundancy.v1` 0.2 cites it.
- **F-202** (a put's and a token's order at a subscriber) needs none
  either: §8.2's order is observed by a GET at the token, as
  `presence.md` §1 already observes it, and `redundancy.v1`'s scenarios
  now say so.

## 0.39 — 2026-10-24: what `redundancy.v1` needed of the core (#841)

`redundancy.v1`'s first text (#841, RA) is the profile the core has left
exclusivity to since 0.1: "election and fencing belong to
`redundancy.v1`" (§6), and O1's at most once holds only while one
instance serves (spike S6). The core already had a standby, without a
mark: §6 said it "exposes no exclusive resource, and declares no
interface token for an interface it exposes nothing of", and O3 that it
declares no operation queryable. Its descriptor listed every interface
the instance implements, exposure is compact (§3.3), and so a standby's
listing claimed the interface's resources exposed: the shape §8.1 calls
"an exposed interface with no token", which the reference doctor's
`token-missing` reports, and the standby that `hostid.v1` §2.12 cannot
tell from a twin. No fixture case changed; six are added, five
descriptors and one contract. The number follows 0.38, which answers the
second implementation's round 54 on 0.37's presence reads; 0.39 changes
none of 0.37's or 0.38's reading rules.

**Changed: the standby mark (§3.3, §6).**
- **The rule.** An interface entry of the descriptor MAY carry
  `"standby": true`: the instance implements the interface, lists it, and
  serves none of it now. Absent is serving, and `false` written out the
  same, as a role's `optional` is (0.10). §6 defines the standby by it:
  it exposes none of the interface's resources, declares none of its
  operation queryables, `unavailable` ones included, and holds none of
  its interface or member tokens; it holds its instance token, serves its
  descriptor, and still holds the interface's bundle, which is not one of
  its resources. `[F: descriptors/ok-standby, ok-standby-false]`
- **Its `unavailable` and `cardinality`** state what the instance will
  expose once it serves, checked as any entry's (D005–D007), and are never
  read as exposure: a standby entry exposes nothing, whatever else it
  says. A runtime then flips one member to take over, and a tool sees a
  standby's readiness (a capability it lacks) before a takeover.
- **Only as a profile says.** The core defines what a standby is, holds
  and exposes, and no election: when an instance stands by, and when it
  serves, is `redundancy.v1`'s for an interface whose contract uses it.
  The mark is the core's own member, not a fifth extension point (§10).
- **The type.** A `standby` that is not a boolean is not the record's
  shape: D000. `[F: descriptors/d000-standby-type]`

**Changed: a standby holds no interface token and exposes nothing (§8.1,
§8.2).** §8.1's interface token says a standby holds none, nor a member
token. §8.2 says a standby exposes none of the interface's resources,
required ones included, which step 2 does not refuse, and that it
validates at its start what it will expose once it serves, so that a
takeover cannot fail step 2. `[Sc: profiles/redundancy/scenarios.md §1]`

**Changed: serving later, and stopping (§8.2).** An instance that starts
to serve an interface while it runs, a standby taking over, does steps 1
to 4 for that interface in their order: its resources, then its
descriptor put again without the mark, then the interface's token. One
that stops serving undoes them in the reverse order: the tokens first,
then the resources, then the descriptor put marked. Alive ⇒ callable holds
at every step, as at a start. `[Sc: profiles/redundancy/scenarios.md §1,
§7]`

**Changed: an interface with a standby is never tokenless (§3.3 D012,
§8.1, §8.2).**
- **The gap.** The incumbent of an interface is the instance holding its
  token (`redundancy.v1` §2.3), and a tokenless interface has none, so an
  election over one has nothing to elect by, and the split-brain check
  (§6) does not cover it.
- **D012**: an entry marked both `"standby": true` and `"token": false`.
  It reads `standby` and `token` alone, as D011 reads `iface` and `token`
  (cascade 7, new): a malformed `contract` does not suppress it, and an
  `archive.v1` entry so marked gives D011 and D012.
  `[F: descriptors/d012-standby-tokenless, d012-bad-fingerprint]` The old
  cascade 7 ("not checked") is now 8, and §3.3's one reference to it moved.
- **The tokenless set** never names an interface whose contract uses
  `redundancy.v1` (§8.1), as it never names `archive.v1`, and §8.2 step 2
  refuses an owner whose set names one it implements.
  `[Sc: profiles/redundancy/scenarios.md §11]`

**Changed: the split-brain check reads the mark (§6).**
- **A holder is an incumbent, whatever its mark.** The check counts the
  instances holding the token, as before; one whose descriptor marks the
  interface standby is counted, and its descriptor disagrees with its
  tokens besides (§8.1's "a token for an interface it exposes nothing
  of").
- **Reading the mark.** An instance listing the interface marked, holding
  no token of it in a complete read, is a standby: no finding of the
  check, nor of §8.1's shapes, since its listing claims nothing exposed.
  One listing it unmarked, outside its tokenless set, holding no token of
  it in two complete reads a grace apart, claims an exposure no token
  covers. `redundancy.v1` §5 states the questions a tool answers of an
  address and of one instance. `[Sc: profiles/redundancy/scenarios.md
  §12]` `operations.md` §8's step 3 says its standby is marked.
- **Not fencing.** The runtime still fences nothing, but for an interface
  whose contract uses `redundancy.v1`, whose holders step down as its
  §2.9 says; writes already in flight still land, so that is no fence
  either.

**Changed: `redundancy.v1`'s vocabulary published (Appendix D, §10).**
- **The rule.** `redundancy.v1` §4 publishes the interim row's one key
  unchanged, `election` (`claim`, the default, or `external`), which a
  contract writes once on `[defaults]` (its §2.2). Appendix D's published
  table gains `redundancy`, and the interim row is gone. W105 reads it as
  it reads any other (0.21): a contract writing `redundancy.election`
  draws nothing, and one writing another `redundancy.<key>`, a fencing
  epoch among them, draws W105. `[F: contracts/w105-redundancy-epoch]`
- **§10** names `redundancy.v1` among the profiles the core names, for
  exclusivity, and its vocabulary beside the published ones (point 2).
  Appendix C lists the profile's scenarios that observe core rules: the
  mark, a standby's tokens and exposure, the order of a takeover and a
  step-down, the tokenless refusal, a call finding no standby, and a tool
  reading the mark.

**Deliberately not changed.**
- **No election in the core, and no role beyond the mark.** Standing by
  and serving are the two states a tool reads; an election, a preferred
  instance or a priority would be a profile's, and `redundancy.v1` has
  none of the last two at 1.0.
- **The descriptor's format** stays `zk2-descriptor/0.1`. The member is
  optional, absent meaning serving, as 0.10's `optional` was added: an
  instance that never stands by writes the record it wrote before, and a
  checker built before 0.39 reads a marked entry as D000, an unknown
  member, which is the checker behind, not the record changed.
- **No D-check of a governed interface marked tokenless,** nor of a mark
  on an interface no profile governs. Each needs the contract's `uses`,
  the descriptor fixtures are checked against one contract, `nav.v2`,
  which uses no profile, and a checker reads `profiles` for its form only
  (cascade 8). The owner's start refuses the first (§8.2); a tool given
  the contract reports both (`redundancy.v1` §2.14, its
  `descriptors.json`).
- **O1** keeps its words: at most once only while one instance serves. A
  split still runs a call on each side, which `redundancy.v1` §2.10
  states, and a standby is reached by no call because it declares no
  queryable (O3), which is unchanged.
- **The split-brain check's reads and grace** (§6, 0.10) are unchanged.
  The profile's heal (its §2.9) takes them as its own rule.
- **§8.1's reading rules,** 0.37's and 0.38's, are unchanged and are not
  restated: the profile's election reads presence and follows it by them
  (its §2.5, §2.7, §2.8).
- **`hostid.v1` §2.12** is the profile's to amend, and is: its text 0.6
  counts no recognised standby, by `redundancy.v1` §2.15 (its CHANGELOG).
  The core's §6 names no profile's finding.

## 0.38 — 2026-10-24: the second implementation's findings against 0.37 (#849)

The spec-only implementation read 0.37 cold (zk2py round 54, PR #848):
2665 of 2665 fixture checks, and `scenarios/presence.md` §7–§9 run from
their text. It filed seven findings, F-185 to F-191. Each is answered
here, except F-187's desired.v1 half, which desired.v1's text 0.3 answers
(#840). No fixture case changed, and none is added: each rule is a
scenario, since each is a fact about a bus.

**Changed: a read cut off while it runs** (§8.1, §2.7; F-185).
`[Sc: presence.md §7]`
- **The gap.** 0.37's check came before the read only. A read asked while
  a transport was held, and in flight when the session's last transport
  closed, came back at the cut, complete and empty (measured 4 of 4 by the
  second implementation). The check before had passed it.
- **The rule.** A reader checks again when the read ends. A read whose
  session holds no transport then was made, so it is possibly incomplete,
  never a read not made. Its reason says the session was cut off during it.
  The tokens it returned were seen, and what it shows absent establishes
  nothing. §2.7 lists it among the incomplete readings.
- **The reference.** `zenkey::presence::liveliness_read` checks the
  session again after the read, and returns the read possibly incomplete,
  `cut_off_during` set, with the tokens it got.
- **What the check reads** (found building the reference). zenoh 1.10.1
  drops a closing transport's links, then answers the reads in flight,
  then removes the transport from `Session::info().transports()`. A check
  of `transports()` made as the read is answered still found the transport
  in 4 of 10 runs of §7 step 5; a check of `Session::info().links()` found
  none in 20. §8.1 now names the links, for the check before a read as well
  as after it.

**Changed: a read not made in a profile's premise** (§8.1; F-191). Every
profile names a presence read present, absent, or possibly incomplete or
refused. None names a read not made, so a tool had only "possibly
incomplete" to give one, which 0.37's CHANGELOG seemed to forbid. The
rule: a read not made is read as a profile's possibly-incomplete premise
reads it, unobservable. The profile's reason stands, and the tool reports
the read's own reason beside it. 0.37's "never folded into either" is
about the read's kind, which the tool keeps apart. It is not about a
profile's answer. No profile text changes. The reference's readers of
alarms, health, config and telemetry each read a read not made as their
possibly incomplete premise, and keep its reason in the report beside the
profile's: alarms' now in its scope answer's words too, and config's
beside the GET's when both failed, where it was dropped.

**Changed: "has never held"** (§8.1; F-190). 0.37 said a read goes on a
session that "holds no liveliness subscriber". One undeclared leaves its
session exposed, as the sentence before said, so the rule now reads "has
never held". This is how the reference marks a session: for its life.
`scenarios/presence.md` §9 says so too, and the reference's refusals name
a session that has held one.

**Changed: the scenarios observe the reader** (`scenarios/presence.md`
§4, §8, §9; F-186, F-188, F-189).
- **§4** expected a GET beside a liveliness subscriber to hold every token,
  which Appendix B measures failing (F-186). It is now the watch session's
  round trip: the handler rule, a GET that completes, and its answer
  discarded.
- **§8** observed zenoh only, so a reader that concluded absence from the
  withdrawal passed (F-188). Each Expected now asks the reader under test:
  - while the link is cut, the address unobservable and the re-read not
    made;
  - up on the heal;
  - down only from a complete re-read;
  - one read for a burst;
  - none for a re-mint.
- **§9** observed the test's own GETs (F-189). Now:
  - the reader under test makes no liveliness read on its watch session
    except the round trip;
  - a read asked there is refused;
  - a token withdrawn as soon as the seed is answered is heard going in
    every run.

**Changed while building the reference** (`scenarios/presence.md` §4, §9).
- **§4's population.** 10,000 tokens became "at least 1,200", past the 996
  from which spike S2 measured the hang. The handler rule needs no more,
  and at 10,000 the reference's own run, in a debug build, took 24 s to
  set up. Its GETs wait 5 s, stated, where the scenarios' 1 s would have
  applied. Its pairings with a bounded subscriber nobody drains are left
  to zenoh's measurements: the reference declares every liveliness
  subscriber with a callback, and those pairings wedge zenoh's threads in
  process.
- **§9 step 5 stalls the watch session's link** while a fresh reader
  starts. Without the stall, a reader that skips the round trip missed the
  withdrawal in 0 of 200 runs on one router in process: the race the step
  names is too narrow to catch it, so "in some runs" was a guess. With
  the link stalled, the declarations reach the router late, and such a
  reader misses in every run, while a reader whose round trip waits for
  the link hears the token go in every run. The Setup gains the link.
- **What the check reads**, §8.1 above.

**Unchanged.** desired.v1 §2.5's "token gone" (F-187) is desired's text
0.3. alarms.v1 §2.7 gets the same wording as a fix, and its text stays 0.8
(its CHANGELOG). The four profiles whose presence premises are complete
reads (alarms §2.14, health §2.11, config §5, desired §2.17) keep their
words, as do telemetry's and alarms' reading of a withdrawal as a gap.

## 0.37 — 2026-10-24: what a complete presence read is (#839, #830)

§8.1 said when a liveliness read is possibly incomplete (it ended at its
timeout, or drew an error reply) and that a refused read is complete and
empty. It said nothing of three reads that come back complete, empty and
wrong. `alarms.v1` found two of them, and left them to the core on purpose
(its CHANGELOG, 0.4's and 0.6's "Deliberately not stated"); #830 measured
the third. No fixture case changed, and none is added: each rule is a
scenario, since each is a fact about a bus.

**Changed: a read through a session cut off is not complete** (§8.1, §2.7,
Appendix B). `[Sc: presence.md §7]`
- **The gap.** A client that has lost its router has every read answered
  at once, the final reply alone, though nothing was asked of anyone:
  every owner read absent, and a GET in the same state healed a loss
  nobody answered. Only `alarms.v1`'s reference reader guarded against it
  (#800, AD).
- **The rule.** A read through a session that reaches no other zenoh node
  is not complete, whatever its replies say. A reader MUST NOT conclude
  absence from it, nor take it as healing a loss, and SHOULD NOT make it,
  saying why it did not; what it would have established is unobservable.
  §2.7 lists such a GET among the readings that are incomplete.
- **The reference.** `zenkey::presence::liveliness_read` makes no read
  through a session with no transport (`Error::CutOff`), and every fleet
  reader reports it not made: `zenkey_fleet::bus::presence::cut_off`,
  where `bus::alarms` had it, and a presence projection whose read was not
  made is unobservable (`PresenceBasis::CutOff`).

**Changed: absence is established only by a complete read** (§8.1).
`[Sc: presence.md §8]`
- **The gap.** A reader following tokens live hears every one withdrawn
  at once when its router restarts. `alarms.v1`'s reference book read that
  as absent at once; its notifier took absence from its next complete
  read instead; zenwatch's presence rules read it down. Which a live
  withdrawal is was for the core to say, for every profile's reader.
- **The rule.** A withdrawal heard live is a reason to read again, never
  absence by itself (MUST NOT). A reader that follows presence live
  SHOULD read again soon after a withdrawal that leaves something with
  nothing held, one read for a burst, and report what that read
  establishes; until then the withdrawn address is unobservable, a
  withdrawn token unconfirmed. A make-before-break re-mint owes no read.
- **What it costs.** A real departure is said one read later: the owner's
  lease runs out (or it undeclares), the token is withdrawn, the read
  shows none, the address is down. The reference reads 0.1 s after the
  first withdrawal of a burst, so a crash pages 0.1 s and one read's
  round trip later than it did, and a router's restart pages nobody.

**Changed: the read that establishes absence goes on a session with no
liveliness subscriber** (§8.1, Appendix B). `[Sc: presence.md §9]`
- **The gap** (#830). On zenoh 1.10.1, and on its main branch at
  `766b455`, a liveliness GET from a session holding a liveliness
  subscriber came back complete without live tokens the subscriber
  covered: 1,656 of 23,040 trials with history subscribers, 159 of
  16,560 without, 0 of 12,240 with the subscribers on another session,
  and every time (720 of 720) when the GET followed a history subscriber
  at once. Appendix B records the measurement, the mechanism (the router
  drops its answer for every token already declared to the session's face
  for a subscriber) and the draft upstream report, which is not filed.
- **The rule.** A reader SHOULD make every liveliness read it may conclude
  absence from on a session holding no liveliness subscriber of any kind,
  and hold its subscribers on a session of its own; and SHOULD make one
  round trip on that session after declaring them, before a seed on the
  other, since zenoh orders no two sessions' messages. Ordinary GETs are
  unaffected.
- **The reference.** Every liveliness subscriber of `zenkey` and
  `zenkey-fleet` is declared through `zenkey::presence::declare_subscriber`,
  which marks its session for its life, and a liveliness read on a marked
  session is refused (`Error::ReadBesideSubscriber`). `zenkey::presence::settle`
  is the round trip. zenctl, zenwatch and zengui open a watch session for
  their live readers.

**Deliberately not changed.**
- **The handler rule** (§8.1's first point, zenoh#2678) stands: a
  liveliness GET on a session holding a liveliness subscriber MUST use a
  callback or an unbounded handler. Since 0.37 the one such GET a reader
  makes is the round trip, whose answer it discards; its handler still
  must not hang it.
- **"Read twice" is not the rule.** A second read at once recovered most
  misses and left up to 10 of 720 trials wrong under load; a settle wait
  before the read did not remove the overtaking race. A session with no
  subscriber missed nothing in 22,320 trials per version.
- **A refused read** (0.8) stays complete and empty: access control
  answers it, and a tool still says what its reader could see. A read
  through a cut-off session differs: nothing was asked.
- **Possibly incomplete** reads (a timeout, an error reply) keep their
  meaning. A read not made is a third kind, never folded into either.
- **The three presence states** a tool reports stay up, down and
  unobservable: an address heard withdrawn is unobservable, as one behind
  a loss is, with its own reason.
- **No fixture.** Each rule is about what a bus answers, which a
  scenario observes and a static case cannot; `conformance/` is unchanged,
  and nothing was blessed.
- **Profiles keep their words.** `alarms.v1` §2.14 step 1's absent is
  already "a complete read without its instance token"; its text stays 0.8
  (its CHANGELOG points here). `telemetry.v1` reads a withdrawal as a gap
  in presence between two samples, which it is: no absence is concluded.
  `desired.v1` reads its author's absence so from its text 0.3 (F-187).

**Indexed after the merge** (#840, DC; zk2py round 53's F-183). Appendix
C's `desired.v1` row lists `scenarios.md` §10 beside §1, §3, §6 and §7:
S6's other branch, an owner silent within the GET's timeout across a cut,
then its own answer to the seed when its instance token appears again.
An index entry, not a rule: the version stays 0.37, and no rule, fixture
or scenario of the core changes with it.

## 0.36 — 2026-10-24: what `desired.v1` needed of the core (#840)

`desired.v1`'s first text (#840, DA) states the profile three adopters
had each defined on its own (`config.v1` §2.18, the walkthrough's
`mission_plan.v1`, ZenSight's `zs.desired.v1`), and publishes the interim
`desired` row of Appendix D. No fixture case changed; one is added.

**Changed: `desired.v1`'s vocabulary published, without `target`
(Appendix D, §10).**
- **The gap.** Appendix D's interim tables gave `desired` two keys,
  `target_param` and `target`, from architecture D19's list, and nothing
  said what either meant. `target_param` is what the walkthrough and
  ZenSight write; `target` no contract under `examples/zk2/` or `spec/`
  wrote, and R2's `self.system` and `self.service` (0.20) already say
  which identity fills each target parameter.
- **The rule.** `desired.v1` §4 publishes `target_param` alone. Appendix
  D's published table gains `desired`, and the interim row is gone. W105
  reads the published table as it reads any other (0.21), so a contract
  that writes `desired.target` draws W105, and `desired.target_param`
  draws none. `[F: contracts/w105-desired-target]`
- **What the value means** is the profile's (§10): its §2.2 reads it, one
  template parameter or two, the first bound to `self.system` and the
  second to `self.service`.
- **§10** names `desired.v1` among the profiles the core names, for
  store-and-forward (§4.4), its standard schema beside `telemetry.v1`'s
  (point 1), and its vocabulary beside the published ones (point 2).
  Appendix C lists the profile's scenarios that observe core rules: a late
  joiner's seed (§4.2), a window covering an outage (S3), a new instance's
  re-puts (§4.3), last-known (S5, S6).

**Changed: a pointer (§4.4).** "Store-and-forward (`desired.v1`) uses
both" cites `desired.v1` §2.9.

**Deliberately not changed.**
- **Instance identity (§1.5): no zid is reused.** Considered on review
  and not adopted: letting an owner restarting from its record keep its
  session's zid, so that `desired.v1`'s author could answer its targets' seeds under
  the stamps its record held, and a tool's S1 check (§4.2) would read them
  as its own. It was dropped on review: the instance id is a continuity
  epoch, a new session takes a fresh zid, and zenoh may refuse or confuse
  a zid reused within the old session's lease. `desired.v1` solves the
  restart itself: its author puts each document it keeps again from its
  new instance, as `alarms.v1` §2.9's owner does, and a target adopts,
  without an act, a version whose document equals the one it last acted
  on (`desired.v1` §2.7, §2.11). The core gains nothing for it.
- **The order of versions.** `desired.v1` §2.6 is §4.3's consumer rule:
  by time within one id, the first value under another id accepted. Two
  ids within one seed stay §4.3's residual risk, as 0.26 left them; the
  profile names the case and adds no rule of the core's.
- **S1–S7.** A document is state, and its version the owner's stamp
  (S1, S2): nothing new is needed to carry it. That a version with the
  same document is adopted without an act is the profile's rule for what a
  target does, not a change to what a re-put is (0.21: a mutation like any
  other). The author's tombstone window covering the outage to its
  targets is S3's rule, extended by the profile to targets, as `link.v1`
  §2.11 extends it to every state behind a face.
- **A late joiner's seed** (§4.2) is the target's reading, unchanged, and
  silence is still no verdict (O5): a target reverts only on a delete or
  a `reply_del`.
- **No core lint reads `target_param`'s value.** A declaration
  `desired.v1` §2.2 reads as invalid (a stream, a name that is no
  parameter, a parameter left out) still loads, as `freshness.ttl_s` and
  `telemetry.*` values do (0.21, 0.35). A linter SHOULD warn.
- **§8.1 and Appendix B** are untouched: a target watches its author's
  instance token, which the tokenless set never removes.

## 0.35 — 2026-10-21: what `telemetry.v1` needed of the core (#819)

`telemetry.v1`'s first text (#819, TA) states what a metric is, moves
ZenSight's `telemetry.v1.json` under `profiles/telemetry/` as the
profile's standard schema, and publishes the interim `telemetry` row of
Appendix D. No fixture case changed, and none is added: the profile's
fixtures are its own.

**Changed: a profile's first point is a standard contract or a standard
schema (§10).**
- **The gap.** §10 gave a profile four points, and none for a type that
  contracts share. `telemetry.v1.Point` is such a type: four ZenSight
  contracts list one file so that their Points are one type (core §7.1),
  and a tool reads a metric's kind from it. The file lived in
  `examples/zk2/zensight/`, an adopter's directory, which no rule tied to
  the profile.
- **The rule.** Point 1 is "a standard contract or a standard schema". A
  standard schema is a schema artifact that contracts list, as any file
  (§9.4). Its types are the profile's when the artifact's id (§7.1, §9.4:
  the hash of its JCS bytes) is one the profile publishes, so a contract
  listing a copy, byte for byte or JCS-equal, carries the profile's
  types, and a type of the same name in another artifact does not. The
  first is `telemetry.v1`'s (its §3).
- **Why by id, and not by name.** A type's identity is already its kind,
  its name and its artifact (§7.1), so nothing new is needed to tell the
  profile's Point from another of the same name: the profile publishes
  the ids, and a reader compares. Every revision's id stays the
  profile's, so a reader of an old bundle meets an old id and still reads
  a Point (`telemetry.v1` §2.3).

**Changed: `telemetry.v1`'s vocabulary published (Appendix D, §10).**
- **The rule.** `telemetry.v1` §4 publishes `kind`, `unit`, `buckets` and
  `semantic`, the interim row's four keys. Appendix D's published table
  gains `telemetry`, and the interim row is gone. W105 reads the published
  table as it reads the interim one (0.21), so no contract's codes change.
- **What the values mean** is the profile's (§10): its §2.2 reads each
  value, and its §2.4 says which types carry which kind.

**Changed: a pointer (§1.5).** A counter that crosses a face carries its
epoch in-band "as `telemetry.v1`'s counter does" (its §2.9), where 0.29
said "as a profile's counter type does", and the reset it reads is cited
to `telemetry.v1` §2.10 and §2.14 beside `link.v1` §2.13. §10's list of
the profiles the core names gains `telemetry.v1`, for a counter's epoch.

**Deliberately not changed.**
- **The four points stay four.** A standard schema widens point 1: like
  a standard contract, it is a file a contract names, and it adds no slot
  to the descriptor, no key and no kind.
- **No core lint reads an annotation's value.** `telemetry.unit = "°C"`
  is still E027 for its non-ASCII text (`[F: contracts/e027-ascii]`), and
  `telemetry.buckets = [0.5, 1e21, -0.0]` on a raw stream still loads
  (`[F: contracts/ok-float-integral]`), although `telemetry.v1` reads that
  declaration as invalid (its §2.2). A linter SHOULD warn, as for
  `freshness.ttl_s` (0.21).
- **W105 behaves as before.** It reads `telemetry`'s published keys, which
  are the interim row's, and warns of any other `telemetry.<key>`.
- **No profile-type reference form.** ZenSight's G12 proposed
  `"telemetry.v1:Point"`. A contract lists the standard schema as a file
  and names its types as any other (§7.1): `json:telemetry.v1.Point`.
- **No standard schema's history.** Unlike a standard contract, a
  standard schema has no `.history` of its own (§9.7): its ids are
  published by its profile's text, and the contracts that list it are
  published in their own histories.

## 0.34 — 2026-10-20: what `alarms.v1` needed of the core (#800)

`alarms.v1`'s first text (#800, AA) states the profile whose standard
contract ZenSight's mapping wrote, moves the contract under
`profiles/alarms/`, and decides what the interim `alarms` row of Appendix
D was for. No fixture case changed; one is added.

**Changed: `alarms.v1`'s vocabulary published, and empty (Appendix D,
§10).**
- **The gap.** Appendix D's interim tables gave `alarms` one key,
  `severity_default`, from architecture D19's list, and nothing said what
  it defaulted. Every alarm's document carries its `severity`: the
  published revision 1.0 requires it (`alarms.v1` §2.4), so a default has
  nothing to fill. No contract under `examples/zk2/` or `spec/` wrote the
  key.
- **The rule.** `alarms.v1` §4 publishes its vocabulary, with no key.
  Appendix D's published table gains `alarms` with none, and the interim
  row is gone. W105 reads an empty published table as it reads any other
  (0.21), so a contract that writes `alarms.<key>` draws W105.
  `[F: contracts/w105-alarms-vocabulary]`
- **Why publish it empty, rather than drop the row.** A profile that
  Appendix D does not list has no table, and none of its keys draws W105
  (§10). Dropped, the row would turn today's warning on
  `alarms.severity_default` into silence; published empty, it keeps
  warning of a key that means nothing.
- **§10** says a profile may publish an empty vocabulary, and names
  `alarms.v1`'s standard contract beside `health.v1`'s and `config.v1`'s.

**Changed: a pointer (§8.1).** The tokenless set names `alarms.v1` beside
`health.v1`, as interfaces every service of a framework set implements
(`alarms.v1` §2.13).

**Deliberately not changed.**
- **The key recipe is not an extension point.** It is fixed by the
  profile (`alarms.v1` §2.2), byte for byte ZenSight's, and is not a
  per-application parameter: a parameter would need a slot for it in the
  descriptor or the contract, which §10's four points do not give, and
  the one known implementer has one recipe.
- **S4, and a restart.** An owner that restarts cannot GET its own alarms
  back: no storage answers on its keys (S4), and its previous process,
  which answered them, is gone. `alarms.v1` §2.9 takes the previous
  instance's alarms from the two sources §4.3's catch-up already names,
  the owner's own record and an archive on its own side, so no core rule
  is needed.
- **Silence.** `alarms.v1` §2.15 establishes "no alarm fires" only from a
  complete GET that drew at least one member, or a complete, empty one
  with a lossless window longer than the horizon (§2.7's readings, with
  the profile's re-put): an empty reply set alone stays no verdict (O5).

## 0.33 — 2026-10-20: one kind of name per principal (#788)

The reference generator found it while finishing `link.v1` (LE, F-121),
and the maintainer decided it on #788. No fixture case changed, and none is
added.

**Changed: an input binding one principal by both a user name and a CN
(§11.1, the input).**
- **The gap.** §11.1 binds each principal "to a user name or a certificate
  CN", and said nothing of an input naming both. zenoh 1.10.1 matches one
  value of each property a subject names, so a subject naming a user name
  and a CN matches only a session presenting both (measured over mTLS,
  `link.v1` scenarios §11). Under `allow`, that principal's session
  presenting one of them matched no subject and was allowed everything: a
  principal enrolled with both was weaker than one enrolled with either.
  The reference wrote such a subject everywhere but on a router with a
  constrained face, where `link.v1` §2.4 (0.5) already refused it.
- **The rule.** A generator MUST refuse the input. The reference refuses
  the whole enrollment before any plan (`zenctl acl gen`, exit 2), naming
  every such principal: a plan printed around a refused principal would
  leave it unrestricted under `allow`.
- **Both implementations already do this.** zk2py's generator binds a
  principal by its user name alone and has no CN subject. The reference
  refuses since #788.

**Deliberately not changed.**
- **No subject per kind.** Writing a user-name subject and a CN subject
  into one policy, so either name gets the grants, would make one
  principal two credentials. Nothing asked for it, and §11.1 says "or".
- **`link.v1` §2.4.** Its refusal on a router with a face stands, now a
  case of this rule. Its text is unchanged.
- **The other refusals.** A principal bound by a zid, or one running a
  service the input does not declare, is still the generator's to refuse
  per principal (the reference: a refused row, exit 1).

## 0.32 — 2026-10-19: a principal's complement, per message and flow (#769)

The spec-only implementation (zk2py, round 35) read 0.31 cold and filed
F-123, an ambiguity in the bullet 0.31 added. No fixture case changed,
and none is added.

**Changed: the MUST of "A principal's own keys", per message and flow
(§11.2).**
- **The gap.** 0.31 required a generator to deny each principal "the keys
  of the services it does not run that its grants do not name". A grant
  names a key for some messages and flows only, the rows of the table of
  §11.2. Read per key, a key that a principal's Consume grant names, such
  as another service's stream, would need no deny of that principal's
  ingress `put` on it, and the principal could write a key it may only
  read. Only `security.md` §2 ("every unauthorized action is blocked")
  decided it, and `link.v1`'s scenarios assumed the reading per message
  and flow.
- **The rule.** The deny is taken on each message and flow, over the keys
  of the services the principal does not run that its grants do not name
  for that message and flow. zk2py's wording.
- **Both implementations already do this.**
  - **The reference** denies ingress `put`, `delete`, `declare_queryable`,
    `reply` and `liveliness_token` over every other service's keys,
    whatever the principal may read (`deny-write`). It denies the reads
    (`deny-read`) and the deliveries (`deny-receive`) over the surfaces of
    other services that its read grants do not name.
  - **zk2py** compiles every message and flow apart.

**Deliberately not changed.**
- **The MAY** of 0.31, a principal's own services' keys left out of its
  complement, stands as it was.
- **The grouping of messages.** A generator may write one deny for several
  messages that share a key set, as the reference does. The rule is what
  is denied, not how the rules are cut.

## 0.31 — 2026-10-19: whether a principal's own keys are in its complement (#769)

The spec-only implementation (zk2py, round 34) read `link.v1` 0.5 and
filed F-122 against its scenario §11, expected 7. The cause is here:
§11.2 compiled a grant under `allow` into "denies of its complement" over
the deployment's keys, and never said whether the keys of the services the
principal runs are in it. `link.v1` text 0.6 answers the scenario beside
this amendment. No fixture case changed, and none is added.

**Changed: a principal's own keys (§11.2, the complement's key set).**
- **The two readings.**
  - **The reference** takes a principal's complement over the other
    services' keys. A principal's own keys are written by it alone (P3),
    and its policy denies it none of them.
  - **zk2py** takes it per message and flow, over every key the principal
    holds no grant for, its own services' keys included. Own's rows name
    no `put` toward the holder, so `radio-a`'s policy denies `radio-a`
    the deliveries of its own stream.
- **Where they differ.** For the principal's own sessions, which the
  stricter reading keeps to its Own grant's rows, as `deny` does. And for
  a subject two principals' policies list, which holds both policies'
  rules: `link.v1`'s §11 step 7, a face subject in `ground`'s policy and
  `radio-a`'s, where X received §1's share under the reference and
  nothing under zk2py. No grant shape of §11.1 writes such a subject, and
  `link.v1` §2.15 reports one on a face.
- **The rule.** A generator MUST deny, in each principal's policy, the
  keys of the services it does not run that its grants do not name. It
  MAY leave the keys of the services it runs out of its complement, and a
  generator that denies them too conforms. The reference leaves them out.
  `[Sc: link.v1 scenarios §11]`

**Deliberately not changed.**
- **The `deny` posture.** Under `deny` a principal gets its grants' rows
  and nothing else, its own keys included; that is unchanged, and stays
  RECOMMENDED.
- **The reference.** Denying a principal its own keys per message and
  flow would lengthen every principal's policy, and protect nothing P3
  does not: no other principal writes them, and §11.1's grants for
  reading them are each consumer's own.
- **One reading for every generator.** The difference shows only for a
  subject that two principals' policies list, which §11.1's shapes never
  write. Requiring one reading would make a conforming generator wrong
  for a block no generator writes.
- **`security.md` §2** keeps its steps; its first expectation now names
  this exception beside the wildcard put.

## 0.30 — 2026-10-18: what a south region's declaration grant covers (#769)

Compiling `link.v1` into live routers (#769, LB: the reference generator,
`zenctl acl gen --face-policy`, and the spec-only implementation, zk2py
round 30) ran §8.5's south region under `deny` with grants narrower than
the owners' queryables, which the measurement of 0.14 had not. zk2py filed
F-117 against `link.v1` §2.5, which restates §8.5; the core's sentence had
the same gap. `link.v1` text 0.2 answers it beside this amendment. No
fixture case changed, and none is added.

**Changed: the declaration grant, spelled out (§8.5).**
- **The gap.** §8.5 required the far side's principal to be granted
  `declare_queryable` on egress "for what its side may query". Read as the
  far side's GET and call selectors, that grant does not send the owner's
  state queryables: they are declared over the interface's `state/**` and
  `@state/**` (S2, the table of §2.1), and zenoh checks a declaration by
  inclusion against the queryable's own key expression (§11.3). A selector
  over one resource does not include `state/**`.
- **Measured.** zk2py, on zenoh 1.10.1: granted on its bindings' selectors
  only, a far client's call was answered and its state GET was not;
  granted on the owners' `state/**` and `@state/**` as well, both were;
  with no grant, neither. The reference measured the same in `link.v1`'s
  scenario §2.
- **The rule.** The grant covers every queryable the far side may query,
  as its owner declares it: a state GET's state queryables (S2), a call's
  operation queryable on its concrete key or over its template (O1, so
  `@op/set/*` for a call of `set/duty`), an archive's `@state` forms
  (§4.4). The MUST is unchanged; what it covers is now stated.
  `[Sc: link.v1 scenarios §2]`

**Changed: the reference generator compiles face policies (§8.5).** The
`@stream` bullet said the reference denied `@stream` wholesale "at this
version"; it now compiles `link.v1`'s plan, the downsampling of an exposed
`@stream` included (`zenctl acl gen --face-policy`, #769 LB).

**Deliberately not changed.**
- **A grant, not a widening of the far side's reads.** A declaration
  carries a key expression and no value. What crosses in the replies is
  still checked against Consume and Call (§11.1, §11.2), so naming an
  owner's whole `state/**` in the declaration grant shows the far router
  that the queryable exists, and gives its sessions nothing to read.
- **No narrower owner queryables.** An owner could declare one queryable
  per resource, so that a selector-wide grant would include it; S2's one
  queryable over `state/**` stays, since the grant can name it and the
  runtime's GET over a whole interface needs it.
- **Clients unchanged.** A far side attached as a client sends every query
  to its router and needs no declaration (§8.5): no grant is added there.
- **`constrained.md` §6** keeps its words. Its state GET is answered with
  the grant this amendment spells out; the scenario named no grant.
- **Subscriptions.** The same inclusion admits a subscription or a GET
  only when a grant includes its key expression (§11.3, F-116). §11.3
  already says it; only `link.v1`'s scenarios had subscribed wider.

## 0.29 — 2026-10-18: what `link.v1` needed of the core (#769)

`link.v1`'s first text (#769, LA) publishes the face policy that §8.5
names, and the one annotation a contract keeps, `link.exposure`. The
maintainer decided on #769 that the downsampling rate is the face
policy's, so the interim `link.downsample_ms` of Appendix D goes. Writing
the text against §8.5 found two more places where the core said less, or
other, than the profile needs. No fixture case changed; one is added.

**Changed: `link.v1`'s vocabulary published (Appendix D, §10).**
- **The rule.** Appendix D's published table gains `link`, with the one
  key `exposure`, published by `link.v1` §4. The interim `link` row, which
  listed `exposure` and `downsample_ms`, is gone. W105 reads the published
  table as it reads `freshness.v1`'s (0.21), so a contract that writes
  `link.downsample_ms` now draws W105.
  `[F: contracts/w105-link-downsample]`
- **Why the key goes.** A rate is a fact of a face, not of a resource: two
  faces of one network carry one resource at their own rates, and a
  contract's author knows neither. The face policy states it,
  `interval_s` (`link.v1` §2.8). No contract under `examples/zk2/` wrote
  the key, and none of the core's fixtures did.
- **§10** names `link.v1`'s as the second published vocabulary, and links
  the profile where the core names it for face configuration.

**Changed: a crossing counter's epoch (§1.5).**
- **The gap.** §1.5 said that a counter crossing a face where neither the
  new session's timestamps nor presence are visible "carries its epoch in
  its value: a profile's counter type does", with no keyword. `link.v1`
  §2.13 makes it a SHOULD, as #769 decided (architecture D9c, zenoh-modem's
  gap 1), and allows the attachment, which crosses with the sample as the
  value does.
- **The rule.** Such a counter SHOULD carry its epoch in-band, in its value
  or its attachment. Without one, a reader across the face reads a decrease
  as a reset.

**Changed: a batch's example made exact (§8.5).**
- **The gap.** §8.5 said that at 2,400 bit/s with the 10 s lease "1 KB
  batches qualify" for its third of the lease. A third of 10 s is 3.33 s,
  which carries 1,000 B at 2,400 bit/s. The spike's batches were 1,024 B,
  3.41 s each: they held the link, and they are a little over the bound.
  `link.v1` §2.10 lints the bound in integers, so the example had to agree
  with the arithmetic.
- **The rule** is unchanged, a SHOULD. The example now says up to 1,000 B,
  and why the spike's 1,024 B do not contradict it.

**Changed: pointers.** §8.5's face configuration and its `@stream`
exception, S3's maximum outage, and §12's Faces row point to `link.v1`.
Appendix C lists its scenarios beside the core's.

**Deliberately not changed.**
- **S3 stays about archived state.** `link.v1` §2.11 floors the window of
  every state behind a face, archived or not, since a far late joiner
  seeds by a GET after each outage (§4.2). That binds a deployment that
  uses the profile. The core keeps its MUST where the archive's evidence
  put it, and points to the profile.
- **R7 and §8.5's MUSTs.** `link.v1` restates what crosses and where its
  denies go; the core's rules, the attachment shapes, the `@zk` deny, the
  third of the lease and the south region's `declare_queryable`, are
  unchanged. The batch bound stays a SHOULD, not architecture r4's "MUST
  cross well within", as #769 decided.
- **No face subject, no `@op` deny in the core.** `link.v1` §2.4 puts the
  face's denies in every policy that can match a session on the face, and
  §2.9 lets requests cross by grant. Both follow from §11 as it stands
  (any allow wins across subjects, F-87; Call and Consume), so neither
  needs a core rule.
- **The reference generator** still denies `@stream` wholesale, and §8.5
  says so: compiling a face policy is #769's next chunk.
- **No core fixture for exposure.** What `link.exposure` means is the
  profile's (`conformance/exposure.json` there); the core checks only
  that its vocabulary is published (W105).

## 0.28 — 2026-10-18: what `config.v1` needed of the core (#768)

`config.v1`'s first text (#768, CA) found four places where the core said
less than the profile needed, and settled each inside the profile, waiting
for the core. Its runtime (CB) met the same four. The spec-only
implementation's cold read (zk2py round 28) filed F-107 to F-113 against
the profile alone, which `config.v1` 0.2 answers. This amendment decides
the four. One is a definition the core lacked, one lets an owner say what
it already had to say, one states the means of a MUST the core already
had, and one keeps the rule as it was, with its reason. No fixture case
changed (three are added, below), and no reading of an earlier version is
overturned.

**Changed: the error codes defined (§5.2).**
- **The gap.** §5.2 listed eight codes and defined some of them only in
  passing, elsewhere: `not_found` beside a key that names no member,
  `internal` beside a handler that ends without replying. `forbidden` was
  defined nowhere. `config.v1` §2.13 refuses with it, and CA had to guess
  what it meant: "an act refused by rule rather than by the request's form
  or the device".
- **The rule.** A list after the table says what each code means to a
  caller that reads no message. `forbidden` is a rule of the owner's own
  that goes on refusing the act while what it rests on holds. It is never
  access control's, which is silent (O5), and never a configuration or a
  capability that leaves the act out, which is `unavailable`.
- **Why that line.** A caller decides what to do from the code alone.
  `unavailable` says another deployment, or a later configuration, could
  serve it. `busy` says the same call could succeed later. `forbidden` says
  neither will help while the rule's premise holds: for `config.v1`, a new
  last change that set no sensitive value.

**Changed: `unavailable` from a handler, for one member (§5.1).**
- **The gap.** O3 gave `unavailable` and its cause to an optional operation
  an instance does not expose, answered before any handler runs.
  `config.v1`'s startup allowlist refuses `set/{group}` group by group:
  the operation is exposed, and one member of its template is left out
  by the owner's startup configuration. CA answered it `unavailable`,
  cause `config`, from the handler, which the core neither allowed nor
  forbade.
- **The rule.** A handler MAY refuse a call to one member of an exposed
  operation with `unavailable` and its cause, `config` or `capability`,
  after the refusals the core makes before any handler and the request's
  decode. The descriptor does not list it, since §3.3's `unavailable` names
  resources, not members. A profile that refuses so says it in its own
  state, as `config.v1`'s `writable` does, so a tool sees it before it
  calls.
- **Why not another code.** `forbidden` would tell the caller that nothing
  will help, while a startup configuration that names the group does.
  `not_found` would deny a member the view lists.

**Changed: the rate across a restart (§2.7).**
- **The gap.** 0.24 made a rate per member, and said that a re-mint does
  not reset it. A restarted owner is a re-mint (§1.5), and it can count its
  earlier instances' occurrences only from a record it keeps: nothing on
  the bus gives them back, since a union storage is optional (§2.6).
- **The rule.** The MUST stands, and its means is stated: a restarted
  owner counts its earlier instances' occurrences within the period from a
  record of their instants that it keeps across the restart. An owner that
  keeps none cannot keep the rate across a restart, and a tool that
  measures from keys reports the break like any other.
- **`config.v1`** (text 0.2) states it for its change event, and the
  reference carries the record through its application
  (`zenkey::config_v1::Startup::events`).

**Deliberately not changed.**
- **The rate is not relaxed to "since the instance started".** The rate
  bounds the keys a storage holds, cardinality × rate × retention (§2.2).
  An owner in a crash loop that reset its count at each start would
  multiply that bound by its restarts, which is the case the bound exists
  for. 0.24 already rejected a rate per instance as unmeasurable, since a
  key names no instance.
- **A detail stays on `app` alone (§5.2).** `config.v1` wants `busy` to name
  the pending change's token, and CA put the token in the message, for a
  person, and in the view and the status, for a program. The core keeps it
  so:
  - a tool decodes an envelope without the contract, and refuses a detail
    on any code but `app` (§5.2, "Decoding"), so that a detail always has
    a declared type to read it by;
  - a detail per code would need a type per code in every contract that
    declares an `error` type, while the owner's state is already typed and
    already GET-able.

  §5.2 now says this, beside the codes.
- **O3's own wording.** The table's O3 still speaks of an operation not
  exposed. Refusing one member from a handler is an owner's option beside
  it, stated under "Answering", not a new duty of every owner.
- **The decoder.** A tool's decoding of an envelope is unchanged. No case
  of `errors/cases.json` changed; three are added, since no case decoded
  `forbidden` at all: `json-forbidden` decodes, `refuse-cause-on-forbidden`
  is refused (`cause`), and `refuse-detail-on-busy`, `config.v1`'s token
  sent as a detail, is refused (`detail`). The reference passed all three
  as written. 45 cases.

## 0.27 — 2026-10-11: a reader that stalls, a tool as a role, and the merge's open cases (#753, #748, #752)

Three issues, one of them a premise a measurement falsified.

- **#753.** 0.25 rested "lost no delivery" on a stalled reader seeing the
  owner's token withdrawn. `zenkey/tests/budget.rs` §1, unchanged, failed
  that premise about one run in four: six runs on 2026-10-11 lost 661–792
  reliable, `block` samples, and two of them saw no withdrawal.
- **#748.** §11.1 called a tool "a principal with no address of its
  own", while the reference enrolls principals that run services and a
  tool. Its input named "the services a tool inspects", which the
  reference enrollment had no way to say.
- **#752.** The spec-only implementation read 0.26 cold (PR #751) and
  found three cases the late joiner's merge left open (F-106): an
  unstamped sample, equal times under two ids, and R6 for a tool's seed.

Reference behaviour is the rule, unless it is a bug. One was: the
generator refused a wildcard descriptor read under `deny` (below).

**Changed: rule 1 of "lost no delivery" narrowed (§2.7, #753).**
- **The mechanism, measured.** The probe recorded what 0.25's test did not:
  whether the token had reached the reader when it stalled, its own
  session's transport events, and a ticker on a thread of its own.
  - In 27 runs (a probe's 18, and 9 of the test as it now reports), the
    reader's own transport closed every time.
  - It saw the owner's token withdrawn in each of the 23 runs where the
    token had reached it before it stalled, and never in the 4 where it
    had not. A transport that closes withdraws only the tokens the reader
    received through it. The reader then read everything its router had
    sent before the close, and the token was not among it: it went with
    the router's queue toward the reader. The reader saw the token only
    after it reconnected, as a new token.
  - A ticker on a thread of the reader's process saw no gap above 107 ms:
    only zenoh's receive thread was held.
  - A reader whose whole process was stopped (SIGSTOP) for 7 s instead,
    in 13 runs: its ticker saw a 7.0–7.1 s gap on its first tick after,
    its session read its transport's close (0.35–0.51 s later in the 4
    runs that timed it), and it saw the token withdrawn.
  - A run with more than one withdrawal had another transport close
    beside the reader's: the owner's own push had waited
    `wait_before_close` too, and its session closed its transport to its
    router.
- **The rule.** "Its reader lost none" also requires, over the window and
  the watch after it:
  - **no transport of its session closed**. A router that gives up on the
    reader closes the reader's own transport, and what it held for the
    reader goes with it;
  - **its process did not stall longer than the bound**: the transport's
    `wait_before_close`, or its lease less one keep-alive interval when
    that is shorter (5 s and 7.5 s with zenoh's defaults). A shorter stall
    is never given up on: the router waits on a full queue for
    `wait_before_close`, and hears from the reader within its lease.
- **How a tool establishes it.** It watches both, from before the window
  until its watch of the owner ends:
  - its transports, from zenoh's transport events. These saw every
    measured stall, a stuck callback's and a stopped process's alike;
  - a monotonic ticker on a thread of its own. It sees a stopped process
    first, and does not see a blocked receive thread.

  #753 asked for a ticker, and for transport events if a measurement
  supported them. The measurement supports both, each for what the other
  cannot see, so both are the rule.
- **A tool without transport events.** They are unstable in zenoh 1.10.1
  (§0). Such a tool says so, and rests that half on a premise of its own:
  nothing in its process blocks zenoh's receive threads. That premise is
  the tool's to know, as routers in processes of their own are the
  deployment's.
  - Rejected: reading no window lossless without them. A tool's own
    callbacks are its own code, and the core already leaves one such
    premise to the side that can know it.
- **The reason** is `reader_stalled`, chosen second: after `reader_lost`,
  the reader's counted loss, and before every reason about the path.
  `lossless.json` states the order.

**Changed: Appendix B corrected.**
- "Each time the reader saw the owner's instance token withdrawn" is
  replaced by the measured rate. It adds the transport events, the case
  where only a token received is withdrawn, and the stopped process.
- It spells out the timestamp order (below).

**Changed: §11.1, the grant shapes per principal (#748).**
- **"Tool" is a role a principal plays.** A principal holds the union of
  the grants of what it runs. One that runs services may run a tool too,
  and holds the tool's grants beside its Own, the admin read included.
  This is safe because no shape writes beyond its writer's own prefix:
  - Own stays scoped to the principal's services;
  - Consume, Call, presence and the admin read write nothing;
  - the `@/**` queryable deny stays in every policy.

  The reference already compiled it: `ground`, and since FL3 `zenwatch`.
- **Inspection without a binding**, option (a) of #748. A doctor reads
  `zk2/*/*/@zk/**`, and access control works by inclusion, so a principal
  granted presence only through its bindings is refused the whole read,
  complete and empty.
  - A tool's `inspects` is presence alone: the `…/@zk/**` subtree of each
    service named, exact or wildcard, descriptors included, and no
    Consume.
  - The reference enrollment's `[[tool]]` takes
    `inspects = ["<system>/<service>", …]`.
  - The walkthrough's `ops` inspects `*/*`, for its doctor and
    `zenctl service list`.
  - Rejected: (b), presence through bindings and calls only. It would
    leave a doctor without a grant short of binding every interface it
    reads.

**Changed: a generator bug fixed (§11.2, #748).**
- **The bug.** Judging inspection on a live router found it: a tool's
  wildcard descriptor read (`zk2/*/tc/@zk/instance/*`) got nothing under
  `deny`, while its liveliness read answered.
  - A liveliness read is answered by the routers. The descriptor's GET and
    subscription, which have ridden the presence grant since 0.14, travel
    to the provider.
  - The generator left presence selectors out of the provider's egress
    grant ("presence reads never travel toward the provider"), which was
    true before 0.14.
- **The fix.** A presence selector that intersects a provider's `@zk/**`,
  and that its Own does not include, joins its egress grant as
  `fan-in-presence:<address>`.
  - It does not join the provider's ingress `reply`. No refusal answers a
    descriptor read, and a reply grant on the selector would let the
    provider answer under another provider's descriptor key.
  - §11.2 says so. Every pinned plan with a wildcard binding or inspection
    gains the rule.

**Changed: the merge's open cases (§4.2, #752).**
- **The order, spelled out.** Stamps compare as `Latest` compares replies:
  by time, then by id. The id is compared as zenoh compares it, its
  128-bit value written little-endian and the bytes compared from the
  first. So the least significant byte that differs decides: at one time,
  id `100` (hex) is below id `2`.
  - The spec-only implementation ordered by the id as an integer, which
    disagrees with zenoh's order whenever the low bytes and the high
    bytes disagree. It follows the spelled-out order.
  - The reference's order is zenoh's `Timestamp`; a fleet test checks the
    model's against it for every pair of a set of ids.
- **An unstamped sample** ranks below every stamped one, as `Latest` ranks
  an unstamped reply lowest. It replaces only another unstamped sample:
  two have no order but their arrival, and the later wins, a reply arriving
  after a live sample included.
  - That was the reference's merge already, and zk2py's guess.
- **R6 and a tool's seed.** R6 binds a consumer, whose seed discards a
  key that is not concrete on either path. A tool's seed keeps it, under
  the key it arrived on, never merged with the keys it covers.
  - That is the reference's behaviour, and zk2py's. 0.26 found it, and
    left it out of the text.

**Changed: evidence.**
- **`conformance/budget/lossless.json`.** Each case gains `reader_stall`
  (`gap_ms`, `bound_ms`, `transport_closed`), and seven cases pin
  `reader_stalled`, its order and the bound's edge (a gap of exactly the
  bound is no stall). A new `stall_bounds` array pins the bound from
  `wait_before_close`, the lease and the keep-alive count. No expected
  value of an existing case changes.
- **New `conformance/seed/merge.json`.** It holds pairs of stamps with
  their order, and one key's arrivals with which are kept.
  - 0.26 had no fixture, since the order was only zenoh's. Now that the
    order is spelled out and the unstamped rule added, a pure function
    (`zenkey_model::seed`) decides it, and the fleet's merge calls it.
- **`scenarios/budget.md` §1.**
  - Step 3's expectation is corrected.
  - Step 4 stops the reader's process.
  - "A tool's window over a stalled reader": a run whose own transport
    closes mid-window reads its population and rate unobservable.
- **`zenkey/tests/budget.rs`.** It reports the withdrawals, the transport
  closes and the ticker's gap. It asserts only the loss in step 3, and the
  loss and the ticker's gap in step 4.
- **New `scenarios/state.md` §11**: unstamped samples, equal times, and a
  key that is not concrete, in `zenkey-fleet/tests/seeding.rs` (`s11_…`).
- **`scenarios/security.md`.** §1 adds inspection and one principal with
  both roles. §2's generator check adds the presence fan-in.
- **Appendix C and E** name the new files and inputs.

**The reference.**
- **Stall detection.** `zenkey-fleet`'s `check conform` runs `bus::stall`:
  the session's transport events and a ticker, over a window's watch.
  `zenctl check conform` takes `--wait-before-close` (5 s).
  `zenctl/tests/live_zk2.rs` closes the tool's own transport mid-window
  and reads `budget-window` unobservable.
- **The enrollment.** `zenkey_fleet::model::acl` compiles `inspects`.
  `acl_live.rs` judges an inspecting principal on a router under `deny`,
  and the presence fan-in by removing it.

**Found while writing it.**
- **§8.1 does not forbid a tool's callback from blocking.** It asks a
  liveliness subscriber beside a GET to be callback-driven or drained,
  which is another rule. The premise of a tool without transport events
  is stated in §2.7 instead.
- **The bound uses the reader's lease and keep-alive**, the ones the
  router expires it by. A tool takes the deployment's `--lease` for both
  the watch and the bound, and zenoh's default keep-alive.
- **Two tokens' worth of noise.** A presence selector included in a wider
  one of the same provider's egress grant is listed beside it
  (`zk2/vehicle-01/*/@zk/**` beside `zk2/*/*/@zk/**`). That is harmless,
  as it already was for data fan-in.

**Deliberately not changed.**
- **The presence premise.** A link that fails still withdraws the
  owner's token at a reader that has it, and the owner present until one
  lease after the window still reads it. A stalled reader is the case it
  could not cover, and rule 1 now does.
- **Routers in processes of their own** stay a deployment premise. A
  reader sharing its process with routers lost deliveries with no
  transport closed, which neither signal sees.
- **No new state rule.** S1–S7, and the order of the subscription and
  the GET, stand. A foreign key is still outside S4.
- **The constrained face.** A far principal's presence never crosses
  (§8.5), so `inspects` adds nothing there. Its plans gain only the
  cite text and the vehicle's providers' presence fan-in, which the face's
  `@zk` deny still stops.

## 0.26 — 2026-10-10: a late joiner's seed (#614)

zengui's tree seeds a watched subtree with what is already there, then
follows it (#614, FL4). Its seed was v1's (RFC 04 §3.2): subscribe, then a
GET answered by router storages, merged by stamp. zk2 forbids half of
that: S4 addresses a state GET to the owner with `All` + `Latest`, and
forbids a storage on an owner's state. §4.2 stated S4, and nothing about a
reader that wants state and then its changes: the order of the
subscription and the GET, how the two merge, and what a seed cannot know.
The maintainer decided the rule (decision 7 of the plan for #614's GUI
half), and this amendment writes it.

**Changed: a rule stated (§4.2, "A late joiner's seed").**
- **The order.** A late joiner MUST subscribe first, then make S4's GET.
  In the other order, a mutation the owner makes after it answers and
  before the subscription reaches it is lost, and a lost delete leaves a
  deleted key standing. v1 wrote the same order (RFC 04 §3.2); zk2 had
  not.
- **The merge.** Per key, by the owner's stamp, whichever path brought
  each one: a newer live put or delete replaces a reply, and a newer reply
  replaces a live sample. A `reply_del` is a deletion with its stamp. Two
  samples with equal stamps are one mutation, kept once. Stamps compare as
  `Latest` compares replies (§4.1), so within one timestamp id by time
  (§4.3).
- **A selector over several owners.** One GET on a watched selector is
  addressed to the owner's keys when each key it matches has one owner
  (P3): `Latest` then consolidates each key over that owner's answers.
  Foreign keys are outside S4, and a storage may answer them.
  - Rejected: one GET per owner's resolved state key. It reads S4 more
    literally, but it needs the contracts before the first GET, and it
    cannot seed a foreign key.
- **What a seed cannot know.** A GET that ran to its timeout seeds
  possibly incompletely: §8.1's reading of a liveliness GET, applied to a
  state GET. An owner absent at the GET seeds nothing, which is O5's
  silence, never "no state". A seed is current state, and last-known state
  is still an archive's.

**Changed: evidence.**
- **New `scenarios/state.md` §10.** A late joiner subscribes, then GETs.
  The owner holds the GET: it puts a key its answer will hold, makes its
  answer, puts a newer value of a key the answer holds and a key the answer
  lacks, then answers. Expected: the stale reply loses to the newer put, the put the
  answer lacks is kept, the `reply_del` reaches the merge as a deletion, a
  put both paths carry is kept once, and the seed is complete. A control
  in the other order loses the put. The reference runs it in
  `zenkey-fleet/tests/seeding.rs` (`s10_a_late_joiners_seed`), through the
  seeded subscription zengui's tree uses.
- **No fixture.** No pure function decides the merge apart from Zenoh's
  own timestamp order, which a fixture would only restate. The scenario is
  the evidence, as it is for S1–S4.
- **Appendix C**'s `scenarios/state.md` row names §10.

**Changed: citations (editorial).** #614's FL3 made zenwatch a zk2
service, and `zenwatch/src/publish.rs` on `main` is now its zk2
self-publication. Three texts cited the v1 file by path and line. Each now
names the `v1` branch, and the zk2 home where the sentence is about one:
- `hostid.v1` Appendix B, zenwatch's v1 salt (text 0.5);
- `health.v1` Appendix B, zenwatch's health document, and `zenwatch.v1`
  (`zenwatch/contracts/zenwatch.v1.toml`) as the interface of its own the
  row foresaw (text 0.4);
- `examples/zk2/zensight/README.md`'s consumer table, whose other zenwatch
  citations (`rules.rs`, `engine.rs`, `discipline/inhibit.rs`), rewritten
  or removed by FL2, now name the `v1` branch too.

Each profile's `CHANGELOG.md` has its entry.

**Found while writing it.**
- **Two ids within one seed.** §4.3 orders an owner's values by time
  within one timestamp id, and has a consumer accept the first value under
  a new id. A seed that sees two ids for one key, an owner re-minting
  inside the seed's window, cannot tell from the stamps which is newer.
  Comparing as `Latest` does is what Zenoh's consolidation does at the GET
  anyway. It is named as §4.3's residual risk, and not resolved.
- **`Latest` delivers at completion** (§4.1): the replies of S4's GET
  arrive together when the GET ends. The live samples of the window are
  merged first nearly always, and a reply loses to every newer one: the
  case the merge exists for.
- **R6 and a tool's seed.** R6 has a consumer discard a reply on a key
  that is not concrete. A tool's seeded view of the raw bus shows what
  arrived, as its live subscription does, and the reference does not
  discard there. The rule binds a consumer; whether a tool counts such a
  reply apart is the tool's.

**Deliberately not changed.**
- **S4, S5, S6.** S4's GET is the seed's GET, and a storage on an owner's
  state is still forbidden. Last-known state is still read from an
  archive, explicitly, and never presented as current: a seed never turns
  to an archive.
- **The archive's role (§4.4).** An archive aligns from the owner's
  collection to record and serve last-known state. That is not a late
  joiner's seed, and its rules are unchanged.
- **§2.5's history.** A history query reaches the caches of the advanced
  publishers present, streams included. It is not S4's GET, and this
  amendment does not make it one. The reference tool keeps it beside the
  state GET, for resources that declare `history`, merged the same way.
- **Events.** An occurrence is replayed from union storages, bounded by
  its retention (§2.6). A seed of state does not reach it.
- **`freshness.v1`'s "zk2 has no seed: a late joiner GETs the owner (core
  S4)"** (its appendix, on seeding by re-publishing). That is this
  amendment's GET, and v1's seed attribute is still not ported. No text
  version moves.
- **S1–S7 keep their numbers.** The rule is a paragraph beside S4–S6, as
  0.21's re-put is.

## 0.25 — 2026-10-10: "lost no delivery" established, and the owner keeping its budget (#740, #741)

The spec-only implementation read 0.24 cold (PR #739) and found one
ambiguity, F-105. §2.7 lets a window be a complete reading of a stream's
or an event's population, and gives a rate its clean pole, only when the
window "lost no delivery". A subscriber can know that it lost a delivery,
never that it lost none: a best-effort or `drop` sample a queue dropped
leaves no trace. `freshness.v1` §2.5 states the condition as knowledge,
and §2.7 as fact. Read as a fact, no window is ever complete. Read as
knowledge, a window over a path that drops silently reads clean over a
population above its bound, since a member whose samples were all dropped
reads as no member.

The maintainer decided the resolution: "lost no delivery" is established
from what the reader can see. Its premises were measured before they were
written (`scenarios/budget.md` §1–§3, Appendix B), and the measurements
narrowed it in three places.

**Changed: rules stated (§2.7).**
- **Lost no delivery, established.** Both must hold:
  - **the reader lost none:** no overflow or lag in its own queue, and
    nothing kept out of its count by a cap;
  - **the path could not drop one silently:** the resource declares
    `reliable` with congestion `block`.

  Otherwise no window of the resource is lossless, whatever it heard. The
  reason names the reader's loss, a detected miss, or the QoS.
  - **Why `reliable` and `block`.** zenoh 1.10.1 counts such a sample
    non-droppable. A full queue makes its push wait, and one it cannot
    queue within `wait_before_close` (5 s by default) closes the
    transport. Measured through two routers in processes of their own: a
    reader taking 2 ms per 16 KiB sample heard 1,000 of 1,000 in order.
    The same reader stuck for 7 s lost 691–794, and saw the owner's
    instance token withdrawn each time. Best effort with `drop` lost
    695–832, and nothing it received said so.
  - **Why a failure is seen.** A transport that closes withdraws the
    tokens learned through it, and the presence premise reads the
    owner's. Measured: at once when a link closes (0.8–2.0 ms), between
    routers and on the reader's own link alike.
- **The owner present until one lease after the window's end (narrowed).**
  The decided resolution rested on "owner present throughout" catching a
  failed path. A link that goes silent is seen only when its lease runs
  out: 986–1,037 ms at a 1 s lease (and 9,961–10,047 ms at the default
  10 s, spike S10). The samples put meanwhile are lost. A failure in the
  window's last lease would be seen after the window ended, so the tool
  watches for a lease more, plus its reply timeout for the withdrawal's
  transit.
- **Miss detection is evidence of a loss, never of none (narrowed).** The
  decided resolution let a subscription that detects misses, and detected
  none, establish the window. zenoh-ext cannot carry that.
  - It takes a publisher's first sample heard as its start
    (`advanced_subscriber.rs`, `handle_sample`). So it reports neither the
    samples before that one nor a publisher none of whose samples
    arrived. Measured: five samples never heard, then none reported.
  - The reference writer gives each member its own publisher, so a member
    whose every sample was dropped is exactly what it cannot see, and
    exactly what a population reading must rule out.
  - Its periodic heartbeat, which would show a trailing loss, is
    published with `drop`.

  What it can show is kept: a detected miss is a loss. `lossless.json`
  keeps the inputs (declared, used, misses), so that a later amendment
  with a measured rule for publisher detection has a format to extend.
  Events, the only resources with a rate, cannot declare `history` (E019),
  so the rate never had this branch.
- **A window counts from its subscription reaching the owner.** 0.24's
  "a publisher matched late" was named as a cause of incompleteness and
  ruled out by no premise. A sample put before the owner's router knew of
  the subscription is never routed to it. No reader can see that moment,
  so a tool counts the span from its declaration plus its reply timeout:
  a convention, stated as one.
- **A rate's clean pole reads the same rule,** the owner's presence
  included. 0.24 asked a rate window to have lost nothing, and nothing of
  the owner. Losslessness now rests on presence catching a failed path,
  and a rate window over a failure is no more lossless than a population
  window.
- **`history.miss_detection_ms`** (§2.5) said nothing of what it
  declares. It declares that the owner numbers its samples and heartbeats
  every that many milliseconds, which is what the reference writer does.
- **Keeping the bound** (§2.7). An owner keeps it by refusing the write
  that would make a new member live while its live members are at the
  bound: a put of a new state key, a publication on a stream member not
  live, an occurrence of an event member not live. A put to a live key
  adds no member, a delete frees one, and a refused write publishes
  nothing and is never silent. An occurrence beyond the rate is refused
  the same way. 0.24 left this to runtimes; the spec-only owner refused
  already, and the reference runtime now does (#741).

**Changed: wording.**
- **§2.4** says that only a `reliable`, `block` resource has windows a
  tool can read clean from.
- **§2.7's table**: clean and unobservable cells name the established
  rule and the owner's presence for the rate.

**Changed: evidence.**
- **New `conformance/budget/lossless.json`:** the declared QoS, the
  reader's loss and miss detection → lossless or not, with a reason in a
  stated order: `reader_lost`, `misses_detected`, `best_effort`,
  `congestion_drop`, else `reliable_block`.
- **`rate.json`:** its reading's `complete` is renamed `lossless`, the
  same name and meaning as `population.json`'s. Each case gains
  `present`, and five cases pin `owner_absent`, ordered after
  `window_too_short` and before `empty`, as `population.json` orders it.
  No expected value of an existing case changes.
- **`population.json`:** its description says what `listened_s`,
  `lossless` and `present` now mean. No case changes.
- **New `scenarios/budget.md`:** §1–§3 the measurements, §4–§7 an owner
  keeping its bound and its rate. Appendix B lists the measured facts,
  and Appendix C and E index the new files.

**Found while writing it.**
- **A router that shares its process.** The sessions of one process share
  zenoh's receive threads, two by default. With two routers and a reader
  whose callback blocks in one process, 3 of 6 runs lost 674–970 of 1,000
  reliable, `block` samples. The transport closes stalled, and no token
  was withdrawn while the runs lasted. §2.7 names routers in processes of
  their own as a premise a deployment provides, and no tool can see it.
- **A UDP link.** zenoh sends a reliable sample over any link when no
  reliable link is up, so over a UDP link alone it travels best-effort
  (source). That is the other premise named.
- **A rate window across a re-mint** is now unobservable, although a
  re-mint does not reset a rate (0.24). Kept: the old instance's token
  goes, and nothing tells a re-mint's make-before-break from a failure
  that took it.

**Deliberately not changed.**
- **`freshness.v1` §2.5.** Its rule 3, "it knows it lost deliveries", is
  the reader's-loss half of §2.7's rule, and it is about another verdict.
  Fresh rests on a delivery heard, never on none lost. Stale is reported
  "as this reader observed" (§2.11), and §2.4's half interval absorbs one
  lost put. No text version moves.
- **Interceptors.** A router configured to downsample a key drops its
  samples by design, and like an access-control deny it narrows what any
  reader there can see (§8.1's narrowing, 0.8).
- **No lint.** A templated stream declared best-effort is its author's
  choice; §2.7 says only what a tool can then conclude.
- **Best effort is not made complete by length.** A longer window of a
  best-effort stream drops as silently as a short one, so its population
  and its rate stay unobservable from a window. Its finding, more members
  than the bound, stays available from any window.

## 0.24 — 2026-10-10: the population budget (#735)

FJ (#612) left the tools' budget checks dark as profile-backed, beside
kinds, alerts and configuration. The maintainer decided on 2026-10-09 that
the budget is core: `cardinality` bounds a template's population in one
instance (§2.2), and an event's `rate` and `retention` are core fields
(§2.6). Lighting it up showed that the core named the bound and never said
what it counts, when a member is live, what `rate` is a rate of, or what a
tool may conclude from a reading.

**Changed: rules stated (new §2.7).**
- **The bound.** The descriptor's lowered `cardinality` when it states one
  from 1 to the contract's, else the contract's. A value outside that
  range is D007's and does not apply. 4294967295 is no ceiling from either
  source, as §2.2 already said of the contract's.
  - **Across instances, the greatest.** A key names no instance, so a
    resource's members are the service's, and a re-mint's overlap shows
    two instances holding one population. A finding then never rests on a
    bound one of them did not state.
- **Members, and when one is live.** A member is one value of the
  template's parameters: a key, or an event's key without its ULID. An
  owner MUST NOT hold more live members of a templated stream, state or
  event than its bound. Live is:
  - **state:** a key with a value; a deleted key is not live;
  - **stream:** published within the last hour. A stream has no delete,
    so a reader cannot see a member stop. One that forgets a member after
    an hour of silence holds at most the bound. "Since the instance
    started" was rejected: an owner whose entities churn would exceed any
    bound in a long run, and could keep it only by minting instances it
    does not need;
  - **event:** an occurrence within the retention, as §2.2's "cardinality
    × rate × retention" already implied.
- **`rate` is per member,** within any period of its own: at most one
  occurrence of a member in any hour (`rare`), any minute (`low`), or
  `<n>` in any hour (`burst(<n>/h)`). `<n>` + 1 occurrences of one member
  less than the period apart break it.
  - §2.2's key population, cardinality × rate × retention, holds only per
    member: per template it would be rate × retention.
  - An owner keeps it by counting its own occurrences per member, and a
    tool measures it from keys alone. Per instance it could not be
    measured, since a key names no instance, and a re-mint does not reset
    it.
- **What a tool reads.** A state resource's S4 GET that ran to its final
  reply is complete. So is a stream's or an event's subscription window
  that lasted at least one liveness span (an hour, or the retention), lost
  no delivery, and over which the owner was present, its instance token
  held, from start to end.
  - **Why a window can be complete.** A member is live for one span after
    its last publication, so such a window heard every member live at its
    end. These are the premises `rate`'s clean pole already rests on (a
    lossless window of a whole period), plus presence. An owner that
    joined, left or re-minted mid-window is a new instance or a gap. A
    rule that refused every window would leave a stream's population a
    question no reading could ever answer no to.
  - Nothing else is complete: a GET that ended at its timeout, a shorter
    or lossy window or one with the owner absent (a member it never heard
    may be live), an archive.
  - A window shows no state population, however long, since a missed
    delete would count a member twice. A refusal narrows even a complete
    reading (§8.1, 0.8). A rate's spans are measured between stamps of
    one clock where the occurrences carry them, and on the receive clock
    otherwise.
- **What a tool concludes,** to "does this instance exceed its budget
  here?":
  - the finding: more members than the bound in any reading, or `<n>` + 1
    occurrences of one member less than the period apart in any window. A
    lower bound that exceeds is already the finding;
  - clean: at most the bound after a complete reading with a member (a
    complete GET, or a complete window), or, for a rate, a window of a
    whole period that lost nothing and heard an occurrence, none beyond
    the rate;
  - unobservable: within from an incomplete reading (a timed-out GET; a
    window short of one span, lossy, or with the owner absent), no member
    at all (O5), a rate window shorter than one period, deliveries lost;
  - not asked: no ceiling, a template without parameters, an operation, a
    resource without a rate.
- **Evidence:** new fixtures `conformance/budget/` (`bounds.json`,
  `population.json`, `rate.json`), written by hand from the text and
  checked by `zenkey-model/tests/conformance.rs`; Appendix C and E list
  them.

**Changed: wording.**
- **§2.2** points at §2.7 for what the bound counts. **§2.6** says the
  rate is per member, within any period that long. **§3.3**'s
  `cardinality` is the bound the owner keeps and a tool judges against.

**Found while writing it.**
- **An operation's `cardinality`.** E013 requires one on a templated
  operation, and nothing said what it bounds. It is the population of
  values the owner serves calls for. No reading of the owner counts it,
  since the values are the callers', so it is not judged at this version.
- **"At most 1/h"** could be read per calendar hour, as an average, or
  within any hour. It is within any hour, the one reading a tool can
  check from instants alone, and the one an owner keeps by counting.
- **An empty complete reading** could read as within any bound. An empty
  reply set is never a verdict (O5), and a refusal returns one too, so it
  is unobservable.

**Deliberately not changed.**
- **The presence budget (§8.3)** counts tokens in a presence domain, and
  is judged against a deployment's number, not a contract's. §2.7 counts
  members, and says the two are different.
- **D007.** Its range check is unchanged. §2.7 only says that a value it
  reports does not apply.
- **No new lint.** Nothing a contract could state is newly wrong: the
  bound, the rate and the retention keep their syntax and their codes
  (E013, E015, E026, E028).
- **No runtime rule.** The owner's MUST binds every runtime, and the
  reference runtime does not yet refuse a member beyond its bound: that
  is runtime work, not wire.
- **Profiles.** None was needed: `cardinality`, `rate` and `retention`
  are core fields, so the budget is core, and the tools' judgement of it
  no longer waits for #613.

## 0.23 — 2026-10-10: a clock ahead reported by a stream, and the first standard contract a profile publishes (#721, PD)

`health.v1` (text 0.1, draft) is the third profile written, and the first
with a standard contract (core §10, point 1). The contract was written
with the walkthrough, and moves under the profile unchanged. Writing the
text showed one place where the core asked for what its own rule forbids,
and three it left unsaid.

**Changed: rules stated.**
- **Ahead (§4.3): the report is not state.** 0.21 said an owner ahead MUST
  stop writing state and SHOULD report it, "`health.v1` is the standard
  way". `health.v1`'s status is state, so the owner could not. The core
  now says the report is a stream sample: a `health.v1` owner publishes a
  `faults` sample with code `clock_ahead`, and its status goes stale
  (`profiles/health/v1.md` §2.5). The core keeps its SHOULD, and the
  profile adds its MUST.
  - Evidence: `profiles/health/scenarios.md` §4, and `scenarios/state.md`
    §7's step 3, reworded to match.
- **A session's own stamps (§4.1, Appendix B).** A session with its HLC
  enabled, as every serving session's is (§4.3), stamps every put it is
  not given a timestamp for, a stream sample included
  (`Session::resolve_put`, zenoh 1.10.1). So an owner ahead puts its
  `clock_ahead` fault future-dated, and a router re-stamps it, or drops it
  under `timestamping.drop_future_timestamp`: §4.3 says so, since that
  setting loses the report. The same fact bounds §4.2's S1 control: the
  control's put comes from a session whose HLC is not enabled, as a
  client's is not by default, or it arrives with that session's own stamp.
- **One revision, two roots (§9.7).** A contract that moves keeps its
  revisions in the old root, which is append-only, and is published in the
  new one, copied byte for byte. `spec/profiles/.history` is the
  conventional root of the profiles' standard contracts. `health.v1`'s
  revision 1.0 (`sha256:e9dbcdcb…`) is in both, and `zk2 contract
  fingerprint` gives it before and after the move.

**Changed: wording.**
- **§8.2, "State values"** keeps its SHOULD, and says that a profile may
  make it a MUST for its own resources, as `health.v1` does for its status
  (§2.3). Evidence: `profiles/health/scenarios.md` §1.
- **§10** links `health.v1` among the profiles a rule names, and says where
  a standard contract lives: the profile's directory, published in
  `profiles/.history/`, the first being `health.v1`'s. An instance lists
  its `uses` in `profiles` and the interface in `interfaces`, as for any
  contract.
- **R7 and §8.5** point at `health.v1` §2.8: a status that crosses is
  liveness evidence, and health is unobservable where the face closes it.
- **§8.1**, the tokenless set, links `health.v1` §2.7. **Appendix C**
  indexes the two health scenarios the core now cites.

**Deliberately not changed.**
- **§4.3's SHOULD.** The core does not require any report, and still names
  no profile as a dependency: `health.v1` is the standard way, stated in
  the core's own terms (a stream sample).
- **§8.2's SHOULD.** Every other state value keeps it. An owner that holds
  no value at start has nothing to put, and `health.v1`'s status is the one
  every service has.
- **`profiles` in the descriptor (§3.3).** A profile that only defines a
  contract is neither a `uses` entry nor derivation-only, so an instance
  does not list `health.v1` there: its `interfaces` carry it, and a reader
  asks them (`health.v1` §2.7). The union stays as 0.19 defined it.
- **No W105 for `health.*`.** `health.v1` publishes no vocabulary, and
  Appendix D has no interim `health` table, so none of its keys is outside
  one (§10).
- **The tokenless set (§8.1, U22)** is unchanged. `health.v1` recommends
  itself for it near the budget, which §8.1 already says.
- **The archive (§4.4).** A health status is state like any other: an
  archive records it, and its answer is last-known.

## 0.22 — 2026-10-09: one major of a profile per contract (#726)

The Python implementation's live round against 0.20 (PR #725, F-98) built
a contract whose `uses` listed `views.v2` and `views.v10`, to test 0.20's
order. Both implementations accepted it. Yet nothing said which major a
key `views.<key>` belongs to, or which vocabulary W105 reads.

**Changed: a rule stated.**
- **One major per contract (§10 point 2; E002).** An annotation key names
  its profile without a major, so a contract uses one major of a profile.
  Two entries naming one profile at two majors are E002, reported once per
  profile, beside its malformed-entry case. New fixture:
  `contracts/e002-two-majors`. The reference lint now reports it, and no
  contract in `examples/zk2/` is affected.
- **A descriptor may still list both.** Two contracts of one instance can
  each use a different major, so the union in `profiles` (§3.3) can hold
  `views.v2` and `views.v10`. 0.20's order exists for that case.

**Deliberately not changed.**
- **Keys stay major-free.** A key spelled `views.v2.<key>` would make two
  majors expressible, but it changes every fingerprint that holds an
  annotation, for a case no contract has. A profile that needs both majors
  in one contract can publish a new major whose vocabulary holds both.
- **No new code.** E002 already covered `uses`' entries, and D010 is the
  descriptor's analogue: malformed, or listed twice.

hostid.v1 0.3 (#726, F-99) is its own changelog's: where an ephemeral
start is logged.

## 0.21 — 2026-10-09: the first published vocabulary, and a re-put (#720, PC)

`freshness.v1` (text 0.1, draft) is the second profile written, and the
first with an annotation vocabulary: `freshness.ttl_s`, the staleness
horizon of D16, which about 20 contracts of `examples/zk2/` already
declare. The maintainer decided on 2026-10-09 to write it before
`health.v1`, which uses it. Writing it showed what the core had to say
first.

**Changed: rules stated.**
- **A published vocabulary (§10 point 2, §9.2 W105, Appendix D).**
  Appendix D's `freshness` row moves to a table of published vocabularies,
  with the profile's text as its source: `profiles/freshness/v1.md` §4.
  W105 reads a profile's published table where it has one, and its interim
  table otherwise. The keys are unchanged (`ttl_s`), so no contract's codes
  change. §10 says that a published vocabulary replaces its interim table.
- **A re-put is a mutation (§4.2, after S7).** A put that repeats a
  member's current value, as an owner refreshing it makes, carries a
  timestamp the owner set (S1), minted above every stamp it issued (§4.3),
  and the owner's GET answers carry that stamp from then on (S2): a reply
  represents the latest put, not the latest change. Without it, a runtime
  could answer with the stamp of the last change, and a GET reader aging
  the reply (`freshness.v1` §2.6) would find a refreshed value stale.
  - Evidence: `profiles/freshness/scenarios.md` §1, step 3.
- **Ahead (§4.3).** An owner that stops writing state stops its re-puts
  too, and its members go stale, by design.
  - Evidence: `profiles/freshness/scenarios.md` §2, step 5.

**Changed: wording.**
- **§2.4** points at `freshness.v1` §2.4 for the `ttl_s/2` re-put it
  cites, and **R7** at its §2.9 for how a consumer measures freshness
  across a face. §10 names `freshness.v1` among the profiles a rule names.
  Appendix C indexes the two profile scenarios the core now cites.

**Deliberately not changed.**
- **No lint for an annotation's value.** A `freshness.ttl_s` that is not
  a horizon (`1.5`, `"60"`, a negative number) is the profile's to refuse
  (`freshness.v1` §2.1), which reads the resource's freshness as
  unobservable. The core's fixtures that carry odd `freshness.ttl_s` values
  (`e000-integer-range`, `e020-datetime`, `e028-*`, `ok-float-integral`)
  test the core's own lints, and keep their codes.
- **S2's wording.** "The mutation it represents" already covers a re-put,
  once a re-put is a mutation: the paragraph after the table says so,
  rather than a new rule.
- **R7's rule.** It still judges liveness from the freshness of what
  crosses, and says unobservable where nothing does. The profile states the
  measurement (a subscriber's receive clock), and adds streams to what can
  carry it.
- **The tombstone window (S3)** stays independent of any horizon. v1 tied
  tombstone visibility to `ttl_s`; zk2's owner answers its own deletes.
- **The HLC delta (§4.1).** The profile names it as the bound a GET
  reader's clock is trusted to, and the core's value stays 500 ms by
  default.
- **The core still depends on no profile.** Each new mention names
  `freshness.v1` as the standard way to meet a rule the core states in its
  own terms, as §2.4 and R7 already did by name.

## 0.20 — 2026-10-09: a provider on the service's own system, the order of `profiles`, and a derived address (#719, PB)

`hostid.v1`'s runtime landed (PB). A system the runtime mints is not
known before the service starts, so a binding cannot spell a provider on
the service's own host by name. The maintainer decided on 2026-10-09 that
`self.system/<service>` is a provider spelling, resolved at start like the
rest of the configuration. Implementing it, and the descriptor's
`profiles` beside it, showed three more things the core left unsaid.

**Changed: rules stated.**
- **`self.system` providers (§3.2, R1).** A provider whose system position
  is `self.system` names the service's own system, literal or derived:
  `self.system/<service>` and `self.system/*`. A runtime resolves it once,
  at start, and it holds across a re-mint. A tool, which is not a service,
  refuses one, as it refuses a parameter bound to `self.system` (R2).
  - New scenario `bindings.md` §5: a provider and a wildcard on the own
    system, delivered from that system alone, listed resolved, and refused
    to a tool.
- **Listed resolved (R3, §3.3 `requires`).** The descriptor lists such a
  provider as `<system>/<service>`, so a tool draws an edge to an address
  it can find. A parameter bound to `self.system` is still listed as
  configured.
- **The order of `profiles` (§3.3).** 0.19 said "sorted" without an order.
  It is now §9.5's order for `uses`: the name as a string, then the major
  as a number. A sort of the whole strings differs at a major of 10 and
  above (`views.v10` before `views.v2`), and where one name is another's
  prefix followed by a dot (`a.b.v1` before `a.v1`). The reference sorted
  strings, and now sorts as §9.5 does, with a unit test of both cases.
- **A derived address (§8.2).** The address, and every key built from it,
  is fixed before step 1 (a pure consumer's before its instance token). A
  system a profile derives is derived then, before the session opens where
  the runtime can, and a derivation that fails refuses the start as step 2
  does. The `self.system` providers resolve at the same time.
- **No implicit identity (§1.5).** A `self.system` binding is spelled in
  the configuration, so it is not the implicit identity §1.5 forbids.

**Found while implementing.**
- **`self.system` is a plain chunk** (§1.2 allows dots). A system could be
  named `self.system`, and a provider of that name would read as the
  keyword. R1 now says that at a provider's system position it always
  means the service's own system, a system of that name is bound only by
  `*`, and a deployment SHOULD NOT name a system `self.system` or
  `self.service`. R2 already read a parameter's value that way.
- **So D009 cannot see an unresolved provider.** A descriptor listing
  `self.system/teleop` passes D009, as a binding to a system of that name.
  Cascade 7 now says so; `bindings.md` §5 checks the runtime instead.

**Deliberately not changed.**
- **No new D code, and D009 unchanged.** A checker cannot tell an
  unresolved provider from a system named `self.system`, and the order of
  `profiles` is not checked: a tool reads the list as a set.
- **No `self.service` provider,** and no `self.system` at the service
  position: each is the literal chunk it spells. Binding a service to its
  own address has no use the core knows of.
- **No reserved system names in §1.2.** Refusing `self.system` as a name
  would change the lexical rules and `keys.json`. A SHOULD NOT is enough
  for a name nobody needs.
- **The core still depends on no profile.** §8.2 names `hostid.v1` as
  today's derived system, as §3.3 and §10 name it as today's
  derivation-only profile; the derivation, its inputs and its failures are
  the profile's (`hostid.v1` text 0.2).
- **`descriptor.schema.json`** and the descriptor fixtures. A resolved
  provider is an ordinary binding.

## 0.19 — 2026-10-09: profiles that only derive, and where profiles live (#719)

`hostid.v1` is the first profile to be written (#613's first tier,
decided on 2026-10-09). It defines no contract, no annotation and no kind:
it says how a service derives its system name from the machine id. The
core had no place for such a profile:
- §3.3 said `profiles` is the union of the contracts' `uses`, so an
  instance could not declare a profile that no contract uses;
- §10 said a profile contributes through "exactly four points", without
  saying it may use fewer;
- nothing said where a profile's text lives.

**Changed: rules stated.**
- **Derivation-only profiles (§10).** A profile contributes through the
  four points and through no other, and may use any of them. One that uses
  point 4 alone is derivation-only. It adds nothing of its own to the bus:
  what it derives goes where the core already puts it, and an instance
  that follows it lists it in the descriptor's `profiles`.
- **`profiles` (§3.3).** It lists the union of the contracts' `uses` and
  the derivation-only profiles the instance follows. Today that is
  `hostid.v1`, when the instance's system is minted.
  - New fixture `descriptors/ok-derivation-profile`: a descriptor listing
    `hostid.v1`, which no given contract uses, reports no code.
  - Cascade 7 now says why the check cannot verify the union: it cannot see
    which profiles an instance follows.
- **Where profiles live (§10).** Each profile has a directory under
  [`profiles/`](profiles/), with its text, its own changelog, fixtures and
  scenarios. [`profiles/README.md`](profiles/README.md) is the index, the
  template and the process. The first is `hostid.v1`, text 0.1, draft.
- **Wording that follows.** §1.5 points at `hostid.v1`'s text.
  `presence.md` §2's expectation of `profiles` follows §3.3. Appendix C
  indexes the profiles' evidence.

**Deliberately not changed.**
- **No new D code.** A checker still reads `profiles` for its form alone
  (D010). Whether a system is minted is the profile's question, and
  `hostid.v1` §5 answers it from the listing.
- **No registry of derivation-only profiles.** §3.3 names `hostid.v1` as
  today's, and the core depends on no profile. So no lint refuses a
  derivation-only profile in a contract's `uses`: the core cannot tell
  which profiles derive. `hostid.v1` advises against it (§2.8), and its §5
  reads such a listing as unobservable.
- **`descriptor.schema.json`.** Its wording, "the profiles this instance
  follows", already covers both halves of the union.
- **`meta` stays informative.** `hostid.v1` recommends `meta.host`, and
  `meta.zid` of consumers as well as owners. Both are the core's own
  members, and no checker reads them. A profile has no point in `meta`.
- **How a binding names a provider on its own system**
  (`self.system/<service>`, decided with `hostid.v1`) is not in this
  amendment. It comes with `hostid.v1`'s runtime (#719).

## 0.18 — 2026-10-09: two words 0.17 left loose (#716)

The Python implementation read 0.17 cold (PR #715). Both runners passed,
and 0.17's three rules held. Two words in them did not.

**Changed: wording only.**
- **D011's place among the cascades (§3.3; F-92).** Cascade 6, now 7,
  still listed `token` as deliberately unchecked, and no cascade said
  whether a malformed `contract` (cascade 3) suppresses D011. A new cascade
  6 says D011 reads `iface` and `token` only, so it is reported whatever the
  entry's `contract` says, and with or without that contract given. The
  reference already did this. The new fixture `d011-bad-fingerprint` expects
  D003 and D011 together.
- **"Verified at least one router" (§4.2, "A tool's S1 check"; F-93).** 0.13
  calls the routers a session is connected to "verified routers", so the
  phrase could be met by a connection alone. Read that way, a client tool
  with the admin space off would call an owner's own stamp clean. 0.17's
  own list of causes (no admin read, admin space off, no replier id) shows
  the intent: a router's own answer, counted. The text now says so. Both
  implementations already read it that way.

**Deliberately not changed.**
- **"Verified router" keeps its 0.13 meaning.** Verification still starts
  from the routers a session is connected to. Only S1's premise is
  restated, as an answer counted.

## 0.17 — 2026-10-09: what a tool needs that it cannot read off the bus (#713)

The Python implementation read 0.16 cold (PR #712, F-89 to F-91). Its rules
held, but three of them left an implementation guessing about something no
tool can observe: whether an owner is its own router, what its grants are,
and where a tokenless archive is refused. Each gap becomes a rule. In two
places the reference changes, because it was the implementation that guessed
wrong.

**Changed: rules stated.**
- **S1 without a verified router (§4.2, "A tool's S1 check"; F-89).** A
  foreign stamp is a finding whatever else the tool read: an owner that is
  its own router stamps with its own `meta.zid`. An owner's own stamp is
  clean only when the tool verified at least one router, and `meta.zid` is
  none of the zids it knows to be routers. Those are the routers its session
  is connected to, the routers it verified, and every zid a verified router
  lists as a `router` session. Otherwise S1 is unobservable for that owner.
  - The reference doctor used to judge by `meta.zid` alone when it had not
    read the admin space, and read it only for other checks.
    `state-stamp-foreign` now reads it, and `check conform`'s `state-stamp`
    does too, so that a conforming service can still pass. Both apply the
    rule through one function, with a unit test for each pole and a live
    one beside a router whose admin space is on.
  - Python's guess differed in one place. It held a foreign stamp
    unobservable when no router was verified. That stamp is a finding,
    because the owner's own router could not have made it.
- **Where a tool learns its grants (§5.1 O3; F-90).** No tool can observe
  its grants (§11.3). It learns that they let it call from its operator, or
  from the deployment's §11.1 input. A deployment without access control
  lets everyone call. Told so, a silence from a present owner is the
  finding. Not told, the silence is unobservable, because O5 forbids taking
  an empty reply set as a verdict.
  - The reference `check conform` had held such a silence as a finding,
    with a caveat, which is the reading O5 rules out.
  - It now takes `--calls-granted`, the operator's word, after the operator
    alternative of §4.2 (`--trust-admin-space`). Its live test passes the
    flag, and checks that without it the silence is unobservable.
- **Where a tokenless archive is refused (§4.4, §8.2 step 2; F-91).** Step 2
  refuses an owner whose tokenless set names `archive.v1`, whether or not
  it implements the interface, because the set is the deployment's
  configuration. A descriptor that marks `archive.v1` `"token": false` is the
  new D011.
  - The reference moved its refusal from `Archive::start` into the runtime's
    step 2, so every owner is checked.
  - `presence.md` §2 gains step 6, watched through R1 against a control.
  - New descriptor fixtures: `d011-tokenless-archive` and `ok-archive`.

**What this costs.** zenoh leaves a router's admin space off by default. A
tool that cannot read it now reports S1 unobservable, where it used to read
clean. That is the honest outcome, and the same one the doctor gives for a
storage it cannot see. A deployment that wants S1 judged from outside turns
its routers' admin space on, and grants its tools the admin read (§11.1).

**Deliberately not changed.**
- **No operator word that owners are not routers.** The S1 premise could
  have had a flag like `--calls-granted`. It is not needed, because the
  admin space answers the question when it is on.
- **The descriptor does not state its session's mode.** `meta` stays
  informative and unchecked (§3.3). A mode no tool could verify would not
  replace the routers' own word.

## 0.16 — 2026-10-09: what the tools' last verbs could not decide (#708)

FK1 built zenctl's `why`, `check conform`, `storage gen` and `admin graph`
for zk2 (#702–#705, PR #709). It found seven places where the spec left a
tool guessing. The reference's behaviour becomes the rule, with two small
reference changes. Each rule has a test.

**Changed: rules stated.**
- **Retention is not a storage's to enforce (§2.6, Appendix B).** zenoh
  1.10.1's storage manager garbage-collects tombstones, not values, so a
  union storage never prunes an occurrence by its retention. The retention
  is the bound a consumer applies on replay. `storage gen` warns
  `retention_not_enforced`.
- **An archive is never tokenless (§4.4).** Consumers and tools find
  archives by their `archive.v1` token for last-known reads (S6), so a
  tokenless archive would be invisible. The reference runtime now refuses
  to start one; there is a test.
- **O3 judged from outside (§5.1).** A tool counts a silence against "every
  call is answered" only under grants that let it call, because an
  access-control refusal is silent too. It says so beside the finding.
  `check conform` already did.
- **A tool's S1 check (§4.2).** A tool that reads the admin space compares
  the owner's `meta.zid` with the verified routers' zids, by value. When
  they match, the owner is its own router, and S1 is unobservable for it.
  The reference doctor's `state-stamp-foreign` now does this; there is a
  unit test.
- **Appendix B** records that §4.2's admin-space verification rests on the
  unstable `Reply::replier_id`. A release that removed it would leave every
  admin answer unverified, and the checks unobservable, never clean.

**Deliberately not changed.**
- **`meta.zid` stays a SHOULD (§3.3).** Both implementations write it. An
  owner without it is reported unattributable everywhere a tool needs it,
  which the tools already say, and never wrongly judged.
- **No union-storage grant is generated (§11.1).** 0.14 states the grant,
  and 0.15's input has no storages yet. The generator waits for a
  deployment that runs one off-router.

## 0.15 — 2026-10-09: what §11 needs to be built from (#695)

The Python implementation built §11's access control from the spec alone
(PR #694): a generator for both postures, run live on zenoh-python
routers. **§11 was not enough on its own.** It had to invent or measure
the input, the message pairs, a tool's admin read and the complement's
key set. It also found two errors, one of them mine in 0.12. These are
F-82..F-88. The reference generator (FJ7) is the rule where it was right,
and it is extended where it lacked a grant.

**Changed: rules stated, so that §11 can be built from.**
- **The input (F-82, §11.1)** is stated abstractly:
  - principals, each bound to a user or a CN;
  - services, with the contracts they implement;
  - bindings, calls and inspected services;
  - whether a tool reads the admin space;
  - archives, and the namespace.

  The format is a generator's own. The reference's enrollment is
  informative.
- **Messages and flows (F-83, §11.2)** are a table per grant. Both
  implementations measured the same pairs. A liveliness read needs its
  egress `liveliness_token` too.
- **The complement's key set (F-85, §11.2)** is the deployment's own keys:
  declared resources, each service's `@zk/**`, and the contract keys.
  Undeclared keys stay open under `allow`.
- **"Every principal" is compiled into each policy (F-87, §11.2).** In
  zenoh 1.10.1, measured, a catch-all subject makes the per-user subjects
  lose their denies. The reference already compiled the `@/**` deny into
  each policy.

**Changed: a grant added, and the reference generator extended.**
- **The admin read (F-84, §11.1 Tool).** Under `deny`, no grant reached the
  admin space, so a tool could not check S4.
  - A tool that checks S4 or runs a doctor now holds `query` on
    `@/*/router` and `@/*/router/**`, and their `reply`, never namespaced.
  - The reference enrollment's `[[tool]]` takes `admin = true`. The
    generator emits `admin-read-in` and `admin-read-out` (grant
    `admin_read`).
  - The walkthrough enrollment's `ops` tool uses it, and the pinned plans
    are re-blessed.

**Changed: two errors fixed.**
- **What a storage is (F-86, §4.2, against 0.11).** A router's admin space
  records each queryable as `@/<zid>/router/queryable/<key expr>`. The
  record of a `**` queryable, such as an owner's `…/state/**`, answers
  S4's storages selector. So 0.11's "nothing under the second selector"
  never held with an owner present.
  - A storage is now an answer whose key the selector includes, ending
    `…/storage_manager/storages/<name>`.
  - The reference's parser already read it that way. The text was wrong.
- **`security.md §3` step 3 (F-88, against 0.12).** It expected R1 to
  refuse `S` under each posture. Under `allow`, a session that is no
  principal matches no subject and gets everything (§11.3), so its spoof
  is answered, and only the replier check keeps S4 from clean. The step
  now runs `S` as a principal and as a non-principal, with the right
  expectation for each.

**Deliberately not changed.**
- **No input format is made normative.** Deployments describe themselves
  in many ways. The spec states what a generator must know, not how it is
  written.

## 0.14 — 2026-10-09: what access control measured (#689)

zk2's `acl gen` (#612, FJ7, PR #692) was built against spike S14's
principals and run live on zenoh 1.10.1. It measured four facts §11 had
wrong or left out, and found nine gaps. The generator's behaviour becomes
the reference.

**Measured, now stated.**
- **Value replies and error replies are checked differently (§11.2).** A
  value reply is checked against its own key, and an error reply, which has
  none, against the query's. S14's general claim holds only for refusals.
  So a provider's value replies pass through Own, and the consumer
  selectors granted for its ingress `reply` exist for its refusals.
- **Under `allow`, an ungranted wildcard GET gets nothing back (§11.3).**
  Each value reply is denied by its own key.
- **Under `allow`, a wildcard call is in no deny (§11.3).** A `fanout =
  "allowed"` operation executes on every provider for a principal never
  granted it. Such an operation that must not run for everyone MUST be
  `fanout = "forbidden"` under `allow`, or the deployment runs `deny`.
- **A far router in a south region needs declarations sent toward it
  (§8.5).** Its queries are never routed without an egress
  `declare_queryable` grant toward it. The generator's `face-declarations`
  rule is this grant.

**Changed: the grant shapes (§11.1).**
- **Own** now names `reply` on ingress, and its egress: queries and
  subscriber declarations on its own keys. Both came from S14, unstated
  until now.
- **Presence reads the descriptor too.** It now includes the descriptor's
  GET and subscription (§3.3), which share the `@zk` subtree.
  - Without them, a consumer could not resolve a token's `fp16` (§8.4),
    and a tool could not draw the graph.
  - The generator's presence rules gain `query` and `declare_subscriber`
    on ingress, and `reply` and `put` on egress.
  - FJ7's live test now reads a descriptor under the grant, and finds it
    silent without.
- **A Tool shape**, for a principal with no address: Consume, Call and
  presence on what it reads, calls and inspects.
- **Archives:** Own, Consume on their records and on peers' archive forms
  of them, and presence on owners and peers, as the generator emits.
- **History:** a consumer's advanced subscriber MUST NOT declare a
  subscriber-detection token, whose key would sit under the provider's
  prefix. The reference consumer declares no advanced subscriber.
- **A union storage** (§2.6) is the one cross-principal serving grant, and
  a deployment names it explicitly. It is not generated at this version.
- **The namespace:** grant keys carry it, and the admin space never does.

**Changed: other rules stated.**
- **§11.2:** an R2-narrowed grant has no complement by inclusion, so under
  `allow` its unnamed members stay readable. The generator warns
  (`complement_partial`).
- **§11.3:** a session matching no subject gets `default_permission`, so a
  deployment under `allow` MUST refuse unauthenticated sessions at the
  link.
- **§8.5:**
  - access control is per hop, and the near router sees a far router as
    one principal carrying the union of its side's grants;
  - `link.v1`'s exceptions to the `@stream` deny are its own (#613), and
    the generator denies `@stream` wholesale.

**Deliberately not changed.**
- **No union-storage generation.** The shape is stated; emitting it waits
  for a deployment that runs one.
- **`link.v1` downsampling** is not modelled in the generator.

## 0.13 — 2026-10-09: a far router is verified through the routers that list it (#687)

The Python implementation's round against 0.12 (PR #686) found F-81.
0.12 verified an admin answer only when it came from a router the tool's
session is connected to, and a client connects to one router at a time
(Appendix B). So with two linked routers, a client tool got the far
router's honest answer and could not count it, and S4 could never be clean
in a deployment of two or more routers.

**Changed: rules stated.**
- **Verified routers, outward (§4.2, "Who answered").**
  - The routers a tool's session is connected to, and the session itself,
    are verified.
  - So is every zid a verified router's own answer lists among its
    `sessions` with `whatami` `router`, and so on outward.
  - An answer counts when its replier id is its key's zid and that zid is
    a verified router.
  - **Measured on zenoh 1.10.1** (`admin_spoof.rs`): R1's document lists a
    linked R2 as `router` and every client as `client`, the spoofer
    included, and each answer carries its sender's own replier id. Appendix
    B states the document's shape.
- **`security.md §3` step 4** runs the far router and a self-consistent
  spoof together.

**Changed: the reference, here.**
- **The doctor** verifies routers outward through those session lists, and
  says why each unverified answer is unverified:
  - no replier id;
  - a replier other than its key's router;
  - its router's own answer unverified;
  - no verified router lists it.

  A live test runs two linked routers with a client tool: both routers are
  verified and S4 is clean, and a spoofer on its own key is not trusted.

**Deliberately not changed.**
- **A tool need not connect as a peer to every router.** A peer tool
  connected to each router verifies them all directly, as zk2py measured,
  but a deployment's tools are usually clients. The outward rule gives the
  same answer through one router.
- **Unmeasured:** whether a storage manager's own admin replies carry the
  router's replier id. An in-process router cannot load the plugin. If
  they did not, their storages would read unverified, which withholds a
  clean verdict and never invents one.

## 0.12 — 2026-10-09: who may answer the admin space (#684)

The Python implementation's round against 0.11 (PR #683) found F-80:
**any session can answer the admin space**. A plain client declaring a
queryable on `@/<zid>/router` turned S4's check from unobservable to
clean: the false clean 0.10 forbids. The reference's doctor had the same
hole. It is fixed here.

**Measured, beyond the finding.** zk2py's first defence was to accept an
answer only for a router its session is connected to, judged by the zid
in the key. That is not enough. A spoofer chooses the key, so it can
answer on the real router's own key. The reference measured this on zenoh
1.10.1 (`zenkey/tests/admin_spoof.rs`):
- with the admin space off, the spoof on the router's own key is the
  only answer;
- the reply's replier id names the spoofer, not the router.

The replier id is what tells them apart. The key and the document never
do.

**Changed: rules stated.**
- **Who answered (§4.2).** A tool counts an admin answer as a router's
  only when the reply's replier id is the zid its key names, and that zid
  is a router its session is connected to, or the session itself.
  - Any other answer is unverified, and never contributes to a clean
    verdict.
  - The replier id is unstable API (Appendix B, now stating what it
    names). A tool that cannot read it holds every answer unverified.
  - An operator MAY tell a tool to trust every answer when the grants deny
    `@/**` queryables to every principal, which no tool can observe.
- **No principal declares queryables under `@/**` (§11.1).** The routers
  serve the admin space themselves. A generator allows it to none under
  `deny`, and denies it to every principal under `allow`. §11.3 states the
  fact.
- **`security.md §3`** runs the spoof with the admin space off and on, and
  then under generated grants. That last step waits for FJ7's generator.

**Changed: the reference was wrong, and is fixed with this amendment.**
- **The doctor (`zenkey-fleet`)** read every admin answer as a router's.
  - Now it records each reply's replier id (`AdminEntry::replier`) and
    verifies every answer as above. It lists unverified ones as unjudged,
    naming the key and who answered, so `storage-on-state` and
    `router-version-skew` are never clean beside one.
  - `DoctorSpec::trust_admin`, which is zenctl's `doctor
    --trust-admin-space`, is the operator's alternative.
  - The live storage test played a storage manager from a raw session,
    which is the spoof, so it now runs trusted.
  - A new live test runs the spoof with the admin space off and on.

**Deliberately not changed.**
- **The core still requires no unstable API.** The replier id is how a
  tool verifies, and a tool that cannot read it loses the clean verdict,
  not its correctness.

## 0.11 — 2026-10-09: how a zid compares, and what S4's check reads (#681)

The Python implementation's round against 0.10 (PR #680) found three gaps,
F-77 to F-79, and one editorial slip in 0.10. One gap was a real bug in
the reference's doctor, and is fixed here.

**Changed: the reference was wrong, and is fixed with this amendment.**
- **A zid compares by value (F-78, §3.3, Appendix B).** zenoh 1.10.1 writes
  a zid as lowercase hex without leading zeros: the owner example's
  `meta.zid` was 31 digits, where `descriptors/ok-full` shows 16. The
  doctor's `state-stamp-foreign` compared the two texts, so a `meta.zid`
  spelled with a leading zero, or in capitals, would have called an owner's
  own stamp foreign.
  - **The rule:** a tool MUST compare two zids by value, never as text. An
    owner SHOULD write `meta.zid` as zenoh writes it.
  - **The fix:** the doctor now compares by value. A unit test pins it.
  - **What did not need fixing:** zk2py already compared numerically. The
    tooling guide's O7 now says so too.

**Changed: rules stated.**
- **What S4's check reads (F-79, §4.2).** 0.10 sent a tool to "the
  routers' storage admin space" without naming its keys. The reference
  reads two selectors:
  - `@/*/router`, for the routers that answer;
  - `@/*/router/**/storage_manager/storages/**`, one key per storage, its
    value the storage's configuration with its `key_expr`.

  A storage whose `key_expr` intersects an owner's state breaks S4. A
  router that answers the first selector and has nothing under the second
  runs no storage. When no router answers, the check is unobservable.
  zk2py read the router document's `plugins`, which agrees for a router
  with no plugin.
- **A role's `optional` against its contract (F-77, §3.3).** For a role a
  contract declares, a tool takes the need from the contract. A
  disagreeing `optional` is listed under "Not checked, deliberately", and
  `optional: false` written out is the same as absent.
  `descriptors/ok-optional-unchecked` pins both, with no code. This is what
  the reference and zk2py both did.

**Editorial.** In §9.8, 0.10's bullet on revision order was inserted inside
a paragraph and swallowed its second half ("Each rule below is a
transition…"). The paragraph is whole again, and the bullet follows it.

## 0.10 — 2026-10-09: what a doctor can and cannot decide (#677)

Writing zk2's `doctor` (#612, FJ6, PR #678) found eight places where a
check was undecidable, or rested on something the spec called
informative. The doctor's behaviour becomes the rule, as the reference's
has since 0.5. Two items are runtime fixes, made here.

**Changed: two wire additions.**
- **`requires[].optional` (§3.3).** A role a component's manifest declares
  (`declared_by: null`) had no way to say whether it is required, so a
  tool could not grade an unsatisfied one.
  - The entry now carries `optional: true` for a role the instance works
    without, and nothing otherwise: absent is required.
  - For a contract's role, it repeats the contract.
  - The reference runtime fills it from the role. It writes it only when
    `true`, so a descriptor without optional roles is byte-identical to
    0.9's. An older strict reader refuses an entry that carries it (D000).
  - `descriptors/ok-optional-role` pins it, and `descriptor.schema.json`
    is regenerated.
- **`meta.zid` (§3.3).** S1's attribution, and the tooling guide's O7,
  compare a state stamp's id with the owner's zid. The only place a tool
  learns that zid is the descriptor's `meta`, which 0.9 called
  informative.
  - An owner SHOULD now state `meta.zid`, as the reference always has.
  - The rest of `meta` stays unchecked.
  - Without it, a stamp's clock is unattributable, never foreign.

**Changed: rules stated.**
- **S4 needs the admin space (§4.2, Appendix B).** A tool checks S4 in the
  routers' storage admin space, which zenoh 1.10.1 disables by default. A
  deployment that wants the check enables it, read-only, for its tools.
  Without it, the check is unobservable, never clean.
- **A fault read from presence shapes holds in two reads (§8.1).** §6's
  grace rule for split-brain now covers every shape: a token a descriptor
  does not list, or an exposed interface with no token. Start-up, re-mint
  and teardown pass through those shapes briefly, by design. The doctor
  already required two reads.
- **What a tool can count (§8.3).** A reader lists only liveliness tokens,
  and only those its selectors and grants reach. Its count is a lower bound
  of the budget's declarations, and it says so.
- **Revisions carry no order on the bus (§9.8).** A bundle keeps no
  `minor`. A tool MAY order two revisions by the `minor` their descriptors
  state, when the two differ. Otherwise it classifies both ways: clean only
  when both directions are compatible, a finding when neither is, and
  undecided when they disagree. `minor` stays unchecked (§3.3).
- **What a tool can see of an archive (§4.4).** No alignment status is
  published at this version: a tool sees each key's `confirmed`, so an
  empty archive reads as aligned, and the tool says so. A status is
  profile work (#613).

**Changed: the runtime, here.**
- **`zenkey::shm::memlock()`** returns `Limited`, `Unlimited` or
  `Unknown`. `memlock_limit()` folded the last two into `None`, so the
  doctor read an unreadable limit as unlimited. The doctor's
  `shm-memlock-low` is now unobservable when the limit is unknown.
- **The doctor reads `optional`** for a manifest role. A required one
  unbound is an error, and an optional one is info, where 0.9's doctor
  could only warn.

**Deliberately not changed.**
- **The descriptor's `format` stays `zk2-descriptor/0.1`.** The addition
  is optional and written only when `true`. The core is pre-1.0, and every
  implementation follows each amendment.
- **No alignment status is invented for `archive.v1` here.** That belongs
  to the profile's own spec (#613), not to the core.

## 0.9 — 2026-10-08: the order of an owner's refusals, and a scenario 0.8 got wrong (#670)

The Python implementation's round against 0.8 (PR #669) found three things,
and one reference bug. They are resolved as before: **the reference's
behaviour becomes the rule**, unless it is a bug. Here the bug was in the
reference's interop example, and is fixed with it. Each rule is pinned by a
scenario step that the reference runs as a test.

**Changed: rules stated.**
- **The order of refusals (F-74, §5.1, "Answering").** Before any handler
  runs, an owner refuses a call for the first of these that applies:
  1. a key expression that is not concrete, on an operation that forbids
     fan-out (`fanout_forbidden`, O2);
  2. an operation not exposed now (`unavailable`, O3);
  3. a key that names no member (`invalid_request`).

  O2 and §5.1 both claimed a wildcard call to a fan-out-forbidden template
  whose parameter chunk is not canonical. The reference checks O2 first,
  and so did zk2py. `operations.md §2` step 1 now makes that call.
- **Sending nothing needs no member (F-76, §5.1, "Answering").** Only a
  reply needs a key. A server over a template whose handler names no
  member and sends nothing ends the call as zero values, then completion,
  when no `summary` is declared. When one is declared, it is answered
  `internal`, as any `many` handler without its summary is. This is the
  reference's behaviour and zk2py's guess. `operations.md §2` step 6 pins
  it.

**Changed: a scenario 0.8 got wrong.**
- **presence.md §6 step 3 (F-75).** It read `zk2/**`. By §1.3's guard, that
  selects no control token, so its "no token" could never fail, timeout or
  not. It now reads `zk2/*/*/@zk/instance/*` with an owner present: the open
  read holds the token, and the held read is empty with `Timeout`. The
  reference test it mirrors had the same flaw, and is fixed the same way.
  zk2py already read both.

**Changed: the reference was wrong, and is fixed with this amendment.**
- **The interop owner example exposed templated operations it did not
  serve.** `zenkey/examples/owner.rs` declared queryables only for
  operations without template parameters. Calls to the templated ones it
  exposed were silent, which breaks O1 and §8.2's "exposed" (alive ⇒
  callable). These were zk2py's 2 XFAILs in `py-live`.
  - **The fix:** it now serves every operation, a templated one over the
    whole template (§5.1). A call whose key binds the parameter is echoed
    on that member's key. An echo to a fan-out that leaves the parameter
    unbound names no member, and is refused `internal`, as §5.1 says.
  - **The test:** `owner_example.rs` checks both.

**Deliberately not changed.**
- **No new error code** for a fan-out that leaves a parameter unbound on a
  server that cannot name a member. `internal` stays, because the server is
  the one that could not answer, and §5.1 already says so.

## 0.8 — 2026-10-08: a refused presence read, and what implementing 0.7 found (#664)

Two sources, 10 items:
- **The runtime catching up with 0.7 (#660, FH2)** found that a presence
  read refused by access control looks complete and empty, plus six
  smaller gaps.
- **The Python implementation's round against 0.7 (#663)** found three:
  F-71 to F-73.

Each is resolved as in 0.5–0.7: **the reference's behaviour becomes the
rule**, unless it is a bug. One was a bug, in `zenkey-model`, and is fixed
here (the naming of an undecodable type, below).

A fixture pins each static rule: 3 new compatibility cases. No existing
expectation changed. The live rules land in scenarios:
- `presence.md §6`, new;
- `operations.md §1`, rewritten, and `§2` steps 4–5;
- `state.md §1` step 3;
- `types.md §2`;
- `security.md §1`.

The reference runtime gains a test for each live rule it had not yet
shown.

**Changed: rules stated, by section.**
- **A refused read is complete, and empty (§8.1, §11.1, §11.3, O5,
  Appendix B).** This is the important one.
  - **The behaviour.** A router whose access control refuses a liveliness
    GET answers it the way it answers a selector no token matches: a
    final reply, no token, and no error reply. Measured on zenoh 1.10.1 with
    a `liveliness_query` deny on the query's ingress at the router. The same
    rule on `egress` alone refused nothing.
  - **Why it matters.** O5 has a tool attribute silence through presence. A
    tool that is refused both a call and the presence read reports the
    service absent. That is a wrong verdict, and it is indistinguishable
    from a right one.
  - **The rule.** The Consume and Call grants now include liveliness reads
    on the `@zk` subtree of every service they name. A tool reports absence
    as what its reader could see, and says so where it cannot rule out a
    refusal.
- **A read that timed out shows it (§8.1, Appendix B).** In zenoh 1.10.1, a
  liveliness GET that reaches its timeout ends with the error reply
  `Timeout`, and one the routers finished ends with none. A read with any
  error reply is possibly incomplete. The reference reads completeness
  this way since #660, instead of guessing from elapsed time.
- **`["null"]` is the null schema (F-71, §7.3).** A `type` is read as a set
  of names everywhere in the subset, so `"null"` and `["null"]` are one
  null schema, and a nullable form may spell its null branch either way.
  This is the reference's behaviour. `nullable-null-as-list` pins it.
- **"As written" is by text (F-72, §9.8).** Inside `oneOf`, `anyOf` and
  `prefixItems`, a `$ref` back to a target already being followed is
  compared by its `$ref` value and siblings, annotations dropped, not by the
  target it resolves to.
  - **The consequence.** Renaming a recursive definition reached from inside
    one of those keywords is review, although the type is the same.
  - **Pinned by** `anyof-recursive-renamed`. Its control,
    `anyof-recursive-described`, shows that recursion ends and that an
    annotation is no change.
- **The tick is not observable from outside (F-73, `state.md §1`).** A tester
  can neither arrange two puts within one clock reading nor tell from the
  stamps that they fell in one.
  - **The scenario** now asks only that v4's stamp exceed v3's.
  - **The tick itself** is checked with a clock the implementation controls.
    The reference does it in §7's catch-up: its clock reads behind the
    record, and the stamp is the record plus one NTP64 unit.
- **Observing target and consolidation (`operations.md §1`).** zenoh 1.10.1
  does not give a queryable a query's target or consolidation, so a capture
  at the server cannot show them. The scenario shows them by behaviour, and
  that is the evidence it asks for:
  - a call returns on its first reply while its server holds the query
    open (`None`);
  - a second instance on the same router runs none of the calls the first
    runs (`BestMatching`).

  A capture of the caller's outgoing queries MAY add to that evidence.
- **One member per call, whatever `replies` is (§5.1).** The text said it
  for `replies = "one"`. A template-wide server answers for one member per
  call with `"many"` too: every value goes on that member's key, and naming
  a second member is refused to the handler (`operations.md §2` step 5).
- **A non-canonical chunk names no member (§5.1).** A server over a
  template refuses `invalid_request`, before any handler runs, a call whose
  concrete parameter chunk is not a canonical slug (§1.4). This holds for a
  fan-out as for a concrete call (`operations.md §2` step 4, `§3` step 3).
- **From a token to a fingerprint (§8.4).** An interface token's `fp16` is
  not enough to retrieve by. A tool reads the full fingerprint from the
  instance's descriptor, and retrieves by that. There is no retrieval by
  prefix.

**Changed: the reference was wrong, and is fixed in `zenkey-model`.**
- **An undecodable type is named as a decoded one is (§7.2, `types.md §2`).**
  `decode` named a JSON Schema type that failed to decode with its wire
  (`json:Status (cbor)`), while a tool names a decoded one `json:Status`.
  `decode::declared` is now the one spelling, the type reference as written
  (§9.1). The wire moves into the reason (`as cbor: …`). The fleet's
  renderer takes the function rather than keeping a copy.

**Recorded: the fix belongs to other work.**
- **The grant generator (#612, FJ7, `acl gen`)** MUST emit the new
  liveliness reads of Consume and Call. `security.md §1`'s new step is
  unmeasured until it does.
- **The Python implementation** follows 0.8 in its next round. Its live
  harness still marks the Rust owner example's two 0.7 deviations
  (F-65, F-68) as known. Both now pass since #660, which was measured:
  129 passed, 0 failed, 2 XPASS.

**Deliberately not changed.**
- **No probe that tells a refusal from absence.** None was measured. A
  reader's own tokens show nothing about what it may read elsewhere, since
  access control is per key expression and per hop. The fix is in the
  grants.
- **No retrieval by prefix.** The descriptor already carries the full
  fingerprint. A GET on a wildcard over contract keys would reach every
  holder of every revision. And a 64-bit prefix is a weaker check than the
  hash §9.6 verifies.
- **A recursive `$ref` is not compared by its target.** That needs a
  comparison of two reference graphs, which the classifier does nowhere
  else. A rename costs one review, never a wrong compatible.
- **S7's tick stays.** Only the scenario's claim to observe it from outside
  is withdrawn.

## 0.7 — 2026-10-08: the live findings, the operations runtime's decisions, and the codegen's gaps (#609, #621, #611)

Three sources, 22 items:
- **The Python implementation's live half (#609):** a minimal owner, state
  reads and calls, interop with the Rust owner both ways. It found 7 places
  where the spec was silent or ambiguous: F-64 to F-70.
- **The operations runtime (#621),** the first implementation of §5 and
  §6, made 13 decisions where they were silent: O-1 to O-13.
- **The codegen (#611)** found 2 gaps at the spec's level: C-1 and C-2.

Each is resolved as 0.5's and 0.6's were:
- **the reference's behaviour becomes the rule**, stated where a reader
  looks for it; or,
- **where that behaviour was a bug**, the corrected rule is stated. The
  classifier is `zenkey-model`'s, and is fixed here. The runtime
  (`zenkey/`) and the codegen (`zenkey-build/`) are not changed by this
  amendment: their fixes are listed below, for the work that owns them.

Resolving C-1 found one more bug, beyond the 22: the classifier never
looked through a `$ref` inside `oneOf`, `anyOf` or `prefixItems`, so a
breaking change could classify as compatible. It is fixed, and listed as
X-1.

A fixture pins every static rule a fixture can check: 8 compatibility
cases and 4 error envelopes. No existing expectation changed. The live
rules land in their scenarios: `state.md §1`, `presence.md §1–§2`, and
`operations.md §1–§8`.

**Changed: the reference was wrong, and is fixed in `zenkey-model`.**
- **A nullable is one type (C-1, §7.3, §9.8).** schemars 1 writes
  `Option<T>` as `{"type": [T, "null"]}` for a scalar, and as
  `{"anyOf": [S, {"type": "null"}]}` for a referenced type; other
  generators write the second for every optional value. The classifier read
  them as two types: a move from one to the other was `type_changed`,
  breaking, although nothing a reader or writer does changes.
  - **The rule:** the second spelling, with nothing else beside the `anyOf`
    that carries meaning, is the *nullable form*. Its *reading* is S, its
    `$ref`s followed, with `null` added to its `type` and, where it has
    one, to its `enum`. It exists when that S is an object with a `type`
    and without `const`, `oneOf` or `anyOf`, the keywords that constrain a
    null too. A form with a reading is compared as its reading.
  - **The one exception:** a form against an `anyOf` that is not one is
    compared as written, both sides, as any `anyOf` changed is. So
    `anyof-add-branch`, whose new revision adds a `null` branch to a
    one-branch `anyOf`, stays review.
  - **Why this rule.** Of the three the decision weighed, it is the only
    one that loses nothing:
    - *Keeping two types, and calling a move between them review* still
      asks a human to accept a generator upgrade, and leaves every change
      inside S undecided.
    - *Reading the `type` list as the `anyOf`* would make a change inside
      `["integer", "null"]`, breaking today under the `type` rule, review.
    - *The reading* moves the comparison into the decided rules: a change
      inside S is classified as one outside a nullable is, through S's
      `$ref`s. The conditions are those under which `null` added to the
      `type` (and the `enum`) means exactly "S, or null".
  - **What it changes.** On the new cases, 0.6's classifier said breaking
    for `nullable-type-to-anyof`, `nullable-anyof-to-type` and
    `nullable-enum-inlined` (now compatible), review for
    `nullable-inner-retyped` (now breaking), and compatible for
    `nullable-ref-target-changed` (now breaking).
- **Undecided keywords compare through their `$ref`s (X-1, §9.8).** 0.5
  wrote "a `$ref` there is not followed", while §7.3 says any change inside
  `oneOf`, `anyOf` or `prefixItems` is review. A definition reached only
  from inside one was compared nowhere, so a change to it, a field retyped
  included, classified as compatible. Measured on 0.6's classifier: an
  `Option<Struct>`'s struct with a field retyped, and a `oneOf` variant's
  payload retyped (`oneof-ref-target-changed`), both compatible. Inside an
  undecided keyword, a `$ref` is now compared by its target, siblings
  added: a change there is review, and inlining a definition is no change.
  A `$ref` back to a target already being followed is compared as written,
  which ends a recursive type, and a dangling one is `schema_unreadable`,
  as outside.

**Recorded: the runtime and the codegen are wrong, and the fix is theirs.**
Each item states the rule the fix must meet; none is made here.
- **A raw `error` type's detail (F-65).** The `Raw` codec's detail is
  bytes, which a JSON envelope refuses, so every `app` with a raw detail
  goes out as `internal`. §5.2 now says the detail is base64 text.
- **`app` without a detail (F-65).** `OpError` has no constructor for one,
  and the owner example sends `{}`, or empty protobuf bytes, as the detail
  of operations that declare no `error` type, which §5.2 now forbids.
- **The first state value (F-68).** The owner example puts its state value
  after `start()`, so after its tokens. §8.2 now asks for it before.
- **Replicas and `unavailable` (O-10, O-12).** The runtime declares an
  `unavailable` queryable over every optional operation an active instance
  does not expose. An instance serving only replicated operations then
  intercepts calls to an exclusive operation another instance serves. §5.1
  now forbids it.
- **The split-brain check (O-12).** `ownership::split_brain` compares
  tokens only, so it reports replicas. §6 now exempts them, decided from
  the contract and the holders' descriptors.
- **A typed handler over a template (C-2, O-1).** A typed handler cannot
  name the member a fan-out reply answers for: `Call::member` takes
  `&mut self`, the member it names is not shared between a call's clones,
  and `CallInfo` lends only `&Call`. So every fan-out over a templated
  operation served by `serve_one` or `serve_many` is answered `internal`.
- **The codegen's schema check (C-1).** `zenkey_build::check_schema`
  compares the two spellings as written, so a type whose schemars output
  spells an `Option` one way disagrees with a committed schema that spells
  it the other. It should read a nullable form as its reading, as §7.3 now
  says.

**Changed: rules stated, by section.**
- **The descriptor (F-67, §3.3, §8.1, §8.2).** The first descriptor is
  put, when its queryable is declared in step 3, so before any token; a
  re-mint puts the new instance's the same way.
- **State (§4.2, §4.3).**
  - *Observing S1 (F-69).* An owner that is its own router stamps with the
    router's zid, so the check proves nothing. The tester runs the owner
    as a client of a router with timestamping on, against a control: an
    unstamped put through that router arrives with the router's zid.
  - *The tick (F-66)* is the smallest step the timestamp type takes: one
    NTP64 unit, 2^−32 s, in the reference. Any larger step keeps S7, such
    as zenoh-python's 1 ns.
- **Calling (§5.1).**
  - *A concrete call (F-64, O-9)* MUST set `BestMatching` and `None`.
    `Latest` would hold the reply until the query completes, and keep one
    reply per key, so a split-brain's second execution would vanish.
  - *Timeouts (O-8):* the caller's, else the operation's `timeout_ms`,
    else 10 s, zenoh's default. `timeout_ms` had no stated meaning; it is
    the contract's recommendation.
  - *Retries (O-7)* are opt-in, and follow silence only. An envelope is an
    answer, `busy` included: calling again after it is a new call.
- **Answering (§5.1).**
  - *Every call is answered (O-5):* a handler that ends without replying,
    or without its declared summary, is answered `internal`.
  - *A key that names no member (O-4)* is `invalid_request`: the key is
    malformed. `not_found` is for a well-formed member the owner lacks.
  - *The request (O-13).* One that does not decode as the request type is
    `invalid_request`. The decode is the check the core requires: an owner
    need not evaluate the JSON Schema, and a caller does not depend on it.
  - *The active instance (O-10)* exposes at least one of the interface's
    resources. Replicas: one that serves only replicated operations MUST
    NOT answer `unavailable` on an exclusive operation, and replicas SHOULD
    expose the same replicated operations.
- **Fan-out (§5.1).**
  - *Over a template (O-1, C-2).* A server over the whole template learns
    only what the key expression binds, names the member each reply
    answers for, and replies on its key, which the call must select. A
    caller relies on a reply's key, and not on one reply per member.
  - *Attribution (O-2).* A refusal cannot be attributed in zenoh 1.10.1: a
    `reply_err` carries no key, and the replier's id is unstable. Who sent
    no value is read from presence, refused and silent alike.
  - *Possibly partial (O-3).* A replier, the replies on one key, is
    complete only with exactly one summary. With none it was cut off; with
    two, several instances answered on one key and cannot be told apart.
- **Call metadata (O-6, §5.1).** A JSON object whose `actor` and
  `request_id`, each optional, are strings where present; other members
  ignored; anything else, a `null` member included, is no metadata. A call
  is never refused for it.
- **`app` (F-65, §5.2).** Any operation may refuse with `app`. With no
  `error` type there is no detail; with one, the detail is optional, and a
  raw type's is base64 text in its JSON envelope. A detail that does not
  fit is never sent: the reference sends `internal`.
- **Serving (§6).**
  - *Replicated serving (O-12).* Each replica holds the interface's token,
    so the token check exempts holders of which at most one exposes an
    exclusive resource, decided from the contract and the descriptors.
    Where a tool cannot read them, the holders are undecided.
  - *The grace period (O-11)* is judged from two presence reads, `grace`
    apart: two or more holders in both, not necessarily the same.
- **Start-up (§8.2).**
  - *Exposed (F-70)* is what the instance serves, as its descriptor says:
    an operation by its queryable, a state by its state queryables and
    publisher, a stream by its publisher, an event by its puts. A
    template with no member yet is exposed by the template. Step 2 refuses
    an optional resource neither exposed nor absent as the descriptor
    says, since a descriptor's exposure is compact. The order of steps 1
    and 2 is free.
  - *State values (F-68).* An owner that holds a state value at start
    SHOULD put it before the tokens, so a GET made on presence finds it.
- **Appendix B** gains the reply error's shape, the default query timeout,
  and NTP64's unit.

**Where the Python implementation's guess and the stated rule differ** (it
was right to guess; these are now decided):
- *Exposed (F-70):* zk2py counts a state only once its value exists, and
  refuses a contract with a required templated resource. The rule counts a
  state without its value, and a template without members. zk2py may still
  refuse to start what it does not serve.
- *New static rules:* the nullable reading (C-1), and `$ref`s followed
  inside undecided keywords (X-1), change the classifier zk2py follows.

zk2py's guesses on F-64 (`None` for every call), F-65 (`app` without a
detail), F-66 (1 ns), F-67 (one stamped put after step 3, before the
tokens), F-68 (state values before the tokens) and F-69 (an owner behind a
router) are the stated rules.

**Deliberately not changed:**
- **No existing expectation.** Every fixture of 0.6 keeps its expected
  value; the classifier's fixes change behaviour only on inputs no fixture
  had. `anyof-add-branch` keeps review through the exception above.
- **The envelope gains no member to attribute a refusal (O-2).** A key or
  an id inside it would change `error.proto`, `error.schema.json`, every
  decoder and the fixtures, for an attribution a replier could claim
  falsely. Refusals stay unattributed until zenoh has a stable way.
- **No JSON Schema validation is required at run time (O-13).** Validators
  differ (§7.3 refused `pattern` for that reason); the decode is the check.
- **`oneOf: [S, {"type": "null"}]` has no reading.** It is not what the
  generators write, and a `oneOf` branch added is the one undecided change
  measured: it stays compared as written. A nullable inside an undecided
  keyword is compared as written too, like everything there.
- **No timeout value of the core's own (O-8).** 10 s is zenoh's default,
  named as such; the scenarios' 1 s still binds conformance runs.
- **No fan-out retries are specified (O-7).** The reference makes none,
  and the core neither requires nor forbids one beyond O4.
- **A split-brain "undecided" is not a new finding class.** It is what a
  tool says when it cannot decide, as silence is never a verdict.
- **The live rules have no fixture.** The first descriptor's put, the
  state value's place, S1's observation, the fan-out rules and the
  replicas' exemption are network behaviour: their evidence is the
  scenarios.
- **The owner example (#610)** is still its own router. `state.md §1`
  needs it as a client of R1, like `presence.md §2` step 4 (0.6): the
  runtime's change to make.

| Id | Resolution |
|---|---|
| F-64 | Rule stated (§5.1 O1: a concrete call MUST set `BestMatching` and `None`); scenario `operations.md §1` |
| F-65 | Rule stated (§5.2: `app` for any operation, no detail without an `error` type, a raw detail as base64 text); runtime fix recorded (the `Raw` codec's detail, a detail-less `app`, the owner example); fixtures `errors/json-app-no-detail`, `json-app-raw-detail`, `pb-app-no-detail`, `pb-app-empty-detail`; scenario `operations.md §3` |
| F-66 | Rule stated (§4.3: a tick is one NTP64 unit, any larger step allowed; Appendix B); scenario `state.md §1` step 3 |
| F-67 | Rule stated (§3.3, §8.1, §8.2 step 3: the first descriptor is put, before any token); scenario `presence.md §1` |
| F-68 | SHOULD added (§8.2: a state value held at start is put before the tokens); owner example's fix recorded; scenario `presence.md §1` |
| F-69 | Rule stated (§4.2 "Observing S1": an owner behind a router, with a control); scenario `state.md §1` rewritten |
| F-70 | Rule stated (§8.2: "exposed" defined; step 2 refuses an optional resource neither exposed nor absent); scenarios `presence.md §1`, `§2` step 5 |
| O-1 | Rule stated (§5.1 "Over a template": a template-wide server names the member, on a key the call selected) |
| O-2 | Rule stated (§5.1 "Attribution": refusals unattributed, presence for the rest; Appendix B); scenario `operations.md §2` |
| O-3 | Rule stated (§5.1 "Possibly partial": exactly one summary, two instances on one key indistinguishable); scenario `operations.md §6` |
| O-4 | Rule stated (§5.1: a key that names no member is `invalid_request`); scenario `operations.md §3` step 3 |
| O-5 | Rule stated (§5.1, O3: every call answered, `internal` for a handler that does not reply); scenario `operations.md §3` step 5 |
| O-6 | Rule stated (§5.1 "Call metadata"); scenario `operations.md §7` |
| O-7 | Rule stated (§5.1 "Retries": opt-in, after silence only, `busy` an answer); scenario `operations.md §4` |
| O-8 | Rule stated (§5.1 "The timeout": the caller's, `timeout_ms`, 10 s; Appendix B) |
| O-9 | As F-64 |
| O-10 | Rule stated (§5.1 "The active instance"); MUST NOT added beside replicas; runtime fix recorded (`Ops::start`); scenario `operations.md §3` step 7 |
| O-11 | Rule stated (§6: two presence reads `grace` apart); scenario `operations.md §8` |
| O-12 | Rule stated (§6: holders of which at most one exposes an exclusive resource are no finding, decided from the contract and descriptors); runtime fix recorded (`ownership::split_brain`); scenario `operations.md §8` steps 4–5 |
| O-13 | Rule stated (§5.1 "The request": the decode is the check); scenario `operations.md §3` step 2 |
| C-1 | Rust fixed (the classifier's nullable reading); rule stated (§7.3, §9.8); codegen fix recorded (`check_schema`); fixtures `compat/payload/jsonschema/nullable-type-to-anyof`, `nullable-anyof-to-type`, `nullable-inner-retyped`, `nullable-null-dropped`, `nullable-ref-target-changed`, `nullable-enum-inlined`, `nullable-enum-null-refused` |
| C-2 | Rule stated (§5.1 "Over a template": what a server and a caller rely on); runtime fix recorded (a typed handler names the member); scenario `operations.md §2` |
| X-1 | Found resolving C-1. Rust fixed (`$ref`s followed inside undecided keywords); rule stated (§9.8); fixture `compat/payload/jsonschema/oneof-ref-target-changed` |

## 0.6 — 2026-10-08: the findings against 0.5, and the archive's gaps (#609, #620)

The Python implementation (#609) was rewritten from 0.5, and found 8 more
places where the spec was silent, ambiguous or said two things: F-56 to
F-63. The runtime's state chunk (#620), the first implementation of §4.4,
found 4 gaps of its own: G-1 to G-4. Each is resolved as 0.5's were:
- **the reference's behaviour becomes the rule**, stated where a reader
  looks for it; or,
- **where that behaviour was a bug**, the Rust is fixed, and the corrected
  rule is stated.

A fixture pins every static rule a fixture can check: 4 contract cases,
1 bundle, 6 descriptors, 3 error envelopes and 2 compatibility cases. No
existing expectation changed. The live rules land in their scenarios.

**Changed: the reference was wrong, and is fixed.**
- **One id, one name (F-62, the contradiction).** Two listed JSON Schema
  files whose JCS bytes are equal share an id. The canonical form listed
  that id once, under the later file's name, while a bundle `$ref` names an
  artifact by stem (§9.4). So a contract could lint clean and build a
  bundle whose `$ref` resolved to nothing: `a.json` and `b.json` identical,
  `c.json` referring to `a.json#/$defs/X`, gave a bundle with the stems
  `b` and `c` only. The Rust builder did exactly this.
  - **The rule:** a later listed file with an earlier one's id is E024,
    once, and is not loaded, as a later file with a taken stem already
    was. Ids are compared, not file bytes: reordered members or other
    whitespace are the same document. In a contract with no E024 and no
    E032, every bundle `$ref` resolves (§9.4).
  - **Why this rule.** It is the smallest of the three the finding named
    that removes the contradiction:
    - *Keeping the first name* fixes a `$ref` to the first file and breaks
      one to the later file, so a contract could still lint clean and
      build a dangling `$ref`.
    - *Listing the id under every name* changes the canonical form's
      shape, makes §9.7's retention identity ambiguous (it replaces each id
      by its artifact's one name), and needs new mechanism in every
      builder and classifier.
    - *E024* reuses a code that already means "two listed files collide on
      what a bundle keys by", and its cascade. It changes no other
      contract's canonical form or fingerprint, and no fixture, example or
      test contract has two such files: every contract under
      `examples/zk2/`, `spec/conformance/`, `zenkey/tests/contracts/` and
      `impl/python/interop/` was checked. A contract that wanted both names
      lists the file once, and refers to it by that name.
  - **The reader's half.** The classifier resolved a `$ref` whose file
    part named no artifact in the referencing document instead, silently.
    Such a `$ref`, or one whose pointer resolves to nothing, is now
    `schema_unreadable` (review), like a descriptor set that does not
    decode (§9.8).
- **CBOR integers (F-58).** "An integer outside 64 bits" was read as
  outside the signed range: 2^63 to 2^64−1 were `decode`, although the
  reference's own encoder writes a `u64` detail that way, and JSON
  decoding holds it. An integer now decodes from −2^63 to 2^64−1, and
  only CBOR's −2^64 to −2^63−1 is `decode` (§5.2).
- **A peer archive's pattern (G-3).** Aligning from an owner-side archive
  read the peer's keys through the recorded selector's archive form. A
  wildcard there also matches a slugged verbatim chunk, which the selector
  itself never does, so the read could bring in explicit state the archive
  was never configured to record. A reply now counts only when the
  selector selects its decoded origin (§4.4).

**Changed: rules stated, by section.**
- **No ceiling (G-1, §2.2, §4.4).** §4.4 said `archive.v1` "declares no
  ceiling", while E013 requires a `cardinality` on a templated resource;
  the runtime wrote 4294967295 and called it a placeholder. That value is
  now the convention: a template whose population no contract can fix
  declares 2^32−1, which reads "no ceiling", and a tool never budgets with
  it. The authoring format does not change. The runtime's comment cites
  the rule.
- **Retention (F-56, §2.6, E026).** The seconds are an unsigned 64-bit
  integer: above 2^64−1 is E026, and 2^63 s, which a signed reading would
  refuse, reaches the canonical form and is E028 there.
- **An unbound required role, observed (F-61, §3.2).** The finding's
  runner watched an owner that was its own router, so the refusal was
  judged on silence. A tester watches through a router that outlives the
  owner, against a control run that does show the token;
  `presence.md §2` says how.
- **The descriptor (§3.3).**
  - *Repeats (F-57).* A repeated capability or profile is one D008 or D010
    for the whole list, however many values repeat; a malformed value
    counts at each occurrence as well, so `["A", "A"]` gives three.
  - *Integers (F-63).* `format` is a bound in a descriptor too, and there
    `uint64` is 0 to 2^64−1: a `cardinality` of 2^64 is D000, and 2^64−1
    above the contract's bound is D007.
- **Archives (§4.4).**
  - *The pattern (G-3).* An origin selector's archive form drops `zk2`,
    keeps `*` and `**`, and slugs every other chunk; a `$*` chunk has no
    form.
  - *Reachable* is judged by the owner's instance token, and a peer
    archive's token appearing triggers alignment too. Peers are read in
    turn, the first with a reply that counts wins.
  - *Retrying (G-2), a SHOULD.* An owner's token can arrive before the
    route to its state queryable, and a read then returns empty. An
    archive repeats an alignment that left keys unconfirmed, a bounded
    number of times. The reference makes 5 attempts. `state.md §5` step 2
    now refuses every read, retries included.
  - *Confirmation (G-4).* A value from the owner is confirmed. One from a
    peer keeps the peer's flag, unconfirmed when the attachment is absent
    or unreadable. A peer's `reply_del` is positive evidence. A reply at
    the held timestamp can confirm a key, never unconfirm it.
- **The error envelope (F-58, §5.2):** the CBOR integer range above.
- **When the wait for presence starts (F-59, §8.1).** From the later of the
  tool's session connecting and the owner's launch. Where the owner is the
  tool's router, that is the connection.
- **Bundles (F-62, §9.4, §9.6).** A bundle whose `$ref` names no artifact,
  such as 0.5's rule built for two identical files, still verifies:
  verification checks hashes, not content.
- **Compatibility (F-60, §9.8).** `oneof_branch_added` needs a `oneOf` on
  both sides. Adding the keyword where there was none, or removing it, is
  `undecided_changed` (review): an absent `oneOf` is no constraint, not
  zero branches.

**Where the Python implementation's guess and the stated rule differ** (it
was right to guess; these are now decided): repeats are one D008 or D010
for the list, not one per repeated value (F-57); a `oneOf` added where
there was none is review, not breaking (F-60); two listed files with one
id are E024, where zk2py followed 0.5 and built the dangling `$ref`
(F-62); and a refusal is watched through a router of the runner's own,
with a control (F-61). zk2py's guesses on F-56, F-58, F-59 and F-63 are
the stated rules.

**Deliberately not changed:**
- **No existing expectation.** Every fixture of 0.5 keeps its expected
  value; the fixes change behaviour only on inputs no fixture had.
- **The verifier does not resolve `$ref`s.** A bundle 0.5 built for two
  identical files stays verifiable, so a history holding one still passes
  §9.7's check. The lint keeps new ones from being built, and the
  classifier reads an old one's `$ref` as unreadable.
- **`descriptor.schema.json` gets no `maximum` for `uint64`.** 2^64−1 has
  no exact double, so a validator that reads numbers as doubles could not
  hold the bound; `format` is the bound, as §3.3 says. (0.5 added `maximum`
  to `contract.schema.json`'s `uint32` fields, which every reader holds.)
- **JSON envelope numbers** get no range rule. Only CBOR, whose integer
  type has a range of its own, needed one.
- **Removing a `oneOf`** loosens what a writer may send, as a branch added
  does, but it was not measured, so it stays review: the asymmetry
  paragraph leaves unmeasured changes to a human.
- **The authoring format** (G-1): the convention is a value, not a new
  spelling. `archive.v1` stays a profile (#613); the runtime's minimal
  contract keeps its value and its fingerprint.
- **No timeout values in the core** (F-59). The starting instant binds the
  scenarios, like their 1 s.
- **The retry's figures** (G-2). The core asks for a bound, and states the
  reference's 5 attempts as informative.
- **The owner example (#610)** is still its own router. A runner following
  `presence.md §2` step 4 needs it as a client of R1, which is the
  runtime's change to make, not the spec's.

| Id | Resolution |
|---|---|
| F-56 | Rule stated (§2.6, E026: unsigned); fixtures `e026-retention-range`, `e028-retention` |
| F-57 | Rule stated (§3.3: once for the list, per malformed occurrence); fixtures `d008-two-repeated-values`, `d008-malformed-twice`, `d010-two-repeated-values`, `d010-malformed-twice` |
| F-58 | Rust fixed (CBOR integers −2^63 to 2^64−1); rule stated (§5.2); 3 `errors/` cases |
| F-59 | Rule stated (§8.1: the later of the connection and the launch) |
| F-60 | Rule stated (§9.8: review); fixtures `oneof-keyword-added`, `oneof-keyword-removed` |
| F-61 | Rule stated (§3.2: watch through a router that stays up, with a control); scenario `presence.md §2` rewritten |
| F-62 | Rust fixed (E024 for a taken id; the classifier's dangling `$ref` is `schema_unreadable`); rules stated (§9.4, §9.6, §9.8); fixtures `contracts/e024-identical`, `bundles/ref-names-no-artifact` |
| F-63 | Rule stated (§3.3: `uint64` is 0 to 2^64−1, D000 outside); fixtures `d000-cardinality-range`, `d007-cardinality-max` |
| G-1 | Rule stated (§2.2: 2^32−1 is "no ceiling"; §4.4); fixture `ok-cardinality-no-ceiling`; `archive.rs`'s comment cites it |
| G-2 | SHOULD added (§4.4: bounded retry); scenario `state.md §5` |
| G-3 | Rust fixed (a peer's reply counts only for a selected origin); rule stated (§4.4: the archive form) |
| G-4 | Rule stated (§4.4: a peer's `confirmed` kept, its `reply_del` positive evidence); scenario `state.md §5` step 3 |

## 0.5 — 2026-10-08: the second implementation's findings (#609, #607)

The Python implementation (#609) was written from `spec/` alone, and passes
every fixture. It recorded 55 places where the spec was silent, ambiguous
or said two things: F-01 to F-45 from its static half, and F-46 to F-55
from its live half, which runs the reference runtime (#610) as a black box.
Each is resolved here, in one of two ways:
- **the reference's behaviour becomes the rule**, stated where a reader
  looks for it; or,
- **where that behaviour was a bug**, `zenkey-model` is fixed, and the
  corrected rule is stated.

A fixture pins every static rule a fixture can check: 21 contract cases, 4
descriptors, 1 set, 3 histories, 6 bundles, 11 error envelopes, 17
compatibility cases, 2 keys and 1 template case. No existing expectation
changed. The live rules land in their scenarios, with what was measured.

**Changed: the live half (F-46 to F-55, §3.2, §3.3, §8.1, §8.4).** The
runtime already behaved this way, except where noted; the spec now says so.
- **Retrieval needs consolidation `None` (F-50), a MUST.** Measured: with
  zenoh's default, a holder's corrupt reply after 2 s was delivered alone,
  and the valid reply, sent at once, never arrived. A caller following
  §8.4's steps would have reported the contract unavailable. The runtime
  already set `None`; §8.4 now requires it on both attempts.
- **The presence rule binds the subscribers (F-47).** Measured: a bounded
  liveliness subscriber nobody drains starves even a callback GET on the
  same session, which ended at its timeout with 257 of 2,002 tokens,
  silently. Every liveliness subscriber on such a session MUST be
  callback-driven or drained, and a GET that ends at its timeout SHOULD be
  read as possibly incomplete. `presence.md §4` said the default GET handler
  alone hangs; zenoh-python showed it does not, so the scenario now states
  what was measured, beside spike S2's Rust result.
- **The replies (F-46, F-48).** A descriptor and a bundle are each answered
  with one reply, `application/json`; the descriptor's has no timestamp and
  no attachment. A bundle reader MUST NOT depend on the encoding: the hash
  is the check. A descriptor GET uses consolidation `None` too.
- **Timeouts (F-49)** are the caller's choices, named in §8.1; the
  scenarios' 1 s is the conformance default.
- **A holder on the caller's own session (F-51)** answers `BestMatching`
  too, so a caller can get two replies; it assumes nothing about the count.
- **An unbound required role (F-52):** the owner MUST NOT start (R1, §8.2
  step 2), as the runtime already refused. It refuses a missing
  configuration, not a missing provider, so R5 and R7 stand.
- **`profiles` (F-53)** is the union of the implemented contracts' `uses`.
  The descriptor checker does not check it.
- **Members (F-54)** exist from the owner's first declaration of one: no
  member, no member token.
- **An unbound optional role (F-55)** is listed with `"bindings": []`, so
  the graph keeps every edge a contract declares.

**Changed: the reference was wrong, and is fixed.**
- **Floats (F-19).** `nan` and `inf` in an annotation became `null` without a
  word, so a contract changed meaning and linted clean. A float that JCS
  writes as an integer beyond ±(2^53−1), such as `1e16`, linted clean and
  built a bundle no implementation verifies (step 6). §9.5 now defines the
  **canonical domain**: an integer within ±(2^53−1); a float finite and,
  when integral and below 10^21, within the same range. Outside it is E028,
  in the canonical form and in a JSON Schema artifact.
- **TOML integers (F-16).** The reference reader accepted 2^63 to 2^64−1,
  which TOML 1.0 does not have, and reported E028 where the value reached
  the canonical form. An integer outside the 64-bit signed range is now
  E000 (§9.1), as in a 1.0 reader.
- **W103 beside E023 (F-23).** W103 fired when the type did not resolve,
  with a message calling it protobuf or raw. It is now judged on resolved
  types only (cascade 6).
- **E035 under E036 (F-38).** E035 checked the *last* declaration of a
  duplicated interface, an accident of a map insert. It checks the first,
  and E036 falls on each later one.
- **D010 (F-06).** A profile listed twice was silent, unlike a capability
  (D008) or an interface (D003). It is D010.
- **Schema positions (F-09, F-10).** `$ref`s were collected anywhere in a
  JSON Schema document, data included, so `"const": {"$ref": "x"}` was an
  E032. §7.3 defines schema positions once; E037, E032 and the classifier
  read only them.
- **What the classifier could not see (F-32, F-33).** Three changes were
  invisible, so a breaking change could pass as compatible:
  - keywords beside a `$ref` were dropped; they are now added to the
    target and compared;
  - `true` → `false` in a property compared as two empty schemas; any
    change to or from a boolean schema is now review;
  - a `required` name with no property was never compared; adding or
    removing one is now breaking.

  Annotations were also stripped by key at any depth inside `oneOf`, so a
  property named `title` there was invisible; they are now stripped at
  schema positions only.
- **The error envelope (F-08).** A CBOR byte string in a `detail` decoded
  as an array of numbers; it is now base64 text, the JSON form of bytes
  (§7.2). Bytes after the CBOR item were ignored; they are `decode`.
- **Bundle entries (F-25).** A schema or extra entry could carry members no
  hash covers, which contradicted "the whole bundle is verified". An entry
  now holds only its members (`shape`). A JSON document holding a number
  outside the canonical domain matches no id, by rule rather than by
  whatever a JCS library writes for it.
- **`contract.schema.json` (F-17)** carries `maximum` on its `uint32`
  fields, so a standard validator bounds them.

**Changed: rules stated, by section.**
- **Grammar (§1, §2.2).** A key is parsed lexically, so a resource chunk is
  any plain chunk, `x-eth0` included (F-02); a ULID chunk's first character
  has no bound (F-01). Parameter types play no part in matching (F-03). A
  tie in rank, which E021 makes impossible in a contract, leaves the first
  listed template the winner.
- **The descriptor (§3.3).** A D-code table, with severity and counting
  (F-04), and the cascades and scope that only fixtures showed (F-05): an
  invalid `iface` is skipped and no longer counts for `declared_by`; a
  malformed fingerprint stops the entry before D004; an interface none of
  the given contracts declares is checked for syntax only. What the checker
  deliberately does not check is listed: `cause` against gates, R3's
  completeness, `declared_by` against the contract's `[requires]`, `params`
  values, `minor` (F-06). A lowered bound of 0 is D007 (F-06). The example
  held `imu` yet gave "no IMU" as a cause; it now shows a held capability
  with a `config` cause (F-07).
- **The error envelope (§5.2).** The decoding edges (F-08): exact encoding
  strings, member types, CBOR tags, `undefined` and indefinite lengths, a
  protobuf wire-type mismatch, a missing protobuf `message`, an empty
  protobuf `cause`.
- **JSON Schema (§7.3, §9.4).** A refused keyword's content is not walked,
  and `definitions` is refused (F-09). A `$ref`'s scheme is a `:` in its
  file part; its fragment is a JSON Pointer used as written, never
  percent-decoded, and `#anchor` is not one (F-10). In a bundle, a file part
  names an artifact by stem (F-11). A duplicate member is E029 (F-12). E024
  falls once per later file with a taken stem, which is not loaded, so
  `json:stem#Name` looks only in the first (F-13).
- **Protobuf (§9.4).** The well-known types compile from protoc 3.21.12's
  `include/` sources, which fix their ids; a listed file's own import of
  them resolves through the import roots first (F-14). A listed file is
  named by the first import root containing it, E029 under none; a nested
  message is a message, an enum is E023; listed files shadow the well-known
  types; every field carries its `json_name`, as protoc writes it (F-15).
- **Authoring and lints (§9.1–§9.3).** TOML datetimes of all four kinds, at
  any depth (F-18). E020 counts a key's value and its name apart, so one key
  can give two, and requirement annotations are checked (F-20). A profile
  without an interim table raises no W105 (F-21). E018 and E033 judge
  resolved values (F-22). A retention may have leading zeros, a rate may
  not; `gate = []` is no gate; `history = false` on an event is E019
  (F-23). "The first" of E021 and E022 is the template that sorts first,
  since TOML gives a table's keys no order; codes do not depend on it, and
  E021 does not take a resource out of W101 (F-39). The 1.1 list is closed,
  and "MAY accept later TOML" now reads "MAY be a parser of later TOML,
  provided it reports these as E000" (F-41). A set check runs only when
  every member loads (F-38). Integers are bounded by the schema's `format`,
  `uint64` to TOML's 2^63−1 (F-17).
- **Bundles (§9.6).** Base64 is RFC 4648 §4, padded, strict (F-24). A
  non-object entry or one without `kind` is `schema_kind`; an extra's
  `media_type` is informative; one id listed twice is one artifact (F-25).
  A `views.document` value is one id string; where a builder finds the
  documents is `views.v1`'s (#613), and a bundle file always writes all
  three members (F-26).
- **History and retention (§9.7).** The check's order: entries in bytewise
  order, stray root entries `directory` and not looked into, then per file
  `io`, the bundle tag, `interface`, `jcs`, the last two both reported
  (F-27). Retention identity is defined apart from the classifier's
  classes, with protoc's default `json_name` (F-28). A history root is
  configured, and a contract's history found by interface id; the examples
  share `examples/zk2/.history` (F-45).
- **Compatibility (§9.8).** "Both directions" means the writer and reader
  roles, never a swap (F-29). Resources pair by kind and template, so a
  toggled `explicit` pairs and a changed kind does not: the
  `kind_changed`/`token_changed` row, which could never fire, now reads
  `resource_removed` (F-30, F-40). An artifact no type reaches is not
  compared (F-31). `oneOf`/`anyOf`/`prefixItems` compare as written, in
  order, annotations dropped; "a branch added" is more branches; the
  asymmetry is deliberate (F-33). The renumber bullet no longer calls a
  renumber a deletion (F-34). Protobuf: messages are compared by structure
  from the named type, oneofs by name, enums by number and closed when the
  candidate's file is proto2; defaults, options other than `json_name`, and
  reserved names are not compared; warnings are names, deduplicated (F-35).
  Explicit presence is protobuf's definition, and a oneof move reports
  `oneof_changed` alone (F-43). `compat/README.md` says where the wrapper
  sits and when a case is `invalid`; only a candidate can be (F-44). F-36
  was resolved by 0.3, and needs nothing more.
- **Documents (F-37, F-42).** Fixture documents cite spec sections instead
  of Rust symbols and design documents. 0.3's case count is corrected (23
  new, not 11), and `compat/expect.json` no longer says the runner only
  checks that inputs load.

**Where the Python implementation's guess and the stated rule differ** (it
was right to guess; these are now decided): CBOR bytes read as base64, not
`bytes_hex` (F-08); a refused keyword's content is not walked (F-09); a
pointer is not percent-decoded (F-10); one key can give two E020 (F-20);
`gate = []` is no gate, not E016 (F-23); a non-object schema entry is
`schema_kind`, unknown entry members are `shape`, an extra's `media_type`
must be a string (F-25); a `views.document` list references nothing
(F-26); `interface` and `jcs` are both reported for one file (F-27); `$ref`
siblings are compared rather than flagged review (F-32); `oneOf` branches
compare in order, so a reordering is review (F-33); a proto2 default change
is compatible, and an enum is closed by the candidate's syntax only (F-35);
template order, not document order (F-39); a oneof move reports one rule
(F-43).

**Deliberately not changed:**
- **No existing expectation.** Every fixture of 0.4 keeps its expected
  value; the fixes changed behaviour only on inputs no fixture had.
- **R3 in the descriptor checker.** That a descriptor lists every
  requirement its contracts declare stays a scenario rule
  (`bindings.md §3`): the checker sees the contracts it is given, not the
  deployment's.
- **Extras.** The core still defines no source for extra documents. That is
  `views.v1`'s (#613), and the core says so instead of guessing.
- **Rule names stay informative.** `expect.json` pins classes and warning
  names. The reference keeps `kind_changed` and `token_changed` as
  unreachable branches; the table no longer lists them.
- **buf.** The protobuf cases added here were not measured with buf;
  `compat/README.md` says so.
- **Protobuf portability.** Canonical bytes stay portable only across
  encoders that match protoc 3.21.12. Naming that release's well-known
  sources pins their ids, and adds no new mechanism.
- **The live rules have no fixture.** They are network behaviour: their
  evidence is the scenarios, with zenoh-python's measurements beside the
  spike's Rust ones. Spike S2's hang stays recorded as measured.
- **No timeout values in the core.** Naming one would bind every deployment
  to a loopback figure; the 1 s of the scenarios binds conformance runs
  only.
- **The descriptor GET's target** is left to the caller: one instance's
  queryable answers it, under `BestMatching` or `All` alike.
- **The runtime (#610)** needed no change: it already set consolidation
  `None`, answered with `application/json`, refused an unbound required
  role, listed unbound roles, and holds no liveliness subscriber.

| Id | Resolution |
|---|---|
| F-01 | Rule stated (§1.2): no first-character bound; fixture `keys.json` |
| F-02 | Rule stated (§1.1): parsing is lexical, a resource chunk is any plain chunk; fixture `keys.json` |
| F-03 | Rule stated (§2.2): types play no part in matching; tie rule pinned in `templates.json` |
| F-04 | Rule stated: §3.3's D-code table |
| F-05 | Rule stated: §3.3's cascades and scope; `ok-unknown-revision` renamed `ok-unknown-interface` |
| F-06 | Rust fixed (D010 twice); rest stated, with what is not checked; fixtures `d007-zero`, `d010-twice`, `ok-unchecked` |
| F-07 | Example fixed (§3.3) |
| F-08 | Rust fixed (CBOR bytes, trailing bytes); edges stated (§5.2); 11 `errors/` cases |
| F-09 | Rust fixed (one schema-position walker); defined (§7.3); fixture `e037-nested` |
| F-10 | Rule stated (§9.4); fixture `e032-fragment` |
| F-11 | Rule stated (§9.4: by stem in a bundle); fixture `compat/contract/cross-file-ref-retyped` |
| F-12 | Rule stated (E029); fixture `e029-duplicate-member` |
| F-13 | Rule stated (E024 counting, first file wins); fixture `e024-stem` |
| F-14 | Rule stated (§9.4: protoc 3.21.12's `include/` sources) |
| F-15 | Rule stated (§9.4); fixtures `ok-protobuf-nested`, `e023-enum`, `e029-outside-include` |
| F-16 | Rust fixed (E000 beyond 64 bits); fixture `e000-integer-range` |
| F-17 | Rust fixed (`maximum` in the schema); `format` stated as a bound (§9.1); fixture `d000-minor-float` |
| F-18 | Rule stated (§9.1: four kinds, any depth); fixture `e020-twice` |
| F-19 | Rust fixed (E028 for `nan`/`inf` and integral floats); canonical domain stated (§9.5); fixtures `e028-float`, `e028-non-finite`, `e028-schema-float`, `ok-float-integral` |
| F-20 | Rule stated (E020 counting, requirements); fixtures `e020-twice`, `e020-requirement` |
| F-21 | Rule stated (§10, W105); fixture `ok-profile-without-vocabulary` |
| F-22 | Rule stated (resolved values); fixture `ok-resolved-operation` |
| F-23 | Rust fixed (W103); rest stated; fixtures `e023-encoding`, `ok-gate-empty`, `e019-history-false`, `ok-retention-leading-zero` |
| F-24 | Rule stated (§9.6); fixture `base64-unpadded` |
| F-25 | Rust fixed (entry members, unportable numbers); rest stated; fixtures `schema-entry-member`, `schema-entry-not-object`, `schema-data-big-integer`, `extra-entry-member` |
| F-26 | Left to a profile (`views.v1`, #613), with what a core implementation does meanwhile; value shape and `"extras": {}` stated; fixtures `no-extras` (bundle and history) |
| F-27 | Rule stated (§9.7's order); fixtures `wrong-directory-not-jcs`, `no-extras`, `stray-entries` |
| F-28 | Rule stated (§9.7 identity, default `json_name`) |
| F-29 | Wording fixed (§9.8: roles, not swaps) |
| F-30 | Superseded by F-40 |
| F-31 | Rule stated (unreferenced artifact); fixture `compat/contract/unreferenced-artifact-changed` |
| F-32 | Rust fixed (`$ref` siblings, booleans, required names); fixtures `ref-sibling-changed`, `boolean-property`, `required-without-property` |
| F-33 | Rule stated, Rust fixed (strip at schema positions); fixtures `oneof-reordered`, `oneof-annotation-only`, `oneof-property-named-title`, `anyof-add-branch` |
| F-34 | Wording fixed (§9.8 renumber bullet) |
| F-35 | Rules stated (§9.8); fixtures `move-between-oneofs`, `proto2-default-changed`, `packed-option`, `message-renamed`, `enum-value-renumbered`, `nested-type-added` |
| F-36 | Resolved by 0.3; nothing more |
| F-37 | Pointers replaced by spec sections (`conformance/README.md`, every `description`) |
| F-38 | Rust fixed (E035 against the first); set loading stated; fixture `sets/e036-first-declaration` |
| F-39 | Rule stated (template order); fixture `e021-shape-types` |
| F-40 | Wording fixed (§9.8 pairing); fixture `compat/contract/kind-changed` |
| F-41 | Wording fixed (§9.1: closed list, "a parser of later TOML") |
| F-42 | Fixed (0.3's count; `compat/expect.json`'s description) |
| F-43 | Rule stated (§9.8 presence); fixture `proto2-to-proto3` |
| F-44 | Rule stated (`compat/README.md`: wrapper location, `invalid`) |
| F-45 | Rule stated (§9.7 history root); `examples/zk2/README.md` states the examples' requirement |
| F-46 | Rule stated (§3.3 "The GET": one reply, `application/json`, no timestamp, consolidation `None`); scenario `presence.md §2` |
| F-47 | MUST extended to the session's liveliness subscribers, SHOULD on a timed-out GET (§8.1); scenario `presence.md §4` corrected to the measurement |
| F-48 | Rule stated (§8.4: one reply, `application/json`; a caller MUST NOT depend on it); scenario `retrieval.md §1` |
| F-49 | Rule stated (§8.1: timeouts are the caller's; 1 s in the scenarios) |
| F-50 | MUST added (§8.4: consolidation `None`, both attempts); scenario `retrieval.md §2` with the measurement |
| F-51 | Rule stated (§8.4 step 1: a caller's own holder answers too); scenario `retrieval.md §1` |
| F-52 | MUST stated (§3.2: an unbound required role, no start); scenario `presence.md §2` step 4 |
| F-53 | Rule stated (§3.3 `profiles`); not checked by the descriptor checker; scenario `presence.md §2` |
| F-54 | Rule stated (§8.1 members); scenario `presence.md §3` step 3 |
| F-55 | Rule stated (§3.2, §3.3 `requires`); scenario `bindings.md §3` |

## 0.4 — 2026-10-08: TOML 1.0, enforced (#607)

**Changed:** §9.1's "a contract MUST NOT need TOML 1.1" gains its lint.
Syntax that only TOML 1.1 has is E000, which stops the load:
- a newline, a comment or a trailing comma inside an inline table;
- the `\e` and `\xHH` escapes;
- a time without seconds.

The reference reader (the `toml` crate, which reads 1.1) now finds these
on `toml_parser`'s event stream. Before, a 1.1-only contract loaded in
Rust and failed in a 1.0 reader such as Python's `tomllib`. Five fixtures
(`contracts/e000-toml11-*`) cover one construct each, and `tomllib`
refuses all five. §9.2's E000 row now reads "not TOML 1.0".

**Deliberately not changed:**
- A reader MAY still accept later TOML. The rule binds what a contract
  needs, not what a reader parses.
- Bare keys outside ASCII are not on the list: TOML 1.1.0 did not adopt
  them, and both readers refuse them already.
- In `e000-toml11-time`, the time stops the load as E000 before E020 is
  ever reached. E020 would have refused it anyway, as an annotation
  datetime.

## 0.3 — 2026-10-08: the classifier's rule set (#618)

**Changed:** §9.8 states every rule the classifier applies, each with its
name, in six tables: interface, resources, delivery, operations, roles and
types.
- **Rows that were missing,** chiefly the reverse directions:
  - required → optional, breaking;
  - `idempotent` false → true, review;
  - `fanout` forbidden → allowed, `replies` many → one, a role removed: all
    compatible;
  - `congestion` either way, review;
  - an optional resource added, compatible; a required one, breaking;
  - `deprecated` added, compatible.
- **Protobuf rules added:**
  - a reserved number reused, breaking;
  - explicit presence toggled, review;
  - proto2 `required`: added, deleted or toggled, all breaking.
- **JSON Schema rules added:**
  - `const` changed, and a required property removed: breaking;
  - `additionalProperties` or `items` gaining or losing a schema: review;
  - toggling them between absent, `true` and `false`, and reordering
    `enum` values: compatible.
- **`compat/` is evaluated.** 70 cases, 23 of them new since 0.2: 12
  contract, 5 JSON Schema and 6 protobuf. (This entry said "11 of them
  new" until 0.5 corrected it.) §0's caveat on `[F: compat/]` is removed.
- **`compat/README.md`** gives the case layout and the departures from
  `buf breaking --use WIRE`, measured in both orders.

**Deliberately not changed:**
- No existing case changed its class.
- Rule names stay informative: `expect.json` pins classes and warning
  names, so a second implementation is free to name its findings.

## 0.2 — 2026-10-08: U23 settled

**Changed:** §8.5's attachment rule gains a second shape.
- **The shape:** a far router in a `gateway.south` region of the near
  router, with the `@zk` deny. The near router keeps its own clients and
  peers south.
- **Measured** (spike S3, U23 addendum): 506 B and no denied key string for
  200 tokens, against 11.3 KB and all 201 router to router. Data crosses.
- **Also updated:** §12's faces row, constrained.md §6, and §13's U23 row.

**Deliberately not changed:**
- The client attachment stays a valid shape.
- A router-to-router link with a deny is still not recommended: the deny
  hides the declarations, but they cross anyway.

## 0.1 — accepted 2026-10-08 (#606)

The first accepted version, after two independent review passes (PR #639).
The second pass reproduced every non-protobuf canonical fixture byte for
byte from §9 alone.

**Decided at acceptance, and folded into 0.1:**
- **U22:** a deployment-configured tokenless set. Interfaces every service
  implements carry no interface token, and the descriptor records it with
  `"token": false` (§8.1, §3.3).
  - *Deliberately not done:* a contract-level flag, which would have
    changed every canonical form and fingerprint.

**Recorded as open:**
- **U23,** to be measured (`gateway.south`) before `link.v1`: settled in 0.2.
- **A TOML 1.1 lint:** done in 0.4.
- **Extras in the reference bundle builder.**
- **`compat/`,** evaluated once the classifier (#618) lands: done in 0.3.
