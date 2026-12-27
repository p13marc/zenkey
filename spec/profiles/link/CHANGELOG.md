# `link` changelog

Versions of the texts of [`v1.md`](v1.md) (`link.v1`) and
[`v2.md`](v2.md) (`link.v2`). Each entry records what changed, what
deliberately did not, and why. A breaking change is a new major, a new
file, never an entry here ([`../README.md`](../README.md)). An entry
headed `link.v2 0.N` is `v2.md`'s, and one headed `0.N` alone is
`v1.md`'s.

## link.v2 0.49 — 2026-12-27: §2.1, §2.3, §2.4, §2.15, §2.19, §2.24: a local limit may keep the last value (`keep_last`), and `zm-1.10.2-r10` is a binding of its own (#1332)

Zenoh's downsampling passes the first put of an interval and drops the
rest. The last value of a burst never crosses: a vehicle that stops can
leave the ground with an old position. zenoh-modem's fork adds an option
to a rule, `keep_last`, from `zm-1.10.2-r10` (zenoh-modem#500). A `limit`
entry took `key` and `interval_s` alone. Written into a router's file by
hand, the option was lost when the block was generated again, and the
check refused the file for a field it did not know.

**What changed.**
- **§2.1, §2.24: `keep_last` in a `limit` entry,** a boolean, `false`
  when left out. A generator writes `keep_last: true` on that key's rule
  of `<face>:local`, and on no other rule.
- **§2.4 lists `zm-1.10.2-r10`:** `zm-1.10.2-r3`'s link protocols and
  defaults, and the option. `zm-1.10.2-r4` to `zm-1.10.2-r9` read as
  `zm-1.10.2-r3`, as before. `zm-1.10.2-r11` and each later one reads as
  `zm-1.10.2-r10`.
- **`keep_last_unsupported`,** an error: `keep_last = true` under any
  other binding, at the key. Stock zenoh refuses a file with a field it
  does not know, and so does the fork before that release.
- **§2.3:** a rule of `limits` carries `keep_last` where its entry states
  it true.
- **§2.15:** the comparison reads the option. A router's rule that states
  it under a binding without it draws the same code, `false` too, and is
  not the plan's. A link.v1 policy's check has the comparison alone.
- **§2.19:** the table gains `zm-1.10.2-r10`'s column, which is
  `zm-1.10.2-r3`'s. The reference reads a file that states `keep_last` as
  data under every binding.
- **§2.24, said and not new:** a key that `deny` includes never crosses,
  whatever its limit.

**What did not.**
- **A policy that states no `keep_last`** plans byte-equal, unless it
  names `zm-1.10.2-r10` or later (below).
- **A stream's own rule (§2.8)** never has the option. A stream's samples
  each stand alone (core §2.1). A value whose newest counts is a state,
  and a state crosses whole.
- **`keep_last = false`** draws no finding in a policy, and writes
  nothing.
- **A wildcard in `limit`** stays refused. The fork refuses the option on
  one too.
- **The check does not repeat the fork's own refusals** (§2.24). A
  generator writes no rule the fork refuses, and the comparison reports
  such an item as not the plan's.

**What it breaks.** A policy naming `zm-1.10.2-r10` or later was read as
`zm-1.10.2-r3`. Its plan now names `zm-1.10.2-r10` as its binding, and
nothing else of it moves. A `limit` entry whose third key is `keep_last`
was `bad_value`, and is now read.

**Why a refusal, and not the option left out.** A generator that dropped
it under an older binding would write a file that loads, and loses the
last value with no word. The policy's author asked for it by name.

**Evidence.** `v2/lints.json` holds 188 cases, 16 new (172 to 187).
`v2/plan.json` holds 103, 4 new (99 to 102). `v2/transport.json` holds
38, 1 new (37). `scenarios-v2.md` §11 runs the option on a router of the
fork, and has stock zenoh refuse the same file.

## link.v2 0.48 — 2026-12-23: Appendix B's price table holds northward on the fork (#1299)

Editorial, no rule changed. 0.42 left a `north-region` face out of the
table, for the whole key a put carries there on zenoh 1.10.2. The fork
numbers that key from `zm-1.10.2-r6` (core 0.135 §8.5). A put is then 75
bytes northward where it is 73 southward, so the table holds there within
2 bytes a put. No binding changes: a plan reads nothing of it.

## link.v2 0.47 — 2026-12-22: §2.20: a session behind the face keeps its own link's transport (#1265)

§2.20 had the session of every caller across a face run the face's
`[transport]`. An operator on a ground host reaches a vehicle through the
far router, over loopback, two hops from the face. Their tool then ran a
satellite face's lease of an hour and its batch of 271 bytes on that
loopback link, and gave a wrong port 17 minutes to answer.

- **The transport is for a session whose own link is on the face.** One
  behind it takes the face's reply and interests timeouts alone.
- **A tool tells them apart** by its endpoint's link protocol.
- **Not changed:** how long a caller waits for a reply (core §8.1), and a
  consumer's declarations across the face (§2.21).

## link.v2 0.46 — 2026-12-22: §2.1, §2.3, §2.5, §2.15: a face may have several far principals (#1282)

A face named one far principal, so a ground station's face toward several
vehicles had one subject for them all. Within it each vehicle might write
every other's keys and answer its calls. §2.5's answer, a face for each
principal, did not fit: zenoh selects a face by link protocol, and the
vehicles arrive over one.

- **§2.1:** `far` may be an array, an entry for each principal with its
  `region` and `owners`, or its `devices`. A string reads as it did, and
  an array of one entry reads as the string.
- **§2.5:** every deny of the face goes into each one's policy, and the
  enrollment's own denies then separate them. A generator refuses an
  entry the enrollment disagrees with.
- **`far_shared`,** a warning: a principal no session over the face can be
  told by, a user name where the near router opens, or a CN over a link
  with no certificate.
- **§2.15:** the checks read each. A subject that names two is
  `near_subject_on_face`.
- **Not changed:** `refuse_calls` stays the face's, for every one of its
  far principals.

`v2/lints.json` holds 172 cases, 9 new (163 to 171). `v2/plan.json` holds
99, 5 new (94 to 98). `scenarios-v2.md` §10 runs a face with two.
`link.v1`'s `lints.json` holds 130 cases, 1 new (129): an array `far` is
one value there, and names nobody.

## link.v2 0.45 — 2026-12-22: §2.5, §2.15: a check reads the router's region and an unplanned gateway (#1269)

A `north-region` face's pair is the near router's `region_name` and the
far router's `gateway.south`. No check read the first, and the second was
read only where the plan has a gateway. A router that lost its name in a
hand merge passed. Its far router then took it for one of its own region,
and each side learned of every router of the other's.

- **§2.15:** a tool MUST report a `region_name` that is not the plan's,
  and a `gateway.south` in the file of a router whose plan has none.
- **Not a finding:** a region name the plan does not state, and a list
  that spells `auto` out.
- **Still read by no check:** the router's `id`, its link weights, and a
  `gateway` with no `south`. None of them says how a far router is held.

- **§2.5, corrected:** "no link state crosses the bearer" between two
  regions was wrong. The far router takes part in the region it holds
  south, so that region's link state crosses. Its own region's does not.
  Scenario §8 finds a router of each side on the link, or not.

`scenarios-v2.md` §8 runs a router that lost its name. No fixture changed:
the comparison is with a router's file.

## link.v2 0.44 — 2026-12-22: §2.1, §2.24: a face states the deployment's own keys (`local`, #1275)

A router at a billed face carries keys that are not zk2's. A deployment
that denied or slowed them wrote its rules into the router's file beside
the generated block. The check then reported each as one the plan does not
hold, so no real deployment's router was clean, and a trunk did not mirror
them: their names crossed the face.

- **§2.24, `[face.<name>.local]`:** `deny`, key expressions denied both
  ways, one deny `local` in the plan; and `limit`, concrete keys slowed
  toward the far side, a downsampling item of their own, `limits`.
- **Outside zk2, and never namespaced.** A key that can be zk2's is
  `local_in_zk2`, by the linter, and by the generator under the
  deployment's namespace.
- **Not chosen: a wildcard in `limit`.** zenoh gives a rule one timer, so
  one put would cross among all the keys it covers.

`v2/lints.json` holds 163 cases, 7 new (156 to 162). `v2/plan.json` holds
94, 3 new (91 to 93). A policy with no `local` plans as before.
`scenarios-v2.md` §9 runs the keys over a face.

## link.v2 0.43 — 2026-12-22: §2.6, §2.9: `adv` by its widest spelling, and the calls a face refuses to send (#1268, #1273)

**§2.6, `adv` as `**/@adv/**`** (#1268). 0.39 widened `zk`, so that a
query on every `@zk` key stops at the face, and kept `adv` at
`zk2/**/@adv/**`. The like query on `@adv` still crossed, and an advanced
subscriber on a wide key sends one as it starts and at each miss. A generator now writes
`adv` as wide, on a device face too.

- **This reverses 0.39's "Not changed".** Its reason stands as a cost:
  other applications write `@adv` under their own keys, and the default
  `allow` let those cross. They no longer do. No key expression includes
  the wide query and leaves them out. A constrained face is where a
  replay costs most, and an application's samples still cross.
- `v2/plan.json`: 78 `adv` denies respelled, a trunk's among them. Its two
  `link.v1` policies keep `link.v1`'s.

**§2.1, §2.9, `refuse_calls_out`** (#1273). `refuse_calls` holds the calls
that arrive. An operator's call toward a vehicle over a satellite link was
sent, billed, and refused by the vehicle's router. The new member, with the
same value, is one deny `calls_out`: `query` on `egress`. A trunk carries
it reversed, so the call ends one hop earlier.

- **Its entries read every interface given**, where `refuse_calls` reads
  the listed ones: the owner of a call that leaves is on the far side,
  which the policy may not list.
- **What the caller sees** is what a refused arriving call's does: zenoh
  1.10.2 ends a query its access control denies at once, on egress too.

`v2/lints.json` holds 156 cases, 4 new (152 to 155). `v2/plan.json` holds
91, 6 new (85 to 90). A policy that states no `refuse_calls_out` plans as
before but for `adv`: a deployment regenerates its blocks.

## link.v2 0.42 — 2026-12-22: Appendix B's price table says which face it leaves out (#1262)

Editorial, no rule changed. The table prices a put under the scope its far
reader declared. On a `north-region` face no such scope exists on zenoh
1.10.2, and a stream's put carries its whole key (core 0.132 §8.5).

## link.v2 0.41 — 2026-12-15: §2.1, §2.16: the flap lint reads no loss where the medium repairs (#1259)

`keep_alive_flaps` counted a false close as `keep_alive` − 1 keep-alives
lost in a row at the face's `loss_ppm`, whatever its `arq`. On a face
whose medium repairs a lost frame below zenoh, a keep-alive is late by a
repair, not lost. A 2,400 bit/s radio hop of zenoh-modem's, at a 60 s
lease with 4 keep-alives and 5 % loss, `arq = true`, drew the warning on
both faces: about 1.4 false closes a day that its arq layer makes
impossible.
A frame that layer gives up on ends the link at the far end, on the gap,
whatever the lease.

- **No loss where `arq` is true** (§2.16): the lint reads `loss_ppm` as 0
  there. It still warns at a `keep_alive` of 1, which sits on the lease's
  boundary whatever the loss.
- **Not added:** a bound on the repair time. The policy states none, so
  whether a repair fits in the lease stays the medium's. The question row
  names it as unobservable.
- **Case 13 states `arq = false`**: LoRa SF7 at 60 s with 2 keep-alives,
  as the baseline ran it with no arq. It draws `no_arq` beside
  `keep_alive_flaps`.
- **Two new cases draw no finding**: 150 is case 13 with `arq = true`, and
  151 is zenoh-modem's 2,400 bit/s hop with `arq = true`.

## link.v2 0.40 — 2026-12-14: §2.1, §2.3, §2.5, §2.8: a `south-region` face lists far owners (#1230)

A ground router's face toward a vehicle listed the vehicle's owner as a
device: the only shape that names an owner of another system. But the
far end there is the vehicle's router, two hops from the owner, and a
device face cannot state the router's region. zenoh-modem wrote the
ground's `gateway.south` by hand beside the generated block.

- **`owners`** (§2.1): on a `south-region` face, a non-empty array of
  addresses, checked as `devices` is, at `owners`. With any other
  `attach` it is `bad_value`. A link.v1 policy knows no `owners`.
- **Read as devices are** (§2.5): every rule that reads a device reads
  each far owner, on every face of the policy. That includes the
  downsampling exception on its own face (§2.8): its puts arrive there.
- **None of a device's own rules.** A far owner is not on a first hop.
  Its face keeps the whole `zk`, with no carve. Neither
  `presence_required` nor `epoch_on_device` reads it.
- **The far principal carries them**: the enrollment lists each far
  owner among its services, or core §11.2 denies their writes. The
  reference's `a_south_region_face_plans_its_far_owners` plans one both
  ways.
- **`device_listed`** reads `owners` beside `devices`, at the key that
  lists the owner.
- **The plan** (§2.3): a `south-region` face's `attach` carries
  `owners`, sorted by their bytes, beside `region` and the `gateway`.

`v2/lints.json` holds 150 cases, 13 new (137 to 149); 149 is case 0
with its `attach` an array, `bad_value` alone beside case 0's warning, a
policy a reader once failed on while it looked for `owners`. `v2/plan.json`
holds 85 cases, 3 new: 82 is case 23 with its device face a
`south-region` face listing a far owner; 83 and 84 are cases 25 and 26
the same way, planned with neither refusal nor warning.

Not chosen: `region` on a device face (#1230's first option). A device
is a client of the near router on a first hop, and a device behind a
router is neither.

## link.v2 0.39 — 2026-12-14: §2.6, §2.18: `zk` by its widest spelling, and two things a generator does not plan (#1193)

Three things a project shipping router configurations met (zenoh-modem's
generated blocks, `shipped_configs.rs` there).

- **§2.6, the widest spelling.** A deny holds a query only when it
  includes the query's key expression (core §11.2). `link.v1`'s
  `zk2/**/@zk/**` does not include a query on `**/@zk/**`, which reaches
  every `@zk` key. So such a query crossed the face, was served, and only
  its replies were denied: on a paid link, a query billed for nothing. On
  every face but a device face a generator now writes `zk` as
  `**/@zk/**`. It includes the old spelling, so §2.15's check reads it as
  a whole `zk`, and nothing granted is lost: `@zk` is denied whole there.
  A device face keeps its carve form by form, since a deny over
  `**/@zk/**` would include the instance keys it lets cross.
  `v2/plan.json`: 71 whole `zk` denies respelled, no case added; its two
  `link.v1` policies keep `link.v1`'s. The reference's live
  `the_widest_zk_holds_a_query_the_narrow_one_lets_cross` measured both
  spellings on zenoh 1.10.2.
- **§2.18, no `access_control` for the far end.** `--far-config` writes
  the far end's transport, routing and timestamping, and no denies. A
  deployment plans the far router as the near router of a policy of its
  own, as zenoh-modem does on RF, LoRa and SBD: this policy does not
  state the far side's enrollment, which its denies would need.
- **§2.18, calls by address.** A call deny names each listed service's
  address, as the enrollment states it, never `*` for its system: a
  wildcard system would include another system's service of that name,
  and a deny that includes a granted key takes the grant. A deployment of
  several systems plans a block for each (zenoh-modem's `faces.sh
  --system`).

Not changed: `adv` keeps `zk2/**/@adv/**`. Zenoh's advanced publication
writes `@adv` under any application's keys, and the default `allow`
lets other applications' keys flow.

## link.v2 0.38 — 2026-12-08: §2.1, §2.3, §2.5, §2.23: a far router in three shapes, and a link router's trunk

`link.v1` refuses a far router that is not in a south region, since a
denied declaration's key crosses a link between two routers. zenoh-modem
measured a node of one router a bearer: a central router for the node's
sessions, and a link router for each bearer. Two of its findings need
what the text refused.

- Two nodes joined by two bearers must be one graph, where a weight
  chooses the bearer. Held as regions, a put looped.
- A link router can keep the denied keys off its face, by denying them
  on its link to the central router.

**What changed.**
- **§2.1, §2.5: `region` may be an array** on a `south-region` face: a
  near router whose one face reaches several far routers, each in a
  region of its own. `gateway.south` lists each in a subregion of its
  own, in the policy's order.
- **§2.1, §2.5: `attach = "north-region"`**, the same link from its
  other end. The generator writes the near router's `region_name`. The
  `north-region` faces of a policy name one region.
- **§2.1, §2.5: `attach = "router"`**, read in a policy with a
  `[trunk]`. In any other it is `router_attach`, as before.
- **§2.1, §2.23: `[trunk]`**, a link router's link to its node's central
  router, stated by its link protocols. The generator writes a subject
  `trunk` and a policy `trunk`: each of the face's denies with its flows
  reversed.
  - Two lints: `trunk_faces`, for a trunk beside more than one face,
    and `trunk_on_face`, for a link protocol a face selects.
  - One refusal: `trunk_under_deny`.
  - The narrowing (§2.4) leaves the trunk's link protocols out of every
    principal's subject.
- **§2.1: `opens = "near"`** is read on a far router's face in any of
  the three shapes.
- **§2.3:** the plan's `attach` for each shape, and a face's `trunk`.
- **§2.15, §2.18, §5, Appendix A** say what a generator writes of a link
  router, what it leaves to the deployment (its `id`, its endpoints, its
  link weights), and what no check reads.

**What did not.**
- **A link.v1 policy** reads as before. It knows none of this.
- **No plan of an earlier policy moves.** A link.v2 policy that was
  accepted is accepted, with the same plan. One that drew
  `router_attach` still does, unless it states a `[trunk]`.
- **No weight is generated.** A weight names a far router's id, and no
  policy states one.
- **Under `deny`** a link router has no plan. A trunk's subject would
  need a grant of every near-side principal's traffic.

**Evidence.**
- `v2/lints.json` holds 137 cases, 36 of them new. `v2/plan.json` holds
  82 cases, 8 new. Each new case is an earlier one with keys changed,
  and what this entry adds to its expectation was written by hand.
- [`scenarios-v2.md`](scenarios-v2.md) gains §7 and §8, on routers.
  Without the trunk's policy, the owner's instance id crossed the face
  twice and a denied subscription's key once. With it, neither did.
- zenoh-modem's measurements, on its simulated satellite link
  (`docs/measurements/node-routers.md` there): two bearers held as
  regions delivered one put up to 207 times; 150 entities whose
  declarations a face denies cost 67 to 71 billed messages without the
  trunk's denies, and 3 with them.

## link.v2 0.37 — 2026-12-08: §2.22: across a face whose clocks agree, a put with no time confirms nothing of a followed member (#1213)

0.33 said a put with no time confirms at its arrival, and left it as
the one delivery a face could hold and a reader would still take as
fresh. `freshness.v2` 0.16 closes it for a member whose heartbeat the
reader follows, and §2.22 now says the same.

**What changed.**
- **§2.22, "A put with no time":** of a member of a collection the
  reader follows, it confirms nothing. The reader takes its value, and
  the member waits for a heartbeat in time. The rule is `freshness.v2`
  §2.5's, and its scenario is that profile's §10.
- **§2.22, "Late":** the one-sided check names the exception.
- **§5's table** says so in its row.

**What did not.**
- **No plan moves, and no fixture.** The rule is a reader's.
- **A plain stream's sample, and a member the reader does not follow,**
  still confirm at their arrival: nothing else would confirm either.
- **A face without the word** reads no delivery's time, as before.

## link.v2 0.36 — 2026-12-08: §2.1, §2.3, §2.22: the plan warns of a face that holds traffic past a horizon and states no `clocks_agree` (`clocks_unstated`, #1218)

0.33 gave a face `clocks_agree`, and said no finding follows from it.
So a face with a long `max_outage_s` could leave the member out, and
nothing told its author that a delivery held through an outage then
confirms its member on arrival, however old (#1213). zenoh-modem's
faces hold traffic for an hour.

#1218 offered three answers: no lint, a hint, or a required member.
This takes the second, as a warning.

**What changed.**
- **§2.22, §2.3:** a plan warning, `clocks_unstated`, at
  `clocks_agree`: the face states no `clocks_agree`, and its
  `max_outage_s` is above the shortest horizon of what crosses it.
- **§2.1:** stating the member, `true` or `false`, draws no finding. An
  absent one still reads `false`.
- **§2.22** no longer says "No finding and no warning follows from it".

**What did not.**
- **No plan moves but for the warning.** A face that leaves the member
  out plans as one that states `false`.
- **No policy is refused.** The member is not required.
- **A link.v1 policy** has no such key, and draws no such warning.

**Why the shortest horizon, where #1218 said the largest.** A held
delivery confirms the member it belongs to. One member whose horizon
is below the outage is enough for a reader to show an old value as
fresh. The largest horizon would wait until every member could be.

**Why a warning, and not a requirement.** A policy cannot check that
two clocks agree, and a face over a link with no common time is right
to say `false`. Requiring the member would refuse every such policy
written before it. The warning costs an author one line, and makes
leaving it out a statement.

**What it costs.** Nearly every face over a slow medium draws it until
its policy says a word: 34 of `v2/plan.json`'s 70 cases did. That is
the point of it, and it is one line a face.

**Evidence.** `v2/plan.json` holds 74 cases, 4 new: case 0 with its
`max_outage_s` at its shortest crossing horizon, 4 s, which draws
none; one second above, which draws it; and that face with
`clocks_agree` stated `false` and `true`, which draw none. 34 earlier
cases gain the one warning, and nothing else of their plans moves.

## link.v2 0.35 — 2026-12-08: §2.1, §2.3, §2.9: a face may refuse the calls that arrive across it (`refuse_calls`)

A call crossed a face by the far principal's grant alone (`link.v1`
§2.9). Under `default_permission: allow` there is no grant to withhold,
so a face could not keep one operation from its far side. zenoh-modem's
ground terminal holds its `config.v1` `set` of the `admin` section
closed for that reason: once open, a vehicle could call it over the
satellite lane (zenoh-modem#247).

**What changed.**
- **§2.1** gains a face member, `refuse_calls`: `"all"`, or a non-empty
  array of entries `<iface>/<path>`, the path's chunks each a plain
  chunk or `*`. Any other value is `bad_value`.
- **§2.9** says what it emits: one deny `calls` in the far principal's
  policy, `query` on `ingress`, on `zk2/*/*/*/@op/**` or on
  `zk2/*/*/<iface>/@op/<path>` per entry. It is the face's last deny.
- **§2.3** gains a refusal, `call_unknown`, for an entry that names no
  operation of a listed interface, and a warning, `call_fans_out`, for
  a named operation that allows fan-out: a call on a wider key than the
  deny's is not refused, and such an operation runs it.

**What did not.**
- **A face with no `refuse_calls`** plans as it did, byte for byte.
- **A GET of a state and a replay of events** cross by grant, as
  before. The member is about calls.
- **A call the near side makes** across the face is not refused by it.
- **No reply is denied.** A denied query has none. A deny on `reply`
  would hold nothing more, and under `egress` it would be a second
  rule to read.
- **A link.v1 policy** knows no `refuse_calls`: it is `unknown_field`.

**Why a face member, and not a grant.** A grant follows a principal
wherever it attaches, and `default_permission: allow` has none to
withhold. A face is one way in, and its denies already say what may
not cross it unasked. This says what may not be asked across it.

**Evidence.** `v2/lints.json` holds 101 cases, 13 of them new.
`v2/plan.json` holds 70 cases, 6 new. Scenario §6 runs it on a real
router: a refused call ends at once with no reply, the same call from
the near side is served, a GET across the face still answers, and
under `allow` a call on a wider key is not refused.

## link.v2 0.34 — 2026-12-08: §2.4, §2.19: `zm-1.10.2-r3` is a binding of its own, and a release the text does not list reads as the last one it lists (#1219)

0.31 read every release of the fork as `zm-1.10.2-r1`, and said a
release that changes a link protocol or a default is listed before a
policy may name it. zenoh-modem cut `zm-1.10.2-r3` without its
`unixsock-dgram` link and without its own `wait_before_close` default,
and named it in its policies. The text read it as `r1`: a face of an
`r3` router could select a link protocol the router refuses, and a
configuration that omits `wait_before_close` was read at 10 s where the
router runs 5 s.

**What changed.**
- **§2.4** lists `zm-1.10.2-r3`: the nine link protocols of
  `zenoh-1.10.2`, in its order. `unixsock-dgram` under it is
  `unknown_protocol`.
- **§2.4, a release the text does not list.** It reads as the last
  release at or before it that the text lists. `zm-1.10.2-r2` reads as
  `zm-1.10.2-r1`, as before. `zm-1.10.2-r4` and each later one reads as
  `zm-1.10.2-r3`, where 0.31 read it as `r1`.
- **§2.19's table** gains `zm-1.10.2-r3`'s column, which is
  `zenoh-1.10.2`'s: a `wait_before_close` of 5 s.
- **§2.1's row** for `binding` names the four, and the family.

**What did not.**
- **A policy naming `zenoh-1.10.1`, `zenoh-1.10.2`, `zm-1.10.2-r1` or
  `zm-1.10.2-r2`** reads as it did, and its plan is byte-equal.
- **A plan still names the release its policy names.** A tool that
  shows the binding it read shows `zm-1.10.2-r3` for an `r4` policy.
- **A tool reads a fork router's file as data**, whichever release:
  the fork's loader is not the tool's.

**What it breaks.** A policy naming `zm-1.10.2-r3` or later that selects
`unixsock-dgram` was read with no finding and is now refused,
`unknown_protocol`. Its router refused the block already. One that omits
`wait_before_close` from its router's configuration is checked against
5 s, no longer 10 s.

**Why the last listed, and not a refusal or a warning.**
- **A refusal** would stop a deployment from naming a release until a
  tool that lists it is out, for a release that changes nothing a plan
  reads. Most do: `r2` changed how a socket is woken.
- **A warning** would fire on every such release, and say nothing the
  author can act on.
- **The last listed** is right for a release that changes nothing, and
  wrong only between the day a release changes a plan's reading and the
  day a text lists it. `r3` was read wrong for two days, as `r1`. Reading
  it as the latest listed keeps that window, and puts the nearest
  release in it.

**Evidence.**
- `v2/lints.json` holds 88 cases, 3 of them new: case 22 under
  `zm-1.10.2-r3`, `unknown_protocol`; the same face on
  `unixsock-stream`, no finding; and case 22 under `zm-1.10.2-r4`,
  `unknown_protocol`.
- `v2/transport.json` holds 37 cases, 1 new: case 3's configuration
  under `zm-1.10.2-r3`, which draws case 32's three findings.
- `v2/plan.json` holds 64 cases, 1 new: case 0's router on
  `zm-1.10.2-r3`. Its plan is case 51's but for its `binding`.
- Each new case was written by zk2py and checked by the reference.

## link.v2 0.33 — 2026-12-06: §2.1, §2.22: a face's `clocks_agree`, the deployment's word that a late delivery across it confirms nothing (#1213)

A face holds traffic through an outage as long as `max_outage_s`. What
it held arrives when its link returns, and a reader ages it from its
arrival. zenoh-modem's SBD face holds through a dive of 50 minutes. On
surfacing, a heartbeat that old confirmed its members as fresh.

**What changed.**
- **§2.1.** A face may state `clocks_agree`, a boolean, `false` where it
  states none. A value that is no boolean is `bad_value`. It is read on
  any face, and no finding follows from it. A `link.v1` policy knows no
  such key: `unknown_field`.
- **§2.22, new.** `clocks_agree = true` is the deployment's word that
  every clock timing a delivery across the face keeps within the delta
  of every clock reading one. A consumer or a tool across such a face
  takes no late delivery as a confirmation. The rule is `freshness.v1`
  0.7's §2.5, and `freshness.v2` 0.15's for a heartbeat.
- **§2.3.** A face's plan states `clocks_agree: true` where the policy
  does, and omits it otherwise.
- **§2.11** says the outage ages nothing by itself. **§5** gains a row.

**What did not.**
- **A policy without the key** means what it meant. Its plan is
  byte-equal, and a reader across its faces reads as before. So this is
  an addition to the text, and no new major.
- **No deny, no configuration block and no transport key.** The word
  binds readers, not the router.
- **No lint ties it to `max_outage_s`.** A face that holds for an hour
  without the word is not warned of. The word is a fact of the
  deployment's clocks, which the policy cannot check.

**Why a boolean on the face, and its name.**
- It states a fact, as `arq` states one of the medium. The fact is
  `freshness.v1` §2.6's first ground, the deployment's word on its
  clocks.
- It carries no number. The delta is the deployment's one delta (core
  §4.1), and the horizon is each resource's own.
- It names the fact, not the reader's behaviour. What follows from it is
  the freshness texts' to say.

**Evidence.**
- `v2/lints.json` holds 85 cases, 7 of them new: the key on a router
  face, on a device face, on a face that exposes nothing, `false`, two
  values that are no boolean, and a `link.v1` policy.
- `v2/plan.json` holds 63 cases, 2 of them new: case 0 with the key
  `true`, whose plan gains the member, and `false`, whose plan is case
  0's.
- `freshness.v2`'s [`scenarios-v2.md`](../freshness/scenarios-v2.md) §9
  runs a reader across such a face.
- Each new case was written by a script and checked by a second.

## link.v2 0.32 — 2026-12-04: §2.5: under `allow`, a face the near router opens is planned and warned of, `near_opens_unauthenticated`

zenoh-modem's SBD remote opens its link: the ground is powered and answers
rings, and a remote that sleeps cannot be called. Its face names the ground
as its far principal, a user name, so its plan was refused
`near_opens_user`, and its files said `opens = "far"` while the remote
opened.

**What changed.**
- **§2.5.** `near_opens_user` is the refusal under `default_permission:
  deny`. Under `allow` the generator plans the face and warns
  `near_opens_unauthenticated`: the face's subject, bound by its link
  protocols, sits in the far principal's policy (`link.v1` §2.4), so
  every deny holds whoever opened, and the user name binds nothing.
- **§2.3** lists the warning; the table of what a tool can be asked says
  what each posture draws.
- **`v2/plan.json` gains case 60**, case 41 under `allow`: its plan, with
  the warning at `opens`. A case may give `default_permission`; one that
  gives none reads as `deny`, as every case did.

**What did not.** Under `deny` nothing changed, refusal and text. No deny
of a plan changed: the face's subject was already in the far principal's
policy under `allow`.

**Why** a warning and not a principal of another kind: under `allow` the
plan's protection never depended on the user name, which binds only a
session that authenticated, and core §11's principals stay transport
identities. What the near end opening costs is authentication, and the
warning says so where the plan is read (core §11.3).

## link.v2 0.31 — 2026-12-04: §2.4: a later release of the fork, `zm-1.10.2-r<n>`, names the fork's binding (#1191)

zenoh-modem re-released its fork on zenoh 1.10.2 as `zm-1.10.2-r2`, one
fix in how a link's socket is woken, and no change to a configuration
key, a default or a link protocol. Its policies could not name it:
`binding` took three names, and `zm-1.10.2-r2` was `bad_value`. They kept
`zm-1.10.2-r1` while the routers ran `r2`.

**What changed.**
- **§2.4, a new item.** `zm-1.10.2-r<n>`, `n` a decimal from 1 with no
  leading zero, names `zm-1.10.2-r1`'s binding: its link protocols, and
  the defaults §2.19 reads. A release that changes one of those is a
  binding of its own, listed in §2.4 before a policy may name it.
- **`v2/lints.json` gains case 77**, case 22 with its binding moved to
  `zm-1.10.2-r2`: `unixsock-dgram` under it, no finding, as under
  `zm-1.10.2-r1`. 78 cases.

**What did not.** §2.1's table still lists the three names: a release is
spelled as §2.4 says, and a plan, a report or a tool names the binding by
its first release, `zm-1.10.2-r1`. No finding code, no default and no
list of link protocols changed.

**Why** a family, and not a name per release: a binding is what a plan
reads of a router. A release that leaves that alone would otherwise need
a release of every tool before a deployment could name the router it
runs, or a policy that names a router it no longer runs.

## link.v2 0.30 — 2026-11-28: §2.16: `block_over_batch` weighs a put with its allowance, at the transport's `sequence`, and the sequence number's bytes as zenoh masks it, no keyword changed (#1136)

`link.v1` 0.22 makes `frame_over_batch` weigh what crosses, a put's
payload and its allowance, where it weighed the payload. This text takes
the same allowance for `block_over_batch`, at what its policy states.

**What changed.**
- **§0's readings.** §2.8's allowance reads `[transport]`'s `sequence`,
  and the binding's link protocols for the batch's length.
- **§2.16, "A `block` put larger than a batch".** The plan warns of a
  crossing `block` resource whose longest put, with its allowance, is
  above `batch_bytes`. A new item says what the allowance is here: the
  transport's sequence width, the batch's length unless every link
  protocol is `serial`, `ws` or `unixsock-dgram`, and the push's QoS
  extension, 2 bytes, which every `block` put carries. A crossing owner
  heartbeat is weighed the same, at its key's QoS, `data` and `drop`.
- **§2.16, the sequence window.** "`16bit` writes a sequence number in at
  most 2 bytes, where `32bit` takes 4" was true. It is restated with its
  reason and all four widths: zenoh 1.10.1 masks a number to 7, 14, 28
  and 32 bits (`common/seq_num.rs`'s `RES_U8` to `RES_U64`, the last cut
  to the 32-bit `TransportSn`), and writes 7 bits a byte, so 1, 2, 4 and
  5 bytes. The measurement says the same: a 16-bit number ran to 16,383
  and then 0. #1136's comment of 2026-11-27 read the varint without the
  mask, and said 3 bytes; the measurement corrects it.
- **§2.3's table**, the row of `block_over_batch`, and "Its longest put"
  say the same.
- **Appendix B.** RF, LoRa SF7 and LoRa SF12 now draw `frame_over_batch`,
  each face's largest frame, 216 B, and its 10 B allowance above its 222
  B or 224 B batch. "The warning reads the payload" gives way to what the
  warning weighs.

**The cases.**
- **Moved:** `v2/plan.json`'s cases 14, 15 and 17 gain `frame_over_batch`,
  of `frames/fast`, `frames/fast` and `frames/slow`. Case 16 drew it
  already.
- **Moved with their pin:** cases 46 and 47 pinned the owner heartbeat's
  160 bytes from both sides, at batches of 159 and 160. With the
  allowance, 10 bytes, both would warn. Their batches are now 169 and
  170, so they pin the 160 bytes and the allowance together. Case 53,
  case 46's deployment, is at 169; cases 48 and 54, case 47's face, at
  170. None of their plans moved otherwise.
- **New:** cases 56 and 57 are case 14 at 226 and 225 bytes, the bound of
  `frames/fast`'s 216 bytes and their 10-byte allowance: no warning, then
  `frame_over_batch`. Cases 58 and 59 are case 5 at 244 and 243 bytes, the
  bound of `config`'s 232 bytes and a `block` put's 12-byte allowance: no
  warning, then `block_over_batch`. 60 cases.
- Each expectation was computed twice, by two readings of the texts that
  share no code (#1136's working files), each of which first reproduced
  every case's old findings, `v2/lints.json`'s among them, none of which
  moved. Neither was derived by the reference.
- **zk2py** takes the allowance as the minimal arithmetic its plan needs,
  so for this one rule it is no independent reading.

**What deliberately did not change.**
- **The batch a policy states** is still what the plan judges. Under
  zenoh-modem's lean stack its drivers leave zenoh 14 to 16 bytes less
  (Appendix B). That is the policy's to state.
- **No keyword.** Both warnings are a plan's. `RULES.md` is unchanged.
- **The header** is still written against core 0.108.

## 0.22 — 2026-11-28: §2.8: `frame_over_batch` weighs what crosses, a frame's payload and its allowance, where it weighed the payload, no keyword changed (#1136)

Found by #989's LoRa runs (`docs/zk2/measurements/wire-baseline/`'s
finding 10). zenoh fragments a message that does not fit its batch, and
the message is longer than its payload. So a frame up to 12 bytes under
the batch fragmented, and the plan warned of none.

**What changed.**
- **§2.8, `frame_over_batch`.** Its largest frame does not fit one batch:
  its payload and its allowance are above `batch_bytes`.
- **§2.8, "What a batch holds beside a put's payload".** A new item gives
  the allowance:
  - the put's 3 bytes and its length's 1 to 3;
  - 2 bytes in the push for a QoS other than `data`, `drop` and not
    express, and 2 in the frame for a priority other than `data`;
  - the frame's header and its sequence number, at most 4 bytes, since a
    link.v1 policy states no width and zenoh's default is `32bit`;
  - and the batch's 2-byte length, unless every link protocol the face
    selects is `serial` or `ws`.
  It says what it leaves out: a timestamp, an attachment, `history`'s
  source info, a key the far reader did not declare, a scope's id of
  128 or more.
- **§2.3's table**, the row of `frame_over_batch`, says the same.
- **Appendix B.** The RF node's plan warns `frame_over_batch` of
  `frames/fast` and `frames/slow`. Each one's largest frame, 216 bytes,
  does not fit the 220-byte batch with its 12-byte allowance. A new
  paragraph holds the measurement at the bound.

**The measurement.** `bound.sh` and `bound.py` in the measurement's
directory sent puts of chosen lengths across zenoh-modem's RF face, no
layers below zenoh, at 16-bit and at 32-bit sequence numbers, and read
every batch on the air. The routers' ids were chosen so that each run's
sequence numbers crossed their mask (`compute_sn`, checked against each
OpenAck). The allowance's every part was read there, byte for byte:
`data` and `drop` 10 and 12, `block` or express 12 and 14, `data_low` 14
and 16. One byte more fragmented in each case.

**The cases that moved.** `plan.json`'s case 0, zenoh-modem's RF node,
gains `frame_over_batch` of `frames/fast` and `frames/slow`. So do
`lints.json`'s cases 56 to 60, whose windows are checked over the same
face and list its plan's warnings.

**The cases.** Cases 19 and 20 are case 0 at 228 and 227 bytes, the bound
of the two frames' 216 bytes and their 12-byte allowance: no warning,
then `frame_over_batch` of both. `frames/paid`, 207 bytes, fits either.
21 cases. Each expectation was computed twice, by two readings that
share no code, and neither by the reference.

**What deliberately did not change.**
- **A stated width.** A link.v1 policy still states no sequence width.
  The plan reads zenoh's default, `32bit`. A router configured to
  `64bit` writes one byte more a frame, which a link.v2 policy states.
- **The QoS a contract declares** is the put's, as core §2.4 says. The
  plan reads it as stated, so a priority other than `data` costs its
  4 bytes.
- **No keyword.** `frame_over_batch` is a plan's warning. `RULES.md` is
  unchanged.
- **The header** is still written against core 0.32.

## link.v2 0.29 — 2026-11-28: §2.5: a device implementing an interface whose revision uses `redundancy.v2` is refused, `presence_required`, as one under `redundancy.v1` is (#987)

`redundancy.v2` text 0.1 §2.13 forbids an owner on a first hop an
interface that major governs, as core §8.1 forbids one `redundancy.v1`
governs. A device is an owner on a first hop (§2.5). This text refused
the second alone.

**What changed.**
- **§2.5, "What a device declares".** A generator MUST refuse a device
  that implements `archive.v1`, or an interface a revision given of
  which uses `redundancy.v1` or `redundancy.v2`. It cites core §8.1 for
  the first two and `redundancy.v2` §2.13 for the third.
- **§2.3's table,** the row of `presence_required`, says the same.

**The case.** `v2/plan.json`'s case 55 is case 25's device implementing
`gov.v1` alone, its revision using `redundancy.v2`: `presence_required`
on the device's face, and no plan. It was written by reading this text,
computed again by a second reading that shares no code with the first,
and inserted as text. 56 cases.

**What deliberately did not change.**
- **§2.11's list** keeps "any state of a contract that uses
  `redundancy.v1`". A state of a contract that uses `redundancy.v2` is
  answered by snapshot, so it has a floor only by another item of the
  list, as core §4.2's list reads it.
- **No other case moved.** Case 25 and case 52 read `redundancy.v1`, as
  before.
- **The header** is still written against core 0.108. The new clause
  restates core 0.119 and `redundancy.v2` 0.1.

**Not verified.** The reference's generator reads `redundancy.v1` alone
(`zenkey_model::link`'s governed interfaces). Its change is #987's model
work, and case 55 fails until then.

## link.v2 0.28 — 2026-11-28: editorial: `v2/plan.json`'s case 54, a collection two revisions disagree on, read `host` for the horizon and the longest put, no keyword changed (#975)

zk2py's round 117 filed F-573: none of the plan's cases drew
`exposure_disagrees`, so none held a collection the revisions disagree
on. §2.9 reads such a collection `host`, and 0.22's entry says both
implementations do. A plan that counted it `link`, for
`horizon_under_face` or for `block_over_batch`, passed the file whole.

**The case.** Case 54 is case 48's face and deployment, with a second
revision of `quiet.v1`. In it `note` reads `link`, is packed and has a
30-s horizon. The first revision reads it `host`, at 60 s.
- **Read `host`,** as §2.9 says: the revisions disagree
  (`exposure_disagrees`, `at` `quiet.v1/state/note`), and its horizon is
  the least of theirs, 30 s (`link.v1` §2.3). It does not cross, so
  `quiet.v1`'s heartbeat is still denied by name, and the `link` owner
  heartbeat holds no group for it. The plan is case 48's, with that one
  warning.
- **Counted `link`,** it would fail twice. `quiet.v1`'s group would add
  14 + 8 + 1 + 33 bits to case 48's 1,211. That is 1,267 bits, 167
  bytes with the envelope, above the 160-byte batch
  (`block_over_batch`). The `link` key's horizon would be 30 s, below
  the face's `horizon_s` of 60 (`horizon_under_face`).
- **How it was made.** By reading this text and the reference's merge of
  revisions (`zenkey-model/src/link.rs`, `merge`, `owner_heartbeat_groups`),
  with case 48's plan by hand. It was not derived by the reference, and
  was inserted as text. 55 cases.

**What changed in the text.** §2.9's item on a collection the revisions
disagree on cites `v2/plan.json`.

**What deliberately did not change.**
- **No rule.** The case pins what §2.9 already says. No keyword moved.
- **Written against** core 0.108, still.

**Not verified.** Neither implementation has run case 54. The reference's
`link_v2_plan` reads every case, with no count to move.

## link.v2 0.27 — 2026-11-28: §0 and §2.9: `link.v1` 0.21's `owner_heartbeat_denied` is no link.v2 plan's, no keyword changed (#1145)

`link.v1` 0.21 warns of a listed service whose owner heartbeats the
deployment turns on behind a face (below). The warning's row is in
`link.v1` §2.3, which this text holds. Its rule is in `link.v1` §2.9's
"No owner heartbeat crosses", which this text replaces.

**What changed.**
- **§0, "By reference."** The replaced item takes the warning with it.
- **§2.9, "Whichever form a service sends".** A new item says that the
  deployment's word changes nothing here: the `link` key crosses wherever
  a heartbeat does, so no plan draws `owner_heartbeat_denied`. "The plan
  cannot tell" an owner's form becomes "does not tell": the deployment
  may now say it.

**What deliberately did not change.**
- **No rule.** A link.v2 plan still lets both forms cross, and lists
  both as evidence.
- **No case moved.** The deployment's word is new, and no case gave it.
- **The header** is still written against core 0.108.

**The case.** `v2/plan.json`'s case 53 is case 46 with the deployment
turning `node-a`'s owner heartbeats on. Its plan is case 46's, written
by hand from it. 54 cases, after 0.26's case 52.

**Why.** A deployment that states the option for its link.v1 faces
states it for its link.v2 faces too. The text says that it warns there
of nothing, rather than leave a reader to infer it.

**The header** restates `link.v1` text 0.21 (zk2py's round 126, F-620).

## 0.21 — 2026-11-28: §2.3 and §2.9: the plan warns of a service whose owner heartbeats the deployment turns on behind a face, `owner_heartbeat_denied`, no keyword changed (#1145)

Found by review-bot on #1144 (#1110's H3). Under this text no owner
heartbeat crosses a face (§2.9). An interface its owner's owner
heartbeats cover sends no heartbeat of its own (`freshness.v2` §2.4). So
an owner that turns them on, while a heartbeat of one of its interfaces
crosses such a face, leaves the far side with no confirmation: its
crossing members read stale (`freshness.v2` §2.9). That is the safe
side, and it was silent. The runtime's option said to leave it off
behind a `link.v1` face, and an owner cannot see a face policy.

**What changed.**
- **§2.3, the plan's input.** The deployment may name the listed
  services whose owner heartbeats it turns on. The plan reads that for
  one warning alone. Where it names none, every listed service's owner
  heartbeats are read as off.
- **§2.3's table of warnings:** `owner_heartbeat_denied`, `at` the
  service.
- **§2.9, "No owner heartbeat crosses".** A new item says when the plan
  warns, once for the service, and why.
  - **Why per service.** Which interfaces an owner heartbeat covers is
    its owner's choice, among those its catalog lists. An interface it
    leaves out keeps its heartbeat. The plan sees no catalog, so it
    names the service, and still lists the crossing heartbeats as
    liveness evidence.
  - "No evidence, no finding" is now "No evidence": an owner heartbeat
    is still no liveness evidence here.

**What deliberately did not change.**
- **No owner heartbeat crosses,** as before. The fix is the
  deployment's: the option off, or the face under `link.v2`, whose
  `link` key crosses.
- **No plan moved.** The denies, the windows and the liveness evidence
  are as they were. A deployment that names no service draws no
  warning, so every case before stands.
- **The descriptor is not read.** A running owner that sends no owner
  heartbeat lists `stream/heartbeats/{class}` `unavailable`
  (`freshness.v2` §3). A generator reads no bus, so the plan takes the
  deployment's word. #1145 offered both; its "done when" asks for the
  deployment's.
- **No keyword.** The warning is a plan's, as `history_on_frame` is.
  `RULES.md` is unchanged.
- **The header** is still written against core 0.32.

**The case.** `plan.json`'s case 18 is case 17's face and deployment,
with both services' owner heartbeats on. `b1` implements `beacon.v2`,
whose heartbeat crosses: one warning, at `b1`. `b2`'s interfaces have no
heartbeat, `old.v1` using `freshness.v1` and `quiet.v2` no collection
with a horizon: none. The rest is case 17's plan. Written by hand from
it, never blessed. 19 cases.

**The reference.** An enrollment's `[[service]]` takes `owner_heartbeat =
true`, which `zenctl acl gen --face-policy` and `zenctl check face` read
(`zenkey_model::link::Deployment::owner_heartbeats`).

## link.v2 0.26 — 2026-11-27: editorial: a `desired.v2` resource of a contract that uses `redundancy.v1` keeps its floor, the mode read alone decides a per-mode value, and the scenarios' N runs zenoh 1.10.2, no keyword changed (#986, #1165)

zk2py's rounds 117 to 122 found four sentences or cases short
(F-573, F-575, F-587 and F-591's second half, F-609). Case 50, in 0.24,
answered F-591's first half.

**What changed.**
- **§2.11 (F-587).** "A `desired.v2` desired resource has no floor,
  unless its template's first chunk is a parameter" now adds: "or its
  contract uses `redundancy.v1`". Every state of such a contract is per
  key, by §2.11's own list and core §4.2's. Both implementations' plans
  already floored it. Core 0.116 says the same of §4.3's table.
- **§2.19, "As data" (F-575).** A value per mode is read at the mode
  read alone. A value zenoh refuses at another mode plays no part, and
  neither does a member that names no mode. Both tools read so.
- **`scenarios-v2.md`'s N (F-609)** runs zenoh 1.10.2, and the face
  policy names `zenoh-1.10.2`. By core §0, its "zenoh 1.10.1" read as
  1.10.2 too, so the policy named a zenoh its router did not run. The
  two stock bindings read the same, so no Expected moves.

**The cases, each written by reading this text.**
- **`v2/plan.json`, case 52 (F-591):** case 49 with its revision's
  `uses` grown by `redundancy.v1`. It keeps the floor, as case 33 and
  case 50 do. 53 cases.
- **`v2/transport.json`, cases 34 and 35 (F-575):** case 28's router
  with the string at the peer's mode and `false` at its own, and with a
  member `bogus` beside its own `false`. Neither draws a finding. 36
  cases.
- Each was read against the reference's `StatedTransport::stamps` and
  its floor's `per_key_in`.

**Not added (F-573).** A case of a collection the revisions disagree on,
read `host`, beside an owner heartbeat. Its plan moves the denies, the
evidence, the longest put and the horizon at once. It is drafted in the
code half, to be derived by the reference and read by hand, as case 50
was.

**Deliberately not changed.** No keyword, plan or finding. The header is
still written against core 0.108.

## link.v2 0.25 — 2026-11-27: the binding `zenoh-1.10.2`, stock zenoh 1.10.2: §2.4's list and §2.19's column, no keyword changed (#1165)

The reference moves to zenoh 1.10.2, and core 0.114 is specified
against it ([`../../CHANGELOG.md`](../../CHANGELOG.md)). A stock 1.10.2
router had no binding: a policy could name 1.10.1 or the fork alone.

**What changed.**
- **§2.1.** `binding` takes `"zenoh-1.10.2"` beside `"zenoh-1.10.1"`
  and `"zm-1.10.2-r1"`. An optional key of `[transport]` defaults to
  every binding's value, where the text said 1.10.1's. All three
  bindings share those four defaults.
- **§2.4.** `zenoh-1.10.2`'s list is 1.10.1's nine, in its order. It was
  read from zenoh-config 1.10.2's `InterceptorLink`, which is 1.10.1's
  (`lib.rs:320`, `:317` in 1.10.1). Stock 1.10.2 refuses
  `unixsock-dgram` as 1.10.1 does, so a policy naming it under
  `zenoh-1.10.2` is `unknown_protocol`.
- **§2.4, the fork's `wait_before_close`.** A new item says that the
  fork's 10 s default is its own change, not 1.10.2's: stock 1.10.2
  keeps 5 s. The fork's commit is `bde589f5d`, "keep wait_before_close
  at or above the lease".
- **§2.19's table** gains the column `zenoh-1.10.2`. It was read from
  zenoh-config 1.10.2's `defaults.rs`, which is 1.10.1's byte for byte:
  a 10 s lease, 4 keep-alives, 5,000,000 µs, `32bit`, 65,535 and three
  timeouts of 10,000. A `null` reads as both releases read it: their
  loader, `_from_file`, and its parsers are the same.
- **§2.19's reference note.** `zenctl check face` reads a file through
  zenoh's loader under both stock bindings. It links 1.10.2.
- **The reference.** `zenkey_model::link::Binding::Zenoh1_10_2` has
  1.10.1's list and column. Each tool's `--binding` takes it, and
  zenwatch's `binding` too.

**What deliberately did not change.**
- **`zenoh-1.10.1` stays a binding,** with its list and its column.
  1.10.1's routers stay in the field.
- **A link.v1 policy** still reads as `zenoh-1.10.1` (§2.4). Its
  defaults are 1.10.2's too, so nothing it checks would differ.
- **The fork's list and column** are as they were. `zm-1.10.2-r1` is
  stock 1.10.2 with four branches. Only `wait_before_close` and
  `unixsock-dgram` reach this text.
- **No keyword.** No rule moved. Every finding reads the binding's list
  or its column, as before.
- **Other mentions of 1.10.1** stay. Core §0 now says that 1.10.2 does
  what they say unless core Appendix B says otherwise.
- **The header** is still written against core 0.108.

**The cases, each written by reading this text.**
- **`v2/lints.json`.** Case 20 named `zenoh-1.10.2` as the binding v2
  does not name. It now names `zenoh-1.10.0`, and still draws
  `bad_value` alone. Case 75 is case 21 under `zenoh-1.10.2`:
  `unixsock-dgram`, `unknown_protocol`. Case 76 is case 22 under
  `zenoh-1.10.2` on `unixsock-stream`: no finding. 77 cases.
- **`v2/transport.json`.** Case 32 is case 3's configuration under
  `zenoh-1.10.2`. Stock 1.10.2 runs 5 s, not the fork's 10 s, so it
  draws case 4's three findings. Case 33 is case 1's under
  `zenoh-1.10.2`, and draws case 1's six. 34 cases.
- **`v2/plan.json`.** Case 51 is case 0's router on `zenoh-1.10.2`. Its
  plan is case 0's but for its `binding`, and each principal is
  narrowed over the same nine. 52 cases.

**Why.** A policy names the zenoh its router runs. The reference, and
every adopter, now resolves 1.10.2. A deployment on a stock 1.10.2
router had to claim 1.10.1, and a tool would read its defaults by the
wrong release. They happen to be the same.

## link.v2 0.24 — 2026-11-27: editorial: `v2/plan.json`'s case 50, a `desired.v2` desired resource at a leading parameter keeps its floor, no rule changed (#986)

0.23 took a `desired.v2` desired resource off §2.11's floor, "unless its
template's first chunk is a parameter". Only the no-floor side had a
case, case 49.

**Added: `v2/plan.json`'s case 50.** It is case 49's state moved to
`{vehicle}/plan`. That template has no snapshot key (core §4.2), so the
resource keeps its floor by the list's second item, whatever its
revision uses.
- **Expected:** case 31's plan, the owner's window floored at the face's
  outage. It differs from case 49's plan by `windows` alone.
- **Derived by the reference into a copy, then read by hand** against
  cases 31 and 49, and inserted as text, the fifty others byte for byte.
  51 cases.

**Deliberately not changed.**
- **No rule** of this text, and no other case.
- **The header** is still written against core 0.108.

## link.v2 0.23 — 2026-11-22: §2.11's floor no longer lists a desired resource of a contract that uses `desired.v2`, no keyword changed (#986)

`desired.v2` text 0.1 answers a desired resource by snapshot
([`../desired/CHANGELOG.md`](../desired/CHANGELOG.md)). §2.11 floors
the window of each state whose deletes only a tombstone proves, and
listed every desired resource among them.

**What changed.**
- **§2.11, "Which they are".** "One whose resolved annotations hold
  `desired.target_param`" now ends "of a contract that does not use
  `desired.v2`". Core 0.112's list of per-key resources reads the same.
- **A new item** says why a `desired.v2` desired resource has no floor.
  Its target reverts on a snapshot with no entry, under the run of the
  version it holds. One whose template's first chunk is a parameter has
  no snapshot key, and keeps its floor by the list's second item.
- **What no window covers** is said beside it: a delete past the window
  followed by the author's restart. `desired.v2` §2.8 states that
  residual.

**What deliberately did not change.**
- **The MUST** on a listed service's window is as it was. Its list of
  resources is one shorter.
- **A `desired.v1` desired resource** keeps its floor.
- **No vector moved.** No contract in `conformance/` uses `desired.v2`.
- **One case, added with the model.** `v2/plan.json`'s case 49 is case
  31's face and state, its revision's `uses` moved from `desired.v1` to
  `desired.v2`.
  - **Expected:** no floor. Case 31's plan floors the owner's window at
    the face's outage.
  - **Derived by the reference, then read by hand,** as case 48 was. It
    differs from case 31's plan by that floor alone. 50 cases.
- **`link.v1` §2.11** floors every state, and is unchanged.

## link.v2 0.22 — 2026-11-21: editorial: which interfaces an owner heartbeat's plan counts, §2.19's refused `mode` and far end's file, and Appendix B's put of 4 bytes with LoRa's formula, no keyword changed (#609, #1110)

zk2py's rounds 113 to 115 read this text's 0.19 to 0.21 cold. Eight of
their findings name it. #1110's H4 measured W2 with an owner heartbeat
since (`docs/zk2/measurements/wire-baseline/README.md`, "W2 with owner
heartbeats"), and two of the findings turn on it.

**Answered: F-550, an ambiguity. §2.9 and §2.16, "listed interfaces".**
- **With a heartbeat.** An owner heartbeat's horizon and its longest put
  count each listed interface that has a heartbeat (`link.v1` §2.9) and
  a `link` collection. 0.19's entry said so, and the two sections said
  "listed interface" alone.
- **Why.** An owner covers an interface in place of its heartbeat
  (`freshness.v2` §2.4). One with no heartbeat has none to replace.
- **§2.16** also says that every listed service with a group is weighed
  against the batch, whether or not a heartbeat of its own crosses.
- **The reference and zk2py** both read it so already.
- **One case, added with the code half.** `v2/plan.json`'s case 48 is
  case 47's face with `horizon_s` 60 and one more listed interface.
  - **That interface** uses `freshness.v1`. Its `link` state has a 30-s
    horizon and a cardinality of 1,000, and no heartbeat.
  - **Expected:** no `block_over_batch` and no `horizon_under_face` at
    the `link` key. A reader that counts every listed interface draws
    both.
  - **Derived by the reference, then read by hand.** It differs from
    case 47's plan by one deny, one evidence and a window floor
    (§2.11). 49 cases.

**Answered: F-551, an ambiguity. §2.9, a collection the revisions
disagree on.**
- **Before:** "What it still carries" called it a `link` collection that
  keeps its section. `link.v1` §2.3 reads it `host`.
- **Now:** the plan reads it `host`, for the horizon and for the longest
  put. Both implementations do.
- **What that misses, said.** An owner on the revision that reads it
  `link` marks it all the same. Its put can be longer than the plan's
  longest, and its period shorter. `exposure_disagrees` already names
  the collection.
- **Not taken: counting it where any revision reads `link`.** That moves
  `block_over_batch` and `horizon_under_face` on such a face, in both
  implementations, for a deployment the plan already warns.
  `freshness.v2` 0.11 says whose the class is.

**Answered: F-562, an ambiguity. §2.19, "As data": a `mode` or a
`timestamping/enabled` that zenoh refuses.**
- **No code is `at` either,** so neither draws `transport_differs`.
- **Read at the default,** as one left out. A refused `mode` reads as
  `router`. A refused `timestamping/enabled`, or a refused value of it
  for the mode, reads as that mode's default.
- **Why the default.** It is how a `null` there already reads, and a
  router's default is on. So the warning is drawn unless the file
  states timestamping off.
- **What it does not say.** The data reading names no fault at the
  `mode`. Only a tool that loads through zenoh says that no router
  starts from the file.
- **`v2/transport.json` gains four cases,** written by hand: a string
  for `timestamping/enabled`, a string at the router's mode, and a
  `mode` of 5 with the router's value left out and with it off.
  `StatedTransport::stamps` reads the four so, by its source. 31 cases.
- **Where the two tools stood.** For a refused `timestamping/enabled`
  both drew `face_timestamping`. For a refused `mode` beside
  timestamping stated off, the reference drew none and zk2py drew it.
  The text is the reference's answer there.
- **One corner was the reference's to mend.** It read a `mode` string
  that is none of the three as a mode of its own, off by default. The
  text reads it as `router`.
  - **Mended with this text.** `StatedTransport::stamps` now reads any
    `mode` but zenoh's three as `router`.
  - **A fifth case holds it,** written by hand: a `mode` of `"bogus"`
    beside the peer's value alone draws `face_timestamping`. 32 cases.
  - **zenoh 1.10.1's loader refuses such a file:** "unknown variant
    `bogus`", and "invalid type" for a `mode` of 5.

**Answered: F-567, an ambiguity. §2.19, "Two files".**
- **A refusal is of the file refused.** Where either file is refused,
  the row of the two ends is not asked.
- **A tool may ask the router's rows** of a router's file that loads,
  beside a far end's that does not. Or it may stop at the first
  refusal, and report no verdict. Both are sound: neither reports a
  clean check of what it did not read.
- **The reference stops,** exit 2. zk2py reads both as data.
- **§5's first and third rows** list the case under "Not asked".

**Answered: F-565, minor, and F-566, a gap. Appendix B, "What a horizon
costs a medium".**
- **An SDU is 23 bytes over its payload:** the put's 4, the frame's 3
  and the lean stack's 16. The text named 16 and 3. H4 measured it: a
  35-byte payload in a 58-byte SDU, 74 of 74.
- **Why 4 here and 5 above.** A put's length takes a second byte from
  128 bytes. A 216-byte frame's put is 5 over it.
- **LoRa's columns are derivable now.** The appendix gives the modem
  maker's formula, its five parameters, the symbol times, and the SF12
  tile: a 2-byte header, 49 bytes, a 4-byte check after the SDU. It
  gives each SDU's air to the microsecond.
- **Recomputed for this entry:** all 40 cells of the table, from the
  text alone.
- **Still the model's.** The columns were never measured on LoRa, and
  the appendix says so, with the model's source.
- **W2 on a link with no face, measured:** 176.6 KB a day as one owner
  heartbeat, 175.8 KB by the layout. Its three heartbeats measured
  226.8 KB, and the model's 245 KB has each alone in its SDU: 46 of 153
  puts went two to an SDU.
- **Core 0.108's entry** says "a 39-byte put in a 58-byte SDU". That is
  the same count: 35 and 4.

**Answered: F-552, minor. `scenarios-v2.md` §2, Expected 1.** The plan
also lets the `link` owner heartbeat key cross, lists it as `probe-a`'s
evidence, and denies the `host` one by name. No step changed:
`freshness.v2`'s scenarios §8 runs an owner heartbeat across such a
face.

**Answered: F-554, minor.** `link.v1` 0.20's entry said "`link.v2` 0.18
lets the `link` class's key cross". It is 0.19. That entry is `v1.md`'s
newest, and is corrected where it stands.

**Deliberately not changed.**
- **No keyword.** §2.19's "It MUST report what the fixture reports"
  stands, and now cites five cases more.
- **No plan of the first 48 cases** of `v2/plan.json`, and `plan.json`
  is as it was.
- **`frame_over_batch`** still reads the payload alone. The put's 4 or
  5 bytes and the frame's 3 are in the appendix, and no rule counts
  them.
- **The table's figures.** None moved.
- **The header** is still written against core 0.108.

## link.v2 0.21 — 2026-11-21: editorial: Appendix B, what a horizon costs a medium, no rule changed (#1110)

#1110 chose one heartbeat per owner and class of exposure
(`freshness.v2` 0.9, this text's 0.19), with a longer horizon as
guidance, never a mechanism. This version is that guidance.

**Added: Appendix B, "What a horizon costs a medium".** Guidance, no
rule.
- **A table** prices a day of three heartbeats and of one owner
  heartbeat, at horizons from 60 s to 3,600 s, on RF and on LoRa at SF7,
  SF9 and SF12. It is computed from core §7.5's layouts on the model of
  `docs/zk2/constrained-overhead-review.md`'s Appendix A: each put alone
  in its SDU, the lean stack and the face's 3-byte frame.
- **What it says.** At a 60-s horizon LoRa does not carry heartbeats in
  either form. The owner heartbeat about halves the bill, and only a
  longer horizon divides it. A deployment states that horizon in its own
  contracts. The standard profiles' horizons cannot move, and nothing of
  theirs crosses a face.
- **The figures** were computed twice, by two scripts that shared no
  code.

**Deliberately not changed.**
- **No rule, keyword, fixture, section number or label.** A face's
  `horizon_s` still warns of a shorter horizon and overrides none
  (§2.12).
- **No per-face horizon.** A reader ages a member against its contract's
  horizon alone.
- **Not measured.** The table rests on the report's model. W2 has not
  run again with an owner heartbeat.

## link.v2 0.20 — 2026-11-21: editorial: Appendix B holds the LoRa SF9 and SF12 runs, and the batch a driver leaves zenoh; §2.19, a file zenoh refuses, no rule changed (#609, #988, #989)

#989's zk2c runs crossed zenoh-modem's SF9 and SF12 faces
(`docs/zk2/measurements/wire-baseline/README.md`, "W1-73 at LoRa SF9
and SF12"). Appendix B's "Keep-alives beside frames" held the SF7 and RF
runs alone. This version adds the two, and what the runs showed of the
batch. It also answers zk2py round 112's F-546, in §2.19. 0.19 is
#1110's, the entry below.

**Added: Appendix B, "Keep-alives beside frames", SF9 and SF12.**
- **SF9:** 624 uplink keep-alives a day beside the frames, 103 s of air,
  of §2.16's none to 720. A keep-alive went before 26 frames of 30.
- **SF12:** 72 a day, 107 s of air, of none to 96. One went before 6
  frames of 8.
- **Idle:** 720 a day each way at SF9 and 96 at SF12, as §2.16 counts
  them. Neither link opened again.
- **The uplinks:** 746 s of the duty's 864 s at SF9, and 864.5 s at
  SF12, with the mock owner's frames, a full record on every other one.
  Nothing in the runs' path enforces the duty.
- **§2.16 holds as written.** Both faces run an interval equal to their
  cadence, where it says none to one keep-alive a gap, and both counts
  are inside that range. The rule gives the range, never the share.

**Added: Appendix B, "The batch a driver leaves zenoh".**
- **Measured:** under zenoh-modem's lean stack zenoh ran a batch of
  206 B on RF, 208 B at SF7, 101 B at SF9 and 210 B at SF12. The
  policies state 222, 224, 117 and 224, each its bare driver's.
- **So a full record fragmented on every face,** and the plans of RF,
  SF7 and SF12 warn of none. The plan is right by its rule:
  `frame_over_batch` judges the batch a policy states.
- **The warning reads the payload.** By the anatomy the runs measured,
  zenoh's message is 8 B longer, and 2 B of the batch are its length.
  A payload fewer than 10 B under the batch would fragment unwarned.
  The appendix says so, and that no run wrote such a frame.

**Added: §2.19, "A file zenoh refuses" (zk2py round 112's F-546, an
ambiguity).**
- **Before:** a value zenoh refuses at load "is `transport_differs`".
  Round 112 (PR #1138) measured `zenctl check face` of fc16a564 under
  `zenoh-1.10.1`: exit 2, "zenoh refused the config", for a `null` at
  each of the seven keys and for a string lease. So the reference's
  tool never reported `v2/transport.json`'s case 24 of a file, under
  that case's own binding.
- **Two layers, each named now.**
  - The codes are findings over the keys a configuration states. The
    fixture's `router` is those keys, however a tool read them.
  - Reading the file comes first. A tool that reads it through zenoh's
    own loader names zenoh's refusal and asks no question. A tool that
    reads it as data reports `transport_differs` at the key.
- **§5's first row** lists the refused file under "Not asked", for
  each row that reads the file, as its catalog row lists a catalog core
  §8.6 refuses.
- **The reference does both, by binding.** `check_transport` is the
  findings, and the fixture runs it. `zenctl check face` loads through
  zenoh under `zenoh-1.10.1`, and reads as data under `zm-1.10.2-r1`.
  Nothing in it changes.
- **No keyword.** "It MUST report what the fixture reports" stands, of
  the configuration a tool read.
- **Not asked of every tool:** to read a file as data. A tool that
  loads through zenoh learns what a data reading cannot: that zenoh
  refuses the file whole.

**Deliberately not changed.**
- **`frame_over_batch`** (`link.v1` §2.8) still compares a frame's
  payload with `batch_bytes`. Whether it should count the put's and the
  frame's bytes is an open question, written up for an issue.
  - The 8 B are one anatomy's: a 16-bit sequence number, a key its far
    reader declared, priority `data`. Another face's message is longer.
  - No frame at the bound was measured.
  - A changed rule moves the plans of `v2/plan.json`'s cases 14, 15 and
    17, which the reference must derive first.
- **No policy's `batch_bytes`.** zenoh-modem's faces state their bare
  drivers' batches still. The batch under the lean stack is
  zenoh-modem's to state.
- **§2.16** and every section but §2.19 and §5's first row. No
  keyword, fixture, section number or label moves.
- **SBD** has not run.

## link.v2 0.19 — 2026-11-21: §2.9, an owner heartbeat crosses by its class; §2.16, its put weighed against the batch (#1110)

`freshness.v2` 0.9 lets an owner confirm several interfaces in one put,
one per class of exposure. `link.v1` 0.20 keeps both classes' keys off
its faces. This text lets the `link` class's cross.

**Added: §2.9.**
- **The `link` class's key** crosses a face exactly when a listed
  interface's heartbeat crosses it (a MUST).
- **The `host` class's key** crosses no face on which `freshness.v2` is
  listed (a MUST NOT).
- **In the denies.** `freshness.v2`'s stream carve holds
  `heartbeats/link` and `heartbeats/host` as templates. Wherever a
  heartbeat crosses, the plan denies
  `zk2/*/*/freshness.v2/stream/heartbeats/host/**`.
- **A crossing heartbeat, wherever one is weighed.** The `link` key is
  liveness evidence of each listed service that implements an interface
  whose heartbeat crosses. Its horizon is the shortest among the `link`
  collections of that service's listed interfaces. `horizon_under_face`
  and `keep_alive_not_suppressed` weigh it, `at`
  `freshness.v2/stream/heartbeats/link`.

**Added: §2.16, an owner heartbeat's put against the batch.**
- `block_over_batch` warns of a face the `link` key crosses when a
  listed service's longest owner heartbeat is above `batch_bytes`.
- **Why that code**, for a `drop` put. Zenoh fragments it the same, and
  one lost fragment loses every group. A code keeps one severity, and
  this one is a warning already.
- **Its longest put** is stated bit by bit: every `link` collection's
  longest section, a size per group, 8 bytes of envelope.

**The header** restates `link.v1` text 0.20, and is written against core
0.108, whose §7.5 defines the owner heartbeat.

**Evidence.** `conformance/v2/plan.json`, 48 cases.
- **Fourteen faces let `probe.v1`'s heartbeat cross**, in cases 5, 6, 8,
  9, 10, 12, 19, 20, 22, 23, 44 and 45. Under a `link.v2` policy each
  plan gains `stream:freshness.v2`, the `host` key's deny, and the `link`
  key among `probe-a`'s evidence. Case 6 gains its `horizon_under_face`.
  Case 10 is a `link.v1` policy: it gains `link.v1` 0.20's deny of both
  classes, and no evidence.
- **How they were checked.** Cases 5 and 6 were written by hand from
  §2.9 before the reference derived them, and the two agree. The ten
  others differ from their plans before by those keys alone.
- **Cases 46 and 47 are new, written by hand** from §2.9 and §2.16, and
  the reference derives the same plans. One service's `link` owner
  heartbeat holds two groups, one with a collection of cardinality
  1,000: 1,211 bits, a put of 160 bytes. Case 46's batch is 159 bytes,
  and it warns `block_over_batch`. Case 47's is 160, and it does not.
  An interface whose one collection is `host` has no group there.
- **An inline resource may state `cardinality`,** which the longest put
  reads. A templated one that states none is read as no ceiling.
- **Cases 14 to 18** carry zenoh-modem's catalog, which appends
  `freshness.v2`'s revision 1.1: `8982cc41`. Their plans name it, and
  nothing else in them moves, since no heartbeat crosses those faces.

**Read where the text does not say.** A group is counted, for the
horizon and for the longest put, for an interface that has a heartbeat:
one a revision of which uses `freshness.v2`. An owner covers an
interface in place of its heartbeat (`freshness.v2` §2.4), so an
interface with none has no group. §2.9 and §2.16 say "listed interface"
alone. No case pins the difference.

**Deliberately not changed.**
- **The heartbeat's crossing.** `link.v1` §2.9's rule holds.
- **No per-face horizon.** `horizon_s` stays a budget floor.

## 0.20 — 2026-11-21: §2.9, no owner heartbeat crosses a face (#1110)

`freshness.v2` 0.9 lets an owner confirm several interfaces in one put,
an owner heartbeat, on `…/freshness.v2/stream/heartbeats/<class>`
([`../freshness/CHANGELOG.md`](../freshness/CHANGELOG.md)). This text's
plan carved `freshness.v2`'s stream denies from the per-interface
heartbeats alone. So wherever one heartbeat crossed, no deny named the
new keys. Under `allow`, both classes' owner heartbeats would have
crossed, the `host` collections' digests and bits with them.

**Added: §2.9, "No owner heartbeat crosses".**
- **The rule.** Wherever `freshness.v2` is a listed interface, a
  generator MUST NOT let an owner heartbeat's key cross a face, whatever
  its class.
- **In the denies (§2.7).** `freshness.v2`'s stream carve holds its
  template `heartbeats/{class}`, which never crosses. Wherever a
  heartbeat crosses, the plan denies
  `zk2/*/*/freshness.v2/stream/heartbeats/**`. Where none crosses, the
  whole deny already covers it.
- **The owner's side.** An owner whose collections cross a face of this
  text's policy keeps their interfaces' heartbeats. `freshness.v2` §2.4
  and §2.9 say so.

**Why a deny, and not `link.v2`'s rule.** `link.v2` 0.19 lets the `link`
class's key cross where a heartbeat does. This text has no notion of a
class crossing, and faces are moving to `link.v2`. The deny is the safe
side: nothing new crosses a `link.v1` face.

**Evidence.** `plan.json`'s cases 12 and 14 gain the deny beside
`heartbeat/notes.v2`'s. A new case 17 is case 12 without `notes.v2`:
every heartbeat crosses, and the stream deny of `freshness.v2` holds the
owner heartbeat keys alone. The three denies were derived twice from the
text. The rest of case 17's plan is case 12's, less `notes.v2`'s denies.

**Deliberately not changed.**
- **The heartbeat's crossing.** It crosses exactly where a collection of
  its interface does, as before.
- **Liveness evidence and warnings.** An owner heartbeat is none, and
  draws none.
- **The header** is still written against core 0.32.

## link.v2 0.18 — 2026-11-21: §2.19, a `null` among the eight keys; §2.18, the far end's block unfilled; `keep_alive_not_suppressed` pinned below the interval, no keyword changed (#609)

zk2py round 110 read 0.15 to 0.17 cold, beside core 0.106. It filed
F-529 to F-534 against this text, its fixtures and zenoh-modem's
mapping: five minor errors and an ambiguity. This version answers the
six.

**Changed: §2.19, a `null` among the eight keys (F-532, an ambiguity).**
- **Before:** "A `null` reads as left out: as the value, at a mode, or as
  the `mode`." The three places are `timestamping/enabled`'s and the
  `mode`'s. The text said nothing of a `null` at one of the eight keys.
- **Read: zenoh 1.10.1's configuration.** `routing/interests/timeout` is
  an `Option<u64>` (`zenoh-config`'s `lib.rs`, line 626), which the
  router fills with its default, 10,000
  (`net/routing/dispatcher/tables.rs`, line 186; `defaults.rs`, line
  160). The seven other keys are not optional: `lease`, `open_timeout`
  and `accept_timeout` are `u64`, `keep_alive` a `usize`, `batch_size` a
  `BatchSize`, `sequence_number_resolution` a `Bits` and
  `wait_before_close` an `i64`. zenoh refuses a `null` at each when it
  loads the file. zk2py measured the same on zenoh-python.
- **Now:** a `null` reads as zenoh reads it. At
  `routing/interests/timeout` it is left out, read at the binding's
  default, as the three places were. At each of the seven other keys it
  is no value zenoh runs: `transport_differs`, as a string is, and
  `wait_under_lease` skips it.
- **Why not the letter,** a `null` there a value stated and so
  `transport_differs`: a router given `timeout: null` runs 10,000. Under
  a policy whose `interests_timeout_ms` is 10,000 it runs the policy's
  transport, and the error would be false.
- **The reference** reported `transport_differs` there
  (`zenctl check face`, observed), since `StatedTransport` kept that
  `null` as a value stated. It changes with this version: the key reads
  as not stated, at the binding's default, and `check face` shows it so.
- **The fork types the key alike.** `zm-1.10.2-r1` (`marcpardo/zenoh`,
  2454b10c) declares it an `Option<u64>` (`zenoh-config`'s `lib.rs`,
  line 630) and fills it the same way (`tables.rs`, line 186;
  `defaults.rs`, line 160). Its seven other keys are not optional
  either.

**Changed: §2.18, the far end's block unfilled (F-531, minor).**
- **Before:** "zenoh loads no user without a password, and opens no
  dictionary it cannot read, so the far end runs none of it unfilled."
- **Read: zenoh 1.10.1's usrpwd**
  (`unicast/establishment/ext/auth/usrpwd.rs`). An unreadable
  `dictionary_file` is an error, "Invalid user-password dictionary file"
  (lines 73 to 76). A user with no password is no error: the end holds
  no credentials (lines 105 to 111). An acceptor refuses a wrong
  password, "Invalid password" (line 424).
- **Now:** only the dictionary stops the far end, which does not start
  from the block as written. With its dictionary filled in and its
  password not, it starts, and presents the placeholder, or no user
  where the password is removed. The near router refuses its link either
  way, and a far router runs attached to nothing.
- **Measured by zk2py** on a zenoh-python router. zenohd itself was not
  run.

**Changed: Appendix B, zenoh-modem's plans by number (F-534, minor).**
"Their plans are `plan.json`'s last five cases" was written at 0.5, and
true then. They are cases 14 to 18, counted from 0, of 46. The text
names them, and no longer counts from the end.

**The evidence.**
- **`v2/plan.json`, case 44 (F-529, minor).** It kept case 5's
  `keyframe_s`, 900, at a cadence of 45 s. `probe.v1`'s `frames/link`
  reaches a full record every 15 × 45 s, 675 s, so the case was refused
  `keyframe_unreachable` and showed no plan. It now asks 675 s. Its plan
  is case 5's with the frame at 45 s: no `keep_alive_not_suppressed`,
  and `frame_over_interval`, since 45 s is below the face's `interval_s`
  too.
- **`v2/plan.json` gains case 45:** case 5's face whole, under a lease
  of 240,001 ms. The frame's 60 s × 4 is 240,000 ms, one below the
  lease, so the plan warns no `keep_alive_not_suppressed`. Case 5, at
  240,000 ms, warns. The two pin §2.16's inequality on both sides.
- **Both were written by hand** from case 5's plan and §2.7, §2.8 and
  §2.16, then compared with the reference's `zenctl acl gen`: equal.
- **`v2/plan.json`'s description (F-530, minor)** says what a case's
  `users` is, as the 0.15 entry did.
- **Case 15's note,** zenoh-modem's SF7 face, said the uplink pays a
  keep-alive between two frames. At twice the interval it pays one, and
  a second before each frame later than the one before (§2.16).
- **`v2/transport.json` gains cases 24 to 26.** Case 24 is a `null`
  lease: `transport_differs`, and no `wait_under_lease`. Case 25 is a
  `null` `routing/interests/timeout` under a policy at 40,000 ms: left
  out, at 10,000, so `transport_differs`. Case 26 is the same `null`
  under a policy at 10,000 ms: left out, at the policy's value, and no
  finding. The reference passes the three.

**zenoh-modem's mapping (F-533, minor)**, `examples/zk2/zenoh-modem/`.
Its notes priced each face's keep-alives by the rule 0.17 replaced.
- **Re-priced by §2.16.** RF, SF9, SF12 and SBD run a cadence equal to
  the interval: none to one uplink keep-alive a gap, where the notes
  said none. SF7 runs twice the interval: one to two, where they said
  one.
- **The figures.** At SF7, 1,440 to 2,880 a day, 74 s to 148 s of air,
  2,160 and 111 s measured. At SF9, up to 720 and 119 s. At SF12, up to
  96 and 142 s. On SBD, up to 48 paid messages. On RF, up to 1,440, 336
  measured under the lean stack.
- **Two worst cases exceed their budgets.** SF12's frames with every
  reading present take 785 s to 927 s of the duty's 864 s. SBD takes 96
  to 144 messages of about 96. The notes say so. The intervals are the
  adopter's to move (§2.16).
- **The plans' warnings** are listed as cases 14 to 18 draw them, and
  `MIGRATION.md` §6 drops #1107 and #1108, which landed.

**Deliberately not changed.**
- **No keyword.** §2.19's MUST reads the fixture, as it did. One answer
  moves: a `null` `routing/interests/timeout` at the binding's default.
- **§2.16.** F-529 was the fixture's error. The text stands.
- **zenoh-modem's policies.** Only their comments move. Each face keeps
  its lease and its cadence.
- **The header** is still written against core 0.100.

## link.v2 0.17 — 2026-11-08: §2.16, what a face's keep-alives cost beside its frames, as zenoh's timer counts them, and `keep_alive_not_suppressed` at the interval (#1108)

The zk2c runs of #989 measured a face's keep-alives beside its frames.
At LoRa SF7, a 30-s interval and a frame a minute, the uplink sent 2,160
keep-alives a day. §2.16's arithmetic expected one between two frames,
1,440. On RF, the interval and the cadence both 60 s, it sent none bare
and 336 a day under the lean stack, where §2.16 expected none.

**Read: zenoh 1.10.1's keep-alive timer** (`io/zenoh-transport/src/unicast/universal/link.rs`).
- **A batch sent resets it.** The transmit task resets the timer once it
  has sent a batch (`write_loop`, line 337).
- **The timer task** sleeps until the last reset plus the interval, and
  sends a keep-alive only when no batch was sent meanwhile. It then
  counts the next interval from that keep-alive (`TimeoutTracker::new`,
  lines 559 to 574).
- **Nothing else counts.** A keep-alive does not reset the timer, and
  nothing received does. The fork `zm-1.10.2-r1`'s file is the same,
  byte for byte.

**Changed: §2.16, "Data spares the keep-alives".**
- **Before:** "A batch sent resets its end's keep-alive interval. So an
  uplink that sends data at least once an interval sends no
  keep-alive."
- **Now:** an end sends a keep-alive one interval I after the later of
  the last batch it sent and its last keep-alive; what it receives does
  not count. Between two batches a cadence C apart it sends ⌈C/I⌉ − 1
  where C is no whole multiple of I.
  Where C is a whole multiple of I, the last falls due when the next
  batch does, and goes first when that batch is later on its schedule
  than the one before: between C/I − 1 and C/I a gap.
- **A cadence equal to the interval** is that case, so a batch spares
  the keep-alive only when it is no later on its schedule than the one
  before. A face that is to spare them all runs an interval above its
  cadence by more than its batches' lateness.
- **Why the measurements differ.** At SF7 the second keep-alive of each
  gap raced the next frame, and went first in half the gaps. On RF the
  one keep-alive a gap raced the frame, and went first in 23 % of them
  under the lean stack.

**Changed: `keep_alive_not_suppressed` follows §2.16.** It warns of a
face whose shortest crossing cadence is the keep-alive interval or above
it: cadence × `keep_alive` ≥ `lease_ms`, where it was >. At the interval
itself each keep-alive races a batch, so the uplink pays keep-alives
beside its data as its batches' lateness falls.
- **Who draws it now.** zenoh-modem's RF, SF9, SF12 and SBD faces, each
  at its frame's cadence, and every probe face at 60 s with a 60-s
  interval.
- **The message** `acl gen` prints says "the keep-alive interval or
  above it".

**Changed: Appendix B.** "Keep-alives beside frames" holds zenoh's
timer with file and line, and both measurements. The RF, SF9, SF12 and
SBD faces' notes say a keep-alive goes before each frame later than the
one before, and name the warning, where they said the frames paid
none.

**Deliberately not changed.**
- **No rule's keyword.** §2.16 states how zenoh's keep-alives fall, as
  it did; what a face pays beside its frames is its arithmetic.
- **zenoh-modem's faces** keep their intervals: they are the adopter's,
  and §2.16 now prices them.
- **The idle figure.** 2 × 86,400 × `keep_alive` / (`lease_ms` / 1,000)
  a day holds, and measured exactly.
- **The header** is still written against core 0.100.

**The evidence.**
- **`scenarios-v2.md` gains §5:** N's keep-alives beside puts at half
  the interval (none), one and a half (one a gap), two (one a gap, and
  one more before each put later than the one before) and one (that race
  alone), at a 250-ms interval. The reference runs it as
  `zenkey-fleet/tests/link_face.rs`' `v2_s5_data_spares_the_keep_alives`.
- **`v2/plan.json` gains case 44** (from 0): case 5's face with its frame
  every 45 s, below the 60-s interval, which draws no
  `keep_alive_not_suppressed`. Cases 5, 8, 9, 12, 14, 16, 17, 18, 20, 22
  and 23 draw it now, each at its interval; 5, 14, 16, 17 and 18 say so.

## link.v2 0.16 — 2026-11-08: editorial: `scenarios-v2.md` §3 hears an event no owner stamps, and §2.18's block is three objects, no rule changed (#609, #1106)

zk2py round 109 read 0.13 and 0.14 cold, beside core 0.105. It filed
F-524 and F-525 against this text, a contradiction and a minor error.
This version answers them. Core 0.106 answers the round's other three
([`../../CHANGELOG.md`](../../CHANGELOG.md)).

**Changed: `scenarios-v2.md` §3, what F hears (F-524, a contradiction).**
- **Before:** F subscribed to `…/radio.v1/state/oper`. Expected 2 said
  its sample carries no timestamp, and Expected 4 N's in the control.
  But `radio.v1` uses `freshness.v1`, and `oper` declares
  `freshness.ttl_s` 4. So core §4.3's table lists it, and its owner sets
  a Zenoh timestamp on every put. A router stamps only a put that
  carries none (core Appendix B). With a conforming owner, F's sample
  carries the owner's stamp in both runs, never N's.
- **Now:** F subscribes to `…/radio.v1/events/fault/*`, an event that
  crosses whole, and the owner publishes `fault` until F receives an
  occurrence. The table lists no event, so a timestamp on one is a
  router's. A setup bullet says why `fault`.
- **Why not keep `oper`,** expecting its owner's stamp alone: the
  control would then show nothing of N's stamping.
- **The reference's test** reads `oper`, put by a stand-in owner with no
  timestamp, as no conforming owner of `radio.v1` puts it. Moving it to
  `fault` is listed for a Rust lane. zk2py observed `fault` carry no
  timestamp under the block, and N's in the control.

**Changed: §2.18, the block's objects (F-525, minor).**
- **Before:** "the router's top-level `transport` and `routing`
  objects", and a configuration holding a `transport` merges the two.
  Since 0.13 the block holds `timestamping` too, and the far end's bullet
  counts three objects.
- **Now:** the block is three objects. A configuration that already
  holds one of them merges the two, key by key: its `transport` may hold
  its authentication and its TLS, and its `timestamping` a
  `drop_future_timestamp` (`health.v1`'s scenarios §4 set one). Where
  both state a key, the merged file keeps the block's value, which §2.19
  checks.
- **The reference** writes the block and asks for the merge by hand. Its
  comment names `transport` alone, which is listed for a Rust lane.

**Deliberately not changed.**
- **No rule.** §2.18's MUSTs, §2.19's codes and §5's rows are as they
  were.
- **A generator merges nothing.** It writes the block, and the
  deployment merges it into the router's configuration. zk2py's merge
  keeps the block's value, as the text now says of the merged file.
- **No fixture.** `v2/transport.json` holds its 21 cases.
- **The header** is still written against core 0.100.

## link.v2 0.15 — 2026-11-08: §2.5, the end that opens, and the far end's user; §2.19, a `null` read as left out (#1107)

#989's zk2c runs found that a face whose far principal is a user name
binds only when the far end opens the link. With the near router
opening, the ground's router refused the handshake ("Recv InitSyn.
Expected extension"). And credentials on the ground's router made it ask
a user of every session that opened to it, the ground's own tools
among them. The face policy, this text and the far end's block said
none of this.

**zenoh's usrpwd, read.** `zenoh-transport`'s
`unicast/establishment/ext/auth/usrpwd.rs`, at 1.10.1 and at
`zm-1.10.2-r1`, which are the same:
- **An opener** that holds credentials sends its user and an HMAC of its
  password, keyed by the acceptor's nonce. One with none sends nothing.
- **An acceptor** that holds credentials or a dictionary asks this of
  every opener. It refuses one that sends none ("Expected extension"),
  or a user its dictionary does not hold ("Invalid user"). It binds the
  link to the opener's user.
- **No acceptor presents a user.** A link a router opened carries no
  user name (`UsrPwdId(None)`), so no subject selected by a user name
  matches the session over it. mTLS differs: each end reads the other's
  certificate's CN.

**Added: §2.1, a face's `opens`.** `"far"`, the default, or `"near"`,
only on a `south-region` face. `"near"` on a `client` or device face is
`bad_value`: their far end is a client of the near router, which opens
its link. A link.v1 policy's `opens` is `unknown_field`.

**Added: §2.5, the end that opens.**
- **The MUST.** A generator refuses a deployment whose face the near
  router opens while it binds the face's far principal by a user name:
  `near_opens_user`, an error at `opens` (§2.3's table). The near router
  would bind the far end's link to no subject, and under `deny` grant it
  nothing.
- **The far end's credentials.** The far end opens with the far
  principal's user and password. With them, it asks a user of every
  session that opens to it, so its own sessions each need one in its
  dictionary.

**Added: §2.18, the far end's credentials.** Where the faces other than
device faces share one far principal, and the deployment binds it by a
user name, the far end's block names it: `transport.auth.usrpwd.user`.
Its `password` and `dictionary_file` are placeholders. zenoh refuses a
user with no password, and the far end opens neither unfilled.

**Stated: §2.19, a `null`.** A `null` `timestamping/enabled`, a `null`
at a mode and a `null` `mode` are read as left out, as zenoh 1.10.1
reads an absent optional value. The reference read them so already.
review-bot's note on #1114.

**Changed: §5 and Appendix B.** §5 asks whether the near router can
bind the far principal by its user name. Appendix B says the ground
opens each of zenoh-modem's faces, whose far principals are user names.

**Deliberately not changed.**
- **No check of who connects.** A router's `connect` and `listen`
  endpoints are the deployment's, beside the block: a tool reads no
  direction from them. zk2c's RF face ran `client` with the node
  connecting, against the shape, and no file says so.
- **The near router's dictionary** is not written. Its users and their
  passwords are the deployment's, as they were.
- **No subject by link protocol** spares a session the far end's
  handshake: zenoh asks a user of every opener, over every link.
- **The header** is still written against core 0.100.

**The evidence.**
- `v2/lints.json` gains six cases, 75 in all: `opens` on a `south-region`
  face and stated `"far"` on a `client` one, `"near"` refused on a client
  and a device face, two values refused, and a link.v1 policy's
  `unknown_field`.
- `v2/plan.json` gains three, 44 in all. A case may give `users`, the
  principals the deployment binds by a user name. `near_opens_user`
  refuses the near router opening a face to `ground-router`; the same
  face to a CN, and the far end opening it, are planned.
- `v2/transport.json` gains three, 24 in all: a `null` at the router's
  mode, a `null` value with a `null` mode, and a `null` at a peer's mode.
- `scenarios-v2.md` gains §4: the generated pair opens from the far end
  and binds, a session with no user is refused by the far router, and the
  near router opening binds nothing.

## link.v2 0.14 — 2026-11-08: editorial: §5 asks of a face with no `frames` or no `events`, and 0.12's evidence counted, no rule changed (#609, #1098)

zk2py round 108 read 0.12 cold, and filed F-519 and F-520 against this
text, both minor. This version answers them. Core 0.105 answers the
round's other three ([`../../CHANGELOG.md`](../../CHANGELOG.md)).

**Changed: §5, whether a frame or an event crosses a face (F-520).**
- **Before:** yes when "the face lists it or lists no frame", and the
  same of an event. §2.1 says an empty `frames` lists no frame, and an
  empty `events` no event. So the rows let every exposed one cross a
  face with `frames = {}` or `events = []`, where §2.7 lets none cross.
- **Now:** yes when the face lists it, or has no `frames`. An event's
  row says "has no `events`". An empty list lists none, so nothing it
  could list crosses, as §2.7 says.
- **No rule changed.** §2.7's MUSTs said so already, and `v2/plan.json`'s
  case 38 (from 0) reads an empty `events` so. zk2py reads §2.7 too.

**Erratum: 0.12's evidence (F-519).** Its entry said `v2/plan.json`
gains three cases, 40 in all. It gained four, 41 in all.
- **The fourth,** case 40 (from 0), came in a later commit of #1098: a
  face that lists an event its contract does not expose `link`. The
  event is denied, and no `event_unknown` is drawn.
- **It is the only case** of §2.7's "Listed and not exposed".
- **The line is corrected** in 0.12's entry, which says that it was.

**Deliberately not changed.**
- **§2.1's** "An empty `events` lists no event", and its `frames` twin.
  They say what §2.7 reads, and §5 now agrees with them.
- **No fixture.** `v2/plan.json` holds its 41 cases, as they were.
- **The header** is still written against core 0.100.

## link.v2 0.13 — 2026-11-08: §2.18, the near router's timestamping off; §2.19, `face_timestamping` (#1106)

zenoh enables timestamping by default for a router, and a router with it
enabled stamps every unstamped put it routes. Core §8.2 says a deployment
SHOULD turn it off on a router that forwards onto a constrained face, and
the block a generator wrote said nothing of it. The zk2c runs of #989,
which ran zenoh-modem's RF router from the generated block, set it off by
hand: in a loopback check, every put through a default router carried the
router's 26-B timestamp.

**Added: §2.18, timestamping off.** A generator MUST write the near
router's timestamping off beside the transport, for a router and for a
peer, `timestamping: { enabled: { router: false, peer: false } }`.
- **Both modes,** since a deployment runs the near router as either, and
  zenoh reads the value for the mode the process runs.
- **The far end's block** holds it too: a far router routes onto the
  face from its side.

**Added: §2.19, `face_timestamping`.** A warning, with no face, `at`
`timestamping`: the router stamps what it routes, read at the mode it
runs. A tool reads the configuration's `mode`, `router` where it states
none, as zenohd runs. It reads `timestamping/enabled` as a boolean,
whatever the mode, or as a value per mode. A mode it leaves out is at
its default: on for a router, off for a peer and a client. It is a
warning, as core §8.2's SHOULD.

**Changed: §5.** It asks whether the router stamps what it routes onto
the face.

**Deliberately not changed.**
- **The far end's configuration is not checked** for its timestamping.
  It may be a client session's, whose mode the file need not state.
- **No policy key.** Timestamping is no setting a face chooses: every
  face router runs it off.
- **The header** is still written against core 0.100.

**The evidence.** `v2/transport.json` gains five cases, 21 in all: the
generator's block with its timestamping removed, a peer stamping by a
boolean, a peer that states none, a router whose value names the peer
alone, and a boolean `false`. Every case's `emit` writes timestamping off
for a router and a peer, and each router stated as the generator writes
it states that too. The three routers that state nothing gain
`face_timestamping`. `scenarios-v2.md` gains §3: a router run from the
block alone stamps no put onto the face, and the same block without its
timestamping stamps each with its own.

## link.v2 0.12 — 2026-11-08: §2.7, a face lists the events it carries (#1098)

`modem.v3` 3.4 exposes three events for a face (#991). A face listed its
frames and never its events, so every face that exposes let each exposed
event cross, whatever its medium could carry: SBD's plan and LoRa at
SF12's, where even one `rare` event exceeds the budget beside the frames,
let all three across.

**Added: §2.7, a face's `events`.** An array of entries `<iface>/<template>`,
each naming the event resource `<iface>/events/<template>`.
- **On a face with `events`**, a generator MUST let an event resource of
  a listed interface cross only when the face lists it and its contract
  exposes it `link`. The rest are denied by name, as an unlisted frame is.
- **A face with no `events`** keeps `link.v1`'s rule, and `events = []`
  lists none.
- **A listed event crosses whole**, never downsampled (`link.v1` §2.9).
- **Listed and not exposed**: it does not cross, as a listed frame its
  contract does not expose does not.
- **`event_unknown`**, an error, refuses an entry that names no event
  resource of a listed interface (§2.3's table).

**Changed: §2.1.** The face's table gains `events`, only with
`expose = "link"`. `events` is one value: a bad or repeated entry is
`bad_value` at `events`, once. A link.v1 policy's `events` is
`unknown_field`.

**Changed: §0, §5, Appendix A and Appendix B.** §0 defines a listed
event, §5 asks whether an event crosses a face, Appendix A has the row,
and Appendix B says what each of zenoh-modem's faces lists: RF the three,
LoRa at SF7 and SF9 the two `rare` ones, LoRa at SF12 and SBD none.
`face/device_fault` crosses RF alone, so RF's plan alone warns
`not_packed`, where Appendix B said no plan did.

**Deliberately not changed.**
- **No warning for an exposed event no face lists**, where a frame draws
  `frame_unlisted`: an event's owner publishes it for its own side's
  readers too.
- **No `events` in the plan's output.** A listed event has no cadence:
  the denies say what crosses, and a tool reads the plan's crossing
  resources (observer §7.5).
- **The header** is still written against core 0.100.

**The evidence.** `v2/plan.json` gains four cases, 41 in all: a face that
lists one event of two, an empty `events`, an entry that names no event
(`event_unknown`), and an event the face lists and its contract does not
expose `link`. This line said three cases, 40 in all, until link.v2
0.14's erratum (F-519). Its zenoh-modem cases list their events, as
their files do: SF7's and SF9's plans deny `face/device_fault` by name,
and SF12's and SBD's deny every event whole, `not_packed` left to RF's.
`v2/lints.json` gains six cases, 69 in all: `events` read, empty,
refused as one value and on a face that exposes none, and a link.v1
policy's `unknown_field`. `scope/faces.json` (observer §7.5) gains two,
19 in all: across lora0 at SF7, the events given narrowed to the two the
face lists, and `face/device_fault` refused; SF12's and SBD's scopes hold
their frame alone again. Each new case was written from the text, and
the reference reads it as written.

## 0.19 — 2026-11-08: editorial: rf0's plan denies modem.v3's JSON events by name, no rule changed (#1098)

Since `modem.v3` 3.4 exposes three events for a face (#991), the RF
face's plan carves `events:modem.v3`, its four JSON events by name, where
§2.9 and Appendix B said it denied `zk2/*/*/*/events/**`. §2.9's example,
Appendix B's plan and its note on the sketch say so.

**Deliberately not changed.**
- **No rule of this text.** A link.v1 face lists no events, so every
  exposed event crosses one that exposes: the three cross rf0's here.
- **The header** is still written against core 0.32.

## 0.18 — 2026-11-08: editorial: an event's key ends in its occurrence chunk, no rule changed (#980 C2c)

Core 0.103 has an owner key each occurrence by its run and seq, and
refuses a key that ends in a ULID. Appendix B's sketch note and
`scenarios.md` §4 name `…/events/<template>/<occurrence>`, core §1.2's
chunk, where they named a ULID.

**Deliberately not changed.**
- **No rule of this text,** and no fixture: the plan denies
  `zk2/*/*/*/events/**`, which matches either last chunk.
- **The header** is still written against core 0.32.

## link.v2 0.11 — 2026-11-07: editorial: `plan.json`'s zenoh-modem cases on catalog `0ff6bf6d`, no rule changed (#990, #609)

#1080 appended `freshness.v2` to zenoh-modem's `catalog.json`, whose id
moved from `e3a529fe` to `0ff6bf6d`, and moved its five face policies to
it. `v2/plan.json`'s cases 14 to 18 still held the old policies and
catalog. zk2py round 105 filed it as F-505, a minor error.

**Changed: `v2/plan.json`'s cases 14 to 18.** Each case's policy names
`0ff6bf6d`, as its face file does, and its `catalog` is today's
`catalog.json`, whose lineage ends at `e3a529fe`. Each plan expects
`0ff6bf6d` as its `catalog`.
- **Nothing else moves.** The cases load no `freshness.v2` contract, so
  `catalog_missing` reads the same crossing revisions, all in both
  catalogs. Each face's denies, frames, windows, liveness and findings are
  as before. `zenctl acl gen` over the five face files and today's
  catalog draws each case's findings.
- **Each policy reads equal to its file** again, as `scope/faces.json`'s
  description says of cases 14, 17 and 18.
- **The other fix,** saying in `examples/zk2/zenoh-modem/link.md` that
  the cases hold the plans at `e3a529fe`, would have kept two catalogs
  for one deployment.

**Deliberately not changed.**
- **No rule** of this text, and no other case.
- **The header** is still written against core 0.100.

## link.v2 0.10 — 2026-11-07: editorial: §2.21 points to a tool's scope, the face's plan, no rule changed (#990 V1)

Observer text 0.29 makes a tool's scope across a face the face's plan,
given the policy and the face. This text points to it from the reader's
section.

**Added: §2.21, "A tool's scope".** A tool given this policy and the
face declares nothing the plan keeps off the face (observer §7.5).
- **Why here.** §2.21 is where a reader across the face learns what it
  declares again. A declaration for a resource that never crosses costs
  the face at every reconnect, and again after every two horizons where
  `arq` is false.

**Deliberately not changed.**
- **No rule of this text.** The rule is observer §7.5's. The plan is
  §2.3's, unchanged, and no fixture of this profile moves.
- **The header** is still written against core 0.100.

## link.v2 0.9 — 2026-11-07: §2.11, windows floored only where a tombstone alone proves a delete (#977 E5)

Core 0.100 (#977's E3) answers a state GET by snapshot. A complete
snapshot omits a member deleted beyond the window, and a concrete member
read with no member draws a snapshot of no entry. So a late joiner across
a face learns of such a delete without a raised window. `link.v1` §2.11
floors every listed owner of state at the face's outage, for want of
that. This text, written against core 0.100, narrows the floor.

**Added: §2.11, which replaces `link.v1` §2.11 for a link.v2 policy.**
- **The rule.** A deployment MUST configure each listed service that
  owns a resource whose deletes only a tombstone proves, a device face's
  devices among them (§2.5), with a window of at least the face's
  `max_outage_s`. `[F: v2/plan.json, v2/lints.json]`
- **Those resources** are the per-key resources (core §4.2) and a
  template whose first chunk is a parameter, which has no snapshot key.
  The plan reads them from the revisions given, their `uses` included.
- **The plan's `windows`** lists only such owners, and
  `window_under_outage` reads that floor.
- **What the floor does not see.** Core S3 still raises the window of a
  collection an archive aligns from a peer archive, and a reader whose
  grant reaches part of a collection by a wildcard proves no absence.
- **So zenoh-modem's `rf0` keeps its 60 s window** on its faces: its
  states are read by snapshot.

**Changed: §0 and §5.** §0's readings name §2.11. §5's window row reads
§2.11's floor. Appendix A gains its row.

**The evidence.**
- **`conformance/v2/plan.json`:** 37 cases, 10 new on the SBD router's
  policy, whose face exposes nothing, so that only the windows move. They
  cover a template with a leading parameter, states read by snapshot, a
  `freshness.v1` state, the same under `freshness.v2`, a desired
  resource, a state metric, a governed interface, two revisions, and
  zenoh-modem's contracts.
- **17 faces of 15 earlier cases** lose their floor: probe.v1's,
  the device faces' among them, `tracker.v1`'s on its device face, whose
  note now says so, and zenoh-modem's five routers'. radio.v1's stays:
  its `oper` is a `freshness.v1` state, a per-key resource. The link.v1
  policies' plans are unchanged.
- **`conformance/v2/lints.json`:** 63 cases, 5 new with a deployment and
  its windows.
- **Written by an independent reading of the text.** The same script
  first reproduced every face's windows by `link.v1`'s rule, a device
  face's devices read as listed services, before applying this one.
  Checked, never blessed.

**Deliberately not changed.**
- **`link.v1` §2.11.** A link.v1 policy floors every listed owner of
  state, as before.
- **No other rule, plan member or finding.** The floor's form,
  `{service, min_s}`, is `link.v1`'s.
- **The status stays `draft`.** It restates `link.v1` text 0.16 still.

## link.v2 0.8 — 2026-11-02: editorial: Appendix B reads `modem.v3` 3.3's frames, no rule changed (#991)

#991 gives `modem.v3` revision 3.3. Its readings cross in three frame
resources over one record of all 73, one per horizon a medium can carry:
`frames/fast` (300 s), `frames/slow` (1,800 s) and `frames/paid`
(3,600 s). 3.2's nine are deprecated and `host`. zenoh-modem's faces
each list one, and two of their routers run a longer lease.

**Changed: Appendix B, which states no rule.**
- **The media table's SF9 row**, zenoh-modem's alone, is 480 s with 4
  keep-alives: the interval is the frame's 2 minutes, where 240 s put it
  at 3.2's minute. 1,440 keep-alives a day, 0.18 false closes.
- **zenoh-modem's faces**: RF and SF7 list `frames/fast` at 60 s, SF9 at
  120 s with a full record every 15 minutes, SF12 `frames/slow` at 900 s,
  and SBD `frames/paid` at 1,800 s.
  - SF12's router runs 3,600 s with 4 keep-alives, so its interval is the
    frame's. The reference's SF12 example keeps its 1,080 s row.
  - SF12's `interval_over_horizon`, `horizon_under_face` and
    `keep_alive_not_suppressed` are gone. SF9 draws `frame_over_batch`:
    `frames/fast`'s largest frame, 216 B by `link.v1` 0.16's delta
    records, is above its 117 B batch, and its 207 B full record
    fragments.
  - Every face's frame is liveness evidence, SBD's among them.

**Deliberately not changed.**
- **No rule or scenario changed.** `plan.json`'s last five cases take
  the new policies and `catalog.json`'s `e3a529fe`, which they carry
  inline. Their plans are re-derived: each lists its one frame and its
  evidence, denies 3.2's nine and the two others by name, and draws the
  warnings above. No other case moves.
- **The status stays `draft`.** zenoh-modem's `sx1262_config.v1` lists
  this text (G4). `modem.v3` 3.3 still lists `link.v1`.
- **The reference's media examples** (`examples/zk2/link/media/`) are
  unchanged, SF12's 1,080 s among them.
- **It restates `link.v1` text 0.16 still.** 0.17 changed no rule.

## 0.17 — 2026-11-02: editorial: Appendix B reads `modem.v3` 3.3, no rule changed (#991)

`modem.v3` 3.3 (#991) exposes three frame resources over one record of
all 73 readings, and deprecates 3.2's nine, now `host`. This text's
Appendix B and its head example described 3.2.

**Changed: wording that states no rule.**
- **Appendix B's RF plan** is the one `plan.json`'s first case derives
  from 3.3. `stream:modem.v3` denies 3.2's nine frames by name beside the
  seven reading subtrees. `frames/fast`, `frames/slow` and `frames/paid`
  cross whole, and each is liveness evidence, its horizon at least twice
  the face's interval. The packed states are under `state`, denied
  wholesale with the rest.
- **The head's contract example** is `frames/fast`, in place of 3.2's
  `frames/link`.

**Deliberately not changed.**
- **No rule or scenario changed.** `plan.json`'s first two cases and
  `lints.json`'s zenoh-modem cases read the contract from `examples/`.
  Re-derived, case 0's plan denies the nine and lists the three as
  evidence, as Appendix B says. Case 1 and the lints do not move.

## link.v2 0.7 — 2026-11-02: a device face, its instance subtree carved from `zk` (#982 H1)

Core 0.96 defines an owner on a first hop, and lets it hold its instance
token alone. The near side can find it by that token only where the face
lets the token cross, and `link.v1` §2.6 denies the whole of `@zk`. This
version is #982's H1 for the face: a face kind for such owners, and its
plan's carve.

**Added: §2.1, `attach = "device"` and `devices`.** A device face lists
its devices by address, `<system>/<service>`. `devices` is required with
`device` and refused with any other `attach`, as `region` is refused
with `device`. An empty list, an entry of other than two plain chunks
and a repeat are each `bad_value`, once. A device listed among
`services` or on another face is `device_listed`, an error.
`[F: v2/lints.json]`

**Added: §2.5, the device face.** Its far side is its devices' sessions,
each a client of the near router. The devices are listed: every rule of
`link.v1` that reads the listed services reads them, on every face, but
downsampling on their own face (§2.8). A generator MUST refuse a device
that implements `archive.v1` or a governed interface
(`presence_required`), and the plan warns of a device's `epoch` template
(`epoch_on_device`). Backhaul faces keep the whole `zk`.
`[F: v2/plan.json]` `[Sc: core constrained.md §10]`

**Added: §2.6, the carve.** On a device face, a generator MUST derive
three denies in place of `zk`.
- `zk` keeps the nine messages and both flows over interface tokens,
  member tokens and contract keys.
- `zk:instance:egress` and `zk:instance:ingress` deny the instance keys
  on the eleven pairs outside core §11.2's Own row.
- So an instance key crosses on the Own row's seven pairs alone: a
  device's token, its descriptor's queryable, puts and replies, and a
  near reader's GET and subscription.
- Whose instance keys is the grants' to decide: deny works by inclusion,
  and no set of denies holds every address but a device's.
- A generator MUST NOT carve `zk` on any other face, and a deployment
  MUST NOT carve it but as a device face's plan does.
  `[F: v2/plan.json, v2/lints.json]`

**Added: §2.8, a device's stream on its own face.** A generator MUST
NOT emit a downsampling rule for it: its puts arrive over that face, and
an egress rule there spares nothing. Its timed and templated streams are
still denied, the denies being per interface. `[F: v2/plan.json]`

**Added: §2.15, `zk_not_denied` on a device face.** The check reads the
carve's four key expressions, each on the pairs the carve denies it on.
A whole `zk` passes, and the carve on any other face is
`zk_not_denied`. `[F: v2/lints.json]`

**Changed: wording that states no rule.** The head says what a device
face is. §0 lists §2.5, §2.6 and §2.15 among the numbers this text adds
to, and names a device face and its devices. §2.3 gives a device face's
`attach`, and names its devices' interfaces in the deployment. §2.12: a
device's instance token is no liveness evidence. §2.18: the far end's
block is each device's. §2.20: the near side waits for a device's
replies. §5 and Appendix A have a row each.

**The fixtures.** `v2/plan.json`'s cases 22 to 26 and `v2/lints.json`'s
40 to 57 are the device face's. Each was written by reading this text,
not derived by the reference, which does not know `attach = "device"`
yet. Its `zenctl acl gen --face-policy` refuses case 22's policy:
`bad_value` at `attach`, and `unknown_field` at `devices`.
- A plan case's `implements` keys a device by its address, an inline
  interface's `uses` names `redundancy.v1` for `presence_required`, and an
  inline resource's `epoch` is new.
- A lint case may carry `link.v1`'s `block`.

**Deliberately not changed.**
- **One `far` per face.** A face's devices share its far principal.
  Devices that present distinct principals need faces of their own, each
  on link protocols of its own (`link.v1` §2.14).
- **The exposure denies** stay per interface, so a device's interface
  crosses as a listed service's does.
- **Member tokens** still cross and are denied: their owner holds them
  (core §8.1), and the plan warns.
- **The status stays `draft`,** used by zenoh-modem's
  `sx1262_config.v1`.
- **It restates `link.v1` text 0.16 still.**

## link.v2 draft — 2026-11-02: used by zenoh-modem (#985, G4)

The text's status moves from `experimental` to `draft`, the status of a
profile an adopter's mapping uses ([`../README.md`](../README.md), "The
process"). #985's G4 gives zenoh-modem's SX1262 a config contract,
`sx1262_config.v1` in `examples/zk2/zenoh-modem/config/`, which lists
`config.v2`, `freshness.v2` and `link.v2`. Its record is exposed `link`
and packed, as §2.17 asks, and crosses RF and LoRa as a push.
`zenkey-model/tests/profiles.rs` now reads an adopter's contracts in its
subdirectories too, so the index counts it.

**Changed: the status.** The index lists `link.v2` in its first table,
used by zenoh-modem, and the header's status reads `draft`.

**Deliberately not changed.**
- **No rule.** The text stays 0.6, written against core 0.91, and its
  fixtures, scenarios and tools are as they were.
- **`link.v1` stays draft,** listed by `modem.v3`, and zenoh-modem's five
  faces are `link.v2` policies as before.

## link.v2 0.6 — 2026-11-02: zk2py round 99's findings answered (#609, #988)

zk2py's round 99 read this text's 0.3 to 0.5 and `link.v1` 0.15 cold.
It filed F-465 to F-470, none a blocker. This version answers F-465,
F-469 and this text's half of F-468. `link.v1` 0.16 answers F-466,
F-468 and F-470, and core 0.93 F-467.

**Stated: §2.7, an empty `frames` (F-465).** §2.1 said "An empty
`frames` lists no frame", and §2.7 kept `link.v1`'s rule for "a face
with no `frames`". `frames = {}` could read as either.
- **Now:** it is a face with `frames` that lists none, so no frame
  resource crosses it. Each exposed one is denied by name, and draws
  `frame_unlisted` where no face of the policy lets it cross. §2.3 says
  the plan's `frames` is then empty.
- **Both readers** read it so: zk2py, and `zenctl acl gen` over
  `probe.v1`, which denied `stream/frames/**` by name and warned
  `frame_unlisted` at both frames. `v2/plan.json` gains the case.

**Stated: §2.3, revisions read together (F-469).** Whether a resource
is packed, timed or `block`, and its longest put, can differ between
the revisions given. The text read one. `zenctl acl gen` took a
resource's type and congestion from the first revision given that
declares it. Over `twin.v1`'s minor 0, raw, and minor 1, packed, it
warned `block_over_batch` alone. zk2py warned `not_packed` beside it.
- **Now:** what this text weighs is judged revision by revision, and
  the plan draws a warning that one revision would. A resource is packed
  only where every revision types it packed. It is timed where any
  declares `timing.deadline_ms`. Its longest put is weighed in each
  revision that declares it `block` (`block_over_batch`).
- **Why.** A service running the older minor puts raw bytes, or timed
  samples, across the face, whatever a later minor declares. §2.18
  looks up each revision in the catalog alone, for the same reason.
- **The reference** judged them so as of this version
  (`zenkey_model::link`'s merge, unit test
  `link_v2_judges_each_revision_alone`, both orders). zk2py read packed
  so already, and `block` and timed where any revision is. It took the
  longest put from any packed revision, `block` or not, where the
  reference weighs a `block` revision's.
- **`v2/plan.json`** gains `probe.v1` beside an inline revision in which
  `level` and `config` are raw: both draw `not_packed`, and `config`
  still draws `block_over_batch` from the packed revision.

**Stated: §2.3, "More refusals" lists the deployment's errors alone
(F-468).** As `link.v1` 0.16 §2.3 now says, neither the policy's
warnings nor the plan's come with a refusal. `v2/plan.json`'s case 12
already refused `packed_required` without the policy's `no_arq`; a case
is added for `service_unknown` under the same policy. zk2py kept the
policy's warnings beside its `service_unknown` and `contract_unknown`,
which no case told; its next round reads the text. `zenctl acl gen`
names the errors alone, as it did.

**Changed: the header** restates `link.v1` text 0.16, whose largest
frame now holds delta records (F-470). `block_over_batch` reads a frame
resource's longest put so. No case of `v2/plan.json` moves: `probe.v1`'s
frames and zenoh-modem's grow by at most 3 B, none across a batch.

**Deliberately not changed.**
- **No rule.** §2.7's MUST, §2.17's and §2.18's are 0.3's. The three
  answers state what the plan already does, or what it does now under
  §2.3's MUST to derive as the fixture does.
- **The status** stays `experimental`, as 0.5 says.

## 0.16 — 2026-11-02: zk2py round 99's findings answered (#609, #988)

zk2py's round 99 read this text's 0.15 beside `link.v2` 0.3 to 0.5. This
version answers F-466, F-470 and this text's half of F-468. `link.v2`
0.6 answers F-465, F-469 and the rest of F-468, and core 0.93 F-467.

**Changed: §2.8, the largest frame holds delta records (F-470).**
`frame_over_batch` read a frame of `records` full records. A delta
record that includes every field is a bit per field longer than a full
record (core §7.7's body), and an owner may write one: "Including an
unchanged field is never wrong".
- **Measured** by zk2py's writer: `modem.v3`'s `frames/layer` was 106 B
  by 0.15's figure, and 109 B as a delta of its 23 fields. gendev.v1's
  `frames/sample` was 97 B, and 100 B with records 1 and 2 deltas.
- **Now:** a full record comes at least once every `keyframe_every`
  records, so the largest frame holds `records` − ⌊`records` /
  `keyframe_every`⌋ delta records that include every field, and full
  records for the rest. At a `keyframe_every` of 1 every record is full,
  as before.
- **The reference.** `frame::Layout::largest_body_bits` counts them, and
  so `frame_over_batch` and `link.v2`'s `block_over_batch` read them. Its
  `Framer` writes full a delta that would include every field, but one
  that includes all fields but one is still longer than a full record,
  so the bound is the delta's.
- **What moved.** No case of `plan.json` or `v2/plan.json`: no frame of
  theirs crosses its batch by the delta records.
- **RF's batch.** `modem.v3`'s `frames/message` writes a full record in
  every frame (`keyframe_every = 1`), so it is 213 B either way, within
  RF's 220-B batch. Its group frames grow by 1 to 3 B, none near a
  batch. `examples/zk2/zenoh-modem/README.md` states the new sizes, and
  `zenkey-model/tests/examples.rs`'s `every_adopter_frame_has_its_largest_frame`
  pins them.

**Stated: §2.9 and §2.7's step 2, an implied `freshness.v2` (F-466).**
Step 2 gives a deny of each token to every listed interface, and §2.9
lists `freshness.v2` beside an interface with a heartbeat. So, by the
words, an implied `freshness.v2` drew `state:freshness.v2` wherever a
state crossed. `v2/plan.json`'s `probe.v1` cases have none, where
`plan.json`'s heartbeat cases, whose deployments name `freshness.v2`,
have it.
- **Now:** an implied `freshness.v2` is listed for `stream` alone. Its
  heartbeats are all it puts, so step 2 gives it no deny of another
  token. Named by the deployment, its contract given, it is listed as
  any interface is.
- **The reference and zk2py** read it so already; no plan changes. The
  deny left out covers keys no contract declares, which cross under
  `allow` as every such key does (§2.7).

**Stated: §2.3, what a refusal lists (F-468).** A refused policy lists
every finding its linter reports, its warnings among them (§2.1), as
`plan.json` and `v2/plan.json` had it. A refused deployment lists its
errors alone, and the plan's warnings come with a plan, never with a
refusal. `plan.json` gains a `contract_unknown` case under a policy that
draws `batch_over_lease`. The reference and `zenctl acl gen` list the
errors alone.

**Stated: §2.3, a frame's largest frame across revisions.** The plan
read the first revision's, as `link.v2` 0.6's F-469 found of a type. It
now reads the largest any revision writes, each with its own record type
and `keyframe_every`. No case moves.

**Deliberately not changed.**
- **Core §7.7.** F-470's other fix would have an owner write full a
  delta record longer than a full record. It binds every owner to save
  bits the generator can bound instead, and core §7.7 keeps "never
  wrong".
- **No rule.** §2.3's MUST to derive the plan as the fixture does is
  0.3's. The answers state what the plan does.

## link.v2 0.5 — 2026-11-02: editorial: Appendix B gives zenoh-modem's faces, no rule changed (#988 L5)

#988's L5 moves zenoh-modem's routers onto this text. Five face policies,
in `examples/zk2/zenoh-modem/faces/`, run one router per medium: RF, LoRa
at SF7, SF9 and SF12, and SBD. Each names the binding `zm-1.10.2-r1` and
the catalog the ground holds. `conformance/v2/plan.json` gains a case for
each, its plan the reference's.

**Changed: Appendix B, which states no rule.**
- **The media table** gains LoRa SF9's row, zenoh-modem's alone: 240 s
  with 4 keep-alives, and a 117 B batch for its 115 B frame. A bullet says
  why 60 s with 2 left a keep-alive between two frames.
- **zenoh-modem's faces**, a new paragraph: which of `modem.v3`'s frames
  each face lists, at what cadence, and the warnings each plan draws.
  - SF7 and SF12 draw `keep_alive_not_suppressed`: their keep-alive
    interval is below their frames' cadence.
  - SF12 draws `interval_over_horizon` and `horizon_under_face` on
    `frames/link`, whose 150 s horizon is below what one frame every
    900 s affords.
  - Every face draws `frame_unlisted` for the frames it leaves out.
- **`modem.v3` keeps `uses` at `link.v1`.** It crosses these faces as
  §2.17's last paragraph says. Every resource its revision 3.2 exposes is
  a packed frame, so no plan warns `not_packed`.

**Deliberately not changed.**
- **No rule, fixture case or scenario changed.** The five cases are
  added, and every other case's plan is as before.
- **The status stays `experimental`.** The index's **Used by** reads
  what a descriptor would list (`../README.md`). A face policy is never
  on the bus (§3), and `modem.v3` lists `link.v1`. So no adopter uses
  this text yet. That changes when a contract of a mapping lists it.
- **It restates `link.v1` text 0.14 still.** 0.15 changed no rule.

## 0.15 — 2026-11-02: editorial: Appendix B reads `modem.v3` 3.2, no rule changed (#983 T4, #988 L5)

#983's T4 gave `modem.v3` revision 3.2. It exposes nine frame resources,
all packed, and its four link streams are `host` again. This text's
Appendix B, and three sentences that cite it, still described 3.1's plan.

**Changed: wording that states no rule.**
- **Appendix B's RF plan** is the one `plan.json`'s first case derives
  from 3.2. `stream:modem.v3` is seven subtree denies, with no name.
  `stream:freshness.v2` is denied whole, as text 0.14 stated. No
  downsampling rule is left, every frame crossing whole (§2.8).
  `frames/link`'s horizon makes it liveness evidence.
- **Appendix B's open items.** The counter's epoch, the sketch's gap 1,
  is closed: each counter crosses as a frame's field, the frame's run its
  epoch, in band. Two radios on one node cite `link.v2`'s router per
  medium. A paragraph says zenoh-modem's routers now run `link.v2`
  policies, and that this text's two stay its examples.
- **The head's contract example** is `frames/link`, in place of
  `sdu/dropped_total`, which no longer crosses.
- **§2.7's and §2.13's sentences** on zenoh-modem's face read 3.2.

**Deliberately not changed.**
- **No rule, and no fixture's policy.** `plan.json`'s first two cases
  keep theirs, and their plans are derived again from 3.2 with T4.
- **Written against core 0.32**, still.
- **`link.v2` restates text 0.14**, and stays correct: no rule moved.

## link.v2 0.4 — 2026-11-02: the far side's callers and readers (#988 L4)

Text 0.3 gave each face a `reply_timeout_ms` and an `arq`, and said in
Appendix A that how a far side's readers wait and re-declare was not in
the text yet. This version is #988's L4. Core 0.91 states both rules,
and this text points to them.

**Added: §2.20, a caller across the face.** A face's `reply_timeout_ms`
is core §8.1's reply timeout: a caller, a consumer or a tool across the
face waits at least that long. Its session runs the face's `[transport]`.
`[Sc: core constrained.md §8]`

**Added: §2.21, a reader across the face.** Where `arq` is false, a
consumer or a tool declares a subscription again after two horizons of
silence, its transport up, as core §8.5 and observer §7.5 say.
`[Sc: core constrained.md §9]`

**Changed: Appendix A.** Two rows for them, and the "Not in this
version" note gone.

**Deliberately not changed.**
- **No rule of this text's own.** Both are core rules, which bind a
  far side whatever text its face policy is read by. This text says
  which of its keys they read.
- **No lint and no plan field.** §2.1 already requires both keys, and
  `reply_timeout_short` and `no_arq` already warn. `v2/lints.json` gains
  one case, which L3's review asked for: an entry of `frames` whose key
  names no frame resource and whose value is not a table draws one
  `bad_value`, as §2.1 already said.
- **The memo's lab scenarios** (#989's "a reply across RF at the face's
  timeout" and "a lost declaration, healed") run in process as the
  core's `constrained.md` §8 and §9, a proxy dropping the declaration's
  frame. `scenarios-v2.md` gains no section.

## link.v2 0.3 — 2026-11-02: the contract side, and frames per face (#988 L3)

Text 0.2 said what a face runs. It said nothing of what a contract that
lists `link.v2` owes the face, or of frames per face. This version is
#988's L3. It restates `link.v1` text 0.14 by reference, where 0.2 named
0.10: 0.11 to 0.14's heartbeats and frames already held for its plans.

**Added: §2.17, the packed requirement.** A contract that lists
`link.v2` MUST type every resource it exposes `link` as packed.
`[F: v2/exposure.json]`
- A linter reports `packed_required`, an error, and a generator refuses
  a deployment that gives such a revision.
- A contract that does not list `link.v2` is not bound. Its crossing
  resources draw the plan's `not_packed` warning where they are not
  packed.

**Added: §2.7, frames per face.** A face's `frames` lists the frame
resources that cross it, each with `every_s` and an optional
`keyframe_s`. On a face with `frames`, a generator MUST let a frame
resource cross only when the face lists it. `[F: v2/plan.json]`
`[Sc: §2]`
- The rest are templates that do not cross, denied by the carve-out.
- `frame_unknown` refuses an entry that names no frame resource.
- `keyframe_unreachable` refuses a `keyframe_s` above `keyframe_every` ×
  `every_s`: an owner may write full records more often, never less.
- `frame_unlisted` warns of an exposed frame no face lets cross.

**Changed: §2.8, a timed stream is denied.** A generator MUST NOT emit a
downsampling rule for a stream whose annotations hold
`timing.deadline_ms`. It denies the stream, and the plan warns
(`timed_downsampled`). `[F: v2/plan.json]` `[Sc: §2]` Every arbitrated
role's stream is timed. A listed frame's cadence is its `every_s`, which
`frame_over_interval` and `interval_over_horizon` read.

**Added: §2.12's `horizon_s`.** A face states the shortest horizon it
affords. The plan warns of a crossing frame or heartbeat whose horizon
is below it (`horizon_under_face`). It is a budget floor, never an
override: horizons stay the contract's.

**Added: §2.13, counters by run.** A frame's counter series is
`telemetry.v2`'s, its epoch the run. Across a face, a decrease within a
run is that profile's finding, and a new run a reset.

**Added: §2.16's two plan warnings.** `block_over_batch`: a crossing
`block` resource whose longest put is above the batch. `keep_alive_not_suppressed`:
a face whose shortest crossing cadence is above the keep-alive interval.

**Added: §2.18, the catalog.** A generator given the far side's catalog
MUST refuse a crossing revision it does not list (`catalog_missing`).
`[F: v2/plan.json]` The plan carries each face's crossing `frames`.

**Fixtures.**
- `v2/exposure.json` is new: one resource, its contract's `uses`, its
  type's kind and the face's `frames` → its reading, and its finding.
- `v2/plan.json` gains cases over `contracts/probe.v1.toml`, a new
  contract that lists `link.v2`, and its packed schema.
- `v2/lints.json` gains the face's `frames` and `horizon_s`.
- The cases over `radio.v1`, whose types are raw, gain `not_packed`.

**The reference.** `zenkey_model::link` reads the contract's side in
`Res::of`: packed, `block`, the longest put and `uses`. `crossing_v2`
reads one resource, `contract_findings` a contract, and `plan` the rest.

**Deliberately not changed.**
- **No core amendment.** Every rule here reads what core §7.6 and §7.7
  already define.
- **`not_packed` is a warning, `packed_required` an error.** The design
  memo gave one code two severities. A code keeps one severity here, so
  the error is a code of its own.
- **`block_over_batch` measures as `frame_over_batch` does:** the payload
  after an 8-byte envelope, with no allowance for zenoh's own header.
- **A far side's readers** (reply timeouts, re-declaring on silence) are
  #988's L4.
## 0.14 — 2026-11-02: zk2py round 97's findings answered (#978, #981)

zk2py's round 97 read core 0.84 to 0.87 and this text's 0.12 and 0.13
cold. It filed F-455 to F-460, none a blocker. This version answers
F-455, and F-457's half that is this text's. Core 0.89 answers F-456,
F-457 and F-460, observer 0.22 F-458, and `alarms.v1` 0.13 F-459.

**Stated: §2.9, `freshness.v2` is a listed interface (F-455).**
`plan.json`'s first case lists `rf0` implementing `modem.v3`, `config.v1`
and `health.v1`, and denies `stream:freshness.v2`. By §2.7's words
`freshness.v2` was no listed interface: step 2 gave it no deny, and `rf0`'s
two heartbeats would cross under `allow`, against §2.9's MUST.
- **Now:** an interface with a heartbeat makes `freshness.v2` a listed
  interface of each service that implements it, as `freshness.v2` §3 has
  every such owner implement it. That holds whether or not the deployment
  names it.
- **Its stream denies** are carved from the heartbeats alone, as §2.7
  already said, so a deployment that does not name it need not give its
  standard contract.
- **The reference** read it so already: `zenkey_model::link`'s plan
  carves `freshness.v2`'s stream deny from the listed interfaces'
  heartbeats, named or not. zk2py reads it so since round 97; before, it
  denied nothing of `freshness.v2` there. No plan of the reference
  changes.

**Changed: §2.8's `frame_over_interval` (F-457).** It restated core
§7.7's interval, "its span, else its `timing.period_ms`", and now cites
it. Core 0.89 says the period is that of a declaration `timing.v1` §2.2
reads valid.
- **So** a period beside a value that does not read, such as
  `timing.deadline_ms = "x"`, states no interval. It draws neither
  `frame_over_interval` nor §2.12's `interval_over_horizon`.
- **`plan.json`'s frames case** adds such a resource, `frames/unread` in
  `conformance/contracts/sampler.v1.toml`, which is liveness evidence and
  draws no warning.
- **The reference and zk2py** read it so already.

**Deliberately not changed.**
- **No rule.** §2.9's MUST is 0.11's. F-455's sentence names what it
  binds, and F-457's is the core's definition read where this text
  cites it.
- **A deployment that names `freshness.v2`** still gives its contract
  (`contract_unknown`), as for any interface it names.

## 0.13 — 2026-11-02: a frame crosses whole, never downsampled (#981)

Core 0.83 defined frames (§7.7), and 0.87 has owners write them. A frame
puts several records of one packed type under one envelope, and a record
may hold only the fields that changed since the record before. This
version is #981's K3. Before it, the plan downsampled a frame resource as
any stream, to one put per `interval_s`.

**Changed: §2.8, a frame is never downsampled.** A generator MUST NOT
emit a downsampling rule for a frame resource's key. `[F: plan.json]`
- zenoh 1.10.1 passes a put only once the rule's interval has passed
  since the last put it passed. A frame put every `interval_s`, a little
  early now and then, would lose about every other frame.
- A lost frame turns the fields its successors omit `unknown` until the
  next full record. A thinned sampled stream loses samples; a thinned
  frame loses its deltas' meaning.
- Its cost is its owner's cadence, which the plan's three new warnings
  weigh against the face.

**Added: the plan's warnings** (§2.3's table, §2.8):
- `frame_over_interval`: a crossing frame resource whose interval (core
  §7.7: its span, else its `timing.period_ms`) is shorter than
  `interval_s`. An unstated interval draws none.
- `frame_over_batch`: one whose largest frame's payload is above
  `batch_bytes`. That frame is `records` full records, every optional
  field present, every later record with its offset, after an 8-byte
  envelope. zenoh fragments a larger message and resends no fragment.
- `history_on_frame`: one that declares `history`. Its source info rides
  every put across the face, and the `@adv` deny keeps its cache home.

**Changed: §2.7.** A frame resource has no parameter, so one exposed
`link` crosses, and is never `templated_exposure`.

**Changed: §2.12.** A crossing frame resource with a horizon is evidence
as any crossing stream is. Never downsampled, it crosses at its own
cadence, so `interval_over_horizon` reads its interval, not `interval_s`:
2 × interval > ttl. An unstated interval draws none.

**Fixtures.** `plan.json` gains a case over `contracts/sampler.v1.toml`,
a new directory of the contracts a case loads: four frame resources and a
plain stream on a face of 60 s and a 220-byte batch. Only the plain stream
has a rule. It is written by hand, and never blessed. An inline resource
declares no `history` and no `frame` table, as the description now says.

**Deliberately not changed.**
- **`history` on a frame is a warning, not an error.** On the host bus a
  late joiner heals at the cache's last keyframe (core §7.7, "History").
  Across a face the cache stays home, so the face pays for nothing it
  uses.
- **Per-face frame lists** and the batch against a face's MTU are #988's,
  for `link.v2`.
- **`link.v2`** restates `link.v1` by reference, so its plans gain the
  same rule and warnings. Its text and fixtures are unchanged.

## link.v2 0.2 — 2026-11-01: the catalog read as core §8.6 reads one (#988)

zk2py's round 96 found `transport.json`'s catalogs contradicting core
§8.6 (F-449). Each entry held a `fingerprint`, and each catalog an empty
`lineage`, which §8.6 refuses (`member`). Yet the fixture compared their
ids. Core §8.6 landed at 0.79, before this text's 0.1, whose entry said
it had not.

**Changed: §2.19, `catalog_mismatch`.**
- **The catalog** given is read as core §8.6 reads one, and its id is
  §8.6's.
- **A successor's** id is its own, so a far side holding the policy's
  catalog's successor is a mismatch too. That is the fixture's second
  case, now a successor by §8.6's lineage.
- **A file §8.6 refuses** holds no id to compare. A tool names the
  refusal and does not ask, which §5's row says.

**Fixtures.** `v2/transport.json`'s catalogs are §8.6 documents:
`radio.v1` at its fingerprint, id `feb61e3d`, and its successor adding
`health.v1`, id `62129a35`. The policies name `feb61e3d`.

**The reference.** `zenkey_model::link::catalog_id` reads the text
through `zenkey_model::catalog`. `zenctl check face --catalog` refuses a
file §8.6 refuses, exit 2, naming the refusal. Its trycmd's catalog is a
§8.6 document too.

**Written against core 0.85,** where it said 0.77. The index's row
follows.

**Deliberately not changed.** The question, its code and its severity.

## 0.12 — 2026-11-01: a heartbeat over several revisions (#978)

zk2py's round 96 asked how §2.9 reads two revisions of one interface, one
using `freshness.v1` and one `freshness.v2` (F-450). This version states
the reading the reference and zk2py already run. No rule changed.

**Changed: §2.9, "Which interfaces have one".** A listed interface has a
heartbeat when a revision given uses `freshness.v2`, and the revisions
read together (§2.3) give it a collection. A revision using
`freshness.v1` beside it takes none of it away.

**Changed: §2.12, whichever revision a service runs.**
- The heartbeat is evidence for each listed service implementing the
  interface. The deployment names interfaces, not revisions, so the plan
  cannot tell which one a service runs.
- A service running the `freshness.v1` revision sends no heartbeat, but
  its re-puts are evidence of their own. A key nobody puts is never
  fresh, and stale is never down (core R7).

**Fixtures.** `plan.json` gains a case: the heartbeat case's deployment,
with `beacon.v2` given as two revisions, one using each text. Its plan is
the one-revision case's. It is written by hand, and never blessed.

**Deliberately not changed.**
- **The reading F-450 offered**, evidence only where every revision uses
  `freshness.v2`. A service running the `freshness.v2` revision puts no
  state again. With state evidence alone, it would read stale while it
  runs.

## link.v2 0.1 — 2026-11-01: the face's transport, per medium (#988, L1 and L2)

`link.v1` left zenoh's transport settings to the deployment. At zenoh's
defaults an idle link sends 69,120 keep-alives a day, and at LoRa's SF12
a keep-alive every 30 s takes more air than the duty budget allows.
These settings need no change on the wire, so a deployment can apply
them as soon as the face policy and the generator carry them. This is
#988's first text, its L1 and L2: the face side and the generator. It
restates `link.v1` text 0.10 by reference, and says only what it adds.

**A new id.** A link.v2 policy requires `[transport]`, so that a
deployment cannot leave its lease at zenoh's 10 s by omission. A
`link.v1` linter refuses a link.v2 policy as `unknown_field`, which is
the intent: an older generator must not write a block that silently
drops the transport. One reader reads both: a policy with no `profile`
is a `link.v1` policy, read finding for finding as `link.v1` §2.1 says.

**Added.**
- **§2.1, the policy.** `profile`, `binding`, `catalog` and
  `[transport]` at the top level, and `loss_ppm`, `arq` and
  `reply_timeout_ms` on each face. A face's `lease_ms` and `batch_bytes`
  moved to `[transport]`, `moved_field` on a face. The codes
  `transport_missing`, `moved_field`, `wait_under_lease`,
  `keep_alive_flaps`, `sequence_window`, `open_under_handshake`,
  `reply_timeout_short` and `no_arq`. `[F: v2/lints.json]`
- **§2.4, link protocols per binding.** `zenoh-1.10.1` names
  `link.v1`'s nine, and `zm-1.10.2-r1` adds `unixsock-dgram` after
  `unixsock-stream`, as the fork's `InterceptorLink` orders them (its
  `commons/zenoh-config/src/lib.rs`, lines 320–331). Stock zenoh refuses
  it when it loads a configuration. This is #1011's item 2.
  `[F: v2/lints.json, v2/plan.json]`
- **§2.10** reads `[transport]`'s batch and lease against each face's
  rate.
- **§2.16, the transport**, the router's for every link, since zenoh
  1.10.1 reads it once per router. A deployment MUST run it, MUST NOT
  run a `wait_before_close` below the lease, SHOULD run one lease and
  keep-alive at both ends, and SHOULD NOT run a `keep_alive` the lint
  finds flapping. `[F: v2/lints.json, v2/transport.json]` `[Sc: §1]`
- **§2.18**, a generator MUST write the transport block, and writes the
  far end's on request. **§2.19**, a tool MUST report `transport_differs`,
  `wait_under_lease`, `peer_differs` and `catalog_mismatch` as the
  fixture does. `[F: v2/transport.json]`
- **Scenarios §1**, the router running the block, over a relay that
  counts keep-alives.

**The figures are the corrected ones.** The issue's table gave RF 120 s
with 2 keep-alives, LoRa SF7 60 s with 2 and SF12 540 s with 2. The
report as #999 corrected it proposes RF 240 s with 4. The baseline of
#989 measured that at 5 % loss a `keep_alive` of 2 closes the link at
every lost keep-alive (LoRa finding 1: 9 of 9). It also measured that
each reopen costs more air than the keep-alives it saved (LoRa finding
2). Appendix B gives 240 s with 4 for RF, 120 s with 4 for SF7, 1,080 s
with 4 for SF12, and zenoh-modem's tuned 3,600 s with 2 for SBD.

**What deliberately did not change.**
- **`link.v1`** and its fixtures: a `link.v1` policy reads as it did,
  and its plan is the same.
- **The core.** No core rule moved. Core §8.1's caller timeout and core
  §8.5's re-declaring after silence are #988's L4.
- **The contract side** (frames per face, the packed requirement, the
  heartbeat's horizon) is #988's L3, which needs #978's F3 and #981's K3
  to land in `link.v1` first.
- **The status** is `experimental`: no adopter's mapping lists `link.v2`
  until zenoh-modem's faces move to it (#988's L5), and the index's
  "Used by" says so.
- **The catalog's id** is computed as #980's C1 memo defines it (the
  first 4 bytes of the sha256 of the document's JCS bytes), since core
  §8.6 has not landed. §2.19 states it, and will cite §8.6 once it does.

## 0.11 — 2026-11-01: a heartbeat crosses where a collection it covers does, never downsampled (#978)

Core 0.82 and `freshness.v2` text 0.1 (#978's F3) replace `freshness.v1`'s
re-puts with one heartbeat per interface, a stream on the key
`zk2/<system>/<service>/freshness.v2/stream/heartbeat/<iface>`. Under 0.10
the plan read it as any templated stream: denied, and a rule at the
face's interval would thin it had it crossed. At RF's `interval_s` of 60
against a heartbeat every 28.5 s, a far reader would wait a whole horizon
between two. #988's link.v2 takes these rules over.

**Added: §2.9, a heartbeat crosses where a collection it covers does.** A
listed interface has a heartbeat when a revision given uses
`freshness.v2` and it has a collection. A generator MUST let it cross a
face exactly when a collection of that interface crosses, overlapped
ones set aside. `[F: plan.json]` §2.9 is now "Events, heartbeats and
requests".

**Added: §2.8, never downsampled.** A generator MUST NOT emit a
downsampling rule for a heartbeat's key. `[F: plan.json]`

**Added: §2.7, heartbeats in the denies.** For the token `stream`,
`freshness.v2` is carved from its heartbeats, each listed interface's a
template `heartbeat/<I>` of its own, in place of the profile's templated
resource. A crossing heartbeat is in no deny, and one that does not cross
is denied by its own key.

**Added: §2.12, a crossing heartbeat is liveness evidence,** listed as
`freshness.v2/stream/heartbeat/<iface>` for each listed service
implementing its interface. §2.3's `liveness` says so.

**Fixtures.** `plan.json` gains two cases: a face that exposes, where
`beacon.v2`'s heartbeat crosses, is no rule and is `lab/b1`'s evidence,
`notes.v2`'s is denied by its own key, and `old.v1` (`freshness.v1`) and
`quiet.v2` (no collection) have none; and the same deployment on a face
that exposes none. Blessed, every earlier case unchanged. An inline
revision may now be `{uses, resources}`.

**Deliberately not changed.**
- **No plan of the adopters moves.** No state of zenoh-modem crosses its
  RF face, so modem.v3's heartbeat would not cross it either, once it uses
  `freshness.v2`.
- **The consumer's grants** (core §11.1) are unchanged. A far consumer of
  a covered interface needs its heartbeat key granted under `deny`, which
  a later core version adds.

## 0.10 — 2026-10-30: editorial: round 86's F-332 to F-335, no rule changed (#935)

zk2py round 86 (PR #959) read 0.9 cold, beside core 0.62 and
`observer.md` 0.6. It found that 0.9 changed no rule, and filed four
findings against this text, F-332 to F-335, all hard to read. This is
#935's fourth part. Each rewrite keeps its keyword, condition, scope and
evidence, and takes its finding's words unless said.

**Editorial: round 86's hard-to-read findings.**
- **F-332, §2.4's "Not in a policy of its own".** "That is the
  mechanism for which" pointed at the sentence before it, and the next
  sentence's "it" was the face subject, three sentences back. Now: "Core
  §11.2 compiles "every principal" into each principal's own policy for
  the same reason: any allow wins across subjects. A face subject in the
  far principal's policy undoes nothing."
- **F-333, §2.4 and §2.15, "outside every face whose far principal it is
  not".** A negative relative clause sat inside "outside", and "it" had
  two antecedents.
  - **§2.4:** "A subject bound to a principal P is selected by §2.1's
    closed list of link protocols, in that list's order, less those of
    every face whose far principal is not P."
  - **§2.15, `narrowed_too_far`:** the pair is a name the block binds and
    a link protocol that §2.4 does not keep that name off. Such a link
    protocol is one of §2.1's list, less those of every face whose far
    principal is not that name. The pair is the finding when no subject
    answering for that name selects that link protocol. That is three
    sentences where the finding wrote two: the second states the link
    protocol as §2.4 now does, where the finding's "no face selects
    whose far principal is not that name" put a clause after its noun.
- **F-334, §2.15's "The far principal's policies".** "Counted as the far
  principal's" led a participle whose subject came after it, "ride" is
  not defined in this text, and "that principal" had two antecedents.
  Now: if a subject naming both kinds counted as the far principal's, a
  near principal's policy that lists it would be one of the far
  principal's policies. `face_subject_misplaced` would require the face
  subject listed in it. Every session over the face would then get that
  near principal's grants. The finding's one sentence for the first two
  is two, and its "the face subject would be listed in it" says why: the
  check below would require it.
- **F-335, the scenarios' §11.** "Binds no name it lists alone" could
  read "alone" with "binds" or with "lists". Now: "By itself, such a
  subject binds none of the names it lists. It is not the far
  principal's even when one of its lists names the far principal alone."

**How "no rule changed" was checked**, as for 0.9. This text's 23
keyword sentences and the scenarios' 126 keyword sentences and Expected
lines are unchanged. The rewrites hold no keyword. They were diffed
sentence by sentence and read beside their old text: each names the
same subjects, link protocols, policies and findings. No fixture moved.

**The figures.**
- **This text:** a mean from 19.52 words to 19.48.
- **`scenarios.md`:** a mean from 14.60 to 14.56.

`spec/.prose-baseline.json` is lowered to them.

**Deliberately not changed.**
- **No rule**, and no section number, label or anchor.
- **Written against core 0.32**, still.

## 0.9 — 2026-10-30: editorial: inline history taken out of the rules and long sentences split, no rule changed (#935)

The rules carried their own history, as the core's did before core 0.60
(#935, epic #921 Track B). A rule named the version that made it and the
finding that caused it, as in "(0.4, F-120)", and some told their
history as text: "0.2's block", "Under 0.4". This changelog and the
core's already hold that history. So the text now states each rule and
cites its evidence, and nothing else. This is #935's third part, beside
`freshness.v1`, `health.v1`, `hostid.v1` and `config.v1`.

**Editorial: inline history taken out of the rules, no rule changed.**
- **Version and finding tags.** Every "(0.N, F-n)" and "(0.N)" is gone
  from §2.1's table, §2.2 to §2.4, §2.7, §2.13, §2.15, §5's rows and
  Appendix B. Most opened a run-in label, which now stands alone.
- **The core's versions.** "(core 0.29)" is gone from §1's table and §4,
  and "(core 0.30)" from §2.5. §2.8's "(core 0.29 removed the interim
  `link.downsample_ms`)" says why the contract states no rate: a
  contract that writes `link.downsample_ms` draws W105 (§4).
- **History told as text,** now said as what it is:
  - §2.4's measurement "under 0.2's block" is "under a block that
    narrows no subject";
  - §2.4's "That is F-87's mechanism (core §11.2), which kept 0.1 and 0.2
    from defining a face subject at all" names the mechanism: the one for
    which core §11.2 compiles "every principal" into each principal's own
    policy;
  - §2.4's MAY loses "(0.2 allowed it in both postures)";
  - §2.14's "What 0.1 gives instead" is "What this text gives instead";
  - §2.15's "Under 0.4 such a subject … made that policy one the face
    subject could ride" is the reason a subject naming both kinds adds no
    policy: counted as the far principal's, it would;
  - §2.15's "(core §11.2, F-87)" cites the section alone;
  - Appendix B loses "Its plan is unchanged by 0.3" and "(…, 0.2)", and
    "0.7's among them" is "`block_disabled` among them".
- **The scenarios.** The opening's list of chunks and versions is gone,
  and so are the tags of the conventions, §1, §2, §7 to §13. §5 keeps its
  tag's reason: a GET of each granted selector, never `state/**`, which
  no grant includes. §7's "0.2's block" is "a block with no subject
  narrowed", and its "0.3's" is "the generator's block". §11 opens with
  the rule it tests, from v1.md §2.4 and §2.15, where it said what 0.4
  read. Its steps lose "F-121 (i)" and "F-121 (ii)", and its Expected 9
  loses what 0.4 reported: "The tool reports:" heads the same list.

**The long sentences, split.** The nine over 50 words in this text:
- **§2.4, "One principal per subject",** is three sentences: the rule,
  zenoh's matching, and what the other's session gets.
- **§2.4, "And no further",** is the rule, then its measurement.
- **§2.4, a far principal of two faces.** The reason is three
  sentences, and the measurement an item of four sentences.
- **§2.5, the south region's grant,** is the reason, then the
  requirement.
- **§2.15, `block_disabled`'s measurement,** is two sentences.
- **§2.15, "the far principal's" subject,** is the definition, then its
  two forms.
- **§2.15, `narrowed_too_far`'s "Why",** is the case, then its
  measurement.
- **§2.15, "A subject naming both kinds",** is the rule, then each
  measured session.

The scenarios' three: the opening, the conventions' generator, and §11
Expected 7's second case, each now two or three sentences.

**Sentence starts.** A sentence that began with "zenoh" now begins with
"Zenoh", as the core writes it. The prose check reads a sentence only
from a capital, so a lowercase start merged two sentences in its count.

**Nothing moved to an appendix.** This text has no appendix of
measurements. Each measurement stays beside its rule, as a sentence or
an item of its own, without a tag.

**How "no rule changed" was checked**, as for core 0.60 and 0.61.
- **The method.** Every sentence holding MUST, MUST NOT, SHOULD, SHOULD
  NOT, MAY or RECOMMENDED was extracted before and after. Each was keyed
  by section, and the two sets diffed. The scenarios' Expected lines were
  diffed too, keyword or not.
- **This text.** Both sets hold 23. 22 are unchanged, and §2.4's MAY lost
  its history only.
- **The scenarios.** Both hold 126 keyword sentences and Expected lines.
  119 are unchanged, and three lost a tag only. §7's Expected 6 lost its
  history, §11's Expected 7 is two sentences, and §11's Expected 9 lost
  what 0.4 reported.
- **The rest.** Every other sentence was diffed too, and each rewrite
  read beside its old text. None moves a condition, an object or a
  scope. No fixture moved.

**The figures.**
- **This text:** tags from 47 to none, sentences over 50 words from 9 to
  none, and a mean from 20.58 words to 19.52.
- **`scenarios.md`:** tags from 18 to none, sentences over 50 words from
  3 to none, and a mean from 15.04 to 14.60.

`spec/.prose-baseline.json` is lowered to them.

**Deliberately not changed.**
- **No rule**, and no section number, label or anchor.
- **Appendix A**, which is history: its "(F-87)", "(F-118)" and "(§2.4,
  0.3)" stay.
- **Written against core 0.32**, still, and the header's `freshness.v1`
  text 0.3.

## 0.8 — 2026-10-21: the counter is `telemetry.v1`'s (#819, TA)

`telemetry.v1` text 0.1 defines the counter type and its epoch that §2.13
waited for. §2.13 now cites it.

**Changed: §2.13's citations, no rule.**
- **A counter** is `telemetry.v1`'s: a member whose declared kind, or
  whose Point's tag, is `counter` (its §2.5, §2.7), where 0.7 said "a
  resource whose `telemetry.kind` is `counter` (core Appendix D's interim
  `telemetry` row), until `telemetry.v1` defines its counter type".
- **Its epoch** rides in the Point's `epoch` or an attachment typed
  `telemetry.v1.Epoch` (its §2.9), and a decrease without one reads as
  that profile's reset (its §2.10). The SHOULD's citation adds its §2.9
  and §2.14.

**Deliberately not changed.**
- **The rules.** The SHOULD to carry the epoch, and a decrease read as a
  reset where none crosses, stand as 0.7 wrote them; `telemetry.v1` §2.14
  states the same from the counter's side.
- **Everything else:** the plan, the lints, the fixtures, the scenarios,
  §5's row, and the core the text is written against (0.32), which the
  citation does not need. zenoh-modem's `sdu/dropped_total` still crosses
  with no epoch (Appendix B): adding the attachment is its contract's
  revision, review under core §9.8.

## Fixtures after 0.7 — 2026-10-19: two readings §2.1 already decides (#769, LI)

No text change. zk2py (round 37) read two of §2.1's lints by its rule
"Each key is checked alone. A key whose value is wrong is reported once,
and checks that need it are skipped", where the reference read them
otherwise, and no fixture told the two apart:
- **`batch_over_lease`** needs `batch_bytes`, `link_bps` and `lease_ms`
  (or its default) alone. It is checked whatever else the face holds, so
  a face with a wrong `class` still has it. The reference computed it
  only for a face with no error. A wrong `lease_ms` is reported once,
  and the lint is skipped.
- **`shared_protocol`** needs both faces' link protocols. A list naming
  one zenoh does not is `unknown_protocol`, a wrong value, and the lint
  is skipped for it. The reference read any well-formed list.

The reference is fixed to the text, and three `lints.json` cases pin it
(129 in all); zk2py passed all three as it stood.

## 0.7 — 2026-10-19: a block not enabled, and two faces of one far principal (#769, LH)

The spec-only implementation (zk2py, round 36) read 0.6 cold, passed
every fixture (1414) and all eleven scenario sections (79 checks), and
filed two findings, both gaps, each measured: F-124, a block whose access
control is not enabled, which no check read; and F-125, two faces of one
policy naming one far principal, which nothing described. It also named
two zenoh defaults the text left unstated. The reference confirms each
live and answers them in the text, the model, the generator's warnings,
`zenctl check face`, the fixtures and two new scenario sections. Written
against core 0.32, unchanged (below).

**Changed: `block_disabled`, a check of §2.15's own (F-124; §2.15, §5).**
- **The finding.** zenoh enforces none of a block's rules when its
  `access_control.enabled` is false, or absent, zenoh's default. zk2py
  measured the generator's `deny` block both ways: G and X each got
  `local`'s share, and each one's five puts reached L, while its tool
  reported nothing. §2.15, `lints.json`'s block and §5 never named
  `enabled`, and §5's "whether the router runs the block read" is about
  another case: here the file itself says the block is off. The
  reference's `check face` reported it only through its comparison with
  the plan (`check_acl`'s `disabled`), whose shape the text leaves to the
  generator, so a second implementation need not report it at all.
- **What the reference measured** (scenarios §12, steps 1 and 2): with
  `enabled: false`, and with the line taken out, G and X each received 100
  of `air/frames_total` and of `raw`, all 10 puts of `oper`, all 5
  occurrences of `fault` and of `change`, the owner's two tokens and its
  descriptor, and had their GET and call answered; 5 or 6 of
  `air/dropped_total` and 5 of `frames` each, since the downsampling block
  is not the access control's; all five of each one's puts reached L.
- **The rule.** `block_disabled` (error, `at` `enabled`): a block whose
  `enabled` is false, or absent from the router's configuration. A tool
  reading a configuration reads an absent `enabled` as zenoh does, false.
  It is reported beside the block's other findings, which read the block
  as written, since the block may be wrong too. §5 gains its row.
- **The fixture format.** A `lints.json` block gains an optional
  `enabled`: `false` is the finding, `true` none, and absent means it was
  not read, so every earlier case stands as it was.
- **`zenctl check face`** reports `block_disabled` from §2.15's checks,
  read through zenoh's loader, beside the comparison's `disabled`, which
  stays: it is the generator's. The generator writes `enabled: true`, so
  `every_face_block_passes_its_own_checks` passes in both postures
  unchanged.

**Changed: a far principal of two faces carries both plans' denies, and a
warning says so (F-125; §2.1, §2.4, §5).**
- **The finding.** §2.4 puts every deny of a face's plan into the far
  principal's policy; a zenoh rule cannot be limited to a link protocol;
  and the far principal's subject is narrowed off no face of its own. So
  each of two faces naming one `far` carries the union of both plans'
  denies. zk2py measured it under `deny`, with a second face `sat` to
  `ground` over TLS, exposing none: G over the radio face received
  nothing pushed, its GET and call still answered, and nothing reported
  it. No lint, refusal or rule covered it, so a second implementation had
  to choose between refusing the policy, accepting the union, and
  splitting the far principal's subject per face. zk2py's generator, and
  the reference's (`far_of`, subject id to faces), wrote the union.
- **What the reference measured** (scenarios §13): G over the radio face
  received 0 of `air/dropped_total`, of `frames`, of `oper` and of
  `fault`, where §1's G receives 4 to 6, 4 to 6, 10 and 5; its GET and call
  were answered; it saw no token and no descriptor, and none of its puts
  reached L.
  With `ground-router` as `sat`'s far principal, G received 5, 5, 10 and 5.
  Neither block has a finding: §2.15 reads no plan.
- **The rule.**
  - §2.4: a far principal of two or more faces carries every one of their
    plans' denies on each of them, the stricter, failing closed. A
    deployment that wants each face to carry its own plan names a far
    principal per face.
  - §2.1: `far_of_two_faces`, a warning on the policy itself, one per name
    two or more faces give as `far`, with no face, `at` the name. It reads
    every face whose `far` is a non-empty string, whatever else the policy
    holds. A generator derives each face's plan as before, writes the
    union, and reports the warning with its plans: it refuses nothing,
    since nothing leaks.
  - §5 gains its row; Appendix B notes zenoh-modem's RF and SBD faces, on
    one router with one ground principal.

**Changed: what zenoh 1.10.1 does with what a block omits (§2.15).** Each
measured live (scenarios §12), and stated in "What zenoh 1.10.1 does with
a block", with a tool's reading beside them:
- access control not enabled, or absent, enforces nothing (above);
- a block without `default_permission` is `deny`: the generator's `deny`
  block without it gave G §1's share, and X nothing at all (step 3);
- a rule without `flows` applies to both flows: with `flows` taken out of
  the console's Consume rule for the samples it receives and out of every
  face deny, G received §1's share and nothing the face denies, and of its
  five puts on `air/dropped_total` all reached L, of its five on
  `air/frames_total` none; under the generator's block, none of either
  (step 4).

**Fixtures.** `lints.json`:
- the description: the block's optional `enabled`, `block_disabled`'s
  `at`, and `far_of_two_faces`'s face and `at`;
- cases 30, 31 and 60, two faces each naming `ground`, now also expect
  `far_of_two_faces`; their policies are unchanged. Case 31 was the one
  two-face policy with no finding, and case 119 is one now;
- thirteen new cases, 113 to 125:
  - F-124, 113 to 117: case 62's block with `enabled` false, then true;
    case 63's with it false, beside `zk_not_denied`; cases 80 and 83, a
    block with its subjects under `deny` and under `allow`, with it false;
  - F-125, 118 to 125: the scenarios' policy with `sat` to `ground`, and
    to `ground-router` (no finding); three faces, one name twice; four
    faces, two names twice each; a shared link protocol beside it; an
    unknown link protocol beside it (each key checked alone); an empty
    `far`, compared with none; and case 53's deployment behind two faces
    of one far principal, the plan's warnings beside the linter's.

  `plan.json` is unchanged: its two-face cases name distinct far
  principals, and the warning is the linter's, not the plan's.

**Deliberately not changed.**
- **Splitting the far principal's subject per face.** A subject per face's
  link protocols, each in a policy with that face's denies, would let each
  face carry its own plan. It would change §2.4's "and no further"
  narrowing, and which policy a face subject rides under `allow`. A later
  version may.
- **Refusing two faces of one far principal.** Nothing leaks: the union
  fails closed, and the warning names it.
- **`default_permission` and `flows` in `lints.json`.** A block's
  `default_permission` stays with its subjects, all three or none, and a
  deny's `flows` stays required: a fixture states what it means, and a
  tool reading a router's configuration reads what is absent as zenoh
  does.
- **§5's "Unobservable: whether the router runs the block read".** It
  stays: a file that says the block is off is `block_disabled`, and
  whether the router runs that file is still not on the bus.
- **The core** (0.32). The text is right without it: `block_disabled` is
  a check of the block this text reads, and zenoh's defaults are facts of
  that block, measured here. Core §11 compiles grants into rules and never
  names `enabled`; whether it should say a generator writes access control
  enabled is a core question no finding has asked. The reference's
  generator writes `enabled: true`, a `default_permission` and every
  rule's `flows`.

## 0.6 — 2026-10-19: what a subject in two policies receives (#769, LF)

The spec-only implementation (zk2py, round 34) read 0.5 cold, passed
every fixture (1414) and all eleven scenario sections, §11 over mTLS
among them, and filed one finding, F-122, an ambiguity. Written against
core 0.31, which answers it. No rule, code or fixture of this text
changed.

**Changed: scenarios §11, expected 7 (F-122; core §11.2).**
- **The finding.** In step 7, under `allow`, the face's subject is listed
  in `ground`'s policy and `radio-a`'s. The text expected X to receive
  §1's G's share. zk2py's X received nothing at all: its generator
  compiles `radio-a`'s complement over every message and flow `radio-a`
  holds no grant for, its own stream's `put` toward it among them, and the
  face's subject holds `radio-a`'s denies. The reference leaves a
  principal's own keys out of its complement, so `radio-a`'s policy
  denies none of `radio-a`'s traffic. Neither leaks: X gets less, or the
  same, and no put reaches L.
- **The rule.** Core 0.31 says a generator MAY leave the keys of the
  services a principal runs out of its own complement, and one that
  denies them too conforms. Expected 7 now gives X's share exactly under
  each: §1's G's share under the reference's complement, and nothing at
  all under the stricter one, since §1's G's share is `radio-a`'s traffic
  alone. G's share does not depend on it, since G also matches `ground`'s
  own subject.

**Deliberately not changed.**
- **The checks.** §2.15 reads which policies list a subject, never their
  rules (0.4). The block of step 7 is reported (`face_subject_misplaced`,
  `near_subject_on_face`, `zk_not_denied`, `narrowed_too_far`) whichever
  complement wrote it.
- **The fixtures.** No `lints.json` case carries a rule, and no
  `plan.json` case a principal's complement.
- **One complement for both implementations.** Choosing one would make
  either generator non-conforming for a block that only a misplaced
  subject can show, and that §2.15 already refuses.

## 0.5 — 2026-10-19: one kind of name per subject (#769, LE)

The spec-only implementation (zk2py, round 33) read 0.4 cold, passed
every fixture (1404) and all ten scenario sections, and filed one
finding, F-121: §2.15's `narrowed_too_far` credited a name to a subject
that names it beside a name of the other kind, or as the other kind,
which zenoh matches only for a session presenting both. The reference
confirms both blocks live, finds the same hole in the far principal's
subject, where it leaks, and answers them in the text, the model, the
generator, the fixtures and a new scenario section, run live. Round 33's
mutation test left five mutants alive; four are pinned now. Written
against core 0.30, unchanged (below).

**Changed: a subject naming both kinds binds no one alone (F-121; §2.4,
§2.15, §5).**
- **The finding**, two hand edits of the generator's `allow` block for
  §7's deployment, with `local` narrowed off `tcp` too:
  - (i) a subject naming `ground` as its user name and `local` as its CN,
    in `ground`'s policy;
  - (ii) a subject naming `local` as a CN, off the face, in `local`'s
    policy.

  In each, `local`'s session over TCP, presenting its user name alone,
  matches no subject, and its 5 puts reach the near side. 0.4 reported
  nothing.
- **What the reference measured** (scenarios §11):
  - (i) and (ii): 5 of 5 each, as zk2py measured. With neither subject,
    the same 5, and 0.4's `narrowed_too_far` at `local`.
  - Over mTLS, `local`'s subject naming `local` as its user name and as
    its CN. A session presenting the CN `local` matched it (0 of 5 puts
    reached the near side); one presenting the CN `other`, or over TCP
    with no certificate, matched nothing (5 of 5). That is the subject the
    generator wrote for a principal enrolled with a `user` and a `cn`
    both, and 0.4 passed it.
  - The same hole in the far principal's subject. 0.4 read a subject
    naming `ground` as its user name and `radio-a` as its CN as
    `ground`'s, so `radio-a`'s policy, which listed it, became one of the
    far principal's policies, and a face subject in it and in `ground`'s
    passed. Under `deny`, every session over the face then wrote
    `radio-a`'s keys, 5 of 5 for G and for X, under `radio-a`'s Own grant,
    which no face deny includes.
  - What 0.4 said of it: only `zk_not_denied`, by the accident of
    `radio-a`'s policy holding no `@zk` deny; and nothing at all once that
    policy also lists the face's `zk` rule, while the writes still cross.
  - With `local` in place of `radio-a`, or under `allow`, nothing more
    crossed: `local`'s grants are `ground`'s here, and a subject two
    policies list holds both's rules, deny first.
- **The rule.**
  - *The far principal's subject* names the far principal alone in one
    list and nothing in the other. A subject naming both kinds is *bound
    to another principal*: on the face it is `near_subject_on_face`, and
    it gives the far principal no policy, so a face subject riding its
    policy is `face_subject_misplaced`.
  - `narrowed_too_far` reads names by kind: each user name a subject
    names, each CN, and a face's `far` that no subject names, of a kind
    the block cannot tell. A subject naming no interface and no zid
    answers for a user name when it names it among its user names and no
    CN, or names neither kind; for a CN, the same with the lists swapped.
    One finding per name, whichever kinds fail.
  - §2.4: one principal per subject holds within one list. Across the
    two, one kind of name per subject: a generator writes each subject
    with one list, and refuses a principal given with both on a router
    with a face.
  - The denies' reading is unchanged, and wider than the far principal's
    subject on purpose: a subject naming the far principal beside a name
    of the other kind can match its session, if the session presents
    both. The reference's `matches_far` reads it so.
- **zenoh facts**, in §2.15, each measured: a subject naming both kinds
  matches only a session presenting one of each; a subject two policies
  list holds both's rules, deny first.
- **The generator** (the reference's `zenctl acl gen`), on a router with a
  face:
  - it refuses a principal enrolled with a `user` and a `cn` both, whose
    subject would name both kinds: a generator's refusal, with no code
    (§2.15);
  - it places a face's far principal by its user name or CN alone. It also
    matched the enrollment's `id`, which wrote a far principal's subject
    that 0.4's checks already refused (`near_subject_on_face` at it).

  Neither shape is in a pinned enrollment, so no pinned block changed, and
  `every_face_block_passes_its_own_checks` passes in both postures
  unchanged.
- **Fixtures.** `lints.json`'s case 86 now expects `near_subject_on_face`
  at `ground` and at `mixed`, beside `ops`: both name both kinds. Ten new
  cases, 103 to 112:
  - F-121's (i) and (ii);
  - the far principal's name beside `radio-a` as a CN, in `radio-a`'s
    policy, and case 86's `mixed` in `local`'s, each with a face subject
    riding that policy;
  - one name as both kinds, and a subject naming a user name and a CN
    that answers for neither;
  - round 33's surviving mutants: a face subject in the far principal's
    policies and one more; the far principal's subject and the face's
    both in no policy; `narrowed_too_far` answered by a subject bound to
    no principal; and not answered by one naming an interface or a zid.
- **Scenarios §11** runs each block live, with what it leaks and what a
  tool reports, 0.4's reading among it. `zenctl check face`'s help and its
  findings' text name the new reading.

**Deliberately not changed.**
- **The core** (0.30). Core §11.1 binds a principal "to a user name or a
  certificate CN", and no core grant shape writes a subject naming both;
  §11.3 already says a session matching no subject gets
  `default_permission`. That zenoh matches a subject of both kinds only
  for a session presenting both is a zenoh fact this text measures for
  the blocks it checks.
- **The generator without a face policy** still writes a principal
  enrolled with a `user` and a `cn` as one subject naming both. That is
  core §11's question, not this text's: under `deny` its session must
  present both, and under `allow` one presenting either alone gets
  `default_permission`, as any session matching no subject does (core
  §11.3).
- **A far whose kind the block cannot tell.** A face's `far` is a name,
  and a block shows its kind only through the lists that name it. A name
  some subject binds as a user name is not also checked as a CN: the
  enrollment decides which it is.
- **`at` stays the name.** One `narrowed_too_far` per name, whichever of
  its kinds fail.
- **The checks read a name's session as presenting that name alone.** A
  session presenting a CN may present a user name too, which another
  subject matches; a block cannot tell what else a session presents. 0.4
  read interfaces and zids the same way.
- **An empty list** stays read as absent, and no fixture carries one,
  since zenoh refuses one at load (0.4). Round 33's fifth surviving
  mutant, an empty list read as empty, stays unpinned.

## 0.4 — 2026-10-19: what the subject checks let through (#769, LD)

The spec-only implementation (zk2py, round 32) read 0.3 cold, passed
every fixture and all eight scenario sections, and filed one finding,
F-120: §2.15's two subject checks passed three blocks that §2.4 forbids,
each measured on a router. The reference confirms all three live, finds
two more of the same kind, and answers them in the text, the model, the
fixtures and two new scenario sections, run live. Written against core
0.30, unchanged (below).

**Changed: §2.15 reads which policies list a subject, and reports every
block that breaks §2.4 from what the block shows (F-120; §2.4, §2.15,
§5).**
- **The finding**, three hand edits of 0.3's block for §7's deployment:
  - (a) under `deny`, `local`'s subject bound to `ground` and `local`,
    listed in `local`'s policy: `local`'s credentials over the face got
    `local`'s grants there. `near_subject_on_face` exempted the subject,
    since one of its names was the far principal's;
  - (b) under `allow`, the face's own subject naming `tcp` beside
    `unixsock-stream`: `radio-a`'s credentials over TCP read
    `lab/radio-b`'s `air/dropped_total`. `face_subject_missing` was
    satisfied, since the subject named the face's protocol;
  - (c) under `allow`, `ground`'s subject narrowed to `unixsock-stream`:
    `ground`'s credentials over TCP matched no subject, and their puts on
    an owner's key reached the near side. Neither check looked at the far
    principal's subject.
- **What the reference measured** (scenarios §9, §10):
  - (a): X received 100 of `air/frames_total` and of `raw`, all 5 `change`
    occurrences and both tokens; G kept §1's share, as zk2py measured. The
    reason: zenoh 1.10.1 splits a subject into one combination per value
    of each property, and equal combinations, across subjects, are one
    subject. The `ground` part of the combined subject is `ground`'s own
    subject, whose face denies are evaluated first. With `ground`'s
    subject narrowed to its face (§2.4's MAY), the two combinations
    differ, and G gets `local`'s share too (§9, step 2). "Any allow wins
    across subjects" holds across distinct combinations;
  - (b): all 20 samples, against none under 0.3's block; under `deny`,
    such a subject in `ground`'s policy does the same;
  - (c): all 5 puts. A near principal narrowed off one more link protocol
    does the same: `radio-b`'s credentials over TCP, 5 of 5;
  - two more blocks 0.3 passes: a face subject in a near principal's
    policy, under either posture, gives G and X `local`'s share over the
    face; a face subject that no policy lists, under `allow`, gives them
    everything, their writes to an owner's key included, since zenoh gives
    such a subject `default_permission`.
- **The rule.** §2.15's checks report every block that breaks §2.4, from
  what the block shows: its posture, its subjects, which subjects each
  policy lists, and the face policy. Terms: a subject *on the face*; *the
  far principal's*, naming it alone as its user names or as its CNs; *a
  face subject*, on the face and naming no user name and no CN, whatever
  its id; *the far principal's policies*, those listing one of its
  subjects on the face.
  - `near_subject_on_face`, widened: a subject on the face bound to
    another principal, whatever else it names, the far principal's name
    among them. (a)
  - `face_subject_beyond_face`, new, `at` the subject's id: a face subject
    whose link protocols are absent or name one outside the face's. (b)
  - `face_subject_misplaced`, new, `at` the subject's id: a face subject
    not listed in exactly the far principal's policies, at least one. The
    two new blocks, and §7's step 5, which 0.3 left to the comparison.
  - `narrowed_too_far`, new, with no face, `at` the user name or CN: under
    `allow`, a name the block binds, or a face's `far`, and a link protocol
    outside the faces it is kept off that no subject selects for it. (c),
    a near principal narrowed the same way, and a far principal the block
    gives no subject at all, which a generator refuses to write.
  - `face_subject_missing` is kept, reading the defined face subject that
    names no interface and no zid.
- **The denies a face's block holds**, stated: for each subject that can
  match the far principal's session on the face, the deny rules of every
  policy listing it, each subject's checked alone. The reference has read
  them so since LB, and 0.3 never said it. That reading reports
  `zk_not_denied` for (a) and for the two new blocks, whose stray subject's
  policies hold no `@zk` deny, but only by that accident: a policy that
  denied `@zk` would have passed, and a reading of the far principal's
  policy alone passes them all.
- **§2.4** says it in the generator's terms: one principal per subject;
  narrowed no further than the faces it is kept off; the face's subject
  selected by the face's link protocols alone and listed in exactly the
  far principal's policies; and a face subject a block carries under
  `deny` held to the same rules.
- **zenoh facts**, in §2.15, each measured: the split into combinations;
  a subject that no policy lists; an empty list refused when the
  configuration loads.
- **Fixtures.** `lints.json`'s block carries `policies`, `[{subjects}]`,
  with `default_permission` and `subjects`: all three or none. 0.3's six
  cases with subjects gain `policies`. Two of them change besides: in the
  case of a face subject for one of two link protocols, `local` is now
  selected by every link protocol outside the face, where `tcp` alone
  would be `narrowed_too_far`; the catch-all case puts its subject in a
  policy of its own, and gains `face_subject_beyond_face` and
  `face_subject_misplaced`. Eighteen new cases, two of them the far
  principal's subject in no policy and the far principal with no subject
  at all (review of PR #786).
- **Scenarios §9 and §10** run each block live, with what it leaks and
  what a tool reports; §7's expected 6 now reports step 5.
- **The guesses round 32 listed, settled.**
  - The face subject's id, and every other, is the generator's: an id
    joins a subject to its policies and is where a finding points, and no
    check depends on what it says.
  - An empty list is refused by zenoh 1.10.1 when the configuration loads
    (measured): a generator never writes one, no fixture carries one, and
    a check reads one as absent.
  - A face whose far principal has no subject, and a principal left with
    no link protocol, are the generator's refusals, with no code here.
  - The comparison with the plan has the generator's shape.

**Deliberately not changed.**
- **The core** (0.30). §11.3 already says a session that matches no
  subject gets `default_permission`; that a subject no policy lists gets
  it too, and that equal combinations merge, are zenoh facts this text
  measures for the blocks it checks. No core grant shape writes a subject
  bound to two principals or a subject in no policy (§11.1: one subject
  per principal, each in its policy), so the core's rules do not turn on
  either.
- **Rules' permissions are not read.** The checks read which policies
  list a subject, not what their rules say, so a face subject in a policy
  of its own that only denies, under `deny`, is reported though it grants
  nothing (§10, step 6). Reading permissions would make the check exact
  for that case, at the cost of every rule in the fixture and a longer
  rule for a second implementation to agree on. A face subject is the far
  principal's, or a finding.
- **A subject bound to no principal and off the face**, one selecting near
  link protocols alone, is core §11's (§11.2, F-87), not this text's: no
  session over the face matches it.
- **The denies' reading leaves out** a subject bound to no principal that
  names an interface or a zid, as the reference has since LB. The new
  checks treat it as a face subject, and report it unless it rides
  exactly the far principal's policies, where its denies are the far
  principal's.
- **The plan's shape** (§2.3): no plan member lists the block's subjects.
- **The generator.** It passes every new check in both postures, the
  walkthrough's face in both attachments and the radio's, unchanged: no
  pinned block was blessed.

## 0.3 — 2026-10-19: a near credential on the face, and two revisions of one interface (#769, LC)

The spec-only implementation (zk2py, round 31) read 0.2 cold, passed
every fixture and all six scenario sections, and filed two findings,
F-118 and F-119. The reference answers both in the text, the model, the
generator, the fixtures and two new scenario sections, run live. Written
against core 0.30, unchanged (below).

**Changed: every other credential is kept off the face (F-118; §0, §2.4,
§2.14, §2.15, §5, Appendices A and B).**
- **The finding.** 0.2's §2.4 put the plan's denies into "each subject
  that can match a session on the face", then set the near principals
  aside because they "connect elsewhere": a fact of the deployment that
  the generator cannot see and the router does not enforce. zenoh ties no
  credential to a link, so a subject bound by a user name alone matches
  that principal's session over the face too. zk2py measured `local`'s
  credentials over the face receiving 100 of `air/frames_total` and of
  `raw` and all 5 `change` occurrences, and seeing the owner's tokens,
  while `ground` on the same face received none of them. The reference
  measured the same (scenarios §7, step 2).
- **The rule.** A session over a face that is not the far principal's
  MUST get nothing across the face that the plan denies, and never more
  than the far principal gets there. Who holds a near principal's
  credentials is not a guard: a generator MUST make this hold in the block
  it writes. "The near side's principals connect elsewhere" is gone.
- **The mechanism, measured in both postures** (scenarios §7):
  - every subject bound to a principal is selected by the link protocols
    of §2.1's closed list outside every face whose far principal it is
    not; a principal left with none is refused;
  - under `deny`, that is all: a near credential over the face matches no
    subject, and gets nothing at all, not even what the far principal
    gets;
  - under `allow`, a session that matches no subject is allowed
    everything, a narrowed credential over the face among them (measured,
    its writes to an owner's key included), so each face has a subject of
    its own, selected by its link protocols alone and listed in the far
    principal's policy. A near credential over the face then gets what the
    far principal gets there, its writes to an owner's key denied as the
    far principal's are.
- **What the measurement overturned.** The suggestion was a face subject
  under `allow` carrying the plan's denies alone, in a policy of its own.
  It failed live: under `allow`, a subject is allowed whatever its own
  denies do not include, and any allow wins across subjects, so it undid
  the far principal's own denies for every session over the face, and
  `ground`'s put on `lab/radio-a`'s key reached the near side (step 5).
  0.1's objection to a link subject (F-87's mechanism) was that implicit
  allow, which a deny-only policy still has under `allow`. Listed in the
  far principal's policy, the subject undoes nothing.
- **0.2's MAY**, narrowing the far principal's subject to its face, now
  holds under `deny` only: under `allow`, its session elsewhere would
  match no subject, and be allowed everything.
- **Two checks** (§2.15, errors), given the block's subjects and posture:
  `near_subject_on_face`, at the subject's id, and `face_subject_missing`,
  at the link protocol. They are link.v1's, decided by the block and the
  policy alone, as `zk_not_denied` is. Whether the face's subject rides
  the far principal's policy is the generator's comparison: §2.15 cannot
  tell which of a policy's denies are the far principal's own.
- **§2.14** says a face's link protocol is the face's alone: a near
  principal connecting over it is on the face.
- **Fixtures.** `lints.json`'s block may carry `default_permission` and
  `subjects` (zenoh's `AclConfigSubjects`), together or neither; absent,
  the subjects are not checked. Six new cases.

**Changed: two revisions of one interface (F-119; §0, §2.2, §2.3, §2.7,
§5).**
- **The finding.** An annotation changed between two minors is a review,
  not a breaking change (core §9.8), so one major's minors may differ in a
  resource's exposure, and two services of one deployment may run either
  (core §3.3). The plan's exposure denies are per interface id, the same
  keys for every service, while its downsampling rules and liveness
  evidence are per service, and the text named no revision to derive
  from. §2.7's "What a later minor adds" covered a resource added, not an
  exposure changed. The reference generator (LB) already read several
  revisions fail-closed, silently.
- **The rule.** The plan reads every revision of a listed interface it is
  given together. A resource crosses only where every revision that
  declares it reads `link`, failing closed as §2.2 does on a value that is
  no exposure. A revision that does not declare a resource says nothing of
  it, so a resource a later minor adds is read from the minors that
  declare it. Liveness evidence follows the same reading: a horizon counts
  only where every revision that declares the resource gives one above 0,
  and the least of them is the one the interval is held against (§2.12).
- **The warning**: `exposure_disagrees`, at the resource's name, on a face
  that exposes, so an operator sees why an exposed resource does not
  cross.
- **The fixture format**, kept minimal: an interface in `interfaces`
  (`plan.json`, `lints.json`) is one revision's resources, as before, or
  `{revisions: [resources, ...]}`; two files in `contracts` with one
  interface id are two revisions of it. `plan.json` gains one case (two
  revisions that disagree on a stream, a resource the later one adds, two
  horizons, and a face that exposes none, which says nothing of it);
  `lints.json` two. No 0.2 case changed.
- **Scenarios §8**: two owners running two minors that disagree on
  `air/frames_total`; it crosses for neither. Derived from the newer minor
  alone, it crosses for both, the older minor's owner's `host` stream with
  it.

**Deliberately not changed.**
- **The core** (0.30). §11.3 already says a session that matches no
  subject gets `default_permission`, everything under `allow`, and §11.2
  says why a subject that matches every session undoes per-user denies.
  Selecting a principal's subject by link protocol is a generator's use
  of a subject property the core's grant shapes (§11.1) leave to it, and
  only a constrained face needs it. §8.5's gateway, "the only session on
  its side that talks across the face", is a deployment's shape, which
  §2.4 now enforces rather than assumes.
- **The plan's shape** (§2.3): the narrowed subjects and the face's own
  are the block's, written from the policy's faces and the enrollment's
  principals, which no plan member carries; a plan member listing them was
  considered and left out, as 0.2 left out the declarations a south region
  needs.
- **A carve-out per service, by its minor.** The deployment (core §11.1's
  input) names the interfaces a service implements, not the minor it runs,
  and a service upgrades without its router's block being written again,
  while a router reads keys, never descriptors. Failing closed over every
  revision given holds whichever minor each service runs.
- **A warning for two horizons**: the least is read, and
  `interval_over_horizon` reports what it costs.
- **Exposure per principal**: still deferred (§2.14).

## 0.2 — 2026-10-18: what compiling it into live routers found (#769, LB)

The reference generator (`zenctl acl gen --face-policy`, LB) and the
spec-only implementation (zk2py, round 30) each compiled the profile into
zenoh 1.10.1 routers and ran the six scenario sections. zk2py passed every
fixture (119) and filed two findings, F-116 and F-117; the reference
confirmed F-117 in its own §2. Written against core 0.30, which corrects
§8.5 for F-117. No fixture case changed.

**Changed: readers subscribe to what they are granted (F-116;
scenarios.md Conventions, §5).**
- **The finding.** G and L subscribed to `zk2/lab/*/**`, and §5's G
  subscribed to and GOT `…/radio.v1/state/**`, under a `deny` block
  compiled from per-binding grants. zenoh refuses a subscription or a GET
  that no grant includes (core §11.3): zk2py measured a subscriber on
  `a/**` with allows on `a/b` and `a/c` receiving nothing, while a GET of
  `a/b` is answered. As written, the scenarios' readers received nothing.
- **The fix.** Each reader subscribes to, and GETs, the selectors its
  grants name, one per resource, and the Conventions say why. The
  enrollment is the reference's (`examples/zk2/link/radio.enrollment.toml`):
  one tool bound on `lab/*`, run by `ground`, `ground-router` and `local`.
- **The text** implied nothing wider: no rule of v1.md lets a reader
  subscribe beyond its grants, and §2.7's crossing is about an owner's
  pushes. It is unchanged.
- **No fixture:** a subscription's admission is a router's, which only a
  scenario runs.

**Changed: what the south region's declaration grant covers (F-117;
§2.5, scenarios.md §2).**
- **The finding.** §2.5, restating core §8.5, required the far principal
  to be granted `declare_queryable` on egress "for what its side may
  query". Granted on its bindings' selectors only, zk2py's G had its call
  answered and its state GET not; granted on the owners' `state/**` and
  `@state/**` as well, both; with no grant, neither. The reference
  measured the same in its live §2.
- **Why.** An owner's state queryables are declared over its interface's
  `state/**` and `@state/**` (core S2), and zenoh checks a declaration by
  inclusion against that key expression (core §11.3). A selector over one
  resource, `…/state/peers/*`, does not include `…/state/**`, so the
  declaration never reaches the far router, which then routes no GET.
- **The rule.** The grant covers every queryable the far side may query,
  **as its owner declares it**: the state queryables for a state GET, an
  operation's queryable over its template's pattern for a call (core §5:
  `@op/set/*` for a call of `set/duty`, the same inclusion), and an
  archive's over its `@state` forms. It is still a grant, not a deny: a
  declaration carries a key expression and no value, and what crosses in
  the replies is still the Consume and Call grants'.
- **Scenarios §2** say how the owner serves, and add the control F-117
  measured: the grant over G's own selectors answers the call and not the
  GET.
- **No fixture:** the grant depends on the enrollment's bindings and calls
  (core §11.1's input), which no fixture of this profile carries; the
  plan's shape is unchanged. The reference pins it in its generator's
  fixtures (`walkthrough.face-south-deny.json5`) and runs it in §2.

**Changed: the owner's traffic fits its 5 s (scenarios.md Conventions).**
0.1 had `oper` put 10 times "one a second apart" within 5 s, which
takes 9 s. It is one every half second, as the reference runs it.

**Changed: pointers.** §2.15 names `zenctl check face` beside `acl gen
--check`; Appendix B names the walkthrough's face policy and the radio
example (`examples/zk2/link/`).

**Deliberately not changed.**
- **The plan's shape** (§2.3) and every fixture: neither finding is the
  plan's. A plan member listing the declarations a south region needs was
  considered and left out: they follow from grants, not from the policy
  and the contracts, and the plan would carry an enrollment's facts.
- **The far principal's withheld grants.** The reference withholds the far
  principal's presence, history and admin-space grants, which the plan's
  `zk`, `adv` and `admin` denies would cut anyway (§2.4: deny is evaluated
  first within a policy). That is a generator's tidiness, with the same
  effect, and no rule here asks for it.
- **The core's constrained scenarios** (`constrained.md` §6) keep their
  words: a ground client's state GET "works" there with the declaration
  grant core 0.30 now spells out.

## 0.1 — 2026-10-18: the first text, draft (#769, LA)

`link.v1` is a profile of #613. Its record was zenoh-modem's sketch
(`examples/zk2/zenoh-modem/link.md`, #623), with the README's gaps 1, 10
to 14 and 20, architecture D14, D15, D9c and E3, spike S3, and core §8.5,
which names `link.v1` as the standard face configuration and needs only
two facts of it: that a face is constrained, and its maximum outage. The
maintainer decided on #769 that the face policy is a deployment file, that
the rate lives in it, that the contract keeps only `link.exposure`, that
exposure per principal is not in 0.1, that a crossing counter SHOULD carry
its epoch, and that core §8.5's "SHOULD … a third of the lease" wins over
architecture r4's "MUST cross well within". It is written against core
0.29, which publishes its vocabulary in place of Appendix D's interim row
and drops `link.downsample_ms`.

**Stated.**
- **The face policy** (§2.1): a TOML 1.0 file per router, its fields one
  by one (`system`, `services`, and per face `far`, `attach`, `region`,
  `select.link_protocols`, `class`, `expose`, `interval_s`,
  `max_outage_s`, `batch_bytes`, `link_bps`, `lease_ms`), and the findings
  a linter reports, each with a code, a severity, a face and a key.
- **`link.exposure`** (§2.2, §4): `host` or `link`, `host` when absent,
  any other value read as `host`; ignored on an operation.
- **The plan** (§2.3): the denies, the downsampling block, the
  attachment, the window floors and the liveness evidence of each face,
  in an order a second implementation reproduces.
- **Where the denies go** (§2.4): into every policy that can match a
  session on the face, since any allow wins across subjects; no subject
  of the face's own.
- **The attachment** (§2.5), router to router refused; **the `@zk` deny**,
  never omitted, beside `@adv` and the admin space (§2.6).
- **What crosses** (§2.7): the pushes of crossing resources; every other
  push denied, wholesale per kind token when nothing of it crosses, else
  per interface, carved into subtrees and names, template by template
  below a literal beside a parameter, with an overlap reported where
  zenoh cannot carve.
- **Downsampling** (§2.8): one rule per concrete key of a listed service,
  egress, `put`, 1/`interval_s` Hz; streams only; a templated exposed
  stream denied; every service whose exposed streams reach the face
  listed.
- **Events and requests** (§2.9): an exposed event whole, never
  downsampled; requests by grant, never by exposure.
- **The batch against the lease** (§2.10, a SHOULD), **the outage as every
  listed owner of state's window floor** (§2.11), **liveness from the
  plan's evidence** (§2.12), **counters' epochs** (§2.13, a SHOULD), what
  a deployment must not expect (§2.14), and the checks of a router's block
  (§2.15).
- **Evidence:** `conformance/exposure.json` (31 cases),
  `conformance/plan.json` (11 cases, two of them zenoh-modem's faces from
  its own contracts) and `conformance/lints.json` (77 cases), and six
  scenario sections for the generator and live routers (LB).

**How the fixtures' expectations were decided.** Each was written by hand
from this text before the model existed, and the model (`zenkey-model`'s
`link`) was then written to the text. It agreed with every expectation on
its first run.

**Decided here, where the record was silent.**
- **`far` in the policy.** The record's face file named no principal.
  §2.4 puts the denies in the far principal's policy, as the reference
  generator does for `--far`, so the policy names it.
- **No subject of the face's own** (§2.4). The sketch, and v1's RFC 09
  §4, selected the face by a link-protocol subject and repeated its denies
  in each operator's own. Under `allow`, such a subject's allows undo the
  far principal's denies (core §11.2, F-87), and core §11.3 already makes
  every session on a face a principal's.
- **Requests by grant, not exposure** (§2.9). The sketch denied every
  operation on the face and carved an operator's calls out of its own
  policy. Exposure is what crosses unasked; a request is asked once, and
  §11's Call and Consume grants say who may ask. This is also what
  `config.v1` §2.19 expects: its status GET crosses, its subscription not.
- **Only streams are downsampled** (§2.8). A downsampled state can leave
  the far side holding a superseded value as current, and a downsampled
  event loses occurrences no reader can tell from silence.
- **By interface, not by service** (§2.7). The sketch denied its
  companions' resources by service. Exposure is the contract's, for every
  service that implements it.
- **Wholesale per kind token** when nothing of that token crosses (§2.7),
  which fails closed for interfaces the policy does not know.
- **A rest parameter's pattern is `*/**`** (§0), so that a deny of
  `x/{p...}` leaves the key `x`, as the template does.
- **The window floor for every listed owner of state** (§2.11), not only
  for archived state as core S3 says: a far late joiner seeds by a GET
  after each outage, and a delete the window lost leaves its key standing.
- **The interval against the horizon** (§2.12): a crossing stream is fresh
  across the face only when `interval_s` ≤ ttl/2.

**Deliberately not stated.**
- **No exposure per principal** (the sketch's gap 20): deferred, as
  decided. Requests by grant cover the operator's calls and GETs.
- **No standard contract.** Nothing of the profile is on the bus.
- **No face subject, no `@op` deny, no `@media` or `@blob` deny**: §2.4,
  §2.9, and Appendix A.
- **No comparison of a block with the whole plan** in the model: it is a
  generator's check of its own output (`zenctl acl gen --check`, LB).
- **No counter type.** It is `telemetry.v1`'s (§2.13).
- **zenoh-modem's contract is unchanged.** Its four link streams declare
  no horizon, so the plan lists no liveness evidence for its RF face
  (Appendix B); its sketch is marked superseded and kept as the record.
