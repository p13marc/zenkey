# zenctl changelog

`zenctl` ships as Forgejo release binaries, not on crates.io (0.1.x stays
there un-yanked). What that buys is the ability to fix a command tree instead
of carrying it — and what it costs is this file, which has to be complete
enough that a script written against the old spellings can be moved in one
sitting.

## 0.33.0 (2026-12-27)

Released with zenkey 0.33.0 at the `0.33.0` tag. No flag is spelled
differently, and no exit code means something else.

- **Built on the owner's zenoh fork at `zm-1.10.2-r10`** ([#1332](https://git.marcpardo.eu/marcpardo/zenkey/issues/1332)), from
  `zm-1.10.2-r8`. A router's file read under a stock `binding` may hold
  one key more that a stock router refuses, with no finding:
  `transport/link/tls/use_public_pki`.
- **`check conform` listens to each resource for the whole of `--for`**
  ([#1317](https://git.marcpardo.eu/marcpardo/zenkey/issues/1317)). The window opened before the subscriptions were declared, so
  on a loaded host the last one heard little or nothing of a short window.
  A run lasts longer by the time the declarations take.
- **A contract file that holds a service's table on `[defaults]` or on a
  resource is refused**, E054 ([#1248](https://git.marcpardo.eu/marcpardo/zenkey/issues/1248)): `--contracts` says why and
  does not load it, and `compat` exits 2. Move the key to
  `[annotations]`. An owner built on 0.32 whose own contract holds a table
  shows its words as numbers until it is built again.
- **A TLS 1.3 handshake offers P-384 first**, where it offered X25519
  (rustls 0.23.49, [#31](https://git.marcpardo.eu/marcpardo/zenkey/issues/31)).

### `health` across a face reads `health.v2` by default ([#1335](https://git.marcpardo.eu/marcpardo/zenkey/issues/1335))

An owner serves `health.v2` unless its code asks for `health.v1`, so the
major read when nothing names one is the second. On a near address the
descriptor still says which. No flag is spelled differently.

| Before | Now | Notes |
|---|---|---|
| `health <address> --across-face crosses`, no `--iface`: read `health.v1` | reads `health.v2` | a script aimed at a `health.v1` owner adds `--iface health.v1`. Without it the verdict is `unobservable`, its reason `nothing_crossed` |

### A local limit may keep the last value, and `zm-1.10.2-r10` is a binding of its own ([#1332](https://git.marcpardo.eu/marcpardo/zenkey/issues/1332))

`link.v2` 0.49 §2.4, §2.24. zenoh-modem's fork can keep the newest put a
downsampling rule held back, and send it when the interval ends
(`keep_last`, from `zm-1.10.2-r10`). A face policy states it on a `limit`
entry, and `acl gen` writes it on that key's rule. No flag is spelled
differently, and no exit code means something else. A block from a policy
without the key is byte-equal.

| Before | Now | Notes |
|---|---|---|
| `limit = [{ key = "…", interval_s = 20, keep_last = true }]`: `bad_value` at `local.limit` | read. Under `binding = "zm-1.10.2-r10"` or later, `keep_last: true` on that rule of `<face>:local`, and a comment on the item | a value that is no boolean stays `bad_value` |
| the same under any other binding | refused, `keep_last_unsupported` at the key | stock zenoh and the fork before `r10` refuse a file that names the field |
| `binding = "zm-1.10.2-r10"` or later: planned and shown as `zm-1.10.2-r3` | `zm-1.10.2-r10`. A later one says `(read as zm-1.10.2-r10)` | its link protocols and defaults are `r3`'s |
| `check face` and `acl gen --check --against`, a router's rule with `keep_last`: exit 2, an unknown field | read: `downsampling_differs` where the plan's rule is another. `check face` also reports `keep_last_unsupported`, under a binding without the option | a file that states the field is read as data under every binding |
| a coverage note of a file read as data: `stock zenoh's loader refuses the link protocols of <zenoh>` | `the loader of <zenoh> may not be the one this tool holds`, or `a rule of the file states keep_last, …` | the tool is built on the fork |
| a refused binding name's message lists four names | lists `zm-1.10.2-r10` too | `--binding` of `timing`, `watchdog` and `record --on` takes it, with `r3`'s 5 s |

## 0.32.0 (2026-12-23)

Released with zenkey 0.32.0 at the `0.32.0` tag. No flag is spelled
differently, and no exit code means something else. What `acl gen` writes
for a `link.v2` face does change: regenerate each block.

- **Built on the owner's zenoh fork**, `zm-1.10.2-r8` ([#1299](https://git.marcpardo.eu/marcpardo/zenkey/issues/1299)): a `tls/`
  link no longer drops with nothing wrong with it, and zenctl no longer
  crashes on one.
- **`acl gen --into <router.json5>`** writes the plan into the router's own
  file and keeps the rest of it; `--check --into` prints the change as a diff
  ([#1276](https://git.marcpardo.eu/marcpardo/zenkey/issues/1276)). `--json5` prints two marks around what the plan owns.
- **A face's `adv` deny is `**/@adv/**`** (link.v2 0.43, [#1268](https://git.marcpardo.eu/marcpardo/zenkey/issues/1268)).
  `--check` finds that difference in a block 0.31 wrote.
- **A face policy** may name several far principals ([#1282](https://git.marcpardo.eu/marcpardo/zenkey/issues/1282)), the
  deployment's own keys ([#1275](https://git.marcpardo.eu/marcpardo/zenkey/issues/1275)) and `refuse_calls_out` ([#1273](https://git.marcpardo.eu/marcpardo/zenkey/issues/1273)).
  An enrollment may list `revoked` certificates ([#1283](https://git.marcpardo.eu/marcpardo/zenkey/issues/1283)). The plan says
  what an idle day costs ([#1276](https://git.marcpardo.eu/marcpardo/zenkey/issues/1276)).
- **`--check` reads `region_name`**, and a `gateway` no face plans
  ([#1269](https://git.marcpardo.eu/marcpardo/zenkey/issues/1269)): `region_name_differs` is new.
- **Across a face:** a session runs the face's transport only where its own
  link is on the face, and a verb with no timeout says how long it waits
  ([#1265](https://git.marcpardo.eu/marcpardo/zenkey/issues/1265)).
- **`alarms`** reports `puts_late` and `puts_untimed`, and takes neither as a
  confirmation ([#1217](https://git.marcpardo.eu/marcpardo/zenkey/issues/1217)).
- **`health`** judges each status at the horizon of the revision its service
  names ([#1316](https://git.marcpardo.eu/marcpardo/zenkey/issues/1316)). A service on a shorter horizon than 60 s may now read
  `stale`, and one whose revision cannot be had `unobservable`,
  `not_a_horizon`.
- **`contract lint`** knows `[schemas.standard]`, and warns (W109) of a copied
  standard schema that is no published revision ([#1271](https://git.marcpardo.eu/marcpardo/zenkey/issues/1271)).

## 0.31.0 (2026-12-22)

Released with zenkey 0.31.0 at the `0.31.0` tag. No flag is spelled
differently, no exit code means something else, and what `acl gen` writes
for a policy does not change.

- **A refused face policy is reported as refused, `--catalog` or not**
  ([#1258](https://git.marcpardo.eu/marcpardo/zenkey/issues/1258)). `acl gen --catalog … --face-policy <p>` on a link.v2
  policy that the linter refuses printed "--catalog needs a link.v2
  --face-policy", not the refusal. The refusal now cites the text the
  file asks for: `link.v2 §2.1` for a link.v2 file, where it said
  `link.v1 §2.1` for every one.
- **`keep_alive_flaps` reads no loss where a face states `arq = true`**
  (link.v2 0.41 §2.16, [#1259](https://git.marcpardo.eu/marcpardo/zenkey/issues/1259)), so there it warns only at a
  `keep_alive` of 1.

## 0.30.0 (2026-12-15)

Released with zenkey 0.30.0 at the `0.30.0` tag. Two changes to what
`acl gen` writes, and one to what it shows. No flag is spelled
differently, and no exit code means something else.

### `acl gen`: `zk` denied by its widest spelling (#1193, link.v2 0.39 §2.6)

A deny holds a query only when it includes the query's key expression,
and `zk2/**/@zk/**` does not include `**/@zk/**`: such a query crossed a
face, was served, and only its replies were denied.

| Before | Now | Notes |
|---|---|---|
| a face's `zk` rule on `zk2/**/@zk/**` | on `**/@zk/**` | every face but a device face; a trunk's reversed denies too |
| its comment cites link.v1 §2.6, §8.5 | and link.v2 §2.6's widest spelling | |
| a device face's carve | unchanged | |

Regenerate every block with a non-device face. `acl gen --check
--against <running config>` reports the rule as `rule_differs` until the
new block is loaded.

### `acl gen`: a `south-region` face's far owners (#1230, link.v2 0.40)

A policy may write `owners = ["<system>/<service>", …]` on a
`south-region` face. The plan reads them as devices, and the block's
`gateway.south` is written from `region` as before. A plan's face line
shows them after the regions: `south-region "<region>", owners <owner>`.
`acl gen --help` gives the key in its policy example. 0.29 refuses a
policy that writes it, as an unknown field.

## 0.29.0 (2026-12-12)

Released with zenkey 0.29.0 at the `0.29.0` tag. One change of its own,
to what `acl gen` writes, and one that comes through the libraries:
`lint` reports E053 (core 0.125, #1246), an annotation on a defaults
table of a contract with no resource. No flag is spelled differently, and
no exit code means something else.

### `acl gen` under `allow`: a queryable is not declared toward a principal that may not query it (#1249, core 0.126)

Under `allow`, each grant compiles to denies of its complement. The egress
rule, `deny-receive:<principal>`, held `put`, `delete`, `reply` and
`liveliness_token`, and not `declare_queryable`. A router therefore
declared every queryable of its side toward a far router, whatever that
router's principal is granted. The far router recorded queryables it can
route nothing to. On real routers (`zenkey-fleet/tests/link_face.rs`): a
far router whose principal reads one radio held the other radio's state
queryable too, and now holds the first one's alone.

| Before | Now | Notes |
|---|---|---|
| `deny-receive:<p>` on `put`, `delete`, `reply`, `liveliness_token` | the same and `declare_queryable` | every `allow` block changes |
| an interface whose every state `<p>` may not read: each state's key denied | the same and the interface's `state/**` (or `@state/**`) | in `deny-read:<p>` and `deny-receive:<p>`; an owner serves its states from one queryable over the subtree, and a deny works by inclusion |
| an ungranted GET over such a `state/**` got nothing back | it is refused at the router | no reply either way |

**To do:** regenerate every `allow` block (`zenctl acl gen`) and load it;
`zenctl acl gen --check --against <running config>` reports the two rules
of each principal as `rule_differs` until then. A principal granted one
state of an interface is not affected. A `deny` block does not change.
On a router-to-router link the name of a denied queryable's key still
crosses (core §11.3): the change is in what the far router records, not
in the link's bytes.

## 0.28.0 (2026-12-09)

Released with zenkey 0.28.0 at the `0.28.0` tag. One change of its own,
and one that comes through the libraries. No flag is spelled differently,
and no exit code means something else.
- **Its own: `config` shows an enum's name and a fixed-point value as
  they are** (`config.v2` 0.7, #1235): `sf9`, `14.5 dBm`. Neither is in
  quotes, and a fixed-point value has its unit.
- **Through the libraries: a packed record with a `text` field is read**
  (core 0.124, #1236).

## 0.27.0 (2026-12-08)

Released with zenkey 0.27.0 at the `0.27.0` tag. Six changes, each with
its section below.
- **New flags:** `alarms --face`, `alarms --clock-unknown` and
  `watch --clock-unknown`. No flag is spelled differently, and no exit
  code means something else.
- **One invocation is now refused:** `alarms --across-face` with a
  `--face-policy` of several faces and no `--face`, exit 2.
- **JSON rows gain a member and lose none:** `alarms`' report may carry
  `heartbeats_late`.
- **`acl gen` reads more of a face policy:** a `[trunk]`, three shapes of
  far router, `refuse_calls`, and `zm-1.10.2-r3` as itself. A policy that
  states none of them plans byte-equal, except under `zm-1.10.2-r3`.
- **One new warning on a policy that planned clean:** `clocks_unstated`.
  State `clocks_agree`, `true` or `false`, to answer it.
- **Against a 0.26 reader** a policy that states `[trunk]`,
  `refuse_calls`, `attach = "north-region"`, `attach = "router"` or a
  `region` array is refused.

### A watch across a face is repaired two horizons sooner (#1189)

Core 0.123 §8.5. With `--face` naming a face whose policy says
`arq = false`, `watch`, `echo`, `events` and the other verbs that
subscribe declared a silent selector again after two horizons, and its
repair (`…/frames/fast$*`) after two more. They now declare the repair
beside the declaration again. No flag and no output changes, and the
help text says so.

### `alarms` reads a heartbeat's time across a face that gave its word (#1217)

`link.v2` §2.22, `freshness.v2` §2.5. 0.26 made a late heartbeat confirm
nothing across a face whose policy states `clocks_agree = true`, in the
library's consumer. `zenctl alarms` keeps its own view and still took every
heartbeat as a confirmation at its arrival. It now reads the face's word.

| Before | Now | Notes |
|---|---|---|
| `alarms --across-face G --face-policy F`: a heartbeat held through an outage confirms each alarm it vouches for | where the face states `clocks_agree = true`, one behind this host's clock by more than the alarms' ttl plus 500 ms confirms nothing | the alarm ages on from what confirmed it last, and a window is not established by it |
| — | a note, `N heartbeat(s) arrived late across the face and confirmed nothing`, and `heartbeats_late` in the JSON report | an alarms.v1 owner's and an alarms.v2 owner's alike. Absent when none was late |
| — | `alarms --face NAME` | the face of `--face-policy` the owner sits across, so it needs `--across-face` and `--face-policy`. A policy with one face needs no name |
| `alarms --across-face G --face-policy F`, `F` of several faces | refused, exit 2, until `--face` names one | the word is a face's, and nothing says which |
| — | `alarms --clock-unknown`, `watch --clock-unknown` | this host's clock reads no time to trust: nothing is read as late. `watch` counts each delivery that carried a time, as its closing line already said |
| a raw observer's `--face-policy` help says nothing of a delivery's time | it says the observer reads none | `watchdog`, `rate`, `field`, `echo`, `timeline`, `record` and `snapshot` show a held delivery as it arrived |

Not done here, and still on #1217: a put with no time across such a face
(`freshness.v2` 0.16) is still a confirmation to `alarms`, and zk2py's live
reader reads no time.

### `zm-1.10.2-r3` is a binding of its own (#1219)

`link.v2` 0.34 §2.4. The fork's third release dropped its `unixsock-dgram`
link and its own `wait_before_close` default, and 0.26 read it as
`zm-1.10.2-r1`, which has both. A face policy's `binding` and every
`--binding` flag now read it as itself: stock zenoh's nine link protocols
and its 5 s `wait_before_close`. A release of the fork that no version
lists reads as the last one listed at or before it: `r2` as `r1`, as
before, and `r4` and later as `r3`, no longer as `r1`.

| Before | Now | Notes |
|---|---|---|
| `binding = "zm-1.10.2-r3"` with a face on `unixsock-dgram`: no finding | `unknown_protocol` at `select.link_protocols` | the router refused the block already |
| `check face` under `zm-1.10.2-r3`, the router's file stating no `wait_before_close`: read at 10 s | read at 5 s | `transport_differs` and `wait_under_lease` follow where the policy says more |
| `--binding zm-1.10.2-r3` (`timing`, `watchdog`, `record --on`): `wait_before_close` 10 s, a stall bound of 7.5 s | 5 s, the stall bound stock zenoh's | zengui's `--binding` and zenwatch's `binding` alike |
| a plan or a report names the binding `zm-1.10.2-r1` for an `r3` policy | `zm-1.10.2-r3` | `acl gen`'s table says `zm-1.10.2-r4 (read as zm-1.10.2-r3)` for a later one |
| a refused name's message ends "or zm-1.10.2-r<n> for a later release of the fork" | lists `zm-1.10.2-r3` too, and ends "or zm-1.10.2-r<n> for another release of the fork" | |

### A far router in three shapes, and a link router's trunk

`link.v2` 0.38 §2.5, §2.23. A link.v2 face policy may now describe a node
that runs one router a bearer: a central router for the node's sessions,
and a link router for each bearer.

| In the face policy | `acl gen` writes | Notes |
|---|---|---|
| `attach = "south-region"` with `region = ["a", "b"]` | `gateway.south` with each region in a subregion of its own, in the policy's order | one face that reaches several far routers, each a region of its own |
| `attach = "north-region"`, `region = "a"` | `region_name: "a"`, and no `gateway` | the far router holds this router's region south; its own policy's `south-region` face writes its gateway |
| `attach = "router"`, in a policy with a `[trunk]` | no `gateway` and no `region_name` | the far router is in this router's graph; `transport_weights` is yours to write |
| `[trunk]` with `select = { link_protocols = ["tcp"] }` | a subject `trunk` selected by those link protocols, and a policy `trunk` with a rule `trunk:<id>` for each deny of the face, its flows reversed | the link router then learns of nothing its face denies, so no key of it crosses the face |

- **`attach = "router"` without a `[trunk]`** is `router_attach`, as
  before.
- **New findings:** `trunk_faces` (a `[trunk]` beside more than one
  face), `trunk_on_face` (the trunk selects a link protocol a face
  selects), and the refusal `trunk_under_deny` (a link router runs
  `default_permission: allow`).
- **The narrowing** leaves the trunk's link protocols out of every
  principal's subject.
- **Not written:** a router's `id`, its endpoints and its link weights.
- `acl gen`'s table names the shape in a face's heading, and prints a
  `trunk over …` line. The face's row in `-o ndjson` carries `trunk`.
- `opens = "near"` is read on a far router's face in any of the three
  shapes.

### A face may refuse the calls that arrive across it (`refuse_calls`)

`link.v2` 0.35 §2.9. A link.v2 face may state `refuse_calls = "all"`, or a
list of entries `<iface>/<path>`, such as `["config.v1/set/admin"]`. `acl gen`
then adds one rule to the far principal's policy, `face:<face>:calls`: a deny
of `query` on `ingress`, on `zk2/*/*/*/@op/**` or on each entry's key. The
near router refuses those calls when they arrive across the face, whatever
the far principal is granted, and under `default_permission: allow` too. The
caller's call ends at once with no reply. A GET of a state and a replay of
events still cross by grant, and so does a call the near side makes.

Nothing changes for a policy that states none.

| New | What it says |
|---|---|
| `bad_value` at `refuse_calls` | a string other than `"all"`, an empty list, an entry that is not an interface id, `/` and plain chunks or `*`, or an entry repeated |
| `call_unknown` (refusal) | an entry names no operation of a listed interface |
| `call_fans_out` (warning) | a named operation allows fan-out: a call on a wider key than the deny's is not refused, and that operation runs it |
| a line of the face's section in `acl gen`'s table | `calls refused when they arrive across the face, whatever is granted (link.v2 §2.9): <keys>` |

### A face that holds traffic past a horizon is told to state `clocks_agree`

`link.v2` 0.36 §2.22 (#1218). `acl gen` and `check face` print one more
warning for a link.v2 face: `clocks_unstated`, at `clocks_agree`. A face
draws it when its policy states no `clocks_agree`, and its `max_outage_s`
is above the shortest horizon of what crosses it. Across such a face a
delivery held through an outage confirms its member on arrival, however
old, unless the policy gives its word on the clocks.

| Before | Now | Do this |
|---|---|---|
| a link.v2 face with a long `max_outage_s` and no `clocks_agree` plans with no word of it | the plan warns `clocks_unstated` | state `clocks_agree = true` where both ends keep UTC, or `clocks_agree = false` where they do not |

Either word ends the warning. No plan moves otherwise, no policy is
refused, and a link.v1 policy draws nothing.

## 0.26.0 (2026-12-06)

Released with zenkey 0.26.0 at the `0.26.0` tag. Three changes, each with
its section below: a late delivery across a face whose clocks agree
(#1213), a call's deadline (#1212), and the release a policy names
(#1208). For a script written against 0.25:
- **One new flag:** `call --expires-ms`. No flag is spelled differently,
  and no exit code means something else.
- **Words it may match changed:** the lines `acl gen` and `check face`
  print for a binding (#1208).
- **JSON rows gain members and lose none.**

Against a 0.25 owner a deadline does nothing: that owner reads none, and
runs the call whenever it arrives.

### Across a face whose clocks agree, a late delivery is shown as late (#1213)

`link.v2` 0.33 lets a face policy state `clocks_agree = true`: the
deployment's word that the clocks on both sides of the face agree within
500 ms. A reader across such a face takes no late delivery as a
confirmation (`freshness.v1` 0.7 §2.5, `freshness.v2` 0.15 §2.5). Late is
a time behind this host's clock by more than the resource's
`freshness.ttl_s` plus 500 ms. A face that held traffic through an outage
delivers such values when its link returns.

| Before | Now | Notes |
|---|---|---|
| `acl gen` refused a policy with `clocks_agree` (`unknown_field`) | reads it on a link.v2 face; the face's section gains `clocks agree across the face (link.v2 §2.22): …` | the `face` row gains `clocks_agree: true`, absent where the face states none or `false` |
| `watch … --face-policy P --face F`: a sample a face held read as any other | under its payload, `<late: its time is behind this reader's clock by more than its ttl and the delta, …>` | the `sample` row gains `late: true`, absent otherwise |
| a held heartbeat read `confirmed by heartbeat: <key>` | `<late: … so it confirms nothing (freshness.v2 §2.5)>`, and no member confirmed | the `confirmation` row gains `late: true`, absent otherwise |
| `watch`'s summary | adds `late` and `read_untrusted`, present at zero; the text form a line for each above zero | counts of samples and heartbeats together |

- Nothing changes across a face that states no `clocks_agree`, or with no
  `--face-policy`: a delivery's time is not read.
- A sample with no Zenoh timestamp is never late. A `freshness.v2`
  member's put carries none on a session without timestamping, so its
  owner's heartbeats are what reads late.
- State `clocks_agree` only where the clocks are kept that close. This
  host's clock ahead by more than a horizon refuses deliveries that were
  in time.
- The raw observers (`echo`, `timeline`, `record`, `rate`, `field`,
  `watchdog`, `snapshot`) judge no freshness and read no delivery's time,
  across such a face as across any other.

### `call --expires-ms`: a call can expire (#1212)

Core 0.122 gives a call a deadline (§5.1, O8). `zenctl call
--expires-ms <MS>` states one: the call is void that long after it is
made, and an owner that receives it later answers `expired` and does not
run it. A call to an operation whose contract declares `expires_ms`
states one without the flag, and the sooner of the two holds.

| Before | Now | Notes |
|---|---|---|
| a call held through an outage ran whenever it arrived | `call … --expires-ms 15000`: refused `expired` by its owner once 15 s and the clock tolerance have passed | exit 1, an owner's error, never silence |
| `iface show`, an operation's row: `… replies one interactive_high` | `… replies one interactive_high expires 60000ms` on an expiring operation | its JSON gains `expires_ms`, absent where none is declared |

- The deadline is this host's clock's, judged by the owner's with a
  tolerance of 500 ms. Use it only where both are kept that close.
- It travels in the attachment's JSON form, 26 bytes on the wire. The
  runtime's own callers write 7 where they hold the deployment's catalog.
- `serve --refuse` does not take `expired`: it is the runtime's own
  refusal, as `fanout_forbidden` is.

### `acl gen` and `check face` name the release the policy names (#1208)

0.25.0 fixed the generated block's comment (#1204). Over the same `r2`
policy, the words in the table and the notes still named `zm-1.10.2-r1`,
the binding `r2` reads as. They now name the policy's release and say what
it reads as, once, where the two differ. The JSON is unchanged: its
`binding` is still the binding's own name.

| Before | Now | Notes |
|---|---|---|
| `acl gen`: `transport (link.v2 §2.16), the router running zm-1.10.2-r1: …` | `… the router running zm-1.10.2-r2 (read as zm-1.10.2-r1): …` | the table only |
| `check face`: `transport (link.v2 §2.19), an omitted key read at zm-1.10.2-r1's default:` | `… an omitted key read at the defaults of zm-1.10.2-r2 (read as zm-1.10.2-r1):` | the table only |
| `check face`: `… read as data, in zenoh 1.10.1's shapes and zm-1.10.2-r1's link protocols …` | `… and the link protocols of zm-1.10.2-r2 (read as zm-1.10.2-r1) …` | a coverage note |
| `check face`: `stock zenoh's loader refuses zm-1.10.2-r1's link protocols, so …` | `stock zenoh's loader refuses the link protocols of zm-1.10.2-r2 (read as zm-1.10.2-r1), so …` | a coverage note |

The §2.19 header and the two notes are worded the new way for every
binding, so a script matching them changes too: `an omitted key read at
the defaults of zenoh-1.10.1:` where 0.25 printed `zenoh-1.10.1's default:`.
A policy naming `zm-1.10.2-r1` itself reads `the link protocols of
zm-1.10.2-r1`, with no `(read as …)`. `acl gen --check` names no binding
and is unchanged: it still says "the binding".

## 0.25.0 (2026-12-05)

Released with zenkey 0.25.0 at the `0.25.0` tag. One change, to a comment
in the block `acl gen` writes. No flag is spelled differently, no exit code
means something else, and nothing zenoh reads in the block changed.

### `acl gen` names the binding the policy names (#1204)

A face policy naming a later release of the fork, `zm-1.10.2-r2`, got a
transport block whose comment said "binding zm-1.10.2-r1", the binding it
reads as. The comment now names `r2`. The block is otherwise byte-equal,
and the JSON plan's `binding` is still the binding's own name.

| Before | Now | Notes |
|---|---|---|
| `// … from the face policy: binding zm-1.10.2-r1.` over an `r2` policy | `… binding zm-1.10.2-r2.` | a comment; nothing zenoh reads changes |

## 0.24.0 (2026-12-04)

Released with zenkey 0.24.0 at the `0.24.0` tag. Three changes. No flag is
spelled differently and no exit code means something else, but two inputs
that were refused are now taken: a face policy naming a later release of the
fork, and, under `--default-permission allow`, a face the near router opens
for a user name. A script that relied on either refusal (exit 2) now gets a
plan.

### `check conform` dates a state under the owner's catalog (#1192)

The check's GET of each state read the answer's time from epoch 0. Under a
catalog with an epoch, every state not put during the check's window was
found stale. It is now dated under the catalog the owner states, as `get`,
`watch` and `health` date it. A state whose owner states a catalog the
tool was not given is undated, never dated from 0 (core §8.6).

| Before | Now | Notes |
|---|---|---|
| `check conform` under a catalog with an epoch: `freshness` for each state not put in the window | each state judged by its own time | under an epoch-0 catalog, or none, nothing changed |

### A face the near router opens may name a user under `allow` (link.v2 0.32)

`link.v2` 0.32 §2.5. `usrpwd` authenticates only the end that opens, so a
face whose near router opens it authenticates no far user. Under `deny`
that is refused, as before. Under `allow` the face's subject is selected by
its link protocols alone, which nobody else's link matches, and the plan is
drawn with a warning. An SBD remote, which always dials the ground, is
planned this way.

| Before | Now | Notes |
|---|---|---|
| `acl gen --default-permission allow`, a face with `opens = "near"` and a user-name `principal`: "the face policy cannot be planned", `near_opens_user`, exit 2 | the plan, with `near_opens_unauthenticated`, a warning, at `opens` | `--default-permission deny`: `near_opens_user`, as before |

### A later release of the fork is the fork's binding (#1191)

`link.v2` 0.31 §2.4: `zm-1.10.2-r<n>`, `n` a decimal from 1 with no leading
zero, names `zm-1.10.2-r1`'s binding. A face policy's `binding` and the
`--binding` flag take it.

| Before | Now | Notes |
|---|---|---|
| `binding = "zm-1.10.2-r2"` in a face policy: `bad_value` at `binding`; `--binding zm-1.10.2-r2`: refused, exit 2 | taken, as `zm-1.10.2-r1`: its link protocols and its defaults | a plan and a report name the binding `zm-1.10.2-r1`. The refusal of another name ends "or zm-1.10.2-r<n> for a later release of the fork" |

## 0.23.0 (2026-11-28) — the first release from `main`, on zk2

The first `zenctl` built from `main`, zk2's, released with zenkey 0.23.0 at the
`0.23.0` tag. From here `zenctl` takes the workspace's version. v1's `zenctl`
stays at 0.12.0 on the `v1` branch, and its history from 0.12.0 back is below.
The sections that follow are what `main` changed since 0.12.0, newest first.

### A watch across a face repaired where declaring it again changes nothing (#1185, 0.23's release candidate)

Core 0.121 §8.5, observer 0.39 §7.5: where the face says `arq = false`,
a watch silent for two horizons is declared again, as before. Silent for
two more, it is repaired: a subscriber on its key with `$*` in its
literal prefix's last chunk (`…/frames/fast$*`), up to three, kept while
the verb reads. Its router declares that across even beside another
reader of the key, and it repairs a lost key expression too. An event's
selector, which has no horizon, is declared again and repaired beside
the others. No flag or exit code changed.

| Before | Now | Notes |
|---|---|---|
| `echo`, `rate`, `record` and `timeline` `--across-face --face-policy F --face N`, `arq = false`: a watch declared again after two silent horizons, a lost key expression staying lost, an event's never declared again | declared again, then repaired each later two horizons; an event's beside them | the repair delivers nothing of its own: a key that merely extends the chunk is dropped |
| `watch --across-face --face-policy`: declared again | declared again, then repaired | `zenkey`'s consumer, one for the verb |
| the stderr note: "each selector with a horizon declared again after two horizons of silence" | "… and repaired each later two, one with none beside them" | `--face-policy`'s help says so |

### A first-hop device read with the catalog alone (#975, 0.23's release candidate)

Core §8.4: an owner on a first hop holds no bundle, and its deployment
holds each on this side of the hop, in a holder or given to each reader.
Every verb now holds the standard revisions `zenkey` embeds (`health.v1`,
`health.v2`, `freshness.v2`, `alarms.v1`, `alarms.v2`, `config.v1`), so a
compact descriptor naming them reads through `--catalog` alone; any other
revision is held by `--contracts` or retrieved, never guessed. New flags:
`doctor --contracts`, and `--contracts` and `--catalog` on `iface list`
and `graph`. No exit code changed.

| Before | Now | Notes |
|---|---|---|
| `service list` and `show`, the doctor, `telemetry` and every reader of a descriptor: a first-hop owner's compact descriptor `unknown_revision` without `health.v1`'s and `freshness.v2`'s contracts by `--contracts` | read through `--catalog`, the standard revisions compiled in | an owner's other revisions still come from `--contracts` or a holder on the near side |
| `doctor`: no `--contracts` | `--contracts` seeds its store | a revision held so is never retrieved (§8.5): `contract-unavailable`'s summary counts those its holders were not asked of. A standard revision compiled in is still asked of the holders for every owner `--face-policy` does not list on a device face, none serving it the owner's error as before |
| `doctor --face-policy`: a listed device's bundle no holder serves, an error citing §8.2 | a warning, the deployment's (§8.4) | any other owner's stays the error |
| `iface list`, `graph`: no `--catalog`; `iface show` took it and read no compact descriptor through it | each reads a compact descriptor through `--catalog` | |
| `check conform --face-policy F`: an owner F lists on a device face, its bundle no holder serves, a `contract-served` violation | `contract-served` not asked; served by a near-side holder, passed | the rest is judged against `--contracts`, else the standard revision; told nothing, the owner is any owner |
| `check face`: `transport.wait_before_close_ms  planned 240000000`, zenoh's µs under the policy's key | `planned 240000`, in the key's ms | `--format json` keeps zenoh's units beside `path`, as before |

### `acl gen --face-policy` and `check face` weigh a frame or a `block` put with what zenoh writes beside it (#1136)

`link.v1` 0.22 §2.8, `link.v2` 0.30 §2.16. A face's plan warns
`frame_over_batch` of a crossing frame resource, and `block_over_batch` of a
crossing `block` resource or the `link` owner heartbeat, whose largest put
does not fit one batch: its payload and its allowance, the put's and the
frame's headers at the face's sequence width and QoS, and the batch's
2-byte length on a streamed link, above `batch_bytes`. No flag is new, and
no exit code changed: both are warnings.

| Before | Now | Notes |
|---|---|---|
| `frame_over_batch`: the largest frame's payload above `batch_bytes` | its payload and its allowance above it: 10 B more at `data`, `drop`, `16bit` on `unixsock-stream`; 12 B under a `link.v1` policy, which reads zenoh's `32bit` | zenoh-modem's RF, LoRa SF7 and SF12 routers now warn of `frames/fast` or `frames/slow`, 216 B; `check-face.trycmd` shows RF's |
| `block_over_batch`: the longest put above `batch_bytes` | the same with its allowance, 2 B more for a `block` put's QoS extension | the owner heartbeat's at `data` and `drop` |

### The archive's compact attachment (#980's C3), and the compact descriptor written (C5c)

Core 0.120 §4.4: an archive given a catalog answers with a 3-byte
attachment, its revision by its index in the catalog, its resource by its
place, and `confirmed`. Core §8.1: an owner on a first hop given a catalog
writes its descriptor compact, which C5b's readers already read. No flag
or exit code changed.

| Before | Now | Notes |
|---|---|---|
| `get state --last-known <archive>`: the identity and `confirmed` from a JSON attachment | either form: `confirmed` from the compact form's bit, with no catalog; the identity through `--catalog`, the catalog the archive's descriptor names | given no catalog, a compact row states `confirmed` and an identity of nulls, never a guess |
| `doctor`'s `archive-unaligned`: `confirmed` read from JSON | either form | an attachment neither form reads is unconfirmed, as before |
| `why`'s last-known rung: `confirmed` from JSON | either form | |
| `echo`, `get` (`raw`, `--format ndjson`): a 3-byte attachment sniffed as text | on an archive's own key, the compact form by its fields: `{"form": "compact", "index", "resource", "confirmed"}`, or its refusal | the same 3 bytes on any other key are sniffed as before |

### Every reader reads the compact descriptor (#980's C5b2)

Core 0.120 §3.3. C5b taught `service`, `echo`'s lens, `doctor`,
`redundancy` and `timing`; every other verb that reads a descriptor now
reads a compact one through its `--catalog` too, each revision it names
held by `--contracts` or retrieved. Two flags are new on `admin graph`:
`--contracts` and `--catalog`. No exit code changed.

| Before | Now | Notes |
|---|---|---|
| `health`, `config` (`show`, `watch`, `set`'s pre-check), `alarms`, `desired`, `telemetry`, `check conform`, `arbitration`, `why` and the windowed verbs' lens (`get`, `rate`, `field`, `snapshot`, `timeline`, `record`): a compact descriptor not read, whatever `--catalog` gave | read through `--catalog`: the answers its owner's JSON descriptor gives | given no catalog that is or succeeds the one it names, it is not read, never guessed: `health`'s service `unobservable`, `config`'s premise `descriptor_unread`, `telemetry` with no metric resource of it in scope, `why` stopped at the descriptor |
| a stray `reply_del`, an omission: judged by the owner's revision its JSON descriptor names | its compact one's too, read through `--catalog` | one not read is no word: the `reply_del` merges as a deletion, as before |
| `admin graph`: no `--catalog` | `--contracts`, `--catalog`: an instance whose descriptor is compact joins its router by its `meta.zid` | without, it attaches nothing |

### The compact descriptor read (#980's C5b)

Core 0.120 §3.3's compact form, which no owner writes before C5c: a
descriptor under `zenoh/bytes` names each revision by its index in the
deployment catalog. Every reader below tells the two forms apart by the
reply's `Encoding` alone, and reads a compact one through `--catalog` and
each revision it names, held by `--contracts` or retrieved (§8.4). Two
flags are new on `service list` and `service show`: `--contracts` and
`--catalog`. No exit code changed.

| Before | Now | Notes |
|---|---|---|
| a descriptor reply read as JSON whatever its `Encoding` | under `zenoh/bytes` exactly, the compact form, decoded to the JSON form's members: `service show --format json` shows it `served`, its `descriptor` as a JSON one's (no `minor`, no `requires`, `meta` its `zid` alone, `profiles` derived); under any other, JSON as before | `service list`, `echo`'s lens, `doctor`, `redundancy` and `timing` read it through their `--catalog` too. A JSON descriptor under `zenoh/bytes`, which no runtime owner writes, now reads as a compact one refused (`invalid`) |
| — | a compact descriptor read with no catalog that is or succeeds the one it names, or a revision it names that cannot be had: the answer `unread`, its `reason` the refusal's token first (`unknown_catalog`, `unknown_index`, `unknown_revision`), and the table's `descriptor: compact, not read — …` | never guessed (§8.6): its interfaces are not listed, so a tokenless one's provider is not shown; the doctor's `descriptor-invalid` leaves it unjudged, never a finding |
| a compact descriptor refused for its bytes | `invalid`, its `findings` the refusal's token first (`form`, `short`, `pad`, …) | as a JSON one that is D000 |
| `doctor`'s `descriptor-invalid`: the JSON re-encoded and checked again | each descriptor read, a compact one's decoding included, checked against the revisions it names (§3.3, "The checks on a decoded descriptor") | same codes on a JSON descriptor |
| `timing`'s lifespans: attributed by a JSON descriptor's `meta.zid` | a compact one's too, where it carries the zid; one without names none, so its owner's stamps are `unattributed` | `timing --catalog` |

### `redundancy`, the doctor and `check conform` read `redundancy.v2` (#987's N3)

`redundancy.v2` 0.1 §2.2, §2.10, §2.15, §2.17; `arbitration.v1` 0.7
§2.5; `hostid.v1` 0.10 §2.12. Every verb that reads governance reads it
from both majors of `redundancy`: a `redundancy.v1` candidate and a
`redundancy.v2` one with one election are one election. No flag is new,
and no exit code changed. `redundancy.v1`'s answers do not move.

| Before | Now | Notes |
|---|---|---|
| `redundancy`: an interface whose contract lists `redundancy.v2`, `not_governed`, left out; beside a `redundancy.v1` candidate, `disagree` | governed, its election read by its own major; beside a `redundancy.v1` candidate with the same election, one election | the `interface` row adds `majors` (`redundancy.v1`, `redundancy.v2`), and `governance_says` names them. Words: "use redundancy.v1 and redundancy.v2, one election, claim" |
| `redundancy`'s instances: `instance`, `zid` | `run` beside them, as the instance's descriptor states it, 4 or 8 lowercase hex digits (v2 §2.15) | the table: `000000000000000a (run 8b035ad7, zid …) the incumbent: …`. Its header names the one major its rows use, else `redundancy` |
| `doctor`'s `split-brain` and `redundancy-vacancy`: `redundancy.v2` read as not governed, so its split was core §6's exposure rule | either major's first and second questions; the finding names the major, "redundancy.v2 governs it", or "redundancy.v1 and redundancy.v2 govern it" | the clean words: "1 interface(s) redundancy.v2 governs" |
| `doctor`'s `hostid-duplicate`: a `redundancy.v2` standby on a minted system counted, so an incumbent and its standby a finding | recognised, as a `redundancy.v1` one is (`hostid.v1` 0.10 §2.12) | its clean words name each recognised standby, every interface it lists governed by a major of `redundancy` |
| `check conform`'s `redundancy-declaration` and `redundancy-standby` of a `redundancy.v2` revision: not asked | asked: the declaration read by v2 §2.2, `explicit_stream` among its reasons; the standby by the rules both majors share | a pass says "governed by redundancy.v2, election claim" |
| `arbitration`'s view of a role whose required interface `redundancy.v2` governs: every sample `not_incumbent`, by zid | outcome 6 by the major of each holder's revision: by `meta.zid` under v1, by its runs under v2, one held unattributed counted `not_incumbent` while one read of the address's descriptors runs (text 0.7) | the runtime's arbitration counts it so since #987's N2 |
| `serve`, `gen` of a `redundancy.v2` revision: not elected, so the runtime refused the governed interface at start | a candidate, as of `redundancy.v1`, its session not stamping (v2 §2.10); only a `redundancy.v1` candidate's stamps | `--run-file` beside either major is still refused, exit 2: "--run-file: redundancy.v2 governs ledger.v1, …" |

### `desired --across-face` (#986's J5)

`desired.v1` 0.14 §2.14, §2.17 step 2; `desired.v2` 0.1 §2.5, §2.14;
observer §7.5. `desired` reads one target across a constrained face, as
`watch`, `health` and `alarms` read an owner there. Six flags are new on
`desired`: `--across-face`, `--author`, `--unbound`, `--param`,
`--face-policy` and `--face`. No exit code changed.

| Before | Now | Notes |
|---|---|---|
| a target across a face: no `--across-face`; a presence read that drew nothing, so every question not asked, `target_absent`, or unobservable | `desired <SYSTEM/SERVICE> --across-face --role ROLE --author SYSTEM/SERVICE`: the deployment's word for the target's presence and its descriptor, the role bound to that author; `--unbound` the kill switch, answered before any report | `--role` and the target are needed; one of `--author` and `--unbound` too, else exit 2 before any session |
| the revisions a reading reads: the ones the descriptors name, retrieved | across a face, the ones `--contracts` holds: the one declaring the role, for the report, and the author's, for the slice | with no contract, exit 2; with no revision of the author's interface, a `desired.v2` role has no slice (unobservable, `author_not_read`) |
| the slice's parameters: the descriptor's `requires` entry | across a face, as the author's declaration in hand orders its target parameters, the first `self.system`, the second `self.service`; `--param NAME=self.system` states one | a declaration of one target parameter needs `--param`, which is the deployment's choice (desired.v1 §2.2): exit 2 without, naming it |
| no presence read is skipped | across a face none is read, the target's nor its author's: `presence` is absent, `across_face` is `true`, the author's `presence` is `across_face` | `asked` holds the report's key and the slice, and nothing under `@zk` |
| every read waits `--timeout` | with `--face-policy FILE --face NAME`, the session runs the face's `[transport]`, and every read waits at least the face's `reply_timeout_ms`, whatever `--timeout` says | a `link.v1` policy is refused, exit 2, as on the other verbs |

### `check face --format json` carries the plan's warnings (#1173)

`link.v1` §2.3. No flag is new, and no exit code changed.

| Before | Now | Notes |
|---|---|---|
| `check face --format json`, `ndjson`: the plan's warnings and refusals on stderr alone, so a script never read `owner_heartbeat_denied`, or any other face plan's warning (`interval_over_horizon`, `not_packed`, …), the plan's own (`face_policy`'s `no_arq`, `history_across_face`, …) or a refused principal | three row kinds after the verdict's: `face_warning` for each face plan's warning (`code`, `severity`, `face`, `at`: `owner_heartbeat_denied` at its service), and `warning` and `refusal` as `acl gen`'s rows spell them | none moves the verdict. The table and stderr are unchanged, and the envelope's `notes` do not repeat them. `check-face.trycmd`'s JSON case over `tests/cmd/fixtures/link/beacon.*` |

### Owner heartbeats behind a `link.v1` face, and a packed type at the tag 0 (#1145, #1152)

`link.v1` 0.21 §2.3, §2.9; `link.v2` 0.27 §0, §2.9; core 0.117 §7.6,
§9.2. One enrollment key is new. No flag is new, and no exit code
changed.

| Before | Now | Notes |
|---|---|---|
| an enrollment's `[[service]]`: `address`, `implements`, `bindings`, `calls`; `owner_heartbeat` refused as an unknown field, exit 2 | `owner_heartbeat = true`: the deployment turns the service's owner heartbeats on (`freshness.v2` §2.4). It changes no grant | `false` when absent, as the runtime's `ServiceConfig::owner_heartbeat` is off unless set |
| `acl gen --face-policy`, `check face`: nothing said of an owner that turns its owner heartbeats on behind a `link.v1` face | the face's plan warns `owner_heartbeat_denied`, `at` the service, where the enrollment turns them on for a listed service that implements an interface whose heartbeat crosses the face: no owner heartbeat crosses a `link.v1` face, and an interface they cover sends no heartbeat of its own | a note, as every plan warning is: `acl gen` still writes the block, and `check face`'s verdict stands. A `link.v2` face draws none, its `link` key crossing where a heartbeat does. `acl-gen.trycmd` and `check-face.trycmd` over `tests/cmd/fixtures/link/beacon.*` |
| `--contracts` with a packed type whose layout tag is 0: loaded | refused as an invalid contract, `E051` at the type, as every lint error is, on every verb that loads contracts | core §9.2: 0 is the tag of a record of any other kind, so a tool holding no type would sniff its records. No published revision has one |

### The answers to zk2py rounds 116 to 123 (#986, #609)

Observer 0.36 §4.1, `desired.v2` 0.2 §2.10, §2.12, §2.17 step 4,
`health.v2` 0.3 §2.6. No exit code changed.

| Before | Now | Notes |
|---|---|---|
| `get <key> --body <held stamp>`: every held stamp in a reply undecodable, "… and no answer here: held" | the reply on the GET's one concrete key that is the same held stamp is the owner's answer: shown `unchanged: …; the member's last mutation is run <run>, seq <seq>`, never a value; its row has `"unchanged": {"run", "seq"}` in place of `value`, `verdict` and `decode_error` | any other held stamp, and any on a selector with a wildcard, stays `held`. `--raw` and `--hex` show its bytes as before |
| `desired`: a `desired.v2` report under a horizon, aged by its Zenoh timestamp, which a `freshness.v2` target's report never carries (core §4.3): its freshness unobservable | where the target's contract uses `freshness.v2`, aged by its snapshot entry's confirmation, dated under the epoch `--catalog` gives (core §8.6) | under `freshness.v1`, by its Zenoh timestamp, as before. With no catalog, still unobservable. The doctor's `desired-*` checks read the same |
| `check conform`'s `desired-report` of a `desired.v2` target with a role unbound: that role owed no report | its report read on the member its `desired.report` names, and passed where it is the baseline's record, `000000`; any other report fails it (§2.12) | `desired` GETs an unbound role's report key too, so `asked` lists it |
| `health`: a `health.v2` record from an owner whose catalog is not in hand, refused whole | refused only where it holds a time; one with no `since` or `at` is read (`health.v2` 0.3 §2.6) | |

### `watch` waits `--timeout` for the catalog its owner names (#1146)

`freshness.v2` §2.5; core §8.1, §8.5, §8.6. A reader of an owner heartbeat
reads the catalog its owner names from the owner's descriptor, once a run.
No flag is new, and no exit code changed.

| Before | Now | Notes |
|---|---|---|
| `watch --catalog`: that descriptor read waited 5 s, whatever `--timeout` or the face said. Over RF its reply took 5.7 s, the read named no catalog, and nothing was confirmed for 30 s, then again | it waits `--timeout`: the face's `reply_timeout_ms` by default under `--face-policy`, and never less than it. A re-read of a diverged collection waits the same | `health`'s and `config`'s windows read their owners' catalogs within their `--timeout` too |
| `watch --across-face --catalog`: the descriptor read all the same | none is read: the last `--catalog` is the deployment's word at once, as where no descriptor answers | `health --across-face` and `config --across-face` windows alike. With no `--catalog`, no owner heartbeat key is declared, as before |
| past 64 owner heartbeats held behind a descriptor read, one more read at once with no catalog, ahead of those held: they then read `older`, and confirmed nothing | it waits its turn behind them, read through the catalog known when it arrived, or with none | `freshness.v2` §2.5: what a subscriber held it reads in the order of arrival, before any later put on that key |

### `alarms` reads `alarms.v2` (#984's S3)

`alarms.v2` 0.1 §2.1, §2.2, §2.4, §2.6, §2.14 to §2.17, §4, §5. `alarms`,
`check conform`'s `alarm-*` cases and the watchdog's `alert-firing` read
each owner by the major its descriptor lists, `alarms.v2` where it lists
both, whichever major the selector spells. One flag is new on `alarms`,
`--contracts`. No exit code changed.

| Before | Now | Notes |
|---|---|---|
| an `alarms.v2` owner: not asked, `not_listed`, counted among those with no alarm to ask | read as `alarms.v2`: its slots by identity, "nothing fires" from one complete snapshot (`snapshot`, `snapshot_incomplete`, `snapshot_run`, `owner_gap`, `window_lost`), one answer with `alarms.v1`'s | a reading adds a GET of `zk2/*/*/alarms.v2/state/**` and, with `--for`, a subscription to `…/alarms.v2/state/*/*` and its heartbeat; `asked` lists them |
| a selector must reach `alarms.v1` keys | either major's: `zk2/lab/svc/alarms.v2/state/alarms/0` names a slot; a selector of either major reads both majors of the owners it selects | a selector reaching neither is still refused, exit 2, its message naming both templates |
| an `alarm` row | an `alarms.v2` row adds `profile`, `slot`, `words` (`by`: `table`, `words`, `key` or `numbers`; rule, labels, summary, category, argument, or why it is shown by its key or its numbers) and `displaced` (`rebound`, `replaced`, `dropped`); `latest.record` (the packed record's JSON reading) and `latest.at_s`; `last_known.record` | `alarm`, the reference, is absent for an unnamed alarm; every new member is absent on an `alarms.v1` row |
| `rederives`: "does this key re-derive from its document?" | under `alarms.v2`, "do this slot's words derive its record's key?": `strict`, `sanitized`, `mismatch`, `table`, `no_words`, `no_record`, `unreadable`, `undecodable` | |
| an `owner` row | an `alarms.v2` owner's adds `profile` and `one_slot_each`; it has no `window_s` | |
| the table: `lab/svc a659f813308ad1da` | an `alarms.v2` row: `lab/svc slot 0 · link_down peer=r2 port=eth0`, its alert key alone, or `rule 1, labels 2` unnamed, with an `alarms.v2:` line naming how, the summary and the reference | |
| `check conform`'s `alarm-key` and `alarm-document` on `state/alarms/{alert_key}` | for an `alarms.v2` owner, on `state/alarms/{slot}`: the words against the key and one identity on one slot; each record and each slot's words read; not asked over a complete snapshot with no entry | |
| an owner's table | from the revisions its descriptor names, `--contracts` first, else retrieved by fingerprint, never another revision's; for an owner with no descriptor in hand (absent, across a face), the revisions `--contracts` holds | across a face, the selector's major is the deployment's word for the owner's |

### `health` reads `health.v2` (#986's Q2)

`health.v2` 0.2 §2.2, §2.5, §2.10, §2.11, §2.12, §5. `health`, the
doctor's `health-*` checks and `check conform`'s `health` cases read each
service by the major its descriptor lists, `health.v2` where it lists both.
Two flags are new on `health`, `--iface` and `--contracts`. No exit code
changed.

| Before | Now | Notes |
|---|---|---|
| a `health.v2` service: not asked, `not_listed` | read as `health.v2`: its packed records under CH's tag and its owner's epoch, the verdicts, reasons and roll-up one set with `health.v1`'s | a reading is two GETs, `zk2/*/*/health.v2/state/**` and `…/health.v1/state/**`; `asked` lists both, and the window subscribes both majors |
| a `health` row | also `profile`, `health.v1` or `health.v2`; absent where none was read (absent, not listed) | across a face, the deployment's word: `--across-face … --iface health.v2` |
| `status.reason`, `checks[].detail`, `last_fault.code`: text | under `health.v2`, the word's name where a table in hand names it, its number where none does, empty for no word and for `out_of_range`; beside it `word`: `{number, read, name}`, `read` one of `none`, `profile`, `service`, `number`, `out_of_range` | a word is never shown by another revision's table: the tables are those of the revisions the owner's descriptor names, `--contracts` first, else retrieved by fingerprint |
| `status.since_ns`, `last_known.since_ns` | absent under `health.v2`, which has `since_s`, whole seconds, absent where the record carries none; a check's `at_s`; a fault's `argument` and `at_s` | `since_ns` is still always present under `health.v1` |
| `agrees`: a break is the finding only when both readings show it | under `health.v2`, also from one reading whose two snapshots are one instant; `readings[].one_instant` says which were | from any other reading, as before |
| `clock_ahead` | under `health.v2`, the last read heartbeat's time: `ahead` yes, `confirmed` no, `time_unknown` or `nothing_heard` unobservable; a `clock_ahead` fault answers nothing, and is shown as the occurrence it is | the ahead time under `health.v1` still answers nothing alone |
| a status at no level under `health.v2` | `unknown`, never `unspecified` | |
| the doctor's and `check conform`'s "does not list health.v1" | "lists neither health.v1 nor health.v2" | |

### zenoh 1.10.2, and the binding `zenoh-1.10.2` (#1165)

Core 0.114 §0 and Appendix B; `link.v2` 0.25 §2.4, §2.19. zenctl links
zenoh 1.10.2. No exit code changed, and no rule moved.

| Before | Now | Notes |
|---|---|---|
| built on zenoh 1.10.1 | built on zenoh 1.10.2 (the lock) | its `Config::from_file` and parsers are 1.10.1's, so a `--zenoh-config` file reads as before |
| `--binding zenoh-1.10.2`, on every verb that takes it: refused, exit 2, "not a binding; one of: zenoh-1.10.1, zm-1.10.2-r1" | taken: stock 1.10.2, with 1.10.1's 10 s lease, 4 keep-alives and 5 s `wait_before_close`. The refusal of another name lists `zenoh-1.10.1, zenoh-1.10.2, zm-1.10.2-r1` | `routers-binding.trycmd` refuses `zenoh-1.10.0` now |
| `acl gen`, `check face`: a face policy whose `binding` is `zenoh-1.10.2`, `bad_value` at `binding` | read: 1.10.1's nine link protocols, and `unixsock-dgram` is `unknown_protocol`. `check face` reads the router's file through zenoh's own loader, and an omitted key at 1.10.2's default | `check-face.trycmd`'s case on `tests/cmd/fixtures/link/rf-1102.face.toml`: `wait_before_close` left out runs 5 s, not the fork's 10 s |
| `doctor`'s `router-version-skew` warning: "the core relies on zenoh 1.10.1's behaviour (Appendix B)" | "the core relies on zenoh 1.10.2's behaviour, read beside 1.10.1's (Appendix B)" | a mesh of 1.10.1 and 1.10.2 routers still draws it |

### `desired` reads `desired.v2` (#986's J4)

`desired.v2` 0.1 §2.10, §2.17, §2.18, §5. `desired`, the doctor's
`desired-*` checks and `check conform`'s `desired-*` cases read each role
by the major its author's revision lists. No flag is new, and no exit
code changed.

| Before | Now | Notes |
|---|---|---|
| `desired` over a `desired.v2` author's target: no report found (`no_report`), its slice's GET read for a Zenoh timestamp it does not carry | read as `desired.v2`: the packed `Report` on the resource whose `desired.report` names the role, and the author's version from its member read's snapshot | per role: a `desired.v1` role beside it is read as before |
| a `desired` row | also `profile`, `desired.v1` or `desired.v2` | the table's head line names the majors read, and a `desired.v2` row says `requiring <iface> (desired.v2)` |
| `report.document`: a `desired.v1.Report` | for a `desired.v2` role, the profile's reading: `source`, `outcome`, `last_known`, `observed` and `in_force` as `{version, revision}`, `refusal` as `{code, pointer, detail}` | a version is `<run>/<seq>`, never a time; `code` is `null` for the type's own; `pointer` and `detail` are indices, or `"out_of_range"` |
| a refusal's place and line: text in the report | `report.place` and `report.line`, the words the target's contract's `desired.pointers` and `desired.details` hold at those indices | absent where no table in hand names the index: the number stands, and the table says so |
| a report that does not read: `unreadable`, `json`, `schema`, `stamp`, `revision_range`, `two_differ` | for a `desired.v2` one, core §7.6's token (`tag`, `length`, `code`, `extension`, `pad`), its envelope's refusal, or `two_reports`; a malformed one keeps `findings` and shows `record`, its fields | neither answers a question: `report_invalid` |
| `author.current`: `put`, `delete`, `silent`, `incomplete`, `not_read` | also `entry`, `tombstone`, `no_entry` (with `author.run`) and `unstamped` | a snapshot with no entry answers only under the run of the report's observed version: not yet, `behind`, or yes, `reverted`; under another run unobservable, `author_silent` |
| a role whose author's contract is not in hand: its slice from the target's requirement and binding | for a `desired.v2` role, no slice: converged is not asked, `author_absent`, or unobservable, `author_not_read`, and no archive is read | `--contracts` with the author's revision gives the slice, and an absent author's last-known beside it |
| `--for` with `--clocks-synced`: a target behind a version stamped longer ago than the window is found at the first reading | for a `desired.v2` role, only readings the window apart find it: a version has no time | the doctor's `desired-behind` leaves such a role unjudged, and says why |
| `check conform`: `desired-report` wants a report whose key is the role's slice | for a `desired.v2` role, the packed report on the role's key, consistent | `desired-author` reads a `desired.v2` revision's declaration, `horizon_v1` among its reasons |

### An owner that sends owner heartbeats (#1110's H3)

`freshness.v2` 0.10 §2.4, §3; observer 0.34 §7.5. The runtime's owner
sends owner heartbeats with `ServiceConfig::owner_heartbeat` set, off by
default. One flag is new, `gen --owner-heartbeat`. No exit code changed.

| Before | Now | Notes |
|---|---|---|
| `gen`: its mock owner sends one heartbeat per interface | `gen --owner-heartbeat --catalog FILE`: one owner heartbeat per class in place of the heartbeat of each interface the catalog lists; without `--catalog` it is refused before any session, exit 2 | off unless given: a reader with no catalog reads a covered interface's members stale. `serve` has no such flag |
| every `freshness.v2` owner's descriptor lists `stream/heartbeats/{class}` `unavailable`, cause `build` | cause `config`; an owner whose owner heartbeats cover an interface exposes it and lists nothing there | core §3.3: the cause says why the resource is absent here, and it is the deployment's configuration, the option or the catalog. `gen` without `--owner-heartbeat`, and `serve`, send heartbeats alone and state `config` |
| `watch --catalog` over an owner heartbeat: read from hand-written puts | read against the runtime's owner too: a `confirmation` row per group read for the interface, its `key` the class key and `group` its index | `tests/live_zk2.rs`'s `watch_reads_a_real_owners_owner_heartbeats`, over the owner of `freshness.v2`'s scenarios §8 |
| `watch` of a collection whose owner sends owner heartbeats, with no `--catalog` | no `confirmation` row, and `heartbeats` 0 in the summary: the class key is not declared, and such an owner puts on no `heartbeat/<iface>` key | observer §7.5 gives a tool given no catalog no such scope. Give `--catalog` to read a covered interface's confirmations |

### Another form on a heartbeat's key (zk2py round 112)

Core 0.109 §7.5, "Another form on a heartbeat's key".

| Before | Now | Notes |
|---|---|---|
| `echo`, `get`, `record`, `timeline` over a put on `…/freshness.v2/stream/heartbeat/<iface>` or `…/stream/heartbeats/<class>` that is no heartbeat (a mutation, a frame, or no envelope): its bytes shown as the key's raw type, or sniffed | undecodable as `zk2c heartbeat (<iface>)` or `zk2c owner heartbeat (<class>)`, reason `refused: form, <what> on <whose> key, which carries form 6 and no other` | A heartbeat reads as before, and an envelope the parse refuses keeps its own refusal. No owner of the reference writes such a put |

### An owner heartbeat's groups (#1110)

Core §7.5; `freshness.v2` §2.5; observer 0.34 §7.3, §7.5. No owner sends
one until #1110's next chunk.

| Before | Now | Notes |
|---|---|---|
| `watch` of a collection: a `confirmation` row per heartbeat on `…/freshness.v2/stream/heartbeat/<iface>` alone | also one per group read for the interface on the owner heartbeat key, `…/freshness.v2/stream/heartbeats/<class>`: its `key` the class key, `group` the group's index in the owner's catalog; the table's head line ends `group N of its owner's catalog`, and a loss reads "an owner heartbeat lost before it, with every group it held" | a group is read through `--catalog` and the catalog its owner's descriptor names. With no `--catalog` the class key is not subscribed: no group could be read, and nothing is confirmed by one. `group` is omitted for a heartbeat |
| `echo`, `get`, `record`, `timeline` over a class key: its bytes shown as a heartbeat of no interface, by size | `zk2c owner heartbeat (<class>)`: its `groups`, each by `index`, `tag` and `size`, with `covers`, `covered` and `sections` where `--catalog` and the contracts in hand read it, else `unread` and the rung where its reading stopped (`unknown_catalog`, `unknown_index`, `not_held`, `tag`, or core §7.5's token); one refused whole is undecodable | the table form prints a line per group, `#0 alpha.v1, tag 11, 34 bits: state/status 0000000a vouched`, as it prints a frame's records. `timeline` keeps a class key's puts in one lane by the key's run and seq. A raw `get` reads a reply on a class key so too, though no stream answers one |
| `echo --from FILE`, `timeline --from`, `replay` of a capture holding owner heartbeats | read and replayed as recorded. A version 4 header keeps the catalog's id, epoch and lineage, and no entry: `--catalog` (the header's or a successor) reads each group's index; without it every group is `unknown_catalog` | `tests/cmd/owner-heartbeat.trycmd` over `fixtures/owner-heartbeat.zrec`, which the fleet's `the_zrec_fixture_is_what_the_writer_writes` regenerates |
| `--across-face` with `--catalog`: the scope held each heartbeat's key | also each owner heartbeat key a collection in hand has a class for, and with `--face-policy F --face N` the `link` class's alone, where the face's plan lets it cross; the `host` key given across a face is refused, exit 2 | observer 0.34 §7.5: `echo`, `rate`, `field`, `record`, `timeline`, `watchdog`; `snapshot`'s GET takes no heartbeat. Without `--catalog` the scope is as before |
| every `freshness.v2` owner's descriptor names the standard contract's revision 1.0 | revision 1.1 (`9e07704d…`), its optional `stream/heartbeats/{class}` listed `unavailable`, cause `build` | `gen` and `serve` state it so; a descriptor grew by that entry |

### A `null` among a router's transport keys (zk2py round 110)

`link.v2` 0.18 §2.18, §2.19.

| Before | Now | Notes |
|---|---|---|
| `check face`: a router config with `routing: { interests: { timeout: null } }` is `transport_differs` at `transport.interests_timeout_ms`, `observed: null`, `stated: true`, exit 1 under a policy at 10,000 ms; `acl gen --check`'s comparison differs there too | the key reads as left out: `observed` the binding's default, `stated: false`, `runs 10000 (the default)`, and no finding where that is the policy's | zenoh 1.10.1 loads that `null` and runs its default, as `zm-1.10.2-r1` does. Under a policy at another value it is still `transport_differs`, the comparison saying "the file states `null`, which zenoh reads as left out". A `null` at any of the seven other keys is unchanged: stock zenoh refuses the file, and read as data it is `transport_differs` |
| `acl gen --far-config`: the credentials' comment ends "zenoh loads no user without a password, and opens no dictionary it cannot read" | it says what follows unfilled: the far end does not start for its dictionary alone; with the dictionary filled in and the password not, it starts and the near router refuses its link | wording only: the block's keys are unchanged |

### A reader's lease and `wait_before_close` by its binding (#1011)

Observer §5.2; `link.v2` §2.19. No rule moved.

| Before | Now | Notes |
|---|---|---|
| `check conform`, `alarms`, `telemetry`, `timing`, `arbitration`: with no face policy, zenoh 1.10.1's 10 s lease and 5 s `wait_before_close`, whatever zenoh the routers run | `--binding <NAME>`, `zenoh-1.10.1` or `zm-1.10.2-r1`: its defaults where no flag and no policy states them | most specific first: `--lease` and `--wait-before-close`, then `--face-policy`'s `[transport]`, then `--binding`'s, then zenoh 1.10.1's. `zm-1.10.2-r1` waits 10 s before it closes a transport, so a 1 s lease on it watches an owner 10 s and the timeout past a window, where 5 s was read before |
| `timing`, `arbitration`: no `--face-policy`; `--lease` and `--wait-before-close` with `[default: 10]` and `[default: 5]` | `--face-policy <FILE>`, the routers' `link.v2` policy, as `check conform` and `alarms` take it; the two flags have no clap default, and their help states the ladder | a `link.v1` policy is refused, exit 2. Omitting everything reads as before |
| `telemetry --face-policy F --face N`: the session and the timeout from the face, the stall bound from zenoh 1.10.1's defaults | also the defaults of `--lease` and `--wait-before-close` | `--face-policy` still requires `--across-face` and `--face` here |
| the stall bound: `--wait-before-close`, or `--lease` less a quarter of it, whatever the policy's `keep_alive` | `--lease` less one of the routers' keep-alive intervals: the policy's `keep_alive`, else the binding's | every binding's default is 4, so only a policy stating another moves the bound: SBD's 2 bounds a stall at half its lease |
| `watchdog`, `record --on`: an `alert-firing` rule's reader by zenoh 1.10.1's 10 s lease and 5 s `wait_before_close`, whatever zenoh the routers run | `--binding <NAME>` on both, through the same rule (`record`'s only with `--on`) | neither takes `--lease` or `--wait-before-close`; their `--face-policy` stays the face read across (`--across-face`), where no `alert-firing` rule is asked. On `zm-1.10.2-r1` the reader may stall 7.5 s, where 5 s bounded it |
| `record --on 'alert-firing …'` with no other rule that reads the deployment: the rule read unobservable, "no session in the deployment's namespace was given to read alarms", for as long as the capture was armed, and nothing was written | `record --on` opens the session in the namespace, and the watch session, for an `alert-firing` rule as for the doctor's, presence's, payload's and QoS's | `watchdog` always opened them; `live_zk2.rs`'s `record_on_an_alert_firing_rule_alone_reads_the_owners_alarms` |

### A face whose cadence is its keep-alive interval (#1108)

`link.v2` 0.17 §2.16.

| Before | Now | Notes |
|---|---|---|
| `acl gen --face-policy`, `check face`: `keep_alive_not_suppressed` for a face whose shortest crossing cadence is above the keep-alive interval | also for one whose cadence is the interval itself, and its message says "the keep-alive interval or above it" | zenoh counts each keep-alive interval from the last batch sent, so at the interval each keep-alive races a batch: zenoh-modem's RF, SF9, SF12 and SBD faces draw it now |

### The far end opens a face bound by a user name (#1107)

`link.v2` 0.15 §2.1, §2.5, §2.18.

| Before | Now | Notes |
|---|---|---|
| a face policy's `opens`: `unknown_field` | `opens = "far"` (the default) or `"near"`, `"near"` only on a `south-region` face | a link.v1 policy's `opens` is still `unknown_field` |
| `acl gen --face-policy`, `check face`: a face the near router opens, its far principal a user name, planned | refused, exit 2: `near_opens_user` at `opens` | zenoh's usrpwd binds a user name to the end that opens a link alone; bind the far principal by a CN, or have the far end open |
| `acl gen --far-config`: no credentials | `transport: { auth: { usrpwd: { user: "<far principal>", password: "<…>", dictionary_file: "<…>" } } }` where the enrollment binds the far principal by a user name, the password and the dictionary placeholders | fill in the password, and a `dictionary_file` with a user for each session that opens to the far end, its local tools among them; zenoh loads no user without a password |

### A face router stamps nothing (#1106)

`link.v2` 0.13 §2.18, §2.19; core §8.2.

| Before | Now | Notes |
|---|---|---|
| `acl gen --face-policy --json5`, `--far-config`: the `transport` and `routing` blocks | and `timestamping: { enabled: { router: false, peer: false } }` | zenoh stamps every unstamped put a router routes by default, and the stamp crossed the face; merge it into a configuration that holds a `timestamping` object |
| `check face`: a router's timestamping not read | `face_timestamping`, a warning at `timestamping`, where the router stamps what it routes, read at its `mode` (`router` where the file states none) | a configuration written before 0.13 draws it; a `peer` that states none does not |

### `field` over a frame's records (#990 V2c)

No rule changed.

| Before | Now | Notes |
|---|---|---|
| `field` on a frame resource: the frame's reading as one document, its records an array the path table never entered | each record a document sample, read through one reader per key for the window (observer §7.6): each field a path, its value where known or within its deadband | a sample that is no frame reads as before |
| — | a path row's `absent` (records that carried the field absent, its presence bit 0) and `unknown` (records whose reader could not tell its value, after a lost frame or a run change), each omitted at zero; the table says "absent in n record(s), its owner's word" and "unknown in n record(s) to this reader" | neither is ever read as missing: `field-vanished` measures from the last record that carried the field, whatever its state |

### A put that carries no event (zk2py round 107)

Core 0.104 §2.6 (F-514): a consumer delivers no put on an events key
whose payload is no event.

| Before | Now | Notes |
|---|---|---|
| `watch` on an event: a mutation, or a sample with no envelope, on its key delivered as an occurrence of an unknown time | an undecodable row, its refusal named ("a put on an events key whose payload is no event (form 4) …", token `form`), never a sample | a storage can still answer one, put by an owner of an earlier core or a broken writer; a delete is unchanged |

### A link.v2 face lists the events it carries (#1098)

`link.v2` 0.12 §2.7: a face's `events = [...]`, as its `frames`.

| Before | Now | Notes |
|---|---|---|
| `acl gen --face-policy`: every event exposed `link` crosses each face that exposes | on a face with `events`, only the listed ones cross; each other exposed event is denied by name | a face with no `events` keeps link.v1's rule; `events = []` lists none |
| `acl gen`, `check face`: an `events` key on a face | read; an entry that names no event resource of a listed interface refuses the plan, `event_unknown` | a bad or repeated entry is `bad_value` at `events`, once; in a link.v1 policy, `unknown_field` |
| `--across-face` with `--face-policy`: an exposed event in the scope on every face | in the scope only where the face lists it (observer §7.5 reads the plan) | |

### A heartbeat's loss and divergence, two doctor checks, and a heartbeat's own key held (#990 V6, V5)

No rule changed.

| Before | Now | Notes |
|---|---|---|
| `watch` over a collection: a heartbeat row only for one in step with the view, naming what it confirmed | a row for every heartbeat the view reads, with `lost` (its key's seqs skipped since the one before) and `diverged` (its section not the view's, nothing confirmed); `absent` (its map bit 0) when true; the text form a line for each | each the reader's word, no finding about the owner (`freshness.v2` §5); the exit code is unchanged |
| `watch`'s summary | adds `heartbeats`, `heartbeats_lost`, `heartbeats_diverged`, present at zero; the text form a line when any heartbeat was read | |
| `doctor`: thirty-five checks | thirty-seven: `packed-refused` (core §7.6, an error: a packed state value its layout refuses under CH's tag, the refusal named by its token) and `state-unconfirmed` (`freshness.v2` §2.6, a warning: a member of a `freshness.v2` collection whose last confirmation is older than its horizon) | both `--deep`, read off `state-stamp-foreign`'s GET; `state-unconfirmed` not asked without `--clocks-synced`, and unjudged where a confirmation cannot be dated (`--catalog`). Exit 1 on either finding at `--fail-on`, as for any check |
| a heartbeat's own key with no presence read (`--across-face`, a replay through `--contracts`), `freshness.v2` not in `--contracts`: `none_left` (`not_held`) | its identity is `freshness.v2`'s standard revision (`8756e6a6…`), the one every tool holds compiled in; its body is still read with the covered revision | a recorded header or a descriptor naming the revision keeps its own word |

### The catalog and the face everywhere (#1087, #990 V4's follow-ups, V8)

No rule changed.

| Before | Now | Notes |
|---|---|---|
| `health`, `alarms`: no catalog, so a snapshot's confirmations went undated for an owner whose descriptor names one (every zenoh-modem owner's) | `--catalog PATH`, repeatable: each confirmation dated under the epoch of the catalog the owner's descriptor names, read through these | a file that is not a catalog is refused, exit 2; without one, as before |
| `check conform --catalog`: read for packed `time` fields alone | also dates the alarms, health and config GETs' confirmations (#1087) | |
| `watchdog --catalog`, `record --on --catalog`: read for packed `time` fields alone | an `alert-firing` rule's reader also dates a GET's confirmations under them, so a modem owner's alarm can read firing (#1087) | |
| `record --on`'s header: no revisions, no bundles | its `revisions` and `bundles`, read as it arms, as plain `record`'s (one presence read, or across a face the contracts in hand; `--no-bundles` leaves the bundles out) | `.zrec` version 4 |
| `record --on`'s preamble: a snapshot's entries, one row per member | each page as it arrived, a row on its snapshot key under `zenoh/bytes`, kept once; a per-key reply as before | the entries carry their stamps, which order them against the pre-roll |
| `replay --seed-state`: a preamble row one put | a page row as its entries: each live entry a put of the mutation it stands for, its stamp in band, and each tombstone a delete carrying its envelope, on its member's key; each counted in `preamble_seeded` | a delete still needs `--i-know` |
| `replay`: a recorded delete published with no attachment | with its attachment: a zk2 delete's envelope, so its stamp rides | |
| `get state`'s dates (O8): the epoch alone | name the catalog too (`dated.catalog`) | `--catalog`'s, the deployment's word |
| — | `get state`, `watch`, `call`: `--across-face` (the owner's revision the one `--contracts` holds, never read from presence; exit 2 when it holds none the revision names) and `--face-policy F --face N` (requires `--across-face`): the session runs the face's `[transport]`, the default `--timeout` is its `reply_timeout_ms`, a floor under `call`'s contract `timeout_ms`, and `watch` declares each subscriber again after two horizons of silence where the face says `arq = false` | as `echo`, `record` and the other across-face verbs (#988 L4) |
| `telemetry --across-face` | also `--face-policy F --face N`, its transport and timeout | |

### An event keyed by its run and seq, and the ULID refused (#980 C2c, C2d)

Core 0.103: an owner keys each occurrence by the run and the seq it took,
and writes §7.5's form 4, its time inside. A key that ends in a ULID is
no zk2 key.

| Before | Now | Notes |
|---|---|---|
| `mock owner`, `tape generate`: each event on a fresh ULID key, its record a mutation's | on its occurrence chunk's key, 8 or 12 characters, its payload an event with its time | the plan's note says "a key per event by its run and seq" |
| `watch` on such an owner's event: `in band run r, seq s` | `at t, run r, seq s`, or `at time unknown, run r, seq s` | C2b's reading, now every event's |
| `echo` on an event: its key and its record | a line more, `at t, run r, seq s`, its time under its owner's epoch where one is given | the table form and `--hex`; `--raw` and `--fmt` unchanged |
| a key ending in a ULID: an events key, its time the ULID's | no zk2 key, read raw, and no event replay keeps it | core §1.2 |
| `config set`'s request id, a fresh ULID | the same id, from `zenkey::call::request_id` | O7 takes any string |

**Migration: a mixed fleet.** A `zenctl` built before C2b drops every
occurrence an owner of core 0.103 writes: its grammar refuses the
occurrence chunk's key, and its envelope refuses form 4 as `form`. Move
the tools and the consumers before the owners. A `zenctl` of C2b reads
both.

### A GET's alarm attributed by its snapshot's run, and a stray `reply_del` read by the owner's revision (zk2py rounds 105, 106)

Core 0.102 §4.2 and `alarms.v1` 0.14 §2.14 step 5.

| Before | Now | Notes |
|---|---|---|
| `alarms`, the doctor's `alarm-*`, `check conform`'s `alarm-*`, the watchdog's `alert-firing`: a GET's alarm, a snapshot's entry, never `previous_instance` | attributed by the run of the snapshot that listed it: under a run no present descriptor of the owner states, `not_asked`, `previous_instance`; a descriptor stating no run attributes nothing | never by the entry's own run; a per-key reply keeps the `meta.zid` rule, and a subscription's delivery stays unattributable. The exit code follows the answer, as before |
| `alarms`, `health`, `config` (`config.v1` and `config.v2`), `why`, `get state`, `record --on`'s preamble: a `reply_del` judged a stray by the revision the tool holds (the profile's, or `--contracts`) | by the owner's revision under the deletion's run: the one its descriptor stating that run names, retrieved by fingerprint where the tool does not hold it; where no descriptor reaches the tool, the revisions it holds; a read that failed judges nothing | an owner on `health.v1` 1.0 or `alarms.v1` 1.0 answers its members per key, so its `reply_del` is a deletion, no longer `zk2c envelope refused: form` |
| the omission rule (the seeded watch with contracts, `get state`): a lone descriptor stating no `run` named the owner's revision | no revision: no omission rule over that snapshot, its entries still merging | core §4.2, F-507: the descriptor of the instance whose `run` is the snapshot's |

### An event's key from its run and seq, read (#980 C2b)

Core 0.101 defines an occurrence chunk, an event key's last chunk from
the run and the seq the occurrence took, and §7.5's form 4, the event,
which carries the occurrence's time. Owners still write ULID keys until
C2c, and the tools read both.

| Before | Now | Notes |
|---|---|---|
| a key ending in an 8- or 12-character occurrence chunk: no zk2 key | an events key, its stamp the chunk's | core §1.2; a ULID stays one |
| a put of form 4: undecodable, `zk2c envelope refused: form` | its record read as a mutation's, its stamp its key's | `key_stamp` and `time` name a refused one |
| `watch` on an event: `in band run r, seq s` | `at t, run r, seq s`, or `at time unknown, run r, seq s`, its time from the deployment epoch; JSON `occurred` | an occurrence on a ULID key shows as before |
| `why` on an event key a union storage answers | the answer names the occurrence's time and stamp | |

### A value dated and bounded, and `.zrec` version 4 (#990 V3, V4)

The tooling guide's O8 and §5's version 4; no rule in core or observer
changed.

| Before | Now | Notes |
|---|---|---|
| a frame record's `at`, a heartbeat's `time`: the wire's `{s, ms}` from the deployment epoch alone | beside it, `"dated": {"utc": "2026-11-07T14:49:16.523Z", "epoch": "stated", "catalog": "e3a529fe"}`; `epoch` is `stated`, `deployment`, `assumed` (no `utc`), `unknown_catalog` or `ambiguous` (no `utc`); the table `t=26837356.523 (2026-11-07T14:49:16.523Z, catalog e3a529fe)` | `echo`, `watch`, `get`; an assumed or refused epoch is never dated |
| a packed record's `time` field: core §7.6's milliseconds alone | the row's `dated` (by field name) beside `value`; a frame field's and a packed record's bounded values a `bound` / `bounds`: `{"half_resolution": "0.125"}` for `fixed`, `{"width": 24}` for a counter; the table `radio_snr -9.75 ±0.125`, `sdu_tx_bytes_total 24 (mod 2^24)` | `echo --format ndjson` rows gain `dated` and `bounds`; a rendering's `value` is unchanged |
| a frame field's `fixed` value in the table: quoted, `"1500"` | `1500` | the JSON stays a decimal string |
| a heartbeat's reading: `covers`, `run`, `seq`, `time`, `sections` | also `covered` (the revision read with), `dated`, and a templated section's `form` (`bitmap` or `list`) | `heartbeat/bodies.json`'s spelling |
| `record`: `.zrec` version 3 | version 4: the header's `catalog` (the one `--catalog`; two refused, exit 2), `revisions` (one presence read as the capture begins, each descriptor's `named` catalog; across a face the contracts in hand, no `named`) and `bundles` (base64; `--no-bundles` leaves them out) | `record --on`'s header carries no revisions yet |
| — | `echo --from FILE`: a capture printed through the offline lens, no session: a version-4 header in presence's place, its bundles verified (a refused one named, its keys at rung 5), its catalog the epoch, `--catalog` the header's or a successor (else exit 2, `unknown_catalog` or `epoch_moved`), `--contracts` beside, `--across-face` for a key the header lists no revision for | a version-3 file reads, its keys `no_provider` without `--across-face` |
| a version-3 reader of a version-4 file | refuses it, `unsupported version 4` | a version-4 reader reads 1 to 4; a v4 header with a member version 4 does not define is refused (`header`) |
| `watch` under `--catalog` | each date names the catalog | |

### Review-bot's items on #1088 (#990)

| Before | Now | Notes |
|---|---|---|
| step 3 of the revision of a key, two revisions at one catalog index (two unrelated catalogs given together): the last one seen | `ambiguous` | observer §7.5: nothing orders them |
| a key read with no record (its identity alone, a delete), several revisions left by step 1: no `identity.chosen` | `identity.chosen` `{"by": "any", "step": 1}` | a guess among several, never read as the deployment's word |

### The old read path removed (#977 E4)

An owner answers a collection's member by snapshot, one it deleted within
the window as a tombstone (core S2, S3), and sends a `reply_del` only for
a per-key resource's member: a state §4.3's table lists. A `reply_del`
anywhere else is no owner's answer. The text names no reading for one;
the reference counts it undecodable as its form, `form`.

| Before | Now | Notes |
|---|---|---|
| `get state`, `health`, `config`, `alarms`, `doctor`, `check conform`: a `reply_del` on a member of a collection read as the key's deletion | undecodable, `zk2c envelope refused: form`, never a deletion; a per-key resource's (`freshness.v1`, `desired.v1`, a metric, `redundancy.v1`) and an archive's stay deletions | `get state` with the revision held, the others with their profile's contract |
| `why` on a state key answered with such a `reply_del`: "the key is retired" | the cause: a `reply_del` where the owner answers by snapshot, no owner's answer | the revision the owner's descriptor names judges it; two replies of the key merge by their stamps |
| `record --on`'s preamble: such a `reply_del` hid an older value of its key | ignored, where `--contracts` holds the key's interface | |

### The revision of a key by catalog and tag, a packed record never sniffed (#990 V2)

Observer 0.29 §7.3 and §7.5. With no descriptor naming the owner's
revision (`--across-face`, a capture read with `--contracts`), a key's
revision is the deployment's word, then CH's tag: of the revisions held
that give the key a resource, the ones `--catalog` lists; then those whose
tag is CH's; then, with a catalog, the latest of those that read the
sample alike. A key's identity alone, and a delete, read with any
revision the first step leaves. `#990`'s black box read every sample
`ambiguous` given modem.v3's four revisions; it reads them now.

| Before | Now | Notes |
|---|---|---|
| `echo`, `rate`, `field`, `timeline`, `snapshot`, `get`, `record --on`, `watchdog` across a face or offline: an interface with several revisions in `--contracts`, every sample `"unresolved": {"reason": "ambiguous"}` | the revision chosen as above; one chosen by CH's tag carries `identity.chosen`, `{"by": "tag", "step": 2}` or `3`, and `echo`'s table a line `  revision <fp> by tag (step N, observer §7.5)` | absent where a descriptor or the first step chose; a snapshot's page is mapped by the first step alone |
| — | none left: `"unresolved": {"reason": "none_left", "step": "not_held" \| "no_resource" \| "not_listed" \| "tag", "held": [...]}`; several the third step does not choose: `ambiguous`, as before, its words now naming why | one revision held with no resource for the key stays `no_resource` |
| across a face or offline, `--catalog` beside `--contracts`: read for the epoch alone | also step 1's filter: a revision held that no catalog given lists reads no key, `none_left` step `not_listed` | give the deployment's catalog, or a successor of it, that lists the revisions in hand |
| offline, an interface none of `--contracts` holds: `presence_not_read` | `none_left`, step `not_held` | no presence read and no `--contracts` at all stays `presence_not_read` |
| a record under a CH tag other than 0 whose type is not held: sniffed (JSON, CBOR, text: a packed record read as `"E4A#\u0010\u0000"`) | `"as": "structural"`, no `value`, its text `<packed record, tag t, n bytes>`; a reply's value and an error's detail alike | only the packed kind defines a tag; a record under tag 0 is sniffed as before |
| a record of a type that is not packed under a tag other than 0: decoded as its type | `"as": "undecodable"`, its reason `refused, tag: CH carries tag t, and a record of a <kind> type carries tag 0 …` | observer §7.3's "Not its type's tag"; a packed type's own layout refuses another tag, as before |

No exit code changed.

### Across a face, the face's plan for a scope (#990 V1)

Observer 0.29 §7.5: a tool's scope across a constrained face adds each
interface's `freshness.v2` heartbeat, and with `--face-policy F --face N`
it is what the face's plan lets cross, never a resource the plan keeps off
the face. Each scope is one declaration across the face at every
reconnect, and where `arq = false` one with a horizon is declared again
after two horizons of silence, forever where nothing of it crosses. The
scope is the fleet's now (`zenkey_fleet::FaceScope`), for zengui and
zenwatch to take up at #990's V7.

| Before | Now | Notes |
|---|---|---|
| `--across-face` on `echo`, `rate`, `field`, `timeline`, `snapshot`, `record`, `record --on` and `watchdog`: one selector per resource of the contracts in hand, no heartbeat | also each heartbeat by its exact key, `…/freshness.v2/stream/heartbeat/<iface>`, for each interface in hand whose contract uses `freshness.v2` and has a collection; a `freshness.v2` contract in hand adds no scope of its own, so its `…/stream/heartbeat/*` template is gone | the watchdog's "reaches none of the selectors across the face (…)" lists the heartbeat too |
| with `--face-policy F --face N`: the same scope, the face setting only the transport, the timeout and the re-declaring | what the face's plan lets cross (`link.v2` §2.3), each listed service taken to implement every contract in hand: to subscribe, each crossing resource and heartbeat (zenoh-modem's rf0: `frames/fast` alone, where it was every resource); for `snapshot`, a GET, every state resource, since a request crosses by grant | the stderr note adds "what its plan lets cross (observer §7.5)" |
| — | a plan the profile refuses: exit 2, `--face-policy F --face N: the face's plan is refused (link.v2 §2.3), so there is no scope (observer §7.5): …`, each error named with what it means; a face whose plan lets nothing the verb reads cross: exit 2 | observer §7.5: no scope, never every resource |
| a typed or rule selector meeting no scope: exit 2, the first such selector named | exit 2, every such selector named (`A + B each reach none of …`); with a face, "reaches none of the resources the contracts in hand give for … that face "N"'s plan lets cross (observer §7.5)" | never dropped silently (observer §7.5's MUST); one that includes a scope is narrowed to it, one that only meets a scope stays as given, as before |
| the stderr note: "each a resource's exact key or a template's literal prefix" | "each a resource's or a heartbeat's exact key or a template's literal prefix" | |
### Owners answer in snapshots (#977 E3)

Core 0.100 has an owner answer a state GET per collection: a collection read
with its snapshot, in pages, a member read with each member's, and a
per-key resource with a reply per key. Every state GET is consolidation
`None`, and the reader merges its replies per key.

| Before | Now | Notes |
|---|---|---|
| `get state` without `--param`: the template's selector, `…/plans/*`, under `Latest` | the collection read, `…/plans/**`, under `None`; JSON `selectors` says so | its snapshot arrives whole; a member read (`--param` given) keeps the member's key |
| `get state`: a snapshot of no entry, exit 2 | exit 0, no row, its snapshot listed complete | the owner's word that it held no member (core §4.2); silence is still exit 2 |
| `get state` of a `freshness.v2` collection: `last confirmed` from the reply's Zenoh timestamp | from the entry's confirmation: the snapshot's time while vouched for, else its last confirmation, under the owner's epoch; its clock named by the owner's address | `freshness.v2` 0.7 §2.6 |
| `get`, `health`, `config`, `alarms`, `desired`, `why`, `doctor`, `snapshot`, `record --on`: an owner's state GET under `Latest` | under `None`, each page read as its entries | a snapshot of several pages is read whole |
| `health`, `config`, `alarms`, `desired`, `doctor`, `check conform`: two replies of one key, from two instances or a page and a per-key reply, the last to arrive kept | the newer by its in-band stamp, within one run by seq, across two runs the later arrival | core S4, observer §4.1 (review-bot on #1086) |
| `health`, `config`, `alarms`, `doctor`: an entry's confirmation dated under epoch 0 | under the epoch in force: the catalog the owner's descriptor names, read through `--catalog` where the verb takes one (`doctor`, `config`), else the catalogs given; 0 only with no catalog given and none named | an owner naming a catalog none given is or succeeds goes undated, its freshness unobservable, never 56 years off (core §8.6) |
| `get state`, and every reader above, over a complete snapshot whose owner's descriptor read failed (an error reply, its timeout, a descriptor that does not read) | no omission rule: every entry merges, and nothing held drops | only where no descriptor answers at all is the reader's revision the deployment's word (core §4.2, F-497) |
| `record --on`'s preamble: at most `max_replies` keys, a deletion taking one | at most `max_replies` replies, a snapshot's page one reply; a deletion keeps no row | its doc's bound, as before E3 |
| `acl gen`: a binding leaving a state template unbound granted `…/state/plans/*` | `…/state/plans/**`, the collection read and its snapshot key | core §11.1 |
| `acl gen --face-policy` under a `link.v2` policy: a window floor for every listed owner of state | only for an owner of state whose deletes only a tombstone proves | `link.v2` 0.9 §2.11 |

### A heartbeat's time from the catalog's epoch (#1080)

`freshness.v2` 0.6 §2.4: an owner's heartbeat counts its time from the
deployment epoch, the catalog's, as its frames and packed records do.

| Before | Now | Notes |
|---|---|---|
| `gen`, `serve` with `--catalog`: a `freshness.v2` heartbeat's time in Unix seconds, which a reader under the catalog's epoch dates 56 years late | from the catalog's epoch, beside the same owner's frames; without `--catalog`, Unix seconds as before | an instant with no code under the epoch is written as the unknown time (all ones) |
| `catalog show`, `catalog check`, `check face` on zenoh-modem's `catalog.json`: `e3a529fe`, 9 entries | `0ff6bf6d`, which succeeds `e3a529fe` and appends `freshness.v2` 8756e6a6 at index 9 | the example's catalog, not the tool, moved |

### A call in its forms alone, the bare wire removed (#985 C4d)

Core 0.99 removes the bare wire: a call with no form, its error in a
JSON, CBOR or protobuf envelope. Every call has been written in the
forms since core 0.94, and is read in them alone now.

| Before | Now | Notes |
|---|---|---|
| `call`: an owner's envelope under `application/json`, `application/cbor` or `application/protobuf;zk2.core.v1.Error`: `"answer": "refused"`, its `envelope` with no `mark`, exit 1 | the transport's: `"answer": "silent"`, `silence.transport` its `Encoding` and bytes (`application/json: {"code":"busy","message":""}`), exit 2, an idempotent operation retried after it (`--retries`) | core §5.2: an owner from before core 0.94 answers so |
| `call`: a value under an `Encoding` other than `zenoh/bytes` decoded as its type, the bare wire's record | `"answer": "value"`, its `reply` `"as": "undecodable"`, `"reason": "no call form under <Encoding>: only zenoh/bytes carries one (core §5.1)"`, no `mark` | core §5.1: malformed, an answer all the same, exit 0 as before |
| `call`: `"answer": "malformed"`, `{"malformed": {"encoding", "error"}}`, and a fan-out's `replies.malformed` (an array, always present) | gone: no reply has read so since core 0.95, and the decoder that made one is removed | a script reading `replies.malformed` reads nothing now |
| `config set\|confirm\|cancel\|extend\|persist`: `"answer": "malformed"` | gone, as for `call` | |
| `bench call`: `"malformed"` (a count) and the notes' "N malformed envelope(s)" | gone: a reply error that is no error form counts in `transport` | |
| `bench call`: each request sent bare, under its type's `Encoding` (C4c's entry below said otherwise) | in the request form, `CH · record` under `zenoh/bytes`, as `call` writes it | core §5.1: an owner refuses a bare request now, so a bench sent bare measured refusals |
| `serve`'s mock owner, and every owner of the reference: a request under another `Encoding` read as a bare request | refused `invalid_request`, before any handler runs, so `serve` logs no such call | core §5.1, "The request" |

### State read in snapshots (#977 E2)

Core 0.97 §7.5 defines form 7, a collection's snapshot, a GET reply's
payload in pages. No owner writes one yet (E3); the readers read one beside
per-key replies, consolidation `Latest` kept, so a snapshot of several pages
arrives as its last page alone, held incomplete.

| Before | Now | Notes |
|---|---|---|
| `get state`: a snapshot's page undecodable, `form` | each entry of the resource's collection a row on its member's key: a live entry its value with its in-band stamp (its own run where it has one), a tombstone `deleted`; JSON `snapshots` beside `rows`, each `{key, coll, run, asof, pages, complete}`, absent when no page answered; the table a line per snapshot, `INCOMPLETE` when a page was lost | a snapshot of no entry is no row, its note saying so; exit 2 until E3 says what one is |
| `get <SELECTOR>`, `echo`, `snapshot`: a page undecodable, `form` | a page's row resolved by its collection's index, its value the page's header and entries, each live entry decoded on its member's key; `snapshot` folds each entry into a row of its own; `--raw`/`--no-decode` name the page's index, coll, run, asof and counts | a page whose body is refused is undecodable, its refusal named |

### A `config.v2` refusal in its own words (#609, F-485)

zk2py's round 102 found `config` showing a `config.v2` refusal as
`config.v1`'s.

| Before | Now | Notes |
|---|---|---|
| a `config.v2` act refused `app`: `"error": {"code": "device-refused"}`, `config.v1`'s `ConfigError`; the table's `ConfigError device-refused` | `"error": {"code": "device_refused"}`, the `Error` record as the contract's layout reads it; the table's `Error device_refused` | v2 §2.5, §4 |
| a `config.v2` `Error` holding the escape: `detail_undecodable`, "an Error code this revision does not name" | `"error": {"code": null}`, the escape; the table's `Error the escape: a code this revision does not name` | v2 §2.5: a reader shows the escape, and acts on none |
| a refusal whose error form carried no message (`config.v1` or `config.v2`): `"message": ""`; the table's `refused — app: ` | no `message` member; the table's `refused — app, no message` | core §7.5; v2 §2.15 sends none for a change carrying a sensitive value. The bare wire's envelope always carries one |

### The tools for a first hop (#982 H3)

Observer 0.26 §3.11: a tool that knows an owner is on a first hop reports
its link closed, never down. A `link.v2` face policy's device faces say
which owners are.

| Before | Now | Notes |
|---|---|---|
| `service list`, `service show`: no device known | `--face-policy FILE`: each device of a device face in scope, its face and its link, `up`, `link_closed` (a complete read shows none of its instance tokens) or `unobservable`, never `down`; JSON `first_hop` beside `services` (an array) and in `service show` (an object), each also an ndjson row tagged `first_hop` | a policy the linter refuses, or one with no device face, is refused, exit 2; `service show` of a device whose link is closed still exits 2, its note saying why |
| `doctor`: thirty-four checks | thirty-five: `first-hop-token` (warning: a device on a device face holding an interface token, or whose own session answers a contract key its descriptor names), asked only with `doctor --face-policy` | §8.1; a device face's carve denies both on ingress, so behind it the clean pole is what reached the reader, and says so |

### A device face, an owner on a first hop (#982)

Core 0.96 lets an owner on a first hop hold its instance token alone, and
`link.v2` 0.7 gives its face the device kind (`attach = "device"`,
`devices`).

| Before | Now | Notes |
|---|---|---|
| `acl gen --face-policy` of a policy with `attach = "device"`: refused, `bad_value` at `attach`, `unknown_field` at `devices` | planned: each device a listed owner on every face, keyed in the enrollment by its address; `zk` carved into `zk`, `zk:instance:egress` and `zk:instance:ingress`, so the device's instance token and descriptor cross on its Own grant's pairs alone; no downsampling rule for a device's stream on its own face | link.v2 §2.5, §2.6, §2.8; a device implementing `archive.v1` or a governed interface refuses the plan, `presence_required`, exit 2 |
| `acl gen --far-config`: "the far router's config, or the gateway client's session config" | on a device face it names each device, whose session runs the block | link.v2 §2.18 |
| `check face` on a device face: the carve was `zk_not_denied` | the carve passes there, and so does the whole `zk`; the carve on any other face is still `zk_not_denied` | link.v2 §2.15 |
| the plan's table: attach `client` or `south-region` | also `device <address>, …` | |

### `config` reads and drives a `config.v2` owner (#985 G3)

`config.v2` 0.1 (`spec/profiles/config/v2.md`) moves the schema into each
owner's own config contract and answers every operation with one packed
record. The `config` verbs read and drive it beside `config.v1`, under the
same exits.

| Before | Now | Notes |
|---|---|---|
| `config get\|set\|confirm\|cancel\|extend\|persist` read `config.v1` alone; a service whose descriptor lists no `config.v1` `not_listed` | a service whose descriptor's `profiles` lists `config.v2` is read through its config interface, the revision its descriptor names that uses `config.v2` (retrieved, or held by `--contracts`); the report says `"profile": "config.v2"` and carries `record` (the interface, the revision, the key, the epoch, the record as the fixtures spell it) | v2 §2.1; `not_listed` now says neither profile is listed |
| `config get`'s `status` always present | absent for `config.v2`, whose one record replaces the view and the status: `view` is the record read as the view (tokens and the instance number in decimal), `projection` not asked (`one_record`) | v2 §2.3, §5 |
| "will this value survive a restart?" from the view's `startup` | for `config.v2`, from the record's `differs` bit: `startup_differs` without the startup value | v2 §2.3 |
| an act's answer `applied`, `pending`, `view` or `status` | for `config.v2`, `record`: the record after the act as the view reads it and as it is (`record`), its payload's `size` and as-of `mark`; the act report's `request_bytes` is `CH · record` | v2 §2.9; a dry run's `record.would_be` is set |
| `config set` on a contract group: refused by the owner, `app` `restart-required` | for `config.v2`, refused here, nothing sent: its contract serves no `set` for it | v2 §2.4 |
| a refusal: no mark | `refusal.mark`, the error form's as-of mark | core §5.2 |
| `--status` on a control operation | refused for `config.v2`, exit 2: every reply is the record | v2 §2.10 |
| tokens, revisions, windows and keys as `config.v1` spells them | for `config.v2` a token is a 48-bit integer, an idempotency key a 32-bit nonce, a window at most 65,535 s: anything else refused here, exit 2 | v2 §2.6, §2.8, §2.14 |
| — | `--contracts`, `--catalog` on every `config` verb; `--iface` across a face among several `config.v2` contracts in hand; `--face-policy F --face NAME` there, the face's `reply_timeout_ms` the default `--timeout` | core §8.6, §8.1 (#988 L4) |
| `doctor`'s `config-*` and `check conform`'s config cases read `config.v1` | also each `config.v2` owner's record (`config-projection` not asked of one); `check conform <addr> <config iface>` probes it, the undeclared group and the wildcard not made | v2 §2.2–§2.16 |

### zk2py round 101's bugs: packed requests, CBOR forms (#609, #985)

Core 0.95 answers zk2py's round 101 (F-472 to F-479).

| Before | Now | Notes |
|---|---|---|
| `call`/`bench call` of an operation whose `request` type is packed: refused, exit 2, "which no caller writes yet" | the JSON given written as core §7.6's record, in the request form under the type's tag; its `time` fields under the `--catalog`'s epoch, else 0, assumed: the report's `request_epoch_assumed` and a note say so (`bench call` on stderr) | F-477; an epoch the catalogs refuse refuses a request holding a `time` field, exit 2 |
| `serve --reply` of a packed `response` type: refused | written as its record, under the catalog's epoch (0 without one) | its `time` fields as the mock's descriptor states |
| a CBOR operation's value, request and `app` detail shown `undecodable` ("as json: …") where another operation shares its types | read on the operation's own `encoding` | F-478; a data sample with no `Encoding` of its own reads on its own resource's too |
| a bare-wire envelope its decoding refuses: `malformed`, exit 1, never retried | the transport's: silence, exit 2, retried after for an idempotent operation (`--retries`) | F-473, core 0.95 §5.2 |

### Owners answer in the forms, callers write them (#985 C4c, for #980)

Core 0.94 adopts §7.5's forms: a caller writes its request as `CH · record`,
and an owner answers in the value and error forms, each under `zenoh/bytes`
with its as-of mark. Observer 0.24 §7.3 reads a call's forms first.

| Before | Now | Notes |
|---|---|---|
| `call`, `bench call`, `config set\|confirm\|…` and `check conform`'s calls send the request bare, under its type's `Encoding` | `CH · record` under `zenoh/bytes`: CH `0x40` and the `request` type's tag (a packed type's), then the record | core §5.1; an owner of the reference reads a bare request still (the bare wire, until C4d) |
| `serve`'s mock owner replies bare and refuses in §5.2's envelope | in the value and error forms, with its instance's as-of mark: a reply's JSON gains `mark`, a refusal's `envelope.mark` | core §5.1, §5.2 |
| `serve`'s log: the request rendered from its bytes | from the request form's record, a packed one by CH's tag; one the parse refuses undecodable, its refusal named | observer §7.3 |
| `check conform`'s fan-out probe: its request bare | in the request form | it is refused `fanout_forbidden` before any decode, as before |
| an `app` detail of a raw `error` type: base64 text | its bytes, shown as the type's rendering | core §5.2: a detail is its type's own bytes |
### A fork binding's router config is read as data (#1044, #1047)

A `link.v2` policy on `zm-1.10.2-r1`, zenoh-modem's zenoh fork, narrows
other principals over the fork's link protocols (`link.v2` §2.4), so the
router block names `unixsock-dgram`, which stock zenoh 1.10.1's loader
refuses.

| Before | Now | Notes |
|---|---|---|
| `check face`, `acl gen --check` on a fork binding's router config: exit 2, "zenoh refused the config" | read as data, in zenoh 1.10.1's shapes and the binding's link protocols: the same verdicts as through zenoh's loader | stock bindings and `link.v1` policies keep zenoh's loader. The coverage note says the file was read as data, and that whether the router's own loader accepts it is not checked; the JSON carries `"read": "data"` |
| — | a key that does not read as data, every one named at its path (an unknown field, a missing one, an empty list, a value outside zenoh's vocabulary, a key expression that is not canonical, a link protocol not the binding's), exit 2 | |
| `check face --peer-config` on a fork binding: through zenoh's loader | read as the router's config is | |
| `--face-policy` beside `--across-face`, or on `check conform` and `alarms`, refused by the linter: one sentence, or the errors | the linter's errors named, on both | #1047 |
| a watch across a face whose declaration again fails: retried, logged at debug | retried at every check, warned of once a horizon for each watch | #1047 |

### `call` and `bench call` read both wires (#985 C4b, for #980)

Core 0.92 §7.5 defines a call's value and error forms, which C4c's owners
will answer in. Until then every reader reads both, by each reply's
`Encoding` alone: under `zenoh/bytes` a form, under the envelope's three
encodings the bare wire's envelope, a value under any other its record. No
owner answers in a form yet, so nothing that read before reads differently.

| Before | Now | Notes |
|---|---|---|
| a value reply under `zenoh/bytes`: its bytes read as the record | the value form: CH and the as-of mark stripped, the record rendered as the `response` or `summary` type; one the form's parse refuses undecodable, its refusal named (`zk2c envelope refused: sample_kind`), never sniffed, and an answer all the same (exit 0) | observer §7.3, "A call's forms first" |
| — | a value form's `mark` (`{"run", "seq"}`) beside `reply`, and a replier's `marks`, one per reply then per summary; the table says `as of run 0001, seq 7` | core §5.1's as-of mark; absent on the bare wire |
| a `reply_err` under `zenoh/bytes`: the transport's | the error form, an owner's error (exit 1): its code, cause and message, its detail decoded as the `error` type on the contract's `encoding`, and the envelope's `mark`; the table adds `as of run r, seq s` | an error form may carry no message: `message` is then `""`, and the table shows the code alone |
| a router's `Timeout`: `zenoh/bytes: Timeout` | `zenoh/bytes: Timeout (no error form: sample_kind)`: still the transport's, still silence (exit 2), retried when idempotent | any `zenoh/bytes` reply error the form's parse refuses is the transport's, its refusal named; non-UTF-8 bytes are shown as `0x` and hex |
| `bench call`: refusals by the envelope's code | by the code of either wire's error; a form the parse refuses counted as the transport's | |

### The far side of a face: its timeout, its transport, declaring again (#988, L4)

Core 0.91 §8.1 has a caller across a constrained face wait at least the
face's `reply_timeout_ms`, and §8.5 (observer 0.23 §7.5) has a reader
across a face with no ARQ declare a silent subscription again. Observer
§5.2 reads the routers' lease and `wait_before_close` from their face
policy (#1011's item 3).

| Before | Now | Notes |
|---|---|---|
| — | `--face-policy FILE --face NAME` beside `--across-face` on `echo`, `rate`, `field`, `record`, `timeline`, `snapshot` and `watchdog` | a `link.v2` policy's face; a `link.v1` policy, one the linter refuses or a face it does not name is refused, exit 2 |
| `--timeout` across a face: 5 s, or the context's | the face's `reply_timeout_ms` by default; `--timeout` and a context's still stand | core §8.1 |
| a raw observer's session across a face: zenoh's 10 s lease and 4 keep-alives | the face's `[transport]`, every key at zenoh's key, as `acl gen --far-config` writes it; a key `--zenoh-config` states stands, and the interests timeout stays at least the tool's 120 s | `link.v2` §2.16: both ends run one lease. The open's deadline is 10 s past the face's `open_timeout_ms` |
| a watch whose declaration the medium lost: silent for the transport's life | where the face says `arq = false`, each selector with a horizon in the contracts in hand is undeclared and declared again after two horizons of silence, its transport up: a lost `DeclareSubscriber` heals, a lost `DeclareKeyExpr` does not (core §8.5) | `echo`, `rate`, `record` and `timeline`; `field` and `watchdog` take the timeout and transport and declare as before. The stderr note says so |
| `check conform`, `alarms`: `--lease` and `--wait-before-close` default to zenoh 1.10.1's | `--face-policy FILE`, the routers' `link.v2` policy: its `[transport]`'s lease and `wait_before_close` are the defaults; a flag still stands | observer §5.2; a `link.v1` policy is refused, exit 2. The help no longer prints `[default: …]`, and says it |

### `telemetry` reads a frame's series (#983, T2)

`telemetry.v2` 0.1 binds a frame resource's fields to metric series
(§2.16–§2.21). A contract that uses it reads every other resource as
`telemetry.v1` does, so nothing that read before reads differently.

| Before | Now | Notes |
|---|---|---|
| a frame resource: no metric resource, its frames unread | each series field of its `telemetry.series` a member of its own: the frame key and its `field`, the `mirrors` it borrows its kind and unit from a label beside it | §2.17: a series apart from the mirrored stream's, never paired with it |
| — | a record that includes the field with a value is a sample, and conforms; every other record is counted in the member's `samples.no_sample` by its reading (`held`, `absent`, `owner_error`, `beyond_range`, `unnamed`, `unknown`), never 0 | §2.18 |
| — | a counter series' pairs: the epoch the run, in band, with no presence; a reset across a run or a rewind; `decreased` only at 64 bits; a narrow counter's change outside its serial window `unobservable` with `no_rate: wrap_or_decrease`, counted in `continuity.wrap_or_decrease`, and the member could not tell | §2.19, §2.20; the table says `unobservable (wrap_or_decrease)`, never `(incomparable)` |
| — | a frame pair's `base` is `record` or `arrival`, and its `time_basis` `measured`, `scheduled` or `arrival`, a scheduled one with `jitter_ms`; a member's `rate` the same, a scheduled one with its `bound` (`low`, `high`) | §2.21: a scheduled rate is never shown as measured; the table says `(scheduled ±J ms, never a measured rate)` |
| — | a frame resource's row: `carrier: "frame"`, its `series` (field, kind, unit, semantic, mirrors, width), or invalid with its `problems` (entry and reason) | §2.16 |
| `doctor`'s `telemetry-declaration`: v1's declarations | also each frame resource's `telemetry.series`, an invalid one a warning naming each entry's reason | |
| `check conform`'s `telemetry-*` cases: v1's metric resources | also each frame resource exposed: its declaration, its series' samples, and its counter series' continuity, a frame with none `not_asked` | |

### Frames written: `gen` and `acl gen` (#981, K3)

Core 0.87 has owners write frames (§7.7), and `link.v1` 0.13 lets a frame
cross a face whole.

| Before | Now | Notes |
|---|---|---|
| `gen` on a frame resource: a plain writer, each sample a mutation no reader reads | each synthesized record goes to the runtime's frame writer, which puts a frame when it holds `records` records or a record lies past its span, and the open one at the run's end | a frame resource with a step records on it unless `--rate`, so its later records are scheduled; the plan entry's `note` says so |
| `acl gen --face-policy`: a crossing frame resource downsampled like any stream | no downsampling rule for a frame resource | `link.v1` §2.8: zenoh's timer would drop about every other frame |
| — | the plan's warnings `frame_over_interval`, `frame_over_batch`, `history_on_frame`, and `interval_over_horizon` reading a frame's interval | `link.v1` 0.13 §2.3 |

### Frames read: records and field states (#981, K2)

Core 0.83 §7.7 defines frames: one packed type's records under one
envelope and one time, a record holding every field or only those that
changed. Observer text 0.21 §7.6 says how a tool shows them. No owner
writes one yet (K3).

| Before | Now | Notes |
|---|---|---|
| a frame (core §7.5's form 5): undecodable, `zk2c envelope refused: form` | on a frame resource, `zk2c frame of packed:<type>`: its value is the reading `spec/conformance/frame/apply.json` spells (`run`, `seq`, `follows`, and each record's `seq`, `time`, `after_ms`, `jitter_ms`, `at` and `fields`, each `{state, value, delta, why}`) | `watch` through the runtime's reader of the key; `echo` through one reader per key for the window's life, so a lost frame's successors read their omitted fields `unknown`; `get` reads each reply alone, a reader's first |
| — | the table form: `run 0007, seq 13, 1 record lost before it \| #13 t=280.000 measured: dropped unknown (records lost) · queue_depth 31 ±4 (within) · …` | a scheduled record reads `scheduled ±<jitter> ms`, never as measured; `unknown` and `absent` show no value |
| — | undecodable, named: a body its layout refuses (`a zk2c frame refused by its layout, tag: …; its records, from seq 16, read as lost at the key's next frame`), a frame on a resource with no `frame` table, a record that came in no frame on a frame resource | observer §7.6. A refused frame is never applied: the next frame's gap counts its records, and its value's `refused` lists each refused frame's seq (`… 2 records lost before it (refused by its layout: the frame at seq 16)`) |
| a frame with no contract in hand | `<zk2c frame, run 0007, seq 13, 14 bytes>`, its body never sniffed; `--raw` and `--no-decode` alike | |

### `check face --catalog` reads a catalog as core §8.6 does (#988, link.v2 0.2)

`link.v2` 0.2 §2.19 reads the catalog the far side holds as core §8.6
reads one, its id §8.6's (zk2py round 96's F-449).

| Before | Now | Notes |
|---|---|---|
| `--catalog FILE`: any JSON document, its id the sha256 of its JCS bytes | a catalog §8.6 reads, its id §8.6's | a file §8.6 refuses is refused, exit 2, naming the refusal |

### `--catalog`: the deployment catalog (#980, C1c)

Core 0.79 §8.6: a deployment provisions a catalog, a file stating the
deployment epoch that §7.6's packed `time` fields count from and an index
per contract revision. It is never fetched and never served, so a tool
holds one only when it is given one. No rule changed.

| Before | Now | Notes |
|---|---|---|
| a packed record's `time` fields read under epoch 0, "(epoch 0 assumed, #980)" beside every one | `--catalog PATH`, repeatable, beside `--contracts`: through the lens (`echo`, `get`, `rate`, `field`, `snapshot`), the epoch of the catalog the owner's descriptor names, read through those given (a successor included); 0 for an owner naming none; with no descriptor in hand, the catalogs' epoch, the deployment's word. `get state` and `watch` read no descriptor, so the catalogs given state it | the note now shows only where nothing stated the epoch. An owner naming a catalog none given is or succeeds is undecodable, `unknown_catalog` named, never dated by a guess. A file that is not a catalog is refused, exit 2 |
| — | `catalog show --catalog PATH [--contracts …]`: the id, the epoch (and its RFC 3339 instant), the lineage and every entry, each `held` or `not held` with `--contracts` | a new noun; no session |
| — | `catalog check --catalog PATH [--previous PATH] [--contracts …]`: exit 1 when the document is refused (its token named), when it does not succeed `--previous` (`epoch_moved`, `reassigned`, `removed`, `lineage`), or when a revision in hand is not in it | 0 when none applies, 2 when a file cannot be read or no `--catalog` is given; `tests/cmd/catalog.trycmd` |
| `schema show` | the revision's index in each `--catalog` (`catalog <id> index <n>`, or `not listed`), `catalogs` in JSON | absent without `--catalog` |
| `doctor`: thirty-three checks | thirty-four: `catalog-missing` (warning: a running revision the catalog its descriptor names lacks, or every one given lacks where it names none; or a descriptor naming a catalog none given is or succeeds), asked only with `doctor --catalog PATH` | not asked without one |
| `gen`, `serve`: no catalog | `--catalog PATH`: the mock owner's descriptor states its id, and `gen`'s packed `time` fields count from its epoch (a synthesized time starts there where it is after 2023-11-14) | one at most, else exit 2 |

### `--across-face`: a raw observer's scope across a constrained face (#980, C1b)

Core 0.78 §8.5: a put toward a face rides the deepest key expression
declared on it for a prefix of its key, and on a constrained face only the
far side's own subscriptions declare one. Under `<ns>/zk2/**` each put
carries its key's text after `zk2`; under its exact key, a 1- or 2-byte
scope (`spec/scenarios/constrained.md` §7: 82 B a put against 45–46 B).
Observer text 0.18 §7.5 asks a tool there to subscribe by the scopes the
contracts in hand give.

| Before | Now | Notes |
|---|---|---|
| `echo`, `record` (and `record --on`), `rate`, `field`, `timeline`, `snapshot`, `watchdog` across a face: `<ns>/zk2/**`, or a selector typed | `--across-face SYSTEM/SERVICE`, repeatable: one selector per resource of the contracts in hand under each address, a concrete resource's exact key and a template's key with every parameter a wildcard (an event's ULID chunk too); never `<ns>/zk2/**` | each address taken, at the deployment's word, to implement every contract in hand (R7). The default keeps the ambient kinds, `--explicit` adds the explicit resources, `snapshot` takes state alone, and no operation is ever subscribed. One stderr line says it before the verb starts |
| a selector typed beside it | narrowed to that scope: each of the face's selectors it includes, or the selector itself where it is the narrower | one reaching none of the face's resources is refused, exit 2. `rate`'s and `field`'s reports name the scope as one `selector`, its parts joined by ` + ` |
| the lens across a face: a presence read, complete and empty, every key unresolved | no presence read: each key resolves through `--contracts` alone | as `telemetry --across-face` reads it |
| — | refused, exit 2, before any session: `--across-face` with no `--contracts`, an address with a wildcard, and under `watchdog` and `record --on` a rule that reads presence or the doctor (`instance-gone`, `doctor`, `alert-firing`) or whose selector reaches none of the face's | `tests/cmd/across-face.trycmd` |
| without `--across-face` | unchanged | |

### The readers finish core 0.73: records compared, in-band stamps kept (#976, A4)

No rule changed. What a reader shows of an enveloped sample now follows
observer §7.3 (the record is the payload) and §8.3 (an in-band stamp is
a run and a seq).

| Before | Now | Notes |
|---|---|---|
| `snapshot` rows (`.zsnap` v2): `timestamp`, `stamper` | `inband` too, `{"run": "0003", "seq": 12}`, where the reply carried an envelope; a deletion's from its `reply_del`'s attachment | additive and omitted when none; `.zsnap` stays at version 2, and a file written before reads as before |
| `snapshot diff`: two enveloped values compared by their bytes, so a re-put (a new seq) or two deployments' runs read as a value change | compared by their records; a re-put of the same record reads "re-stamped in band (run 0003, seq 4 → run 0003, seq 9), same value" | a `changed` row carries an `inband` pair when either side had one; across two namespaces a stamp that moved alone is still no change |
| `timeline`: a sample with no HLC in the `unstamped` lane, an enveloped one included | an enveloped sample in its resource's lane, its row's `inband` `{"run": "0003", "seq": 12}`, its lane's `inband` count; the `unstamped` lane holds only a sample with neither stamp | the table shows "in band run 0003, seq 12" beside the HLC, never in its place; the HLC axis is unchanged, a sample with no HLC excluded and counted, its note now "N sample(s) with no HLC are not on this axis" |

### An owner stamps in band: `--run-file`, S1 and S2 read in band (#976, A3)

Core 0.73 orders an owner's values by the run and seq of its zk2c
envelope (§4.3, §7.5), and keeps a Zenoh timestamp on §4.3's table alone.
An owner's session runs with timestamping off (§8.2).

| Before | Now | Notes |
|---|---|---|
| `gen` and `serve`'s session: timestamping on, unless `--zenoh-config` states it | off, unless `--zenoh-config` states it; on for a candidate of an interface `redundancy.v1` governs | §8.2's posture; a `history` resource's publisher numbers its samples instead (§2.5) |
| — | `gen --run-file PATH`, `serve --run-file PATH`: each instance takes its next 16-bit run from the record, made durable before it writes | without it, each instance draws a random 32-bit run; refused beside a governed interface, exit 2 |
| `get state --format json` rows: `timestamp` | `inband` too, `{"run": "0003", "seq": 12}`, and `timestamp` only where the reply carried one | additive; the table's detail line says "stamped in band: run 0003, seq 12", and `watch`'s samples carry it too, their head line "in band run 0003, seq 12" |
| `check conform`'s `state-stamp`: every mutation and reply stamped by the owner's own clock | stamped in band; on core §4.3's table, a Zenoh timestamp whose clock is `meta.zid` too | off the table, a router's Zenoh timestamp or none is not judged; `state-get` likewise |
| `doctor --deep`'s `state-stamp-foreign`: each reply judged by its Zenoh clock | a reply off the table clean on its in-band stamp; on the table judged by its Zenoh clock, a missing one a finding; a reply with no envelope a finding | |
| `why`'s answer: "stamped <time> by <clock> (…)" | "stamped in band (run r, seq s)", then the Zenoh timestamp where one rides the reply; the last-known rung alike | |

### The watch after a window: the longer of `--lease` and `--wait-before-close` (#935, F-320)

Observer text 0.6 settles §5.2 (zk2py round 85's F-320): after a window,
a tool watches the owner's instance tokens for the longer of one lease
and the routers' `wait_before_close`, plus the reply timeout. A router
that waits `wait_before_close` before it closes a transport tells the
withdrawal that late. The reference watched the lease alone.

| Before | Now | Notes |
|---|---|---|
| `check conform`'s window: the owner watched `--lease` + `--timeout` past its end | the longer of `--lease` and `--wait-before-close`, + `--timeout` | the same under zenoh's defaults (10 s and 5 s); `--lease 1` beside the default `--wait-before-close` watches 6 s, not 2 s |
| `alarms --for`: then `--lease` + `--timeout` more | the same rule, and its "listening" line names both flags | |
| a window watched too short: "short of the lease and the reply timeout (…)" | "short of the longer of the lease and wait_before_close, and the reply timeout (…)" | |

### `--explicit`: a capture that opts into `@stream` and `@state` (#924)

Core §1.3's guard keeps the explicit kinds off every wildcard, so a
`zk2/**` scope never holds a camera's frames. Reaching them took two
selectors typed by hand, under the namespace. `--explicit` spells them.

| Before | Now | Notes |
|---|---|---|
| `record` (and `record --on`), `echo`, `timeline` with no selector: `<ns>/zk2/**` alone; the explicit kinds only by typing `<ns>/zk2/*/*/*/@stream/**` and `<ns>/zk2/*/*/*/@state/**` | `--explicit` adds both beside the default, the namespace in front | a bare bool, opt-in and never the default. The three selectors are the deployment's whole data plane apart from its operations and control keys (tooling guide O5). Under `--on`, the state preamble asks `@state` too; the `@stream` selector, which has no state, is neither asked nor counted failed |
| `snapshot` with no selector: the `state` keys alone | `--explicit` adds `<ns>/zk2/*/*/*/@state/**` | `@stream` is not added: a stream answers no GET. The `.zsnap` header's `selectors` lists both GETs, and the "@state keys are excluded" note goes |
| — | `--explicit` beside a typed selector: refused, exit 2 | it widens the default, and beside a selector it would add every service's explicit traffic to the scope typed; name the kind under your own prefix instead. `timeline --from` with `--explicit` is clap's refusal, exit 2 |
| a `.zrec` of the default scope: `selectors` `["<ns>/zk2/**"]`, `excluded` all five verbatim chunks | with `--explicit`: `selectors` the three, `excluded` `@op`, `@zk`, `@adv` | the header's shape is unchanged, version 3 |
| the line before a capture, an echo or a timeline, and the coverage note of a capture's and a timeline's report: the verbatim chunks excluded | also those a selector names: "@stream, @state named by a selector; @op, @zk, @adv excluded: …" | `timeline`'s stderr line takes `record`'s and `echo`'s form, " — … excluded: …", not "(… excluded: …)" |
| `rate`, `field` | unchanged | one selector each, and their reports carry one `selector`; name an explicit kind to watch it (`rate '<ns>/zk2/*/*/*/@stream/**'`) |

### `arbitration.v1` in the tools: `arbitration` and the doctor (#909, BC)

`arbitration.v1` (`spec/profiles/arbitration/v1.md`) lets a consumer bound
to several commanders of one stream follow one at a time, in the binding's
order; §5's three questions of one consumer's role become surfaces.

| Before | Now | Notes |
|---|---|---|
| — | `zenctl arbitration [SYSTEM/SERVICE] [--role R] [--for SECS] [--lease SECS] [--wait-before-close SECS] [--contracts PATH]`: each consumer's role carrying `arbitration.policy`, read from its descriptor and the contract `declared_by` names, over every revision of the required interface in hand; "is its declaration valid?", "which provider does the tool's view select?" (always labelled the tool's own view) and "does the binding leave a priority to an order nobody chose?", in the profile's tokens; the view the profile's arbiter over the tool's own subscriptions, watch session and clock for `--for` (2 s; 0 listens not at all); with `--role` and no consumer, each contract in hand declaring it read with no descriptor (F-272) | exit 1 an invalid declaration, the view in the dead-man, or a wildcard or shadowed entry (a warning); 0 every question asked on its other pole (`unbound` informative); 2 no verdict |
| `doctor`: thirty-two checks | thirty-three: `arbitration-declaration` (error: a running consumer's arbitrated role whose declaration is invalid; warning: a wildcard or shadowed entry in its binding) | read from the descriptors and the contracts they name; no view |

### `timing.v1` in the tools: `timing`, the doctor, two conform cases (#908, MC)

`timing.v1` (`spec/profiles/timing/v1.md`) says how often an owner
publishes a stream, how long a reader waits before it reports a member
missed, and how old a sample may arrive; §5's three questions of a member
over a window become surfaces.

| Before | Now | Notes |
|---|---|---|
| — | `zenctl timing [SELECTOR] [--for SECS] [--clock-bound MS] [--across-face] [--owner-zid ZID]… [--settle SECS] [--lease SECS] [--wait-before-close SECS] [--contracts PATH]`: every timed stream's members over one window, "did it meet its deadline?", "did its owner keep its period?" and "did a sample arrive expired?", in the profile's tokens, rolled up per resource and per run by each question's finding; the window starts once presence and every descriptor stand (F-263), stderr's `listening` line saying what it stood on | exit 1 a deadline missed with the owner present and nothing lost, a period not kept likewise, or a sample expired; 0 every question asked answered on its other pole; 2 no verdict (a lifespan without `--clock-bound`, `no_bound`, among them) |
| `doctor`: thirty-one checks | thirty-two: `timing-declaration` (warning: an invalid timing value, a deadline below its period, or timing keys on a state, an event, an operation or a requirement) | read from the contracts the descriptors name; no window |
| `check conform`: twenty-nine cases | thirty-one: `timing-period` and `timing-deadline` (per exposed timed stream, read over the window by the profile's reader, each arrival in its subscriber's callback, the owner present throughout and nothing lost), rolled up over the resource's members | `--skip` takes each; both skipped, the reader sends nothing |

### The admin read grants the tools' reads alone (#894, WL)

| Before | Now | Notes |
|---|---|---|
| `acl gen` under `deny`: a tool enrolled with `admin = true` held `query` (ingress) and `reply` (egress) on `@/*/router` and `@/*/router/**` (`admin-read-in`, `admin-read-out`) | on `@/*/router`, `@/*/router/status/plugins/storage_manager/storages/**` and `@/*/*`, the three selectors the tools read; `acl gen --check` reports a block generated before as differing on those two rules | `@/*/router/**` admitted a GET of a router's declaration records, which zenoh 1.10.1 answers under its routing tables' read lock, so one GET with a tool's credentials beside another client's declaration could freeze the router (#890). zenoh admits a query by inclusion, so the router now refuses such a GET at its ingress, complete and empty. `zenctl get '@/*/router/**'` with a tool's credentials reads nothing of a router through such a block; spec §11.1, §11.2, 0.50 |
| `admin graph` under a generated `deny` block: `@/*/*` refused, no node answered | answered | no `@/*/router…` key includes `@/*/*`; the doctor, `check conform`, `storage list` and `storage gen --check` read as before |

### The storages read reaches no declaration record (#890, WJ)

| Before | Now | Notes |
|---|---|---|
| `storage list` (and `--watch`), `storage gen --check`, the doctor's `storage-on-state`, `admin-unreachable` and `router-version-skew` read the storages from `@/*/router/**/storage_manager/storages/**` | from `@/*/router/status/plugins/storage_manager/storages/**`; a `--check` report's `asked` says so | the old `**` intersected the routers' declaration records (`@/<zid>/router/{subscriber,queryable,…}/**`), which zenoh 1.10.1 answers under its routing tables' read lock: beside a queryable ending in `**`, an owner's `…/state/**` among them, a declaration from another client could freeze the router (`docs/zk2/upstream/adminspace-reply-under-tables-read-lock.md`); every 1.x storage manager answers under `status/plugins/`; spec §4.2 |
| `get --help`: "`@/**` for the zenoh admin space" | "`@/*/router` for a router's admin document", and a selector reaching a router's declaration records (`@/**`, `@/*/router/subscriber/**`, …) named as one that can freeze a zenoh 1.10.1 router | `get` still asks what it is given: a user's own read (spec §4.2) |

### A reopen beside a large population, and the interests timeout named (#882, WF)

| Before | Now | Notes |
|---|---|---|
| `watchdog` / `record --on` with `instance-gone` beside 10,000 tokens: after its link was cut and healed, unobservable for good (each wake of the loop dropped the presence re-read in flight and asked another; 450 reads asked in 120 s, none folded) | ok again once the watch session's round trip stands and one read is complete: 4.4–4.5 s after the reopen in a release build | the re-read runs on a task of its own; core §8.1, 0.44, F-239 |
| a presence read possibly incomplete for its time: "ran to its timeout … raise --timeout to ask again" | "ran to its timeout or to its session's interests timeout (routing/interests/timeout) … raise --timeout, and the interests timeout above it, to ask again"; a read whose report keeps it says which | round 68; `service list`, `service show`, `iface`, `namespace list`, `graph`, the doctor, `health`, `alarms`, `telemetry`, `desired`, `config`, `timeline` |

### `redundancy` after review, and round 60 (#841, RD)

| Before | Now | Notes |
|---|---|---|
| `check conform --skip`: every case skipped still called each idempotent operation | a skipped case sends nothing: an operation is called only when `operation` is asked, its fan-out probed only when `fanout-refused` is, a standby probed only when `redundancy-standby` is | F-222 |
| `check conform`'s `redundancy-standby`: a probe guarded by the revision under test | by every revision of the interface in hand, `--contracts`' among them; a template-less operation's `<name>$*` is never asked where it would reach an operation whose fan-out is allowed, and the case says so | `redundancy.v1` 0.4, F-221 |
| `gen` on a governed contract: its members declared on a 100 ms poll of its role | on the election's own watch, each member once per incumbency, a failed declaration made again | |

### `desired` on desired.v1 text 0.8: a requirement unread (#840, DG)

| Before | Now | Notes |
|---|---|---|
| `desired`: a role whose declaring contract the descriptor names, neither retrieved nor held, read as naming every resource: on an author with two desired resources, `binding_invalid: ["two_documents"]` | its requirement is unread: no binding problem, no slice, **unobservable**, `no_report`, and the row's `requirement_unread` names the declaring contract | §2.17, text 0.8, F-225. An author's revision in hand declaring no desired resource at all still makes the role `not_a_target` |
| `check conform`'s `desired-binding` on such a role: failed, `two_documents` | unobservable: what the requirement names is not known | |

### `desired` on desired.v1 text 0.6: a role on no desired resource, two documents, two reports that differ (#840, DF)

| Before | Now | Notes |
|---|---|---|
| `desired`: a role whose author's revision in hand, named or held, declares no desired resource the requirement names could be read from the target's requirement alone, `unobservable` `no_report` | **not asked**, `not_a_target`, the row's `listing` `not_listed`, across a face too | §2.17, text 0.6, F-217: the target-alone slice is only for a role with no revision of its interface in hand |
| a requirement naming two desired resources of the author's declaration: the slice of whichever came first | an invalid binding, `binding_invalid: ["two_documents"]`, no slice: **unobservable**, `no_report` | §2.1, §2.3, F-218. From the target alone every template stays a candidate, the report's key choosing |
| two readable reports, of two report resources, that claim the slice and differ: no `report` in the row | `report.unreadable` `two_differ: …`, `report.key` the first's and `report.differing` the others' keys | §2.10, text 0.5, F-212; the answers were `report_invalid` already |
| `desired --help` in text 0.4's words | 0.5's and 0.6's: every template under either kind token from the target alone, a version dated at its slice GET's answer, `not_a_target`, `two_documents` | F-219 |

### `redundancy.v1` in the tools: `redundancy`, the doctor, two conform cases, `gen` and `serve` elect (#841, RC)

`redundancy.v1` (`spec/profiles/redundancy/v1.md`) lets several instances
of one service run, one serving a governed interface and the others
standing by; §5's four questions of an address become surfaces.

| Before | Now | Notes |
|---|---|---|
| — | `zenctl redundancy [SYSTEM/SERVICE] [--iface IFACE] [--grace SECS] [--across-face] [--contracts PATH]`: every governed interface's "served by exactly one incumbent?", "a vacancy?", "how many stand by?" and, of each instance, "a standby or a twin?", in the profile's tokens, from two reads of `@zk/**` a grace apart (2 s) on a session with no liveliness subscriber | exit 1 a split, a twin or a lasting vacancy; 0 one incumbent each, every instance the incumbent, a standby or no candidate; 2 no verdict (`vacant`, a takeover due, among them). `--across-face` (with an address and `--iface`): unobservable on the deployment's word |
| `doctor`: thirty checks | thirty-one: `redundancy-vacancy` (warning: a governed interface with candidates and no incumbent in two complete reads) | |
| `doctor`'s `split-brain`: core §6's exposure rule everywhere | on a governed interface, `redundancy.v1`'s first question: two or more holders in both reads are the finding whatever their marks, once | an interface not governed as before |
| `doctor`'s `token-missing`: a standby's listing read as an exposed interface | a standby exposes nothing and is never found; a holder marked standby is named so (`marked_holding`) | |
| `doctor`'s `hostid-duplicate`: every instance on a minted system counted | a recognised standby (`hostid.v1` 0.6, 0.7) not counted, named in the clean answer; one whose standby question is unobservable leaves the check unjudged | |
| `check conform`: twenty-seven cases | twenty-nine: `redundancy-declaration` (a running instance of an invalid or tokenless declaration) and `redundancy-standby` (a GET over each fan-out-forbidden operation's and each state's wildcard, every reply attributed by replier zid: a standby's session answering is the violation) | `--skip` takes each |
| `gen`, `serve` on a governed contract: refused at start | a candidate: a reader and a watch session of its own, serving once elected and standing by otherwise; `gen`'s report says each interface's `roles` and counts `standing_by` writes apart, never as failures | the address guard unchanged: beside a live instance, `--i-know` |

### `desired` after review: reads at once, a report's own interface (#840, DE)

| Before | Now | Notes |
|---|---|---|
| `desired`, the doctor's `desired-*` and `check conform`'s `desired-*`: one reading made its reads one after another, about one `--timeout` per silent target or role | each step's reads at once, at most 64 in flight: the authors' presence, the targets' reports beside the archives' presence, then every slice and every archive | a `--for` window and the doctor's run no longer stretch with the deployment |
| `--for` with `--clocks-synced`: a version aged against the reading's end | against the time its slice's GET was answered, never later | still conservative |
| `check conform`'s `desired-report`: a report under another interface of the service could cover a role | only the interface's own reports cover its roles; a pass names each role and its report, or the roles that owe none | |

### `desired.v1` in the tools: `desired`, three doctor checks, three conform cases (#840, DD)

`desired.v1` (`spec/profiles/desired/v1.md`) lets a service say what
another should be doing; §5's four questions of a target become surfaces: a
verdict verb at the root beside `health`, `alarms` and `telemetry`, three
doctor checks and three `check conform` cases.

| Before | Now | Notes |
|---|---|---|
| — | `zenctl desired [SYSTEM/SERVICE] [--role R] [--for SECS] [--clocks-synced] [--contracts PATH]`: each target's roles on desired resources with "has it converged on its author's current document?", "is its last act refused or failed?", "is what it acted on last-known?" and "is a document in force?", in the profile's tokens | exit 1 a refused or failed act, or a target "not yet" on one version of its author's for the whole `--for` window (read again every 500 ms; with `--clocks-synced`, by the version's age at once); 0 every role asked converged, none refused; 2 no verdict. An absent author's slice is read from the archives, shown last-known and never current |
| `doctor`: twenty-seven checks | thirty: `desired-refused` (warning: a target whose last act was refused or failed), `desired-behind` (warning: a target not yet on a version its author stamped more than `--desired-behind`, 60 s, ago) and `desired-last-known` (info: a target running an archive's document) | `desired-behind` only with `--clocks-synced`, else unobservable for a target not yet converged: one reading never finds one behind |
| `check conform`: twenty-four cases | twenty-seven: `desired-report` and `desired-binding` of a target, `desired-author` of an author | asked when the claimed revision declares a role, a report resource or a desired resource; `--skip` takes each |

### Presence reads where they can be complete (#830, #839, PS)

A liveliness GET from a session that holds a liveliness subscriber, history
or not, can complete without a token that is live (zenoh 1.10.1 and main,
`docs/zk2/upstream/liveliness-get-misses-beside-liveliness-subscriber.md`).
Core 0.37 says what a complete presence read is, and the verbs that follow
presence live now hold their subscribers on a session of their own.

| Before | Now | Notes |
|---|---|---|
| `watchdog` and `record --on`: `instance-gone`'s monitor, and `alert-firing`'s owners' instance tokens, on the deployment's session, beside its presence reads | on a **watch session** of their own in the namespace, opened only when such a rule is given | one more session, with its router-side declarations; every read stays on the deployment's session, which holds no liveliness subscriber |
| `alarms --for`, `telemetry` and `check conform`: their liveliness subscription on the session they read through | on a watch session of its own (`alarms` only with a window, `telemetry` not across a face, `check conform` always) | the reads are unchanged |
| `instance-gone`: firing on an owner's token heard withdrawn, under a complete seed | firing once the read the withdrawal owes, made 0.1 s later, shows no instance token (core §8.1, 0.37) | a router's restart, or the tool's own link dropping, pages nobody; a crash is said one read's round trip later. The firing transition's evidence is the re-read's ("found by a re-read") |
| a presence read through a session cut off from every router and peer: answered complete and empty, every owner absent | not made; the read is the verb's "not asked", with why, and a run that needed it is no verdict: exit 2 | `service list`, `doctor` and the other readers alike; a watch session never makes a presence read either |

### `telemetry`'s line says what proved its window (#819, TH)

zk2py round 50 confirmed TG's fix (20 of 20 samples put on the line
heard at each opening), and found the line silent when a round trip did
prove the window (F-160): a proven opening showed only by the absence of
`--settle`.

| Before | Now | Notes |
|---|---|---|
| a proven opening added nothing to the "listening" line | "; each of the N owner instance(s) in scope answered its descriptor GET after the subscriptions, so they hold them", or across a face "; across the face the owner answered A of N S4 GET(s) of a state metric resource in scope after the subscriptions, so it holds them" | the other openings' words are unchanged |

### `telemetry` across a face: the window opens on a round trip (#819, TG)

zk2py round 49 found the "listening" line no signal across a face
(F-159): with no presence seed, nothing made a round trip after the
subscriptions, and a sample put the moment the line appeared was lost (2
of 15 tries in its runs; 47 of 48 in this repository's loopback face).

| Before | Now | Notes |
|---|---|---|
| `telemetry --across-face`: the line printed once the subscriptions were declared, then S4's GET | S4's GETs of the state metric resources in scope first, all at once, answered by the owner after the subscriptions, then the line | the GET is the round trip that proves the far side holds them, when the owner replied: a final with no reply proves nothing, and a silent or failed GET is named in the line; 0 of 192 samples put on the line lost |
| — | `telemetry --settle SECS` (default 0.25): across a face with no state metric resource in scope, the wait before the window opens | a margin, never proof, and the line says so; set it to the link's round trip, 0 to open at once. A stream has no queryable, and presence and descriptors do not cross, so nothing else could answer |
| `health --across-face`: the line printed once the subscription was declared | once the first reading's GET was answered after it; a GET that ran to its timeout, drew no reply or could not be made proves nothing, and the line says which | `alarms --across-face` already made its GET before the line |
| `telemetry` with no face: the line once presence was seeded | once each owner instance in scope has also answered its descriptor GET, made after the seed | the seed proves the router holds the subscriptions, not the owner: under load 11 of 400 samples put on the line were lost, each with the owner's writer unmatched; now 0 of 800. An owner that does not answer within `--timeout` is named in the line, and so is a seed that found no owner, or did not stand, when nothing was asked. `alarms` and `health` already read descriptors after their subscriptions |

### `telemetry` after zk2py round 48: a sample that could not be read (#819, TF)

zk2py read `telemetry.v1` 0.4 cold and through as a whole (round 48),
the tool agreeing with its reader on every member. Its F-157 asked whether
an unreadable sample is a question answered; text 0.5 says it is not.

| Before | Now | Notes |
|---|---|---|
| `telemetry` over a gauge's conforming sample beside an undecodable one: exit 0 | exit 2: a sample that could not be read leaves "did every sample conform?" unanswered (`telemetry.v1` §5, 0.5) | the reason names the first such member's key; a finding still gives 1 |
| a member under an invalid declaration beside conforming ones: exit 0, its continuity `not_asked` | exit 2, its continuity `unobservable`: no question of its members is answered (§2.2) | the reason names the resource and its declaration's reasons; the declaration's own `invalid` stays a warning |
| `check conform`'s `telemetry-sample`: passes with "N could not be read" when some sample conformed | unobservable: "N of its M sample(s) could not be read … so whether every sample conforms could not be told" | never a pass beside an undecodable sample; a sample that does not conform is still the violation |
| the doctor's `telemetry-sample` (`--deep`): an undecodable reply unobservable, a reply under an invalid declaration skipped | both unobservable, each named | the invalid declaration's warning stays `telemetry-declaration`'s |

### `telemetry` after zk2py round 47: a counter with no pair, the listening line, the document (#819, TE)

zk2py read `telemetry.v1` 0.3 cold with `zenctl telemetry` judging beside
its reader, and found four things (F-152 to F-155). The text moved to 0.4
for the first; the rest are the tool's.

| Before | Now | Notes |
|---|---|---|
| `telemetry` over one conforming sample of a counter: exit 0, "0 pair(s), none decreased" | exit 2: a counter or histogram read that formed no pair, or only pairs whose epoch was assumed, could not tell (`telemetry.v1` §5, 0.4) | asked of each counter or histogram, so another member's established pair answers nothing of it; a finding still gives 1. `scenarios.md` §8 across a face now exits 2: every pair of `drops` is assumed |
| `telemetry`'s exit 2: "every counter's pair assumed" | "a counter or histogram that could not tell (no pair formed, or every counter's or histogram's pair assumed …)" | the help now says what the tool already did of histograms (F-153) |
| `check conform`'s `telemetry-continuity`: passes when the resource's pairs, summed, had an established one | passes only when every counter or histogram member heard formed a pair whose epoch was established | never on zero pairs, as before |
| the "listening" line (`telemetry`, `alarms`, `health`) printed before the reads, and the window counted from before the subscriptions | printed once the subscriptions are declared and presence is seeded (alarms: the first presence read and GET; health: the presence read), and `--for` counts from then | a sample put once the line is read is inside the window (F-154); each `--for` help says when the window opens |
| `telemetry --format json`: no field described | the help names every field of the document and its rows, the judgement's `answer` tokens, and a pair's `base`, `via` and `presence` | F-155 |
| a member row: `continuity` counts, `pairs` silently the latest 16 | `continuity.answer` and `reason` (the member's own answer, in the judgement's tokens), and `continuity.pairs_listed` beside `continuity.pairs`; `totals.unanswered` | a list is a tail when `pairs_listed` < `pairs`; the table says "the latest N of its M pair(s)" and marks a member that could not tell `?` |

### `telemetry.v1` in the tools: `telemetry`, two doctor checks, three conform cases (#819, TC)

`telemetry.v1` (`spec/profiles/telemetry/v1.md`) says what a metric is, so
v1's `kind-mismatch` (RFC 13 §3), dark since FJ, comes back as the profile's
§5: a verdict verb at the root beside `health` and `alarms`, two doctor
checks, three `check conform` cases, and the profile's reading of every
metric sample wherever a payload is checked.

| Before | Now | Notes |
|---|---|---|
| — | `zenctl telemetry [SELECTOR] [--for SECS] [--across-face] [--contracts PATH]`: every metric resource in scope with its declaration, each member's kind and unit, its samples counted by conformance with their reasons, each pair's continuity with how its epoch was had, and a counter's latest rate | exit 1 a sample that does not conform or a decrease within an established epoch, 0 every question asked answered without one, 2 no verdict: no metric resource in scope, no sample, every counter's pair assumed. `--for` defaults to 10 s. No `--clocks-synced`: no time base compares two clocks |
| `doctor`: twenty-five checks | twenty-seven: `telemetry-declaration` (warning: a metric resource whose declaration is invalid) and `telemetry-sample` (error, `--deep`: a state metric member's GET reply that does not conform) | `telemetry-sample` reads the replies `state-stamp-foreign` already GETs; streams are `telemetry`'s and `check conform`'s |
| `check conform`: twenty-one cases | twenty-four: `telemetry-declaration`, `telemetry-sample` and `telemetry-continuity`, per metric resource of the interface | the last two read by the same reader as `telemetry`, over the suite's window; `--skip` takes each |
| a Point whose tag or unit disagrees with its declaration, a counter out of range, a histogram over other bounds: `valid` when the JSON Schema admits it | `invalid`, each reason named after the schema's (`telemetry.v1 §2.6 tag_disagrees: …`) | in `watch`, `echo`, `check expect --valid-payload`, `check schema`, `check conform`'s `payload-type`, the `invalid-payload` rule. A bare counter's Epoch attachment is read where the sample carries one |
| `gen`, `serve`: a session with timestamping off, so a resource declaring `history` could not start (#825) | the owner posture: timestamping on, as a real owner's | see the fleet's session postures |

### `alarms.v1` in the tools: `alarms`, `alert-firing`, two doctor checks (#800, AC)

`alarms.v1` (`spec/profiles/alarms/v1.md`) gives zk2 the alert plane v1's
`alert-firing` read, so the rule comes back on it, and §5's questions become
surfaces: a verdict verb at the root beside `health`, two doctor checks
about an owner, and two `check conform` cases.

| Before | Now | Notes |
|---|---|---|
| `watchdog --rule 'alert-firing …'`, `record --on 'alert-firing …'`: refused, exit 2, "the rule is dark (#613)" | `alert-firing <SEL> [info\|warning\|critical]`, floor `warning` by default, as v1 spelled it: firing while an alarm fires at or above the floor under the selector, ok only when every owner in scope is known whole and none does, unobservable otherwise — never ok | `<SEL>` is base-relative (`zk2/…`), read in `--namespace`, and must reach an alarm key: v1's `v1/*/state/*/alert/*` is refused. The rule's transition spells the floor (`alert-firing zk2/** warning`). Read by a subscription seeded by S4's GET, re-read each tick; a loss holds it unobservable until a GET heals it. `--clocks-synced` ages a reply's stamp |
| — | `zenctl alarms [SELECTOR] [--at-least SEV] [--for SECS] [--clocks-synced]`: every alarm the selector reaches with "is it firing?", "is it past its horizon?", "does its key re-derive?", each owner known whole or not, and "is anything firing at or above `--at-least`?" | exit 1 an alarm firing at or above the floor, 0 none with every owner asked known whole, 2 no verdict — a presence read possibly incomplete among them, `scope_incomplete` (text 0.5). An owner whose GET drew nothing is known whole only by `--for` longer than 900 s; an absent owner an archive names is in scope, not asked, its alarms last-known |
| `doctor`: twenty-three checks | twenty-five: `alarm-key` (error: a key that does not re-derive from its document; warning: one that does only through the sanitizing step) and `alarm-stale` (warning: a present owner's firing alarm unconfirmed beyond 900 s) | `alarm-stale` only with `--clocks-synced`, else unobservable; the scope gains no half: what the checks read is in their verdicts |
| `check conform`: nineteen cases | twenty-one: `alarm-key` and `alarm-document` (§2.4's owner MUSTs), read when the descriptor lists `alarms.v1` | an empty GET is no verdict |

### A universal claim reads the window whole (#801)

`check expect --valid-payload` and `--qos declared` ended the window at the
first `--at-least` samples when no rate bound was set (early success), so
"every payload conforms" vouched for one payload: #781 measured a 10 ms
window with an intruder's invalid samples never read. The maintainer
decided #781's question: a universal claim holds the window open.

| Before | Now | Notes |
|---|---|---|
| `--valid-payload`, `--qos declared`: the window closed once `--at-least` samples conformed (`ended_early: true`) | the window runs its whole `--for`; `ended_early` is `false` and `window_s` is the window asked for | `--at-least` and `--present` alone are existential and still end it early. A rate bound and `--absent` already read it whole. A script that relied on a fast met answer gets it after `--for` |
| a met `--valid-payload` or `--qos declared` with `dropped > 0` was met (exit 0) | impaired, exit 2: "sample(s) dropped while the claim needs completeness (O6)" | a dropped sample may be the one that broke the claim, as `--absent`'s and `--rate-max`'s already were |

### A principal bound by a user name and a CN both is refused everywhere (#788)

zenoh matches one value of each property a subject names, so a subject
naming a user name and a CN matches only a session presenting both (measured
over mTLS in `link.v1`'s scenarios §11). Under `allow`, a session presenting
one of them matched no subject and was allowed everything: a principal
enrolled with both was weaker than one enrolled with either. Core 0.33 §11.1
makes the generator refuse it.

| Before | Now | Notes |
|---|---|---|
| `acl gen` without `--face-policy` planned a principal enrolled with a `user` and a `cn` as one subject naming both; with a face it was a refused row (exit 1) | the enrollment is refused before any plan, with or without `--face-policy`: `Error: --enrollment: principal "…" is bound by a user name and a CN both`, exit 2, every such principal named | the input is refused, not the row: a plan printed around that principal would leave it unrestricted under `allow`. Bind each principal by `user` or by `cn`. A principal bound by a zid, or running a service the file does not declare, is still a refused row (exit 1) |

### A block not enabled, and two faces of one far principal: `link.v1` 0.7 (#769, LH)

zk2py's round 36 found two gaps (F-124, F-125). A router config whose
`access_control.enabled` is false, or absent (zenoh's default), enforces
none of its rules, and `check face` said so only through its comparison
with the plan. Two faces naming one far principal each carry both faces'
denies, since no zenoh rule is limited to a link protocol, and nothing
said so.

| Before | Now | Notes |
|---|---|---|
| `check face`: a block not enabled was the comparison's `disabled` alone | also `block_disabled [face …] enabled`, from `link.v1` §2.15's own checks, beside every other finding | read through zenoh's loader, so an absent `enabled` is false. Under either posture every session over the face then gets everything, and writes an owner's keys (`link.v1` scenarios §12) |
| `acl gen --face-policy`: two faces with one `far` were planned silently | the same block, the union of both plans' denies in the far principal's policy, and a `face_policy` warning, `far_of_two_faces at <far>` (`link.v1` §2.1, §2.4) | it refuses nothing: the union fails closed. Over a face that exposes, beside one that exposes none, nothing is pushed across (scenarios §13). Name a far principal per face to keep each face's plan its own |

### One kind of name per subject: `link.v1` 0.5 (#769, LE)

zk2py's round 33 found that `narrowed_too_far` credited a name to a
subject naming it beside a name of the other kind, or as the other kind,
which zenoh matches only for a session presenting both (F-121): `local`
narrowed off `tcp` matched no subject over TCP, its puts reached the near
side, and `check face` said nothing. The reference found the same hole in
the far principal's subject, where every session over the face wrote an
owner's keys. `link.v1` 0.5 reads a subject's two lists apart.

| Before | Now | Notes |
|---|---|---|
| the far principal's subject named it alone in one list, whatever the other named | it names it alone in one list and nothing in the other; a subject naming a user name and a CN both is `near_subject_on_face` on the face, and gives the far principal no policy | under 0.4, `ground` as a user name beside `radio-a` as a CN, in `radio-a`'s policy, let a face subject ride that policy: G and X over the face wrote `radio-a`'s keys, and only `zk_not_denied` was reported, by accident |
| `narrowed_too_far` credited a name to any subject naming it | a user name is answered by subjects naming user names and no CN, a CN by those naming CNs and no user name, or by a subject bound to nobody; still one finding per name | F-121's (i) and (ii), and a subject naming `local` as both, which a session presenting one of the two does not match (measured over mTLS) |
| `acl gen --face-policy` wrote a principal enrolled with a `user` and a `cn` as one subject naming both, and placed a face's far principal by its enrollment `id` too | on a router with a face, such a principal is refused, and the far principal is placed by its user name or CN alone | the first block failed 0.5's checks, the second already failed 0.4's. Without `--face-policy` a principal with both is planned as before |

### What the subject checks let through: `link.v1` 0.4 (#769, LD)

zk2py's round 32 found three blocks `check face` passed that `link.v1`
§2.4 forbids, each measured on a router (F-120): a subject bound to the far
principal and a near one, a face subject that also names a near link
protocol, and under `allow` the far principal narrowed to its face. The
reference found two more: a face subject in a near principal's policy, and
one in no policy. `link.v1` 0.4 reports all five; `acl gen` already writes
none of them, and is unchanged.

| Before | Now | Notes |
|---|---|---|
| `near_subject_on_face` exempted a subject that named the far principal among others | it reports any subject on the face bound to another principal, whatever else it names; the far principal's subject names it alone, as its user names or its CNs | (a): `local`'s credentials over the face matched a subject bound to `ground` and `local` |
| — | `face_subject_beyond_face`: a subject bound by no identity on the face that selects a link protocol outside it, or every one | (b): `radio-a` over TCP read `lab/radio-b`'s stream with `ground`'s grants |
| — | `face_subject_misplaced`: a subject bound by no identity on the face not listed in exactly the far principal's policies; `check face` reads each policy's subject list | a face subject in a near principal's policy, in none, or in a policy of its own (scenarios §7, step 5, which the comparison alone named before) |
| — | `narrowed_too_far`, under `allow`, with no face (`face -` in the table): a user name or CN whose session over a link protocol it is not kept off matches no subject | (c), and a near principal narrowed the same way: allowed everything there, writes included |
| a finding's note always said `[face …]` | a finding with no face says none | `narrowed_too_far [face -] ground` would have read as a face named `-` |

### A near credential on the face, and two revisions: `link.v1` 0.3 (#769, LC)

zk2py's round 31 found that a near principal's subject, bound by its user
name alone, matched that principal's credentials over the face, which then
carried its grants across (F-118), and that two minors of one interface
disagreeing on a resource's exposure had no rule (F-119). `link.v1` 0.3
answers both, and `acl gen --face-policy` writes it.

| Before | Now | Notes |
|---|---|---|
| every subject bound by its user name or CN alone | each principal's subject also `link_protocols: [...]`, the closed list outside every face whose far principal it is not (`radio-a`, `local`, … on the radio's `unixsock-stream` face: `tcp`, `udp`, `tls`, `quic`, `serial`, `unixpipe`, `vsock`, `ws`); a principal left with none is refused (`link.v1` §2.4) | under `deny`, `local`'s credentials over the face match no subject and get nothing. The far principal's subject is narrowed off the other faces only. The JSON's subjects carry `link_protocols`; the table's "bound by" says `over …` |
| — | under `--default-permission allow`, a subject `face:<face>` per face, selected by its link protocols alone, listed in the far principal's policy beside its own subject | under `allow` a session matching no subject is allowed everything, so a narrowed credential over the face would be; through the face's subject it gets what the far principal gets. A policy of its own holding the face's denies alone would undo the far principal's own denies (measured, `link.v1` scenarios §7) |
| several revisions of a listed interface read silently, fail-closed | read the same way by the model (`link.v1` §2.3), and each resource they disagree on reported: `exposure_disagrees`, a plan warning on a face that exposes, in the notes | a resource crosses only where every revision given that declares it marks it `link`; a horizon counts only where every one gives one, the least of them |
| `check face`: `zk_not_denied`, `wildcard_downsampling`, `intersecting_downsampling` | and `near_subject_on_face` (a subject bound to another principal, not kept off the face's link protocols) and, under `allow`, `face_subject_missing` (a face link protocol no identity-free subject selects), errors | `link.v1` §2.15. The comparison now compares a subject's `link_protocols` too (`subject_differs`) |

### Constrained faces from a face policy: `link.v1` (#769, LB)

`acl gen` guarded one face with four flags and two denies, `@zk` and
`@stream`, and said "downsampling is not modelled here". `link.v1` (text
0.2) puts a face in a file the deployment versions, the **face policy**,
and the engine compiles its plan (`zenkey_model::link`): every push the
contracts do not expose denied, the exposed streams downsampled one rule
per key, the attachment, the window floors and the liveness evidence.
`check face` judges a router's config file against it. Both open no
session.

| Before | Now | Notes |
|---|---|---|
| `acl gen … --face constrained --attach client\|south-region --far <P> [--region <R>]` | `acl gen … --face-policy <FILE>` | The four flags are refused by name, exit 2, naming `--face-policy`. A policy states the far principal (`far`), the attachment (`attach`, `region`), the link protocols the face is (`select.link_protocols`), what crosses (`expose`), the rate (`interval_s`), the outage, the batch and the link rate (`link.v1` §2.1); `examples/zk2/link/radio.face.toml` and `examples/zk2/acl/walkthrough.face.toml` are two. A policy its linter refuses is exit 2 with every finding, `router_attach` (router to router) among them, with why |
| the far principal's `face-presence:<far>` (`@zk`, all nine messages) and `face-stream:<far>` (`@stream`, all nine) | `face:<face>:<id>` for every deny of the face's plan, in the far principal's policy only: `zk`, `adv` (`zk2/**/@adv/**`) and `admin` (`@/**`, never namespaced), all nine messages; then the exposure denies (`put`, `delete`, `declare_subscriber`), wholesale per kind token (`stream`, `@stream`, `state`, `@state`, `events`) or per interface, carved around what crosses (`link.v1` §2.6, §2.7) | Grant kinds `face_presence` (the `zk` deny), `face_adv`, `face_admin` and `face_exposure`; `face_stream` is gone, its `@stream` deny now one of the exposure denies. A contract that uses no `link.v1` exposes nothing, so every push across the face is denied: the walkthrough's ground crosses as GETs and calls, by grant |
| the far principal lost its presence and contract grants | it loses its presence, history and admin-space grants too | the face's `zk`, `adv` and `admin` denies would cut them anyway (deny is evaluated first within a policy); a far principal that reads with history draws a `history_across_face` warning |
| `face-declarations:<far>` over the far side's own GET and call selectors | also over every queryable they reach, as its owner declares it: the owner's `<iface>/state/**` and `@state/**` (S2), an operation's template pattern, an archive's `@state` forms | core §8.5, 0.30 (zk2py's F-117, confirmed live): a declaration is checked by inclusion against the queryable's own key, so a grant over `…/state/peers/*` sent no `…/state/**` and the far router routed no state GET |
| — | `downsampling: [...]` beside `access_control` in `--json5`, and `downsampling` rows (`--format ndjson`), zenoh's `DownsamplingItemConf`: one item per face, `link_protocols` the face's, egress, `put`, one rule per crossing stream key of a listed service at 1/`interval_s` Hz | `link.v1` §2.8. Never a wildcard rule, never two that intersect |
| `face` in the plan's JSON: `{attach, far, region}` | `faces`: `link.v1`'s own plan per face (§2.3, `plan.json`'s shape), and a `face` row per face | each face's table section shows its far principal, its downsampling rules, its window floors and its liveness evidence; the plan's warnings (`templated_exposure`, `carve_out_overlap`, `interval_over_horizon`) ride the notes, the policy's (`batch_over_lease`) the `face_policy` warnings |
| `acl gen --check --against` compared `access_control` and `gateway` | and the `downsampling` items, by id: `downsampling_missing`, `downsampling_extra`, `downsampling_differs` | a router config with downsampling the plan does not name now differs |
| — | `check face <ROUTER-CONFIG> --face-policy <FILE> --enrollment <FILE> --contracts … [--default-permission …] [--window ADDRESS=SECS]…` | `link.v1` §2.15: per face, `zk_not_denied` read subject by subject over every subject that can match the far principal's sessions, `wildcard_downsampling` and `intersecting_downsampling` over the rules on its transports; `window_under_outage` per listed owner of state when windows are given (a window not given is 60 s; none given, not asked); and `acl gen --check`'s comparison with the plan. Report `face-check`: `face`, `finding`, `window` and `difference` rows. Exit 0 every face guarded as planned, 1 a finding or a difference, 2 no verdict |

### `config` back on zk2: `config.v1` (#768, CC)

FJ9 left v1's six `config` verbs dark "until the configuration profile
exists (#613)". It does (`spec/profiles/config/v1.md`, text 0.3), and the
verbs return as `config.v1`'s: the configured resource is the service, so
an address replaces v1's origin, producer and resource; each act is its own
key and grant (§2.21); and every rule — the premise, freshness, §5's
answers, the value typing, the owner's own validator, consent, redaction —
is the engine's (`zenkey_fleet::{run_config, call_config}`). The doctor and
`check conform` gain `config.v1`'s checks, and `acl gen` grants its acts
one by one.

| v1 | zk2 | Notes |
|---|---|---|
| `config get <origin> <producer> <resource>` (a `@rpc` read) | `config get <SYSTEM/SERVICE> [--status] [--token T [--instance I]] [--desired-revision R] [--for SECS] [--clocks-synced] [--across-face]` | One S4 GET of the owner's view and status (`--status`: the compact status alone, two radio frames where the view takes six), after presence and the descriptor: the premise of every answer (`premise`: `listed`, `not_listed`, `descriptor_unread`, `absent`, `incomplete`, `across_face`). Each document's `freshness` is `freshness.v1`'s at 60 s: a reply's stamp is aged only against a trusted clock, measured during `--for` or on `--clocks-synced`'s word. §5's answers, each `yes`, `no`, `not_yet`, `unobservable` or `not_asked` with its reason: `pending` (and `pending_change`), `change.landed` and `change.undo_clean` (`--token`), a `group` row per group (writable?) and a `parameter` row per parameter (will it survive a restart?), `converged`; the window's change events as `event` rows. A stale document, or a GET that drew nothing, answers nothing, never no. Exit 0 a document read, 1 one that does not decode, 2 nothing read |
| `config get '*' …` (a fan-out read) | — | one service per run; `doctor` reads every owner's `config.v1/state/**` |
| `config set <o> <p> <r> <GROUP> NAME=VALUE... [--confirm S] [--token T] [--expect-revision N] [--idempotency-key K] [--dry-run] [--actor] [--request-id] [--yes] [--no-validate]` | `config set <SYSTEM/SERVICE> <GROUP> [NAME=VALUE...] [--confirm-s N] [--join T] [--expected-revision R] [--idempotency-key K] [--dry-run] [--no-precheck] [--across-face] [--i-know] [--actor] [--request-id]` | The view read first, each value typed as the kind its schema declares, and the owner's own `validate_set` run against `Schema::of_view` and the view's facts (§2.5): a change the owner would refuse is refused here in its words, exit 2, nothing sent. `--confirm` → `--confirm-s` (the request's member; at least 1), `--token` → `--join` (beside `--confirm-s`, a usage error), `--expect-revision` → `--expected-revision`, `--yes` → `--i-know` (one guard per verb), `--no-validate` → `--no-precheck` (typed by spelling). No values at all is legal: a change of nothing (§2.5). `--across-face` reads the status first (its values type the change; no class) and leaves a silence unattributed |
| `NAME=VALUE` for a sensitive parameter | `NAME=@FILE` or `NAME=@-` only | inline is refused (exit 2) so a PIN never sits on a command line; the request shows it `"<redacted>"`, and what the owner sends back is scrubbed of it (§2.15). `@@…` is a text beginning with `@` |
| `--yes` to send a reach change, or a windowed one to a group no read-back classed | `--i-know`, or a yes at a terminal | the class read from the view; with none (`--no-precheck`, `--across-face`, no view answered), a window or `--join` is taken as reach (§2.4) |
| `--actor`, `--request-id` as `?actor=` selector parameters | `--actor` (default `$USER`), `--request-id` (default a fresh ULID) | core O7's call metadata, claimed only; the change event records the `set` that started a change (§2.17) |
| a hot `set` answering the read-back, a reach one `{token, apply_at}` | `answer: applied` with the `view`, or `answer: pending` with `{token, apply_at, deadline}` | the reply union as §3 names it; a refusal is `answer: refused` with the envelope and its `ConfigError` (`restart-required`, `device-refused`); silence `answer: silent`, attributed through presence. One envelope, no rows (`config-act`). Exit 0 a reply of its type, 1 a refusal or a malformed reply, 2 silence (a set that drew nothing started nothing a tool can name) |
| `config confirm\|cancel <o> <p> <r> <TOKEN>` | `config confirm\|cancel <SYSTEM/SERVICE> <TOKEN> [--status] [--across-face]` | `--status` asks `answer = "status"`, the compact status, for a constrained face (§2.10); the reply is `answer: view` or `answer: status` |
| `config extend <o> <p> <r> <TOKEN> --by SECS` | `config extend <SYSTEM/SERVICE> <TOKEN> --confirm-s SECS [--status]` | the window from the owner's receipt, raised to its floor |
| `config persist <o> <p> <r> [TOKEN]` (default: the read-back's `last_change`) | `config persist <SYSTEM/SERVICE> <TOKEN> [--status]` | the token is required: the last change's (§2.13). The pending change's is `busy`, an older one `not_found`, one that set a sensitive value `forbidden`, no persisted layer `unavailable` (config). A refusal by access control is silence, never `not_found` |
| `config_change` events (`events/<producer>/config_change/<ulid>`) | `events/change/<ulid>`, read by `config get --for` and a replay where a union storage holds them | `{group, parameter, old, new}` per edit (§2.17) |
| `doctor`: nineteen checks | twenty-three: `config-projection` (error: a status off its view's projection in both of two readings), `config-overdue` (error: a view its owner's own clock put more than 60 s past its pending change's deadline), `config-unpersisted` (info: a value a restart would not keep), `config-desired` (warning: a desired document refused or failed) | the last two only with `--clocks-synced`, else unobservable; the scope gains `config` (the GET selector, the services listing `config.v1`, the readings, the clock's word) |
| `check conform`: fourteen cases | nineteen: `config-projection`, `config-fresh`, `config-view`, `config-refusal`, `config-dry-run` | asked of a service whose descriptor lists `config.v1`, whatever interface the run tests; one `not_asked` row each otherwise. `config-refusal` probes are dry runs against a revision no owner holds; a probe a broken owner could act on is made only under `--i-know` |
| `acl gen` `[[calls]] operations = ["<template>"]` | also `"set/duty"`: a templated operation with its parameters in place | one member of `set/{group}` granted (config.v1 §2.21); `examples/zk2/acl/config.enrollment.toml` |
| — | `doctor`'s JSON `CheckId` schema: one branch, any string | the ids are an appendable vocabulary; `zenwatch.v1` 1.1 carries it (zenwatch's CHANGELOG) |

### `echo` prints a deletion as one in every form (#766)

Since #765 raw `get` prints a tombstone in the words
`<tombstone — a deletion, not an empty value>`, in every human form.
`echo`'s table form and `--hex` already did; `--fmt` and `--raw` printed
nothing where the value goes.

| Before | Now | Notes |
|---|---|---|
| `echo --fmt` on a deletion: `%v` empty, `%l` 0 | `%v` is the tombstone's words, `%l` 0 | The line `get --fmt` prints for a tombstone reply, field for field. `%{path}` is an empty field, as on any value that is not JSON |
| `echo --raw` on a deletion: the key, then an empty hex line | the key, then the tombstone's words | An empty put still prints its empty hex line: a value, not a deletion. `--format ndjson` is unchanged: its row says `"delete": true` |

### Raw `get` names a deletion (#765)

An owner answering a GET within its window with `reply_del` (core §4, a
tombstone) read as a put with an empty payload through raw `get
<selector>`: the engine's `FleetAnswer` kept no sample kind. It does now,
and every form of raw `get` says a deletion is one.

| Before | Now | Notes |
|---|---|---|
| a tombstone: `<0 bytes>` in the table, `--hex` and `--raw` | `<tombstone — a deletion, not an empty value>`, echo's words (one constant now) | An empty put stays `<0 bytes>` |
| `--fmt`: `%v` empty, `%l` 0 | `%v` is the tombstone words, `%l` 0 | `echo --fmt` and `--raw` say the same since #766 |
| JSON/ndjson row of a tombstone: an empty value | `"delete": true`, with no value, byte count or verdict | A put's row carries `"delete": false`, decoded and `--raw` alike, so a script can test the field on every row |
| — | the exit stays 0: a deletion is an answer | |

### `instance-gone` per address, one meaning with zenwatch (#747)

`instance-gone` reads the same in `zenctl watchdog`, `record --on` and
zenwatch: per address, on the live presence projection (FL1), by one
reading in the engine (`zenkey_fleet::AddressWatch`). zenwatch notifies
from it address by address; the watchdog folds it into its rule's one
state.

| Before | Now | Notes |
|---|---|---|
| `watchdog --rule 'instance-gone <PATTERN>'`: one liveliness read of the pattern per tick; firing when a complete read found no instance token under it, ok while any matched | per address the pattern matches, on the live presence projection (seeded before the first window, then fed by liveliness events): an address is gone when none of its instances holds a token and a complete read stands behind it. The rule is **firing while any address is gone**, the evidence naming each; else **unobservable** while the projection cannot see; else ok | Under a wildcard an address seen held that goes fires, even while others hold: `instance-gone */tc` fires when `h2/tc` goes and `h1/tc` stays. A read that ended at its timeout, and events lost to a `Dropped(n)`, are unobservable, never ok; an address gone stays firing across a loss until a complete re-read says otherwise, and one whose going the loss hid fires when the re-read finds it |
| `instance-gone */tc` with nothing under it in a complete read: firing | ok, "no address matches */tc yet": nothing can be gone that was never seen held | **The dead-man's switch is an exact address.** `instance-gone host-a/tc` is watched from the start, so absent from the first complete read it fires, as before. A wildcard that should fire when everything under it is gone names the addresses it needs, one rule each |
| `record --on 'instance-gone …'` | the same reading, through the deployment's session | Without one, the rule is unobservable and never fires the capture |
| presence read with one GET per rule address per tick | one projection over the narrowest scope covering every `instance-gone` pattern (one service, one system, or all), its own monitor on the session in the namespace, its moves folded as they arrive | The tick judges where each rule's reading stands then: an address gone and back inside one tick is two zenwatch notifications and no watchdog transition. Engine side: `InstanceAsk`/`InstanceRead` are gone, `SweepOutcome` and `TickEvidence` carry the projection, and `judge_instance_gone` takes the rule's `AddressWatch` |

### `gen` keeps an event's declared rate (#744)

Core §2.7's rate binds each event member within any period of its own
length, and the runtime's event writer refuses an occurrence beyond it.
`gen --rate` above an event's rate ran into those refusals and counted
each one as a failure (590 in a 125 s run of `tc.netem.v1` at
`--rate 10`, exit 1).

| Before | Now | Notes |
|---|---|---|
| `gen --rate <HZ>` above an event's declared rate: the event put at `<HZ>`, each occurrence past the rate refused and counted in `failed`, exit 1 | the event keeps its declared rate, and its plan entry says so once: `--rate 10 Hz is above its declared rate low (at most 1 per minute): it keeps its declared rate (core §2.7)` | Streams and states take `--rate` as given. The event's `rate_hz` in the plan is its declared rate's (one a minute for `low`, one an hour for `rare`, n an hour for `burst(n/h)`); its `events_cap` is unchanged |
| `--pattern jitter` and `burst`: an event's occurrences paced by the pattern alone | and never before the runtime's window on its rate would admit them | A steady run without `--rate` is unchanged: its rate was already within the declared one. Jitter's shortened intervals and burst's 1 s ones had the runtime refuse `low` events too, with no `--rate` at all |
| `gen`'s report: `failed` counted both a put that failed and a write the runtime refused | `refused`: the writes the runtime's budget refused (core §2.7), apart from `failed`, always present | Zero while every event keeps its rate. Exit 1 on either. The table says `N refused by the runtime's budget` only when there is one, with a note |

### A stalled reader, and a tool's inspection (#753, #748)

Core 0.27 (spec §2.7) has a window's reader watch itself: a router that
gives up on a stalled reader drops what it queued for it, and the reader
may never see the owner's token withdrawn. Spec §11.1 makes a tool a role
a principal plays, with services it inspects.

| Before | Now | Notes |
|---|---|---|
| `check conform`'s `budget-window` and `rate`: lossless when this run lost nothing and the resource is reliable with `block` | and this run's own receive path never stalled, over the window and the watch after it | A transport of the run's own session that closed, or a stall of its process longer than the bound, leaves the window unobservable, exit 2, the reason naming which. A passing reason now reads "nothing lost by this run, which never stalled" |
| — | `check conform --wait-before-close <SECS>`, default 5, zenoh's | The routers' `wait_before_close`, which is the deployment's and not on the bus. The stall bound is it, or `--lease` less one keep-alive (a quarter of it) when that is shorter: 0.75 s at `--lease 1` |
| `acl gen`: a `[[tool]]` reads presence only where it binds or calls | `inspects = ["<system>/<service>", …]`, exact or wildcard: presence alone, no data | What a doctor or `service list` reads without binding the services. The walkthrough's `ops` inspects `*/*` |
| a provider's egress grant: the consumer and caller selectors over what it serves | and every wildcard presence selector over its `@zk/**`, as `fan-in-presence:<address>` | A descriptor read travels to the provider, unlike a liveliness read; without it a wildcard descriptor read was refused under `deny`. No reply rule: a descriptor is a value reply, checked by its own key |

### "lost no delivery" established (#740)

Core 0.25 (spec §2.7) establishes a window's "lost no delivery" from what
this run can see, rather than assuming it from a run that lost nothing
itself.

| Before | Now | Notes |
|---|---|---|
| `check conform`'s `budget-window` and `rate`: lossless when this run lost nothing | lossless when this run lost nothing **and** the resource is reliable with `block` | A best-effort or `drop` resource's window is never lossless, whatever `--for`: its `budget-window` within the bound, and its `rate` kept, read unobservable, exit 2, the reason naming the QoS ("best-effort: a dropped sample leaves no trace"). More than the bound, or beyond the rate, is still a violation from any window. The run's subscriptions detect no misses, so a resource declaring miss detection is told so |
| a window's span counted from its subscription | from its subscription plus `--timeout` | A sample put before the owner's router knew of the subscription is never routed to it: `--for 3600` with the default timeout is short of a stream's hour; the reason names the `--for` that is not |
| the owner present from the window's start to its end | and a lease past it, plus `--timeout`; new `--lease <SECS>`, default 10, zenoh's | A silent link withdraws the owner's token only at its lease, which is the deployment's and not on the bus. The run waits it only where a window could pass (a reliable, `block` resource whose span or period the window covers) |
| `rate`: kept over a whole period that lost nothing | and the owner present throughout | A rate window over a failed path is no more lossless than a population window |

### The population budget (#735)

Core 0.24 (spec §2.7) makes the budget core: `cardinality` bounds a
template's live members in one instance, and an event's `rate` bounds each
member. The tools judge both; nothing waits for #613 any more.

| Before | Now | Notes |
|---|---|---|
| `check conform`: one `budget` row, subject `service`, not asked (#613) | one `budget` row per templated state resource, and per templated operation (not asked) | The bound is the descriptor's lowered `cardinality`, else the contract's, counted from the owner's GET. More live members than the bound is a violation, whether or not the GET ran to its final reply; within it passes only when it did. An empty GET is unobservable (O5); the no-ceiling bound is not asked. Scripts that keyed on `subject == "service"` key on the resource |
| — | `check conform`: a `budget-window` row per templated stream and event resource | Counted over the window: a stream's members heard within an hour, an event's within its retention. More than the bound is a violation from any window. Within it passes only over a window of at least that span (`--for 3600` for a stream), nothing lost, the owner holding its instance token throughout; otherwise unobservable, exit 2, the reason naming the span and the flag |
| — | `check conform`: a `rate` row per event resource | Per member: n + 1 occurrences less than the period apart (a minute for `low`, an hour for `rare` and `burst(n/h)`) is a violation in any window. Kept passes only over a window of a whole period that lost nothing; shorter, unobservable. Spans are measured between stamps of one clock where the occurrences carry them |
| — | `check conform --skip <CASE>` | Repeatable: every row of the case reads `not_asked` ("skipped by the operator"), which neither passes nor fails the run, as the doctor's `--skip`. A run shorter than an hour over a service with a templated stream reads 2 on its `budget-window` until `--skip budget-window`, which leaves the state's `budget` asked |
| `doctor`: eighteen checks | nineteen: `population-over-bound` (error, `--deep`) | Each owner's templated state counted from the GETs `state-stamp-foreign` reads, against its bound; within it from a GET that ended at its timeout is unjudged. Appended to the check-id vocabulary; a watchdog's `doctor population-over-bound` rule turns `deep` on, as `state-stamp-foreign` does |
| `doctor --deep`: asks `state-stamp-foreign` | asks it and `population-over-bound`, from one GET per owner interface | |

### The doctor rules' clocks (#735, a PF follow-up)

| Before | Now | Notes |
|---|---|---|
| `watchdog --rule 'doctor health-*'`: always unobservable | `watchdog --clocks-synced` | The rule's doctor listens to no status, so a `health.v1` status reply's age needs the operator's word that the clocks agree within the HLC delta, as `doctor --clocks-synced`. Without the flag, such a rule still reads unobservable, its reason naming the flag |
| `record --on 'doctor health-*'`: always unobservable | `record --on … --clocks-synced` | The same word for a trigger capture's doctor rules; it requires `--on` |

### `health.v1` and `hostid.v1`'s cloned ids (#721, PF)

A judgement verb over `health.v1` (`spec/profiles/health/v1.md`, text
0.3), and the doctor and `check conform` asking it; the doctor also judges
two sessions claiming one minted address (`spec/profiles/hostid/v1.md`
§2.12).

| Before | Now | Notes |
|---|---|---|
| — | `health [SYSTEM/SERVICE] [--clocks-synced] [--for SECS] [--grace SECS] [--across-face crosses\|denied] [--namespace NS]` | §2.11's reader: presence and descriptors (a service implements `health.v1` when its descriptor lists it, token or not), two readings — each one GET of `health.v1/state/**` answering a status and its checks together — after a window's subscription to every status and to the faults. Per service, `verdict` is `healthy`, `unhealthy` (at its `level`), `stale` (never a level), `unobservable` or `not_asked`, with `readings`, `agrees` (a break of §2.2 is `no` only in both readings), `clock_ahead`, the status and checks as read, and an archive's `last_known` for an absent owner, never current; a `rollup`. Rows tagged `service`; the envelope carries `judgement`. Exit 1 on unhealthy, stale, a break or a clock ahead; 0 every service asked healthy; 2 a service unobservable, none asked, or a run that could not start. `--for` defaults to 31 s, or none with `--clocks-synced` |
| `doctor`: thirteen checks | eighteen: `health-failed` (error), `health-degraded` (warning), `health-stale` (warning), `health-inconsistent` (error), `hostid-duplicate` (warning) | Appended to the check-id vocabulary; `--check`/`--skip`/`--transitions` and a watchdog's `doctor <CHECK-ID>` take them. `hostid-duplicate` names no cause: a collision, a cloned machine id and a second process look alike. A deployment with no `health.v1` service reads the health checks clean ("asked of none"); a scope with no minted address, `hostid-duplicate` clean |
| — | `doctor --clocks-synced` | The doctor listens to no status, so a `health.v1` status reply's age needs the operator's word that the clocks agree within the HLC delta. Without it, the `health-*` checks of every service implementing `health.v1` are unobservable (exit 2), each reason naming the flag. A watchdog's `doctor health-*` rule runs without it (`watchdog --clocks-synced` since #735) |
| `doctor`'s scope: presence and routers | and `health` (the GET selector, the services listing `health.v1`, whether `--clocks-synced` was given) | Absent when no `health-*` check was asked |
| `check conform`: ten cases | twelve: `health` and `health-aggregation`, subject `service` | Asked of a service whose descriptor lists `health.v1`, over the `--for` window: unhealthy or stale, and a break seen in both readings, are violations. Not asked otherwise |

### `freshness.v1` (#720, PC)

`check conform`'s `freshness` case is asked, against the horizon a
resource declares (`spec/profiles/freshness/v1.md`).

| Before | Now | Notes |
|---|---|---|
| `check conform`: one `freshness` row, subject `service`, not asked | one `freshness` row per exposed stream, state and event resource | A resource that declares `freshness.ttl_s` is judged at the end of the `--for` window, each member by this run's receive clock and the GET reply's stamp: stale is a violation (exit 1), and a reply's age is unobservable unless the clock is trusted to the HLC delta. One with no horizon, and an event, is not asked. Scripts that keyed on `subject == "service"` key on the resource |
| — | `check conform --clocks-synced` | The operator's word that this host's clock and the owners' agree within the HLC delta (500 ms): a state reply's stamp is then aged against it. Without it, a stamp is aged only against a clock this run measured on a live put of the same clock (freshness.v1 §2.6) |
| `check conform`'s note: freshness and budget not asked | budget alone not asked | Its profile does not exist yet (#613); asked since #735, core 0.24 |

### `hostid.v1` (#719, PB)

A noun read off the host, not the bus: the system a service gets when it
asks for `@hostid.v1/<service>` (`spec/profiles/hostid/v1.md`).

| Before | Now | Notes |
|---|---|---|
| — | `hostid [--machine-id HEX] [--v1-salt SALT]... [--format F]` | The inputs read in order (`/etc/machine-id`, `/var/lib/dbus/machine-id`, the shared file `/var/lib/zk2/hostid`) with the runtime's own ladder, read-only: the shared file is never created, and no machine id is printed. Exit 0 with the system; 2 when the host fails closed, or no input holds an id and the shared file is still to be made, every path named with its outcome; 2 for a `--machine-id` that §2.1 refuses. Each `--v1-salt` adds a `v1_origin` row for the migration table (Appendix B), none for an id from the shared file, which no v1 application read. Rows tagged `input` and `v1_origin` |

### Spec 0.17 (#713)

Two verdicts that read clean or failed on a premise the tool could not see
now need that premise.

| Before | Now | Notes |
|---|---|---|
| `check conform`: a present service's silent call is a violation | the same, only with `--calls-granted`; without it, unobservable (exit 2) | Spec §5.1 (0.17): no tool can observe its grants, so the operator says they let it call, or that the deployment runs no access control. A CI run against a deployment without access control adds the flag |
| `check conform`: `state-stamp` passes on the owner's own stamp | it passes only against a router this run verified; `--trust-admin-space` as `doctor`'s | Spec §4.2 (0.17): an owner that is its own router stamps with its own `meta.zid`. The routers' admin space must be on (zenoh's default is off) for `state-stamp`, and so the run, to pass |
| `doctor --deep`: `state-stamp-foreign` clean on the owner's own stamp | clean only against a router this run verified; a foreign stamp is still the finding | The same rule. The check now reads the admin space |

### zk2's coverage completed (#585, FK1)

Four follow-ups of #612 bring back, in zk2's terms, the questions FJ9 left
unasked on `main`.

| Before | Now | Notes |
|---|---|---|
| `check conform --producer P [--origin] [--for] [--deep] [--junit]` (v1, left at FJ9) | `check conform <SYSTEM/SERVICE> <IFACE[@FP]> [--for SECS] [--i-know] [--junit FILE] [--seed N]` | #703: one service against the revision its descriptor claims, one verdict per case and resource — `contract-served`, `resource-served`, `payload-type`, `qos`, `operation` (O3, O6, the response type), `fanout-refused` (O2), `state-stamp` (S1, by `meta.zid` compared by value), `state-get` (S2); `freshness` and `budget` not asked until their profiles exist (#613). Only idempotent operations are called unless `--i-know`. Exit 0 every case asked passed, 1 a violation, 2 a case unobservable. `--junit`: a failure per violation, an error per unobservable case, skipped per case not asked |
| — (v1's `why` left at FJ9) | `why <KEY\|SYSTEM/SERVICE> [--for SECS] [--contracts PATH] [--namespace NS]` | #702: zk2's ladder, stopped at the first rung that establishes a cause — `namespace`, `key`, `presence` ("no token visible to this reader", 0.8), `descriptor` (implemented, exposed, or `unavailable` with its cause), `contract` (retrievable, verified, declaring the resource), `answer` (S4's GET, a stream's sample within `--for`, a union storage's occurrence; an operation is never called) and `last-known` (S6, after the owner's silence only). Exit 1 a cause, 0 every rung healthy and the key answering, 2 a rung unobservable. A key outside the namespace, or not zk2, opens no session. Rows tagged `rung`, each with its `verdict` |
| `storage gen --deployment FILE` (required) | `storage gen [--enrollment FILE --contracts PATH] [--deployment FILE]`, one at least | #704: from the enrollment `acl gen` reads, a union storage per event resource of every interface an enrolled service implements (spec §2.6), keyed `zk2/*/*/<iface>/events/<template>/<ulid>`, its `garbage_collection.lifespan` the contract's `retention`. The file's new `[events]` block names their volume (an implicit memory volume otherwise, warned). Nothing on any owner's `state/**` or `@state/**`: a file's selector that intersects one is refused citing S4, **exit 2** in every mode. Enrolled archives are listed, never planned (§4.4). New plan fields `enrollment` and a storage's `derived`; warnings `retention_not_enforced`, `implicit_volume` |
| `storage gen --check` (the admin space) | `storage gen --check [--against <router.json5>]` | #704: `--against` compares a router config file read through zenoh's loader, as `acl gen` does, and opens no session; without it, the admin space as before. The check report gains `source` (`admin_space` \| `file`) and the finding kind `on_owner_state` (S4), planned or not |
| `admin graph` (session flags) | `admin graph [--namespace NS] [--trust-admin-space]` | #705: each zk2 instance of the deployment is joined onto the routers by its descriptor's `meta.zid`, compared by value, through verified routers' session lists only (spec §4.2, 0.12–0.13). New `instance` rows, tagged `attachment`: `attached` (with its routers), `unattached`, `unattributable`; `--dot` draws them. The envelope's `instances` says what the join read |

### What was left of v1 (#612, FJ9)

The last of v1 leaves `main`'s zenctl, and the binary no longer links v1's
`zenkey` (`cargo tree -p zenctl -i zenkey@0.11.1` matches nothing). Three
kinds of thing went. **The v1 registry**: the `--registry` union and RFC 08
§6 introspection, the slice cache, the v1 roster, the served-schema decode
ladder, and the verbs whose question was the registry (`why`, `check
conform`, `check cutover`, `check retired`). **The dark profile features**:
`config`, `blob` and `export`, with the kind and budget checks, which
return when their profiles exist (#613). **v1's leftovers in verbs that
stay**: `get`, `pub` and `replay` read and write a foreign key as bytes, and
`storage`, `admin graph` and `cache` lose their v1 joins. The `v1` branch
keeps all of it (0.14.x). No aliases and no shims: each row names where its
question went, or that nothing on `main` asks it yet.

| v1 | zk2 | Notes |
|---|---|---|
| `why <selector> \| --origin/--class/--producer [--for]` | — | not yet asked on `main`. The rung a key stops at is `echo --format ndjson`'s `identity`; a deployment's breakage is `doctor`'s |
| `why`'s 1 for a found cause | — | the polarity (#307) holds for the zk2 `why` when it lands |
| `check cutover --old-root <KEYEXPR> [--for]` | `compat <old> <new>`; `zk2 contract compat\|check-history` in CI | a zk2 migration is a contract revision, judged before it ships; there is no old keyspace to watch go quiet |
| `check retired [--for]` over `deprecated.lock` | `zk2 contract check-history` | a `.history` is append-only, and the classifier says what a revision breaks |
| `check conform --producer P [--origin] [--for] [--deep] [--junit]` | not yet; `check schema`, `check probe`, `check expect --valid-payload`, `doctor` meanwhile | a contract as a conformance suite is a follow-up; `--deep`'s freshness and `[budget]` judgements need the freshness profile (#613) |
| `config get\|set\|confirm\|cancel\|extend\|persist <origin> <producer> <resource> …` | — | dark until the configuration profile exists (#613); back as `config.v1`'s since #768 (CC, above) |
| `blob list [--producer] [--tier]`, `blob locate <id>`, `blob fetch <target> --origin [-o] [--root] [--allow-unpinned] [--overwrite] [-q]` | — | dark until the blob profile exists (#613) |
| `export [selector] [--bind] [--validate] [--doctor-every] [--max-series] [--once] [--for] [--prom] [--i-know]` | — | dark until its profile exists (#613) |
| `--registry <DIR>` (every verb that took it) | `--contracts <PATH>` where a verb reads contracts | `--contracts` takes an authoring file, a directory of them, or a `.history` root |
| `--registry` answering alone when the bus was down | — | a question `--contracts` answers alone opens no session at all (`schema show`, `iface show`, `compat`, `check schema`) |
| `context create --registry <DIR>` | — | a stored context's `registry` is ignored by zenctl; zengui still reads it from the shared file (#614) |
| `--origin`/`--class`/`--producer` (the composed selector) | a wire selector, or an address `<system>/<service>` | the last verbs that took them were `why` and `export` |
| `get <selector>` rows: `origin`, `subject`, the registry's `type` | `identity`, and the declared `type` when a contract resolves one | each reply is resolved through the deployment in `--namespace`, as `echo` resolves a sample: a zk2 key decoded as its declared type, a foreign one rendered structurally. A reply error no longer carries an origin |
| `get --body` through `pub`'s encode ladder | `get --body`, sent as typed | calling a zk2 operation through its contract is `call` |
| `get --raw` (ship the body verbatim, print hex) | `get --raw` (print hex) | the body is always verbatim now |
| `get --no-decode` (skip schema decode) | the same: no presence read, no bundle retrieved | |
| `get`/`echo --fmt` `%o %c %p %s` | `%A %i %r %K` (FJ8b) | the v1 placeholders print literally now; `%t` is empty when nothing is declared |
| `pub <key> <body> --qos sampled\|refreshed\|transition\|alert\|frame` | `pub <key> <body> --qos <priority/congestion/reliability[+express]>` | the token `echo` prints as `qos_axes`. Default zenoh's own, `data/drop/reliable` (was the subject's declared profile, else `sampled`); the choice is printed either way |
| `pub --encoding` defaulting to the registry's | `pub --encoding`, none by default | |
| `pub --raw` | — | every payload is sent as typed: there is no encoder to bypass |
| `pub --no-validate` | — | no served schema to validate against; a zk2 key is refused (exit **2**, P3) and written through its contract by `call` or a mock owner |
| `pub --from ndjson` row `qos` (a profile name) | `qos_axes` | the row's axes win over `--qos`; a v1 `qos` name is ignored |
| `pub --from ndjson` delete rows on state keys, unpriced | every delete row needs `--i-know` | a tombstone on a key no contract describes is the operator's act; a row on a key a zk2 service owns is refused either way |
| `replay --qos <profile>` (default `refreshed`) for rows that recorded none | `replay --qos <AXES>` (default `data/drop/reliable`) | a version-3 row publishes with its recorded `qos_axes`; a version-1 or 2 row's `qos` profile name is ignored |
| `replay` recorded deletes on state keys, unpriced | every recorded delete needs `--i-know` | as `pub --from` |
| `replay --registry` | — | `--base` (env `ZENCTL_BASE`, then the context) is still the deployment the capture's base must match unless `--force-base`; `--namespace` and the session flags are unchanged |
| `.zrec`/ndjson rows `origin`, `subject`, `qos` | — | `identity` and `qos_axes` carry what is left; a reader of older rows ignores the three |
| `storage list` `coverage` rows (declared state families against storages) and its `--registry` | `storage list` | the storages the routers' admin space reports; whether a storage answers on an owner's state keys is `doctor`'s `storage-on-state` (S4) |
| `storage gen` `[storages.X] class = "state"\|"telemetry"\|"events"\|"catalog"\|"catalog-pdns"` | `[storages.X] selector = "<relative key expression>"`, required | a file that still names `class` is refused (exit **2**), serde naming the field. The plan's `class`, `covers` and `registry` fields are gone |
| `storage gen` `gc_margin` (lifespan = longest `ttl_s` × margin) | `gc_lifespan_s`, default zenoh's 86400 s | no contract declares a tombstone lifetime to derive one from; the derivation line says which applied. Warnings `volatile_seed` and `lifespan_below_ttl` are gone |
| `storage gen --base`, `--registry` | `storage gen --namespace NS` | the file's `base` still wins |
| `admin graph --origins` | — | v1 origins over the router graph; joining zk2 instances to routers is a follow-up |
| `admin routers\|graph --base\|--registry` | the session flags alone | the admin space is un-namespaced |
| `cache show\|refresh\|clear` over the slice cache | `cache show\|clear` (session flags), `cache refresh --namespace NS` | the cache is zk2's name cache: per namespace, the service addresses and interfaces the last presence read saw. `refresh` re-reads presence |
| completion of producers, classes, QoS profiles, blob tiers | completion of service addresses, interfaces and namespaces | from the name cache (FJ4) |
| `watchdog --rule 'alert-firing …'` | — | still refused (exit **2**) until the alert profile exists (#613) |

Gates: `scripts/check-degradation.sh` (#210, one door out of a missing
registry) left with the registry. zenkey-fleet's feature axes (`decode`,
`decode-protobuf`, `decode-cdr`, `validate-json`) forwarded to v1's codecs and
are gone; `just features` and CI's `features` job check zenkey's
`--no-default-features` build instead. Report families removed: `why`,
`cutover`, `registry-retired`, `conform`, `config` and v1's `call` beside it,
`blob-list`, `blob-probe`, `blob-tree`, `blob-fetch` and `export`; the
`storage-list` family loses its `coverage` rows.

### Observers and checks (#612, FJ8b)

The verbs that watch traffic and judge it read zk2 now. The raw observers
(`echo`, `rate`, `field`, `timeline`, `snapshot`, `watchdog`, `record --on`)
keep a wire selector on a session in no namespace, so they still see every
key — and resolve each one through one session-free **lens**: the
deployment in `--namespace`, its presence read, the contract each
descriptor names (from `--contracts` or its holders, spec §8.4). Where the
ladder stops, the rung is named (the tooling guide's O2): not in this
namespace, not a zk2 key, no provider, no revision, contract unavailable,
no resource. A `.zrec` is read through the same lens, `--contracts` alone,
so a window rendered live and from its file is the same projection. The
checks (`check expect|schema|probe`) are written over an address, an
interface revision and a resource. v1's composed selectors
(`--origin`/`--class`/`--producer`), the registry ladder, the identity
bridge and the origin alignment are gone from these verbs; the `v1` branch
keeps them.

| v1 | zk2 | Notes |
|---|---|---|
| `echo [selector] --origin/--class/--producer` (default `<base>/v1/**`) | `echo [selector] [--namespace NS] [--contracts …]` (default `<ns>/zk2/**`) | a zk2 key is decoded as its declared type (§7.2) and a JSON Schema value validated (§7.3); bytes that do not decode are named as their type and `undecodable`; a foreign key renders structurally, never refused |
| `echo --seed` | — | an owner's current state is `get state` (S4); a router storage answering on an owner's keys is what S4 forbids |
| `echo --no-decode` | the same | no presence read, no bundle retrieved, every payload structural and said to be |
| `echo --fmt` `%o %c %p %s` | `%A` address, `%i` interface, `%r` resource, `%K` the key relative to the namespace | `%t` is the declared type |
| `echo --format ndjson` rows | the same rows, plus `identity` (`is`: `resource`, `control`, `not_in_namespace`, `not_zk2`; the address, interface, kind token and resource; the rung it stopped at) and `verdict` (`valid`, `invalid`, `undecodable`, `not-checked: <why>`), `violations`, `decode_error` | `pub --from ndjson` and `.zrec` still read them back; a reader ignores `identity` |
| `rate --origin/--class/--producer` | `rate [selector] [--namespace NS]` | `group` rows lead, one per zk2 address and resource (`is`, `address`, `iface`, `token`, `resource`, `keys`, `count`, `bytes`), a key that is not this deployment's zk2 data in a group of its own; `--per-key` adds `key` rows, each with its `identity`; `lens` on the envelope |
| `rate --latency` | the same | each stamper named in `clocks`: the owner's (its descriptor's `meta.zid`), another's, or unattributable (O7) |
| `field` over a served `describe` | `field` over payloads decoded through their contract | each `path` row says whether the declared type accounts for it (`declared`); `field-new` is judged from the bundle's own type (a JSON Schema's properties, a protobuf message's fields), `field-vanished` as before; samples no contract resolved are counted (`unresolved`), observed structurally, and judged for nothing that needs a type (O4) |
| `field-stuck` | not asked | it judges against a declared freshness, the `freshness.v1` profile's (#613); every rendering says so |
| `timeline` lanes per origin/producer, `provenance` `self_stamped`/`foreign`/`unattributable` | lanes per zk2 address and resource (`lane.kind`: `resource`, `control`, `foreign`, `unstamped`), `provenance` `owner`/`other`/`unattributable` | a stamp is the owner's when its id is the session zid the owner's descriptor states as `meta.zid` (§3.3), compared by value; a router-stamped stream sample is another clock's; `lens` on the envelope |
| `timeline --from <zrec>` | the same, with `--contracts` | the same lanes; every stamp unattributable, since a file names no owner |
| `snapshot --origin/--class/--producer` (default `<base>/v1/**`) | `snapshot [selector…] [--namespace NS]` (default `<ns>/zk2/**`) | each selector narrowed to its state keys and asked as S4 asks (target All, consolidation Latest), a reply on a wildcard key discarded (R6) |
| `snapshot --no-roster` | `snapshot --no-presence` | every holder `unattributed`, every stamp unattributable, a key resolved past its address only through `--contracts` |
| `.zsnap` version 1 | version 2 | the header's `roster` is `presence` (`selector`, `complete`, `services`), plus `discarded`; a row's `registration` is `identity`, its `verdict` is `conformance` (`state`: `valid`, `invalid` with `violations`, `undecodable`, `not_checked` with `reason`), `stamper` is `owner` or `other` with its id; `holder` is `live` (`address`, `answered_by`: `owner` or `other`), `no_instance` (a value answered for an address presence shows no instance of, which S4 forbids), or `unattributed`. A version-1 file is refused (exit **2**) with a hint: the `v1` branch reads it |
| `snapshot` report `storage_only` | `no_instance`, plus `nonconforming` | |
| `snapshot diff [--normalize-origins] [--map A=B]` | `snapshot diff <a> <b>` | rows line up by **zk2 key**, each file's namespace stripped, so two deployments compare as they are — the key already names the system and the service, and there is no origin to align. Facets `value`, `conformance`, `holder`; between two namespaces a stamp that moved alone is not a change. The `origin_map`, `unmapped` and `subject` rows are gone |
| `check expect <selector> [--origin/--class/--producer]` | `check expect <system>/<service> <iface>[@fp] [resource] [--param k=v]` | the runtime's consumer, subscribed before the window opens (O4); R6's discards and unresolved samples counted apart from the lag. The report adds `address`, `iface`, `fingerprint`, `resource`, `selectors`, `discarded`, `unresolved`, `presence` |
| `check expect --valid-payload` against a served schema | the same, against the declared type | decodes as the type, and a JSON Schema value satisfies it; "not checked" fails the assertion, with why |
| `check expect --qos declared\|PROFILE` | `--qos declared` | priority, congestion control and express against the resource's (§2.4); no v1 profile names |
| — | `check expect --present` | the address holds the interface's token within the window (§8.1); no resource: presence alone. A complete read with none is not met; one that ran to its timeout cannot carry it (exit **2**) |
| `check schema --type T --producer P \| --schema-set FILE` | `check schema <iface>[@fp] <resource> [--member type\|attachment\|request\|response\|error\|summary] --from … [--encoding]` | the revision's own type, from `--contracts` (no session) or its holders. Exit 0 conforms, 1 invalid or undecodable, 2 not checked (no revision, no such resource or member, a raw type, an unreadable payload). The `schema-check` report is `iface`, `fingerprint`, `resource`, `member`, `declared`, `encoding`, `size`, `conformance`, `value` (was `type`, `kind`, `verdict`, `detail`) |
| `check probe <origin\|hostname> <producer> <procedure>` | `check probe <system>/<service> <iface>[@fp] <resource> [--param k=v] [--for SECS]` | a resource read the way a consumer reads it: a state resource's current state from its owner first (S4), then the subscription. Exit 0 a conforming value arrived; 1 nothing usable did, while a complete presence read shows the provider up, or no token visible to this reader; 2 the presence read timed out, or the probe could not stand up. The `probe` report is new (`received`, `conforming`, `nonconforming`, `current`, `first`, `presence`, `verdict`); the RFC 06 §6 bridge is gone |
| `watchdog --rule 'invalid-payload <SEL>'` against a served schema | the same, against the declared type | a payload that does not decode, or fails its JSON Schema; a tick with nothing checked is `unobservable`, never `ok` |
| `watchdog --rule 'qos-mismatch <SEL>'` against a registry profile | the same, against the resource's declared QoS | priority, congestion control, express (§2.4); reliability is the link's and not compared |
| `watchdog --rule 'origin-down <origin>'` | `instance-gone <system>/<service>` | no instance token visible to this reader (§8.1); the old spelling is refused and names the new one |
| `watchdog --rule 'alert-firing …'` | — | dark until the alert profile exists (#613); refused (exit **2**) |
| `watchdog` summary `facts_evicted` | — | the v1 facts cache is gone |
| `record --on 'invalid-payload\|qos-mismatch …'` (refused in FJ8a) | armed again, judging zk2 | and `instance-gone`; `alert-firing` stays refused |
| `watch` samples | each sample's `conformance`, and its `qos_mismatch` (`declared`, `observed`, `differs`) when it rode another QoS; the summary's `unresolved` (#671), `qos_mismatched`, `nonconforming` | the runtime's `Subscription::unresolved`: a sample on a key that resolves to no member, never delivered |
| `call`, `bench call` with a request its JSON Schema refuses | refused, exit **2**, every violation named, nothing sent | §5.1 "The request", #671. `bench call` refuses the act first (not idempotent, `--calls 0`) |
| `call` fan-out `presence.unheard` | the same, from the runtime's `Fleet::presence` (#671) | its `complete` says whether the read could carry "nobody" |
| `get state --last-known` with a parameter left out: refused | read: every member the archive holds (`archive::last_known_all`, #671) | one row per origin |

The observed QoS is judged against the declared one in three places:
`watch` (per sample), `check expect --qos declared`, and the watchdog's
`qos-mismatch`. Report families re-shaped: `schema-check`, `probe`, `rate`
(`group` rows), `field`, `timeline`, `snapshot`, `snapshot-diff`, `expect`,
`watch`. Still v1 on `main` until FJ9 retires the registry: raw `get`'s
decode ladder, `why`, `export`, `check cutover`, `check conform`, `check
retired`, `config`, `blob`.

### Writes and captures (#612, FJ8a)

The verbs that put traffic on a bus or keep it are zk2's now. `gen` and
`serve` are **mock owners**: real zk2 services at an address the operator
names, brought up through the runtime's `ServiceBuilder` (descriptor, tokens,
writers, spec §8.2's order), so a mock writes only what it owns (P3). `bench
call` times an operation per reply; `.zrec` is version 3; `pub --from ndjson`
and `record --on` keep their shape with the zk2 rules applied. v1's registry
generator, the schema ladder, the fault injector, `serve`'s any-key mock and
`bench rpc` are gone from `main`; the `v1` branch keeps them.

| v1 | zk2 | Notes |
|---|---|---|
| `gen --producer <p> [--subject s] [--var k=v] [--origin host]` | `gen <system>/<service> [iface[@fp]…] [--member resource=v/v,v/v] [--bind role=sys/svc]` | every stream, state and event resource of the named interfaces (all `--contracts` loads, if none) is published through the runtime's writers, with its contract's QoS and encoding, state stamped by the owner (S1), events on fresh ULID keys within their declared rate. A templated resource publishes the `--member` values, or two synthetic ones (`<param>-1`, `<param>-2`) the plan states; the template declaring `epoch` holds a member token per value (§8.1). Operations are answered with a synthesized reply |
| `gen` against a host already publishing (`--origin`, `--i-know`) | an address whose instance token is present: exit **2** unless `--i-know` | a mock beside a real owner is a second writer of its keys and a split-brain on every exclusive resource (§6) |
| payloads from the registry's schema (`--schema-set`, a served `describe`) | synthesized from the bundle, deterministic per (`--seed`, tick) | JSON Schema in spec §7.3's subset, every value checked by `zenkey_model::validate`; protobuf with every field filled (the first of each `oneof`); raw bytes of the media type's size class (video 16 KiB, image 4 KiB, audio 2 KiB, text 64 B, else 256 B) |
| the `synthetic` sample attachment | `meta.synthetic` in the descriptor (`{"synthetic": true, "tool": "zenctl gen", "seed": 42}`) | informative (§3.3); a sample's attachment is the contract's to type (§2.3), so it carries no marker |
| `gen --fault <kind>`, `--wide`, `--serve-describe`, `--schema-set` | — | the fault injector and the v1 ladder went with the registry |
| `gen --rate`, `--pattern`, `--duration`, `--seed`, `--dry-run` | the same | `--rate` overrides streams and state (1 Hz and a re-put every 2 s by default); an event keeps within its declared rate whatever it says. `--dry-run` prints the plan (`gen-plan`) and, with `--contracts` holding every interface, opens no session |
| `serve <keyexpr> <reply> [--encoding] [--raw] [--no-validate] [--complete] [--i-know]` | `serve <system>/<service> <iface>[@fp] <operation> [JSON\|@FILE\|-]` or `--refuse <code> [--message] [--cause]` | one operation through `ServiceBuilder::serve`: the reply encoded as the response type from JSON (as `call` encodes a request), or the chosen §5.2 envelope. Every call is logged (`call` rows: the key, the request decoded from the bundle, the call metadata, O7). The interface's other optional resources answer `unavailable` (config), its other required operations `internal` |
| `serve --count`, `--for` | the same | a stop bound and a window |
| `bench rpc <origin> <producer> [procedure] [--calls] [--concurrency] [--i-know]` | `bench call <system>/<service> <iface>[@fp] <operation> [JSON\|@FILE\|-] [--param] [--calls] [--concurrency] [--i-know]` | latency per reply on this tool's clock, attributed by the replier's key (O3); envelopes a population of their own by code; malformed, transport, silent and discarded counted and never averaged in (O5); each token holder tallied against the calls it sent no value in. A fan-out only to `fanout = "allowed"` (O2, not overridable). Exit 0 values only, 1 an envelope or malformed reply, 2 no value at all |
| `record <selector>` (default `<base>/v1/**`) | `record [selector…] [--namespace NS]` (default `<ns>/zk2/**`) | several selectors; a hint when none lies in the stated namespace |
| `.zrec` version 2 | version 3 | the header adds `excluded`, the verbatim chunks (`@stream`, `@state`, `@op`, `@zk`, `@adv`) no selector names, so the file cannot hold them (O5); each row adds `qos_axes`, which `replay` publishes with. Versions 1 and 2 still read |
| `record --on <rule>` | the same, judging zk2 | the state preamble is each owner's S4 GET (All + Latest, R6's discards dropped); `invalid-payload`, `qos-mismatch`, `origin-down` and `alert-firing` judge v1 and are refused (exit **2**); `doctor` is FJ6's |
| `pub --from ndjson` rows with `"qos"` (a profile name) | `"qos_axes"` (`priority/congestion/reliability[+express]`) wins over `"qos"` | `echo --format ndjson \| pub --from ndjson` publishes a foreign row with the QoS it was seen with. A row whose key a zk2 service owns is refused and counted (P3), and a pipe of only such rows is refused without opening a session |

Report families: `gen-plan` and `gen` (the plan and the run's totals), `serve`
(`call` rows and a `summary`), and `bench` re-cut (`repliers`,
`refusals`, `presence`, `clock: "round_trip"`).

### `acl gen` compiles zk2's grants (#612, FJ7)

`acl gen` is zk2's now: spec §11's three grant shapes (Own, Consume, Call),
compiled from the contracts and an enrollment into a router's
`access_control` block, under either posture, with a constrained face when
asked. v1's planner (RFC 09 §3's role matrix over registry slices, and the
RFC 09 §4 face over `exposure` markers) is gone from `main`; the `v1` branch
keeps it.

| v1 | zk2 | Notes |
|---|---|---|
| an enrollment of `[[principal]]` `cn`/`user` + `role` + `origin`/`machine_id`, `[fleet]` | `[[principal]]` `user`/`cn` + `services`/`archives`/`tools`; `[[service]]` (`address`, `implements`, `bindings`, `calls`), `[[archive]]` (`records`, `peers`), `[[tool]]` | a v1 enrollment does not load: exit 2 naming the unknown field. `examples/zk2/acl/` holds two |
| `--registry <dir>` narrowing the planes and the write set | `--contracts <path>` (authoring files, a directory, a `.history` root), required for every binding and call | the plan names the revisions it was compiled from; regenerate on every revision (§11.2) |
| `default_permission: deny` always (a face: allow) | `--default-permission deny\|allow` (alias `--posture`), default deny | under allow, every grant compiles into denies of its complement, and every principal is denied queryables in the admin space (#684) |
| `--allow-zid-subjects` | — | a `zid` principal is refused, with §11.3's reason: exit 1 |
| `--face constrained --link-protocol … --link-interface … --link-interval …` | `--face constrained --attach client\|south-region --far <principal> [--region <name>]` | the far principal's policy carries the `@zk` and `@stream` denies; a south region adds `gateway.south` and the declarations a far router needs; `--attach router` is refused (exit 2): its key strings cross |
| rule rows with `purpose` | rule rows with `grant` (`own`, `fan_in`, `fan_in_reply`, `consume`, `history`, `presence`, `call`, `contracts`, `deny_write`, `deny_read`, `deny_receive`, `deny_admin_space`, `face_declarations`, `face_presence`, `face_stream`) and `holder` | every rule names the grant it instantiates and the fact it exists for (`cite`) |
| subject rows with `role` | subject rows with `runs` | |
| the plan's `base`, `registry`, `downsampling` | `namespace`, `contracts`, `face`, `gateway` | |
| check findings `unknown_cn`; `interest_probe` | `unknown_identity` (a CN or a user), `gateway_differs`; no `interest_probe` | |
| explain `via[].purpose` | `via[].grant` | |

### `doctor` judges a zk2 deployment (#612, FJ6)

`doctor` is zk2's now: thirteen checks of a deployment against the core, each
a question whose finding is the *yes*, each answered in the judgement shape —
a finding, clean with its evidence, unobservable with what stood in the way,
or not asked. The deployment is read through a session in its namespace
(`--namespace`, alias `--base`); the routers' admin space and the presence
domain through one in no namespace. v1's checks are not the doctor's any more:
the slice diff, describe coverage, schema drift by registry, the listen phase,
fields, kind and budget live on only as `check conform`'s projection, and leave
with it.

| v1 | zk2 | Notes |
|---|---|---|
| `doctor --registry <dir>` | `check conform <producer> --registry <dir>` | the served-vs-declared diff is conform's; the doctor reads no registry |
| `doctor --for <SECS>` | — | the listen phase (payloads, QoS, unregistered traffic, rate, kind, fields) is conform's `--for`; a zk2 subscription is `watch` |
| `doctor --deep [--sample N]` | `doctor --deep` | now asks `state-stamp-foreign`: each owner's state GET, every reply's stamp against the owner's session (S1–S2) |
| — | `doctor --grace SECS` | the two presence reads split-brain and token-missing compare (default 2 s) |
| — | `doctor --presence-budget N` | what `presence-over-budget` judges the domain's token count against (default 10000) |
| — | `doctor --check ID … \| --skip ID …` | ask only some checks; the rest read `not_asked`, which neither passes nor fails |
| `doctor --fail-on error\|warning`, default: always 0 | `doctor --fail-on error\|warning`, default **warning** | exit **1** on a finding at or above the floor; an info finding never fails |
| a run that judged nothing: exit 2 | an empty scope, or a check left unobservable, with no finding at or above the floor: exit **2** | a wrong namespace or endpoint is never green; a pre-run failure is the reserved 2 too |
| findings as rows (`finding`), coverage counts on the envelope | one `check` row per check: `check`, `section`, `verdict` (`answer`: `established`, `not_established`, `unobservable`, `not_asked`), `findings`, `unjudged`; `scope` and `unobservable` on the envelope | a finding is `severity`, `check`, `subject`, `evidence` |
| `doctor --transitions` | `doctor --transitions` | one baseline line per check asked; firing on a finding, ok when clean, unobservable otherwise |
| `watchdog --rule 'doctor <v1 id>'`, `record --on 'doctor …'`, `export --doctor-every` | the same, over zk2's ids | the rule's doctor runs in `--base`, through a second session; a run asks only the checks its rules name |

The checks, and what each enforces:

| id | the question (the finding is the yes) | spec |
|---|---|---|
| `split-brain` | do two instances of one service hold one interface's token past the grace period, with two exposing an exclusive resource? | §6 |
| `binding-unsatisfied` | does a role's binding select no provider visible to this reader? | §3.2 R5 |
| `contract-drift` | do providers of one interface serve revisions the classifier calls review or breaking against each other? | §9.8 |
| `contract-unavailable` | does a descriptor name a revision no holder serves verified? | §8.4 |
| `descriptor-invalid` | does a descriptor fail the descriptor check (a D-code)? | §3.3 |
| `token-missing` | do an instance's tokens disagree with its descriptor? | §8.1 |
| `presence-over-budget` | does the presence domain hold more tokens than its budget? | §8.3 |
| `storage-on-state` | does a router storage answer on an owner's state keys? | §4.2 S4 |
| `archive-unaligned` | does an archive serve keys its alignment has not confirmed? | §4.4 |
| `state-stamp-foreign` | does an owner answer its state with a stamp that is not its own? (`--deep`) | §4.2 S1–S2 |
| `shm-memlock-low` | is this host's `RLIMIT_MEMLOCK` below what a shared-memory pool needs? | §7.4 |
| `admin-unreachable` | does no router answer the admin space? | §4.2 |
| `router-version-skew` | do the routers run different zenoh versions? | App. B |

v1's check ids are not the doctor's any more. `check conform` and `field`
still report the ones they project (`slice-parse`, `slice-sync`,
`describe-totality`, `schema-drift`, `stale-state`, `payload-undecodable`,
`payload-invalid`, `qos-observed-mismatch`, `unregistered-traffic`,
`rate-over-declared`, `cardinality-over-declared`, `field-*`, `kind-mismatch`,
`budget-exceeded`); the ones only the doctor filed (`introspect-coverage`,
`describe-missing`, `unstamped-state`, `storage-coverage`,
`timestamp-stamped-elsewhere`) are gone from `main`. `admin-unreachable` and
`router-version-skew` keep their spelling with zk2's meaning. The `v1` branch keeps the v1 doctor whole.

### FJ5 — acting and reading through a contract (#612, FJ5)

zk2's acts and reads, each aimed at an address, an interface revision and one
resource of its contract, through the zk2 runtime's own client and consumer in
the deployment's namespace. `service call` and `retire` are gone; `get` keeps
its raw form and gains a resolved one beside it.

| v1 | zk2 | Notes |
|---|---|---|
| `service call <origin> <producer> <procedure> [--body] [--param k=v]` | `call <system>/<service> <iface>[@fp] <operation> [JSON\|@FILE\|-] [--param name=value]` | the request is encoded as the operation's type (JSON or CBOR, protobuf from JSON through the bundle's descriptor set, raw bytes); one address is called `BestMatching` + `None`, and only an idempotent operation is retried (`--retries`, after silence) |
| `service call '*' …` (+ `--i-know` for an unknown procedure) | `call '*/tc' …`, or a `--param` left out | a fan-out (`All` + `None`) only to an operation declaring `fanout = "allowed"`; any other is refused before anything is sent (exit **2**), and no flag moves it |
| `service call --trace [--for]` | — | dropped with `service call`: the trace window attributed by the v1 registry's declared chain |
| `service call --attachment`, `--raw`, `--no-validate` | — | the contract decides the encoding; the request is not checked against its JSON Schema (the owner refuses what does not decode) |
| a call's silence: `exit 2` and a paragraph | `answer: "silent"`, `silence.presence` | `present`, `instance_only`, `no_token_visible` (what *this reader* could see: a refused presence read is empty too, spec §8.1 0.8), `unknown` (a read that may be incomplete) |
| — | a fan-out's `replies` | repliers by key (rows), envelopes unattributed (`refusals`), `presence.unheard` (token holders that sent no value), `possibly_partial` per replier with a declared summary |
| `get <selector>` | `get <selector>`, unchanged | raw: a wire selector on a session in no namespace |
| — | `get state <system>/<service> <iface>[@fp] <state> [--param]` | resolved: the owner's current state (target All, consolidation Latest, S4); silence is exit **2**, never "no value" |
| — | `get state … --last-known <archive>` | an `archive.v1`'s answer (S5), one key at a time: `reading: "last_known"` in every format, with `confirmed` and the type identity |
| — | `watch <address> <iface>[@fp] <resource> [--for] [--count]` | a stream, state or event resource, every sample decoded through the contract; R6's discards and the lag counted apart; exit **2** when nothing arrived |
| `retire <key> [--qos] [--i-know]` | — | a tombstone has no zk2 meaning a tool may send (P3); `check retired` is a different verb and stays |
| `pub <key> <body>` | `pub <key> <body>` | a key a zk2 service owns (`…/zk2/<system>/<service>/…`) is refused, exit **2**, not overridable; foreign keys are written as before. `--from ndjson` refuses such a row and counts it |
| `replay <file>` | `replay <file> [--namespace NS]` | `--namespace` publishes through a session in `NS`, every key moved from the capture's base (spike S13); a zk2 service's own key replayed where it runs — as recorded, or into the capture's own namespace — is refused and counted unless `--i-know` (P3) |

Report families: `operation` (a call; v1's `call` family stays with
`config`'s read-back) and `state`; `watch` streams `sample`, `discarded`,
`lagged` and `summary` rows with no envelope, and a typed `--format json` is
refused, as on every stream. `--timeout` on the zk2 verbs also bounds a state
GET and a call; a call given none waits its operation's `timeout_ms`.

### FJ4 — the inspection nouns speak zk2 (#612)

`main` is the zk2 line; nothing is released from it until FJ9, and fixes to
the v1 tool ship from the `v1` branch (0.14.x). This chunk replaces v1's
registry nouns with zk2's: presence (instance and interface tokens),
descriptors and contract bundles, read through a session opened **in** the
deployment's namespace (decided 2026-10-08) — `--namespace`, with `--base`
as its alias and the context's `base` as its rung. Raw verbs and the admin
space stay un-namespaced. No aliases and no shims, as with #307: the v1
spellings below are gone, and each row names where its question went.

| v1 | zk2 | Notes |
|---|---|---|
| `topic list [--producer] [--class] [--type] [--deprecated] [--watch] [--budget]` | `iface list`, `iface show <iface>` | a zk2 interface's resources are its contract's (`iface show` lists them with kinds, types, QoS and fan-out); the cardinality judgement is `doctor`'s (FJ6) |
| `topic info <key>` | `iface show <iface>`, `schema show <iface> [resource]` | a key's meaning is its contract's resource; resolved decoding of one sample is FJ5's `get` |
| `node list [--verbose] [--watch]` | `service list [--system S]` | instances from their instance tokens, interfaces from tokens and descriptors side by side, the tokenless set (U22) from descriptors; a timed-out read says *possibly incomplete* |
| `node info <origin>` | `service show <system>/<service>` | the descriptor as served; exit **2** when presence shows no instance |
| `base list [--watch]` | `namespace list` | reads `**/zk2/*/*/@zk/instance/*` from a session in **no** namespace; the bus root is `(empty)`, selected with `--namespace ''` |
| `service list [--producer]` | `service list`, `iface show` | a procedure is an operation resource of an interface |
| `service info <producer> [procedure]` | `iface show <iface>`, `schema show <iface> <resource>` | an operation's request, response, error and summary types, `fanout`, `serving` and `idempotent` |
| `service call …` | `call` (FJ5, above) | |
| `interface list` | `iface list` | |
| `interface show <type> [--schema] [--full]` | `iface show <iface>[@fp]`, `schema show <iface> [resource] [--full]` | schemas come from the revision's bundle — `--contracts` or retrieved from its holders (spec §8.4) — never from a served `describe` |
| `schema show <producer> [--type T] [--full]` | `schema show <iface>[@fp] [resource] [--full]` | protobuf artifacts shown as their messages and enums; a resource named implies its documents; exit **2** when the revision cannot be had |
| `registry export\|diff\|lint\|lock\|migrate\|infer` | the contract CI binary (`zk2 contract lint\|fingerprint\|bundle\|compat\|check-history`) and `compat` | contracts are authoring files with a `.history`; the compatibility gate is `compat <old> <new>` here and `zk2 contract compat` in CI |
| `registry consumers\|impact <subject>` | `iface show <iface>` (its consumers), `graph` | consumers are the roles descriptors declare (R3), never admin-space subscriber declarations |
| — | `graph [--dot]` | the binding graph from descriptors and tokens (R3): an edge per binding that selects a provider present now, the edges the runtime computes; `--dot` is Graphviz, not a `--format` |
| — | `compat <old> <new>` | each side a `*.toml`, a `*.bundle.json` or `<iface>[@fp]`; exit **0** compatible, **1** review or breaking, **2** no verdict |

New bus flags on the zk2 verbs: `--namespace NS` (alias `--base`, env
`ZENCTL_BASE`), and `--contracts PATH` (repeatable: an authoring file, a
directory of them, or a `.history` root) on `iface show`, `schema show` and
`compat` — a revision held there is never retrieved, and a question it
answers alone opens no session. `namespace list` takes neither.

Exit contract: a zk2 `show` asked about something nothing on the bus
answers for — a service presence does not show, an interface nobody
provides, requires or describes, a revision no holder serves — is the
reserved **2** (`exit::Unanswered`, a sibling of `NoSession`). `check
retired` moved with its ledger out of the retired `registry` module; its
spelling and exits are unchanged.

Completion offers the service addresses, interfaces and namespaces the last
presence read and `namespace list` saw, per namespace, from
`zk2-names.json` in the context's cache directory (`cache clear` removes it).

## 0.12.0 (2026-10-06) — config speaks RFC v1.50, and principals on a face

### config speaks RFC v1.50

The configuration verbs catch up with RFC 05 §5.1 v1.50 (marcpardo/zenkey#518,
#560). One argument became optional; nothing that worked before stops.

| Invocation | Before | Now |
|---|---|---|
| `config set … --token T` | unknown flag (exit 2) | joins pending change `T`: the group rides its window and is confirmed, cancelled or rolled back with it; a reach group still asks for a yes, the prompt naming the window it joins |
| `config set … --token T --confirm S` | — | exit 2: a joining change takes the pending change's window |
| `config persist <o> <p> <r>` (no token) | exit 2: `<TOKEN>` required | persists the read-back's `last_change`, and says which on stderr; exit 2 when there is none (naming a pending change, if one is waiting to be confirmed) |
| `config confirm`/`cancel`/`extend`/`persist` output | the reply drawn as a generic call reply (JSON in the table) | the read-back after the act, drawn as `config get` draws it — `parameter` rows, `pending` and `last_change` rows in NDJSON |
| `config get`, `config set` | — | a `last_change` row (NDJSON) and `last change <token> on <groups>` on the table's head line, when the producer serves one |

### user principals, and principals on a face

For a per-operator write grant on a constrained face (marcpardo/zenkey#529,
RFC v1.49; zenoh-modem#153). No spelling moved.

| Invocation | Before | Now |
|---|---|---|
| `acl gen` with a `[[principal]]` carrying `user = "…"` | exit 2: `unknown field user` | planned: the subject carries `usernames: ["…"]` |
| `acl gen --face …` with `[[principal]]`s in the enrollment | every principal silently ignored | a `user` console or watch is planned onto the face (its own subject on the face's transport, repeating every face deny); every other principal is refused by name — **exit 1** |
| `acl gen` with a `writes` pattern narrower than its declared write (`modem/config/rf0/air/set` under `config/{device}/{group}/set`) | a dead `writes-…` allow, and a `grant_matches_nothing` note claiming it was undeclared | no allow; a `grant_cannot_carve` warning naming the declared write — grant the write as the registry spells it |
| `acl gen --explain <user> …` | `principal … is not enrolled` | resolves the principal by user |
| `acl gen --check` against a subject with `usernames` the plan carries | `subject_unplanned_property` | compared: `subject_differs` when the names differ, nothing when they agree |

The table renderer's `bound by` column names every property a subject is
bound by (`user ops; link_protocols unixsock-stream`). An enrollment that
used to be reused for `--face` only for its `base` — a fleet's, with
certificate principals in it — now exits 1 with a refusal per principal:
give the face an enrollment of its own (`base`, and its operators).

## 0.11.0 (2026-10-02) — zenctl in production

Built for a production bus (marcpardo/zenkey#498). **Scripts should read
the tables below before upgrading**: no spelling moved, but several
invocations that used to write, or exit 0, now refuse with exit 2 or exit
on a judgement — that is the point of the release. The session is a Zenoh
client by default; `--version` names the commit it was built from.

### The session stops being a peer (chunk DQ)

Three defaults changed, all in the session every verb opens (epic
marcpardo/zenkey#498, chunk DQ). No spelling moved; the exit contract gained
one row.

**The session is a zenoh client** (marcpardo/zenkey#501). It was a peer:
a listener on `tcp/[::]:0` on every interface, gossip on, and a mesh that
learned a laptop's locator and opened links to it. It now holds no listener
and gossips nothing. `--listen` (or a context that listens) still makes it a
peer, and a `--zenoh-config` that states `mode` keeps its own.

**`--zenoh-config` no longer turns multicast on** (marcpardo/zenkey#502).
zenoh fills every key a file leaves out with its own default, and its
default is multicast *on*, so a file holding only `connect.endpoints` used
to scout. Multicast and mode now follow the file only where it names them
(`scouting.multicast.enabled`, `mode`); `--scouting` still wins over both.

**A typo or a dead router is no longer an empty bus** (marcpardo/zenkey#503).
An endpoint that does not parse is refused by name — the missing `tcp/` in
its own sentence — where it was silently dropped (and, with a config file,
the file's endpoints were dialled instead). A router that does not answer
fails the session, because a client does not open onto nothing. Both exit
**2**, for every verb, `pub` and `retire` included: a session that never
opened asked nothing and attempted nothing. A verb holding `--registry`
dirs still answers from them and says so (#196); with no endpoint named at
all, that note now appears where the old peer session ran silently against
nothing.

| before | now |
|---|---|
| `zenctl echo 'prod/v1/**' -c tcp/r:7447` holds `LISTEN *:<port>` | holds no listener (a client); `--listen` for a peer |
| `--zenoh-config z.json5` (no `scouting` key) joins `224.0.0.224:7446` | multicast off unless the file states it, or `--scouting` |
| `--zenoh-config z.json5` (no `mode` key) opens a peer | opens a client; state `mode` in the file to keep a peer |
| `-c 127.0.0.1:7447` (no `tcp/`) → "no live producers", exit 0 | `Error: connect endpoint "127.0.0.1:7447": has no protocol …`, exit 2 |
| `-c tcp/127.0.0.1:1` (nothing listening) → empty answer, exit 0 | `Error: failed to open the Zenoh session`, exit 2 |
| `pub … -c tcp/127.0.0.1:1` → `published`, exit 0 | exit 2, nothing published |
| no endpoint, no context, no `--scouting` → empty answer, exit 0 | "nothing to connect to: …", exit 2 (or the `--registry` dirs alone, with the note) |

### The write guards (chunk DR)

Every one of these used to write with no consent and exit 0; each now ends
in a refusal — exit 2, before a session opens wherever the input alone
decides it — or asks the acknowledgement its verb already had. The
table below is the whole migration.

**`pub` refuses a wildcard key** (marcpardo/zenkey#504): `pub 'prod/v1/**'
x` printed `published` and reached every subscriber the expression
intersects. It is the blast radius `retire` already refused, and now one
refusal serves both (`zenkey_fleet::check_concrete`), not overridable. A
`pub --from ndjson` or `replay` put row on a wildcard is refused and
counted with the other refused rows (the closing line says "refused
row(s)", where it said "refused delete row(s)").

**A fleet `service call` whose procedure nobody could establish needs
`--i-know`** (marcpardo/zenkey#505): the forbidden-fanout guard ran only
when it found a declaration, so `service call '*' p reset --no-validate` —
or any `*` call during a degraded introspect sweep, or to a procedure the
registry does not declare — fanned out to every origin. `service call`
gains `--i-know` for exactly that; a declared (or defaulted) forbidden
fan-out stays refused, and so does a write under RFC 05 §5.1's `config/`
keys. The convention's reads — `introspect`, `describe`, a configuration
read-back — fan out with no registry, so `config get '*'` and `bench rpc
'*'` of introspect are unchanged. `bench rpc '*'` answers to the same
guard: an idempotent write declared forbidden-fanout is refused under `*`
even with `--i-know`.

**`replay` from the empty base onto the empty base needs `--force-base`**
(marcpardo/zenkey#506): two empty bases compared equal, so a base-less
staging capture republished onto a base-less production bus under its
original origins. `--dry-run` is unchanged. The base mismatch refusal
beside it exits 2, where it exited 1.

**`serve` on a wildcard, or with `--complete`, needs `--i-know`; `gen
--origin <host>` needs `--i-know`** (marcpardo/zenkey#507): a mock that
answers real GETs, and a generator that publishes as a real host, are
decisions about a bus. `serve` gains `--i-know`; `gen` reuses the one it
had, which now means "this traffic lies on purpose" — about its body
(`--fault`) or its sender (`--origin`). `gen --dry-run` asks nothing. The
`--complete`-on-`@rpc` refusal exits 2, where it exited 1, and `--i-know`
does not move it.

**`config set --confirm` with no read-back asks for the yes**
(marcpardo/zenkey#508): a reach change was asked about only when the
read-back said "reach", so under `--no-validate` — or when the read-back
met silence — a windowed change went out unasked. With no read-back the
class is unknown, and a change with `--confirm` is a reach change's shape,
so it now needs `--yes` from a script (or a terminal's yes). Without
`--confirm` nothing changed: RFC 05 §5.1 has the producer refuse a reach
change that carries no window.

| 0.10.0 | 0.11.0 | to mean it |
|---|---|---|
| `pub 'prod/v1/**' x` — exit 0, delivered | exit 2 | not overridable: name the concrete key |
| `pub --from ndjson` put row on a wildcard — published | refused and counted, exit 1 | not overridable |
| `service call '*' p proc --no-validate` — fanned out | exit 2 | `--i-know` |
| `service call '*' p proc`, `proc` undeclared or no slices served — fanned out | exit 2 | `--i-know` |
| `service call '*' p config/<r>/<g>/set --no-validate` — fanned out | exit 2 | not overridable: name one origin |
| `bench rpc '*' p proc --i-know`, `proc` a write declared forbidden-fanout — fanned out | exit 2 | not overridable: name one origin |
| `replay cap.zrec` (capture and target base both empty) — republished | exit 2 | `--force-base` |
| `replay cap.zrec` (capture base ≠ target base) — exit 1 | exit 2 | `--force-base`, as before |
| `serve 'prod/v1/**' x` — served | exit 2 | `--i-know` |
| `serve <key> x --complete` — served | exit 2 | `--i-know` |
| `serve <…/@rpc/…> x --complete` — exit 1 | exit 2 | not overridable, as before |
| `gen --origin h-…` — published as that host | exit 2 | `--i-know` (or `--dry-run`) |
| `config set … --confirm S --no-validate`, no `--yes`, not a terminal — sent | exit 2 | `--yes` |
| `config set … --confirm S`, read-back unanswered, no `--yes`, not a terminal — sent | exit 2 | `--yes` |

### Exit honesty (chunk DS)

**Three exits that said less than the run knew** (epic marcpardo/zenkey#498)
now say it, on the one contract in `src/exit.rs`.

`doctor` on a reachable bus with **nothing on it** — no producer holding an
alive token, no router answering the admin space — judged nothing, and
exited 0 even under `--fail-on error`: the coverage check compared 0 with 0.
It now exits **2**, under every `--fail-on` and without one, with the reason
in the report (`"unobservable"` in `--format json`, a silence note in the
table) and on stderr (marcpardo/zenkey#510). `doctor --transitions` reads
such a run as `unobservable` for every check. A run with anything in scope
is unchanged: findings are still output by default.

`watchdog --count N` exited 0 whatever its rules ended on. A bounded run now
exits **1** if any rule ended firing, else **2** if any ended unobservable,
else 0 — the transition stream is unchanged, and an unbounded run still
exits 0 (marcpardo/zenkey#511).

A producer, procedure path, config resource or group that is not a plain
chunk (RFC 03 §2) **panicked with exit 101** wherever it reached a key
builder — `service call h-… MyApp foo`. Every such argument (`service
call|info|list`, `config *`, `bench rpc`, `check probe|conform|schema`,
`schema show`, `topic list`, `registry export`, `blob list`, `gen`) is now
refused by clap: exit **2**, naming the argument and the grammar. `-` stays
the producer of a service-origin call; against a host or `*` it is refused
(2). `node info <hostname>`'s refusal moved from 1 to **2** with the other
refusals of input (marcpardo/zenkey#509).

| before | now |
|---|---|
| `doctor --fail-on error` on a bus with no producer and no router answering → exit 0 | exit 2, `unobservable: "nothing in scope: …"` |
| `doctor` (no `--fail-on`) on the same → exit 0 | exit 2 |
| `doctor --transitions` on the same → every check `ok` | every check `unobservable` |
| `watchdog --rule … --count N`, a rule still firing at the end → exit 0 | exit 1 |
| `watchdog --rule … --count N`, a rule ending unobservable → exit 0 | exit 2 |
| `service call h-… MyApp foo` (and every chunk argument) → panic, exit 101 | `error: invalid value 'MyApp' for '<PRODUCER>': …`, exit 2 |
| `service call h-… - introspect` → panic, exit 101 | ``Error: producer `-` stands for no producer chunk, …``, exit 2 |
| `node info myhost` → exit 1 | exit 2 |

### The operator surface (chunk DT)

What an operator meets first — the version line, the command list, the
README, a mistyped selector, an output file — said in their terms (epic
marcpardo/zenkey#498, chunk DT).

**`record -o` and `snapshot -o` refuse an existing file**
(marcpardo/zenkey#514). Both truncated it, so re-running yesterday's
command line during an incident destroyed yesterday's capture. An existing
regular file is now refused by name, exit 2, before any session opens —
`record --on` included, though its file is only written when a rule
fires. `--overwrite` replaces it; `/dev/null` and other non-regular paths
are written as they stand. The create is `create_new`, so a file that
appears meanwhile is refused too. `record` now opens its session before its
file, so a dead bus leaves no header-only capture behind.

**A base-relative selector under `--base` is hinted** (marcpardo/zenkey#512).
Wire verbs take wire keys (RFC 09 §5), so `echo 'v1/**' --base prod` was a
subscription to nothing, in silence. A typed selector or key whose first
chunk is `v1` and that does not sit under a non-empty base now gets one
stderr line naming the wire key it probably meant — `get`, `echo`, `rate`,
`field`, `record`, `snapshot`, `export`, `timeline`, `check expect`, `pub`,
`retire`. Nothing is rewritten, stdout is untouched, and `why` stays quiet
because its `key-parse` rung already says it.

**`--version` names the build** (marcpardo/zenkey#513): `zenctl <crate
version> (<git describe --tags --always --dirty>)`. The release tarball
carries its description through `git archive` (`export-subst`); a build
with neither git nor an archive behind it says `unknown`.

**The command lists speak to an operator** (marcpardo/zenkey#515). Every
short help line — `zenctl --help` and each noun's list — is one plain
sentence: no issue numbers, rule codes, RFC sections or capitals for
emphasis, at most 80 columns, checked by walking the clap tree. The
citations moved into the long help, where `<verb> --help` still prints
them.

**The README is an operator document** (marcpardo/zenkey#516): install,
the tested zenohd line, a secured-router quickstart
(`examples/prod.json5`, which a test opens a session through), the session
posture, the exit contract with a Nagios mapping, monitoring recipes, the
write guards, and every command — a test fails when a top-level verb goes
unnamed.

| 0.10.0 | 0.11.0 | to mean it |
|---|---|---|
| `record -o cap.zrec`, `cap.zrec` exists — truncated, exit per the run | exit 2, the file untouched | `--overwrite` |
| `record -o cap.zrec --on <rule> --pre S`, `cap.zrec` exists — truncated when the rule fired | exit 2 before arming | `--overwrite` |
| `snapshot -o fleet.zsnap`, `fleet.zsnap` exists — truncated | exit 2, the file untouched | `--overwrite` |
| `record -o new.zrec` against a dead bus — exit 2, a header-only `new.zrec` left behind | exit 2, no file | — |
| `echo 'v1/**' --base prod` — silence | the same silence, plus one `hint:` line on stderr | type the wire key, `prod/v1/**` |
| `zenctl --version` → `zenctl 0.10.0` | `zenctl 0.10.0 (0.12.0-…-g<commit>)` | — |

## 0.10.0 (2026-09-29) — the contract executed, and the second spelling

One new judgement and no moved spelling: a script written against 0.9.1
runs unchanged. **`check conform --producer P [--origin O] [--for SECS]
[--deep] [--junit PATH]`** (marcpardo/zenkey#222, RFC 13 §3) runs a
producer's registry as a conformance suite — one assertion per declared
surface, met / not met / unknowable, never folding the third into the
second. Every rostered origin is called (introspect and each concrete read
procedure; a write is never called), the doctor's checks are projected per
surface, and `--junit` writes the assertions with unknowable as *skipped*.
Exit 0 conforms, 1 violates, 2 unproven — on the one contract.

`zenctl` reads a registry file in either spelling RFC 08 v1.44 allows —
TOML or KDL (§5.1) — wherever it reads one: `--registry <dir>` takes
`registry/*.{toml,kdl}`, mixed file by file, and a producer's `introspect`
reply is read in the spelling its `Encoding` declares (`application/toml`
or `application/kdl`, §6; an undeclared reply is sniffed, anything else is
unreadable and named as such). **`registry export --as kdl`** is new: the
same document as `--as toml`, in the second spelling, one
`// ── <producer>.kdl` block per producer (marcpardo/zenkey#374). The
completion cache writes each slice as `<producer>.toml` or
`<producer>.kdl` by its spelling.

**`registry migrate --to kdl <dir> (--in-place | --out <dir>)`** is new
too (marcpardo/zenkey#374): the directory respelled, every `<stem>.toml` a
`<stem>.kdl` meaning the same document — unknown columns included — and
the `.lock` ledgers kept beside unchanged. Comments cross onto the nodes
they stood before; one written on or above a key is hoisted into its
node's leading block as `// <key>: …`, and the report counts them. All or
nothing: the source must lint, the result is staged, proven and linted
before it lands; `--out` refuses a non-empty directory and `--in-place`
removes each `.toml` only after every `.kdl` is written. A refusal exits 2;
a migration attempted and failed exits 1, as an act does. No spelling
moved; the exit contract is unchanged.

An `introspect` reply that answered and did not read is no longer drawn as
silence (marcpardo/zenkey#491, RFC 13 §3 O4): `node info` says
"introspect answered, slice unreadable (`<encoding>`: <first line>)" where
it said "no introspect reply", and its JSON producer row carries
`unreadable: {encoding, error}`, present only then, as does a
`node list --verbose` row, which says the same where it said "(no served
slice)" (marcpardo/zenkey#495); `doctor` without `--registry` counts that
producer as answered and files `slice-parse`; `check conform` holds its
`procedure/introspect` not met.

| 0.9.1 | 0.10.0 |
|---|---|
| — | `zenctl check conform --producer sysinfo --registry registry --for 10 --junit conform.xml` |
| — | `zenctl registry export --registry registry --as kdl` |
| — | `zenctl registry migrate --to kdl registry --in-place` |

## 0.9.1 (2026-09-29) — a fragment that pastes

`acl gen --json5` ends the `access_control` and `downsampling` blocks with a
member comma, so the printed fragment merges into a `zenohd` config as is
(marcpardo/zenkey#486). No spelling moved; the exit contract is unchanged.

## 0.9.0 (2026-09-27) — a noun for configuration, a face for a link

One new noun and one new flag family, and no moved spelling: a script
written against 0.8.0 runs unchanged. **`config get|set|confirm|cancel|
extend|persist`** (marcpardo/zenkey#473, RFC 05 §5.1) reads a resource's
served schema beside its values, changes one group typed against that
schema — the producer's own validator runs here, so a refusal reads the
same as it would on the wire — refuses a `reach` group without
`--confirm`, and asks before sending one (`--yes` for a script); `*` is
refused at the edge. **`acl gen --face constrained --link-protocol … |
--link-interface … --link-interval <SECS|none>`** (marcpardo/zenkey#475,
RFC 09 §4) plans one constrained face from the registry's `exposure`
markers instead of the enrollment's principals — the `access_control`
and `downsampling` blocks under a permissive default — and needs
`--registry`. `topic info` gains an `exposure` row. The exit contract is
unchanged.

| 0.8.0 | 0.9.0 |
|---|---|
| — | `zenctl config get h-3fa9c2d41b7e modem rf0` |
| — | `zenctl config set h-3fa9c2d41b7e modem rf0 radio frequency_khz=868100 --confirm 60` |
| — | `zenctl config confirm h-3fa9c2d41b7e modem rf0 <TOKEN>` |
| — | `zenctl acl gen --enrollment e.toml --registry registry --face constrained --link-protocol unixsock-stream --link-interval 60 --json5` |

## 0.8.0 (2026-09-25) — the watchdog reads the alert plane

One new rule and no moved spelling: a script written against 0.7.0 runs
unchanged. `zenctl watchdog --rule` and `record --on` accept
**`alert-firing <SEL> [<MIN-SEVERITY>]`** (#463): `firing` while any alert
document at or above the floor (`info | warning | critical`, default
`warning`) answers a per-tick GET under `<SEL>`, with the count and the
first alert in the evidence; `ok` at zero; `unobservable` when the ask
failed. A GET, not a subscription, so an alert already firing when the
watchdog starts is seen on the first tick. The exit contract is unchanged.

| 0.7.0 | 0.8.0 |
|---|---|
| — | `zenctl watchdog --rule "alert-firing v1/*/state/*/alert/* critical"` |

## 0.7.0 (2026-09-07) — the explorer suite, executed

Eight new observation surfaces and no moved spelling: a script written
against 0.6.0 runs unchanged. `snapshot` (+ `snapshot diff`, with
`--normalize-origins`/`--map`), `timeline`, `export`, `service call
--trace`, `record --on/--pre/--post/--every/--preamble`, `replay
--seed-state`, `registry consumers|impact|infer`, `registry lint
--allow-drafts`. And one row that was empty: `get` prints the responder's
HLC on a reply when the responder stamped it.

**`export` — a metrics surface that exports its own blind spots** (#228).
A root wire verb: `zenctl export --bind 127.0.0.1:9184` serves
`/metrics` as Prometheus text (RFC 13 §3 *Exporter obligations*, v1.34),
two families deliberately apart. **Observer and contract metrics**:
`zenkey_observer_dropped_total`, `zenkey_observer_evicted_total{population=
keys|retained_bytes|retained_age|unwatched}` (four lines, never summed),
`zenkey_observer_coalesced_total` (between two scrapes only the newest
value per series is exposed; the rest are counted), `zenkey_observer_
unstamped_total`, `zenkey_qos_judged_total` and `zenkey_qos_mismatch_total
{producer,subject}`, `zenkey_payload_verdict_total{verdict=valid|invalid|
not_validated}` (three lines, never a ratio; without `--validate` everything
is `not_validated`), `zenkey_doctor_finding{check_id,severity,subject}` and
`zenkey_doctor_info{state=not_asked|ran}`, `zenkey_scope_info{selector,
excluded}` naming the planes a wildcard cannot reach, `zenkey_registry_info
{state=loaded|not_loaded}`, `zenkey_series_suppressed_total{reason}`,
`zenkey_unregistered_keys`. **Key metrics from the contract**:
`zenkey_subject_<producer>_<literal chunks>[_<unit>][_total]` — name and
unit from the registry's `unit` and `kind`, never sniffed; every `{var}` a
label by its declared name; the declared `cardinality` bounds the
population and the refusals are counted. A series that stopped keeps its
labels and `zenkey_series_state{state=evicted|origin_down|retired}` and
loses its value line — absence is named, never a flat line; `quiet` is
judged only for `state` subjects against `ttl_s`; every series carries
`zenkey_key_last_seen_timestamp_seconds` (constant between scrapes, so an
idle scrape is byte-identical) and `zenkey_series_drop_exposed_total`.
Flags: the `SelectorArgs` (default `<base>/v1/*/**`), `--bind`
(non-loopback needs `--i-know`; `--listen` stays the transport's), `--validate` (2 decodes per key per
second), `--doctor-every SECS` (off by default — it costs the control
plane), `--max-series N` (10 000), `--once` (observe `--for` seconds, fold
once, print the `export` report through `--format`; `--prom` prints the
exposition instead and is refused with `--format`). Refused up front: OTLP,
histograms and summaries, push gateways and remote write. The HTTP server
is hand-rolled (`cmd/export/http.rs`): `hyper` is not in zenctl's graph and
one route does not earn a framework; the switch point is a second endpoint.
**`record --on <RULE> --pre <SECS>` — trigger capture** (#218; RFC 13 §4.1
version 2). New flags on `record`, no moved spelling: `--on` (repeatable,
the watchdog's rule vocabulary; requires `--pre`), `--pre <SECS>` (the
retained window's age budget), `--post <SECS>` (default 10), `--every
<SECS>` (the one period flag, default 1), `--preamble
absent-from-window|full|none` (default `absent-from-window`). With `--on`
the verb arms instead of records: nothing is written until a rule
transitions to `firing`, and then one `.zrec` version-2 file carries the
state preamble (a bounded GET on the state-class projection of the watch
set — the header names what it could not fetch), the pre-roll at its real
`t`, the trigger record where it fired, and `--post` seconds more. `--for`
keeps its passive-window meaning — give up after this long, exit 0 with a
silence note (a rule not firing is not a finding, RFC 05 §3.1) and no
file; `--count` stays the post-roll's stop bound. The report says the
pre-roll covers only the watched selectors (O5), how much of `--pre` the
ring could give, and the ring's two eviction kinds apart (O6).

**`replay --seed-state`.** A version-2 capture's preamble rows are skipped
by default and said per row — ndjson `{"row":"would","would":
"skip-preamble",key,reason}`, table `would skip <key>  (preamble — …)` —
with the closing count "preamble rows skipped: N (--seed-state to publish
them)" (RFC 13 §4.2: re-stamped state-at-capture-start republishes a
snapshot over the live fleet). `--seed-state` publishes them, counted as
seeded apart from the observed rows. A trigger record is announced where
it fell and never published. `timeline --from` counts preamble rows it
did not place.
**`registry infer --from <selector|capture.zrec> --for SECS --out DIR` —
draft a registry from the wire, marked as a draft** (#225, RFC 08 §6.1
v1.34). The registry is the adoption cliff: a fleet without one gets nothing
from this suite's best half, and hand-writing two hundred entries is why it
never gets one. This verb watches a selector for `--for` seconds (default
60; `--from` defaults to `<base>/v1/**`) or reads a `.zrec` capture under
its own base, and writes one `<producer>.toml` per producer seen, a
`types.toml` with inferred JSON Schemas and their `schemas/*.json`
sidecars. Every file carries `draft = true`, `compat = "none"`, no `since`
and a header saying every field is a guess; `zenkey-build` **refuses** the
marker until a review removes it, and `registry lint --allow-drafts <dir>`
closes the loop meanwhile. `{var}`s come from sibling structure and
per-origin populations (the heuristic and its six named failure modes are
in `zenkey_fleet::model::infer`'s doc; each rides the entry it produces as
a `#` comment), units from RFC 08 §4's suffix rule, `rate` and a `ttl_s`
hint from counts over the window, `cardinality` from the largest
population one origin published — and every field the observation could
not establish is **absent**, never defaulted. Observed QoS is a comment
and never a field (writing it would launder a current publisher bug into a
contract); the one `qos` written is the alert family's `"alert"`, which
RFC 08 §5 requires and the entry says so. `--out` must not already hold any
file the run would write: refused whole, exit 2, before a byte is written.
`--app` names the owning application (default `"unknown"`); `--max-keys`
and `--max-paths` bound the observation (O6) and the report states what
each refused. Family `registry-infer`: the ndjson rows are the subjects
and types, each naming the file it lands in.

**`registry lint --allow-drafts`** admits `draft = true` files as a build
with `Config::allow_drafts(true)` would; each draft is still a warning.

Two new verbs under the `registry` noun and no moved spelling (#224).

**`registry consumers <target>` — who declares a reader of a subject.** A
join over the admin space: every declared subscriber and querier with its
verbatim keyexpr, related to the target by key algebra (`exact` <
`narrower` < `wider` < `intersects` < `total`), one row per declaring
session on the admin `sources` (reported-only when they name none), joined
to the origin its alive token attaches (#131) and the topology's `whatami`.
`<target>` is `<producer>/<subject-path>` resolved through the slices to
the family's wire selector, or a raw key/selector (anything with `*`/`@`,
or starting at the base or `v1/`). The honesty is the product: an admin
space that does not answer is `admin: not_available` with no rows — *not
asked*, never an empty set (RFC 13 §3 O4); a declaration is not proof of
use; a `**` declaration is `total` and flagged `total_wildcard` rather than
read as a consumer of this subject; the tool's own session appears and is
named `(this zenctl session)`; the answering admin spaces are counted. It
is not matching status (RFC 12 §9), and the render corpus greps the
family for "matching", "listening", "unmatched" and "no consumers".

**`registry impact <producer>/<path>` — the blast radius of changing one
declared subject.** The consumers above, plus the RFC 04 §2 storage
coverage row (made only when an admin space answered — an empty storage
list would read "uncovered"), the distinct sessions declaring a publisher
or queryable on the family, and the `[[deprecated]]` ledger entry. A path
that survives only in the ledger still resolves, class wildcarded.

Families `registry-consumers` and `registry-impact`; rows tagged
`consumer` and `coverage`; the admin discriminator rides flat in the
envelope (`admin`, `answered`, `nodes`).
**`service call --trace [--for SECS]` — call → effect, the RPC trace
window** (#215). RFC 05 §3's long-running idiom is a declared causal chain
— `GET @rpc/<p>/artifact/request` → `state/<p>/artifact/<kind>` →
`events/<p>/artifact/<ulid>` → `@blob` — and nothing followed it: you
called a write procedure and then hunted three panes for what it did. With
`--trace` the call keeps a window open on the called origin (default 10 s)
and lists, after the reply, every sample observed there: Δ on the arrival
clock always, Δ on the HLC against the reply's where both are stamped (the
stamper named — `self`, `foreign:<id>`, `unattributable:<id>`), each
tagged `declared-chain` (the registry refines it under the called producer
and it shares the procedure's first chunk — a **naming heuristic**, and the
report says so in a fixed `chain_rule` field), `same-origin, not declared`,
or `same-origin, registry not loaded` (unjudgeable is not undeclared, O4).
Other origins are a count and a few keys in a *concurrent, not attributed*
lane, never rows. **Subscribe, then call, then hold** is the order and the
report pins it (`subscribed_before_call`): a window opened after the call
would turn "not asked" into "no". The wording is *observed after the call*
throughout — never *caused*; no edge, no arrow, no trace-id attachment.
`**` never crosses an `@`-chunk, so the `@blob` bytes are outside the
window and the report says so rather than widening. Not a verb of its own:
one act, one spelling. `--trace` with `*` exits 2 (a trace attributes to
one origin). The exit code stays the call's — what the window saw is an
observation, not a judgement. A zenctl-level smoke against `gen
--serve-describe` shows naming attribution only: the generator never
publishes *after* a reply, so the ordered chain is pinned by the engine's
bus test (`zenkey-fleet/tests/trace.rs`). Not in this cut: the zengui hook
(`SendForm.trace`, an Effects section) is named and left for the GUI.

**`timeline` — the fleet timeline, and deliberately no edges** (#216).
A new wire verb at the root. `zenctl timeline <SEL>… --for <SECS>
[--order arrival|hlc]` watches the selectors for the window and emits one
merged ordering of everything seen, partitioned into lanes per
origin/producer, with the clock stated per report and the stamper(s) per
lane. Every ndjson row carries `order_by`, so a line cut out of the
stream still says which axis its `pos` is on. Under `--order hlc` the
envelope carries the claim the axis can make (RFC 09 §5.1 O7): one
stamper is that node's happened-before; several are skewed wall clocks;
an empty axis claims nothing. Unstamped samples get their own lane on
the arrival axis and **cannot be placed on the HLC axis at all** — the
engine's `Placed<HlcAxis>` refuses them, and the report counts the
exclusion. Drops render as breaks at their arrival position and as a
total with no position on the HLC axis. The per-publisher
sequence-number lane is reported *unavailable* on this zenoh (no
`SourceInfo` reaches a subscriber), never empty. `--from <FILE>` reads a
`.zrec` through the same projection under the capture's stated base, and
the engine's identity test is what makes "the same window from the
file" a claim. No line is ever drawn between lanes: a merged ordering
shows when things were seen on which clock, never that one caused
another.

**`snapshot` — a fleet moment you can keep, verify and diff** (#219,
RFC 13 §4.4). A new wire verb off the root, no spelling moved. `zenctl
snapshot [SELECTOR] --out fleet.zsnap` runs one fan-in GET per selector
(the `--origin/--class/--producer` composition every watcher has), folds
the replies per key last-writer-wins, and writes one row per key: the
exact payload as base64 `bytes`, whose clock stamped it (`stamper`, O7),
the registry rung (`registration`, the `topic info` vocabulary — including
`registry_not_loaded`, which is not `unregistered`), the three-valued
`verdict`, and who **holds** it — `live {origin, answered_by}` (its origin
held an `alive` token during the collection, and whether the replier was
the stamping entity), `storage_only {origin}` (a value answered, nobody is
saying it now) or `unattributed {reason}` (`--no-roster`, or a key that
names no origin). The header states the **collection span**: a fan-in GET
is collected *over* a span, never at an instant, and every rendering of a
snapshot says so. `--max-replies` bounds what is kept; what the bound cost
rides the header as `elided`, beside `superseded` (LWW losers) and
`errors`. **Exit 0** wrote the file; **exit 2** nobody answered — silence
is not a snapshot, and no file is written for it (`exit.rs`).

`zenctl snapshot diff a.zsnap b.zsnap` opens no session. Rows tagged
`added | removed | changed`, a `changed` row carrying only the facets that
moved (`value` or `bytes`, `verdict`, `registration`, `holder`) with both
stamps; the envelope carries both headers whole. **Exit 0** identical,
**1** they differ (a difference *is* the finding), **2** a file could not
be read — through the one judgement projection, never a hand-rolled
match.

**`snapshot diff --normalize-origins` — two deployments, one diff** (#220).
"It works in staging" is unfalsifiable on a bus until two fleets can be
compared subject by subject; RFC 03 §1.1 makes that possible, because
publishing identity sits at one fixed base-relative position. The engine
profiles every host on both sides and plans the alignment on three kinds
of evidence, in order and never by guessing: an explicit `--map A=B` (a's
origin = b's; repeatable, requires `--normalize-origins`, refused at the
edge when it names an origin the files do not hold), the `source` label
the health/sensor documents carry (RFC 06 §6.2) when it is verified —
`host_id` is the origin it sits under — and unique among the unpaired on
both sides, and a producer set unique on both sides. `b` is then read
through the plan (origin chunk, base, holder, the bridge document's
`host_id`) and compared as before, and the diff **rolls up per subject**:
one `subject` row per subject across every origin — "`state/sysinfo/health`
differs on 2 of 2 origin(s); `state/logs/rotated` 1 only in a" — with
one example key change; subjects identical everywhere are counted, not
listed. Every pair rides `origin_map` with its evidence (`explicit` /
`label <source>` / `producer set`); two deployments' clocks are not
compared, so a stamp that moved alone is not a change here. **Exit 0**
identical, **1** they differ, and **2 — refused**: an origin the plan
could not pair is listed as an `unmapped` row with the count it failed on
("label `node` claimed by 2 origins in b; producer set {sysinfo} shared by
2 origins in b"), the comparison is *not made* — no `added`/`removed`/
`changed`, no roll-up, the word is NOT COMPARED — and the report still
goes out so a script sees exactly what to `--map`. A diff that compared
around an origin it could not place would be confident nonsense; "I
cannot map these" is the finding.

## 0.6.0 (2026-09-06) — the generators, and three rows that name a host

Two new verbs and no moved spelling: a script written against 0.5.1 runs
unchanged. Besides the two generators below: `interface show --schema`
names both hosts of a schema disagreement instead of recomputing one over
producer-keyed rows (#410); `call` and `check probe` print *stopped early*
under a partial page and a caveat when the cursor is null (RFC 05 §3.2,
#424); `topic info` gains a `kind` row (RFC 08 §2 v1.32, #422); `doctor`
carries `kind-mismatch` and, under `--deep`, `budget-exceeded` (#391);
`registry export --as toml` keeps a producer's `[budget]`.

**`acl gen` — RFC 09 §3's grant matrix, generated** (#392). A new `acl`
noun with one verb. `zenctl acl gen --enrollment <file.toml>` reads a small
TOML binding certificate CNs to roles (`host`, `catalog`, `console`,
`desired-author`, `watch`) and origins — given, or *computed* from a
machine-id with the RFC 06 §1 derivation, and refused when the two disagree
— and plans the router's `access_control` block: one rule per plane per
host because `**` never crosses `@rpc`/`@media`/`@blob` in inclusion
(fact 1), the catalog spelled on its own because `*` never covers it
(fact 2), rules *and* subjects *and* policies (fact 3), every consumer's
declarations allowed by name (fact 4), and — the fifth fact, from the
reference deployment — a shared egress-only `interest-prop` rule on every
publishing policy, without which a peer-mode publisher publishes to
nobody. With `--registry`, the planes narrow to what host producers declare
and `no-remote-actions` denies exactly the declared write procedures;
without one, the plan says so. `--json5` writes zenohd's block (field for
field zenoh 1.10, a comment per rule naming its row and its fact), a foreign
schema that conflicts with `--format` the way `--dot` does. A refused
principal exits 1.

`--check --against <router.json5>` diffs the plan against the block a
router's config file carries, read through zenoh's own loader — the running
block is not observable, because zenoh 1.10's admin space serves no GET
under `config/**` — and exits 0/1/2 through the one judgement projection;
the interest-propagation probe is *not asked*, and the report says why.
`--explain <principal> <key> <message>` answers per direction with the rules
that decided, inclusion by zenoh-keyexpr, exit 0. Zid-bound subjects need
`--allow-zid-subjects`, because zenoh's own config says a ZID is not
authenticated.
**`storage gen` plans the router's storages from the registry** (#393) — a
new verb under the `storage` noun, no flag or spelling elsewhere moved.
RFC 09 §2 specifies class-driven storages whose `garbage_collection.lifespan`
must be ≥ the longest `ttl_s` in the registry, and the registry knows that
number; nobody computed it. `zenctl storage gen --deployment <file.toml>`
takes a small TOML — the base, the volumes with their plugin (and, for
`redb`, the per-volume history mode of §2.1 v1.28), and per storage a class
(`state | telemetry | events | catalog | catalog-pdns`, or a base-relative
`selector`) and a volume — and derives the rest: the selector (`@catalog`
explicit, because `*` never matches it), the `strip_prefix` as the literal
leftmost run, and the lifespan as ceil(max covered `ttl_s` × `gc_margin`),
with the computation shown.

It refuses what the router would refuse — replication on an all-mode volume
(§2.2), a volume nobody declared, a class the registry declares nothing
under — and emits the rest of the plan around the refusal, naming it. It
warns, citing the clause, where a caveat applies: overlapping selectors
(§2), `complete = true` off the replicated latest storage (§2.2, emitted as
`false`), retention that is the database's and not zenoh's (§2.3, influx),
`redb`'s mandatory retention in all mode (§2.1), a seed on a volatile volume
(§2.1). Without a registry every lifespan is §2.3's default and says so
(`slices_optional`, #210) — not asked is not empty.

Four ways out. The plan report in the usual three renderings (families
`storage-plan`, rows `volume` / `storage` / `refusal`); `--json5`, the zenohd
`plugins.storage_manager` block with every derivation and warning as a
comment beside the storage it concerns — a foreign schema, so it is a flag
of its own and conflicts with a typed `--format`, like `--dot` and `--as`
(#243); `--check`, a verdict verb comparing the plan with the storages the
admin space reports (family `storage-check`: missing, extra, a differing
`key_expr` / `strip_prefix` / `volume`, a `gc.lifespan` below the computed
minimum; exit 0 as planned, 1 a difference, 2 no verdict — an empty admin
sweep included, since a peer-only mesh is not a router running the plan);
and `--explain <key>`, which planned storage takes a key and why (family
`storage-explain`). `gen` alone is an act: 0, or 2 when every storage was
refused.

Deliberately **not** in the RFC yet: 09 §2's notes will say that this verb
emits the block with `lifespan` derived, and that sentence needs a changelog
entry and a header bump of its own. The verb's `--help` carries it meanwhile.

## 0.5.1 (2026-08-29) — what the fleet does not agree about

No command moved and no flag changed. Three behaviour changes, all of them
this tool saying something it used to leave out.

**`registry diff` no longer prints `agree` about a comparison it made
against one of several answers** (#399). The diff is computed from one slice
per producer, so against a fleet mid-rollout it was computed from one
arbitrary host's — and the producer that happened to match your checkout
read as clean. A split producer now marks `✗` and details both hosts and
both versions, the envelope carries `self_disagreeing`, and `--format json`
gains a `collapsed` key.

The key is **absent**, not `[]`, when the served side did not come off the
bus: a diff computed from `--registry` files never asked how many origins
serve each producer, and a note says so. Scripts keying on `collapsed`
should treat absence as "not asked", never as "the fleet agrees".

**Every registry-aware verb says when its answer came from a pick** (#399).
A new stderr note, beside the existing bus-versus-checkout one and worded to
be unmistakable for it: that one says the fleet disagrees with your
checkout, this one says the fleet does not agree with itself. It appears on
any verb that loads slices from the bus.

**`watchdog` reports a write failure where it happens** (#397). It used to
keep the first `io::Error` and answer for it after the run, because the
engine's emit callback could not fail — so the run went on ticking against a
consumer that had gone, emitting into a local variable. A closed pipe still
exits 0 (`| head -1` is not a failure of the checks) and any other write
error still exits non-zero, but both now **stop the run** at the failed
write instead of at the tick bound, which is what Ctrl-C already did and
what `doctor --transitions` has always done. The summary line is not printed
in that case: the run did not finish, and a count of the ticks it happened
to reach is not the summary of anything.

**`doctor`'s `schema-drift` finding names the host** (#398), as
`producer@origin (hash)`. And it fires in a case it previously could not see
at all: one producer served by two hosts at two different schema hashes —
a half-rolled-out sensor, which is the likeliest schema disagreement there
is. The `check` id and the finding's `subject` are unchanged; the hosts ride
in `evidence`.

## 0.5.0 (2026-08-25) — the command tree, the flags, and the exit contract (#307)

**This is a breaking change with no alias layer and no deprecation shims.**
The old spellings are gone, not warned about. That is deliberate: an alias
layer is a second tree to keep honest, and the whole point of the change was
to stop having two of anything.

### Why

Three vocabularies had drifted, each in a way you could only see by reading
the whole surface at once:

* **Depth meant nothing.** `topic echo` subscribed to live traffic while
  `topic list` read a registry document; `schema <producer>` was a noun that
  was also a verb, and `zenctl schema` with no argument exited 1 where every
  other missing argument exits 2. Meanwhile `expect`, `cutover` and `probe`
  sat at the root beside `get` and `scout`, sharing an exit contract with each
  other and nothing else.
* **One concept had four spellings.** A passive observation window was
  `--window` on `cutover` and `hz`, `--within` on `expect`, `--duration` on
  `record`, and `--listen-for` on `doctor`, `why` and `registry retired` — and
  three of those were `u64` while three were `f64`.
* **Exit 2 meant two things.** The corpus pinned both doctrines side by side:
  `session-config-error.trycmd` argued *your input is a 1*,
  `key-algebra.trycmd` argued *an invalid expression is a 2*. No script could
  hold both.

The contract is now written once, in prose, in `zenctl/src/exit.rs`, and every
verb cites it.

### The tree

| was | is |
| --- | --- |
| `topic echo` | `echo` |
| `topic pub` | `pub` |
| `topic retire` | `retire` |
| `topic hz` | `rate` |
| `topic bw` | `rate --bytes` |
| `schema <PRODUCER>` | `schema show <PRODUCER>` |
| `schema check` | `check schema` |
| `expect` | `check expect` |
| `cutover` | `check cutover` |
| `probe` | `check probe` |
| `registry retired` | `check retired` |
| `blob probe` | `blob locate` |

`topic` keeps `list` and `info` — the two things that read a registry
document. `get`, `field`, `record`, `replay`, `serve`, `gen`, `scout`,
`doctor`, `why` and `watchdog` are unmoved. `bench rpc`, `key`, `node`,
`base`, `service`, `interface`, `storage`, `admin`, `registry`, `context`,
`cache` and `completions` are unmoved.

`rate` is a merge, not a rename: `--bytes` selects the byte view and
`--per-key`/`--loss`/`--latency` work as they did on `hz`.

### The flags

One spelling per concept; every duration is `f64` seconds.

| was | is | on |
| --- | --- | --- |
| `--window <SECS>` | `--for <SECS>` | `check cutover`, `rate` |
| `--within <SECS>` | `--for <SECS>` | `check expect` |
| `--duration <SECS>` | `--for <SECS>` | `record` |
| `--listen-for <SECS>` | `--for <SECS>` | `doctor`, `why`, `check retired` |
| `--budget [<SECS>]` | `--budget` + `--for <SECS>` | `topic list` |
| `--watch [<SECS>]` | `--watch` + `--every <SECS>` | `topic list`, `base list`, `storage list` |
| `--tick <SECS>` | `--every <SECS>` | `watchdog` |
| `--ticks <N>` | `--count <N>` | `watchdog` |
| `--runs <N>` | `--count <N>` | `doctor` |
| `--watch` | `--transitions` | `doctor` |
| `--interval <SECS>` | `--every <SECS>` | `pub` |
| `--repeat <N>` (default 0) | `--times <N>` (default 1) | `pub` |
| `--count <N>` | `--at-least <N>` | `check expect` |
| `--count <N>` | `--calls <N>` | `bench rpc` |
| `--from <ORIGIN>` | `--origin <ORIGIN>` | `blob fetch` |
| `--i-know` (width guard) | `--wide` | `gen` |

The rules those follow, so the next flag has somewhere to go:

* **`--for`** is every passive observation window.
* **`--timeout`** is reply-wait and nothing else.
* **`--duration`** bounds *generated output*, so only `gen` has it.
* **`--watch`** is a bare bool; **`--every`** is the one period.
* **`--count`** is a stop bound. An assertion is `--at-least`, an experiment
  size is `--calls`, a repeat count is `--times`.
* **`--from`** names an input source, never an origin.
* **`--i-know`** is one guard per verb. `gen` had two on one flag —
  acknowledging a wide run also armed the fault injector — and now spells the
  second one `--wide`.

`pub --repeat 0` and `--repeat 1` used to be the same number. `--times`
counts: 0 publishes nothing, 1 publishes once.

New: **`echo`, `rate`, `record`, `field`, `check expect` and `why` all take
the same selector shape** — a positional selector *or* `--origin`/`--class`/
`--producer` composed server-side, never both. `check expect`, `field` and
`why` used to force a hand-written selector.

New: **`field --fail-on <SEVERITY>`**, the opt-in `doctor` already had. The
asymmetry was the bug; the default is still exit 0.

### The exit contract

| code | meaning |
| --- | --- |
| **0** | asked, and the answer is clean — values, assertion met, pass, valid, healthy, act completed |
| **1** | asked, and the answer is a **finding** — not met, the old family still speaks, an invalid payload, an error reply, rows refused or malformed, `--fail-on` tripped, an act that failed |
| **2** | **no verdict** — the question could not be asked, or could not be proven |

What moved:

* **`why` flipped polarity.** It exited 0 on "a cause was found" and 1 on "the
  fleet looks healthy", which pages you for a healthy fleet. It now exits 1 on
  a finding and 0 when nothing is wrong. `zenkey_fleet::WhyVerdict::to_judgement`
  carries the inversion and `judgement_exit_code` projects it, so zenctl and
  zengui cannot drift on what a `why` verdict means.
* **Refused input is 2, everywhere.** An unresolvable `--context`, a `--qos`
  outside RFC 04 §3's five, a class outside RFC 04 §1's three, an unknown
  `--fault` kind, a `$*` selector (RFC 03 §2), a `--zenoh-config` this tool
  refuses, a `--registry` dir that will not read, a window given as zero
  seconds, an inert flag for the target you named, `gen`'s two guards: all
  exited **1** before, and all exit **2** now. Clap already exits 2 for every
  mis-shaped command line and cannot be argued with, so everything else joined
  it rather than competing with it.
* **`bench rpc` exits 1 when any measured reply was an error envelope.** It
  used to exit 0 with a latency distribution over failures.
* **`registry diff` with no `--registry`, and `registry export` with nothing
  to export, exit 2.** Neither is a finding: one question cannot be put, the
  other found silence.

Unchanged: acts (`pub`, `retire`, `replay`, `gen`, `blob fetch`) keep 1 for
their own failures — "unprovable" has no meaning for an act — and the verdict
verbs keep the pre-run guard that turns *every* setup failure into 2 rather
than a claimed verdict.

### Also

* `doctor`'s summary said what `registry diff` says. It now says what doctor
  does: check the fleet against the contracts it claims.
* `zenctl/tests/cmd/` is regrouped to match: `help-<noun>` per family,
  `help-wire` for the root verbs, `help-check` for the assertions.
