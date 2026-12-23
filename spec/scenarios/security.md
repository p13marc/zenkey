# Security scenarios (core §11)

Common setup: one router with usrpwd principals: a commander, an actuator,
an autopilot, a frontend and two backends. Grants are generated from
contracts and bindings.

## §1 Grants under `default_permission: deny`

**Expected:**
- A commander's put on its own command key reaches the actuator.
- A put on another principal's key is blocked, and so is a queryable or
  token declared there.
- A service using advanced publication declares its `@adv` queryable and
  token under its Own grant, and a consumer with history reads them.
- A subscription the bindings do not name is blocked.
- A frontend's fan-in GET over `zk2/*/tc/…` gets one reply per backend.
- **Presence within the grants.** A principal with Call on a
  backend's operation reads that backend's instance and interface tokens.
  With its liveliness reads removed from its grant, the same read is
  answered complete and empty (presence.md §6), which is why the grant
  holds them (core §11.1). *Not among spike S14's checks, and not yet run
  against a generator.*
- A contract fetch works for any principal.
- **Inspection.** A tool that inspects `*/tc`, binding and calling
  nothing, reads every backend's tokens and descriptor on the wildcard
  selectors a doctor sends (`zk2/*/tc/@zk/**`, `zk2/*/tc/@zk/instance/*`),
  complete. It reads none of their data, and no presence it does not
  inspect.
- **One principal, both roles.** A principal that runs a service
  and a tool holds Own on its service's prefix, and the tool's presence
  and admin read beside it, and no write beyond its own prefix.

*Spike S14: 13 of 13 checks. Inspection: run against the reference
generator (`zenkey-fleet/tests/acl_live.rs`); both roles: the reference
generator's plans (`acl.rs`, `tests/fixtures/acl/`).*

## §2 Grants under `allow`

**Steps.** The same principals, with each grant compiled into denies of its
complement.

**Expected.**
- Every unauthorized action is blocked, with three exceptions:
  - a put on a wildcard key, which R6 discards at the consumer;
  - where the generator leaves a principal's own keys out of its
    complement (core §11.2), that principal's reads and deliveries
    of its own services' keys;
  - a wildcard call over `zk2/*/tc/…` to an operation that allows fan-out,
    from a principal never granted it. It runs on every backend. Each
    answers a value, and no value reaches that principal: each is denied
    by its own key (core §11.2, §11.3).
- Allow rules alone, under `allow`, block nothing.
- A client that presents no credentials opens no session. The router of
  the common setup knows its principals by user and password, and refuses
  it at the link (core §11.3).

*Spike S14: confirmed live. The wildcard call and the client with no
credentials: the reference generator's live test
(`zenkey-fleet/tests/acl_live.rs`). zk2py runs both too, on its own
generator's block.*

**Generator check.** Remove a consumer's wildcard selector from the
provider's egress grant: the fan-in GET gets 0 replies. Restore it, and
remove the matching ingress `reply` grant: a refusal never reaches the
caller. Remove a wildcard presence selector from a provider's egress
grant: an inspecting tool's wildcard descriptor read gets nothing
from it, while its liveliness read, which the router answers, still holds
the provider's tokens.

## §3 Who answers the admin space (core §4.2, §11.1)

**Setup.** One router R1, an owner, a tool, and a client `S` that is no
router. The tool reads S4's two selectors (core §4.2).

**Steps.**
1. With R1's admin space off, `S` declares a queryable on
   `@/<R1's zid>/router` and answers `{"plugins": null}`. The tool reads
   `@/*/router` and runs S4's check.
2. The same, with R1's admin space on, read-only.
3. Under each posture, generate R1's grants (core §11.1) and repeat step 1
   twice: once with `S` an enrolled principal, and once with `S` an
   authenticated session that is no principal.
4. **A far router.** A router R2 links to R1, both admin spaces on,
   the tool still a client of R1. Then `S` answers `@/<S's zid>/router`
   under its own replier id.

**Expected.**
1. `S`'s answer arrives, on R1's own key, and it is the only answer. Its
   replier id is `S`'s zid, not R1's. The tool holds the answer
   unverified, and the check stays unobservable, never clean.
2. R1 answers too, under its own replier id, and that answer is verified.
   `S`'s is still unverified, so the check is not clean either.
3. An enrolled principal's queryable is refused under both postures. A
   session that is no principal is refused under `deny`. Under `allow` it
   matches no subject and gets everything (core §11.3), so its answer
   arrives, and only step 1's rule (the replier id) keeps the check from
   clean.
4. R1's answer lists R2 as a `router` session, so R2's answer, under its
   own replier id, is verified, and the check covers both routers. R1
   lists `S` as a `client`, so `S`'s answer stays unverified, and the
   check is not clean.

*Measured on zenoh 1.10.1:
- steps 1, 2 and 4, by the reference runtime's
  `admin_spoof.rs` and the fleet's doctor tests;
- step 3, for an enrolled principal under `allow`, by the reference
  generator's live test;
- step 3, in both cases under both postures, by zk2py's generator, built
  from §11 alone.*

## §4 The admin read admits no GET of a node's declaration records (core §11.1, §11.2)

**Setup.** One router R1, its admin space on, read permitted (core §4.2),
under `default_permission: deny`, with the block a generator compiles for
two principals: a tool that reads the admin space and inspects every
service (core §11.1 Tool), and a service principal that does neither.
R1's storage manager runs one storage, `plans`. A session that is no
principal, R1's own, holds a queryable on `@/**` that answers nothing and
records the selector of every GET R1 routes to it. Nothing declares while
a step runs: every session is open and every queryable declared before
step 1.

**Steps.**
1. The tool reads `@/*/router`,
   `@/*/router/status/plugins/storage_manager/storages/**` and `@/*/*`.
2. The tool GETs `@/*/router/queryable/**`, `@/*/router/**` and `@/**`.
3. The service principal reads step 1's three selectors.
4. **How a query is admitted.** Compile the block again with the tool's
   admin read replaced by a wider one, `@/*/router` and `@/*/router/**`,
   and
   repeat step 1's `@/*/*`, then its `@/*/router`.

**Expected.**
1. R1 answers each: its document, `plans` with its `key_expr`, and its
   root document. The recorder hears each selector.
2. Each GET ends complete, with nothing of R1's, and the recorder hears
   none of them: R1 refused each at the tool's face, before
   routing it, so none reached the admin space. `@/**` also reaches the
   tool's own session, whose runtime answers `@/<its zid>/session/**`
   itself.
3. Nothing answers, and the recorder hears none of them. Under `deny`, no
   grant but the admin read reaches the admin space.
4. `@/*/*` is refused, although both of the wider read's keys intersect
   it, and the
   recorder does not hear it; `@/*/router` is answered. A query is admitted
   by inclusion in an allowed key, never by intersection.

*Measured on zenoh 1.10.1:
- steps 1–4 by the reference generator's live tests (`zenkey-fleet/tests/
  acl_live.rs`, `s4_the_admin_read_reaches_no_declaration_record` and
  `a_query_is_admitted_by_inclusion_never_by_intersection`). The suite
  never asks a declaration record beside a writer;
- beside one, with zenoh alone (`docs/zk2/upstream/adminspace-reply-repro/`,
  "Under access control"), beside 500 records of each kind and a client
  declaring flat out. Under step 4's wider admin read, the tool's GETs of
  a router's records, its `linkstate/*`, `@/*/router/**` and the storages
  selector `@/*/router/**/storage_manager/storages/**` froze R1 in 45 of 45
  trials, 43 at the first GET. Under the Setup's admin read, they froze it
  in 0 of 70, `@/**` and each kind of writer alone included, where each of
  6.9 million GETs was refused. The three reads of step 1 froze nothing
  under either (0 of 30), and the wider read refused `@/*/*`.*

## §5 A revoked certificate (core §11.1, §11.2)

**Setup.** Routers N, G and R, each with a certificate of one authority, the
CNs `n`, `node-g` and `node-r`. They link over mTLS: G and R open a link to
N. Each has a client of its own. N's block is generated under
`default_permission: allow`, from an input that enrolls no principal and
revokes `node-r`.

**Steps.**
1. **The CN is matched between routers.** With a block written by hand, N
   denies `put` and `declare_subscriber` on `demo/**` to the CN `node-r`, and
   on `other/**` to a CN no router shows. Each side's client puts on both.
   Do it with R opening the link, then with N opening it.
2. With N's generated block, each client subscribes to, and puts on, a key
   of each kind: `state`, `@state`, `@stream`, `@op`, `@zk`, and a key that is
   not zk2's. Each serves a key of its own and declares a token, and each
   reads all three keys and all three tokens.
3. Compile the same input with `node-r` as a principal's CN. Compile it
   again with a principal bound by a user name instead.
4. **A route through a denied router.** Routers N, R, X and M are a ring, N
   and M each linked to R and to X, and to no other. N and M deny `demo/**`
   to R. A client of N puts on `demo/n` and `free/n`, and a client of M
   subscribes to both. Exchange R's and X's ids, and do it again.

**Expected.**
1. Whichever end opened the link, `other/**` crosses it both ways, and
   `demo/**` neither.
2. N holds both links up. What G's client puts, serves and declares reaches
   N's client, and N's reaches G's. Nothing of R's client reaches either, and
   it hears, reads and sees only its own.
3. The first input is refused. The second compiles, and the generator names
   the user's subject as one that a session of `node-r` can match too.
4. `free/n` arrives in both runs. With one of the two orders of ids, `demo/n`
   never does: the route goes through R, and X's path is not taken.

*Measured on zenoh 1.10.2, by the reference generator's live tests
(`zenkey-fleet/tests/acl_revoked.rs`). Step 4 denies R by its zid, over TCP:
what it shows is the routing, not the identity. In a ring with the ids left
to zenoh, `demo/n` was lost in 2 runs of 6.*
