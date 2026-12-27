# zk2: the zenkey redesign

zk2 is what zenkey is on `main`: a small, typed, introspectable
**interface-contract and reflection layer over Zenoh**. It serves control, perception, mission,
payloads, hardware abstraction, simulation and ground segments, and also
supervision. v1 (the RFC set in the `v1` branch's [`rfcs/`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/v1/rfcs), frozen at v1.50) is the keyspace of
a fleet-observability product; zk2 keeps v1's hard-won lessons and drops its
observability shape.

**Status: built, and released from `main`.** The four libraries are on
crates.io since 0.20.0 (2026-11-07), and the three tools ship with each
release since 0.23.0 (2026-11-28). [`CHANGELOG.md`](../../CHANGELOG.md) has
an entry for each release from 0.23.0 on. The wire and the authoring format
may still change from one 0.x to the next. One adopter runs zk2,
zenoh-modem.

**What is open** is under epic
[#585](https://git.marcpardo.eu/marcpardo/zenkey/issues/585): the wire
([#975](https://git.marcpardo.eu/marcpardo/zenkey/issues/975)), the guide and
the examples ([#921](https://git.marcpardo.eu/marcpardo/zenkey/issues/921)),
the profiles with no text yet
([#613](https://git.marcpardo.eu/marcpardo/zenkey/issues/613)) and the
adopters ([#614](https://git.marcpardo.eu/marcpardo/zenkey/issues/614)).

## The record, in order

| File | What it is |
|---|---|
| [`brief.md`](brief.md) | The original redesign brief. |
| [`r1-analysis.md`](r1-analysis.md) | Part 1: the review request sent to the brief's author. Part 2: **r1**, an independent analysis of the brief against the v1 repository and prior art. |
| [`r1-review.md`](r1-review.md) | The brief author's review of r1. Every ruling is kept; the wording is condensed. |
| [`r2.md`](r2.md) | **r2**: r1 revised by that review. Adds the `zk2/` grammar major, exclusive-by-default ownership, normative state timestamps, hash-verified contract retrieval, behavioural profiles. |
| [`architecture.md`](architecture.md) | **The design of record: r4.** r3 redesigned the data plane from twelve use cases. r3.1 is the issue review (decisions, sourced corrections). r3.2 is the check against the three adopters (ZenSight, zenoh-modem, tcgui). r3.3 folds in the gaps found by mapping their contracts (D1–D26). r4 folds in the spike: the maintainer's decisions of 2026-10-08, and E1–E19 (§0.4). |
| [`spike-report.md`](spike-report.md) | **The spike report** (complete, 2026-10-08): the environment, the decisions table that r4 settles, and one section per spike. Raw data is in [`spike-results/`](spike-results/), copied from branch `zk2-spike` (tag `zk2-spike-final`). |
| [`codegen.md`](codegen.md) | The design note of `zenkey-build` 0.20 (#611): what a contract generates, and why. |
| [`tooling-guide.md`](tooling-guide.md) | **The tooling guide** (guidance): how the reference tools meet [`spec/observer.md`](../../spec/observer.md), which holds the rules since #925 (the judgement shape, silence never being a verdict, and the observer obligations that cite evidence); the obligations that stayed for want of evidence, recording and replay, what did not carry over from v1 (RFC 13), and how the tools test themselves (#612). |
| [`migration.md`](migration.md) | **The migration note** (non-normative, #614): for a team on v1 weighing zk2. The concept map from v1 to zk2, the steps of a port, the tools' changes, what waits on #613's profiles, and each adopter's position. |
| [`upstream/`](upstream/) | Twelve draft reports on zenoh behaviour (the storage manager, S5; ACL denies on router links, S3; since 2026-10-24, a liveliness GET beside a liveliness subscriber of its own session, #830, with its zenoh-only reproduction in `upstream/liveliness-get-repro/`; since 2026-10-25, a liveliness GET that ends "complete" at the interests timeout, #851, a namespaced session that never hears a token withdrawn by key, #872, and a liveliness GET its caller stops waiting for still answered in full, #882; since 2026-10-26, the admin space replying under the routing tables' read lock, so a declaration in between freezes the node, #890, with its zenoh-only reproduction in `upstream/adminspace-reply-repro/`; since 2026-11-01, a key expression a router declares toward a face that invalidates no cached route, and a routed reply that always carries its key as text, #980; since 2026-11-02, a declaration a medium lost never repaired while its transport stays up, #988 L4; since 2026-12-22, a TLS link whose reader and writer race, which drops it or crashes the process, #1299, with its zenoh-only reproduction in `upstream/tls-link-race-repro/`; since 2026-12-24, a transport's open told before the session's interests are declared again, so a liveliness GET asked at the event can end complete and empty, #914, drafted for #936 from the source and the measurement of 2026-10-28). **Not filed** (maintainer, 2026-10-08; each later one likewise). They are kept as records. |

## Rules for this directory

- **The r-number moves only through a reviewed revision.** Every revision
  carries a "what changed since rN" table, as r2 and r3 did.
- **Section numbers are stable.** r3.x and r4 keep r3's section numbers,
  so issue citations of the form `r3 §x` stay valid. r4 added §0.4 and
  nothing else at the top level.
- **The spike's code is throwaway.** It lives on branch `zk2-spike` and is
  never merged. Its results and `spike-report.md` land here by docs PRs.

## v1

**Patch flow for the v1 line:**
1. Fix on a branch cut from `v1`, and open the PR against `v1`. CI runs there.
2. The maintainer tags `0.14.N` on `v1`. The release lane triggers on bare
   tags, whatever the branch.
3. Dispatch the crates lane with `ref: "0.14.N"`, never `main`: from
   `main` it publishes zk2's crates (#929).
4. Production source builds track `--branch v1`, or pin the latest `0.14.N`
   tag.

- **Frozen.** The v1 convention is frozen at RFC v1.50: errata only.
- **Maintained.** v1 is maintained on the `v1` branch, released as 0.14.x
  patches (#587).
- **Gone from `main`.** The strangler layout (#615) built each v1 tool on
  `main` against the v1 libraries pinned from crates.io until it was ported
  to zk2. zengui was the last (#614): no member of `main` links the v1
  libraries now.
