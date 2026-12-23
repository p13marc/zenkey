# Constrained scenarios (core §1.6, R7, §3.3, §8.1, §8.2, §8.4, §8.5, §12)

Common setup: a vehicle router with 50 services, and a link to the ground
shaped as a serial line at 2,400 bit/s with a 200 ms RTT.

## §1 Attachment (§8.5)

**Steps.**
1. Link the routers router to router. Deny `zk2/**/@zk/**` on the link at
   both ends.
2. Instead, attach one ground session as a client of the vehicle router,
   with the same deny.

**Expected.**
1. The ground sees no token, but the vehicle's denied key strings still
   cross the link (about 11 KB per bring-up).
2. About 17 B crosses per bring-up, and a coverage gap costs about 0.5 KB.

*Spike S3: 11.1 KB against 17 B; a gap 11.8 KB against 536 B.*

## §2 A literal prefix (§1.6)

**Setup.** A zenoh-pico owner with the literal prefix `dep1/zk2/…`.

**Expected.** A session in namespace `dep1` reads its keys as base-relative
`zk2/…`.

*Spike S15.*

## §3 Static binding and unobservable liveness (R7)

**Steps.** The ground binds a vehicle state statically. Nothing crosses the
face for an hour.

**Expected.**
- The binding resolves without presence, and the ground's GET is answered
  whenever the link is up.
- While nothing crosses, a tool reports the provider's liveness as
  *unobservable*, not as down.

## §4 Batches and the lease (§8.5)

**Steps.** Bring up 100 tokens over the link, with zenoh's default batch
size, then with `batch_size = 1024`.

**Expected.** With the default, the link reconnects before the batch
crosses. With 1 KB batches, presence arrives at link speed: about 7 KB in
24 s, with no reconnect.

*Spike S3: default 85 s with 4 reconnects in the probe, never in the full
profile; 1 KB 24 s.*

## §5 A one-fragment descriptor, and pages (§3.3, §4.2, §12)

**Setup.** A zenoh-pico owner and a zenoh-pico reader, each with the
default `Z_FRAG_MAX_SIZE` of 4 KB. The owner serves a collection of 64
members of about 110 bytes each, at the default page size.

**Expected.** Its descriptor is under 4 KB, and a GET of its instance key
returns it whole. The reader's collection read of the 64 members returns
every page whole, each within 1,024 bytes. The reader holds the snapshot
complete.

*Spike S15: the pico's descriptor was answered.*

## §6 A far router in a south region (§8.5, U23)

**Setup.** As §1, but the ground keeps a router of its own, with
`region_name = "ground"`. The vehicle router's `gateway.south` lists its
clients and peers, and the region `ground`. The `@zk` deny is on the face.

**Expected.**
- The vehicle's 200 tokens put about 0.5 KB on the link, and none of their
  key strings.
- A ground client's subscriber and state GET on the vehicle's data work.
- Without the south region (router to router), the same deny leaves every
  key string on the link.

*Spike S3, U23 addendum: 506 B and 0 keys, against 11,330 B and 201.*

## §7 Keys across the face (§8.5)

**Setup.** One router, and an owner that is its client. The owner writes
a stream `…/stream/level`, a templated stream's member `…/stream/axis/roll`
and a state `…/state/mode`. Each step's far client is a client of the
router through a TCP proxy. The proxy counts what crosses toward it.

**Steps.**
1. The far client subscribes to `…/stream/level`, its exact key.
2. It subscribes to the template's selector, `…/stream/axis/*`.
3. It subscribes to `zk2/**`.
4. It subscribes to `…/state/mode`, its exact key, then GETs it.
5. A second pair of routers, the owner behind one in a region the other
   holds south. A client of the north router subscribes to
   `…/stream/level`, its exact key. The proxy, between the routers,
   counts what crosses north.
6. That client subscribes to `…/state/mode`, its exact key.

**Expected.**
1. Each put rides the scope its subscription declared. It carries none
   of its key's text.
2. Each put rides the scope, and carries `/roll`.
3. Each put carries every chunk of its key after `zk2` as text. It is
   larger than step 1's by that text and a byte of length.
4. The reply carries its whole key as text.
5. On zenoh 1.10.2, each put carries its whole key as text. On its fork,
   from `zm-1.10.2-r6`, each rides a scope and carries none of it.
6. On zenoh 1.10.2, each put carries `/mode`, and no more of its key. On
   the fork, it carries none of it.

*The reference: 45–46 B a put in step 1, 52 B in step 2, and 82 B in step
3, its key's 35 B after `zk2` and a byte of length more.*

## §8 A reply across the face (§8.1)

**Setup.** One router. An owner, a client of it, serves an operation.
Its contract recommends `timeout_ms = 1000`. Its reply comes back 1.5 s
after each call: a reply queued behind a radio's traffic. A caller is a
client of the router. Its face states `reply_timeout_ms = 3000` (`link.v2`
§2.1).

**Steps.**
1. The caller calls the operation, setting no timeout of its own.
2. It calls again across the face, setting none either.

**Expected.**
1. No reply comes back. The router answers `Timeout` at the contract's
   1 s, and drops the reply that follows.
2. The value comes back after 1.5 s: the caller waited at least the
   face's 3 s.

## §9 A declaration lost across the face (§8.5, observer §7.5)

**Setup.** One router. An owner, a client of it, puts a stream every 100
ms. Its `freshness.ttl_s` is 1. A far client attaches through a TCP proxy.
On request, the proxy drops the next batch the far client sends, or the
next that holds the stream's key, and forwards the rest. That is a frame
lost below zenoh, its transport left up. The face's medium repairs no
lost frame (`arq = false`) unless a step says so. In steps 1 to 3 the far
client first subscribes to the stream, hears it and undeclares, so its
runtime has declared the key's prefix toward the router.

**Steps.**
1. The proxy drops the batch declaring a consumer's subscription to the
   stream: its `DeclareSubscriber`.
2. The same for a tool's watch of it.
3. **Control:** step 1 across a face whose medium repairs lost frames
   (`arq = true`).
4. On a far client that never subscribed, the proxy drops the batch
   holding the stream's key: its `DeclareKeyExpr`, and the
   `DeclareSubscriber` beside it.
5. **Two readers behind one far router.** A far router attaches through
   the proxy. The owner puts an event every 200 ms too. The far router
   has declared both keys' prefixes, with a first subscription to each.
   Two readers, its clients, each subscribe to both. The second starts
   1 s after the first. For 1.5 s the proxy drops every batch the far
   router sends: its `DeclareSubscriber`s. The transport stays up.

**Expected.**
1. Nothing is delivered for two horizons, 2 s. The subscription is then
   declared again, once, with its repair subscription beside it, and the
   stream is delivered from then on. No second repair follows.
2. The same for the tool's watch.
3. Nothing is delivered for three horizons: the subscription is never
   declared again, and stays silent.
4. Nothing is delivered for two horizons. The subscription is then
   declared again on the scope the router never learned, which mends
   nothing (core Appendix B). Its repair subscription, declared beside
   it, crosses: `…/stream/level$*`. It rides a key expression of its
   own, `…/stream`. The stream is delivered from then on.
5. Nothing is delivered for two horizons. The first reader then declares
   each subscription again, the event's beside the stream's. That
   crosses nothing: the far router holds the other reader's. Its
   repairs, declared beside them, cross: `…/stream/level$*` and
   `…/events/trip$*/*`. Both readers then hear the stream and the event,
   each sample once. The second reader hears before its own two
   horizons, and declares nothing again and no repair.

*The reference: `zenkey/tests/constrained.rs` (§8, §9 steps 1, 3, 4 and
5) and `zenkey-fleet/tests/redeclare.rs` (steps 2 and 5, a tool's
watches).*

## §10 A first-hop device (§3.3, §8.1, §8.2, §8.4, §8.5; observer §3.6, §3.11, §7.1)

**Setup.**
- One router. A device owner at `lab/probe-a` is its client through a
  TCP proxy. The proxy counts each declaration that crosses toward the
  router, by kind and key.
- The owner implements `probe.v1` (`link.v2`'s test contract) and
  `health.v1`, so `freshness.v2` too. It puts a heartbeat covering each
  of the first two (`freshness.v2` §2.4).
- It is configured for a first hop: its three interfaces in its
  tokenless set, and no bundle held.
- The router's block is a `link.v2` device face's that lists the owner,
  under `deny` (`link.v2` §2.5, §2.6).
- On the near side, three clients of the router: a holder of the three
  bundles, a tool, and a consumer bound to `lab/probe-a`'s `probe.v1`
  that waits on presence (R5).

**Steps.**
1. The device starts.
2. The proxy closes its connection. The device's session opens a new
   transport.
3. The device starts a new run (§4.3), so its descriptor changes.
4. **Control:** the router's block keeps `link.v1` §2.6's whole `zk`, and
   the device starts again.
5. **Control:** under step 1's block, the device starts at its defaults,
   with no tokenless set and its bundles held.
6. A device configured for a first hop that also implements
   `zs.catalog.v1`, whose contract uses `redundancy.v1`, is started.
7. **The compact descriptor.** The device of step 1 starts again. It is
   given the deployment catalog of its three revisions (§8.6). It takes
   new runs, as at step 3. The proxy counts the bytes that cross toward
   the router at each descriptor put, at step 3 too. A second tool and a
   second consumer hold no catalog.

**Expected.**
1. Toward the router the proxy counts one `DeclareToken`, the instance
   token's. Under `@zk` it counts one `DeclareQueryable`, the
   descriptor's. No interface token crosses, and no contract queryable.
   - The tool lists the device and its three interfaces from its
     descriptor, each `"token": false`. It reports no missing interface
     token.
   - The consumer's wait ends once the instance token and the descriptor
     are in.
   - The tool retrieves `probe.v1`'s bundle from the near holder.
2. While the link is closed, the tool reports the device's link closed,
   never the device down.
   - Its liveness is its heartbeat's: confirmed until the horizon
     passes, then unobservable, never down.
   - At the new transport the proxy counts step 1's declarations again,
     once each, and nothing more under `@zk`.
3. The tool shows the new run, from the descriptor put it hears.
4. The tool lists no instance at `lab/probe-a`. The device's presence is
   unobservable across the face, never absent. The consumer still
   receives the device's puts and heartbeats, and judges its liveness
   from them (R7).
5. At each transport the proxy counts the instance token, three interface
   tokens and three contract queryables. The tool sees the instance token
   alone: the face denied the rest once it had crossed (Appendix B).
6. The device does not start: step 2 of §8.2 refuses it, and no instance
   token crosses.
7. The device writes its descriptor in the compact form (§3.3, §8.1).
   - Its puts and its GET's reply are under `zenoh/bytes`. Each states the
     run the device writes under.
   - A put across the hop is less than a quarter of step 3's JSON put.
   - The tool holding the catalog reads the members step 1's descriptor
     states, its `meta.zid` among them. It retrieves the three revisions
     from the near holder (§8.4).
   - The consumer holding the catalog ends its wait.
   - The second tool reads the descriptor as not read
     (`unknown_catalog`).
   - The second consumer's wait does not end. The device is unobservable
     to it, never absent (observer §3.6).
   - Toward the router the proxy still counts the instance token alone.

*The reference: `zenkey/tests/constrained.rs` and
`zenkey-fleet/tests/first_hop.rs`. Step 7's put measured 47 B across the
hop, its payload 36 B with a 32-bit run and the zid, against step 3's
695 B and 664 B.*
