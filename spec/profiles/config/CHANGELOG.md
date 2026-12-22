# `config` changelog

Versions of the texts of [`v1.md`](v1.md) (`config.v1`) and
[`v2.md`](v2.md) (`config.v2`). Each entry records what changed, what
deliberately did not, and why. A breaking change is a new major, a new
file, never an entry here ([`../README.md`](../README.md)). An entry
headed `config.v2 0.N` is `v2.md`'s, and one headed `0.N` alone is
`v1.md`'s.

## config.v2 0.10 — 2026-12-22: a suspend of the owner's host stops no window (#1287)

**Why.** 0.9 has an owner count its windows as time elapsed, so that a
step of its clock moves none. It did not say whether the time its host
sleeps elapses. On Linux the usual monotonic clock leaves it out, and so
did the reference. A battery-powered node suspended in the middle of a
window then kept an unconfirmed change for as long as it slept, and the
rest of the window after. The window protects a caller who may have cut
its own link, and that caller's clock did not stop.

**Changed: §2.8, "A step of the owner's clock".** The owner's MUST names a
clock that a suspend of its host does not stop. A window that ended
during the suspend is acted on once the host resumes. No bound is given:
the reference takes up to a second.

**What did not.** No rule is added and nothing on the wire moves. An owner
whose host never suspends conforms as before.

## 0.16 — 2026-12-22: `config.v1`: the same (#1287)

§2.8's MUST is worded as `config.v2` 0.10's, for the same reason.

## config.v2 0.9 — 2026-12-20: a change whose deadline or `apply_at` the epoch cannot code is refused `unavailable` (#1277), and a step of the owner's clock moves no window (#1278)

**A time with no code (#1277).** 0.8 said a deadline and an `apply_at`
are whole seconds since the deployment epoch, and said nothing of a time
before it. A unit with no time source boots before its catalog's epoch.
Its first record holds no time, so it starts and serves. Then a `set`
with a window needs a deadline the record cannot hold. The reference
panicked there, its caller heard silence, and the change it had applied
was never undone.

**Added: §2.8, "A time with no code".** A time before the deployment
epoch, or 2^32 seconds or more after it, has no code (core §7.6). An
owner MUST refuse a `set` or an `extend` that would state such a
deadline or `apply_at`, with `unavailable`, cause `config` (a new MUST).
It takes nothing, and the device sees nothing. A `set` without a window
states no time, and is taken, unless it joins a change on a `reach`
group: a join states its `apply_at`.

**Added: §2.5, row 15.** Not a dry run, and the `set` would state a
deadline or an `apply_at` with no code: `unavailable`, cause `config`.
It comes after row 13 and before row 14, the device's. A dry run takes
no change, so it states no time.

**Added: §2.10.** An extend whose deadline has no code is refused as
§2.8 says, and the change keeps its deadline.

**Added: Appendix A,** a row for the refusal: `config.v1`'s times are
text, which bounds none.

**Scenarios.** §15, a clock before the deployment epoch, is this text's
own and the runtime's: two refused sets, a set without a window taken,
then a window taken once the clock is set.

**Fixtures.** `lifecycle.json` gains two sequences, 17 to 19, and 12
steps, 61 to 73:
- an owner under the epoch 1,767,225,600 whose clock reads a day before
  it. Four sets are refused: a hot set with a window, a reach set, a
  reach set whose `apply_at` alone falls before the epoch, and a join
  whose `apply_at` does. A dry run and a set without a window are taken.
  A day past the epoch a window is taken, and undone at its deadline;
- an owner under the epoch 0 at the far end: a deadline at 2^32 s
  refused, one at 2^32 − 1 s taken, an extend past the end refused, and
  the undo at the deadline kept.

They were computed by zk2py's owner and read back by the reference
unchanged. Row 15's check was written in zk2py and in the reference in
this one change, by one author, so the two readers agree on these cases
but are not independent there, as the fixtures' README says. Every case
that was there reads as it did.

**A step of the owner's clock (#1278).** §2.8 said that `apply_at` and
the deadline are whole seconds on the owner's clock. It did not say
which clock counts the window. An owner that counted it by the time of
day, as the reference did, moved a pending change's undo by any step of
its clock.

**Added: §2.8, "A step of the owner's clock".** An owner MUST count each
window, the 300 s a key is held and the hour of the rate as time
elapsed, on a clock that a step of its time does not move. After a step,
the owner acts when the window has elapsed, not at the instant it
stated. An owner MUST state every time of a pending change on its clock
as it read when the change started, a join's `apply_at` and an extend's
deadline too, so each is off by a step while the change is pending. A
change started after the step is on the stepped clock. A join's
`apply_at` stated on the stepped clock would follow a step forward, past
the deadline beside it. `config.v1` 0.15 §2.8 says the same.

**Deliberately not changed.**
- **No unknown time.** The record's `time` fields have no unknown code,
  as a heartbeat's does. Giving them one would change the wire.
- **`busy` was not chosen.** A clock that is not set stays so until
  something sets it, and `busy` tells a caller to try again soon.
- **A `set` without a window** is taken whatever the clock reads, unless
  it joins a change on a `reach` group, whose `apply_at` it states. Its
  record holds no time.
- **`config.v1`.** Its times are RFC 3339 text, which bounds none.
- **No wire change for a step.** The record states the same two times, rounded up
  as before. Without a step, an owner acts at the instant it stated, as
  "Rounded up" says.
- **The stated time is not written again** after a step. Writing it
  again would put a record whose deadline moved with no `extend`.
- **No fixture for a step.** A fixture's `t` is one clock, and a step needs two.
  The reference's runtime tests step the clock both ways.
- **Restates `config.v1` text 0.13,** as before: the rule is stated
  here in full.

**The reference.** `zenkey::config_v2` counts on the time elapsed since
the owner started, and gives the model the wall clock's lead before each
call (`v2::Owner::set_wall_offset`). `Configuration::simulate_step` steps
the wall clock alone, and `zenkey/tests/profile_config_v2.rs` steps it an
hour forward and an hour back across a pending change. The model's
`a_change_states_every_instant_on_one_clock` joins and extends across a
step.

## 0.15 — 2026-12-20: a step of the owner's clock moves no window (#1278)

§2.8 put `apply_at` and the deadline on the owner's clock, and counted
the deadline from the receipt. It did not say which clock counts the
window. A node that boots with a stale clock and sets it from GPS, NTP
or its network steps it while a change may be pending. An owner that
counted by the time of day then undid a change at once after a step
forward, before a reach group applied and before an in-time `confirm`.
After a step back by X, it undid a change that cut the only link X late.

**Added: §2.8, "A step of the owner's clock".**
- **An owner MUST count each window as time elapsed,** on a clock that
  such a step does not move. A window keeps its length: the undo comes
  when it has elapsed since the receipt, and an apply when its delay has.
- **The 300 s a key is held (§2.14) and the hour of the rate (§2.17)**
  are counted so too. A step would otherwise forget a key at once, or
  hold one for an hour.
- **An owner MUST state every instant of a pending change on its clock
  as it read when the change started.** That holds for the `apply_at` of
  a reach group that joins it (§2.7), and for a deadline an `extend`
  moves (§2.10). So each is off by a step while the change is pending,
  and a reply states an `apply_at` before the deadline beside it, as
  §2.9 requires. A join's `apply_at` stated on the stepped clock would
  follow a step forward, past the deadline beside it. A change started
  after the step is stated on the stepped clock.
- **A caller** that counts its margin from the reply's arrival, as "A
  caller on another clock" says, is not misled.

**Deliberately not changed.**
- **No wire change.** A reply, the view and the status state the same
  instants. Without a step they are where the owner acts.
- **A stated instant is not written again** after a step. Writing it
  again would show a deadline that moved with no `extend`.
- **No fixture.** A fixture's `t` is one clock, and a step needs two.
  The reference's runtime tests step the clock both ways.

**The reference.** `zenkey_model::config::Owner` keeps each deadline and
`apply_at` twice: on the clock its `now` reads, which it acts on, and as
stated, `now` plus the wall clock's lead when the change started
(`Owner::set_wall_offset`).
`zenkey::config_v1` counts `now` on the time elapsed since the owner
started and sets the lead before each call.
`Configuration::simulate_step` steps the wall clock alone, and
`zenkey/tests/profile_config.rs` steps it an hour forward and an hour
back across a pending change. The model's
`a_change_states_every_instant_on_one_clock` joins and extends across a
step.

## Scenarios — 2026-11-28: editorial: §6 at the floor, and a copy of the contract with a short horizon for §1 and §14, no keyword changed (#1151)

Neither text's version moves: `v1.md` and `v2.md` are unchanged. This
entry is the scenario files' alone.

**What changed, in `scenarios.md` and `scenarios-v2.md`.**
- **§6 at the floor.** The change's window and the extend's are both
  10 s, the floor, where they were 30 s and 60 s. The extend comes 5 s
  after the call, 5.4 s under `config.v2`, where it came 20 s and 20.4 s
  after. So the undo is due 15 s after step 1, and 15.4 s to 16.4 s under
  `config.v2`, where it was 80 s and 80.4 s to 81.4 s. Expected 3 now
  also says that nothing comes at the first deadline.
- **§1 and §14 on a copy.** A runner MAY run them on a copy of the
  contract with `freshness.ttl_s = 6`, as `health.v1`'s scenarios allow.
  On the copy, §1's 65 s is 11 s, and §14's 60 s and 70 s are 6 s and
  16 s. Across §14's face the tool is given the copy, the deployment's
  word.
- **Why.** §6 waited 80 s and §1 and §14 the horizon. The six tests took
  456 s of the reference's suite.

**Deliberately not changed.**
- **No rule.** §2.10 moves a deadline to the extend's receipt plus its
  window, whatever the window. An extend whose deadline is not the
  first's checks that, and the floor's windows do. Freshness past the
  horizon holds at any horizon.
- **The floor, the timeouts and the apply's 1 s** are not the horizon's,
  and stay. No fixture changes.

**The reference.** `ServiceBuilder::config_v1_with` implements a
revision other than the standard. Across a face, `zenctl config get`
reads `config.v1` by the one revision of it in `--contracts`, as it
already read `config.v2`'s config interface. The tests run §1 and §14 on
the copy, and §1 on the standard contract in the slow tier.

## config.v2 0.8 — 2026-12-09: a parameter may be a text of a declared bound, carried at its fixed width and never shortened (#1236)

0.7 had no text parameter: no packed field carried one. An access
point's name, an interface's name and an equipment identifier with
letters stayed on `config.v1`. Core 0.124 added the `text` field, a
string of at most `max_bytes` bytes of UTF-8, as wide as its bound.

**Changed: §2.2, a parameter's types.** A parameter is a field of type
`int`, `bool`, `enum`, `fixed` or `text`. A text's value is a string of
at most its `max_bytes` bytes of UTF-8. `units` still names an `int` or
a `fixed` parameter, so a unit for a text is `group_units`.

**Added: §2.2, "What a text costs".** A text field is as wide as its
bound in the record and in each `Set<T>` that sets it. A contract SHOULD
bound a text at the longest its device takes, and no longer.

**Changed: §2.2, "A value's spelling", "What a writer takes".**
- A text is spelt as its string, in the record's reading, a request's
  reading and the change event's edits.
- A text is taken as given: nothing trims or normalises it. Its bound
  counts bytes of UTF-8, not characters.
- A text longer than its bound is no value, and an owner MUST NOT shorten
  it (a new MUST NOT). So is a number, a boolean or `null` for a text.
- A text has one code, so two texts are equal when their characters are.

**Changed: §2.2, "A bound is the wire".** So is a text's `max_bytes`
(core §9.8).

**Changed: §2.5.** A text longer than its bound has no code. A request
whose text holds an unused code does not parse, `invalid_request`: a
length above the bound, a bit set after the text's last byte, or
ill-formed UTF-8.

**Added: §2.15, "A sensitive text".** `Set<T>` carries it at its fixed
width, so a request's length does not follow the text's. The record
holds no bit of it, as of any sensitive value.

**Changed: §2.2's lint and §3, the standard schema.** A contract with a
`text` parameter lists the standard schema's second revision, as one
with an `enum` or a `fixed` parameter does: `resource_shape` at `change`
otherwise. `config.v2.json` is unchanged, byte for byte: its `ParamValue`
already holds a string.

**Changed: §3, §4, Appendix A, Appendix B.** A parameter's field keeps
its `max_bytes`. The vocabulary's kinds are `bool`, `int`, `enum`,
`fixed` and `text`. Appendix B's three backends that waited for a text
can now be declared, and its last column says which contract is
written: the SX1262's alone.

**Fixtures.**
- `derive.json`: 57 cases to 62, 39 contracts to 42. New cases: a text
  parameter; a unit for a text; an optional text; a sensitive text; and
  a declaration of two groups, `station` and `bearer`. New contracts: a
  group with two texts on the second revision; the same on the first;
  and a `Set<T>` whose text has another bound.
- `records.json`, `validation.json`, `lifecycle.json` and
  `redaction.json` each gain a `text` section on that declaration: 5
  writes and 13 reads; 10 requests and 12 desired documents; 2 sequences
  of 8 steps; 6 calls and a pair. They hold a text at its bound in
  multi-byte characters, one a byte over, the empty text, U+0000, a
  character of four bytes, each unused code, and `length` before `code`.
- `redaction.json`'s pair sets a passphrase of 1 byte and one of 12.
  Their records are equal byte for byte, and their requests have one
  length.
- The `kinds` sections read `derive.json`'s case of the four kinds,
  which is no longer its last. Their descriptions say so.
- Every case that was there reads as it did. No count of 0.7 moves but
  `derive.json`'s two.

**Deliberately not changed.**
- **No variable width.** A record whose length followed its texts would
  give up the length check, the tag and the one encoding of each value
  (core §7.6). The contract that declares a text pays its width.
- **No alphabet.** A digit string is better an `int`, and a closed set of
  names an `enum`. A text is any Unicode scalar values.
- **No list, no nesting.** A parameter holds one value.
- **`config.v1`.** Its `text` is any string, with no bound on its wire. A
  `config.v1` owner does not serve a text with a bound.
- **`Record`'s derivation,** the rows of §2.5 and the desired report.
- **The standard schema.** No third revision.

**The header** is now written against core 0.124, the first whose §7.6
defines the `text` field. This entry read §2.2, §2.5, §2.15, §2.18 and
§3 against it. The rest of the text cites the core as it did at 0.99.

## config.v2 0.7 — 2026-12-08: a parameter may be an enum or a fixed-point field, its value spelt as core §7.6's JSON reading spells it; the standard schema's second revision (#1235)

0.6 took `int` and `bool` parameters alone. A setting of a few named
values had to be an `int` whose numbers a reader could not name, and a
decimal one an `int` in some smaller unit. Core §7.6 already packs both.

**Changed: §2.2, a parameter's types.** A parameter is a field of type
`int`, `bool`, `enum` or `fixed`. An enum's value is one of its names. A
fixed-point value is a decimal on its grid. An enum declares no escape
and holds no `width` member, and no field declares a reserved code:
`group_type` otherwise. `units` names an `int` or a `fixed` parameter:
`group_units` otherwise.

**Added: §2.2, "A value's spelling", "What a writer takes".**
- A value is spelt as core §7.6's JSON reading spells its field. An enum
  value is its name, and a fixed-point value its decimal string in its
  shortest form. The record's reading, a request's reading and the change
  event's edits spell it so (§2.17, a new MUST).
- A value given as JSON is read as core §7.6's writer takes it. A
  fixed-point value is a string or a number, rounded to its code, a tie
  to the even one. A value the field does not take, or one with no code,
  is no value.
- Two values are equal when their codes are. An owner holds, compares and
  reports the value its code reads back.

**Changed: §2.18.** A desired document's values are read so, and one that
holds no value of its parameter is refused whole, `invalid_request` (a
new MUST, where 0.6 named the kinds). Converging compares codes, and sets
the value the code reads back (a new MUST). So an off-grid value
converges in one `set`.

**Added: §2.11, "A read-back".** A value a device reads back is held as
the value its code reads back (a new MUST). So `"14.50"` read back after
a failed undo is the `14.5` held before, with its source.

**Changed: §2.2, "A bound is the wire".** So are a `resolution` and an
enum's values (core §9.8). A contract SHOULD declare every value its
device may take.

**Changed: §3, the standard schema.** `config.v2.json` has a second
revision, whose `ParamValue` also holds a string. Both revisions are the
profile's. A contract with an `enum` or a `fixed` parameter lists the
second: `resource_shape` at `change` otherwise. Any other contract may
stay on the first, so no fingerprint moves. The example adopter,
`sx1262_config.v1`, lists a copy of the first.

**Added: §3, "The parameter's field".** A derived type carries the group
type's field under its new name. A fixed-point field's decimals are
written in their shortest form. The lint compares a decimal as a value,
so `22.0` and `22` are one bound.

**Changed: §2.5, §2.17, §4, Appendix A.** A name the enum does not
declare has no code. An edit's `old` and `new` may be a string. The
vocabulary's kinds are `bool`, `int`, `enum` and `fixed`.

**Fixtures.**
- `derive.json`: 49 cases to 57, 33 contracts to 39. The cases of a fixed
  and of an enum field, `group_type` at 0.6, are declared. "Every check
  of one entry" named the fixed-point type as its invalid one, and now
  names the optional one. New cases: an enum with an escape, with
  `escape = false`, with a width; a fixed-point field with a reserved
  code; a unit for a fixed-point parameter and for an enum; a sensitive
  enum; and the four kinds in one group. `standard_schema` lists both
  revisions. The test contract lists the file, so its `change` is the
  second revision's. Three of the new derived `Set<T>` types have the
  layout tag 0 (§3).
- `records.json`, `validation.json` and `lifecycle.json` each gain a
  `kinds` section on one declaration of the four kinds: 5 writes and 7
  reads; 7 requests and 19 desired documents; 3 sequences of 11 steps.
  `lifecycle.json` gains a `desire` step. Its third sequence is a failed
  undo whose read-back is spelt another way.
- Every case that was there reads as it did. No count of 0.6 moves but
  `derive.json`'s two.

**Deliberately not changed.**
- **No escape.** An escape is a value the reader cannot name. An owner
  could not apply it, and a caller could not set it.
- **No reserved code.** A reserved code is a measurement's state. A
  parameter whose value is unknown already has no value in the record
  (§2.3).
- **`config.v1`.** Its kinds, its wire and its fixtures are as they were.
  A `config.v1` owner serves `bool`, `integer` and `text` alone.
- **`Record`'s derivation.** A parameter's field is still the group
  type's, optional. Only the types it may be grew.
- **No text.** A text parameter still waits for a packed format that
  carries one.
- **The header** is still written against core 0.99.

## config.v2 0.6 — 2026-11-28: editorial: a derived type may have the layout tag 0, which E051 does not read, no rule changed (#1152)

Core 0.117 makes a packed type at the layout tag 0 a lint error, E051.
zk2py's round 126 found a gap in it (F-619). A derived type (`Record`,
each `Set<T>`) takes the tag its derivation gives, the tag 0 one time in
16. Its author can move no field of it. `derive.json`'s case 2 derives
such a `Record`.

**Changed: §3, "The derived types".** One sentence: one in 16 has the
tag 0, and E051 does not read it (core §7.6, §9.2).

**Deliberately not changed.**
- **The derivation.** One that skipped 0 would move every derived tag
  already written.
- **No case.** `derive.json` holds the case already. Its contract loads.
- **The header** is still written against core 0.99.

## config.v2 0.5 — 2026-11-08: editorial: the change event's key ends in its occurrence chunk, no rule changed (#980 C2c)

Core 0.103 has an owner key each occurrence by its run and seq, and
refuses a key that ends in a ULID. The key table's `change` event now
ends in `<occurrence>`, core §1.2's chunk.

**Deliberately not changed.**
- **No rule of this text.** The event and its key are `config.v1` §2.17's,
  by reference, and the key's last chunk is core §2.6's.
- **The header** is still written against core 0.99, and restates
  `config.v1` 0.13's rules: 0.14 changed no rule.

## 0.14 — 2026-11-08: editorial: the change event's key ends in its occurrence chunk, no rule changed (#980 C2c)

Core 0.103 has an owner key each occurrence by its run and seq, and
refuses a key that ends in a ULID. The key table, §2.17 and Appendix A's
row for the change event name `events/change/<occurrence>`, core §1.2's
chunk, where they named a ULID.

**Deliberately not changed.**
- **No rule of this text.** §2.17's MUST is one event per change, and its
  key is core §2.6's, whose last chunk core 0.103 settles.
- **Appendix A's RFC column** keeps the ULID, the key it compares with.
- **The header** is still written against core 0.99.

## config.v2 0.4 — 2026-11-07: a query under another `Encoding` in §2.5, and a refused re-mint (#609, #985)

zk2py's round 104 read core 0.99 cold, with the four profile texts that
follow it. Two of its findings name this text, neither a blocker.

**Answered: F-501, minor: §2.5's refusals before the rows.** §2.5 named
`fanout_forbidden`, `unavailable`, then a request that does not parse.
Core 0.99 refuses a query under another `Encoding` with
`invalid_request`, its bytes never read (core §5.1, "The request").
§2.5 now names it, after `unavailable` and before the parse. That is
where the reference refuses it (`zenkey`'s operation server).
- **`v2/validation.json`** gains two cases, 67 in all. A case may give
  the query's `encoding`, and its description says what one means.
- **A set's request form under `application/json`,** with an act in
  flight, is `invalid_request`, before row 1.
- **`persist` with no persisted layer** under `application/json` is
  `unavailable`, cause `config`. An operation not exposed comes first.

**Answered: F-499, a gap: a re-mint refused after its step 1.**
`config.v1` 0.13 §2.12 says what stands (below). §2.12 here says the
change stays ended. The record moves only by the read-back of a device
left part returned.

**Restates `config.v1` text 0.13,** where it said 0.12.

**Deliberately not changed.**
- **No keyword.** §2.5's refusal is the core's, and §2.12 restates
  `config.v1`'s.
- **Written against core 0.99,** where it said 0.94: §2.5 names a
  refusal core 0.99 made.

## 0.13 — 2026-11-07: a query under another `Encoding` in §2.5, and a re-mint refused after its step 1 (#609, #985)

zk2py's round 104 read core 0.99 cold, with the four profile texts that
follow it. Two of its findings name this text, neither a blocker.

**Answered: F-501, minor: §2.5's core refusals.** The list named a
request that does not decode as `SetRequest`. Its last item now names
three refusals, each `invalid_request` (core §5.1, "The request"):
- a query under another `Encoding`;
- a request core §7.5's parse refuses;
- one that does not decode as `SetRequest`.

0.12's entry said the owner refuses as it did since core 0.94. That held
of the error form, not of every request. Core 0.94 let an owner read a
`SetRequest`'s JSON under `application/json`, the bare wire's MAY. Since
core 0.99 such a query is refused. The rule is the core's, and 0.12 did
not name it.
- **`validation.json`** gains two cases, 116 in all. A case may give
  the query's `encoding`, and its description says what one means.
- **A set under `application/json`,** its `confirm_s` 0 and an act in
  flight, is `invalid_request` with no field. The `Encoding` comes
  before the request's type and row 1.
- **`persist` with no persisted layer** under `application/json` is
  `unavailable`, cause `config`. An operation not exposed comes first.

**Answered: F-499, a gap: §2.12, a re-mint refused after its step 1.**
§2.12 named the reference's four refusals. Two can come after step 1
has ended the pending change and published its event: a parameter whose
startup value is unknown, and the device's refusal to return. §2.12 did
not say what then stands. It now says:
- **The change stays ended,** and its event stands. A late `confirm` of
  it is `not_found`.
- **A device that refuses to return** is read as one that refuses an
  apply (§2.9). One that returns whole or not at all moved nothing, so
  the revision stays.
- **One left part returned** is read back, and the read-back is the
  truth, as after a failed undo (§2.11). The revision moves by one.
- **Each step ends before the next starts.** The re-mint waits for step
  1's undo, as a `cancel`'s reply does.

**The reference reads it so.** `zenkey::config_v1` and `zenkey::config_v2`
drive the cancel to its end before they ask the device to return, and
"a cancel made before a refusal stays made". A refused return leaves the
view, the record and the revision as they were.
`zenkey/tests/profile_telemetry_v2.rs` refuses one, and the instance
runs on at its runtime value. Their `Device::restore_startup` returns no
read-back, so a device there returns whole or not at all. The owner
example has no command that refuses the return. So this was read from
the code, not run.

**zk2py's mend** keeps the ending, as the text now says. Its `config.v1`
owner refuses a re-mint whose step 1 undo its device leaves in flight.
The text has the re-mint wait for that undo, as the reference does.

**Deliberately not changed.**
- **No keyword.** §2.5's refusal is the core's, and §2.12's sentences
  state what the steps already did.
- **No fixture for §2.12.** `lifecycle.json` restarts a process and has
  no re-mint, as 0.11 said.
- **Written against core 0.99,** where it said 0.96: §2.5 names a
  refusal core 0.99 made.

## config.v2 0.3 — 2026-11-07: editorial: Appendix A reads `config.v1`'s error as it is sent, no rule changed (#985)

Core 0.99 is #985's C4d, and removes the bare wire, a call with no form.
Its error travelled in an envelope of JSON, CBOR or protobuf, which core
§5.2 defined.

**Changed: Appendix A's error row, which states no rule.** It set "the
JSON error envelope (core §5.2)" against core §7.5's error form. Since
core 0.94, `config.v1` refuses in the error form too, and core §5.2 now
defines no envelope. The row sets `config.v1`'s `ConfigError` detail in
JSON, the device's words in its `detail`, against this text's `Error`
record, the device's words in the message (§2.5).

**Restates `config.v1` text 0.12,** where it said 0.11. 0.12 changed no
rule (below).

**Deliberately not changed.**
- **No rule and no fixture.** §2.5's error form is unchanged.
- **Written against core 0.94**, still.

## 0.12 — 2026-11-07: editorial: the error, in core §7.5's form, no rule changed (#985)

Core 0.99 is #985's C4d, and removes the bare wire: a call with no form,
whose error travelled in an envelope of JSON, CBOR or protobuf. Since
core 0.94 every owner refuses in core §7.5's error form, and core 0.94's
entry said that §2.5's "the envelope is core §5.2's" read as §5.2's
error. Core §5.2 now defines no envelope, so this text names the error
and its form.

**Restated, stating no new rule.**
- **§0's "First answer"** is the value or the error an owner sent, where
  it said "the reply, or the error envelope".
- **§2.5, "The error."** It is core §5.2's, in core §7.5's error form,
  where it said "The envelope is core §5.2's". Only `app` carries a
  detail, a `ConfigError` in its JSON bytes. The rest of the bullet is
  unchanged.
- **§2.15's list** names an error's `message` or `detail`, where it said
  an error envelope's.
- **Appendix A's error row** names core §5.2's error, in core §7.5's
  error form, where it said core §5.2's envelope.
- **`redaction.json`'s description** says "an error", where it said "an
  error envelope". No case changes.

**Deliberately not changed.**
- **No keyword and no fixture's expectation.** The owner refuses as it
  did since core 0.94: §2.15's MUST NOT names the same fields.
- **Written against core 0.96**, still: nothing here needs a later core.

## config.v2 0.2 — 2026-11-07: zk2py round 102's findings answered (#609, #985)

zk2py's round 102 read `config.v2` 0.1 cold, with its six fixtures, and
ran its scenarios live in each pairing. It filed F-480 to F-491 against
the config texts, none a blocker. `config.v1` 0.11 answers F-480 and
F-481 (below). This version answers the rest but F-485, a bug in the
reference's `zenctl config`, which the reference fixes.

**Stated: §2.18, the report after the acts (F-482).** No text said
whether the report changes in the put that applies a document's last
group, or later. The reference puts it later, and the text now says so:
in a put of its own, after each converging change's put and event. A
record that applies a converging change still carries the earlier
report.
- **`scenarios-v2.md` §12** expected the report and the applied value in
  one put. It now reads the value, then the event, then the report in
  the next record.
- **`config.v1`'s scenarios §12** already read the event first.
- **No keyword.** The order is stated as a fact of the owner, cited
  `[Sc: §12]`.

**Stated: §3, a code beside the escape (F-483).** §3 said
`desired_code` is present for `refused` and `failed` alone. So a code
beside the escape broke the fields, and a reader would refuse the
record. `records.json`'s read 22 reads a state, its code unjudged, and
its description states the rule another way. §3 now says the
description's rule:
- present for `refused` and `failed`;
- absent for `converged`;
- not judged beside the escape, an outcome this revision does not name.

A later revision's outcome may carry a code, and a reader of this one
cannot know that it does not.

**Stated: §2.2, which checks need a valid type (F-484).** Item 3 said
that `group_units` and `group_sensitive` each need a valid type. That
read as every part of them, and `units = 3` beside an invalid type would
go unreported. `derive.json` checks a member's own form whatever the
type, and its keys, items and values only beside a valid type, as its
description says. Item 3 is now two items that say so, with the two
cases.

**Corrected, stating no rule.**
- **§2.19, the SX1262's smallest record (F-486):** 30 bytes with its
  envelope, at start, where it said 36.
- **`rfcfg.v1.toml` and `derive.json`'s case 0 (F-487):** three hot
  groups, where they said four. One is a comment and one a note, so no
  fingerprint and no expectation moves.
- **`scenarios-v2.md` §6 (F-490):** the extended deadline falls 80.4 s
  to 81.4 s after step 1, by step 1's phase within its second. Expected
  3 reads the event at the deadline the record states, ± 0.5 s, where it
  read 81 s.

**Recorded: `scenarios-v2.md`'s intro (F-491).** #985's G3 named the
tests that run §13 and §14, `zenctl`'s `config_v2_scenario_13_…` and
`config_v2_scenario_14_…`. It came after the draft entry, and no entry
said so. It names tests, and changes no rule.

**Restates `config.v1` text 0.11,** where it said 0.9.
- 0.10 changed §2.1's tokenless set, whose advice §2.1 here drops.
- 0.11 changed §2.12's re-mint, which §2.12 here keeps. §2.12 adds that
  the ended change's record and event carry the old instance number.

**Deliberately not changed.**
- **F-485 is the reference's.** `zenctl config` showed a
  `device_refused` code in `config.v1`'s spelling, and an absent message
  as empty. §4 and observer §7.3 say what a tool shows.
- **F-488, `sx1262_config.v1`'s spreading factor.** The contract states
  7 to 9, and zenoh-modem's mapping plans SF12. Which way it goes is
  zenoh-modem's call (marcpardo/zenoh-modem#213). `config.v2-binding.md`
  §3 says so, and the contract stays as it is.
- **F-489** is the mapping's: `config.v2-binding.md` §15 dates its steps
  2026-11-02, the date its bytes are written for.
- **The fixtures' expectations,** and the core version: written against
  core 0.94, still.

## 0.11 — 2026-11-07: a re-mint ends a pending change first (#609, #985)

zk2py's round 102 filed two findings against §2.12 (F-480, F-481), none
a blocker.

**Corrected: §2.12, the reference's word (F-480).** §2.12 said the
reference refuses a re-mint. Since #1055 and #1064 it restarts the
configuration in place, as `config.v2-binding.md` §8 says. §2.12 now
says so, and names the four cases in which it still refuses:
- an act in flight;
- a parameter set at runtime whose startup value is unknown;
- a device that refuses to return to its startup values;
- an owner fed through `desired.v1`, as `desired.v1` §2.16 says.

**Stated: §2.12, a change pending at a re-mint (F-481).** §2.12 said
the new instance publishes nothing for the old one's pending change.
§2.17 said every change ends in exactly one event. A restart cannot
publish one, but a re-mint's old instance still runs. §2.12 now takes
the reference's reading, in order:
1. the change ends in the old instance as `cancel` ends it: its undo,
   and its read-back put;
2. its event is published, `rolled-back` or `partial`, and the rate
   counts it;
3. the device returns to its startup values;
4. the new instance starts at revision 0, nothing pending.

§2.17's `rolled-back` names a re-mint beside `cancel`, and "says
nothing" now opens "After a restart". zk2py's owner had published
nothing and put nothing under the old run.

**Deliberately not changed.**
- **No keyword.** §2.17's MUST stands, its list naming one more cause.
- **No fixture and no scenario.** `lifecycle.json` and `scenarios.md` §7
  restart a process. The reference's owner example re-mints its
  configuration (`frame new-epoch`), as zk2py measured it, and
  `desired.v1`'s scenarios §12 a fed owner, whose re-mint is refused.
- **Written against core 0.96**, still.

## 0.10 — 2026-11-02: `config.v1` tokenless on a first hop (#982 H1)

Core 0.96 asks an owner on a first hop to put every interface it
implements in its tokenless set. §2.1 said a deployment SHOULD NOT put
`config.v1` there, so a first-hop owner could not follow both.

**Changed: §2.1's SHOULD NOT.** It gains the first hop as its exception.
There each token would cross the hop at every reconnect, and a tool
finds the owner's `config.v1` by its descriptor (core §8.1, observer
§3.6).

**Changed: §2.19, wording that states no rule.** "Across a face,
presence and descriptors do not cross" names its exception: a first-hop
owner's instance token and descriptor cross toward the near side, where
its face lets them (`link.v2` §2.6).

**Written against core 0.96,** where it said 0.82.

**Deliberately not changed.**
- **No fixture and no scenario.** Neither reads the tokenless set.
- **The SHOULD NOT** stands everywhere else: off a first hop, the token
  says what the instance token does not.

## config.v2 draft — 2026-11-02: used by zenoh-modem (#985, G4)

The text's status moves from `experimental` to `draft`, the status of a
profile an adopter's mapping uses ([`../README.md`](../README.md), "The
process"). #985's G4 gives zenoh-modem's SX1262 a config contract of its
own, `sx1262_config.v1` in `examples/zk2/zenoh-modem/config/`, bound in
its `config.v2-binding.md`. It lists `config.v2`, `freshness.v2` and
`link.v2`, and is published in `examples/zk2/.history` and listed in
zenoh-modem's catalog.

**Changed: the status and Appendix B.**
- The index lists `config.v2` in its first table, used by zenoh-modem,
  and the header's status reads `draft`.
- Appendix B, which said no adopter's contract used the text, names the
  SX1262's, and that its runtime schema states no upper bound for
  `period_s`, which the contract's `int` needs.

**Deliberately not changed.**
- **No rule.** The text stays 0.1, written against core 0.94, and its
  fixtures and scenarios are as they were.
- **The sizes.** The SX1262's record is 30 bytes idle with a last change
  and 44 with a reach change pending, as §3 says, and 24 at start.
- **`config.v1` stays draft,** used by zenoh-modem's backends whose
  configuration holds text.

## config.v2 0.1 — 2026-11-02: the schema in the contract, one packed record (#985, G1)

Epic #975 makes the wire bandwidth-first. After #978's F4, `config.v1`
re-puts nothing, but each change still puts a 1,476-byte view and a
226-byte status. Every control reply carries a 1.3 KB read-back, the
schema travels with the values, and a refusal is a 60 to 90 byte JSON
envelope. This text is #985's G1, written against core 0.94 (C4c), which
adopts the request, value and error forms its operations answer in. The
design is the one posted on #985 (its §1.3 to §1.9, §3 and §4).

**Why a new id.** `config.v1`'s wire is its standard contract's JSON. A
new wire is a new major, so `config.v2` restates `config.v1` 0.9 by
reference and replaces what its wire touches. `config.v1` stays defined.

**Added:**
- **§2.2, the declaration.** `config.groups` on the state `config`: each
  group's name, class and packed type, its units and its sensitive
  parameters, and markers for growth. A parameter is an `int` or a
  `bool`. The lint reads it, and the contract's resources, as
  `derive.json` does, and reports an error, never a warning.
- **§2.3 and §3, the record.** One `Record` replaces the view and the
  status: a header, then each group's bits and each parameter's source,
  `differs` and value. The reader refuses a record whose fields do not
  hold together.
- **§2.5, the requests and refusals.** `Set<T>` per settable group, rows
  3, 8 and 11 gone, and every refusal in core §7.5's error form, its
  detail an `Error{code}`.
- **§2.6, tokens:** the run, then a 16-bit counter, a new run before it
  passes 65,535, its start drawn at random.
- **§2.8, times:** whole seconds from the deployment epoch, rounded up,
  acted on at the instant stated.
- **§2.9, every reply the record,** put first, under core §5.1's as-of
  mark.
- **§2.14:** a 32-bit key, equal bytes, and the first answer replayed
  byte for byte, its mark included.
- **§2.17:** `config.v2.json`'s `ConfigChangeEvent`, a standard schema,
  its edits in the contract's order.

**Departures from the design.**
- **A flat record.** The packed format has no nesting, so the design's
  optional sections are optional fields. A parameter costs a bit more,
  and the record is 1 to 2 bytes over the design's: 30 bytes idle and 44
  with a reach change pending, for the SX1262.
- **No `applied` bit.** A pending change is applied when no
  `pending_apply_at` is present, so the bit would only repeat it.
- **Each group's bits beside its parameters,** never in header bitmaps.
  A group appended behind a marker then grows the record compatibly.
- **Rows 3 and 11 go too,** beside row 8. A call to another key reaches
  no queryable, and the request's type holds the values.
- **Names.** `device_refused` and its desired code have underscores,
  since a packed enum's names do. Group and parameter names have no
  double underscore, which the derived field names use.
- **The change event's schema.** The design named `json:ConfigChangeEvent`
  without a file. A standard schema, `config.v2.json`, holds it, with the
  instance number and the token as integers.
- **The derived types' names** are free: the lint compares fields.
- **Desired refusals** name groups and parameters by index, none for an
  undeclared one, and a revision above 32 bits is refused whole.
- **Growth is a review,** not compatible: core §9.8 reads the
  annotation's change as one, and the record's growth as compatible.

**Readings the design left open.**
- **A replayed first answer** keeps its as-of mark. A later mark would
  let a caller order an older record over a newer put.
- **An event after its reply,** so that a reply's seq is its put's.
- **`apply_at`** is the last joined reach group's while it waits.
- **The fixtures' messages:** a message with `device_refused` alone, the
  device's words.

**The evidence.** `conformance/v2/`'s six files: `derive.json` (49
declarations and 33 contracts), `records.json` (16 writes, 28 reads and
4 across two revisions), `validation.json` (65 requests and 18
documents), `window.json` (15), `lifecycle.json` (17 sequences, 61
steps) and `redaction.json` (7, and a pair). The test contract is `conformance/contracts/rfcfg.v1`.
Every value was computed by an independent reading of the text in
Python, and a second reader, written apart, read 205 records and requests
back.

**Deliberately not changed.**
- **No core amendment** beyond core 0.94's. W105 reads no `config`
  vocabulary, since Appendix D lists none.
- **`config.v1`**, its contract and its fixtures.
- **Text parameters** wait for a packed format that carries them, so four
  of zenoh-modem's six backends stay on `config.v1`.
- **No adopter.** The status is `experimental`, and zenoh-modem's binding
  moves in #985's G4.

## 0.9 — 2026-11-01: the view and the status confirmed by `freshness.v2`'s heartbeat, never re-put (#978)

Epic #975 makes the wire bandwidth-first. Under `freshness.v1` an owner
re-put its 1,286-byte view and its 330-byte status, unchanged, every
30 s: about 6.24 MB a day on W2, its largest item (#989). `freshness.v2`,
text 0.1 (#978's F3), confirms a state member by a heartbeat per
interface instead, which vouches for it by a bit. This text, #978's F4,
moves `config.v1` onto it.

**The contract: revision 1.1,** `sha256:4778b0aa…`, published in
`../.history/config.v1/`. Its `uses` is `freshness.v2`, where 1.0's was
`freshness.v1`: a review (core §9.8, `uses_changed`), no resource
changed. Revision 1.0 stays defined, and its owners re-put.

**Changed: §2.3's confirmation.**
- **Before:** the owner confirms the view and the status at least every
  30 s, by a change or a re-put of the value unchanged (`freshness.v1`
  §2.4).
- **Now:** by a change or by its heartbeat, which vouches for each by its
  bit (`freshness.v2` §2.4). It never puts either again unchanged to
  confirm it. `[Sc: §1]`
- **The acts' puts stay:** an arm, a join, an extend, a confirm, a cancel
  with nothing applied, a persist and a desired report each put both
  again at the same revision, a change of the documents' content.

**Restated over the heartbeat, no rule changed.** §2.19's "The status's
refresh" is its confirmation: the heartbeat covering `config.v1`, about
14 B every 28.5 s, which crosses where the status does (`link.v1` §2.9),
and a GET's reply carries the status's last confirmation. §1, §3 and §5
name `freshness.v2`.

**`scenarios.md`.** S hears the heartbeat key too. §1's step 4 waits
65 s, past the horizon, and S judges `V` and `St` fresh with no re-put.

**Written against core 0.82,** where it said 0.28: the heartbeat is core
0.82's §7.5 form 6. The index's row follows.

**Deliberately not changed.**
- **The horizon:** 60 s, on both.
- **§2.18's "a freshness re-put"** of a `DesiredConfig`: it is the
  author's contract's, which F5 moves.
- **Every fixture.**

## 0.8 — 2026-10-30: editorial: §2.18's instance is `desired.v1`'s run, for round 87's F-336 (#935)

zk2py round 87 (PR #961) found a contradiction between this text and
`desired.v1` 0.9 (F-336). Take an owner fed through `desired.v1`,
converged on a version, that re-mints in its process. By §2.12 a
re-mint is a restart from its startup values, and by §2.18 its new
instance acts again. By `desired.v1` §2.7 a re-mint kept its run, so the
owner would not act again, and its device would run its startup values
while its view said the document converged.

This text's rule stands, and `desired.v1` 0.10 says so: for a
`config.v1` owner, a re-mint is a restart, and begins a new run
(`desired.v1` §2.16, where its one rule changed is). This version only
makes §2.18's words agree with it.

**Editorial: §2.18, "Fed through `desired.v1`".** After "once in an
instance", two sentences: "Its instance and desired.v1's run are the
same thing. A re-mint is a restart (§2.12), which begins a new run, as
desired.v1 §2.16 says." `desired.v1` §2.16 says the same from its side:
"For a `config.v1` owner a run and an instance are the same thing".

**Evidence.** `desired.v1`'s scenarios gain §12, "A `config.v1` owner's
re-mint is a restart", on this text's scenarios' owner `lab/rf0`. It
states what §2.12 lets the reference do, refusing the re-mint while it
runs, and that the restart acts on the bound version again.

**How "no rule changed" was checked**, as for 0.7, with the tool of
#935's third part. This text's 39 keyword sentences are unchanged, and
so are the scenarios. The two new sentences hold no keyword, and state
what §2.12 and §2.18 already said of an instance. No fixture moved.

**The figures.** This text's mean went from 17.95 words to 17.92.
`spec/.prose-baseline.json` is lowered to it.

**Deliberately not changed.**
- **No rule**, and no section number, label or anchor.
- **§2.12's re-mint**, and the reference's refusal of one while
  `config.v1` runs.
- **Written against core 0.28**, still.

## 0.7 — 2026-10-30: editorial: round 86's F-329 to F-331, no rule changed (#935)

zk2py round 86 (PR #959) read 0.6 cold, beside core 0.62 and
`observer.md` 0.6. It found that 0.6 changed no rule, and filed three
findings against this text, F-329 to F-331, all hard to read. This is
#935's fourth part. Each rewrite is the finding's, and keeps its
keyword, condition, scope and evidence.

**Editorial: round 86's hard-to-read findings.**
- **F-329, §2.3's "Two keys, one revision".** "Never a pair" and "pairs
  them" named two things, and "both" and "them" had two antecedents. "The
  status is the view's projection" read as always true, since §2.19 asks
  it of every status. It is three sentences now. `instance` and
  `revision` never name one version of the two documents. A reader that
  reads the view and the status takes them together only when the status
  it read is the projection of the view it read. Otherwise it takes each
  by itself.
- **F-330, §2.13, persist's first refusal.** "So" stood for the refusal
  the item opens with, "its request's type included" read as part of the
  refusal, and "(below)" pointed past three bullets. The item is two
  sub-items now, each of two sentences:
  - an owner with no layer does not expose `persist`, and the core
    refuses the call before any handler runs, so before it checks the
    request's type ("No persisted layer", below);
  - a layer that cannot be written now is refused the same way by the
    handler, before its other refusals and the request's type, so the
    refusal does not depend on whether the layer was ever there.
- **F-331, §2.18's "A delete".** "A refused document's aside" left its
  noun out. Each parameter named by a document the owner acted on goes
  back to its startup value, and a sentence of its own says that a
  document it refused counts for none: it applied nothing of it. That is
  the reading the finding took, and the only one that leaves no
  converged value standing after the delete. `desired.v1` §2.16 had the
  same phrase, and its text 0.9 says it the same way.

**How "no rule changed" was checked**, as for 0.6. This text's 39
keyword sentences are unchanged, and so are the scenarios. The three
rewrites hold no keyword. They were diffed sentence by sentence and read
beside their old text. No fixture moved: `validation.json` pins the
order of F-330's refusals.

**The figures.** This text's mean went from 18.08 words to 17.95.
`spec/.prose-baseline.json` is lowered to it.

**Deliberately not changed.**
- **No rule**, and no section number, label or anchor.
- **Written against core 0.28**, still.

## 0.6 — 2026-10-30: editorial: inline history taken out of the rules and long sentences split, no rule changed (#935)

The rules carried their own history, as the core's did before core 0.60
(#935, epic #921 Track B). A rule named the version that made it and the
finding that caused it, as in "(text 0.3, F-114)". This changelog and the
core's already hold that history. So the text now states each rule and
cites its evidence, and nothing else. This is #935's third part, beside
`freshness.v1`, `health.v1`, `hostid.v1` and `link.v1`.

**Editorial: inline history taken out of the rules, no rule changed.**
- **This text's versions.** "(text 0.3)" is gone from §2.3, §2.9, §2.12,
  §2.14 and §2.18. So are "(text 0.3, F-115)" in §2.5, "(text 0.3,
  F-114)" and "(text 0.4, F-171)" in §2.18, and "(text 0.5)" in §2.18
  and §5's last row.
- **A reason kept.** §2.18 opened with "(config.v1 text 0.4: an owner fed
  through `desired.v1` acts as its §2.7 says, below; text 0.5, F-182:
  …)". Its reason is a sentence of its own: "An owner fed through
  `desired.v1` acts as its §2.7 says (below)." F-182's note was about the
  tag itself, and went with it.
- **Another tag in §2.18.** "(config.v1 text 0.4, F-172)" is gone from
  the report's mapping, and "(its text 0.3)" from the citation of
  `desired.v1` §2.16.
- **The core's versions.** "(core §5.1, 0.28)" in §2.16 and "(core §2.7,
  0.28)" in §2.17 cite the section alone. "(0.28)" is gone from §2.13's
  sixth refusal.
- **§0's references.** "(the binding, #623)" is "(the binding)". The
  references to the architecture are listed in another order, "its §4.8
  and §4.10, its §0.2 and its decisions D11 and D12". The check reads a
  `0.N` before a comma as a version, and "§0.2," was one.
- **Appendix B.** "(text 0.3; 0.2 said review)" is gone from the fourth
  kind.
- **The scenarios.** Their opening names the reference's tests without
  "(#768, CB)" and "(#768, CC)".

**The long sentences, split.** The five over 50 words:
- **§2.5, the core's refusals,** are a list of four, each with its
  refusal.
- **§2.5, "Why this order",** is a list of five, in the same order.
- **§2.18, "Fed through `desired.v1`",** is three sentences: whom it
  binds, the act on each version, and the adoption.
- **§2.18, "A delete",** is three sentences: the revert, what it puts
  back, and how.
- **Appendix B's fourth kind.** The parenthesised reason follows a colon,
  and "So a fourth kind is a new major" is a sentence.

The MUST that follows §2.5's list said "the first of these", which would now
read as the list above it. It says "the first of the checks below", the
table it always meant. The rest hold no keyword, and keep their
conditions and scope.

**Nothing moved to an appendix.** No rule held a measurement.

**How "no rule changed" was checked**, as for core 0.60 and 0.61.
- **The method.** Every sentence holding MUST, MUST NOT, SHOULD, SHOULD
  NOT, MAY or RECOMMENDED was extracted before and after. Each was keyed
  by section, and the two sets diffed.
- **This text.** Both sets hold 39. 38 are unchanged: every tag sat in
  a sentence with no keyword, or in a run-in label. §2.5's MUST names
  the checks below, as said above.
- **The scenarios.** Their 76 such sentences and Expected lines are
  unchanged.
- **The rest.** The rewritten sentences hold no keyword. They were read
  beside the others. No fixture moved.

**The figures.**
- **This text:** tags from 19 to none, sentences over 50 words from 5 to
  none, and a mean from 18.74 words to 18.08.
- **`scenarios.md`:** a mean from 11.19 to 11.16.

`spec/.prose-baseline.json` is lowered to them.

**Deliberately not changed.**
- **No rule**, and no section number, label or anchor.
- **Appendix A**, which is history.
- **Written against core 0.28**, still, and the header's "uses
  `freshness.v1`, text 0.3".

## 0.5 — 2026-10-24: a delete fed through `desired.v1` (#840, DC; #609)

`desired.v1`'s runtime (#840, DC: `zenkey::desired`, whose
`ServiceBuilder::desired_config` feeds an owner through `desired.v1`'s
reading) settled what 0.4 left to it: what a delete reverts an owner to.
`desired.v1` §2.16 (its text 0.3) states the rule; this text says what
the owner's view and status carry after it. zk2py's round 53 (PR #845)
read 0.4 cold, and filed F-182. Still written against core 0.28. Every
fixture is unchanged: a delete is `desired.v1`'s `order.json`'s, and the
revert is the runtime's test (`zenkey/tests/profile_desired.rs`,
`config_v1_as_a_target`).

**Changed.**
- **A delete** (§2.18). An owner fed through `desired.v1` reverts, on a
  delete it acts on, each parameter a document it acted on in this
  instance named, a refused document's aside, to its startup value (the
  persisted layer's, else the startup file's or the default, §2.12),
  through one `set` without a window per group, as converging does. Its
  view and its status carry no `desired` after it: no document is bound.
  §5's "not asked" names the case.
  - **Why the startup value.** The values a document converged are
    runtime changes (§2.12), which a restart rolls back to exactly these:
    a delete is the document's end, not the process's, so it undoes what
    the documents did and nothing else. A value an operator's `set`
    changed that no document named is not the delete's to undo, and a
    persisted value is a startup value, so it stays.
  - **Why no `desired` after it.** `DesiredReport` reports a document;
    with none bound, the owner converges no desired state, which is what
    an absent member says. Keeping the last document's report would show
    a revision as converged whose values were just reverted. `desired.v1`'s
    Report, where the owner's application puts one, says `reverted`.

**Answered.**
- **F-182, "(text 0.4)" read as `desired.v1`'s version** (§2.18). The
  marker after the link to `desired.v1` was this text's, which reads as
  the linked profile's. It now follows "config.v1 text 0.4", and so does
  the one on the mapping (F-172). A wording fix: no rule changed by it.

**Deliberately not changed.**
- **`DesiredReport`'s outcomes.** No `reverted` is added: the type is the
  standard contract's, and a new outcome would be a new revision of it for
  a fact an absent member already states.
- **A revert is never refused.** No startup value is a reach, contract or
  sensitive one a document could name, since a refused document's
  parameters are not reverted; a revert whose `set` is refused is
  `failed` in `desired.v1`'s words, the groups before it restored.

## 0.4 — 2026-10-24: a document fed through `desired.v1` (#840, DB; #609)

`desired.v1` exists now (its text 0.2), and states this profile's §2.18
as the rules of one document type, `DesiredConfig` (its §2.16). zk2py's
round 52, reading `desired.v1` 0.1 cold, found the two texts disagreeing
in one case and leaving the mapping half said (F-171, F-172); the answers
are #840's coordinator's. Still written against core 0.28. Every fixture
is unchanged: no rule here needs one, the author's being shown by
`scenarios.md` §12, whose every document moves its revision, and the
owner's by `desired.v1`'s `order.json`.

**Answered.**
- **F-171, once per revision against once per version** (§2.18).
  `desired.v1` §2.7 tells two documents apart by their content, this text
  by their revision; they disagreed when an author changed `values` and
  kept `revision`.
  - Now an owner fed through `desired.v1` acts as its §2.7 says: on each
    version once in an instance, adopting without an act a version whose
    document equals the last one it acted on or adopted.
  - A `DesiredConfig`'s author MUST move `revision` whenever `values`
    change, so that the two rules never diverge: "once per revision" then
    reads as `desired.v1`'s once per version, and a revision put again
    unchanged is adopted. A document that breaks the author's rule is
    acted on, as `desired.v1` §2.7 says.
- **F-172, the mapping onto `desired.v1`'s Report** (§2.18). The pointer
  of a refusal is `/values/<group>`, then `/<parameter>` when the refusal
  names one, each name escaped as RFC 6901 says; `desired.v1` §2.16 lists
  `busy` and `device-refused`, `failed`'s codes, beside the refusals'.

**Deliberately not changed.**
- **What a delete reverts an owner to,** which `desired.v1` §2.16 leaves
  to this text: the runtime that feeds an owner through `desired.v1`
  (#840's DC) is where it will be settled.
- **The report's own type.** `DesiredReport` keeps its members and carries
  no stamp; `desired.v1` §5 does not read it, and §5 here answers it.
- **The order of refusals and the codes,** unchanged since 0.1.

## 0.3 — 2026-10-18: round 29's two findings, and the four points 0.2 left open (#768, CC; #609)

zk2py's round 29 read 0.2 cold and passed every fixture (1240 of 1240)
and every scenario section, §1 to §14, against its own owner and against
the Rust owner example's `--config`; the live runner passed 423 of 423,
and the order of refusals matched the Rust owner's on all 37 probes. It
filed two findings, F-114 and F-115. 0.2 also left four points to the
maintainer. Each is decided here the way the text's rules point, and one
that is better left to the owner says so. Still written against core 0.28.

The evidence is now `validation.json`, 114 cases, and `lifecycle.json`, 27
cases. Seven `validation.json` cases were written by hand and pass as
written; the new `lifecycle.json` case was blessed from the model (its
reason: a new case) and read step by step: the first `set` with key `k2`
applied at revision 1 with its event; the same request with `"dry_run":
false` answered that first answer with no act and no event; the same
with `"dry_run": true` refused `invalid_request` on `/idempotency_key`.
No case that existed changes.

**Answered: the two findings.**
- **F-114, a bound desired document after a restart** (§2.18, §2.12). The
  binding is the deployment's, and survives a restart; the values the
  document converged were runtime changes, which the restart rolled back.
  So the new instance acts on the document bound to it as the first did,
  converging the same revision again, and its view and its status carry no
  `desired` until it has acted: a new instance knows nothing of the old
  one's report. §5's "not asked" for no `desired` member now names that
  window. That is zk2py's reading.
  - **The reference already behaved so** for an application that hands the
    document to the new instance (`Configuration::set_desired`, an instance
    acting on each revision once). The owner example did not: its binding
    is its standard input, and `config restart` dropped it. It now carries
    the document to the new instance (`Configuration::desired_document`,
    new), and `zenkey/tests/owner_example.rs` restarts after a convergence
    and sees the same revision converged again, at revision 1 of the new
    instance.
  - No fixture: converging is not a step of `lifecycle.json`, and a
    restart's binding is a deployment's; the owner example's test pins it.
- **F-115, a request member that JSON Schema reads as an integer and the
  core does not** (§2.5, "A request outside its type"). `confirm_s` or
  `expected_revision` written `30.0` or `3e1`, or beyond the unsigned
  64-bit range, is outside the request's type, refused `invalid_request`
  before row 1, in the bytewise order of the member names. A value in
  `values` stays as 0.2 read it: `2.0` is a `ParamValue` row 11 refuses
  against its parameter's kind, because only row 11 knows the kind, while
  each of the request's own members has one type. Both implementations
  already refused these at decode, which the text now says.
  - A member of the wrong JSON type (a `dry_run` that is not a boolean, an
    `answer` other than `view` or `status`) is named in the same list.
  - **A control request's members in bytewise order** (§2.10 said "as §2.5
    says of a set"): `answer`, then `confirm_s`, then `token`. The model
    checked `token` before `confirm_s`, which no case had distinguished; it
    now takes them in the bytewise order. `zenkey_model::config` gains
    `decode_set`, `decode_control`, `validate_set_json` and
    `validate_control_json`, the request's own type checked from the body
    as it arrived, and the fixture runner reads every case through them.
  - `validation.json`: seven cases. `confirm_s` written `30.0` before an
    act in flight; `expected_revision` beyond 64 bits before no such group;
    `expected_revision` `4.0` before a `values` fraction; a `dry_run` of
    `"yes"` before row 5; an extend with `confirm_s` 0 and an empty token
    (`confirm_s` first); a confirm with an unknown `answer` and an empty
    token (`answer` first); an extend with `confirm_s` written `60.0`
    before an act in flight.

**Decided: the four points 0.2 left open.**
- **A hot group left part applied** (§2.9). The refusal is still
  `device-refused`, starting no change, minting no token and publishing no
  event: the profile's changes are the ones a `set` started. An owner whose
  device can be left part applied restores what was applied before it
  answers, once, as an undo restores; a restore that succeeds is no act.
  One that fails leaves the read-back the truth, moves the revision by one
  (the running values moved, §2.3), and SHOULD be reported in the owner's
  own interfaces (`health.v1`). **How** it restores is deliberately the
  owner's, as an undo's means are. The reference's device contract is
  "whole or not at all", so nothing in it changes.
- **A re-mint while `config.v1` runs** (§2.12, §2.3, core §1.5). A re-mint
  is a new instance, and a new instance starts from its startup values. So
  an owner re-mints while `config.v1` runs only with its device running
  them: nothing pending, every runtime change of the instance undone or
  persisted (a persisted value is a startup value). The reference refuses
  the re-mint, the simplest owner that keeps the rule. A ROS 2 bridge that
  re-mints when a node's parameters change (Appendix B) keeps it the same
  way.
- **A converged revision after a later `set`** (§2.18). Each revision is
  acted on once in an instance, whatever its outcome: a later `set` that
  changes a value the document names does not make it converge again, and
  `converged` now says what was true when the owner acted ("was the running
  value"). A desired document is not a lock on the configuration; a tool
  that wants to know whether one still holds compares it with the view. Both
  implementations already acted once per revision. `desired.v1` may add
  drift; this text does not.
- **"An equal request"** (§2.14). Equal as decoded: a member at its default
  is the member absent, so `"dry_run": false` and no `dry_run` are one
  request, as the model read it; every other member, and each value of
  `values`, compares as the JSON value it is. zk2py compared the members as
  written, and changes. `lifecycle.json`: one case (above).

**Corrected.**
- **Appendix B's fourth kind.** 0.2 said a `oneOf` branch added to
  `Parameter` is a review; core §9.8 classifies it breaking (spike S7: a new
  writer sends the new variant, an old reader refuses it). A fourth kind is
  a new major of the contract. Found while CC added the doctor's checks,
  whose closed list of ids hit the same rule in `zenwatch.v1`.

**Deliberately not stated.**
- **Whether a re-mint publishes anything for the old instance's pending
  change.** §2.12's last bullet already lets an owner that keeps a record
  publish what it knows as a change of the new instance; a re-mint is no
  different.
- **Drift of a converged document.** No outcome reports that a later `set`
  changed a value a document names: that is `desired.v1`'s, when it exists.

## 0.2 — 2026-10-18: the cold reader's findings, and what the runtime settled (#768, CB; #609)

Two readings of 0.1 met here. The spec-only implementation read it cold
(zk2py round 28, PR #774): every fixture, 291 of 291, and every scenario
section, §1 to §14, passed, and it filed seven findings, F-107 to F-113.
The runtime (`zenkey::config_v1`, #768's CB) wraps `zenkey_model::config`'s
owner over an application's device, and runs §1 to §12 on in-process
routers. Building it found three more places where 0.1 left a reader to
infer. Written against core 0.28, which answers the four core questions
CA raised (`../../CHANGELOG.md`).

Each answer is stated in the text, and pinned by a fixture case where a
fixture can pin it. Two answers change the model, F-107's order and
F-111's persist, and no case that existed before changes: the new
`validation.json` cases were written by hand and pass as written, and the
two new `lifecycle.json` cases were blessed from the model and read step by
step (below). The evidence is now `validation.json`, 107 cases, and
`lifecycle.json`, 26 cases and 131 steps; the other three files are
unchanged.

**Answered: the seven findings.**
- **F-107, a value outside `ParamValue`** (§2.5). `SetRequest.values` is a
  map to `ParamValue`, a boolean, an integer or a string. A decode that
  holds the schema refuses `null`, a fraction, an array or an object
  before row 1, while 0.1 listed `null` under row 11. An owner cannot
  choose: one whose runtime checks the request against the schema has
  refused it before any handler. So every owner refuses such a value
  before row 1, as outside the request's type. `2.0`, `2e0` and an integer
  beyond 64 bits are integers to JSON Schema, so of the request's type,
  and row 11 refuses them against the parameter's kind, as 0.1 said.
  - **Several faults at once** are taken in the bytewise order of the
    member names, `values` last, and in `values` in the bytewise order of
    the parameter names. That is zk2py's guess for the order among
    members, now stated. The model's order was `confirm_s`, `token`,
    `idempotency_key`, so the two orders differed only for a request with
    both a bad token and a bad key, which no case had. It changes to the
    bytewise one.
  - It overturns zk2py's guess for the values themselves, which left
    every value to row 11.
  - `validation.json`: eight cases. `null` before row 3, a fraction before
    row 1, an array before row 5, an object before row 4, `2.0` after row
    4, an integer beyond 64 bits after row 3, `idempotency_key` before
    `token` and `values`, and the first bad value by name.
  - The fixture's own description says where the type ends.
- **F-108, an empty change** (§2.5, §2.3, §2.11). 0.1 said an empty
  `values` "applies nothing to the device" and that its revision is "as
  any other's", while the revision counted "acts that moved the running
  values". The model, and zk2py's guess, make its apply an act with no
  values: the device is called, the revision moves, a token is minted, and
  the event carries no edits. Under a window, its undo has nothing to
  restore, so no act is made, as §2.11 says of any change with nothing
  applied.
  - The text now says so, and §2.3 counts "the owner's acts on its running
    values", an empty apply included.
  - Rejected: no act at all. A revision that moved without an act would
    break §2.3's "at nothing else", and one that did not move would break
    "as any other's".
  - `lifecycle.json`: a new case. An empty hot change without a window, one
    under a window then cancelled with no act, and an empty reach change
    applied at its `apply_at`, then confirmed.
- **F-109, a value not read back** (§2.3, §2.11). Its `source` is absent
  too: both are unknown. `lifecycle.json`'s case 4 already pinned it, and
  zk2py read it from there.
- **F-110, the edge of the rate's hour** (§2.17). An event published
  exactly an hour before no longer counts. That is core §2.7's span: "two
  instants exactly one span apart are not within one span". Case 19
  already pinned it, and zk2py read it from there.
- **F-111, persist under a pending change** (§2.13). 0.1 accepted it, as
  `validation.json` does, and said each parameter the last change set then
  reads `source: overlay`.
  - **A bug in the model, found by the finding.** The model wrote the
    *running* values of the parameters the last change set. When a pending
    change had set one of them since, it persisted the pending change's
    value, never confirmed: a restart would bring back a change §2.12 makes
    a rollback. It now writes the values the last change set, as it set
    them, which is what "writes the last change" says.
  - **After it**, as zk2py guessed:
    - a parameter that an applied group of the pending change holds keeps
      its value and source, and shows the value written as `startup`;
    - undone, it returns to its value before the change at `source:
      overlay` when that is the value written, not at the stale source
      §2.11 would otherwise restore;
    - a parameter only a reach group not yet applied set still runs the
      value written, and reads `overlay` at once.
  - `lifecycle.json`: a new case, with both branches and a restart after
    each.
- **F-112, pairing the view and the status** (§2.3). The revision counts
  acts, not versions of the documents. An arm, a join, an extend, a
  confirm, a cancel with nothing applied, a persist and a desired report
  each re-put both at the same revision. So `instance` and `revision` name
  the running values, never a pair.
  - A reader pairs the two only when the status is the view's projection,
    and otherwise takes each by itself, judged by its own freshness. That
    is zk2py's reader.
  - An owner SHOULD put the view first, then the status. The reference
    and zk2py both do.
  - No fixture: pairing is a reader's, and `ConfigStatus::of` already
    pins the projection.
- **F-113, a starting reach change its device cannot apply in time**
  (§2.8, §2.9). Row 13 refuses a join only, and 0.1 required no more of the
  floor than 1 s.
  - Now an owner MUST keep its floor above the longest delay its device
    states for a reach `apply_at`, so every change it starts can apply
    before its deadline. Row 13 stays a join's: a join keeps a deadline
    that may have come closer than the floor.
  - The model already refused to start an owner whose `apply_after` is not
    below its floor, and zk2py refuses to construct one: both are the
    rule.
  - Rejected: a row refusing the starting `set`. It would refuse every
    reach change of such an owner, a fault of its configuration, at call
    time, one caller at a time.
  - No fixture: an owner's construction is no call.

**Stated: what the runtime settled.**
- **A persisted layer that cannot be written now is refused before the
  request's type** (§2.13, row 1). 0.1 said "the same way, first of the
  handler's refusals", while §2.10 says a request outside its type is
  refused "first". `validation.json` pins "no persisted layer" before the
  request's type, and the model checks the layer first. "The same way"
  now says so, and a caller gets one refusal whether the layer is absent
  or unwritable.
- **The rate holds across a restart** (§2.17, a line in §2.12). Core 0.28
  states it for every rated event (§2.7). `events/change` is one member per
  service, so a restarted owner counts its earlier instances' events, from
  a record of their instants that it keeps across the restart, as it keeps
  its persisted layer. The reference takes the record from the application
  (`Startup::events`, filled from `Configuration::published`).
- **Converging waits for an act in flight too, and claims no actor**
  (§2.18). One act at a time (§2.7) already holds a converging `set` back
  while another act is in flight, as a pending change does. A converging
  `set` is the owner's, not a call, so §2.17's "absent when it carried
  none" leaves its event without `actor` and `request_id`.
- **The core's words** (0.28): `forbidden` is core §5.2's refusal by a rule
  of the owner's own (§2.13, row 6), and an owner may answer `unavailable`
  from its handler for one member of an operation it exposes, which is
  §2.16's allowlist, group by group.

**Deliberately not stated.**
- **A hot group's device left part-applied** (§2.9: "an owner whose device
  can be left with part of a group applied reads the device back"). The
  model reads a refused hot apply as nothing applied: no change, no token,
  no event, as §2.9 says of a refusal. What the view shows, and whether a
  change starts, when a hot apply leaves part of its group applied is not
  settled. The reference's device contract is "whole or not at all", and
  the question goes to the maintainer.
- **A re-mint while the configuration runs.** §2.3 restarts the revision
  in each instance, and §2.12 rolls a restart back by construction, since
  the process starts again. A re-mint within one running process (core
  §1.5) would restart the revision while the device still runs the old
  instance's values. The text does not say whether an owner may re-mint
  so. The reference refuses it while `config.v1` runs, and the question
  goes to the maintainer.
- **A converged document after a later `set`.** "It tries a failed
  document again when its revision changes" leaves open whether an owner
  converges a converged revision again when a later `set` changes a value
  it names. The reference and zk2py both act on each revision once,
  whatever its outcome. The text keeps its words until `desired.v1`
  decides.
- **"An equal request"** (§2.14). zk2py compares the members as written,
  so `dry_run` absent and `dry_run: false` differ. The model compares the
  decoded request, where they are equal. Neither reading changes any
  fixture, and no finding raised it. It is left for the next round, named
  here so that it is not lost.
- **`busy`'s token in a detail.** Core 0.28 keeps a detail on `app` alone,
  so the token stays in the message for a person, and in the view and the
  status for a program, as 0.1 decided.
- **The scenarios.** Unchanged: §1 to §12 run as `zenkey`'s
  `tests/profile_config.rs`, one test per section. §10's 300 s are the
  owner's clock moved, which is what the step observes.

## 0.1 — 2026-10-18: the first text, draft (#768, CA)

`config.v1` is the fourth profile of #613, after `hostid.v1`,
`freshness.v1`, which it uses, and `health.v1`. Architecture r4 §0.2 says
it takes zenoh-modem's semantics whole, and #623's binding
(`examples/zk2/zenoh-modem/config.v1-binding.md`) sketched its contract.
This text gives it rules, its standard contract, and its evidence, and is
written against core 0.27. The maintainer's decisions on #768 are stated
here as rules.

**Stated.**
- **The contract** (§3): [`config.v1.toml`](config.v1.toml) with its JSON
  Schema types in [`schemas/config.json`](schemas/config.json), revision
  1.0, `sha256:727ff009…`, published in
  [`../.history/config.v1/`](../.history/config.v1/). `state/view` and
  `state/status`, both `freshness.ttl_s = 60`; `@op/set/{group}` (16
  groups), `confirm`, `cancel`, `extend` and an optional `persist`; the
  event `change`, `burst(600/h)`, `7d`. No operation is idempotent, and
  none fans out. `SetReply` and `ControlReply` are discriminated `oneOf`s,
  each branch requiring a member no other has.
- **Who implements it** (§2.1), **the served schema** (§2.2), **the
  read-back** with each value's source and startup value, the revision and
  the instance, put before the tokens (§2.3), and **the three classes**
  (§2.4).
- **One order of refusals** for `set` (§2.5), from the core's own to the
  device, with core §5.2's envelope and `ConfigError{restart-required,
  device-refused}`; and for the control operations (§2.10) and `persist`
  (§2.13).
- **Changes and tokens** (§2.6), **one pending change, joining, `busy`,
  and one act at a time** (§2.7), **the window and the floor** with time on
  the wire (§2.8), **hot and reach** with `apply_at` before the deadline
  (§2.9), **confirm, cancel and extend** (§2.10), **the undo, once** (§2.11),
  **a restart is a rollback and a new instance** (§2.12), **persist**
  (§2.13), **idempotency keys for 300 s** (§2.14), **sensitive values**
  (§2.15), **the startup allowlist** (§2.16), **the change event** and its
  rate (§2.17), **desired state** (§2.18), **the compact status** and
  constrained faces (§2.19), **device-as-service** (§2.20), and **access
  control** (§2.21).
- **What a tool may conclude** (§5), the changes against RFC 05 §5.1
  (Appendix A), and the adopters: zenoh-modem, the reference, and ROS 2
  parameters (Appendix B).
- **Evidence:** `conformance/validation.json` (99 cases),
  `conformance/window.json` (18), `conformance/lifecycle.json` (24 cases,
  113 steps), `conformance/desired.json` (28), `conformance/redaction.json`
  (9), and fourteen scenario sections, twelve the runtime's and two a
  deployment's and a tool's. `zenkey_model::config` runs every fixture.

**Decided on #768, before the text** (the maintainer's, not reopened
here): zenoh-modem's semantics whole; the resources above, each act its
own `@op`; `SetReply` as `{applied}` or `{pending}`; no operation
idempotent, `idempotency_key` kept 300 s, every operation
`fanout = "forbidden"`; the window as `max(confirm_s, floor)`, with the
floor and a per-group `writable` in the view; the errors mapped by the
binding's §5; a restart as a new instance; desired state refused at the
server; attribution as O7's, claimed only, with an optional
`claimed_source`; and three defaults: control operations answer the view,
or the status through `ControlReply` when asked; the change resource is an
event, `burst(600/h)`, `7d`; `apply_at` is the device's to state.

**Decided here, where the record was silent.**
- **`busy` names the token in its message, not a detail.** The binding's
  §5 and the decisions on #768 put the token "in the detail", and core
  §5.2 carries a detail on `app` alone: a tool refuses a detail on any
  other code. A program reads the token from `pending` in the view or the
  status, which it can GET; a person reads it in the message (§2.5, §2.7).
- **`persist` of the pending change is `busy`.** RFC 05 v1.50 let
  `persist` take the pending token, and its own rule makes a restart roll
  a pending change back: a persisted, unconfirmed change would come back
  after a restart. `persist` takes the last change alone (§2.13).
- **`persist` of a change that set a sensitive value is `forbidden`.**
  zenoh-modem refuses it (the binding's §4); the core's `forbidden` is the
  code for an act refused by rule rather than by the request's form or the
  device.
- **`persist` is optional**, so an owner without a persisted layer says so
  in its descriptor, with cause `config` (core §3.3, O3), and a tool sees
  it before it calls.
- **The order of refusals** (§2.5): an act in flight, then an idempotency
  key, before the schema; the schema before the allowlist; the pending
  change before the request's guards; the guards before the values, taken
  in bytewise order; the rate and a reach join's deadline before the
  device. A retry comes before the `busy` its own first attempt would
  cause.
- **One act at a time,** and `busy` meanwhile (§2.7): a confirm racing the
  deadline's undo is told, never applied half.
- **The deadline belongs to the undo** (§2.11): a confirm received at the
  deadline is too late, `busy` until the undo has run, `not_found` after.
- **The revision counts acts** that moved running values (§2.3), and
  restarts at 0 with each instance; the view and the status carry the
  instance, since the revision crosses faces where presence does not
  (core §1.5).
- **`startup` is what a restart would give** (§2.3): the persisted
  layer's, else the file's, else the default. RFC 05's "its startup value
  where the two differ" did not say which layer.
- **A reach apply that fails** after its reply undoes the change at once
  (§2.9), and **an undo with nothing applied** is no act (§2.11).
- **Joining**: a hot group applies at once, a reach group at its own
  `apply_at`, which must precede the deadline, else `busy` until the
  caller extends (§2.7, §2.9). A group may join twice; the undo restores
  each parameter to its value before the change.
- **Edits carry their group** (§2.17): a joined change spans groups, whose
  parameter names may repeat. An event is attributed to the `set` that
  started its change.
- **The event's rate** is kept by refusing `busy` a `set` that would start
  a change while 600 events fall within the last hour; with one pending
  change at a time, no change's end event can break it (§2.17).
- **An idempotency key keeps refusals too**, from §2.5's row 3 on, and a
  key reused for another request is `invalid_request` (§2.14). A retry
  that meets its own first attempt's act in flight is `busy`, and the
  attempt's answer is kept when the act ends: a refusal sent before the
  owner reads the key is not kept.
- **An integer is written without a fraction or an exponent** (§2.5), as
  core §3.3 reads one in a descriptor: stricter than JSON Schema 2020-12,
  for which `2.0` is an integer, and an owner's further check that core
  §5.1 allows.
- **Desired state**: a `DesiredConfig` shape for authors, refused whole
  with the first problem in a stated order, converged by `set`, and
  reported as `desired` in the view and the status (§2.18).
- **Time on the wire** is RFC 3339 in UTC, the owner writing milliseconds
  (§2.8), as v1's `apply_at` was a string.
- **`service` replaces v1's `resource`** in the view and the event: in zk2
  a resource is a contract's template, and the configured resource is the
  service.

**Deliberately not stated.**
- **No core amendment.** Core §7.3's `oneOf` already expresses the
  discriminated unions of architecture D11: no discriminator keyword is
  needed, since each branch requires a member no other branch has. Core
  §8.2 already lets a profile make put-before-tokens a MUST, and core §2.7
  already binds the owner to the event's rate.
- **No upper bound on a window,** and no maximum number of idempotency
  keys: the rate bounds the keys to 50 within 300 s.
- **No `answer = "status"` for `set`.** `SetReply`'s branches were
  decided; a reach `set`'s reply is already small, and a third branch is a
  later minor (core §9.8 classifies a `oneOf` branch added as a review).
- **No idempotency key for control operations**: the caller reads the last
  change instead (§2.10, §5).
- **No guard of `expected_revision` across instances:** the revision
  restarts with each instance, and a caller that read another instance's
  view sees it in the `instance` it read.
- **No float, byte or array kind** (§2.2; Appendix B's ROS 2 doubles).
- **No runtime and no tool here.** The runtime and the owner example are
  #768's CB, zenctl's `config` verbs and `check conform` its CC, zengui's
  Config tool its CD. They run `scenarios.md` §1–§12 and §13–§14.
