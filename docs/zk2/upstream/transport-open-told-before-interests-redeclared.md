# Draft upstream report: a transport's open is told before the session's interests are declared again

**Status: not filed.** Drafted on 2026-12-24 for zenkey #936, from zenoh
1.10.2's source and from the reference's measurement of 2026-10-28 at
zenoh 1.10.1 (zenkey #909, then #914). Nothing was run for this draft:
"Not run, and not identified" below says what that leaves open. It is
kept, as the other drafts here are, as a record of behaviour zk2 designs
around.

What zk2 carries because of it. This repository's lines are those of
commit `8d296240`:
- **Core Appendix B's fact**, "An open is told before the subscribers'
  interests are declared again" (`spec/core.md:6767–6777`), there since
  core 0.56 (`spec/CHANGELOG.md:6455–6468`).
- **Two SHOULDs in observer §3.7** (`spec/observer.md:492–501`; one row of
  `spec/RULES.md`, line 678). A reader SHOULD ask the round trip after an
  open a margin after its event. It SHOULD take what its watch heard
  before the round trip's reply as heard before it.
  - The first exists only because of this order.
  - The second was written with it, for the reader's own queue: a telling
    heard before the reply can still wait there when the reply wakes the
    reader (`spec/profiles/arbitration/CHANGELOG.md:380–388`). By that
    account it does not rest on zenoh's order. That is this draft's
    reading, and the spec does not say it.
- **`arbitration.v1` §2.8** asks the round trip that ends a move a margin
  after the open (`spec/profiles/arbitration/v1.md:484–491`).
- **The runtime's margin**, `zenkey::presence::OPEN_MARGIN`, 100 ms
  (`zenkey/src/presence.rs:585`). `presence::Barrier` asks its round trip
  no sooner than that after an open (lines 825–840).

The measurement is `zenkey/tests/presence.rs`'s
`a_round_trip_asked_at_the_open_event_can_precede_the_reopen` (line 2467),
run on every CI build. The same file's
`a_barrier_round_trip_after_an_open_follows_the_reopen` (line 2597) holds
the barrier to the margin.

---

**Title:** connectivity: a transport events listener hears a transport
open before the runtime makes its routing face, so a liveliness GET asked
at the event can end at once, complete and empty

**Version:**
- zenoh 1.10.2 (crates.io) and the owner's fork at `zm-1.10.2-r8`
  (`c0656477`), both read. The `zenoh` crate's files cited below are byte
  for byte the same in the two. `zenoh-transport`'s `unicast/manager.rs`
  differs in the fork by a guard that closes a transport whose
  initialisation was cancelled. The order cited is the same there, 44
  lines further down.
- zenoh 1.10.1 (crates.io), with the `unstable` feature: measured there,
  on 2026-10-28. Its source was not read for this draft.
- A router and client sessions on TCP loopback. The watching client
  reaches the router through a TCP proxy that the test cuts and heals.

**What happens.** A client session listens to its transport events
(`Session::info().transport_events_listener()`, unstable) and holds
liveliness subscribers without history. Its link to its router closes and
opens again. At the reopen the listener's callback is called with a `Put`
for the new transport. A liveliness GET that another task asks on that
session at once can end within a millisecond with the final reply alone:
no token, and no error reply. The session lists a link before the GET and
after it, so nothing tells the caller that this is the answer of a
session with no router. By the source (step 5 below), such a GET is never
sent to the router. The reference did not capture the link to see it.

The same GET asked 100 ms after the event ended after the reopen had told
the subscribers every token, at each reopen measured.

zk2 uses such a GET as a round trip: its final reply says that the router
has read the subscribers declared before it (observer §3.7). One answered
in the window says so before the router has been sent them.

**Where it goes** (zenoh 1.10.2's line numbers):
1. **The transport manager tells the runtime once the link is in.**
   `init_new_transport_unicast` adds the link to the new transport, lists
   the transport, and then calls the runtime's handler (`zenoh-transport`,
   `unicast/manager.rs:711`, `:735`, `:742`). `Session::info().links()`
   reads the manager's transports (`net/runtime/mod.rs:541–579`), so it
   shows the link from then on.
2. **The runtime tells the session's handlers first.** `new_unicast`
   (`net/runtime/mod.rs:1059`) opens with lines 1067–1073:

   ```rust
   let slave_handlers: Vec<Arc<dyn TransportPeerEventHandler>> =
       zread!(runtime.state.transport_handlers)
           .iter()
           .filter_map(|handler| {
               handler.new_unicast(peer.clone(), transport.clone()).ok()
           })
           .collect();
   ```

   One of those handlers is the `ConnectivityHandler` that every session
   registers (`api/session.rs:892`). Its `new_unicast` broadcasts the
   event (`api/connectivity.rs:45–46`):

   ```rust
   self.session
       .broadcast_transport_event(SampleKind::Put, &peer, false);
   ```

   `broadcast_transport_event` calls each listener's callback in place
   (`api/session.rs:2375–2377`).
3. **Only then does it make the routing face.** After the handlers,
   `new_unicast` clones the config, computes the region and, in a client,
   counts its other north-bound transports (lines 1075–1141). Its last
   expression is lines 1143–1152:

   ```rust
   Ok(Arc::new(RuntimeSession {
       runtime: runtime.clone(),
       endpoints: std::sync::RwLock::new(HashSet::new()),
       main_handler: runtime
           .state
           .router
           .new_transport_unicast(transport, region, remote_bound)
           .unwrap(),
       slave_handlers,
   }))
   ```
4. **The face and the interests come under one lock.**
   `new_transport_unicast` (`net/routing/gateway.rs:264`) takes the
   tables' `ctrl_lock` and their write lock (lines 270–271). It inserts
   the face (lines 285–312) and calls the owner hat's
   `new_transport_unicast_face` (lines 338–342) before it releases them
   (lines 343–344). A client's north hat is `hat::client::Hat`
   (`gateway.rs:157`). Its `new_transport_unicast_face`
   (`net/routing/hat/client/mod.rs:146`) runs that file's lines 157–160:

   ```rust
   self.repropagate_interests(ctx.reborrow(), &other_hats);
   self.repropagate_subscribers(ctx.reborrow(), &other_hats);
   self.repropagate_queryables(ctx.reborrow(), &other_hats);
   self.repropagate_tokens(ctx.reborrow(), &other_hats);
   ```

   `repropagate_interests` sends each of the session's interests on the
   new face in `CurrentFuture` mode
   (`net/routing/hat/client/interests.rs:46–83`, the mode at line 71).
5. **A GET routed before step 4 finds no face.** A liveliness GET is an
   `Interest` in `Current` mode (`api/session.rs:2945–2953`), and
   `Face::send_interest` takes the same `ctrl_lock`
   (`net/routing/dispatcher/face.rs:567`). So the GET is routed wholly
   before step 4 or wholly after it. Before it, the client hat's
   `route_interest` has no face to send to (`hat/client/interests.rs`,
   lines 109 and 161–169, the first branch's body left out here):

   ```rust
   if let Some(mut dst_face) = self.owned_faces(ctx.tables).next().cloned() {
       // the interest is parked, and sent to the router
   } else {
       tracing::debug!("Client region is empty");
   }

   if msg.mode.is_current() && Arc::into_inner(interest).is_some() {
       ResolvedCurrentInterest
   } else {
       Noop
   }
   ```

   The dispatcher then sends the session its final reply
   (`net/routing/dispatcher/interests.rs:331–333`):

   ```rust
   if let RouteInterestResult::ResolvedCurrentInterest = route_interest_res {
       hats[region].send_declare_final(ctx.reborrow(), msg.id, &src);
   }
   ```

   The session ends the GET at that `DeclareFinal`
   (`api/session.rs:3321–3331`).

That is the answer of a session with no transport, which core Appendix B
records (`spec/core.md:6365–6368`). After step 4 the GET goes out on the
new face behind the interests, and the router answers them in turn
(`spec/core.md:6338–6345`).

*Measured* by the reference at zenoh 1.10.1, on 2026-10-28.
- **The parties:** a router; a client holding three liveliness tokens;
  the watch client behind the proxy, retrying its connection every 100 to
  500 ms. All three are sessions of one test process, on a four-worker
  tokio runtime.
- **The watch client** holds three liveliness subscribers without
  history, one per token. Its transport events listener's callback sends
  each open's instant to the test's task.
- **Ten reopens a run:** the link is cut for 300 ms, then healed. At each
  open event the task asks a liveliness GET of a key no token holds, and
  another 100 ms after the event.
- **A GET counts as standing** when the session listed a link before it
  and after it, it ended with no error reply, and it ended before the
  session's interests timeout (`zenkey/src/presence.rs:289–291`,
  `509–514`).

| | |
|---|---|
| GETs asked at the open event that stood before the reopen had told the three tokens | 6 of 60, in six runs (0 to 2 of a run's 10) |
| How long such a GET took | 0.24 ms |
| How long one that reached the router took | 41–45 ms |
| GETs asked 100 ms after the event that followed the telling | 60 of 60 |

The first count is what the test prints (lines 2567–2571). The last is
what it asserts at each reopen (lines 2555–2558): 60 of 60 is that
assertion holding at each of the six runs' ten reopens. The two times are
recorded in core Appendix B and in `OPEN_MARGIN`'s doc comment
(`zenkey/src/presence.rs:573–584`). The test does not print them. The
test of that day (commit `0069f48c`) made each reopen once. Since #1244 a
reopen whose link moves again before the later GET stands is made again.

How it was found: `arbitration.v1`'s scenarios §7 failed two of three
runs of the reference under nextest. At a heal its actuators applied the
cut's withdrawals without the reopen's declarations
(`spec/CHANGELOG.md:6455–6468`), and switched `withdrawn`
(`spec/profiles/arbitration/CHANGELOG.md:380–383`). With the margin, and
what was queued before the reply taken first, §7 passed six runs of six
(the same two entries). The barrier's own test, with the margin set to
zero, failed at its seventh reopen (commit `0362d9a0`).

On zenoh-python 1.10.1, zk2py did not see it. Of 60 GETs asked at the open
event, all 60 followed the telling, 42 of them within 1 ms. Its GET is
asked after a thread's start (`impl/python/SPEC-FINDINGS.md:14936–14943`).

**Expected.** One of:
- the runtime makes the routing face, and declares the session's
  interests again, before it tells the session's handlers that the
  transport opened. In `new_unicast` that is `new_transport_unicast`
  before the handlers' `new_unicast`. A GET asked at the event then
  follows the interests on the face;
- or the documentation of `transport_events_listener` says that a `Put`
  precedes the session's declarations on that transport, and that a GET
  asked from it can be answered as a session with no router answers.

**Workaround.** Ask a margin after the event. The reference waits 100 ms,
which followed the telling at 60 of 60 reopens. The margin is measured,
not derived: no measurement says how wide the window gets under load.

**Not run, and not identified:**
- **Nothing was run for this draft.** No build, no test and no
  reproduction: this repository and zenoh's source were read. Every
  figure above is one the repository already recorded.
- **zenoh 1.10.1's source was not read.** What stands for it:
  - Core Appendix B's header says each of its facts was read in 1.10.1
    and in 1.10.2 side by side (`spec/core.md:6153–6158`).
  - Two drafts here, written against 1.10.1, cite code of steps 4 and 5
    at the line numbers it has in 1.10.2:
    [`liveliness-get-dropped-is-answered-in-full.md`](liveliness-get-dropped-is-answered-in-full.md)
    and
    [`liveliness-get-ends-at-interests-timeout.md`](liveliness-get-ends-at-interests-timeout.md).
  - In 1.10.0, `net/runtime/mod.rs` (steps 2 and 3) and
    `net/routing/gateway.rs` (step 4) are byte for byte 1.10.2's.
- **The rate on 1.10.2 was not measured**, stock or fork, nor the rate
  with the router in another process, nor how wide the window is. The
  test runs on the fork on every CI build, and on stock zenoh in CI's
  nightly `stock` job. It asserts two things. At each reopen, the GET
  asked 100 ms later followed the telling (lines 2555–2558). Once a run,
  at least one of the ten GETs asked at the event stood, before the
  telling or after it (lines 2573–2576). It asserts nothing of how many
  came before the telling, so a run that counts none passes. Its printed
  counts were not collected.
- **A link events listener** (`Session::info().link_events_listener()`)
  is told a new transport's link after `new_unicast` has returned, so
  after the face is made (`unicast/manager.rs:742`, then `:748`;
  `net/runtime/mod.rs:1200–1206`; `api/connectivity.rs:81–90`). By the
  source, a GET asked at that event would follow the interests. That was
  not run, and zk2 does not rely on it.
- **Neither read through nor measured:** a peer's session, a router's
  own, and an ordinary GET asked at the event. zenoh's main branch was
  not read.

**Repro.** How to make one, after the reference's test
(`zenkey/tests/presence.rs:2467`). This sketch was not compiled and not
run. `proxy` stands for a TCP forwarder to the router that can close its
connections and refuse new ones, then accept again, as `Link` does in
`zenkey/tests/common/mod.rs`.

```rust
// A router on tcp/127.0.0.1:<port>; a client of it holds `demo/token`.
let mut c = zenoh::Config::default();
c.insert_json5("mode", "\"client\"")?;
c.insert_json5("connect/endpoints", &format!("[\"{proxy}\"]"))?;
c.insert_json5(
    "connect/retry",
    "{ period_init_ms: 100, period_max_ms: 500, period_increase_factor: 1.5 }",
)?;
let watch = zenoh::open(c).await?;
let told = Arc::new(AtomicUsize::new(0));
let t = Arc::clone(&told);
let _sub = watch.liveliness().declare_subscriber("demo/**").history(false)
    .callback(move |s| {
        if s.kind() == SampleKind::Put { t.fetch_add(1, Ordering::SeqCst); }
    }).await?;
let (tx, opens) = flume::unbounded();
let _listener = watch.info().transport_events_listener()
    .callback(move |ev| {
        if ev.kind() == SampleKind::Put { let _ = tx.send(()); }
    }).await?;
for _ in 0..10 {
    proxy.cut();
    tokio::time::sleep(Duration::from_millis(300)).await;
    while opens.try_recv().is_ok() {}
    let before = told.load(Ordering::SeqCst);
    proxy.heal();
    opens.recv_async().await?;
    // At once at the open event: a GET of a key no token holds.
    let asked = Instant::now();
    let rx = watch.liveliness().get("demo/settle")
        .timeout(Duration::from_secs(5))
        .with(flume::unbounded()).await?;
    let mut errors = 0;
    while let Ok(r) = rx.recv_async().await {
        if r.result().is_err() { errors += 1; }
    }
    println!(
        "the GET took {:?}, {errors} error replies, {} token(s) told by its end",
        asked.elapsed(),
        told.load(Ordering::SeqCst) - before,
    );
    tokio::time::sleep(Duration::from_millis(500)).await;
}
// In the window: a GET that takes well under 1 ms (the reference: 0.24 ms),
// no error reply and no token told. Out of it: the token told, then the
// GET's end (the reference: 41–45 ms).
```

By the source, a GET asked inside the listener's callback, with `.wait()`,
would land in the window at every reopen: the callback is called in place,
before the face is made (step 2). That variant was not run either.
