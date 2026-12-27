# `link.v2` scenarios

The rules of [`v2.md`](v2.md) that a fixture cannot check, in the form of
the core's scenarios ([`../../scenarios/README.md`](../../scenarios/README.md)):
a setup, steps, and expected observations. The reference runs them as
tests of the tool that compiles a face policy into a router's
configuration (`zenctl acl gen`), against live routers, one test per
section, named after it. [`scenarios.md`](scenarios.md)'s sections are
`link.v1`'s, and hold for a link.v2 policy too.

**Conventions.**
- **Section numbers** in parentheses (§2.16) are v2.md's rules. Core
  sections say "core", and `link.v1`'s say so.
- **The bus.** N is the near router, zenoh 1.10.2, with `usrpwd`
  authentication, as `link.v1`'s scenarios run it. It listens on
  `tcp/127.0.0.1:<port>`, the near side, and on
  `unixsock-stream/<path>`, the face.
- **The contract and the enrollment** are `link.v1`'s scenarios'
  (`radio.v1`, and the reference's
  `examples/zk2/link/radio.enrollment.toml`).
- **The face policy**, unless a section changes it:

  ```toml
  profile  = "link.v2"
  system   = "lab"
  services = ["radio-a"]
  binding  = "zenoh-1.10.2"

  [transport]
  lease_ms             = 2000
  keep_alive           = 4
  wait_before_close_ms = 2000
  sequence             = "16bit"
  batch_bytes          = 1000

  [face.radio]
  far              = "ground"
  attach           = "client"
  select           = { link_protocols = ["unixsock-stream"] }
  class            = "constrained"
  expose           = "link"
  interval_s       = 1
  max_outage_s     = 6
  link_bps         = 1000000
  loss_ppm         = 0
  arq              = true
  reply_timeout_ms = 1000
  ```

  Its keep-alive interval is 0.5 s. A linter reports no finding of it.
- **F** is the far end: a client session, user `ground`, that attaches
  to N over the face.
- **R** is a relay between F and N's face, which F connects to. It
  forwards both directions, and counts each direction's keep-alives: a
  batch holding one `KeepAlive` message, the 1-byte batch after the
  stream link's 2-byte length. On request, R **holds** both directions
  for a time, a silence, and delivers what it held when the time is up.
  It reads both sockets throughout, so it sees an end close its socket
  at once.

## §1 The router runs the block (§2.16, §2.18, §2.19)

**Steps.**
1. The generator compiles N's block from the policy, the enrollment and
   the contract, and N starts with it. The generator writes the far
   end's block (§2.18), and F starts with it, through R.
2. A tool checks N's configuration against the policy, with F's as the
   far end's (§2.19).
3. Nothing is published for 4 s, two leases. R counts the keep-alives
   each way.
4. R holds both directions for 1 s, half the lease, then delivers what it
   held. Nothing is published for 1 s more.
5. R holds both directions for 4 s, twice the lease.
6. **Control:** the tool checks N's configuration with its
   `wait_before_close` edited to 1,000,000 µs, half the lease.

**Expected.**
1. N's configuration states the policy's eight keys: a lease of 2,000 ms,
   4 keep-alives, `16bit`, a batch of 1,000 B, a `wait_before_close` of
   2,000,000 µs, and 10,000 ms for each timeout. F's states the same.
2. The tool reports no finding.
3. R counts 7 to 9 keep-alives each way: 4 s × 4 / 2 s, §2.16's idle
   bill. That is 2 × 86,400 × 4 / 2, or 345,600 a day, both directions
   together.
4. The transport stays: neither end closes its socket, and R counts
   keep-alives each way in the second after the silence.
5. Each end closes the transport between 1.5 s and 2.5 s after the
   silence began. An end expires its receive side a lease after the last
   thing it received, which came at most one keep-alive interval before
   the silence.
6. The tool reports `wait_under_lease` and `transport_differs`, both at
   `transport.wait_before_close_ms`.

## §2 Frames per face (§2.7, §2.8; `link.v1` §2.9)

**Setup.**
- **The contract** is `probe.v1`
  ([`conformance/contracts/probe.v1.toml`](conformance/contracts/probe.v1.toml)),
  which lists `link.v2`. It exposes two frame resources, `frames/link`
  and `frames/detail`, and a collection, `status`. It also exposes a
  timed stream, `setpoint`, and a plain stream, `level`.
- **The deployment.** `lab/probe-a` implements `probe.v1`, as the user
  `probe-a`. The console, run by `ground` and `local`, binds every
  stream, state and event of `probe.v1` from `lab/*`.
- **The face policy** is the Conventions', its `services` set to
  `["probe-a"]`. Its face lists one frame:

  ```toml
  frames = { "probe.v1/frames/link" = { every_s = 1 } }
  ```

**Steps.**
1. The generator compiles N's block from the policy, the deployment and
   the contract, and N starts with it.
2. G, a client session as `ground`, attaches over the face. L, as
   `local`, attaches on the near side. Each subscribes to what the
   console is granted.
3. The owner, a session as `probe-a`, puts at 20 Hz for 5 s on
   `frames/link`, `frames/detail`, `setpoint` and `level`. It also puts
   its heartbeat covering `probe.v1`, at 2 Hz.

**Expected.**
1. The plan lets `frames/link`, `status`, `level` and the heartbeat
   cross. It denies `frames/detail` and `setpoint` by name.
   - It lets the `link` owner heartbeat key cross too, and lists it as
     `probe-a`'s evidence (§2.9). It denies the `host` one by name.
   - No step here puts on either key. `freshness.v2`'s scenarios run an
     owner heartbeat across such a face (its `scenarios-v2.md` §8).
2. Its one downsampling rule is `level`'s. It warns `timed_downsampled`
   at `setpoint` and `frame_unlisted` at `frames/detail`. It also warns
   `keep_alive_not_suppressed`: a frame a second is above the 0.5 s
   keep-alive interval.
3. L receives every put.
4. G receives every put of `frames/link` and of the heartbeat. Neither
   is downsampled.
5. G receives 4 to 6 puts of `level`, one a second.
6. G receives no put of `frames/detail` or `setpoint`.

## §3 The near router stamps nothing (§2.18, §2.19; core §8.2)

**Setup.** N, the owner and F as the Conventions run them. The owner is
`lab/radio-a`, a client session of N on the near side as `radio-a`, its
timestamping off (core §8.2). F attaches to N over the face directly.
- **Why `fault`.** An owner sets no Zenoh timestamp on an event: core
  §4.3's table lists none. So a timestamp on F's occurrence is a
  router's. A state the table lists keeps its owner's own, under the
  block and in the control alike. `oper` is one, its `freshness.ttl_s`
  4, and would show nothing of N.

**Steps.**
1. The generator compiles N's block from the policy, the enrollment and
   the contract, and N starts with it.
2. F subscribes to `zk2/lab/radio-a/radio.v1/events/fault/*`, an event
   the face lets cross whole. The owner publishes `fault` until F
   receives an occurrence.
3. A tool checks N's configuration (§2.19).
4. **Control:** N starts again from its block with the `timestamping`
   object removed, and steps 2 and 3 run against it.

**Expected.**
1. N's configuration states timestamping off for a router and a peer.
2. F's occurrence of `fault` carries no timestamp.
3. The tool reports no finding.
4. In the control, F's occurrence carries a timestamp, N's own, its id
   N's zid. The tool reports `face_timestamping` at `timestamping`.

## §4 The far end opens a face bound by a user name (§2.5, §2.18)

**Setup.** N and the owner as §3 runs them, under `deny`. The face is a
`south-region` face, `region = "ground"`, whose far principal is
`ground-router`, a user name of the enrollment, which N's dictionary
holds. F is a far router naming its region `ground`, listening on
`tcp/127.0.0.1:<port>` and on a unix socket of its own. G is a client
session of F, as `ground`.

**Steps.**
1. The generator compiles N's block and F's block. N starts with its
   block. F starts with its block, `ground-router`'s password and a
   `dictionary_file` that holds `ground` and `router`, and connects to N
   over the face.
2. G subscribes to `zk2/lab/radio-a/radio.v1/state/oper`, a state the
   face lets cross. The owner puts `oper` until G receives it.
3. A session that presents no user opens a link to F.
4. **Control:** the face states `opens = "near"`, and the generator
   compiles the policy again.
5. **Control:** N starts again from step 1's block, presenting
   `router`, and connects to F's unix socket. F starts from step 1's
   configuration and connects to nothing. Step 2 runs again, for the
   silence.

**Expected.**
1. F's block names `ground-router` as its usrpwd user, its password and
   dictionary placeholders.
2. G receives `oper`: N bound F's link to `ground-router`.
3. F refuses it at its handshake.
4. The generator refuses the policy: `near_opens_user` at `opens`.
5. F lets N in, and holds a transport to N. G receives nothing: N bound
   the link it opened to no subject, and under `deny` grants it nothing.

## §5 Data spares the keep-alives (§2.16)

**Setup.** N, the owner and F as §3 runs them, with N's lease 1,000 ms,
so its keep-alive interval I is 250 ms. F attaches to N through R and
subscribes to `zk2/lab/radio-a/radio.v1/state/oper`, a state the face
lets cross whole. The owner puts `oper` until F receives it.

**Steps.** In each step the owner puts `oper` 17 times, the k-th put due
a cadence C × k after the first. R counts N's keep-alives toward F
between the first put and the last, over 16 gaps.
1. C is 125 ms, half the interval. Each put is sent on its schedule.
2. C is 375 ms, one and a half intervals. Each put is sent on its
   schedule.
3. C is 500 ms, two intervals. Each put is sent late on its schedule by
   0, 60, 30, 0, 30, 60, 0, 60, 30, 60, 0, 30, 0, 60, 30, 0 and 60 ms in
   turn: 8 of the 16 later than the put before.
4. C is 250 ms, one interval, each put late as in step 3.

**Expected.**
1. No keep-alive. A batch less than an interval after the last spares
   it.
2. 16, one a gap. N's keep-alive falls due an interval after each put,
   and the next put half an interval later.
3. 24: one a gap, and one more before each of the 8 later puts. N's
   second keep-alive falls due two intervals after a put, when the next
   is due, and goes first when the next is later on its schedule.
4. 8, one before each later put, and none before the others.

## §6 A face refuses a call (§2.9)

**Setup.** N and the owner as §3 runs them, under `deny`. The
enrollment grants `ground` and `local` the call `reset` of `radio.v1`.
The face policy states `refuse_calls = ["radio.v1/reset"]`. F attaches
to N over the face as `ground`. L is a client of N on the near side, as
`local`. The owner answers `…/radio.v1/@op/reset` from a zenoh
queryable, as an operation that allows fan-out would answer a wider
key. Each call waits 1 s for its replies.

**Steps.**
1. The generator compiles the policy.
2. **Control:** N runs the block of the policy without `refuse_calls`.
   F calls `reset`.
3. N runs step 1's block. L calls `reset`. F GETs
   `…/radio.v1/state/peers/x`. F calls `reset`, three times.
4. F calls `zk2/lab/radio-a/radio.v1/@op/*`.
5. **Under `allow`:** the generator compiles the same policy under
   `default_permission: allow`, and N runs that block. F GETs
   `peers/x`, calls `reset` three times, and calls
   `zk2/lab/radio-a/radio.v1/@op/*`.
6. **The calls that leave:** the policy states
   `refuse_calls_out = ["radio.v1/reset"]` in place of `refuse_calls`,
   under `allow`. The owner `radio-b` attaches to N over the face. L
   calls `radio-b`'s `reset`, three times. F calls `radio-a`'s. The
   control is the policy with neither member.

**Expected.**
1. The face's last deny is `calls`: `query` on `ingress`, on
   `zk2/*/*/radio.v1/@op/reset`. `ground`'s policy lists it, and no
   other principal's does. The plan draws no `call_fans_out`: `reset`
   forbids fan-out.
2. F's call is answered: it crosses by grant.
3. L's call is answered. F's GET is answered. None of F's calls draws a
   reply, and the quickest ends in under half its wait: N ends a query
   it denies, and the caller waits no timeout.
4. No reply: under `deny`, no grant of `ground`'s holds the wider key.
5. F's GET is answered, and none of its three calls is, each ending at
   once. The call on the wider key is answered: the deny's key does not
   include it, and under `allow` nothing else holds it.
6. The plan's last deny is `calls_out`: `query` on `egress`, on the same
   key. L's calls draw no reply, and the quickest ends in under half its
   wait. No byte of the call's key crosses the face. F's call of the
   near owner is answered, and so is L's call in the control.

## §7 A link router's trunk (§2.5, §2.23)

**Setup.** C is a router with N's users: the node's central router.
N runs the generator's block for the face policy with
`attach = "router"` and a trunk over `tcp`, under
`default_permission: allow`, and connects to C:

```toml
[trunk]
select = { link_protocols = ["tcp"] }
```

F is a router, user `ground`, that connects to N's face through a tap,
which forwards both directions and keeps every byte N sends F. G is a
client of F, as `ground`. On C, the owner of `radio-a` declares its
tokens and its queryables, and a client, `local`, subscribes to
`…/radio.v1/stream/air/frames_total/zz-trunk-needle`, a key the face
denies.

**Steps.**
1. The generator compiles the policy. A tool checks N's block against
   the plan, and a block with the trunk's subject, policy and rules
   taken out.
2. The generator compiles the policy under `default_permission: deny`,
   and the policy without its `[trunk]` under `allow`.
3. G subscribes to `zk2/lab/radio-a/radio.v1/**` and GETs
   `…/state/peers/x`. The owner puts its traffic for 5 s. G then asks
   for the tokens under `zk2/lab/radio-a/**`.
4. **Control:** steps 3's run, with N running the block without the
   trunk's subject, policy and rules.

**Expected.**
1. The face's plan carries `trunk`: `tcp`, and the face's denies in
   order, each flow reversed. The block has a subject `trunk` selected
   by `tcp` alone, and a policy `trunk` that lists it alone, its rules
   `trunk:<id>` for each deny of the face in order. No other subject is
   selected by `tcp`. The tool finds the block the plan's, and the
   edited one not.
2. Both are refused: `trunk_under_deny`, and `router_attach`.
3. G's GET is answered, and G receives `state/oper`. G receives no put
   of `stream/air/frames_total` or `@stream/raw`, and sees no token. Of
   what N sent F, no byte sequence is the owner's instance id, and none
   is `zz-trunk-needle`.
4. G's GET is answered, G receives `state/oper`, no put of the two
   denied streams, and no token: the face denies what it denied. What N
   sent F holds the owner's instance id, and `zz-trunk-needle`.

## §8 A far router holds the near router's region south (§2.5, §2.23)

**Setup.** §7's, with the face's `attach = "north-region"` and
`region = "vehicle"`. C names its region `vehicle`
(`region_name = "vehicle"`). F holds it south:
`gateway: { south: [{ filters: [{ modes: ["peer", "client"] }] },
{ filters: [{ region_names: ["vehicle"] }] }] }`.

A router D links to F, in F's own region.

**Steps.** §7's steps 1, 3 and 4. Then:

5. N runs step 1's block without its `region_name`, a line lost in a hand
   merge. The rest is step 3's.
6. A tool checks step 5's block against the policy.

**Expected.**
1. The plan's `attach` is `{shape: "north-region", region: "vehicle"}`,
   with no `gateway`. The block states `region_name: "vehicle"`, and N
   runs it. The trunk's subject and policy are as §7's.
2. Step 3's, as §7's: what crosses does, and no denied key crosses.
3. Step 4's, as §7's: the face denies the same, and the owner's
   instance id and `zz-trunk-needle` cross. In neither step does D's id
   cross from F to N: F's own region is not N's to learn.
5. D's id crosses the face, from F to N: F takes N for a router of its own
   region.
6. One finding: the router names no region, where the plan names
   `vehicle` (§2.15).

## §9 The deployment's own keys (§2.24)

**Setup.** N as §3 runs it, under `default_permission: allow`. F attaches
to N over the face as `ground`, and L on the near side as `local`. F
subscribes to `**`, L to `camera/**` and `site/**`: keys of another
application, none of them zk2's. The face policy states
`local = { deny = ["camera/**"], limit = [{ key = "site/log",
interval_s = 60 }] }`. The control is the policy without it.

**Steps.**
1. The generator compiles both policies.
2. A tool checks step 1's block against the policy with `local`, and then
   against the control.
3. N runs the block. L puts `camera/front`, `site/log` and `site/map`, 10
   times each. F puts `camera/pan` and `site/ack`, 10 times each.
4. N runs the control's block, and step 3 repeats.

**Expected.**
1. The face has the deny `local`, after `admin`, on `camera/**`, and the
   downsampling item `<face>:local`, whose one rule is `site/log` at
   1/60 Hz. The control has neither, and is otherwise the same.
2. The first check has no finding. The second reports the rule and the
   item as ones the plan does not hold.
3. F receives no `camera/front`, one `site/log` and 10 `site/map`. L
   receives no `camera/pan` and 10 `site/ack`. No byte of `camera/front`
   crosses the face.
4. Each side receives all 10 of each.

## §10 One face, two far principals (§2.5, §2.15)

**Setup.** N is a ground's router with no service of its own. Two
vehicles' radios, `lab/radio-a` and `lab/radio-b`, attach to its one face
as devices. L is a tool on the near side, `local`, granted `radio.v1` of
both and its call `reset`. The face's `far` lists two principals,
`radio-a` and `radio-b`, each with its own device, and the enrollment
gives each its own service. The control gives both devices to one
principal, `ground`.

**Steps,** under `deny`, and again under `allow`.
1. The generator compiles both policies. A tool checks the block of the
   first against it.
2. N runs the block. A and B attach over the face as their principals.
   Each puts its own radio's `state/oper`, and B answers its own `reset`.
3. B puts `radio-a`'s `state/oper` 5 times, and answers `radio-a`'s
   `reset`, which L then calls.
4. A session with `local`'s credentials attaches over the face, and puts
   each radio's `state/oper` once.
5. An entry of `far` lists a device the enrollment gives no one.

**Expected.**
1. The policy of each of the two holds every deny of the face, and under
   `allow` lists the face's own subject. The check has no finding.
2. L receives both, and its call of `radio-b` is answered.
3. L receives none of the 5, and its call draws no reply. In the control
   it receives all 5, and B's reply.
4. L receives neither. In the control under `allow` it receives both, as
   from any session over that face.
5. The generator refuses the policy, and names the device and the
   principal.

## §11 A local limit keeps the last value (§2.4, §2.15, §2.24)

**Setup.** As §9's, with two changes. N is the zenoh fork at
`zm-1.10.2-r10`, and the policy's `binding` names it. The policy states
`local = { limit = [{ key = "site/log", interval_s = 2, keep_last = true
}] }`. The control is the same policy without `keep_last`.

**Steps.**
1. The generator compiles both policies.
2. A tool checks step 1's block against the policy with `keep_last`, and
   then against the control.
3. N runs the block. L puts `site/log` 10 times within a second, each put
   its own payload, and then nothing for 4 s.
4. N runs the control's block, and step 3 repeats.
5. A router of stock zenoh 1.10.2 is given step 1's block.
6. The generator compiles the policy with `keep_last` under
   `binding = "zm-1.10.2-r9"`.

**Expected.**
1. The item `<face>:local` holds one rule, `site/log` at 0.5 Hz, with
   `keep_last: true`. The control's rule has no `keep_last`, and its
   block is otherwise the same.
2. The first check has no finding. The second reports the item as one
   that differs from the plan.
3. F receives the first put at once, and the tenth about 2 s after it. It
   receives no other.
4. F receives the first put alone.
5. It refuses the file, for a field it does not know.
6. It refuses the policy: `keep_last_unsupported`, at `site/log`.
