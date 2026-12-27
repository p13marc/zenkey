# `alarms` changelog

Versions of the texts of [`v1.md`](v1.md) (`alarms.v1`) and
[`v2.md`](v2.md) (`alarms.v2`). Each entry records what changed, what
deliberately did not, and why. A breaking change is a new major, a new
file, never an entry here ([`../README.md`](../README.md)). An entry
headed `alarms.v2 0.N` is `v2.md`'s, and one headed `0.N` alone is
`v1.md`'s.

## alarms.v2 0.5 — 2026-12-27: §2.17, Appendix C, the scenarios' head: the reference's default is this major (#1335)

The reference's owner implemented `alarms.v1` unless its code asked for
this major, "until its readers are released" (§2.17). They have been
since zenkey 0.23: the tools read either major on a bus, and since 0.32
so does the runtime's own reader. The first entry's "No reader on a bus
runs this text yet" is no longer so.

**What changed.**
- **§2.17** states the default: `ServiceBuilder::alarms()` implements
  `alarms.v2`, and `alarms_v1()` the first major.
- **Appendix C** said that no adopter used this major. zenoh-modem's
  catalog lists it, and a device that states conditions serves it.
- **`scenarios-v2.md`'s head** names the runner of every section: the
  tool's §8, §10 and §11 are run too.

**Deliberately not changed.** No rule, no fixture and no scenario's step.
No byte on the wire moves. The header's core stays 0.115. The status
stays `experimental`: the index computes it from the mappings in this
repository, none of which names this major yet (#1334).

## 0.16 — 2026-12-27: the scenarios name the owner example's `--alarms-v1` (#1335)

Editorial. `scenarios.md`'s "The owner example" said that the
reference's owner is run with `--alarms`. That flag now serves
`alarms.v2`, and `--alarms-v1` this major. No rule, no fixture and no
scenario's step moves, so `alarms.v2`'s header still names text 0.15 of
this one.

## alarms.v2 0.4 — 2026-12-26: §4: the table is the contract's, written in `[annotations]` (#1248)

A service has one table of rules. 0.3 had a contract write it on
`[defaults]`, which resolved it onto every resource: a contract of 40
resources held the list 40 times in its canonical form, and one with no
resource could hold none (core E053, #1246).

**What changed.**
- **§4, where the table is written.** `alarms.rules` is the contract's
  own key. A contract writes it once, in `[annotations]` (core §9.1),
  and its canonical form holds the list once, at the contract's level
  (core §9.5). §1's row and the example say so. The example declares no
  resource, since it needs none.
- **§4, "A contract's table".** A contract holds the table its own
  `annotations` carry. `misplaced` is new: a resource carries the key.
  It stands second, after `not_used`. `value` is of the contract's
  value. `disagrees` is gone, since one value cannot disagree.
- **`scenarios-v2.md`.** `tc.v1` declares `T1` in `[annotations]`.

**It restates §4 over core 0.137's §9.5.** The header's core stays
0.115: no other section reads a later core.

**What it breaks.** A contract that writes the key moves it, and its
fingerprint changes. The core refuses the key on `[defaults]` or on a
resource (E054). No record and no key on the wire moves, and no
published revision writes the key, so no new major is made. Zenkey
0.33.0 may break its adopters (owner, 2026-12-26). A reader of this text
holds no table from a bundle built under 0.3: it reads the key there as
`misplaced`, and shows numbers until the owner is rebuilt.

**Deliberately not changed.** A rule's shape, the five findings of a
list, an instance's table across revisions, and every record.

**Evidence.**
- `conformance/v2/tables.json`: the 49 `declarations` restated by hand,
  each list moved from the resources to the case's `annotations`. The
  one `disagrees` case and the two cases that read a list off a
  resource became `misplaced` cases, and two cases of the reasons'
  order were added: 51. No expectation was blessed, and the reference
  and zk2py both run them.
- `core contracts/ok-annotations-no-resource`: a table and no resource.
  The reference reads its table.

## alarms.v2 0.3 — 2026-12-08: it restates `alarms.v1` at text 0.15 (#1213)

`v2.md`'s header named `alarms.v1` at text 0.14. It names 0.15, the
entry below, so that v1 §2.16's list of the reader's own sight holds
`unconfirmed` under `alarms.v2` too (v2 §2.16). No other line of
`v2.md` changes, and no fixture.

## 0.15 — 2026-12-08: §2.16: `unconfirmed` is the reader's own sight (#1213)

`freshness.v2` 0.16 gives a subscriber's judgement one more reason,
`unconfirmed`: across a face whose clocks agree, a put with no time
showed the alarm's key, and no heartbeat has vouched for it yet.

**What changed.** §2.16's closed list of the reader's own sight gains
it, so the list holds eleven reasons. A key's first answer of neither
with that reason is no answer to report: the next heartbeat settles it,
or one ttl does.

**Deliberately not changed.** The other list, and every answer of yes
or no. A key that stays unconfirmed for one ttl reads stale, which was
and is the key's own answer.

**Evidence.** zk2py's reading of the two lists holds the reason, and
`zenwatch`'s list of them does.

## Scenarios — 2026-11-28: editorial: §3 under a 5 s tombstone window, no keyword changed (#1151)

Neither text's version moves: `v1.md` and `v2.md` are unchanged. This
entry is the scenario files' alone.

**What changed, in `scenarios.md` and `scenarios-v2.md`.**
- **§3's window.** The deployment configures the owner's tombstone
  window to 5 s (core S3), where §3 kept the 60 s default. G's last GET
  comes 10 s after the delete, or the resolve under `alarms.v2`, where
  it came 65 s after.
- **What the window is.** `alarms.v1`'s delete comes within it, and its
  tombstone lasts until it ends. `alarms.v2` deletes nothing within it or
  after it. Each holds at any window, and §3 now says so.
- **Why.** The two tests waited 65 s each, 133 s of the reference's
  suite.

**Deliberately not changed.**
- **No rule.** v1 §2.5's delete within the window, and v2 §2.5's one put
  and no delete, are the same at 5 s and at 60 s. No fixture changes.
- **The horizon.** §2's and §6's 900 s already run on a copy in the
  reference's default run, as the conventions say.

## alarms.v2 0.2 — 2026-11-28: zk2py's round 124: an alarm ages at the horizon of the revision its owner names, and a reader with no run stated answers each entry by its slot, no keyword changed (#984)

zk2py's round 124 filed four findings against 0.1. #1170 resolved F-612
and F-615, an index line and a README. This entry answers the other
two, F-613 and F-614.

**F-613, an ambiguity: a 4-s copy aged at 900 s.**
- **What was read.** The scenarios' Conventions let a runner run §2
  and §6 on a copy of the standard contract with `freshness.ttl_s = 4`.
  §2.14 said step 6 is `freshness.v2`'s "at 900 s".
- **What was measured.** Given the copy, the reference's `zenctl
  alarms` judged A **yes**, `firing`, 7 s after its bit cleared.
  zk2py's S, aging by the copy, judged it **unobservable**, `stale`. In
  the slow tier, at 900 s, both judged A `stale`.
- **The reading taken.** 900 s is the standard revision's figure, never
  a constant. §2.7 holds v1 §2.7, which judges "at the contract's
  horizon", and the Conventions say "The horizon is the contract's". So
  a reader ages an alarm at the `freshness.ttl_s` of the revision its
  owner's descriptor names (core §3.3), across a face the one the
  deployment's word names (§2.11). The copy's 4 s is the copy's.
- **Now.** §2.7 says so in a new item, "The horizon is the revision's":
  every 900 s and 450 s of the text is the standard revision's. §2.14's
  step 6 names the revision. The Conventions say every reader reads the
  copy's horizon, and that on the copy the heartbeat's tag is the
  copy's. `[Sc: §2, §6]`
- **Not taken:** 900 s as a constant. A reader on the copy could then
  judge nothing stale in a fast tier, and §6 would run only at the full
  horizon. It would also break v1 §2.7, which this major keeps.
- **The reference moves** (the code half): its tool ages a v2 alarm at
  a fixed 900 s. zk2py already ages by the revision.

**F-614, a contradiction: a far reader that takes no slot.**
- **What was read.** §2.6 said "a reader with no run stated, as across
  a face, takes no slot". `slots.json`'s last view, written by hand
  from it, takes none, B's single slot included. Read as "holds
  nothing", a far reader's alarms would each be step 5's none,
  `not_held`, so **no**, and "anything firing" **no** for an owner whose
  snapshot lists firing entries. §2.15's table and `conclusions.json`'s
  cases across a face answer a firing entry **yes**.
- **What was measured.** Across a face that grants the GET, zk2py's
  reader and `zenctl alarms --across-face granted` each judge the
  owner's alarms established, each firing entry **yes**, `firing`, by
  its slot, and "anything firing" **yes**, 2.
- **The reading taken,** #984's default kept: a slot is taken only under
  the present run. Taking chooses between one identity's slots, which a
  reference and §5's fourth question read. It moves no slot's answer:
  a reader answers each record it holds by its slot (§2.14). With no run
  stated, a reader takes no slot, compares no identity across slots, and
  answers each entry by its slot.
- **Now.** §2.6's item is two, each with its fixture. §2.15's table says
  a far reader's firing entry is answered by its slot.
- **No fixture moves.** `slots.json`'s last view and `conclusions.json`'s
  cases across a face stand, now under one reading.
- **No code moves.** The reference answers each slot by its own reading
  (`zenkey-fleet`'s `slot_reading`), and its model's `taken` feeds §5's
  fourth question alone. zk2py does the same.

**What deliberately did not change.**
- **§5's fourth question across a face.** With no run stated, no two
  slots of a present run name one key. So an established far owner
  reads **yes**, as the reference answers it. Neither finding asked of
  it.
- **Written against** core 0.115 and `freshness.v2` 0.12, still.

**Not verified.** No implementation has run the Conventions as now
worded. The reference's tool has not run on the copy since it moves.

- **A revision not in hand** gives no horizon, so the owner's alarms' freshness is unobservable, never 900 s. Reading a shorter horizon at the standard one would call a stale alarm fresh. The lead's default, from the code half's question.

- **Across a face** (zk2py's round 127, F-622), the deployment's word names the `alarms.v2` revision a reader is given, else the standard one, which every reader holds. A deployment that runs another revision gives it.
- **A revision not in hand** is reported with `freshness.v1`'s reason `not_a_horizon` (F-623). `v2/conclusions.json` gains reading 43.
- **No descriptor read** on the near side is read as a revision not in hand, unobservable (review-bot on #1176: zk2py and the reference disagreed). Only across a face does the word stand for it.

## alarms.v2 0.1 — 2026-11-27: a new major: an alarm in a slot, a transition in one packed record, words by table, a resolve with no delete, and "nothing fires" from one snapshot (#984)

**Half of what #984 set out to remove is already gone, and that is said
first.** The issue's "What happens" lists a firing alarm put again every
period, and a GET answered document by document.
- **No alarm is put again.** Since `alarms.v1`'s revision 1.1 its
  owner's heartbeat confirms it (#978).
- **A GET is answered by snapshot** (#977).
- **What is left** is the JSON document at each transition, its key of
  16 hexadecimal digits, and the delete after a resolve.

**What `alarms.v2` still saves,** on zenoh-modem's RF face, the lean
stack and a 16-bit run:
- **W2's ten transitions a day** cost 1.98 KB under `alarms.v1`, as
  measured. Here they cost 0.45 KB, computed: one SDU of 45 bytes each.
  The issue asked for about 0.5.
- **A late joiner's seed** of three firing alarms is 672 B in 4 SDUs
  under `alarms.v1`. Here it is 163 B in one.
- **The heartbeat is unchanged,** 8.1 KB a day, and it is the larger
  cost. This major does not touch it.

`alarms.v2` is a new file, [`v2.md`](v2.md), and no entry of `v1.md`'s:
it changes what a conforming owner puts on the wire. It restates
`alarms.v1` 0.14 by reference, and is written against core 0.115 and
`freshness.v2` 0.12. Its status is `experimental`: no adopter's mapping
uses it yet.

**What it replaces.**
- **§2.2, the key.** An alarm's record is on a slot, a number from 0 to
  255 that is its key's last chunk. An identity takes the slot it
  holds, else the lowest that does not fire. The alert key stays the
  identity, by v1's recipe.
- **§2.4 and §3, the document.** A packed `Alarm`: its state, its
  severity, its rule's index, an optional `at`, its label codes, an
  argument, and its alert key where no table names it. The usual one
  is 67 bits, 9 bytes.
- **§4, the words.** One annotation, `alarms.rules`: the service's own
  table of rules, each a name, a summary template, a category, an
  argument and labels. An alarm no table names has its words in a JSON
  document on `words/{slot}`.
- **§2.5, the lifecycle.** A resolve is one put, and no delete follows.
  The resolved record stays until its slot is retaken.
- **§2.6, reading.** By identity: a slot's record replaced by another
  identity's reads `rebound`, `replaced` or `dropped`.
- **§2.8 and §2.9.** A resolved record takes no room, and a restart
  adopts onto the same slots, by name.
- **§2.15, established.** One complete snapshot, with an entry or with
  none. The 900 s window goes.

**New keyword rules, each with its evidence.**
- §2.1: an owner MUST NOT implement both majors in one instance. A
  reader MUST read by the major the descriptor lists.
  `[F: v2/conclusions.json]` `[Sc: §1, §11]`
- §2.2: an owner MUST put a record on the slot the rule gives. It MUST
  NOT hold one identity on two slots, nor take a slot whose record
  fires. `[F: v2/slots.json]` `[Sc: §1, §4, §7]`
- §2.4: an owner MUST write each record as the fixture does. A reader
  MUST read as undecodable one that core §7.6 refuses, or whose `key`
  disagrees with its `rule`. `[F: v2/records.json]`
- §2.4: an owner MUST put an alarm's words before its record at a
  raise. A reader MUST take words only where they derive the record's
  `key`. `[F: v2/words.json]` `[Sc: §9]`
- §2.5: an owner MUST put each act as the table says, with a new `at`
  at a transition. `[F: v2/acks.json]` `[Sc: §1–§4]`
- §2.5: an owner MUST NOT delete a slot whose record fires, and SHOULD
  NOT refresh an alarm more than once in 450 s. `[Sc: §2, §3]`
- §2.6: a reader MUST read the state from the record, and each put as
  the table does. `[F: v2/transitions.json]`
- §2.7: a reader MUST NOT read a live count, or a bit, as a state.
  `[F: v2/confirmations.json]` `[Sc: §6]`
- §2.8: an owner MUST NOT resolve an alarm, nor put over one, to make
  room. `[F: v2/slots.json]` `[Sc: §7]`
- §2.9: an owner MUST put each adopted alarm again before it answers a
  GET with it, SHOULD before its token, and SHOULD keep its record by
  slot. `[F: v2/slots.json]` `[Sc: §5]`
- §2.14, §2.15: a reader MUST answer as the fixture does, `rebound` and
  an unnamed alarm among its cases, and MUST judge an owner's alarms in
  the stated order. `[F: v2/conclusions.json]` `[Sc: §10]`
- §4: an owner MUST write, and a reader MUST read, by the instance's
  table as the fixture does. A reader MUST read a contract's table as
  the fixture does, and MUST NOT show a name from a revision the
  descriptor does not name. A later revision SHOULD append.
  `[F: v2/tables.json, v2/keys.json]` `[Sc: §9]`
- Restated from v1 with this major's evidence: owners are found by
  descriptor, never by token (§2.13), and a face closed to the alarms
  is unobservable (§2.11).

**Where it narrows what `alarms.v1` guaranteed.** Each is a default of
the design, which the maintainer saw and did not overrule.
- **The acknowledgement identity is `at` alone, to the second.** v1's
  `timestamp` was to the millisecond. A burst of n transitions of one
  alarm within one second dates the last ones up to n − 1 seconds ahead
  of the clock. With no `at`, no acknowledgement applies.
- **A resolved record is kept** until its slot is retaken. It is a live
  member with its bit clear. So a section's live count is not the count
  of firing alarms, and a subscriber holds each kept record to stay in
  step.
- **"Nothing fires" does not lapse,** as v1's did not. An owner that
  hangs with nothing firing reads "nothing fires" until its health says
  otherwise.
- **No member read by reference.** A reference still has three members.
  It names no key: the alarm is found by a collection read.
- **When a refresh was observed** is gone. No reader concluded from
  `observed_at_ms`.
- **Words across a face.** The collection stays `host`, and
  `words/{slot}` is never exposed. A far reader names an alarm only by
  its owner's table, and shows one by words by its alert key.
- **A table's words** are printable ASCII. A rule's category is one for
  all its alarms. Host-scoped labels are not written for a table's
  rule.
- **Readers ship before owners.** A reader built for `alarms.v1` reads
  an `alarms.v2` owner `not_listed`. It goes quiet, not stale. Nothing
  on the wire guards the order.

**Where it departs from the issue's "The fix".**
- **No separate binding record.** The slot is the key's chunk, and each
  record carries its rule's index and its label codes. A snapshot's
  entry is the member's last put, so a binding would need a collection
  of its own and two puts a raise.
- **The record is 9 bytes,** where the issue fixed 8.
- **The acknowledgement identity is `at`,** not `t32` and the seq. A
  refresh takes a new seq, and a late joiner sees only the latest.

**What the design could not have as written, and what stands instead.**
- **`key` is a `counter` of 64 bits,** not an `int` from 0 to 2^64 − 1.
  A schema file holds no integer outside ±(2^53 − 1) (core E028), and
  the reference's linter refuses that bound. The bits are the same, and
  so is every size.
- **A table's strings are printable ASCII.** The canonical form admits
  no other (core E027), so the design's "°C" does not lint. Such words
  go by `words/{slot}`.

**Settled here, where the design left a choice.**
- **An argument with no code** is written `not_available`, and shown as
  `?`. The alarm still fires.
- **A table's findings** are the design's four and four more:
  `not_used`, `value`, `label` and `disagrees`. An invalid declaration
  holds no table.
- **An instance's table** is the one list among its contracts, as
  `health.v2`'s tables are. Two different lists are none. The design
  read any two holders as none.
- **Unnamed** has three reasons: `no_table`, `rule` and `labels`. Two
  unnamed records are one identity when their `rule` and `labels` are
  equal.
- **A new `at`** is later than the greatest `at` the owner knows it
  wrote for the identity, not only than the one before. An `at` absent
  between two others would otherwise let an acknowledgement apply
  again.
- **A table grows** as `same`, `kept` or `moved`. A summary, a category
  and an argument may change in place.
- **`rule` comes before `at`,** where the design had `at` first. With
  `at` first the layout's tag hashed to 0, the tag a JSON payload
  carries, and the bytes of a JSON document read as a record. A tool
  with no contract in hand would have sniffed every alarm (observer
  §7.3). The two fields changed places, at no bit: the tag is 11, and
  the record opens with what fires before when.
  - Revision 2.0 is `sha256:2292477c…2cb7`, its heartbeat's tag 7. The
    draft's first layout was `sha256:eb4dc4f7…44b9`, never published.
- **A slot's words stay** until other words are put there.
- **One identity firing on two slots** of a restart's record is adopted
  on the lowest of them, and nothing is put on the others (§2.9).
- **A slot is taken only under the present run** (§2.6). A reader with
  no run stated, as across a face, takes no slot.

**What deliberately did not change.**
- **The identity:** v1's alert key, byte for byte, over the same words.
- **What a reader may conclude,** by v1 §2.14's steps and reasons.
- **The confirmation, the horizon, the QoS, the bound and the
  exposure.**
- **No core rule on the wire.** Core 0.115 adds the vocabulary's row to
  Appendix D, and names `alarms.v2` in §8.1's tokenless list.
- **Observer** is unchanged.

**Evidence.** [`conformance/v2/`](conformance/v2/) holds ten files,
477 cases, and its `README.md` says what each pins. Two of
`slots.json`'s, the last case and the last view, were written by hand
from the two choices just above, and computed once.
- **Computed twice.** One script read the text into code and wrote the
  files. A second, written from the finished text, computed each
  expectation again from the files' inputs: it parses each heartbeat
  and each snapshot, where the first writes them. The two agree on
  every case. Both are the drafter's, kept out of the repository, and
  no file was blessed.
- **What that is worth.** Both scripts are one drafter's. They catch a
  slip of computation, not a reading of the text that both share.
- **Checked against the core's fixtures.** The first script's records,
  pages, heartbeat bodies and digests agree with the core's own
  vectors, and its alert keys with `alarms.v1`'s `keys.json`.
- **What the first computation found in the text.** A JSON document's
  bytes read as a record under the first layout's tag, 0. §3 no longer
  says the length refuses one, and the layout moved (above). A writer's
  refusal of `labels` under `not_available`,
  the order of a reader's reasons for taking no words, and a reader
  with no slot under the present run were each stated after it.
- **What the reference's model found,** running every case. §4's
  example table was no TOML 1.0, since its inline tables spanned lines:
  it is now a list of TOML tables, and loads. §4 said a contract that
  loads cannot hold `not_used`: one that lists `alarms.v1` loads, with
  W105, and §4 now says so. `v2/conclusions.json` wrote a fresh
  verdict's reason `fresh`, where `freshness`'s own is `within_horizon`:
  the fixture now writes `freshness`'s. No expectation changed.

**Not verified.**
- **No `alarms.v2` byte has crossed a wire.** Every figure is computed.
- **The 5-byte frame and the 2-byte key suffix** are inferred from
  `alarms.v1`'s measured totals, as the design says.
- **No reader on a bus runs this text yet.** The reference's runtime
  runs the owner's scenarios on real sessions: §1 to §7, §9 and §12. Its
  model runs every case of the ten files as written, and its linter
  reads `alarms.rules` by major. Revision 2.0 is published in
  `../.history/alarms.v2/`.

## 0.14 — 2026-11-07: a GET's alarm attributed by its snapshot's run (#977, #609)

Core 0.100 (#977's E3) answers a state GET by snapshot. A snapshot's
entry carries no Zenoh timestamp, so §2.14 step 5's `meta.zid` reads none
of a GET's alarms. zk2py round 105 filed it as F-503, a gap. This version
answers it, written against core 0.100.

**Changed: §2.14 step 5, "A GET's entry".** A GET's entry is attributed
by the run of the snapshot that lists it: the run its instance wrote under
as it answered. Under a run that no present descriptor of the owner
states as `run`, it is **not asked**, `previous_instance`: an earlier
instance answered. With no `run` stated, it is unattributable, and the
reader goes on to step 6.
- **0.13 said** that a GET's reply carries the alarm's last confirmation,
  stamped by its owner, and is read by `meta.zid`. Since 0.100 a
  confirmation is a time in the snapshot, which names no zid.
- **Not the entry's own run,** as F-503 proposed. An entry keeps the run
  of its member's last mutation, which can be one its own instance wrote
  under before it took a new run (core §4.3, §7.5). §2.9 puts each alarm
  again at a new instance only, so a firing alarm would read
  `previous_instance` for as long as it fired unchanged. The snapshot's
  run is the answering instance's, as the reply's zid was.
- **A subscription's delivery** stays unattributable, and a per-key
  reply, revision 1.0's, is read by `meta.zid` as before.

**Changed, no rule: §2.9.** A restarted owner's GET answers list each
alarm under its own run, and a tombstone for each key it deleted. A GET's
answer now tells apart a re-mint that keeps its session, since a new
instance takes a new run.

**Changed: the scenarios §1, §3 and §5 (F-503).** Their GET rows read
snapshots:
- **§1, Expected 2:** G's answer for A is a snapshot under the run the
  owner's descriptor states, its entry under the put's in-band stamp,
  with its confirmation.
- **§3, Expected 2:** a tombstone, with the delete's in-band stamp and no
  time. It said "the timestamp the owner minted at the delete", which no
  answer carries since 0.100 (core 0.102's F-506).
- **§5, Expected 3 and 4:** snapshots under the new instance's run, the
  one its descriptor states, A and B put again under it and R's and P's
  keys deleted under it; G judges A firing, never `previous_instance`.

**The reference** reads every GET entry as unattributable: the fleet's
`AlarmBook::reading` names the snapshot's clock by the owner's address,
which is no zid. Its tests assert the rows above but the snapshot's run.
Attributing by that run, and asserting it, is its code half (#977).

**Deliberately not changed.**
- **No owner rule.** §2.9's re-put at a new instance stands, and no
  re-put is asked at a new run within an instance.
- **`conclusions.json`.** Its `previous_instance` is an input, the
  attribution's result, so no case moves.
- **The header** is written against core 0.100.

## 0.13 — 2026-11-02: the scenarios' stamps read in band (#978)

zk2py's round 97 read 0.11 cold, and filed F-459 against its scenarios.
This version answers it, and carries core 0.89's answer to F-460 into
§3. Core 0.89, observer 0.22 and `link.v1` 0.14 answer the rest of F-455
to F-460. It is editorial: no rule changed.

**Changed: the scenarios §1, §3 and §5 (F-459).** 0.11 restated §2, §6
and §10 over `freshness.v2`. §1 and §5 still expected S's deliveries
under the owner's stamp, and §3 G's `reply_del` under the delete's. A
revision 1.1 alarm's put and delete carry no Zenoh timestamp of the
owner's (core §4.3's table), so read as the Zenoh timestamp those steps
failed against any owner that keeps the table. zk2py's runner failed them
so.
- **§1, Expected 2:** S's put is "stamped in band by the owner (core
  S1)", and G's reply holds the document "under the same in-band stamp,
  and its last confirmation (core S2)".
- **§3, Expected 2:** G's `reply_del` carries "the delete's in-band stamp
  and its last confirmation, the timestamp the owner minted at the
  delete" (core 0.89's S2, F-460).
- **§5, Expected 3:** S's put of A is "under the new instance's run", and
  G's `reply_del`s of R's and P's keys are "stamped in band by it, each
  under the timestamp it minted at the delete". G's replies of A and B
  are under the new instance's stamp id, as before: a reply carries the
  owner's last confirmation.

**The reference** asserted the in-band stamps already
(`zenkey/tests/profile_alarms.rs`). Its owner's `reply_del` of a
`freshness.v2` member carried no Zenoh timestamp. It now carries the one
minted at the delete, which `s3_resolve_then_delete` and
`s5_a_restart_mid_incident` assert.

**Deliberately not changed.**
- **No rule.** v1.md's rules are 0.12's.
- **§5's G** still reads A's reply under the new instance's stamp id,
  whose `meta.zid` the descriptor states (§2.14 step 5): a reply's
  Zenoh timestamp is the owner's.

## 0.12 — 2026-11-02: a clock ahead is no cause of a stale alarm (#978)

Core 0.88 (#978's F6) narrows its clock guard to the state writes that
carry a Zenoh timestamp. An alarm carries none since 0.11, so the guard
holds none, and `freshness.v2` 0.4's heartbeat goes on vouching for each
firing alarm while it holds. This text, written against core 0.88,
follows.

**Changed, no rule.**
- **§2.7, "Stale is not resolved":** a stale alarm's causes are the
  owner hung or its writer closed. A clock ahead is no longer one.
- **§5's last row** finds the owner that broke §2.7's confirmation, no
  longer one whose clock is ahead.
- **"Which cause"** drops the clock ahead, and `health.v1`'s status goes
  stale with the alarm when the owner stops.

**Deliberately not changed.** No MUST, fixture, scenario or contract.
The runtime refuses no alarm while the guard holds, unless the owner's
session stamps every put (core §8.2).

## 0.11 — 2026-11-01: each firing alarm confirmed by `freshness.v2`'s heartbeat, and §2.15's window read over it (#978)

Epic #975 makes the wire bandwidth-first. Under `freshness.v1` an owner
re-put each firing alarm, unchanged, every 450 s: 121 KB a day on W2
(#989). `freshness.v2`, text 0.1 (#978's F3), confirms a state member by
a heartbeat per interface instead, which vouches for it by a bit. This
text, #978's F4, moves `alarms.v1` onto it.

**The contract: revision 1.1,** `sha256:e2b48d58…`, published in
`../.history/alarms.v1/`. Its `uses` is `freshness.v2`, where 1.0's was
`freshness.v1`: a review (core §9.8, `uses_changed`), no resource
changed. Revision 1.0 stays defined, and its owners re-put.

**Changed: §2.7's "Confirmed every 450 s".**
- **Before:** an owner MUST put each firing alarm whose condition it
  evaluates at least every 450 s, a transition, a refresh, or a re-put of
  the document unchanged (`freshness.v1` §2.4).
- **Now:** it MUST confirm each such alarm that often. A transition or a
  refresh does, and so does its heartbeat, by the alarm's bit
  (`freshness.v2` §2.4). It never puts the document again unchanged to
  confirm it. `[Sc: §2]`
- **"Only while it still evaluates it"** clears the alarm's bit, where it
  turned the re-puts off. A resolved alarm's bit is clear from its
  resolved put.
- **§2.5:** the confirm row is the heartbeat's bit, no put, and a
  duplicate observation puts nothing while the heartbeat goes on
  confirming. `observed_at_ms` still moves only on a refresh.

**Changed: §2.15's `window`, a reader's rule.** "The owner puts every
firing alarm at least every 450 s, so a lossless window longer than the
horizon has heard each one" is false of a `freshness.v2` owner, which
puts none again.
- **Now:** for an owner whose revision uses `freshness.v2`, as its
  descriptor names it, `window` also needs the latest heartbeat covering
  its alarms heard in the window to be in step with the reader's view:
  its section's digest and live count the view's (`freshness.v2` §2.5).
  Its heartbeat's digest covers every live alarm, so one in step says the
  reader holds each one. `[F: conclusions.json]`
- **The order** gains step 7: a window out of step, or one that heard no
  heartbeat, is **unobservable**, `window_unconfirmed`. `window` is step 8.
- **A `freshness.v1` owner's window** reads as before.
- **`conclusions.json`** gains four cases, `in_step` on a window: in
  step, out of step, none heard, and a short window out of step, which
  `window_short` answers first. Its earlier cases, with no `in_step`, are
  a `freshness.v1` owner's, read as before.

**Changed: §2.14 step 5, whose stamp is attributed.** `previous_instance`
compares a put's stamp with the descriptor's `meta.zid`. Under
`freshness.v2` an alarm's put carries no Zenoh timestamp of its owner's
(core §4.3's table), so a subscription's delivery arrives under a
router's stamp, or none. Read as before, every live alarm behind a router
with timestamping on would read `previous_instance`.
- **Now:** only a stamp its owner set is attributed. A subscription's
  delivery of a `freshness.v2` owner's alarm is unattributable, and the
  reader goes on to step 6. A GET's reply carries the alarm's last
  confirmation, which its owner stamps, and is read as before.
- **What it costs.** A subscriber no longer tells an earlier instance's
  last put by its stamp. An alarm the new instance did not put again is
  left out of the GET that establishes its owner's alarms, and reads
  `not_held` (step 5), or goes stale.

**Restated over the heartbeat, no rule changed.** §1, §2.11, §2.14, §3,
§5 and Appendix A name `freshness.v2`. The cost in §2.7 is one heartbeat
per owner every 450 s, about 45 B with 256 alarms firing, where re-puts
cost one put every 1.8 s. §2.11's later minor that exposes the resource
lets its owner's heartbeat cross with it (`link.v1` §2.9).

**`scenarios.md`.** S hears the heartbeat key too. §2's step 3 waits
905 s, past the horizon, and S judges A firing with no re-put. §6 stops
vouching for A (`set_confirming`, A's bit cleared). §10's step 2 is
established by a window whose heartbeat is in step. The default run's
copy with `freshness.ttl_s = 4` heartbeats every 1.9 s.

**Written against core 0.82,** where it said 0.34: the heartbeat is core
0.82's §7.5 form 6. The index's row follows.

**Deliberately not changed.**
- **The horizon:** 900 s. **§2.14's steps** and every reason of a key's
  reading.
- **§2.9's puts at a restart or a re-mint:** each alarm kept is still put
  again from the new instance, so its replies carry the new instance's
  stamps.
- **A re-read.** A reader that follows heartbeats re-reads an owner's
  alarms after two out of step (`freshness.v2` §2.5), and the GET that
  answers them establishes them by `answered`. No rule here adds one.

## 0.10 — 2026-10-30: editorial: round 87's F-337 and F-338, no rule changed (#935)

zk2py round 87 (PR #961) read 0.9 cold, beside `telemetry.v1` 0.6 and
`desired.v1` 0.9. It found that 0.9 changed no rule but §2.15's watch,
which 0.8 already held, and filed two findings against this text, F-337
and F-338, both hard to read. This is #935's fifth part. Each rewrite is
the finding's, and keeps its keyword, condition, scope and evidence.

**Editorial: round 87's hard-to-read findings.**
- **F-337, §2.14 step 4, "The establishing GET heals the keys it leaves
  out".** "Otherwise" named no condition: it stood for 0.8's "Before
  0.5", which 0.9 took out. And "as before" pointed at nothing in
  particular. The sentence now opens "Without this rule, a key whose
  resolve and delete a loss took would read `incomplete` …". The last
  sentence is two: a key something of which arrived after that GET was
  asked is not left out. "A GET that answers it heals it, as step 4's
  first sentence says."
- **F-338, §2.16, "A key's first answer".** "Neither splits by its
  reason" read as "neither yes nor no", right after them. It is now "An
  answer of neither, unobservable or not asked, splits by its reason, in
  two closed lists". "Neither" is the third answer that "What is a
  change to report" names.

**How "no rule changed" was checked**, as for 0.9, with the tool of
#935's third part. This text's 36 keyword sentences are unchanged, and
the scenarios are. Of every sentence and table row, 421 of 425 are
unchanged. The others are the header and the three sentences above, one
of them split in two, each read beside its old text. No fixture moved.

**The figures.** This text's mean went from 18.07 words to 18.06, with
no sentence over 50 words and no tag. `spec/.prose-baseline.json` is
lowered to it.

**Deliberately not changed.**
- **No rule**, and no section number, label or anchor.
- **Written against core 0.34**, still, and the header's `freshness.v1`
  text 0.3.

## 0.9 — 2026-10-30: the watch after a window under a version of its own, and editorial: inline history taken out of the rules and long sentences split (#935)

The rules carried their own history, as the core's did before core 0.60
(#935, epic #921 Track B). A rule named the version that made it and the
finding that caused it, as in "(0.3, 0.5)" or "(0.5, F-135)". This
changelog and the core's already hold that history. So the text now
states each rule and cites its evidence, and nothing else. This is
#935's fourth part, beside `telemetry.v1` and `desired.v1`.

**The watch after a window, now under a version of its own** (§2.15;
F-326).
- **What changed under 0.8.** §2.15's span said that the owner is
  watched "one lease and the reply timeout past the end". Since the entry
  "0.8, read against observer.md 0.6" below, it says that the owner is
  watched as observer §5.2 says. That is the longer of one lease and the
  routers' `wait_before_close`, plus the reply timeout. The scenarios'
  §10 step 2 cites observer §5.2 the same way.
- **Why a version now.** Beside a `wait_before_close` longer than the
  lease, two readers of 0.8 end their windows at different instants: one
  of 0.8 as first published, and one of 0.8 as it read after that entry.
  A reader holding "0.8" could not tell which §2.15 it held. zk2py round
  86 found it (F-326). So this version is the one that holds the change.
- **Not changed.** The rule is still observer §5.2's, and §2.15 cites
  it. Under zenoh's defaults, a 10 s lease against a 5 s
  `wait_before_close`, the length is the one 0.8 first gave. No fixture
  moved.

**Editorial: inline history taken out of the rules, no rule changed.**
- **This text's versions,** "(0.2)" to "(0.8)". Most opened a run-in
  label, which now stands alone:
  - §2.4's "Strict JSON first" and "Whitespace", §2.5's "A duplicate
    observation", §2.6's absent `category` and §2.7's evaluation that
    finds the condition again;
  - §2.9's "How "before its token" is observed", "The work's order" and
    "What the record holds";
  - §2.14 step 4's heal and "The establishing GET heals the keys it
    leaves out", and step 5's "(0.3, 0.5)" and foreign stamp;
  - §2.15's "The window", a GET's date, "Its span", "A gap in the
    owner's presence", "The order", "The owners in scope", "Whole", a
    presence read's date, "An archive's read plays no part in it", step
    3's "(above, 0.5)" and the count of owners asked;
  - §2.16's opening, its two "(0.6)", its "(0.7)" and the "(…; 0.8)"
    after `silent`.
- **The core's versions.** "(core §2.7, 0.25)" in §2.15 cites the
  section alone, and its "Lost no delivery" loses "(0.27)". §1's
  "(§4, core 0.34)" is "(§4)", and §4's "None, published (core 0.34)" is
  "None, published".
- **Issues.** "(#622)" is gone from §3, and "(#800, AD)" and "(#800, AC)"
  from Appendix B's zenwatch row.
- **History told as text.** §2.14 step 4's "Before 0.5, a key … read
  `incomplete`" now says what would happen otherwise. Such a key "would
  read `incomplete` for as long as the reader held it", and the reason
  is a sentence of its own.
- **The scenarios.** The opening names the reference's tests without
  "#800, AB" and "#800, AC". The conventions lose "(0.2)", "(0.3)" and
  "(0.3, F-133)". §5's Expected 3 loses "(0.5, F-135)" and two "0.2",
  §8's Expected 3 a "0.2" and a "(0.3)", and §10's step 2 a "0.3".

**The long sentences, split.** The six over 50 words in this text:
- **§2.9, "Why not resolve them",** is two sentences of reason, then
  v1's ground. That opens "Under v1" now, so it reads as a sentence of
  its own.
- **§2.14 step 5, `not_held`,** is the rule, then what "left the key
  out" means.
- **§2.15, "Established",** is the two ways, then the three things both
  need as a list, then "And either:" over `answered` and `window`.
- **§2.16, "The answer after the change",** is two sentences: a raise
  that is no firing to report, and a resolve that is no resolve to
  report.
- **§2.16, "A loss is the reader's",** is the rule, then the alarm
  firing before the loss and after it.
- **§2.16, "The reader's own sight",** says first that it is no answer
  to report. Its reasons follow as a list, `freshness.v1`'s five as
  items of their own.

The scenarios' one, the conventions' owner example, is two sentences:
the owner a black-box runner drives, and its agreed interface.

**Nothing moved to an appendix.** No rule held a measurement.

**How "no rule changed" was checked**, as for core 0.60 and 0.61,
against 0.8 as it read after observer 0.6.
- **The method.** Every sentence holding MUST, MUST NOT, SHOULD, SHOULD
  NOT, MAY, REQUIRED or RECOMMENDED was extracted before and after. Each
  was keyed by section, and the two sets diffed. The scenarios' Expected
  lines were diffed too, keyword or not.
- **This text.** Both sets hold 36, and all 36 are unchanged: every tag
  sat in a sentence with no keyword, or in a run-in label.
- **The scenarios.** Both hold 54 keyword sentences and Expected lines.
  49 are unchanged, and five lost a tag only.
- **The rest.** Every other sentence and table row was diffed too, and
  each rewrite read beside its old text. None moves a condition, an
  object or a scope. No fixture moved.

**The figures.**
- **This text:** tags from 36 to none, sentences over 50 words from 6 to
  none, and a mean from 19.33 words to 18.07.
- **`scenarios.md`:** tags from 6 to none, sentences over 50 words from
  1 to none, and a mean from 13.08 to 12.87.

`spec/.prose-baseline.json` is lowered to them.

**Deliberately not changed.**
- **No rule but §2.15's, which 0.8 already held,** and no section
  number, label or anchor.
- **Appendix A**, which is history: its "(core 0.34)", "(ZenSight
  #882)" and "(#1081)" stay.
- **Written against core 0.34**, still, and the header's `freshness.v1`
  text 0.3.
- **This changelog's earlier entries**, the two 0.8 entries among them.

## 0.8, read against observer.md 0.6 (2026-10-30, #935): the watch after a window

zk2py round 85 found observer §5.2's watch after a window ambiguous
(F-320). It did not say how long a `wait_before_close` longer than the
lease makes it. Observer 0.6 settles it: the longer of one lease and the
routers' `wait_before_close`, plus the reply timeout. A router that
waits `wait_before_close` before it closes a transport tells the
withdrawal that late.
- **§2.15's span** said the owner is watched "one lease and the reply
  timeout past the end". It now says it is watched as observer §5.2
  says, and spells that length.
- **The scenarios' §10 step 2** said its owners are watched "a lease and
  the reply timeout past it". It now cites observer §5.2.

The text keeps its version, as it did for core 0.38's F-187. The rule is
observer §5.2's, which this text restated. Under zenoh's defaults, a 10 s
lease and a 5 s `wait_before_close`, the length is the same. The
reference's book watches the same (`BookSpec::tail`), and so does
`zenctl alarms --for`. No fixture moved.

## 0.8, read against core 0.38 (2026-10-24, #849): one wording fix

The second implementation read core 0.37 cold (zk2py round 54) and found
§2.7's "with its tokens gone" read as a withdrawal heard live, which core
0.37 §8.1 says is never absence by itself (F-187). §2.7 now says absent as
§2.14 step 1 already did: a complete read without the owner's instance
token. The text keeps its version, as config.v1 0.4 kept its for F-182:
the rule was core 0.37's already, and §2.14's verdict never read otherwise.
No fixture and no model change.

## 0.8, read against core 0.37 (2026-10-24, #839): no change

Core 0.37 (§8.1) says what 0.4 and 0.6 left to it, for every profile's
reader. The text keeps its words and its version: §2.14 step 1's absent
was already "a complete read without its instance token".
- **A read through a session cut off** is not complete, and a reader
  makes none (0.4's and 0.6's "Deliberately not stated"). The reference
  check moved to `zenkey_fleet::bus::presence::cut_off`.
- **A withdrawal heard live** is a reason to read again, never absence (0.4's
  "Absence between reads"). The reference book now reads an owner heard
  withdrawn as presence not read whole (`presence_incomplete`, on §2.16's
  reader's-sight list) until the next presence read, as its notifier
  already took it; the scope's answer and each key's are unchanged
  otherwise.
- **The reader's own subscription** to the owners' instance tokens goes
  on a session of its own, never beside its presence read (core §8.1,
  0.37, #830).

## 0.8 — 2026-10-21: the cold reader's round 43 (#800, AH; #609)

The spec-only implementation read 0.7 cold and ran it live (zk2py round
43): 1867 of 1867 fixture checks, and `scenarios.md` §1 to §10, 80 of 80,
against its own owner and against the Rust owner example, §10's 905 s
window left out as before. It resolved F-140, drove its judge over every
neither the first question can give (twenty: nine on the reader's-sight
list, eleven on the other), and found one that the other list holds
against its own criterion: F-141. A final pass over the whole text left
nothing else to a guess. Written against core 0.34, unchanged.

No model change and no fixture change: `keys.json` (75), `documents.json`
(62), `transitions.json` (27) and `conclusions.json` (107) are unchanged.

**Answered: the finding.**
- **F-141, `silent` on the wrong list** (§2.16, "A key's first answer").
  §2.14 step 6 passes `freshness.v1`'s reasons through, and `silent`
  ("the GET drew no reply for the member") is the first question's answer
  for a held key whose only observation is a GET that drew nothing, its
  owner's alarms not established: a reader that reads by GET alone meets
  it. An empty reply set is no verdict (core O5), and the next read
  settles it, which is the reader's-sight list's own criterion; 0.7 named
  it on neither list, so it fell to "any other reason", and a tool taking
  the MAY reported a key on nothing but its own silence.
  - `silent` is now on the reader's-sight list, which is ten tokens.
  - **The reference changed with it.** zenwatch's `NOT_YET` is the text's
    ten, and its test spells them out. zk2py takes the branch that reports
    no first neither and was unaffected.

**Considered, not changed.**
- **A resolved document's `severity`, `summary` and `category`**
  (§2.5), which zk2py's final pass noted are not fixed by the resolve: no
  reader rule reads them on a resolved document, and both owners keep the
  ones held. Fixing them would constrain owners for no answer's sake.

## 0.7 — 2026-10-20: the cold reader's round 42 (#800, AG; #609)

The spec-only implementation read 0.6 cold and ran it live (zk2py round
42): 1861 of 1861 fixture checks, and `scenarios.md` §1 to §10, 80 of 80,
against its own owner and against the Rust owner example, §10's 905 s
window left out as before. It resolved F-138 and F-139, both as it had
read them, and found two bugs of its own against 0.6's new rules (its
reporter compared an answer with the last answer recorded, not the last
report; it decided a presence read whole when the read returned, not
when the question was asked). It filed one finding, F-140, and named no
guess. Written against core 0.34, unchanged.

No model change and no fixture change: `keys.json` (75), `documents.json`
(62), `transitions.json` (27) and `conclusions.json` (107) are unchanged.

**Answered: the finding.**
- **F-140, a key's first answer leaves five reasons unclassified**
  (§2.16). 0.6 split a first answer of neither into a cause of the key's
  own, which MAY be reported, and the reader's own sight, which is no
  answer to report, each by examples. The first question can also answer
  `face_closed`, `nothing_crossed`, `no_stamp`, `clock_disagrees` and
  `not_a_horizon`, on neither list, so two tools that take the MAY could
  report different keys. zk2py takes the other branch, reporting no first
  neither, and guessed nothing.
  - Both lists are now closed, by token. **The reader's own sight** is
    what time or the next read settles: `incomplete`,
    `presence_incomplete`, `no_descriptor`, `not_read`, `nothing_crossed`,
    and `freshness.v1`'s `clock_untrusted`, `listened_too_short`,
    `near_horizon` and `no_observation`. **Any other reason** says
    something of the alarm, its owner or the deployment that time does not
    settle, and MAY be reported.
  - `nothing_crossed` is the reader's sight: across a face that lets the
    reader reach the alarms, nothing of the key has crossed yet, which is
    `not_read` across a face. `face_closed` is not: the deployment keeps
    the reader from the alarms, and no read settles that. `no_stamp`,
    `clock_disagrees` and `not_a_horizon` are the owner's and the
    contract's: a put without a stamp, a stamp ahead of the reader's clock
    beyond δ, a `ttl_s` that is no horizon.
  - **The reference changed for one.** zenwatch's `alerts` held a key at
    its last word on its own sight (`NOT_YET`), a list of eight, and read
    `nothing_crossed` as the key's: a first `nothing_crossed` across a
    face was reported unobservable, and one after a report moved it.
    `NOT_YET` is now the text's nine, and its test pins the other list's
    five as the key's.

**Deliberately not stated.**
- **Which branch of the MAY.** Reporting a first neither of the key's own
  tells the operator of a stale or undecodable alarm the notifier found at
  its first look; not reporting it keeps a notifier to what is firing. The
  reference reports it, zk2py does not, and both are right.

## 0.6 — 2026-10-20: the cold reader's round 41 (#800, AF; #609)

The spec-only implementation read 0.4 and 0.5 cold and ran them live
(zk2py round 41): 1844 of 1844 fixture checks, and `scenarios.md` §1 to
§10, 80 of 80, against its own owner and against the Rust owner example,
§10's 905 s window left out as before. It resolved F-135 to F-137, filed
two findings, F-138 and F-139, and named three guesses. Each finding is
answered, and two of the guesses are stated; the reference's notifier
already behaved as each answer says, and its reader is brought to one.
Written against core 0.34, unchanged.

No model change. `conclusions.json`'s description changes and its 107
cases do not; `keys.json` (75), `documents.json` (62) and
`transitions.json` (27) are unchanged.

**Answered: the two findings.**
- **F-138, `left_out` and `scope_whole` undescribed**
  (`conformance/conclusions.json`, core Appendix E). 0.5 added both
  inputs and left the file's description 0.3's. And the fixture's
  `left_out` is wider than §2.14 step 5's term: two cases set it for an
  owner whose alarms are not established (`held_whole: false`) and expect
  `incomplete`, which an implementation reading it as "the establishing
  GET left the key out" would answer `not_held`.
  - The description now states both. `left_out`: the reader's latest GET
    of the owner answered the key with neither a value nor a `reply_del`,
    and nothing of the key arrived after it was asked; step 5's key left
    out, healing step 4's loss for it, only with `held_whole`, and
    without it no answer moves (core O5). `scope_whole`: whether the reads
    that found the owners in scope are whole (§2.15).
  - The cases stand as written. zk2py's reading stands: it gated
    `left_out` on `held_whole` from the cases' notes.
- **F-139, "reports each key again" after a loss** (§2.16). 0.4's
  bullet could be read as re-reporting every key once the loss heals, one
  more page per firing alarm, or as resuming each key against its last
  report; 0.4's CHANGELOG said the latter ("each key keeps its last
  report"), the text did not.
  - The bullet now says it: each key keeps its last report through the
    loss, and, as the healing GET answers it or, establishing its owner's
    alarms, leaves it out, its answer is a change to report only if it
    moved from that report. An alarm firing before the loss and after it,
    at one severity, is not reported again. A tool that took the other
    branch of the MAY, each key reported unobservable, reports each key
    the healing GET moves from neither, as any change.
  - The reference notifier did so (zenwatch's `alerts`: a key's word is
    kept through a loss, and a notice is made only when the healing GET
    moves it). zk2py's reading stands.

**Answered: the round's guesses.**
- **"Lost none of their moves since"** (§2.15, "Whole"). zk2py counted a
  loss from the instant the presence read began. §2.15 now dates a
  presence read as a GET is dated, by the instant it was asked: a loss
  heard at or after that counts against it, wherever its replies arrive,
  since the token a loss took may have appeared after the read was
  answered. zk2py's reading stands.
  - **The reference did not.** Its book folds a presence read when the
    refresh ends, and a notifier drains its subscription beside the
    refresh, so a loss folded while the refresh ran came first, and the
    read, folded after, read whole. One-shot tools, which drain nothing
    while they read, were not affected. The book now dates the read by its
    ask (`AlarmBook::presence_read`'s `at`) and leaves it not whole when a
    loss it holds is at or after it, as a GET heals a loss only when asked
    after it.
- **A key's first answer** (§2.16). zk2py recorded a key first read at no
  or neither after the first reading, and reported neither. The text now
  says a key's first answer, at the first reading or after it, moves from
  no report: yes is reported (the SHOULD above); no is not, since there is
  no report for it to clear; neither MAY be when its cause is the key's
  own (stale, undecodable, not asked), and is not when only the reader's
  own sight makes it so, as a raise the reader cannot yet judge is not
  (0.4): time or the next read settles it. zk2py's reading is one of the
  two the MAY allows. The reference notifier reports a first neither of
  the key's own and holds one of its own sight until it settles.

**Deliberately not stated.**
- **A read through a session cut off from every router and peer**, which
  zk2py does not guard against, stays 0.4's: core §2.7's and §8.1's for
  every reader, not this text's.

## 0.5 — 2026-10-20: the cold reader's round 40 (#800, AE; #609)

The spec-only implementation read 0.3 and ran it live (zk2py round 40):
1757 of 1757 fixture checks, and `scenarios.md` §1 to §10, 74 of 74,
against its own owner and against the Rust owner example. It filed three
findings, F-135 to F-137, and named four guesses; 0.4 changed none of
the text they cite. Each finding is answered in the text, and the reference — `zenkey_model::alarms`'s
judges, the fleet's reader, zenctl's `alarms` and the runtime's §5 test —
is brought to it. Written against core 0.34, unchanged.

The model changes: `Reading` gains `left_out`, and `any_firing` the
scope's reads (`ScopeRead`), with a reason of its own, `scope_incomplete`.
`conclusions.json` gains the two inputs in every case it reads them in,
`left_out` true only where a case's facts already said so (a key the
establishing GET drew nothing for, and none held), and twelve cases
written by hand, which pass as written: it is now 107 cases.
`keys.json` (75), `documents.json` (62) and `transitions.json` (27) are
unchanged.

**Answered: the three findings.**
- **F-135, "before the new instance token", observed at S**
  (`scenarios.md` §5, §2.9). 0.3's expected 3 judged the SHOULD by the
  order of S's deliveries against the token's arrival. A put and a
  liveliness token are two messages, on two subscriptions, and nothing
  keeps an order between them at S: zk2py measured the token first in 2
  of 7 runs, by 0.04 ms, of an owner that puts before its token by
  construction, and the reference's test bounded the inversion with the
  scenarios' 200 ms jitter.
  - §5 now observes it as core §8.2, `presence.md` §1 and `health.v1`'s
    §1 do: G GETs the moment S sees the new instance token. Its reply
    holds A, *t₀* kept, and B, unchanged, each under the new instance's
    stamp id, and a `reply_del` of R's key and of P's, stamped by it. S's
    receipts are listed without an order against the token.
  - The GET is a step, before the owner's first evaluation, so B is still
    firing when it is asked, as `health.v1` §1 puts T's GETs in its steps.
  - §2.9 says how "before its token" is observed, for a restart and a
    re-mint alike.
  - The reference's §5 test GETs at the token, polled every millisecond,
    and so does its re-mint test, whose reply carries the re-put's stamp,
    later than the raise's, the session's zid kept. Their arrival-order
    bound is gone. zk2py's reading stands; it checked its §5 so already.
- **F-136, a key whose resolve and delete a loss took never reads no**
  (§2.14 steps 4 and 5). Step 4 answers before step 5. A reader that lost
  A's resolve and delete re-seeds past the tombstone window: its GET, which
  establishes the owner's alarms by answering B, draws nothing for A, and
  nothing of A arrives again. Step 4 then read A `incomplete` for as long
  as the reader held it, since no GET would ever answer A again, and "is
  anything firing?" over that owner could never read no. 0.3's step 5
  sentence described exactly that key, and was never reached.
  - Step 4 now holds only while no GET has answered the key since the
    loss, **nor has the GET that established its owner's alarms left it
    out**: answered it with neither a value nor a `reply_del`, nothing of
    the key arriving after that GET was asked. Step 5 then reads it
    `not_held`.
  - Why the establishing GET may heal what an empty reply set may not. It
    was asked after the loss: after a loss a window runs from the first
    complete GET that followed it, and one that lost a delivery
    establishes nothing (§2.15). The owner answered it with every live key
    (core S2), and the window has heard everything since. A GET that did
    not establish the owner's alarms, or one asked before the loss, heals
    nothing, as before (core O5).
  - Step 5's left-out key is defined there once, for both steps, and
    "the GET that established its owner's alarms" now says either way
    (`answered` or `window`): 0.3's "a complete GET its owner answered"
    read as if an owner known whole by its window, whose GET answered
    nothing, left out no key.
  - The model's `Reading::left_out` carries it, and the judge applies both
    steps from it: 0.3's step 5 rule was the reader's (the fleet dropped
    the sample before judging), and now a fixture pins it.
  - `conclusions.json`, six `reading` cases: the establishing GET after
    the loss heals (no, `not_held`); a GET after the loss that did not
    establish, and one asked before the loss, do not (`incomplete`); 0.3's
    rule without a loss, for a subscriber and for a GET reader with no
    subscription; and a put heard after the establishing GET, which is not
    left out (`incomplete`).
  - zk2py's reading changes: it read the text as written, step 4 first.
- **F-137, the second question over a scope whose read was not whole**
  (§2.15). The scope was whatever the reads that found owners returned,
  and §2.15 said nothing of a read that fell short: an owner it missed was
  in no step, so the steps answered no over the owners found, though the
  one missed might fire — core O5's no from silence.
  - "The owners in scope" now says when the reads that found them are
    **whole**: the reader's latest presence read of them ran to its final
    reply and, for a reader that follows instance tokens since, it lost
    none of their moves; across a face, the deployment's word. The
    second question gains a step after `owner_unobservable`: reads not
    whole, **unobservable**, `scope_incomplete`. §5's table says it.
  - **A reason of its own**, not `owner_unobservable` with an owner
    added, as zk2py did. `owner_unobservable` names owners in scope, each
    with §2.15's reason on its row, and each owner is counted by its
    verdict. An owner a read missed has no row, no reason, and no verdict:
    counting it would make the counts something other than owners asked.
    And the cure differs: an owner's window waits, a scope's read is made
    again.
  - **After the owners' own reasons and before an alarm's.** The owners
    a reader found say why first, as each is counted; then the owners it
    may have missed; then an established owner's alarm. Before
    `no_owner`, so a read that found nobody is never "not asked".
  - **The presence read, not the archive's.** zk2py's three ways a read
    falls short were a presence read possibly incomplete, an archive's GET
    short of its final reply, and an archive key that does not read back.
    Only the first can hide an owner that may fire. An owner that only an
    archive's keys name, and that a complete presence read does not find,
    is absent: not asked, and an absent owner never stops a no (§2.15,
    case "an absent owner is counted apart"). So an archive read short of
    its final reply, or a key that does not read back, leaves short only
    the owners a tool counts not asked, and the tool says so. §2.15 says
    this beside "whole". zk2py's reading changes for the archive's two;
    its scope answers unobservable where the text answers no.
  - `conclusions.json`, six `any_firing` cases, each with `scope_whole`:
    not whole over a quiet established owner, over no owner, and over an
    absent one (`scope_incomplete`, never no or not asked); with an alarm
    firing (yes); with an owner unobservable (`owner_unobservable` first);
    before an established owner's alarm unobservable.

**Answered: the round's guesses.**
- **"From that GET"** (§2.15). zk2py dated a GET by the instant it was
  asked, as step 5 dates one. §2.15 now says so, its replies included: a
  GET asked before a loss heals nothing of it, wherever its replies
  arrive. zk2py's reading stands. The reference dated a reply by its
  arrival for the key it answered, so a GET asked before a loss and
  answered after it healed its keys; it now dates each by its GET's ask.
- **A held delete** (§2.14 step 5). zk2py made a held delete none, so
  `not_held`. Step 5 now says "a sample the reader holds, a delete
  included": both are no, and both `not_firing` for the last question.
  zk2py's reading stands.

**What the reference changed.**
- `zenkey_model::alarms`: `Reading::left_out`, steps 4 and 5 read from
  it; `ScopeRead` and `Reason::ScopeIncomplete`.
- `zenkey_fleet`'s book: it keeps the latest GET's answered keys and each
  key's last arrival, and hands the judge `left_out`. A key the
  establishing GET left out loses its sample at the next sweep, for an
  owner established either way; before, the book dropped it at the GET's
  end for any owner that answered a key, established or not, and never
  for one established by its window. `scope_read()` feeds `any_firing`,
  and zenctl's report says which read fell short.
- `zenkey_fleet`'s reader: a receive path that could not be watched is a
  loss at the refresh's start, before its reads. It was folded after the
  GET, so that GET, asked before it, never healed it, though 0.3 says a
  path not watched is "a loss at every re-read", healed by the GET after
  it.

**Deliberately not stated.**
- **A key the establishing GET left out that a delivery since shows.**
  Not left out, so step 4 holds it until a GET answers it, as 0.3 kept "a
  delivery after a loss does not heal it". With the owner's alarms
  established such a delivery is newer than the owner's answer, and the
  window has lost nothing since, so it could heal too. The reference
  keeps the narrower rule: it never answers wrong, a live reader's next
  re-read answers the key, and the left-out key, the one no GET would ever
  answer, is the finding's.
- **A run's verdict over a read it could not make.** zenctl's `alarms`
  exits 2 when an archive could not be read (its exit contract: a read it
  was asked to make failed), though §2.15's answer, which its report
  carries, is no. That is the tool's, not this text's.
- **Which archive** a one-shot tool reads (zk2py's guess). Core §4.4's
  archive is a service implementing `archive.v1`; the reference asks every
  one presence shows, and a deployment may name one. Neither is this
  text's.
- **The horizon a reader judges at** stays as 0.3 left it.

## 0.4 — 2026-10-20: what the notifier settled (#800, AD)

0.3 left one surface unnamed on purpose: "No surface for transitions …
zenwatch's `alerts` is #800's AD; nothing here names its notifications."
The reference notifier now reads the profile live: zenwatch's `alerts`,
one state per alarm key, through `zenkey_fleet`'s reader (`AlarmFeed`), and
its `alert-firing`, the watchdog's. Building it settled what a tool that
reports each change must preserve, stated in a new §2.16. Written against
core 0.34, unchanged.

No model change, and no fixture changes: §2.16 reports what §2.6 and
§2.14 already compute, which `transitions.json` (27) and
`conclusions.json` (95) pin; `keys.json` (75) and `documents.json` (62) are
unchanged.

**Stated: what the notifier settled** (§2.16).
- **The answer after the change, never the name alone.** §2.6 names what a
  sample did; whether the alarm fires now is §2.14's. A notifier that
  paged on §2.6's `raised` alone would page for an earlier instance's put,
  for a key it cannot yet judge, and for a raise heard after a loss; one
  that resolved on `resolved` alone would resolve from a reading a loss
  made unobservable. The reference reports the answer after each change,
  and only a move of it: firing on yes, resolved on no, unobservable on the
  rest, never ok.
- **What moves a report:** the answer, and while yes the severity, either
  way (§2.5's escalate). A refresh and a confirmation are not transitions
  (§0); nor, to a tool that already reported the alarm firing at its
  severity, is a raise whose `timestamp` moved without a resolve heard.
- **A loss, once.** A loss makes every key unobservable at once. Reported
  per key, one reader's dropped buffer pages once per firing alarm, then
  again as each heals. The reference reports it once, on the rule's
  observer, and each key keeps its last report until the GET that heals
  the loss answers it, as the presence rules keep an address through a
  presence loss. That is a MAY: a tool that reports each key unobservable
  is not wrong.
- **An alarm firing at the first reading is reported** (a SHOULD). The
  presence rules assume an address already down at their first look,
  since nothing can be gone that was never seen held; an alarm needs no
  such premise, it is its owner's own word, and a notifier started at hour
  three of an outage must say so. v1's seeded watch did; its state file
  makes it a duplicate after a restart.

**Deliberately not stated.**
- **Absence between reads.** §2.14 step 1's absent is "a complete read
  without its instance token". A reader that follows instance tokens live
  hears every owner's token withdrawn at once when its router restarts:
  the reference's book reads that absent at once, as presence's word (core
  §8.1), and its notifier takes absence from its next complete presence
  read instead, so a router's restart is one observer's loss and not a
  last-known per alarm. Which a live withdrawal is, is core §8.1's to say
  for every profile's reader, not this text's.
- **A read through a session cut off.** A client that has lost its
  router has every read answered at once, complete and empty, though
  nothing was asked of anyone: every owner reads absent, and the GET heals
  a loss nobody answered. The reference's reader makes no read through a
  session that reaches no router and no peer
  (`zenkey_fleet::bus::alarms::cut_off`). That a read so made is not
  complete is core §2.7's and §8.1's, for every reader; this text names no
  transport.
- **The scope's answer after a resolve.** An owner established
  `answered` by a GET that answered a key reads, once that key's resolve
  is heard and its next GET draws nothing, unobservable (`no_member`)
  until a window longer than 900 s: "is anything firing?" goes no, then
  unobservable, after a resolve, and the reference's `alert-firing`
  reports both. Kept as written: an empty reply set is no verdict (core
  O5). Per key, a delete stays no.
- **The notifications themselves** — their kinds, identities and payload —
  are the tool's.

## 0.3 — 2026-10-20: the cold reader's round 39, and what the tools settled (#800, AC; #609)

Two readings of 0.2 met here. The spec-only implementation ran it (zk2py
round 39): 1734 of 1734 fixture checks, `scenarios.md` §1 to §10 against
its own owner and against the Rust owner example as a black box, 65 of 65
each. It filed two findings, F-133 and F-134, and named two guesses. The
reference tools (#800's AC) read the profile across a deployment:
`zenkey_fleet`'s alarms reader (`bus::alarms`, `model::alarms`), `zenctl
alarms`, the watchdog's `alert-firing`, the doctor's `alarm-key` and
`alarm-stale`, and `check conform`'s `alarm-key` and `alarm-document`; they
run `scenarios.md` §8 to §10. Building them found four more places where
0.2 left a reader to infer. Written against core 0.34, unchanged.

No model change, and no case that existed before changes: the new cases
were written by hand and pass as written. The evidence is now
`documents.json`, 62 cases; `keys.json` 75, `transitions.json` 27 and
`conclusions.json` 95 are unchanged.

**Answered: the two findings.**
- **F-133, the owner example's interface** (not the spec). `owner --help`
  printed one usage line, and a runner found the command word `alarm` by
  trying words. It now prints the interface a live runner drives, and
  exits 0: the options, what standard output carries, each command word,
  and the `alarms.v1` surface whole — `--alarms` and its options, each
  `alarm` command, the condition's JSON (`{"rule", "severity", "summary",
  "labels"?, "category"?}`, the rest of the line as written), every answer
  line, the record file's format (`{"profile": "alarms.v1", "alarms":
  {<alert key>: <document>}}`), and that an `alarms.v1` contract file of
  another revision, a copy of the standard one with a short horizon, is
  implemented on that revision. No answer's format changed.
  `scenarios.md`'s conventions now name `owner --help` as the agreed
  interface, and `zenkey/tests/owner_example.rs` pins what it names.
- **F-134, "nothing after its value"** (§2.4). RFC 8259 writes a JSON text
  as `ws value ws`, and 0.2 read literally refused a trailing newline. The
  reference reads what `serde_json` reads, which is RFC 8259's: its strict
  parser (`zenkey_model::strict::parse_json`) skips `ws` before the value
  and ends with `serde_json`'s check that only `ws` remains — space,
  horizontal tab, line feed and carriage return — measured on the four
  cases below. zk2py's reading stands.
  - §2.4 now says "nothing after its value but whitespace", and that
    whitespace is RFC 8259's `ws`, before the value and after it; any other
    character after it, a form feed or a no-break space included, is text
    after the value.
  - `documents.json`: four cases given as their `text`. A trailing newline
    reads, and so does every `ws` character on both sides; a form feed
    after the value, and a no-break space, are `json`.

**Answered: the round's other guesses.**
- **Where a window starts** (§2.15). 0.2's window "runs from its
  declaration", where core §2.7, which §2.15 cites for lossless and
  presence, counts a window's span from its declaration plus the reply
  timeout. zk2py counted from the declaration. §2.15 now counts as core
  §2.7 does, from the declaration plus the reply timeout (or from the
  re-seed after a loss), to the window's end, the owner watched one lease
  and the reply timeout past it; a reader judging at an instant ends its
  window that long before it. The reference's one-shot reader listens the
  window asked (`zenctl alarms --for`), then watches its owners a lease and
  the timeout more, so §10's 905 s counts 904 s over 900. zk2py's reading
  changes, by the reply timeout, which only the margin feels.
- **§10 is slow too** (scenarios conventions). Its step 2 listens 905 s. The
  conventions now name it beside §2 and §6, and the reference's default run
  takes §10's steps 1 and 3, step 2 in the slow tier.

**Stated: what the tools settled.** Each is the reference's reading, the
reasons below.
- **A gap in the owner's presence breaks the window** (§2.15). Core §2.7
  makes a window over which an owner left, joined or re-minted
  incomplete, and 0.2 said only how a window recovers from a loss. A
  reader that listens for hours would then never know an owner whole by
  its window after one restart. A gap now breaks the window as a loss
  does, and the window runs again from the first complete GET after it:
  the new instance puts every alarm it keeps again before it answers a GET
  (§2.9), so that GET is of the instance the window then listens to.
  Until one, the owner was not present throughout (`owner_gap`).
- **A key its owner's answer leaves out holds nothing** (§2.14 step 5). A
  reader that holds a sample of a key, and whose complete GET the owner
  answered without the key — the GET that established the owner's alarms
  — with nothing of the key since that GET was asked, reads the key as
  holding none: the owner answers every live key (core S2), so its delete
  went past the tombstone window unheard. With the owner's alarms
  established, that is **no**, `not_held`. Without it, a reader started
  before a resolve it did not hear would hold an alarm firing until it went
  stale.
- **A reader's stall is a loss** (§2.15). "Lost no delivery" is core
  §2.7's (0.27): the reader's own queue lost nothing, and its receive path
  never stalled past the bound. The reference watches its path as `check
  conform` does (`bus::stall`), and reads a stall, or a transport of its
  session closing, as a loss at the instant it sees it, healed as one by a
  GET after it. A path it could not watch is a loss at every re-read.
- **How a one-shot tool knows of an owner** (§2.15, `scenarios.md` §8).
  0.2's §8 had T know of the absent owner "from its step 1". A tool whose
  readings end with its process — `zenctl alarms`, a new process each run
  — knows of it by the archive's keys instead, which §2.15 names. A live
  reader (the watchdog's `alert-firing`, a notifier) keeps every owner it
  found, and the reference's §8 runs both.
- **Where §5's questions surface.** "Is this alarm firing?" and "is
  anything firing?" are `zenctl alarms` (a judgement, exit-coded by the
  second at `--at-least`) and the watchdog's `alert-firing <SEL>
  [info|warning|critical]`, firing on yes, ok on no, unobservable
  otherwise, never ok; "does this key re-derive?" is the doctor's
  `alarm-key`, a mismatch an error and a sanitized key a warning, and
  `check conform`'s `alarm-key`; "is this firing alarm past its horizon?"
  is the doctor's `alarm-stale`, a warning, aged only on the operator's word
  that the clocks agree. `check conform`'s `alarm-document` reads §2.4's
  owner MUSTs.

**Deliberately not stated.**
- **A delivery after a loss does not heal it** (§2.14 step 4). A put of a
  key heard after a loss is newer than anything lost before it, by one
  owner's order on one key. The reference keeps 0.2's step 4 as written:
  only a GET that answers the key heals it, so a key raised after a loss
  reads unobservable until the next re-seed, which a live reader makes at
  its next re-read. The narrower rule would need a reader to show its
  deliveries kept the owner's order across the loss, which nothing on the
  path promises.
- **The horizon a reader judges at.** §2.7 says the contract's, and
  §2.14 and §2.15 say 900 s: the standard contract's, so the two agree.
  The reference's reader judges at 900 s whatever revision an owner
  implements, as `zenkey_model::alarms` fixes it; a later minor that moves
  `freshness.ttl_s` is a review (core §9.8), and would say which.
- **No surface for transitions.** `zenkey_fleet`'s reader hands a notifier
  each key's change, §2.6's transition or the reader's own (`lost`,
  `judged`), with the first question's answer after it. zenwatch's
  `alerts` is #800's AD; nothing here names its notifications.

## 0.2 — 2026-10-20: the cold reader's findings, and what the runtime settled (#800, AB; #609)

Two readings of 0.1 met here. The spec-only implementation read it cold
(zk2py round 38): every fixture passed, 281 checks of `alarms.v1`'s 1715,
and it filed seven findings, F-126 to F-132. The runtime (`zenkey::alarms`,
#800's AB) puts what the text asks of an owner over the standard contract,
embedded, and runs `scenarios.md` §1 to §7 on in-process routers. Building
it found five more places where 0.1 left an owner to infer. Written against
core 0.34, unchanged.

Each answer is stated in the text, and pinned by a fixture case where a
fixture can pin it. One answer adds to the model, F-126's `decode`, and one
changes it, F-130's window across a face. No case that existed before
changes: the new cases were written by hand and pass as written. The
evidence is now `documents.json`, 58 cases, `transitions.json`, 27, and
`conclusions.json`, 95; `keys.json` is unchanged, at 75.

**Answered: the seven findings.**
- **F-126, how a payload's bytes become a document** (§2.4). 0.1 judged a
  JSON value, and left the bytes to the parser, so a duplicate member, a
  non-finite number or a lone surrogate escape read as each parser chose:
  two readers could read two severities from one put, or derive two keys.
  - Now a reader reads a payload as core §3.3's D000 reads a descriptor:
    strict JSON (UTF-8, RFC 8259 with nothing after the value, no
    duplicate member at any depth, every number finite, every string with
    a UTF-8 form). Anything else is undecodable. An owner's MUST to put
    documents of the schema now says "as strict JSON".
  - §2.2's "whose names are distinct" now holds by that rule.
  - The reference had no reading of bytes at all: it read decoded values.
    `zenkey_model::alarms::decode` is now one, through the model's strict
    JSON, as bundles and descriptors are read; a refusal is
    `Invalid::Json`, token `json`. zk2py's reading stands.
  - `documents.json`: nine cases given as their `text`. A duplicate
    severity, a duplicate label name, a duplicate member the schema does
    not name, `NaN`, `Infinity`, a lone surrogate, and text after the
    value are `json`; a document, and a surrogate pair, read.
- **F-127, `labels` absent and `labels: {}`** (§2.6). Equal. Neither has a
  label, both derive one key and say the same, and an owner that omits an
  empty map and one that writes it put the same document: read as
  unequal, a reader would count a refresh no owner made.
  - That is the reference's reading: its document type reads an absent
    `labels` as an empty map. zk2py's reading changes.
  - Any other member absent is equal only to itself absent. An empty
    `category` is a value a tool shows and filters by, so `category: ""`
    is not an absent one, and its change is a refresh.
  - `transitions.json`: three cases, the two orders of `labels` and an
    empty `category`.
- **F-128, what a GET after a loss heals** (§2.14 step 4, §2.15). Reading
  1, the narrower one, the reference's and zk2py's: step 4 holds until a
  GET has answered **this key**, with a value or a `reply_del`. A GET that
  drew nothing for the key, complete or not, heals nothing for it: an
  empty reply set is no verdict (core O5), as §2.15's `no_member` already
  said of a whole owner.
  - §2.15 now says over which span a window is lossless: from its
    declaration, or, after a loss, from the first complete GET that
    followed it, a reader's re-seed (core §4.2). A loss before that GET is
    healed by it, one after it is not, and `window`'s 900 s count over that
    span. The model takes `lossless` and `listened` as given, and its
    `Window` doc says so.
  - `conclusions.json`: the case zk2py named, a loss, a put 10 s old and a
    complete GET that drew nothing for the key: `incomplete`.
- **F-129, an earlier instance told by a stamp's id** (§2.14 step 5). The
  step now compares the id with the present descriptor's `meta.zid` by
  value, and says what each of the three cases reads.
  - **Another session's stamp,** a router's re-stamp or any break of S1,
    reads `previous_instance` too: not asked, shown as last-known. It is
    also core §4.2's foreign stamp, a finding a tool reports apart.
  - **No `meta.zid`:** a stamp is unattributable, never foreign (core
    §3.3), and the reader goes on to step 6.
  - **A re-mint that keeps its session** keeps its zid, and is not told
    apart. §2.9 says so too: the owner still puts every alarm again at a
    re-mint, which keeps its GET answers its own, and the reference's
    re-mint (`Service::new_epoch`) does, before its new descriptor and
    tokens. Core §1.5 already asks a new session, a SHOULD.
  - No fixture: `previous_instance` is the reader's input, as it was.
- **F-130, the owner verdict's reasons, a face, and their order** (§2.15).
  The verdict is now an ordered list, the model's order and zk2py's:
  §2.14's steps 1 and 2 with their reasons (`presence_incomplete`,
  `no_descriptor` and `face_closed` included, which 0.1's fixture had and
  its text did not); the seed (`no_seed`, `seed_incomplete`); the window
  (`window_lost`, then `owner_gap`); `answered`; across a face, an empty
  GET (`across_face`); `no_member` and `window_short`; then `window`.
  - **"Present and listed"** now reads "§2.14's steps 1 and 2 do not
    answer", so an owner across a face that does not close the alarms goes
    on, the deployment's word standing for its descriptor. 0.1's fixture
    already established one by `answered`.
  - **A window across a face** is not asked whether its owner was present
    throughout: presence does not cross. **A change of the model:** it
    read `owner_gap` there, so a reader that said "not known present" made
    every owner across a face with a subscription unobservable, `answered`
    included, which the text and the fixture's `answered` case rule out.
    0.1's across-face case carried `present_throughout: true`, and passes
    either way.
  - `conclusions.json`: six cases. Across a face: `answered` with a window
    not present throughout, an empty GET with such a window, and an empty
    GET with none (`across_face` before `no_member`). And the overlaps: a
    timed-out GET with a lossy window (`seed_incomplete`), a lossy window
    not present throughout (`window_lost`), presence possibly incomplete
    with no GET (`presence_incomplete`).
- **F-131, which owners are in scope** (§2.15). The services a selector
  selects that the reader knows of: those its presence read finds
  (§2.13), and those it knew of before, by an earlier reading of its own
  or an archive's keys (core S6). One known only the second way, which a
  complete presence read does not find, is absent, not asked; a tool says
  which owners it asked and how it knew of each. `scenarios.md` §8 says
  how T knows of `lab/svc`: its own step 1. No model change: `any_firing`
  counts the owners its caller gives.
- **F-132, the third question's reasons** (§5). The row now names
  `no_document` for a delete and `undecodable` for a payload that does not
  read, as `conclusions.json` expected, and the fixture's description
  names them.

**Stated: the round's other guesses,** each the model's reading already.
- At §2.14's step 6, a freshness that `freshness.v1` does not ask
  (observations that contradict the latest sample) reads unobservable,
  with its reason, as an unobservable one does.
- §5's last question reads a put that does not read as `undecodable`,
  whatever its freshness.
- `scenarios.md` §5 spells out the readings §2.6 decides: R's and P's
  deletes read retired, since S held neither, and B's unchanged re-put
  reads confirmed, before its resolved and retired.

**Stated: what the runtime settled.**
- **A duplicate observation is no act** (§2.5). The condition found again
  at the severity and with the content held: the owner puts nothing, or
  the same document, which confirms it. `scenarios.md` §1 already expected
  either; §2.5's table had no row for it. The reference puts nothing.
- **An evaluation confirms again** (§2.7). An owner that stopped
  confirming an alarm it no longer evaluated, and evaluates it again,
  confirms it again. The reference turns an alarm's confirmation back on at
  any act on it.
- **The work's order at a restart, and the bound** (§2.9). 0.1's order
  decides what each document found gets. The owner deletes and resolves
  before it adopts, so that a key it retires takes none of the bound's
  room. Past the bound, it adopts up to it and neither resolves nor
  deletes the rest: a resolve would say their condition cleared, and
  §2.5 forbids a firing alarm's delete outside a restart's retirements. A
  reader that held one reads it as the previous instance's last word,
  stale within 900 s. The reference adopts in key order and names the rest
  in its report.
- **What the record holds** (§2.9, a SHOULD). Each alarm's latest
  document as put, by its key, a resolved one included until its delete.
  Without that, a process that ends between a resolve's put and its delete
  would have its restart put the alarm firing again after its resolve,
  which a reader reads as a raise under an old `timestamp`; with it, the
  restart finds the alarm resolved and deletes it (step 1). The reference
  saves the record after every put and every delete.
- **An owner's puts are strict JSON** (§2.4, with F-126).

**Deliberately not stated.**
- **The record's format.** It is the owner's own, as 0.1 said. The
  reference's (`zenkey::alarms::FileRecord`) is a JSON file, `{"profile":
  "alarms.v1", "alarms": {<alert key>: <document>}}`, and the record seam
  is the application's (`zenkey::alarms::Record`).
- **A delete that fails after a resolved put.** §2.5's MUST bounds it by the
  tombstone window. The reference holds the alarm resolved and unconfirmed,
  and deletes it at its next resolve; when to retry is an implementation's.
- **§2.8's report of a refusal** stays a SHOULD on the owner: the reference
  returns core §2.7's refusal to its writer, naming the bound and whose it
  is, and leaves the `health.v1` check to the application.
- **No change to `freshness.v1`.** §2.7's "evaluator stuck" is a case of
  `freshness.v1` §2.4's "a value it no longer vouches for", which that text
  words as "the source it reports went away"; its wording is
  `freshness.v1`'s to widen.

## 0.1 — 2026-10-20: the first text, draft (#800, AA)

`alarms.v1` is the profile of #613 that zenwatch's `alerts`, the
watchdog's `alert-firing` and ZenSight's alerts wait on
(`docs/zk2/migration.md`). Its standard contract was written with
ZenSight's mapping (#622), published as revision 1.0
(`sha256:95579151…`), and carried ZenSight's key recipe and lifecycle in
its comments. This text gives it rules, and is written against core 0.34,
which publishes its vocabulary, empty.

**Decided on #800, before the text** (the maintainer's, not reopened
here). Where the published revision 1.0 already answers a question, the
text makes its answer normative.
- **One key recipe, fixed by the profile,** byte for byte ZenSight's: the
  rule and the discriminating labels framed, FNV-1a 64, 16 lowercase hex
  digits; `host` and `host.*` excluded first (D23); ZenSight's sanitizing
  fallback stated exactly; the system and the service never hashed.
- **The lifecycle:** a raise, an escalation with a new `timestamp`, a
  refresh that keeps it and sets `observed_at_ms`, a resolve as a resolved
  put then a delete, a re-raise with a new `timestamp`. The state is read
  from the document, never the sample's kind, and a bare delete reads as
  resolved.
- **Freshness:** `freshness.ttl_s = 900` kept; each firing alarm re-put
  within `freshness.v1`'s period, so a present but hung owner's alarms
  read stale, and an absent owner's are last-known (core S6), never firing
  now.
- **No `events` resource** at 1.0.
- **JSON,** revision 1.0 kept byte for byte.
- **A structured reference,** system, service and alert key, never
  dot-packed (D23).
- **Out of scope:** acknowledgements, silences, incidents and impact
  (ZenSight's `zs.catalog.v1`), zenwatch's inhibition, and debounce,
  hysteresis and refresh limits, an implementation's.

**Stated.**
- **The contract moves** under the profile (§3), unchanged:
  `spec/profiles/alarms/alarms.v1.toml` and its JSON Schema, the same
  fingerprint before and after, revision 1.0 copied byte for byte into
  `spec/profiles/.history/alarms.v1/`. The comments and the doc string
  were rewritten, and are outside the fingerprint; the schema, whose
  descriptions are inside it, moved unchanged.
- **The key** (§2.2) and **the sanitizing step** (§2.3), with the test
  vector; **the document** (§2.4); **the lifecycle** (§2.5) and **the
  reading of transitions** (§2.6); **freshness** (§2.7); **the bound**
  (§2.8); **a restart and a clean close** (§2.9); **device-as-service**
  (§2.10); **constrained faces** (§2.11); **references** (§2.12); **the
  tokenless set** (§2.13); and **the reader's procedures**, for one alarm
  (§2.14) and for an owner's alarms (§2.15).
- **What a tool may conclude** (§5): is this alarm firing; is anything
  firing at or above a severity under a selector; does a key re-derive
  from its document; is a firing alarm past its horizon while its owner
  is present. The changes against v1's alerts (Appendix A), and the
  adopters' mappings (Appendix B).
- **Evidence:** `conformance/keys.json` (75 cases: 42 derivations, run
  through ZenSight's own code path and a second transcription before they
  were written, 15 host-scoped names, 7 references and 11 keys parsed),
  `conformance/documents.json` (49), `conformance/transitions.json` (24),
  `conformance/conclusions.json` (88: 40 readings, each answering two
  questions, 20 owners' alarms, 16 scopes, 12 re-derivations), and ten
  scenario sections, seven the runtime's and three a tool's.
  `zenkey_model::alarms` runs every fixture.

**Decided here, where the record was silent.**
- **The label order's tiebreak is the value,** in byte order: names of a
  JSON object are distinct, but two names can sanitize to one, and
  ZenSight's sort is over (name, value) pairs.
- **Sanitizing is the reader's step on every document,** since it changes
  nothing in framed input, and framed input is a SHOULD, not a MUST: the
  reference adopter keys on a sanitized rendering and warns, rather than
  refusing an alarm. The step is not injective, which is the reason for
  the SHOULD.
- **The document's rules:** both times from 0 to 2^53−1;
  `observed_at_ms` never earlier than `timestamp`, and never on a
  resolved document (ZenSight's `resolved()` clears it); an integral
  number read as an integer, as JSON Schema 2020-12 reads one, and
  members the schema does not name ignored. A payload outside the schema
  reads undecodable, never at a guessed severity.
- **Label names and values:** a name SHOULD be lowercase dotted snake
  case (ZenSight's names are), and a value SHOULD be canonical, as core
  §1.4 asks of a slugged value. Every discriminating label is identity,
  so a reading that moves belongs in `summary`.
- **`category` is free text,** shown and filtered by a tool, interpreted
  by no rule.
- **A new `timestamp` is later than the one before it on that key,** the
  previous plus 1 where the clock has not passed it, so that a reader
  tells a transition by a change of `timestamp`.
- **An escalation is a change of severity either way,** as ZenSight's
  `decide` publishes one, and a reader that holds a firing alarm reads a
  new `timestamp` at one severity as a raise it did not see resolved.
- **A resolve's delete comes within the tombstone window** of its
  resolved put, and SHOULD at once. A firing alarm is never deleted
  without a resolved put first, except a key retired at a restart.
- **A confirmation is the document re-put unchanged,** `observed_at_ms`
  included, as `freshness.v1` §2.4 defines a re-put and the reference
  runtime's refresher makes one. A refresh with a new `observed_at_ms`
  confirms too, as any put does. An owner confirms only an alarm whose
  condition it still evaluates, so that a confirmation means the owner
  still sees it.
- **At the bound,** a raise is refused as core §2.7 says, and a firing
  alarm is never resolved or deleted to make room, since a resolve says
  the condition cleared.
- **A restart adopts from the owner's record, else an archive on its own
  side,** the sources core §4.3's catch-up names. ZenSight's adoption GETs
  its own selector, which in v1 a `latest` storage answered; in zk2 no
  storage may (core S4), and the previous process that answered is gone.
  The order (resolved, then phantom or undecodable, then a rule no longer
  evaluated, then adopted) is ZenSight's `adopt_persisted` with its
  known-rules check.
- **A new instance puts again what it keeps,** before it answers a GET
  with it, so that its answers carry its own stamps (core S2), and a
  reader reads an alarm whose latest put an earlier instance stamped as
  that instance's last word, `previous_instance`: not asked, shown as
  last-known. Without that rule, a reader holding a crashed owner's alarm
  would read it firing until it went stale.
- **A clean close leaves the alarms** (a SHOULD NOT resolve), as
  `health.v1` leaves its status: ZenSight resolves all at shutdown,
  because a v1 storage served an abandoned firing document as current for
  ever, and zk2 refuses that storage. Resolving at a close would notify
  twice and undo every acknowledgement at each restart. A service removed
  for good MAY resolve.
- **Device-as-service** as `health.v1` §2.9 has it: each device service
  puts its own, a parent's alarms are its own, and a member is keyed apart
  by a label. D23's `<parent>.<slug(device)>` stays a convention of
  `examples/zk2/shapes.md`: a structured reference splits no service name,
  so nothing here depends on it.
- **Constrained faces:** revision 1.0 declares no `link.exposure`, so its
  alarms are `host`, and cross only as GETs by grant. A face closed to them
  leaves every question unobservable, never "nothing fires".
- **The reference is named in text only.** Adding a type to the schema
  would be a revision no alarm's wire needs, and `zs.catalog.v1` already
  declares its own `AlertRef`.
- **The tokenless set** as `health.v1` §2.7 has it.
- **What a tool may conclude,** in full:
  - **"Is this alarm firing?"** answers yes only from a fresh firing
    document of the present instance; no from a resolved document, a
    delete or a `reply_del`, or a key the owner's established alarms do
    not hold; and never from silence.
  - **A loss** makes the answer unobservable until a GET answers the key:
    a lost delivery may have been a resolve, or a re-raise.
  - **An owner's alarms are established** by a complete S4 GET that it
    answered (core S2: its answer is its alarms), or by a complete, empty
    GET and a lossless window longer than 900 s (every firing alarm is put
    within 450 s), the owner present throughout. An empty reply set alone
    stays no verdict (core O5), and the GET is what tells a hung owner
    from one with nothing firing.
  - **"Is anything firing at or above S?"** is yes on any yes, and no only
    when every owner asked is established and none of its alarms that may
    be at or above S is unobservable; absent owners are counted apart.

**Deliberately not stated.**
- **No `events` resource.** A transition is the stamped change of an
  alarm's state (§2.6); a later minor may add a stream of transitions, as
  architecture §3.12's "plus transitions" foresaw.
- **No core amendment beyond the vocabulary** (core 0.34): the recipe is
  not an extension point, adoption rests on core §4.3, and "no alarm
  fires" on core §2.7's complete readings.
- **No acknowledgements, silences, incidents or impact.** They stay in
  `zs.catalog.v1`, keyed by the structured reference, and zenwatch's
  inhibition stays zenwatch's.
- **No debounce, hysteresis or refresh limit.** When to raise, how long a
  condition must stay clear before a resolve, and how often a refresh may
  go out are an implementation's: ZenSight's `for:`, its recovery window
  and its 30 s refresh floor are lessons for a guide, not MUSTs.
- **No per-application recipe or host-scoped set.** The descriptor has no
  slot for a profile's parameters (ZenSight's G3); one recipe serves the
  one implementer.
- **No severity beyond the three.** A later minor that adds one reads as
  undecodable to a reader built before it: the safe direction.
- **No runtime and no tool here.** `zenkey`'s alarms owner is #800's AB,
  and runs `scenarios.md` §1–§7; zenctl's verbs and zenwatch's `alerts`
  are its AC, and run §8–§10.
