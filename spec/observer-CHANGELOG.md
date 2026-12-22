# zk2 observer changelog

Versions of the text of [`observer.md`](observer.md). Each entry records
what changed, what deliberately did not, and why, amendment-style, as
[`CHANGELOG.md`](CHANGELOG.md) does for the core.

**Why a file of its own, beside `core.md`.** `spec/` is flat: the core is
`core.md` beside its `CHANGELOG.md`, its schemas and its evidence. The
observer text is a second text at the same level, so its changelog sits
beside it under its own name, and `CHANGELOG.md` stays the core's, which
every link and `scripts/check-spec-status.sh` already read as such. A
profile has a directory because it carries its own fixtures and
scenarios; this text carries none: its evidence is the core's
`conformance/` and `scenarios/`, and the profiles'.

## 0.41 — 2026-12-22: §7.5: a tool behind a face keeps its own link's transport (#1265)

`link.v2` 0.47's half for a tool: its session runs the face's
`[transport]` where its own link is on the face, and not where it is a
client of the far router. What it waits for a reply did not change. The
text stays written against core 0.108.

## 0.40 — 2026-12-08: §7.5: a tool declares a scope's repair beside the declaration again, as core 0.123 says (#1189)

Core 0.123 moves §8.5's repair subscription to the same two horizons of
silence as the declaration again. This is a tool's half.

**What changed.**
- **§7.5, "Declaring again after silence."** A tool's SHOULD declares a
  scope again after two silent horizons, and its repair beside it, where
  it repaired when two more passed.
- **"What a scope costs"** says so too.

**Deliberately not changed.** What a tool concludes of a scope declared
again or repaired: silence still. The text stays written against core
0.108: §8.5's rule is cited, not restated.

## 0.39 — 2026-11-29: §7.5: a tool repairs a scope that declaring again did not, and declares an event's again beside the others, as core 0.121 says (#1185)

0.23.0's release-candidate soak (#1186) found a far reader's
re-declaration repairing nothing while a second reader of the key
shared its router. Core 0.121 adds §8.5's repair subscription. This is a
tool's half.

**What changed.**
- **§7.5, "Declaring again after silence."** A tool's SHOULD declares a
  scope again after two silent horizons, and repairs it when two more
  pass, as core §8.5 says. A scope with no horizon, an event's, is
  declared again and repaired beside the tool's scopes that have one,
  where it was never declared again.
- **"What it concludes."** A scope repaired is still silent until a
  sample arrives (§2). A lost `DeclareKeyExpr` no longer stays lost until
  the transport opens again: the repair rides a key expression of its
  own.
- **"What a scope costs"** names the repair.

**What deliberately did not change.** A tool's horizon, its reading of
the face's `arq`, and what silence lets it conclude.

**Verified.** `zenkey-fleet/tests/redeclare.rs`: two monitors behind one
far router, a stream's watch and an event's each, are repaired at four
horizons by the first monitor's repairs (`constrained.md` §9 step 5).

## 0.38 — 2026-11-29: §3.6: a read never undoes a token heard since it was asked (#987)

zk2py's round 128 (F-629) measured the reference's follower of a
`redundancy.v2` address losing its incumbent in 6 of 39 takeovers. It
read again after the old holder's withdrawal, as §3.6 says. The read,
asked before the watch heard the new holder's interface token, came
back without it, and its absence was applied after the watch had heard
the token. The follower then discarded every later sample,
`no_incumbent`.

**What changed.**
- **§3.6, "A read never undoes a token heard since it was asked."** The
  read and the watch ride two sessions, which no router orders (§3.7).
  A token the watch hears declared after a read is asked stands,
  whatever that read shows. A reader MUST NOT apply the read's absence
  to it. `[Sc: profiles/redundancy/scenarios-v2.md §13]` gains the
  step.
- **And a withdrawal heard since** (round 128's mend, F-635): a read
  that shows a token the watch heard withdrawn after the read was asked
  does not bring it back. It is unconfirmed, and owes a read. Both
  implementations already read it so.

**What deliberately did not change.** The read again after a
withdrawal, its SHOULD and what it establishes of every token the watch
heard nothing of since.

**Not verified.** The reference's follower is changed with this entry;
zk2py's follower already read it so (0 of 54).

## 0.37 — 2026-11-27: editorial: §7.3's tag 0 is no packed type's, after core 0.117's E051, no keyword rule changed (#1152)

Core 0.117 makes a packed type whose layout tag is 0 a lint error, E051
([`CHANGELOG.md`](CHANGELOG.md)). §7.3 said one packed type in 16
carries the tag 0, as a record of any other kind does, and sniffed it.

**What changed.**
- **§7.3, "Tag 0".** A record of any other kind carries 0, and no
  packed type a contract writes does: a contract that declares one at 0
  is invalid. A type a profile derives may (core §7.6, zk2py's F-619),
  and a tool that holds no contract sniffs its record. The sniff itself
  is unchanged.
- **§7.5, "Why the tag".** Another packed type matches a type's tag 1
  time in 15, where every tag matched 1 time in 16: a packed type's tag
  is from 1 to 15.

**What deliberately did not change.**
- **No rule.** A tool still sniffs a payload whose tag is 0, and still
  refuses `tag` under a tag that is not its type's.
- **A heartbeat** keeps its revision's tag, 0 for 1 revision in 16 (core
  §7.5). §7.3 reads a heartbeat by its envelope's form, never as a
  record, so the tag 0 makes it no sniffed payload.
- **No case moved.** `envelope/tags.json` holds no packed type at the
  tag 0.
- **The header** is still written against core 0.108.

## 0.36 — 2026-11-27: editorial: what a tool shows of a held stamp that answers a body its user gave it, and zenoh's facts named by no release, no keyword rule changed (#609, #986, #1165)

zk2py's round 116 found a tool's raw GET read two ways (F-572), and its
round 122 found §0 naming a release where it meant the core's appendix
(F-607). Core 0.116 answers the core's half of each
([`CHANGELOG.md`](CHANGELOG.md)).

**Answered: F-572, an ambiguity. A tool whose GET carries a body its user
gave it.**
- **Before.** Core §4.2 says a held stamp answers only the GET that
  carried it. It also says a reader that holds nothing sends none. A raw
  tool that sends the member's held stamp as its user's body holds
  nothing, and its GET carried that stamp.
- **Now.** Core §4.2's rule on what a reader sends binds the stamp a
  reader sends of its own. A user's body is no reader's. §4.1 says what
  the tool shows: a held stamp that is its GET's own payload, on its one
  key, as unchanged, the member's last mutation being that stamp. Any
  other is `held`, no answer.
- **What moves.** The reference's `zenctl get --body` shows a held stamp
  that answers its own body as "no answer here: held". It moves (#986's
  code half). zk2py has no raw tool that sends a body.

**Answered: F-607's observer half.** "The facts of zenoh 1.10.1 (core
Appendix B)" now reads "zenoh's facts (core Appendix B)". The appendix
holds 1.10.2's and 1.10.1's.

**Deliberately not changed.** No keyword rule, no fixture. The header is
still written against core 0.108.

## 0.35 — 2026-11-21: editorial: §7.5's scope with a `link.v1` policy, a GET and a `host` collection pinned or said, and what a tool given no catalog hears, no keyword rule changed (#609, #1110)

zk2py's round 113 read 0.34 cold, and filed F-556, F-558 and F-559
against §7.5. `freshness.v2` 0.11 answers F-556's reader half
([`profiles/freshness/CHANGELOG.md`](profiles/freshness/CHANGELOG.md)).

**Answered: F-558, minor. Three clauses of §7.5's scope no case
pinned.**
- **A GET, given a catalog.** `scope/faces.json` gains two cases. A
  GET's scope is the state resources, and the catalog adds nothing to
  it. The `link` owner heartbeat key given to a GET is refused, never
  dropped. §7.5 now says why: an owner heartbeat's key is a stream's.
- **A `host` collection in hand beside a `link` key that crosses.** Two
  cases hold `probe.v1` and `health.v1`. Across the RF face the scope
  is `probe.v1`'s seven keys, never the `host` key. With no face policy
  it holds both class keys.
- **A `link.v1` policy** has no case, and the clause is reworded.
  - It said the `link` key is declared "neither under a `link.v1`
    policy". That is true of the plan, and `link.v1`'s `plan.json`
    pins it.
  - A tool across a face takes the reply timeout, `arq` and the
    transport from its policy, and a `link.v1` policy states none. The
    reference refuses one as a face policy. zk2py derives its plan.
  - §7.5 now allows both: a tool MAY refuse such a policy, naming why.
    One that takes it derives `link.v1`'s plan, which lets no owner
    heartbeat key cross.
  - The fixture has no spelling for a policy a tool refuses to take, so
    no case states one.
- **How the four cases were made.** Each was written by hand from §7.5.
  The reference's `zenctl echo --across-face` declares the two
  subscription scopes key for key, 7 and 13 selectors. Its GET's scope
  was checked by its source (`FaceScope::of_given`). Never blessed. 33
  cases.

**Answered: F-559, minor. "Every group where it was given no catalog".**
- **Before:** "The revision of a key" had a tool show by its envelope
  every group where it was given no catalog. Across a face such a tool
  has no scope for the key, and hears no group.
- **Now:** that clause is its own item. Across a face the tool hears
  none. A tool that reads by a selector of its own, on the near side,
  shows every group so, as §7.3 says.

**Answered: F-556, a gap, the tool's half.** §7.5's "Given no catalog"
says what follows from having no scope. The tool hears no owner
heartbeat across the face. It cannot tell an owner that sends them from
one that confirms nothing. Members that go stale to it so are no
finding about their owner (§2).

**Deliberately not changed.**
- **No MUST and no SHOULD.** `RULES.md` lists 295 rules, as before.
  The one keyword added is the MAY above.
- **The first 29 cases** of `scope/faces.json`.
- **What a tool says of a catalog it lacks.** `freshness.v2` §5 says a
  tool can name the catalog an owner's descriptor states. Across a face
  no descriptor reaches it.
- **The header** is still written against core 0.108.

## 0.34 — 2026-11-21: an owner heartbeat's scope across a face, and its groups' revisions (#1110)

Core 0.108 defines the owner heartbeat, and `freshness.v2` 0.9 adopts it:
one put for several interfaces, on
`…/freshness.v2/stream/heartbeats/<class>`
([`CHANGELOG.md`](CHANGELOG.md)). Two of §7.5's rules named the
heartbeat by its per-interface key alone. This text, written against
core 0.108, follows.

**Added: §7.5, "The owner heartbeat", a scope.**
- **Before:** a tool across a face declared each heartbeat's exact key,
  and a `freshness.v2` contract in hand added no scope. So it would
  never hear an owner heartbeat.
- **Now:** a tool given a catalog also has a scope for each owner
  heartbeat key, for each class that a collection in hand has. An owner
  under a catalog may send either form, and a tool cannot tell which
  before it hears one.
- **With a face policy** it declares the `link` class's key where the
  plan lets it cross (`link.v2` §2.9), and never the `host` class's. A
  `link.v1` policy's plan lets neither cross.
- **Given no catalog** it has no such scope: it could read no group.

**Added: §7.5, "The revision of a key", an owner heartbeat's groups.**
- **Before:** the MUST chose a heartbeat's revision among those of "the
  key's interface". An owner heartbeat's key names a class.
- **Now:** an owner heartbeat is not read by those steps. A tool MUST
  read a group with the revision its index names in the catalog it was
  given, as core §8.6 reads an index. The group's tag is its check.
- **Without a catalog**, or for a group it cannot read, a tool shows the
  group by its index, its tag and its size.

**Added: §7.3, "An owner heartbeat".** What a tool shows of one: its
groups with no contract, and what a group vouches for with its revision.
No rule: the MUST NOT on a heartbeat's body binds it as written.

**Evidence.** `conformance/scope/faces.json` gains ten cases, each
stating whether the tool was given a catalog. Its 19 cases state none
and stand as they were. The new ones were computed twice, by two
readings of this text. The group rule cites the core's
`heartbeat/owner.json`, whose `groups` cases read an index through a
catalog and check the tag. `envelope/tags.json` is unchanged: its cases
choose one revision for a key, which an owner heartbeat has none of.

**Deliberately not changed.**
- **The heartbeat's scope and its revision.** Both rules hold for the
  per-interface key.
- **§7.3's MUST NOT.** A tool reads no heartbeat's body as a record, an
  owner heartbeat's among them.
- **Declaring again after silence.** An owner heartbeat's horizon is core
  §8.5's, the shortest of the collections its groups cover.

## 0.33 — 2026-11-08: an event's revision across a face (#609, #980)

zk2py round 107 read 0.30 to 0.32 cold, and filed F-512 against §7.5.
Core 0.104 answers the round's other findings
([`CHANGELOG.md`](CHANGELOG.md)).

**Answered: zk2py round 107's F-512, a gap: §7.5's revision of a key
named no event.**
- **Before:** a tool that read "a mutation, a frame or a heartbeat" with
  no descriptor chose its revision by §7.5's steps. Since core 0.103 an
  events key carries form 4, never a mutation, so the rule missed an
  event.
- **Now:** "a mutation, an event, a frame or a heartbeat". Step 2's tag
  is the type's for a mutation or an event.
- **A bullet** says that an event's key gives a revision a resource once
  its occurrence chunk is stripped. Its tag is its record's type's, as a
  mutation's is (core §7.5).
- **Why it matters.** `modem.v3` 3.4 adds three `face/` events that
  cross every zenoh-modem face, two of them packed. A tool across a face
  holds no descriptor.
- **The reference** reads so already. The fleet's lens reads an event's
  record as a mutation's, and `model::choice` gives a put of any form but
  a frame its type's tag. zk2py reads so too.

**The evidence: `envelope/tags.json`, 36 cases.**
- **Case 9**, the JSON event `oper_change`, carries form 4's CH, `0x80`,
  where it carried a mutation's. Its expectation stands: index 8, by tag.
- **Cases 31 to 35** read 3.4's `face/` events.
  - `face/oper_change` is packed, `OperChangeRecord`, tag 11 (CH
    `0x8b`). Through the deployment's catalog, step 1 leaves 3.4.
  - Under tag 0 it is read with 3.4 and refused `tag`.
  - Through `e3a529fe`, from before 3.4, it is `not_listed`, and shown
    as a packed record by its tag and size.
  - `face/identity_change`, tag 3, under a 32-bit run's chunk (CH
    `0x93`), with nothing held, is a packed record too.
  - `face/device_fault`, a JSON event, with only the four earlier
    revisions held, is `no_resource`, and sniffed.
- **The catalogs** gain `29bf7d47`, the example's catalog since 3.4,
  inline, so the fixture does not move with the example. The history
  already held 3.4's bundle, at index 10.
- **`size`** is the bytes after an event's time.
- **The tags** come from an independent reading of core §7.6's layout
  form. It gives `OperRecord` the 4 that case 2 expects.

**Deliberately not changed.**
- **Steps 1 and 3**, and what a tool says. Step 3's "read alike" already
  covers an event's type: a packed type's layout form, or a type's kind
  and name on its `encoding`.
- **§7.3.** Its event bullet already reads the record after the time,
  and "Not its type's tag" holds of a record in any envelope.
- **`RULES.md`** counts 274 rules with core 0.104's, 83 of them the
  observer's: the MUST's object is widened, its role unchanged.
- **The header** is still written against core 0.103: nothing here reads
  0.104.

## 0.32 — 2026-11-08: an event's last chunk, its occurrence chunk (#980 C2d)

Core 0.103 (#980's C2c and C2d) has an owner key each occurrence by its
run and seq, and refuses a key that ends in a ULID. This version is
written against core 0.103.

**Changed: §7.5's scope.** An event's last chunk, its occurrence chunk,
is a wildcard. The ULID it named beside it is no zk2 key's now.

**Deliberately not changed.**
- **No rule.** §7.3's event bullet already reads the stamp from the key
  and the time from form 4, and a ULID's key, refused by the grammar, is
  no key a tool resolves.

## 0.31 — 2026-11-08: across a face, a refused selector refuses the read, and a device face's plan (#990, #609)

zk2py round 106 read 0.29 cold, and filed F-509 to F-511. None was a
blocker. This version answers them. Core 0.102 answers round 105 and
#977's E4 beside it ([`CHANGELOG.md`](CHANGELOG.md)).

**Answered: zk2py rounds 105 and 106's F-509 to F-511.**
- **F-510, an ambiguity: §7.5's "it refuses it".** A tool given a
  selector that meets none of its scopes refuses the read. It declares
  none of the selectors, and names each such selector and why. The MUST
  NOT's sentence says so, its subject and its evidence unchanged.
  `scope/faces.json`'s case 12 expected so already, and its description
  now says it.
  - **The reference** reads so: `zenctl`'s raw observers exit 2 before
    they declare anything, naming every such selector
    (`FaceScope::narrow`'s `unmet`).
  - **Why the read.** A tool that declared the rest would read less than
    it was asked, and say so only on its standard error.
- **F-511, a gap: a device face's owners.** The plan takes each service
  the policy lists, and each device of its faces (`link.v2` §2.5), to
  implement every contract in hand. Read as 0.29 wrote it, a device was
  `service_unknown`, so a tool across a device face had no scope.
  - **The reference** plans so already: `link::FacePolicy::owners` lists
    the devices, and `zenctl` across `link.v2`'s `plan.json` case 22
    declares that case's five crossing scopes.
  - **No fixture case.** `faces.json`'s cases are zenoh-modem's faces,
    and none is a device face.
- **F-509, minor: `envelope/tags.json`'s `e3a529fe`.** It mapped the id
  to `examples/zk2/zenoh-modem/catalog.json`, which is `0ff6bf6d` since
  #1080. It now maps it to its document, as `ab76ec37` and `0a90fd61` are,
  so the fixture no longer moves with the example. The description says
  that `0ff6bf6d` succeeds it.
  - **The other fix** was to say that a file may be a successor read
    through its lineage, as `zenkey-fleet/tests/choice.rs` reads one.
    Its document needs no reader to know the lineage rule.

**Deliberately not changed.**
- **No new rule.** §7.5's MUST NOT is reworded, not widened: what it
  reads as a refusal is what `zenctl` and case 12 did. The plan is
  `link.v2` §2.3's, unchanged.
- **The cases.** `faces.json`'s 17 and `tags.json`'s 31 expect what they
  did.
- **`RULES.md`** counts 268 rules with core 0.102's, 83 of them the
  observer's.
- **The header** is still written against core 0.101: nothing here reads
  0.102.

## 0.30 — 2026-11-07: an event's stamp from its key (#980 C2a)

Core 0.101 (#980's C2a) defines §7.5's form 4, the event, whose stamp is
its key's occurrence chunk and whose payload carries the occurrence's
time. This version is the reader's half, and is written against core
0.101.

**Added: §7.3, "The envelope first", an event.** A tool reads an event's
run and seq from its key, and its record after its time. It shows the
time, or that the owner's clock was unknown, beside the run and the seq.

**Changed: §7.5's scope.** An event's last chunk is a wildcard whatever
it is, an occurrence chunk or a ULID.

**Deliberately not changed.**
- **No rule.** "The envelope first" already binds a tool to core §7.5's
  reading, form 4's included. The bullet says what that reading gives.
- **A tool's merge** (§4.1). An event key holds one occurrence, so no
  merge compares two events.
- **The header** is written against core 0.101.

## 0.29 — 2026-11-07: across a face, the face's plan for a scope and CH's tag for a revision; a packed record never sniffed (#990 V1, V2)

#990's black-box run read zenoh-modem's RF face with `zenctl`. Its scope
held 103 selectors, where one frame crosses, and not the heartbeat.
Given modem.v3's four revisions, every sample read `ambiguous`. A packed
record whose type was not in hand was sniffed as text. This version is
the text of the design's V1 and V2. The reference follows it.

**Changed: §7.5, now "Reading across a face"** (it was "Subscribing
across a face").
- **The heartbeat.** An interface in hand whose contract uses
  `freshness.v2` and has a collection adds its heartbeat's exact key to
  the scopes. A `freshness.v2` contract adds no scope of its own.
- **With a face policy and its face**, the scopes are what the face's
  plan lets cross. To subscribe, that is each crossing resource and each
  crossing heartbeat. To GET, it is each state resource, since a request
  crosses by grant. A tool given the face SHOULD NOT declare a scope for
  a resource the plan keeps off it. `[F: scope/faces.json]`
- **The plan** is derived from the policy and the contracts in hand,
  each listed service taken to implement them all. A plan the profile
  refuses gives no scope.
- **A selector given.** One that includes a scope is narrowed to it. One
  that meets a scope without including it stays as given. A tool MUST
  NOT drop silently one that meets none: it refuses it.
  `[F: scope/faces.json]`
- **Why.** Each scope is a declaration across the face at every
  reconnect. Where `arq` is false, one with a horizon is also declared
  again after two horizons of silence. Nothing of a resource the plan
  keeps off the face ends that silence, so it would cost the face for as
  long as the tool reads.
- **A heartbeat's horizon** for declaring again is the shortest of its
  collections, as core §8.5 says. This text now says so too.
- **The scope SHOULD** cites `scope/faces.json` beside its scenario.

**Added: §7.5, "The revision of a key".** A tool that reads a mutation,
a frame or a heartbeat with no descriptor naming the owner's revision
MUST read it with the revision chosen in three steps.
`[F: envelope/tags.json]`
1. **The deployment's word:** the revisions held that give the key a
   resource, and of those the ones the catalog given lists. One left is
   the deployment's word for the owner's revision.
2. **The tag:** of several, those whose tag is CH's.
3. **The latest:** of several that read the sample alike, the one at the
   catalog's highest index.

- **By tag.** Steps 2 and 3 are the tool's reading of CH, and it says so.
  Such a revision maps no snapshot's index.
- **None left** is `not_held`, `no_resource`, `not_listed` or `tag`.
  Several the third step cannot order are ambiguous. Either way the
  sample reads as one whose type the tool does not hold.
- **A heartbeat's revisions** are those of the interface it covers whose
  contracts use `freshness.v2`.
- **Squared with core §4.2.** Where no descriptor reaches a reader, core
  §4.2 makes the owner's revision the deployment's word, and a catalog
  that lists one revision names it. Step 1 is that rule. Steps 2 and 3
  only read a record where that word leaves several.
- **Why the latest.** A packed type grows behind its marker and keeps
  its layout form, so a later revision reads an earlier writer's record.
  A bundle states no minor, so the catalog is the only order a tool
  across a face holds.

**Added: §7.3, "CH's tag".** Only the packed kind defines a tag. So a
record under a tag other than 0 is a packed record.
- **Not its type's tag.** A tool MUST NOT decode a record as its
  declared type under a tag that is not that type's. The refusal is
  `tag`. `[F: envelope/tags.json]`
- **No type held.** A tool that holds no type for a record under a tag
  other than 0 MUST NOT sniff it. It shows it by its tag and size, as
  `<packed record, tag t, n bytes>` would. `[F: envelope/tags.json]`
- **Tag 0** is sniffed as before: every other kind carries 0, and so
  does one packed type in 16.
- §7.3's sniffing sentences now set aside a record under a tag other
  than 0.

**Evidence.** Two new fixtures, written from the text, checked by a
second and independent reading, never blessed:
- **`conformance/envelope/tags.json`**, 31 cases. They read modem.v3's
  four published revisions and zenoh-modem's catalog `e3a529fe`, with
  two of its predecessors. `carries.json` reads a key and bytes, and
  these cases need the revisions held and a catalog, so they have a file
  of their own.
- **`conformance/scope/faces.json`**, 17 cases over zenoh-modem's rf0,
  lora0 (SF12) and sat0 faces. The second reading takes their plans from
  `link.v2`'s `plan.json`, cases 14, 17 and 18.

**Deliberately not changed.**
- **No core rule.** The tags of a packed type, a frame form and a
  heartbeat are core §7.5 to §7.7's, and this text only reads them.
- **`field` over a frame's records** is the reference's (#990 V2c). No
  rule needs it, and the tooling guide lists no verb's readings.
- **No `--revision` flag.** An operator's word for a revision stays a
  later addition.
- **zengui and zenwatch** have no face scope until #990's V7.
- **The scenarios**, `constrained.md` §7 and §9, stand.
- **`link.v2` 0.10** points to §7.5 from its §2.21.
- **`RULES.md`** counts 267 rules, 82 of them the observer's.
- **The header** is written against core 0.100.


## 0.28 — 2026-11-07: a tool's seed over snapshots (#977)

Core 0.100 (#977's E3) answers a state GET by snapshot, one collection
per reply in pages, and moves S4 to consolidation `None`. This version is
the reader's half.

**Added: §4.1, "A tool's GET is S4's".** A tool MUST make a state GET
with target `All` and consolidation `None`, and merge its replies as core
§4.2 merges a seed's, the omission rule included.
`[F: seed/snapshot.json]` `[Sc: state.md §14]` Under `Latest` it would
keep one page of a snapshot. To read a collection whole it makes a
collection read.

**Changed: §4.1, "What a seed cannot know".**
- **An incomplete snapshot** seeds possibly incompletely, as a GET that
  ran to its timeout does. Its entries stand.
- **Without the contract** a tool cannot map a snapshot's collection to a
  template. It applies no omission rule there, and shows the keys it
  held as possibly stale. Nor can it without the revision the owner
  runs, which core §4.2 has map the index (zk2py round 103's F-497).

**Changed: §2, §4.5 and §5.2.**
- **§2's state instance.** An incomplete snapshot is no verdict. A
  complete one, empty or not, is the owner's word for its collection.
- **§4.5.** An archive aligns from the owner's snapshot, and drops a key
  a complete one omits.
- **§5.2's complete reading of a state** needs each snapshot complete.
  Its members are the live entries and the per-key replies, never a
  tombstone.

**§4.2's first line** no longer names `Latest`: a consumer cannot tell
from its replies which replier answered.

**Deliberately not changed.**
- **A tool's merge** (§4.1): its order, its bound and R6, which read an
  entry as a reply.
- **§4.2's check** and the admin space.
- **No rule moves section.** The header's core version is 0.100.
## 0.27 — 2026-11-07: §7.3, the bare wire removed (#980, #985)

Core 0.99 removes the bare wire, #985's C4d
([`CHANGELOG.md`](CHANGELOG.md)). This text drops its tool half, and is
written against core 0.99.

**Changed: §7.3, "A call's forms first."**
- **Another `Encoding`.** A reply under any other `Encoding` is no value
  form, and is undecodable as a refused one is. It said "unless the tool
  reads the bare wire".
- **Removed: "The bare wire."** A tool that read it read a bare value by
  the decode order, and an envelope as core §5.2 said. Core §5.2 defines
  no envelope now.

**Deliberately not changed.**
- **No rule.** §7.3's MUST and MUST NOT stand, and neither named the
  bare wire.
- **"The transport's."** A reply error under one of the envelope's old
  `Encoding`s is one core §5.2 reads as the transport's. A tool shows it
  so, with its `Encoding` and its bytes, never as an owner's error.
- **"The envelope first"** and the decode order, which read a stream's,
  a state's and an event's samples.
- **The reference's tools** read the forms alone with this text, C4d's
  code half beside it.
- **The header** is written against core 0.99.

## 0.26 — 2026-11-02: a provider found by its instance token, and a first hop (#982 H1)

Core 0.96 lets an owner on a first hop hold its instance token alone.
Its every interface is tokenless, and its descriptor is the only list of
what it implements. This version is the reader's half.

**Added: §3.6, "A provider is found by its instance token".** A reader
MUST find an interface's providers by instance tokens and their
descriptors, where it lists them and where it waits for one (core R5).
A reader MUST NOT conclude a provider absent for want of an interface
token. `[Sc: presence.md §5; constrained.md §10]`
- **Why now.** Core §8.1 has said since U22 that a tokenless set's
  providers are found so. No rule bound a reader to it. A first-hop
  owner's every interface is tokenless, so a reader of interface tokens
  alone never finds it.
- **The reference** has read so since #1018, #982's H0:
  `Consumer::present`, R5's `wait_for_provider`, `Consumer::liveness`
  and `Client::present` find a tokenless provider by its instance token
  and descriptor, and conclude absence only from a complete read. H0
  needed no text of its own, and this rule now binds it.
- **No token expected.** An interface marked `"token": false` is none of
  §3.2's fault shapes, and §3.2 says so.

**Added: §3.11, "A first hop".** A near reader finds such an owner by its
instance token, where its face lets it cross, and reads the rest from
its descriptor.
- **The token follows the link.** A tool that knows an owner is on a
  first hop MUST NOT report it down from its instance token's absence,
  even where a complete read establishes it. It reports the owner's link
  closed, and its liveness from what crosses (§7.1).
  `[Sc: constrained.md §10]`
- **How a tool knows.** The face policy lists the owner on a device face
  (`link.v2` §2.5).
- **Alive implies callable** holds across the hop, a lost declaration
  breaking it as it breaks every declaration.
- **A MAY.** A tool may keep the descriptor it read across the token's
  return under the same instance id. It then misses what the owner put
  while the link was closed, until the owner's next put. The memo's H3
  caches so.

**Changed: §7.1, "Liveness across a face".** Across a first hop the
owner's instance token crosses, and shows its link, not its liveness.
`[Sc: constrained.md §10]`

**Deliberately not changed.**
- **No reading of the face from the descriptor.** Every entry marked
  `"token": false` is no first-hop mark: a deployment above the presence
  budget may make an owner's every interface tokenless too.
- **§3.6's complete read.** A first-hop owner's absent token is absent
  as any is. What the rule changes is what a tool may conclude from it.
- **`RULES.md`** counts these three among core 0.96's 246.
- **The header** is written against core 0.96.

## 0.25 — 2026-11-02: §7.3, a reply under another `Encoding` (#609, #985)

zk2py's round 101 read core 0.94 and this text's 0.24 cold, and filed
F-472 to F-479. Core 0.95 answers them
([`CHANGELOG.md`](CHANGELOG.md)). This text takes F-475's tool half, and
is written against core 0.95.

**Stated: §7.3, a reply under another `Encoding` (F-475).** "A call's
forms first" bound a tool under `zenoh/bytes` alone. A reply under any
other `Encoding` is no value form, and is undecodable as a refused one
is, unless the tool reads the bare wire. Core §5.1's "Reading a value"
says the same of a caller.

**Deliberately not changed.**
- **No rule.** The sentence states no keyword: it is what §7.3's MUST
  and MUST NOT already ask, read by core 0.95's bound.
- **The reference's tools** read the bare wire, so they read such a reply
  as before.
- **The header** is written against core 0.95.

## 0.24 — 2026-11-02: §7.3, a call's forms read first (#980, #985)

Core 0.94 moves every call onto core §7.5's forms, #985's C4c: a request,
a value and an error, each under `zenoh/bytes`. This text says how a tool
reads them, and is written against core 0.94.

**Added: §7.3, "A call's forms first."**
- **A MUST.** A tool that shows or judges a call's reply reads a reply
  under `zenoh/bytes` as the value form, and a reply error as core §5.2
  reads it, with no contract. The value's record is the payload every
  later step decodes, as the `response` or the `summary` type.
- **A MUST NOT.** A refused value is undecodable, named by its refusal,
  and never decoded or sniffed as a bare record. "The envelope first"
  says the same of a refused envelope.
- **An error** is shown by its code, its cause and its message. Its
  detail is decoded by the `error` type where the tool holds it, and
  shown as bytes otherwise.
- **The transport's** reply error is shown so, with its `Encoding` and
  its bytes, never as an owner's error.
- **The as-of mark** may be shown. Its run names an instance only through
  a descriptor that states it.
- **The bare wire,** where a tool reads it (core §5.1): a bare value by
  the decode order, and an envelope as core §5.2 says.

**Changed: words.** §2's "Envelopes in a fan-out" and §7.2's "a value or
an envelope" say "error". §7.3's decode order covers a form's record
beside an envelope's.

**Changed: the header** is written against core 0.94, where it said
0.91. Appendix A's §7.3 row names the forms. Appendix B lists
`envelope/vectors.json` and `errors/forms.json` against §7.3, and
`scenarios/operations.md` §9.

**Deliberately not changed.**
- **"The envelope first"** still reads a stream's, a state's and an
  event's samples. `carries.json` keeps its cases: an operation's key
  carries no envelope, and a call's form is told by its sample.
- **A tool that calls** is a caller, and core §5.1's caller rule binds
  it. This text adds nothing to it.
- **How a tool shows silence** is §2's and §7.2's, unchanged. A reply
  error that is the transport's is one more of its instances.

**The evidence** is the core's: `envelope/vectors.json`,
`errors/forms.json`, `envelope/calls.json` and `scenarios/operations.md`
§9.

## 0.23 — 2026-11-02: §7.5, a tool across a face declares again (#988 L4)

Core 0.91 adds §8.1's reply timeout across a face and §8.5's declaring
again after silence. This version is their tool's half, and #1011's item
3 where a window's reader meets it.

**Added: §7.5, "Declaring again after silence".** A tool across a
constrained face whose medium repairs no lost frame SHOULD declare a
scope again when it has heard nothing on it for two of its horizons
while its session's transport stayed up. `[Sc: constrained.md §9]`
- Its horizon comes from the contracts in hand, as its scope does: the
  shortest of the resources the scope reads that have one.
- Silence on a scope declared again is still silence, no verdict (§2):
  a lost `DeclareKeyExpr` is not repaired by it (core §8.5).
- A tool's timeouts across such a face are core §8.1's, and its session
  runs the face's `[transport]` (`link.v2` §2.16).
- **The reference.** `zenctl`'s raw observers given `--face-policy F
  --face NAME` beside `--across-face`: `echo`, `rate`, `record` and
  `timeline` watch each scope through `Monitor::watch_across`. `field`
  and `watchdog` take the face's timeout and transport, and declare as
  before: their subscriptions are the fleet's judges'.

**Changed: §5.2, "`wait_before_close`" (#1011's item 3).** A tool given
the routers' `link.v2` face policy reads the lease and
`wait_before_close` from its `[transport]`, which the routers run.
Given none, it takes zenoh 1.10.1's, unless told.
- **The reference.** `zenctl check conform` and `alarms` take
  `--face-policy` for it: `--lease` and `--wait-before-close` default to
  its `[transport]`'s (`zenkey_model::budget::Routers`).

**Deliberately not changed.** No rule of §5.2 moved: it already read
"the deployment's" lease and `wait_before_close`. `RULES.md` counts the
new SHOULD among core 0.91's 230.

## 0.22 — 2026-11-02: §7.6, whose GET answers a frame (#981)

zk2py's round 97 read this text's 0.20 and 0.21 cold, and filed F-458
against §7.6. This version answers it. Core 0.89, `link.v1` 0.14 and
`alarms.v1` 0.13 answer the rest of F-455 to F-460.

**Changed: §7.6, "One frame alone" (F-458).** It read "one reply of a
GET". A frame resource is a stream, and no rule has its owner answer a GET
on its key: `zenctl get` of the owner example's frame key draws no reply.
A history cache answers under `@adv` (core §2.5), not on the key.
- **Now:** "one reply of a GET, an archive's or a history cache's, or one
  row of a recording read alone".
- **zk2py's runner** answers a GET on the frame key with the frames it
  captured, one reply each, as an archive would. That reads as the text
  now says.

**Deliberately not changed.**
- **No rule.** The sentence says where a frame read alone comes from. A
  reader reads it as before: its first frame, each omitted field
  `unknown`.
- **No owner's GET.** An owner of a frame resource answers none on its
  key, as of any stream.

## 0.21 — 2026-11-02: §7.6, frames read (#981)

Core 0.83 adds §7.7, frames: one packed type's records under one envelope
and one time. It states the reader's field states, `known`, `within`,
`unknown` and `absent`, for a consumer and a tool. This text says how a
tool shows them, and is written against core 0.85.

**Added: §7.6, "Frames".**
- **The records.** A tool shows a frame as its records, each at its seq
  and time, every field in its state. An `unknown` or `absent` field shows
  no value.
- **Scheduled time.** A tool MUST show a scheduled record's time as
  scheduled, with its `jitter_ms`, never as measured or exact.
  `[F: frame/apply.json]` `[Sc: frames.md §3]`
- **Within.** A tool MUST show a `within` field with its `delta`.
  `[F: frame/apply.json]` `[Sc: frames.md §4]`
- **Measured time** is the owner's: its wall clock for record 0, its
  monotonic clock for an offset. An unknown clock is shown as unknown,
  never as the epoch.
- **Why a field is unknown,** one frame read alone as a reader's first, a
  recording replayed through the same reader, and a frame the tool cannot
  read, shown by its envelope and never sniffed.

**Changed: §7.3.** Its decode order points a frame to §7.6.

**Added: `conformance/frame/apply.json`.** One key's frames, each its
run, seq and body, read into each record's time and field states. Written
by an independent reading of core §7.7, checked, never blessed. Appendix
B lists it against §7.6.

**Deliberately not changed.**
- **The core.** §7.7 states the reader's rules, and this text reads them.
  One reading is the fixture's, from §7.7's owner rule: a field omitted
  with no deadband holds what it held before, absent included.
- **No MUST for why.** A field's state is the core's MUST. Why it is
  unknown helps a person, and no reader is wrong without it.

## 0.20 — 2026-11-01: §7.3, a heartbeat's body (#978)

zk2py's round 96 found two readings of one heartbeat (F-444). `zenctl
watch` called each heartbeat undecodable. zk2py's echo tool showed its
body as octet-stream bytes, as core §7.5's record sentence allowed. Core
0.85 says a heartbeat carries a body, never a record of its resource's
type. This text says what a tool does, and is written against core 0.85.

**Added: §7.3, "A heartbeat".**
- **The rule.** A tool MUST NOT decode, render or judge a heartbeat's
  body as a record of its resource's type.
  `[F: envelope/carries.json, heartbeat/bodies.json]`
  `[Sc: profiles/freshness/scenarios-v2.md §1]`
- **What it shows.** A tool that shows what a heartbeat vouches for reads
  its body with the covered revision's collections. Without that
  revision, it shows the heartbeat by its envelope: its form, the
  interface it covers and its size.
- **The reference** already does. The fleet's lens reads a heartbeat with
  the revision its provider's descriptor names, else shows its form, its
  interface and its size. `zenctl watch` shows one undecodable, naming
  why, and never as a value.

**Appendix B** lists `heartbeat/bodies.json` against §7.3.

**Deliberately not changed.**
- **No MUST to read the body.** A tool that shows nothing a heartbeat
  vouches for need not read it, as long as it never reads it as a record.

## 0.18 — 2026-11-01: §7.5, subscribing across a face (#980)

Core 0.78 adds §8.5's "Keys across the face": a put toward the far side of
a constrained face can count only on the prefixes the far side's own
subscriptions declared. This text says what a tool there does, and is
written against core 0.78.

**Added: §7.5, "Subscribing across a face".**
- **The rule.** A tool across a constrained face SHOULD subscribe as core
  §8.5 says, by the scopes the contracts in hand give for the addresses
  it reads. `[Sc: constrained.md §7]`
- **The scopes:** each concrete resource's exact key, and each template's
  key with every parameter a wildcard, an event's ULID chunk included.
- **Why the contracts:** no descriptor crosses, so the tool takes the
  deployment's word, as a binding does (core R7).
- **Why not `zk2/**`:** it declares `zk2` alone, so every put toward the
  tool carries its key's text after it.
- **The reference:** `zenctl`'s raw observers take `--across-face
  SYSTEM/SERVICE`, and build their scope so.

**Changed: §8.2.** "Everything is three selectors" holds on a host bus.
Across a constrained face a tool subscribes by §7.5's scopes instead.

**Appendix B** lists `constrained.md` §7 against §7.5.

**Deliberately not changed.**
- **No MUST:** a wide selector loses no sample, it only costs bytes.
- **§8.2's naming.** A tool still names what its scope excludes.
- **zengui's raw pump** stays ambient: it is a host-bus tool.

## 0.17 — 2026-11-01: §5.2's zenoh defaults labelled as 1.10.1's (#1011)

zenoh-modem's zenoh fork, `zm-1.10.2-r1`, defaults `wait_before_close` to
10 s, its lease. zenoh 1.10.1's is 5 s. §5.2 gave 1.10.1's figures as
zenoh's. Its rules already read the deployment's `wait_before_close`, so
no rule moves. This text is written against core 0.77, whose Appendix B
labels the same figures.

**Changed: §5.2, "Lost no delivery".**
- **Rule 1's bound** gives 5 s and 7.5 s as zenoh 1.10.1's. On the fork
  the lease decides, at 7.5 s.
- **Rule 2** drops its "5 s by default", which rule 1 now states.

**Changed: §5.2, "The owner present until one lease after the end".**
- **The lease** is 10 s by zenoh 1.10.1's default.
- **`wait_before_close`** is the routers'. Its default is 5 s in zenoh
  1.10.1, and 10 s on the fork.
- **Added: a tool's own session configuration** states how long its own
  pushes wait, not its routers'. It is a fact of zenoh's, and binds no
  role.

**Deliberately not changed.**
- **No rule,** and no section number.
- **"A bound reasoned, not measured"** stands. Core Appendix B's "Not
  measured" now names the fork's boundary, still unmeasured.

## 0.16 — 2026-11-01: §7.3 decodes a packed record (#979)

Core 0.75 added the `packed` type kind, and core 0.76 says where a
`time` field's epoch comes from. #979's B2 lights the reference tools'
decoder. zk2py's round 94 found the gap, F-433. This text is written
against core 0.76.

**Changed: §7.3.**
- **The kinds a tool decodes** name `packed` beside `protobuf` and
  `jsonschema`. The JSON Schema kind's gloss is shorter now. So the
  rule's sentence stays whole in `RULES.md`.
- **A packed record** is read through its type's layout, under the tag
  its envelope's CH carried. One its layout refuses is undecodable, its
  refusal named, and so is one that came in no envelope.
- **Its `time` fields** are read under the deployment's epoch, 0 where it
  states none.
- **A packed type is named** `packed:<name>`, decoded or not.
- **Evidence:** `[F: packed/vectors.json]`.

**Deliberately not changed.**
- **The envelope step,** which already reads every stream, state and
  event sample under `zenoh/bytes` as an envelope.
- **No section number.**

## 0.15 — 2026-11-01: §4.1, §4.4 and §8.3 read core 0.73's in-band stamps (#976)

Core 0.73 (#976's flip) orders a key's values by an owner's run and seq,
carried in band in §7.5's envelope. Only the resources its §4.3's table
lists keep a Zenoh timestamp. This text says what a tool does with each,
and is written against core 0.73.

**Changed: §4.1, "A tool's merge lasts".**
- **Within one run,** a tool orders by seq, plain or serial as the key's
  kind says (core §4.3).
- **Across two runs,** it keeps the later arrival, since nothing orders
  them. It kept the merge's order across two timestamp ids.
- **A sample with no envelope** is ordered by its Zenoh timestamp, across
  two ids too, as before. Beside an in-band stamp it is unordered, and
  the tool keeps the later arrival.
- **Evidence:** `[F: seed/inband.json, seed/merge.json]`, and
  `[Sc: state.md §7, §13]`.

**Changed: §4.4, "A tool's S1 check".**
- **An in-band stamp is the owner's,** since only the owner writes its
  payload.
- **What a tool checks** is the Zenoh timestamps core §4.3's table keeps.
  On those resources a stamp not the owner's is a finding, as before.
- **Outside the table,** a router's stamp, the reader's own, or none is
  expected on an owner's sample, and is never a finding.
- **Evidence:** `[Sc: state.md §1]` beside the timing scenarios.

**Changed: §8.3.**
- **Added: an in-band stamp** is the owner's run and seq. It orders, and
  has no time: a tool shows it as a run and a seq, never as a time.
- **The owner's own timestamp** is the owner's on a resource the table
  lists, where S1 holds. Outside it, an owner's sample arrives with a
  router's timestamp, or none.

**Appendix B** lists `conformance/seed/` against §4.1, and `state.md`
§13 beside §1, §7, §11 and §12.

**Deliberately not changed.**
- **§7.3,** "The envelope first", which 0.14 added. It already reads a
  stream, state or event sample under `zenoh/bytes` as an envelope.
- **§4.1's bound,** and what a seed cannot know.
- **§5.2's spans,** which already fall back to the receive clock where
  the occurrences carry no one clock id.
- **No section number.**

**The figures.** This text's mean goes from 18.15 to 18.01 words, with no
sentence over 50 and no tag. `spec/.prose-baseline.json` is lowered to
it.

## 0.14 — 2026-11-01: §7.3 reads the zk2c envelope first (#976)

Core 0.72 (#1000) defines the zk2c envelope (§7.5), and no rule adopts it
yet. #976's flip will make owners write it. This text makes a tool read
it first, so that the flip leaves every reader reading. It is written
against core 0.72.

**Changed: §7.3 gains a first step, "The envelope first," a MUST and a
MUST NOT.** `RULES.md` lists both under observer.
- **Which sample.** One on a zk2 data key whose kind is a stream, state
  or an event, whose `Encoding` is `zenoh/bytes`. The key and the
  `Encoding` tell it, with no contract.
- **What it reads.** The envelope's record is the payload the later
  steps decode, render or judge. A refused envelope is undecodable, with
  the refusal named, and never read as a payload with no envelope.
- **The bullet on an `Encoding` that names neither JSON nor CBOR.** It
  still reads a type on its contract's `encoding`, an envelope's record
  included. It no longer covers a stream, state or event sample under
  `zenoh/bytes` with no envelope, which the new step reads.
- **Evidence:** `conformance/envelope/carries.json`, a key and an
  `Encoding` → whether the sample carries an envelope. Appendix B lists
  it.

**Why a reading rule changes now.** Zenoh's default `Encoding` is
`zenoh/bytes`: a put that sets none carries it. Before 0.14, a tool read
such a sample's bytes on its contract's `encoding`. Core §7.2 already
asks an owner for its type's predefined `Encoding`, so no conforming
owner sends a stream, state or event sample under `zenoh/bytes`. Only a
put that broke §7.2 is read differently: as an envelope, and refused
when it is none. That keeps the two wires apart during the flip: a
sample under `zenoh/bytes` is never read both ways.

**Deliberately not changed.**
- **The core,** which stays 0.72. §7.5 already says how an envelope's
  bytes parse and that its sample's `Encoding` is `zenoh/bytes`, and
  §7.2 already asks the predefined `Encoding` of an owner. What a tool
  does with such a sample is this text's.
- **The order of a key's values.** §4.1 and core §4.2 and §4.3 state it
  by the Zenoh timestamp, the only stamp a conforming owner's sample
  carries before the flip. The reference already orders an envelope's
  values by seq within one run, and across runs keeps the later arrival.
  The flip states that order as a rule.
- **No other rule, and no section number.**

## 0.13 — 2026-10-31: §3.8's note restated: a read on a token's own session can answer it (#992)

Core 0.71 (#992) found that a session's read through a refusing router
does not always return the session's own token. The router's final reply
can reach the session first and end the read. This text restates §3.8's
note, and is written against core 0.71.

**Changed: §3.8's run-in label and its note.**
- **The label:** "A read on a token's own session can answer that token
  itself."
- **The note:** a session's GET "can return" its own tokens. A router
  that refuses the read "is no exception". "The router's final reply can
  also come first and end the read without them (core Appendix B)."
- **The same conclusion.** A read on a token's own session says nothing
  about the bus for that token. A reader that must see its own token
  reads on a session that does not hold it.

**Deliberately not changed.**
- **No rule, no keyword and no section number.**
- **Appendix A's table,** which names the note's title in core 0.57,
  where it came from.

## 0.12 — 2026-10-31: round 92's F-406, F-407, F-409 and F-412: a type not in hand, the bound's count, a profile's reader (#926)

zk2py round 92 (PR #973) read 0.11 cold beside core 0.69. Core 0.70
answers its findings on the core, the scenarios and the index. This text
answers F-406, F-407, F-409 and F-412, and is written against core 0.70.

**The reference, read first.**
- **F-406, a zk2 key whose contract is not in hand.** `zenkey-fleet`'s
  `model::render` and `Lens::check` sniff, by `model::structural`, every
  payload they hold no declared type for.
  - **That is** a foreign key's, and a zk2 key's when no provider or
    revision is named, or its contract is not held, unavailable or
    unreadable.
  - **Each such rendering carries `Unresolved`**, the step where
    resolution stopped. zenctl prints its words after the sniffed text,
    "(structural: contract sha256:… unavailable (§8.4))". zengui's
    Inspector prints them above it, "structural — …".
- **F-407, the bound's count.** The seeded merge adds what each eviction
  removed to `Monitor::merge_evicted` and `SeededSubscriber::evicted`. It
  keeps no set of the keys it forgot. So a key forgotten, heard again and
  forgotten again counts twice: the finding's reading (a).
- **F-409, a profile's reader.** None reads its wire from the sample's
  `Encoding`.
  - **`telemetry.v1`:** the fleet's `TelemetryBook`, and the check
    `Lens::check_sample` runs after the schema's, read a sample by
    `Datum::decode` on its resource's `encoding`.
  - **`alarms.v1`:** `zenkey_model::alarms::decode` reads strict JSON.
  - **`desired.v1`:** `zenkey_model::desired::decode` reads a report as
    strict JSON. A target reads a document of a JSON Schema type on JSON
    as strict JSON, and any other through core §7.2's decoding, as its
    §2.7 says.
  - **So the profiles' texts stand.**

**Said: a payload whose declared type is not in hand (F-406, a gap).**
§7.3 named a foreign key's alone. A zk2 key's payload whose contract the
tool could not retrieve has a declared type, in a contract it does not
hold.
- **Now:** "A payload whose declared type the tool does not hold is
  sniffed (§8.1). That is a foreign key's, or a zk2 key's whose contract
  is not in hand or is unavailable (§2). The tool says which, naming where
  it stopped resolving the key."
- **"Says which"** is what the reference says: the step where resolution
  stopped, which names the case.
- **No keyword,** as the sentence it replaces had none. The bullet's MUST
  and its `[Sc: types.md §2]` stand.
- **What moves:** what a tool shows. zk2py's echo tool holds no contract,
  so every zk2 key falls here, as round 92 took it.

**Changed: the bound's count (F-407, ambiguous).** "Counts the keys the
bound forgot" read as each forgetting, or as each key once. §4.1 now says
"counts each time the bound forgets a key, and reports the count". That is
the reference's count and zk2py's. There is no keyword, as before.

**Said: a profile's reader (F-409, a conflict).** §7.3's wires bound every
tool that judges a payload, a profile's reader among them.
`telemetry.v1` §2.6 and `alarms.v1` §2.4 read otherwise, for a sample
whose `Encoding` breaks core §7.2's MUST.
- **Now:** a bullet under the decode order, "A profile that says how its
  reader reads a sample's bytes decides for that reader". So a
  `telemetry.v1` reader reads a sample on its resource's `encoding`, and
  an `alarms.v1` reader strict JSON, whatever the sample's `Encoding`.
- **One tool can read such a sample twice.** zengui's Inspector renders it
  by §7.3, and its metric series reads it as `telemetry.v1` does. Only a
  non-conforming owner's sample makes the case.
- **What moves:** zk2py's verdict on the decode order may. Its readers
  read as their profiles say.

**Wording: the decode order (F-412, hard to read).** Joined by "then", it
read as fallbacks. A payload that failed its declared type would then be
sniffed next.
- **Now:** "a payload whose declared type the tool holds is decoded by
  that type, on the wire its sample's `Encoding` names (below). Any other
  payload is sniffed." That is the finding's rewrite, in F-406's terms.
- **§8.1** called sniffing "§7.3's last rung". It now says "§7.3's
  sniffing".
- **A payload that does not decode** stays honest rendering's: its
  declared type, its size and the reason. zengui's Inspector and zenctl's
  `echo` also show its bytes sniffed beside them, named as not the
  declared type. That is no decode, so no rule moved for it.

**How the rules were diffed.** 44 sentences holding an RFC 2119 keyword
before and after, all unchanged. Every other sentence was diffed too. The
others that moved are §4.1's count (F-407), and §7.3's sniffing and decode
order (F-406, F-412). With them moved its profile's reader (F-409), §8.1's
pointer (F-412) and the header.

**The figures.** This text's mean went from 18.21 words to 18.19, with no
sentence over 50 and no tag.

**Deliberately not changed.**
- **§7.3's two MUSTs and honest rendering.**
- **The profiles' texts,** which say how their readers read already.
- **No other rule**, and no section number or anchor.

## 0.11 — 2026-10-31: round 91's F-397 and F-398, the decode order and a merge's bound (#926)

zk2py round 91 (PR #971) read 0.10 cold beside core 0.68. Core 0.69
answers its findings on the core, the index and the glossary. This text
answers F-397 and F-398, and is written against core 0.69.

**The reference, read first.**
- **F-397, the decode order.** `zenkey_model::decode::decode`, which
  `zenkey-fleet`'s `model::render` and `Lens::check_sample` call, picks
  the decoder by the declared type's kind: protobuf, JSON Schema or raw.
  - **The sample's `Encoding`** picks only the type's wire: JSON or CBOR
    for a JSON Schema type, and the concrete subtype for a raw family.
  - **An `Encoding` that names neither JSON nor CBOR**, zenoh's default
    `zenoh/bytes` among them, leaves a JSON Schema type to its contract's
    `encoding`. A protobuf type is decoded as protobuf whatever its
    sample's `Encoding` says.
  - **So a JSON `Encoding` on a CBOR-declared state is read as JSON.**
    The reference's own test says "the sample's Encoding comes first".
    Both of the finding's readings read that case so. Where they differ,
    an `Encoding` naming another type's wire, the declared type decides:
    the finding's reading (a).
  - **A payload with no declared type**, a foreign key's or one whose
    contract is not in hand, is sniffed by `model::structural`: JSON if
    it parses, then CBOR, then text, else its size. Its `Encoding` is not
    read.
- **F-398, a merge's bound.** `zenkey-fleet`'s seeded merge forgets the
  least recently admitted key past its bound, and
  `Monitor::merge_evicted` counts each key forgotten.
  - **zengui reports the count** in its seed strip, "n keys forgotten by
    the merge's bound", as a caution chip.
  - **It marks neither the key nor its next value.** The tree and the
    Inspector show that value as the key's latest. zenctl's observers
    hold no seeded merge.

**Changed: §7.3's decode order (F-397, ambiguous).** It said "the
sample's `Encoding`, then the contract's type, then sniffing".
- **Now:** the MUST to decode by the declared type stands. Beside it,
  "The sample's `Encoding` says which of the type's wires it travels on",
  and "A payload with no declared type, a foreign key's, is sniffed".
  The decode order is the declared type, then the sample's `Encoding` for
  the type's wire, then sniffing where there is no declared type. Two
  bullets say a type's wires, and what an `Encoding` that names neither
  JSON nor CBOR leaves to the contract.
- **Not the finding's last sentence.** It asked that a payload with no
  declared type be "decoded by its `Encoding`, then by sniffing". The
  reference sniffs alone, as §8.1's "structural rendering of the payload
  (§7.3's last rung)" says.
- **The evidence** is `scenarios/types.md` §2. Its `{` sample on a
  CBOR-declared state now says that it carries CBOR's `Encoding` or
  zenoh's default, so that its reason says CBOR under either reading.
- **What moves:** no zk2py verdict. Round 91 took reading (a), for an
  echo tool that decodes neither family yet.

**Said: what a merge's bound costs (F-398, a gap).** §4.1's bound is a
bullet of its own, with no keyword, as before.
- **Now:** "A tool that bounds what it holds counts the keys the bound
  forgot, and reports the count. A forgotten key holds nothing, so the
  merge keeps the key's next value whatever its stamp." That is the
  bound's cost. A tool that marks neither the key nor that value shows
  the value as the key's latest. Only the count tells a person that the
  merge did not order every key.
- **No SHOULD.** The finding asked that a tool show a forgotten key as
  not held, and its next value as held since the bound forgot it. The
  reference does neither, so the text names it as the bound's cost.
- **What moves:** "reports the count" is new. zk2py counts each key
  forgotten and shows nothing of it (round 91), so its verdict on the
  bound, beyond the index, may move.

**How the rules were diffed.** 44 sentences holding an RFC 2119 keyword
before and after, all unchanged. Every other sentence was diffed too: the
others that moved are §4.1's bound (F-398), §7.3's decode order and the
two sentences beside its MUST (F-397), and the header.

**The figures.** This text's mean went from 18.24 words to 18.21, with no
sentence over 50 and no tag.

**Deliberately not changed.**
- **§7.3's two MUSTs and honest rendering**, and §8.1.
- **No other rule**, and no section number, label or anchor.
- **Appendix A**, which is history.

## 0.10 — 2026-10-31: round 90's F-379, and a tool's merge after its seed (#926)

zk2py round 90 (PR #969) read 0.9 cold beside core 0.67. Core 0.68
answers its findings on the core, the index and the glossary. This text
answers F-379 and the tool's half of F-382, and is written against core
0.68.

**Changed: §7.3, the tool that decodes (F-379, its fix).** Its label said
"What a generic tool decodes", which by core §0 names every tool, and its
two rules named two subjects.
- **Now:** "What a tool that shows or judges a payload decodes". "Such a
  tool MUST decode each payload by its declared type: `protobuf` …,
  `jsonschema` …, and a `raw` type by its media type only". Honest
  rendering binds "a tool that shows a payload it cannot decode". Core
  §7.1's pointer says the same.
- **Does it narrow 0.9?** It makes 0.9 exact under the finding's reading
  (b), each payload by its type. Under its reading (a), which zk2py took
  and 0.9's "decodes as before" fits, a tool whose payloads are all of
  one family held a decoder it never used. A profile's reader is one:
  `telemetry.v1`'s Point is never a protobuf message. 0.10 asks it to
  decode what it meets, and no more.
- **A tool that shows a sample's size and encoding** in its payload's
  place shows the payload. So it decodes each by its type, and renders as
  declared type and size only what it cannot decode.
- **Honest rendering's "payload"** covers a kind with no decoder, which
  0.9's "a kind" named, and bytes of a known kind that do not decode,
  which "MUST NOT show garbage" covered. The reference renders both with
  their declared type and size (`zenkey_model::decode`'s `Opaque` and
  `Undecodable`).
- **What moves:** no zk2py verdict. Its echo tool decodes neither family,
  so it fails the first rule either way.

**A tool's merge lasts (F-382's tool half).** §4.1 gains it, with no
keyword, as the scope of core §4.2's MUST to merge.
- **The rule:** a tool keeps core §4.2's merge for as long as it follows,
  across two timestamp ids too. A tool that bounds what it holds counts
  what the bound forgot, and treats a forgotten key as holding nothing. A
  consumer orders by core §4.3's rule instead (core §4.2).
- **Why:** core 0.67 gave a late joiner's order after its seed no instant,
  and a tool no order at all. A merge dropped at the boundary lets a new
  epoch's value on a clock behind replace what the merge kept.
- **The reference** moved: `zenkey-fleet`'s `Monitor::watch_seeded` keeps
  its merge for the watch's life. It is bounded at the monitor's
  `max_keys`, and `Monitor::merge_evicted` counts what it forgot.
  `seed_subscribe` and the alarms and telemetry books merged so already.
- **The evidence** is `scenarios/state.md` §7 step 2, whose tool keeps rev
  10. Appendix B's row for `state.md` says so.

**How the rules were diffed.** 44 sentences holding an RFC 2119 keyword
before and after, 42 unchanged. The other two are §7.3's (F-379), each
read pair by pair. Every other sentence was diffed too: the other changes
are §7.3's label, §4.1's new bullet, Appendix B's row and the header.

**The figures.** This text's mean stays at 18.24 words, with no sentence
over 50 and no tag.

**Deliberately not changed.**
- **§0's list of the sections that state rules without a keyword**, "§1,
  §2, §5 and §8". It names examples, and §4.1 held such rules already.
- **No other rule**, and no section number, label or anchor.
- **Appendix A**, which is history.

## 0.9 — 2026-10-31: round 89's F-370 and F-376, one rule narrowed (#926)

zk2py round 89 (PR #967) read 0.8's §0 cold beside core 0.66's classes and
[`RULES.md`](RULES.md). Core 0.67 answers its findings on the classes, the
index and the glossary. This text answers the two on its own sentences,
and is written against core 0.67.

**Changed: §7.3, which tool decodes (F-370, its reading (b)).** "A generic
tool MUST decode `protobuf` … and `jsonschema`" is "A tool that shows or
judges a payload MUST decode …".
- **Why:** core §0 makes every tool generic, so the old subject asked a
  protobuf and a JSON Schema decoder of a presence monitor, a timing tool
  or a grant generator. None of them reads a payload, and the section's
  title is "Decoding and rendering". Under the classes of core §12 that was
  the observer class's cost.
- **What moves:** the observer class's obligation narrows to the tools
  that show or judge a payload. A tool that does so decodes as before. Its
  evidence, `[Sc: types.md §2]`, is kept.

**Editorial: §3.7, "when it seeds" (F-376), no rule changed.** "**The
subscribers of a reader's watch session SHOULD have no history** when it
seeds by a read on its other session" is "… when the reader seeds by a
read on its other session". "It" read as the watch session, whose "other
session" names nothing. 0.7's "when their reader seeds" meant the reader,
and so does this.

**§0's "Its classes" (F-362).** `RULES.md` lists both texts' rules stated
with a keyword, by role. This text states many without one, in §1, §2, §5
and §8, and a class holds those too. No rule gains a keyword.

**How the rules were diffed**, as for 0.8: 44 sentences holding an RFC
2119 keyword before and after, 42 unchanged. The other two are §7.3's
(F-370) and §3.7's (F-376), each read pair by pair. Every other sentence
was diffed too: the other changes are §0's paragraph and the header.

**The figures.** This text's mean went from 18.26 words to 18.24, with no
sentence over 50 and no tag. `spec/.prose-baseline.json` is lowered to it.

**Deliberately not changed.**
- **§7.3's honest rendering**, "A tool MUST render a kind it cannot decode
  as its declared type and size": it binds a tool that renders a payload,
  as it says.
- **No other rule**, and no section number, label or anchor.
- **Appendix A**, which is history.

## 0.8 — 2026-10-31: where its rules belong, and three rules that name their role, no rule changed (#926)

Core 0.66 claims conformance by role (#926, epic #921 Track B): each role
of core §0 has a class, and the observer class is the tool role's, named
for this text. This text says where its own rules belong, and the
generated rule index, [`RULES.md`](RULES.md), lists them. The text is
written against core 0.66, since it cites that version's §12.

**Added: §0's "Its classes."** Conformance is claimed by role (core §12).
This text's rules for a tool belong to the observer class, with the core's
tool rules. Its rules for a reader belong to the class of the role the
reader plays. `RULES.md` lists both texts' rules by role.

**Editorial: three rules that name their role, no rule changed.** The
index reads each rule's role from its subject, and three of this text's
named none.
- **§3.1:** "Every liveliness subscriber on that session MUST be
  callback-driven" is "Every liveliness subscriber the caller or tool holds
  on that session MUST be callback-driven". The item before it names the
  caller or tool whose session it is.
- **§3.7:** "**The watch session's subscribers SHOULD have no history**
  when their reader seeds" is "**The subscribers of a reader's watch
  session SHOULD have no history** when it seeds".
- **§6.1:** "The grace period is a tool setting. It SHOULD exceed the
  longest re-mint overlap" is "… A tool's grace period SHOULD exceed …".
  The index reads a pronoun's antecedent from a rule or a leading subject,
  and the sentence before it leads with the grace period.

**How "no rule changed" was checked**, as for 0.7. The sentences holding
an RFC 2119 keyword were diffed before and after, keyed by section: 44
before and after, 41 unchanged. The other three are the three above, read
pair by pair, each with its keyword, condition and scope kept. Every other
sentence was diffed too: the one other change is §0's new paragraph.

**The figures.** This text's mean went from 18.31 words to 18.26, with no
sentence over 50 words and no tag. `spec/.prose-baseline.json` is lowered
to it.

**Deliberately not changed.**
- **No rule**, and no section number, label or anchor.
- **Who it binds.** §0's list of the readers it binds stands as it was.
- **Appendix A**, which is history.

## 0.7 — 2026-10-30: zk2py round 86's F-324 and F-325, no rule changed (#935)

zk2py round 86 (PR #959) read 0.6 and core 0.62 cold. It found that 0.6
changed no rule but F-320's watch, and filed F-324 to F-335. This text
answers F-324, a gap in evidence, and F-325, hard to read. Core 0.63
answers F-324's other half, and the profiles' texts the rest. This is
#935's fourth part (epic #921 Track B). The text is written against
core 0.63, since it cites that version's Appendix B line.

**Said plainly: the `wait_before_close` half of the watch** (§5.2;
F-324, gap).
- **The gap.** The watch after a window runs for the longer of one
  lease and the routers' `wait_before_close`, plus the reply timeout. It
  cites `[Sc: budget.md §2]`. That section runs a 1 s lease beside the
  default 5 s `wait_before_close`, and measures the withdrawal one lease
  after a link goes silent, never at `wait_before_close`. The item's
  reason, "a router that waits it … tells the withdrawal that late",
  claimed more than any measurement shows. It was hard to read too:
  "waits it" took a duration as its object, and "that late" named no
  time.
- **Now.** The item takes the finding's rewrite. A push that cannot
  queue within `wait_before_close` closes the transport it pushes on. A
  path that stays up while its queue is full keeps its lease. So its
  withdrawal can reach the reader up to `wait_before_close` after the
  failure, later than a silent link's when `wait_before_close` is longer
  than the lease.
- **A sub-item says what it rests on.** The half rests on that behaviour
  of a push alone, and is not measured. `budget.md` §2 measures a silent
  link's withdrawal one lease after the failure. No run has shown one
  later than a lease, as core Appendix B's new "Not measured" line says.
  The bound is conservative: a longer watch can only read a window
  incomplete that a shorter one would read complete.
- **Not changed.** The term stays, and so does the rule's length and its
  citation. zk2py reads it so, and so does the reference. No scenario
  step was added: the finding offered one or a statement, and this is
  the statement.

**Editorial: F-325, §1's NotAsked** (hard to read). "What this bullet
says of NotAsked" had two referents: the item that holds the sentence,
or NotAsked's bullet above it. It now reads "What NotAsked's bullet says
above (nobody put the question, the tool has learned nothing, and it
renders no answer) does not hold of that spelling", the finding's
rewrite. "Asking again does not cure it" is a sentence of its own.

**How "no rule changed" was checked**, as for 0.6. The sentences holding
an RFC 2119 keyword were diffed before and after, keyed by section: 44
before and after, all unchanged. Every other sentence was diffed too,
and each rewrite read beside its old text. §5.2's rule, which holds no
keyword, is word for word the same.

**The figures.** This text's mean went from 18.43 words to 18.31, with
no sentence over 50 words and no tag. `spec/.prose-baseline.json` is
lowered to it.

**Deliberately not changed.**
- **No rule**, and no section number, label or anchor.
- **Appendix A**, which is history.

## 0.6 — 2026-10-30: zk2py round 85's F-315 to F-321, the watch after a window settled (#935)

zk2py round 85 (PR #957) read 0.5 and core 0.61 cold. It found that 0.5
changed no rule but F-295's wording, and filed F-315 to F-323: eight hard
to read, and one ambiguous, F-320. This text answers F-315 to F-321.
Core 0.62 answers F-322 and F-323. This is #935's third part (epic #921
Track B), beside five profiles' texts, and the text is written against
core 0.62.

**Settled: the watch after a window** (§5.2; F-320, ambiguous).
- **The gap.** 0.5 said that after a window a tool watches the owner's
  instance tokens for one lease plus its reply timeout. It then said "a
  `wait_before_close` longer than its lease lengthens it", without saying
  by how much. One reading took the longer of the two. The other added
  `wait_before_close` to the lease.
- **Now: the first reading.** A tool watches for the longer of one lease
  and the routers' `wait_before_close`, plus its reply timeout. A push
  that cannot queue within `wait_before_close` closes its transport (core
  Appendix B). So a router that waits it tells the withdrawal that late.
  The lease, `wait_before_close` and the reply timeout are an item each,
  with its default. The rule keeps its `[Sc: budget.md §2]`. Rule 1's
  "(one lease and the reply timeout, below)" is "(below)".
- **Where it shows.** Under zenoh's defaults, a 10 s lease against a 5 s
  `wait_before_close`, the watch is the lease's, as before. A 1 s lease
  beside the default `wait_before_close`, as `scenarios/budget.md` §1's
  tool window runs, watches 5 s plus the timeout. 0.5's words gave 1 s.
- **The reference.** `ConformSpec::presence_tail()` returned the lease
  plus the timeout, so `wait_before_close` never lengthened it. It is now
  `max(lease, wait_before_close) + timeout`, through
  `zenkey_model::budget::presence_tail`. `zenctl check conform` watches
  so, and so does `zenctl alarms --for`, through the alarms book's
  `tail()`. The timing, telemetry and arbitration readers keep no watch
  after a window. `alarms.v1` restated the old length, and now cites
  §5.2 (its changelog).
- **Not changed.** The premise is still that the owner is present until
  one lease after the end; the watch is how a tool sees it. No verdict
  moves under zenoh's defaults, and no fixture moves.

**Editorial: the hard-to-read findings** (F-315 to F-319, F-321). Each
keeps its keyword, condition, scope and evidence. Each takes its
finding's rewrite unless said.
- **F-315, §1.** NotAsked "renders no answer, never the negative one",
  where it rendered "nothing". The second spelling is an item of its
  own. What the bullet says of NotAsked does not hold of it, and asking
  again does not cure it.
- **F-316, §3.3.** "Apart from that timeout" is "apart from the GET's own
  timeout".
- **F-317, §3.7.** The reason after the watch session's SHOULD is two
  sentences. They name the round trip and the history.
- **F-318, §3.7.** The SHOULD over two acts is two SHOULDs. "After a
  move" leads the first, where the finding's "the round trip after a move
  longer than …" could read as a long move. The second is "It SHOULD run
  its interests timeout above that time too."
- **F-319, §3.7.** "The next that needs one" names what is needed: a
  round trip, or a read of that scope. "Whichever wait ended" says a wait
  for that one.
- **F-321, §8.2.** "They" is "the verbatim kinds". "It" is "the names or
  the statement", and "them" on standard error.

**How "no rule changed" was checked**, as for 0.5.
- **The method.** The sentences holding an RFC 2119 keyword were diffed
  before and after, keyed by section.
- **The counts.** 43 before, 44 after, and 41 unchanged. F-317's SHOULD
  lost its reason to sentences of its own. F-318's SHOULD is two, and
  the second is the one added.
- **The rest.** Every other sentence was diffed too, and each rewrite was
  read beside its old text. F-320's rule holds no keyword, as before.
  Its change is the one this entry names.

**The figures.** This text's mean went from 18.64 words to 18.43, with
no sentence over 50 words and no tag. `spec/.prose-baseline.json` is
lowered to it.

**Deliberately not changed.**
- **No other rule**, and no section number, label or anchor. §5.2's "The
  owner present until one lease after the end" keeps its label.
- **Appendix A**, which is history.

## 0.5 — 2026-10-30: editorial: round 84's hard-to-read findings and the long sentences, no rule changed (#935)

zk2py round 84 (PR #955) read 0.4 and core 0.60 cold. It found that 0.4
changed no rule, and filed F-295 to F-314, none of which changes a
verdict either implementation gives. This text answers F-295 and F-297
to F-311, and splits its last sentences over 50 words; core 0.61
answers F-296 and F-312 to F-314. This is #935's second part (epic #921
Track B), and the text is written against core 0.61.

**Gained: what a cell shows for not this profile's spelled as NotAsked**
(§1; F-295). It is the one wording a rule gains.
- **The gap.** A profile spells not this profile's as a token of its
  own, or as NotAsked with a reason that names the failed premise. §1
  kept the token apart in every medium. Of the second spelling it said
  only that it is never folded into Unobservable, nor into no. So a tool
  could show `freshness.v1`'s event as a bare "not asked" and meet §1. A
  person reads that as cured by asking, and asks again, to no end.
- **Now.** That NotAsked keeps its reason in every medium. A table cell,
  a report field and a note each say not this profile's, or name the
  reason, and never show a bare not asked. The rule cites the three
  fixtures that spell it so. NotAsked's own bullet now says that a
  profile can spell not this profile's as NotAsked, where the question
  was put and its premise does not hold.
- **Where it departs from the proposal.** NotAsked's definition stays
  "nobody put the question", with that pointer beside it. The proposal's
  second clause would have left "the tool has learned nothing" and
  "cured by asking" untrue of the second spelling.
- **Not changed:** no verdict, no fixture and no profile's token.

**Restored: what "meets this by it" meant** (§3.3; F-298, ambiguous). It
is 0.3's rule, restored, so no rule changed.
- **The gap.** 0.4 took out 0.3's example with its tag: "zk2py's
  follower runs 120 s and asks its GETs with 121 s". Without it, "a
  reader that asks each GET with its own timeout at or above the
  interests timeout bounds that wait apart, and meets this by it" read
  two ways. Read one way, such a reader meets the SHOULD whatever it
  waits. Read the other, it meets it when its wait is below the
  interests timeout.
- **0.3's meaning was the second.** Core 0.49 wrote the sentence for
  F-250: the SHOULD is about the reader's wait, and §3.7's MAY about a
  GET's own timeout. Its example's waits were its callers', 1 s by
  default and 30 s in presence §10 step 10, under the 120 s. The first
  reading would let the SHOULD ask nothing of such a reader, against its
  own reason, that long reads can then be complete.
- **Now.** Three items under the SHOULD. Such a reader bounds its wait
  apart from the GET's timeout. The SHOULD measures that bound, never the
  GET's own timeout, and is met when the longest wait is below the
  interests timeout. The example is 0.3's with its wait: 120 s, 121 s,
  and at most 30 s. It names no implementation.

**Editorial: the hard-to-read findings** (F-297, F-299 to F-311). Each
keeps its keyword, condition, scope and evidence. Each takes its
finding's rewrite unless said.
- **F-297, §3.3.** One MUST over a read and a round trip is two MUSTs.
  The reason, "it was asked, so it was made", is the round trip's, and
  "(below)" is "(§3.7)".
- **F-299, §3.3.** The SHOULD is a sentence of its own. "Open the
  session itself" is "be the one that opens that session", since the
  finding's "itself" could still be the session's. A session handed and
  unreadable, taken at the default, is four short sentences.
- **F-300, §3.5.** "SHOULD NOT make it" names the read. The check before
  a read stops a read, which is not made. One whose check when it ends
  finds no link was cut off while it ran, as the bullet below says.
- **F-301, §3.5.** "A profile's premise" is three statements: the
  profile's answer, the read's own reason beside it, and the kinds of
  read the tool keeps apart. The read is not made "because the read
  would be beside a liveliness subscriber", 0.4's word, where the
  finding had "because it held" one.
- **F-302, §3.6.** What a withdrawal can leave with nothing held is a
  list: an address, an interface, a member. Reporting what the read
  establishes is a SHOULD of its own, since the one SHOULD covered both
  verbs. "Shows none" is "shows no such token held".
- **F-303, §3.7.** "One whose wait ends first" names the reader and the
  round trip's reply, in sentences rather than the finding's list. "As
  before" is gone: it pointed at "A read made while no round trip
  stands", below. "Takes up" points at "One round trip, and one read, at
  a time", which defines it.
- **F-304, §3.7.** "But a close's own telling" reads "except". The
  SHOULD names its two instants in one sentence, not the finding's
  nested list. The clause after the semicolon is a consequence, a
  sentence of its own.
- **F-305, §3.7.** A GET its own timeout ends is over for the reader,
  handed an error reply and the final reply, and cannot be taken up.
  The finding's "then" is left out: Appendix B states no order.
- **F-306, §3.7.** "That key" and "the withdrawal" are named. They are
  the withdrawal of a token declared before the subscribers and
  withdrawn after the round trip, told by the token's key.
- **F-307, §4.3.** "A tool its user asks" is "a tool whose user asks for
  that read", and "them" the declaration records.
- **F-308, §6.1.** "But for" read as an exception to "does not fence".
  The runtime fences no interface. Under `redundancy.v1` the holders
  step down, and that is no fence either.
- **F-309, §7.2.** "As the finding" moves beside "holds".
- **F-310, §8.2.** The two alternatives are a list, both under "in every
  medium it writes", and each medium a sentence. It keeps "one of two
  things", 0.4's either-or. No medium is added: a table is still not
  named.
- **F-311, §5.2.** The watch after a window is one lease plus the reply
  timeout. The default and the transit are a sentence of their own.

**The long sentences.** The fourteen over 50 words are split, their
words kept: the preamble's two, §0's, §1's "not this profile's", §3.6's
two, six in §3.7, §4.4's owner's stamp and §5.2's "What a deployment
provides". Two of §3.7's held a SHOULD over two acts, and each is now
two SHOULDs: a liveliness read on a session that never held a
subscriber, and the subscribers on a watch session; no round trip
beside one in flight, and no read beside one in flight.

**How "no rule changed" was checked**, as for 0.4. The sentences
holding an RFC 2119 keyword were diffed before and after, keyed by
section: 39 before, 43 after. 31 are unchanged. Eight are reworded, and
four more are the second halves of a sentence split: F-297's MUSTs,
F-302's SHOULDs, and the two SHOULD pairs of §3.7. Each was read by
hand, and none moves a keyword, a condition or a scope. F-295's wording
and F-298's restored meaning carry no keyword, as §1's rules carry none,
and were read beside them.

**The figures.** This text's sentences over 50 words went from 14 to
none, and its mean from 20.84 words to 18.65. `spec/.prose-baseline.json`
is lowered to them.

**Deliberately not changed.**
- **No rule** but F-295's wording, and no section number, label or
  anchor.
- **Appendix A**, which is history.

## 0.4 — 2026-10-30: editorial: inline history taken out of the rules, no rule changed (#935)

Its rules carried their history, as the core's did (#935, epic #921
Track B). Core 0.60 takes it out of both texts at once, and this text is
written against it. **No rule changed.**

**Taken out:**
- **Version and finding tags**: every "(0.N, #n)", "(0.N, F-n)" and
  "(text 0.N, F-n)" in the rules and in Appendix B's rows. A reason a tag
  carried stays, in plain words: §3.3's round trip at the interests
  timeout is "made, and what it establishes is nothing", and §3.7's
  watch session needs a session that never held a subscriber, "one
  undeclared leaves its session exposed".
- **§0's convention for tags.** With no tag left, "A version in
  parentheses …" now says where a rule's history is: this changelog, the
  core's, and Appendix A.
- **"Moved from core §n (core 0.58)"** at the head of §3, §3.10, §4, §5,
  §6, §7.1 to §7.4: each now names the core section it is the tool half
  of. §4.4's two "that sentence moved" clauses are gone; Appendix A keeps
  where each block came from.
- **History told as text.** §4.3's "0.11's second selector" is now "a
  selector such as …", and §5.2's "0.25 read a stalled reader's loss from
  the owner's token" says that the token does not show one. §4.5's
  "(#613)" says that no profile defines an alignment status yet.
- **Notes about one implementation**: §3.3's zk2py follower settings, and
  §3.7's "zk2py's follower does so". The reference's own practice stays.

**Moved to core Appendix B**, under "Measured for observer.md's reads",
each rule keeping its reason in words and a pointer:
- §3.1's hang from 996 tokens, and zenoh-python's 257 of 2,002;
- §3.3's 6,121 of 10,000 at 10 s, and the whole read in 22 s;
- §3.4's `liveliness_query` deny on ingress and on egress;
- §3.5's `transports()` missing the cut in 4 of 10 runs;
- §3.7's round-trip times: with and without history, on the wire keys,
  after a reopen, and a session's first read against a later one;
- §3.7's 450 reads folding none, and the GETs behind one its timeout
  ended;
- §3.8's five reads on a token's own session, and §3.9's two peers.

zenoh-python's missing unbounded handler (§3.1) and its missing accessor
for the interests timeout (§3.3) go to core Appendix B's "One binding's
facts".

**How "no rule changed" was checked**, as for core 0.60: the 39
sentences holding an RFC 2119 keyword, before and after, keyed by
section. 32 are unchanged, three lost a tag only, and four lost a tag,
a measurement or an implementation note, their keyword and condition
kept. This text's tags went from 109 to none, and its sentences over 50
words from 24 to 14.

**Deliberately not changed.**
- **No rule**, section number or label.
- **Appendix A**, which is history: where each block came from.
- **Long sentences.** Splitting them is #935's next part.

## 0.3 — 2026-10-30: zk2py round 83's F-291 to F-294

zk2py round 83 (PR #952) read text 0.2 and core 0.59 cold and found
F-281 to F-290 resolved. Its four findings change no verdict either
implementation gives.

**Changed: rules and wording (round 83).**
- **"Not this profile's" in two spellings** (§1; F-291). 0.2 kept it a
  token of its own "in every medium", and three profiles spell it
  otherwise: `freshness.v1`, `telemetry.v1` and `desired.v1` answer not
  asked with a reason naming the failed premise. §1 now names both
  spellings, each profile's fixtures saying which, and keeps what holds of
  both: never folded into Unobservable, never no. No profile's verdict
  moves, and Appendix B gains the three fixtures.
- **Which medium states a scope's exclusions** (§8.2; F-292). 0.2 said a
  tool states them, not where. Now: in every medium it writes, a field of
  its report or, for a stream of rows with no place for one (NDJSON), its
  standard error. `grammar.md` §1 step 5 says the same. The reference's
  `zenctl echo` now states its scope on standard error in every format.
- **The transient half's step** (§3.2; F-293). 0.2 placed the shape
  "between core §8.2's steps 3 and 4"; the instance token is step 4's
  first token, so the shape is within step 4, after the instance token
  and before the interface tokens. `operations.md` §8 step 6 is reworded
  alike. No verdict moves.
- **§5.3's citation** (F-294): `budget.md` §1–§3, its owner-side §4–§7
  left out, and Appendix B indexes it for §5.3 too.

**Stated: the reference's practice.** The tooling guide's §8.5 records
the reference doctor's 8 MiB memlock floor (spike S9), which round 83 saw
no text state: practice, not a rule.

**Deliberately not changed.**
- **The three profiles' fixtures.** Moving them to the token would move
  their verdict tokens for no reader's gain; §1 reads both.
- **The core version.** Nothing here needs core 0.60.

## 0.2 — 2026-10-30: zk2py round 82's F-281 to F-290, evidence indexed, and three rules given a scenario step (#950)

zk2py round 82 (PR #949) read core 0.57 and 0.58 and text 0.1 cold: the
move lost no rule, and every MUST and SHOULD stands where 0.1 put it.
Its ten findings change no verdict either implementation gives. This text
answers the eight that are this text's, all accepted; F-285 is core
0.59's, written against here, and the scenario steps F-282, F-284 and
F-287 asked for are core 0.59's too, since the scenarios are the core's.

**Evidence cited, and indexed** (Appendix B gains a row for each):
- **F-281, §4.4.** The MUST to compare zids by value cites
  `[F: profiles/timing/conformance/lifespans.json]`, whose case 16 reads
  `meta.zid` `001f` against stamps `1F` and `01f`, each the owner's. 0.1
  said it cited nothing "since this text invents no fixture"; the fixture
  existed, timing.v1's.
- **F-282, §3.2.** The two-reads MUST cites
  `[Sc: operations.md §8; profiles/hostid/scenarios.md §6; profiles/redundancy/scenarios.md §12]`,
  and names its transient half: an owner between core §8.2's steps 3 and
  4 serves a descriptor that lists an interface whose token it has not
  yet declared, and seen in one of two reads a grace apart that shape is
  no fault. `operations.md` §8 step 6 (core 0.59) is that half, the one
  no scenario showed: the token a second after the descriptor, read once
  within that second and twice a grace apart after, no finding.
- **F-283, §3.8, §3.9 and §7.1.** §3.8 and §3.9 cite
  `[Sc: profiles/redundancy/scenarios.md §5]` (a refused read on the
  claim's own session; peers that link), which core Appendix C named for
  them; §7.1's liveness across a face cites
  `profiles/link/scenarios.md` §6 beside `constrained.md` §3; and the
  timing scenarios §4 and §5 index §4.4 beside §8.3, as F-281 notes.
- **F-284, §7.2.** Its citation changed in 0.1, which said each block
  moved "its `[F:]` and `[Sc:]` citations with it": core 0.57's block
  shared `[Sc: operations.md §2, §3, §6]` with the owner's half, which
  core §5.1 keeps with it, and 0.1 cited `[Sc: operations.md §3, §5]`,
  §3 the owner's half and §5 the premise (a refusal is silent). This
  entry records it. `operations.md` §5 step 2 (core 0.59) now checks the
  rule: a tool told that its grants let it call holds a frozen server's
  silence the O3 finding, and one not told holds it unobservable, naming
  the premise. The citation stands.
- **F-287, §8.2.** `grammar.md` §1 step 5 (core 0.59) checks what a tool
  says of its wildcard scope: over `zk2/g/**` it reports `@stream`,
  `@state`, `@op`, `@adv` and `@zk` excluded. 0.1 promoted the rule on
  §1's guard alone, the premise. The citation stands.
- **F-286, §1's not this profile's**, below, cites the three profiles'
  `conclusions.json` that give the token.

**Wording:**
- **F-286, §1.** The profiles' fifth answer has a place in the shape:
  **not this profile's**, where a profile's question's premise does not
  hold (a role carrying none of its policy, an interface it does not
  govern, a resource of a kind it does not read), is an Unestablished answer
  of its own, kept apart from NotAsked and Unobservable in every medium,
  and never Established(no). The profiles' fixtures give it as
  `not_this_profiles`, and both implementations keep the token.
- **F-288, §4.4 and §6.1.** §4.4 stated a tool's attribution of a state
  stamp twice, as its first bullet and as the S1 check's opening; the
  two are one bullet now, the S1 check, which keeps the first's
  "unattributable, never foreign" and its origin, and the zid comparison
  follows it. §6.1's opening restates core §6's sentence whole: the
  runtime does not fence, but for an interface whose contract uses
  `redundancy.v1`, whose holders step down as its §2.9 says.
- **F-289, §0 and §2.** §2's "(core R7, §7.1)" and "(core S4–S6, §4)"
  read as the core's §7.1 and §4; they meant this text's, and read
  "(core R7; §7.1)" and "(core S4–S6; §4)". §0 states the rule they
  follow: a list after `core` is the core's throughout, and a semicolon
  ends it. Every other such list here (`core §4.2, §5.1, §3.2`, `core
  §8.4, §9.6`, `core §1.5, §8.1`, `core §4.1, §4.3`) names core sections
  only, so none changes.
- **F-290, §7.4.** The SHOULD names the limit core §7.4 sets, the pool
  plus 2 MiB, but the pool is a publisher's, which a tool at its start
  does not know. The check reports what the limit admits: the largest
  pool the soft limit covers, the limit less 2 MiB, or, below 2 MiB,
  that it admits none; an unlimited limit admits any pool, and one the
  tool cannot read leaves the check unobservable. zk2py's tools said so
  already (`live.memlock_note`); the reference's doctor says so since
  this text (`shm-memlock-low`).

**The reference** (#950): `zenctl timing` and `zenctl telemetry`, given
a selector, report what it cannot reach in a `scope` field of their
report (the verbatim chunks it names none of, and the timed streams or
metric resources of the owners in scope it misses, each with its key
expression), in a note, and on stderr through the raw observers' line
(#924), and an empty scope's reason names the first missed. Round 82
measured `zenctl timing` under `zk2/lab/beat/**` watching `stream/cmd`
alone and saying nothing of `@stream/frame`. `zenctl alarms` needs none:
every `alarms.v1` key is plain state, so the chunks a wildcard excludes
hold no alarm. `zenctl arbitration` offers no wildcard scope: it
subscribes to each binding entry's stream by its contract's key
expression.

**Deliberately not changed.**
- **No rule.** Every MUST and SHOULD binds whom 0.1's did, as 0.1's did;
  §3.2's transient half and §7.4's report spell out what the rules
  already meant, and §1's not this profile's names a token the profiles
  published before this text.
- **No fixture.** Each citation added names a fixture or a scenario that
  existed, but for the three scenario steps, which are core 0.59's.
- **The guidance kept in the tooling guide** stays there: none of 0.1's
  "Deliberately not promoted" gained evidence here.
- **Every profile's "Written against"** stays as it is.

## 0.1 — 2026-10-29: the reader's discipline out of core 0.57, and the tooling guide's judgement shape and O-rules (#925)

The first text, written against core 0.58, status `draft` until a cold
read by the second implementation (#925's barrier round) finds nothing
lost. It is normative for the `tool` role, and for any participant where
it reads presence, state or the admin space and concludes from what it
read (§0).

**Moved from the core, no rule changed** (core 0.58 lists each block's old
and new home). §3 is core §8.1's "Reading presence" and §8.3's count; §4
core §4.2's seed, admin-space and S1 checks, §3.3's tool sentences and
§4.4's alignment as a tool sees it; §5 core §2.4's and §2.7's readings and
conclusions; §6 core §6's split-brain diagnosis and the standby mark's
reading; §7 the tool's halves of R3 and R7, a tool's `self.system`, a tool
judging O3, decoding and honest rendering, and the SHM check. Each block
is word for word core 0.57's, with its `[F:]` and `[Sc:]` citations; its
references are rewritten for this text (§0: a bare § is this text's, a
core section is `core §n`, and a version in parentheses is the core
amendment that made the rule). Two blocks a core block shared with an
owner or a deployment restate the core's half and cite it: §4.2's
admin space off by default, and §6.1's opening sentence. Where only a
sentence or a table cell moved, it is a bullet of its own here, its words
kept and the subject it lost named: §4.4's two `meta` sentences, §7.1's
R3 and R7 clauses, §7.3's "What a generic tool decodes" (core §7.1's
"Generic tools" column and its plugin), and §7.4's SHOULD, which names
the limit core §7.4 sets.

**Promoted from [`docs/zk2/tooling-guide.md`](../docs/zk2/tooling-guide.md),
each with its evidence:**
- §1, the judgement shape (guide §1): Established yes and no, NotAsked,
  Unobservable with its reason; the three media (guide §3); the two
  unestablished kinds kept apart; not asked is not answered no (guide
  O4); an empty scope unobservable, never clean.
  `[F: budget/population.json, budget/rate.json]`
  `[Sc: presence.md §6; profiles/desired/scenarios.md §9]`
- §2, silence is never a verdict (guide §2), its three conditions and its
  instances, each pointing where it is normative.
  `[Sc: operations.md §5; presence.md §6]` `[F: budget/population.json]`
- §8.1, a key that is not zk2 is a fact, not an error (guide O1).
  `[F: keys.json]` `[Sc: state.md §11]`
- §8.2, a wildcard scope is not total coverage, and everything is three
  selectors (guide O5, which said #925 would move it here).
  `[Sc: grammar.md §1, §2]`
- §8.3, a tool that reports a timestamp names who stamped it (guide O7).
  `[Sc: state.md §1; profiles/timing/scenarios.md §4, §5]`

**Changed while promoting.** The guide's wording is kept, but for:
- §1's "Not asked is not answered no" says "in each of the three media",
  which the guide's O4 spelled out medium by medium;
- §8.3's router bullet adds the stamper core 0.55 named, a reader's own
  session whose HLC is enabled (core §4.1), which the guide predates;
- §8.3's zid comparison cites §4.4, where the rule now is, for the
  guide's "core §3.3, 0.11".

**Deliberately not promoted: guidance for want of evidence.** No fixture or
scenario checks these, and this text invents none; they stay in the guide:
- the polarity of a vocabulary (guide §1), and the exit codes 0, 1 and 2 a
  judging tool projects the shape onto, with zenctl's spelling;
- O1's report shape (a partial report, the fields below the failure
  absent, `Unresolved::NotZk2`);
- O2, classifying by degrading through the identity rungs;
- O3, not guessing another deployment's namespace;
- O4's spelling in each medium (the reserved mark, an absent field, a
  note naming how to ask);
- O5's `scopes` field and a recording's header, and zenctl's `--explicit`;
- O6, a bounded observer reporting what it dropped, apart, and R6's
  discards as a fourth count;
- O7's "never pool measurements from different stampers";
- the guide's §4 (a tool writes only through operations, and a mock owner
  is an owner) and §5 (recording and replay), which restate P3 and the
  reference's `.zrec`.

**Deliberately not changed.** No fixture, scenario or core rule. Two
moved MUSTs cited no evidence in core 0.57, and cite none here either,
since this text invents no fixture: §3.2's two reads a grace apart for
every fault read from presence's shape (its split-brain case is §6.1's,
`[Sc: operations.md §8]`), and §4.4's zid comparison by value. Every
profile's "Written against" stays.
