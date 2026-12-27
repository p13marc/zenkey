# zenkey

Claude Code loads this file when working in `zenkey/`; the root `CLAUDE.md` is the index.

## v1

v1's `zenkey` (0.11.x on crates.io) is the `v1` branch's, and that branch's
`CLAUDE.md` describes it. Nothing below applies to it.

## zk2

- **`zenkey/`** 0.22.0 (MIT, on crates.io from 0.20.0, #929: its README says
  what changed since 0.21, what 0.22 does not promise and which zenoh unstable APIs it uses; the
  standard bundles are read through `bundles/`, links into
  `spec/profiles/.history/`, so the package carries them, and
  `tests/published.rs` refuses an include from outside a published crate)
  is zk2's session half (#610,
  FE): `ServiceBuilder` → `start()` in spec §8.2's order (exposure checked,
  descriptor D-checked and served, bundles on `complete` queryables, the
  instance token, then the interface tokens), and the running `Service`
  (capabilities, make-before-break `new_epoch`, member tokens). Its
  descriptor (core 0.107, #1126, #1127) states an entry's `minor` only
  where the implementation's contract has one (an authoring file's,
  through `Implementation::new` or `with_bundle`; `from_bundle`, what
  generated code embeds, has none), leaves out every empty member, and
  warns over 1 KB only where `Descriptor::size` does not meet §3.3
  (`tests/presence.rs`' §2 step 8). Since core 0.109 `encode_checked`
  serializes once and counts the bytes it serves (`Descriptor::size_of`),
  with no panicking path: a descriptor that does not serialize is
  `Error::Descriptor`. Its warning names the rest, over the 512 B that
  lets a descriptor exceed 1 KB. `presence`
  reads liveliness on an unbounded flume handler (zenoh#2678), and
  `retrieval` is §8.4. Every wait on a GET's replies, a call's included,
  goes through `wait::Waited`, which ends it 1 s after the GET's timeout
  where zenoh's own timer does not run (#1280: a process that blocks the
  session's `net` thread waited for ever); a read it cuts is incomplete. `pace` (#1274) is `EventWriter::paced`: what the
  rate allows is put as it comes, past it the latest alone is held and put when
  the rate allows (`Budget::wait`, `Refusal::retry_after`), its record built then
  from the number folded into it, its time the offer's. `writer` puts with the contract's QoS, every
  `stream`, `state` and `@state` sample sealed in §7.5's envelope under
  `zenoh/bytes` (an `@stream` sample keeps its record alone under its
  predefined `Encoding`, `Writer::record_encoding` the record's; core
  §4.3, §7.2), and a Zenoh timestamp only on §4.3's table
  (`Writer::is_stamped`: a state with `freshness.ttl_s` above 0, a
  desired resource, a state metric resource, a lifespan's stream, health's
  fault, or every write of a session whose timestamping is enabled)
  (advanced publication for `history`, which always numbers its samples,
  core §2.5; events each on its occurrence chunk's key, its payload
  §7.5's form 4;
  `reliability` through zenoh's `unstable` feature, which the workspace's
  `Cargo.toml` turns on: core §2.4 names it the one QoS field that is
  unstable API in zenoh 1.10.1; an owner that opts in sets it, and one
  that does not, or whose binding offers none, MAY publish reliable,
  zenoh's default (0.68, F-380), and Appendix B says so, read from zenoh
  1.10.1's source), and
  `consumer` reads through a role's bindings: R2 parameter binding, R6's
  wildcard-key discard, R5's presence wait, R7's *unobservable*; its
  presence (`Consumer::present`/`presence`/`wait_for_provider`/`liveness`,
  and `Client`'s and `Fleet`'s `present`/`presence`) is
  `presence::serving`'s: an interface token, or a tokenless interface's
  instance token and a descriptor marking it `"token": false`, absent only
  from a complete read, `Liveness::Unobservable` otherwise, a descriptor
  not read in `Present::undescribed` with why in `errors`, and no read
  past `wait_for_provider`'s deadline, a round it cuts short keeping what
  it found (#1015; observer 0.26 §3.6 binds it); across a face
  (`across`) every one of the `Consumer`'s reads, and `Client`'s and
  `Fleet`'s `present`/`presence`, waits at least the face's reply timeout
  (`reply_wait`, `Settings::read_wait`), `wait_for_provider`'s rounds the
  longer of 1 s and it, since a first-hop device's presence asks for its
  descriptor across the face (#1264; `constrained.rs`'
  `presence_across_a_slow_face_asks_for_the_descriptor_once`, through
  `common::delayed_link_to`'s 1.5 s toward the reader, counts one GET a read).
  What a subscription holds is bounded by what is live (#1267,
  `freshness.v1` 0.9 §2.5): `Members` holds a state's and a stream's keys,
  never an event's occurrences, and forgets a deletion at the first
  delivery past `with_deletions_kept` (60 s, floored by the ttl and the
  re-read's timeout), out of the view too (`View::forget_deleted`). Once
  one is forgotten, a member it holds nothing of is `Last::Forgotten`,
  unobservable; `members()` still lists a deletion it holds, which
  `check conform` judges. A state's subscription applies core §4.3's
  consumer rule itself (#1266): `Turn` orders each delivery and writes its
  books under one lock, then `hand_over` calls the callback with none held,
  one at a time, so a callback may put or read. A delivery not above the
  last of its run is dropped, counted (`deliveries_outdated`) and confirms
  nothing; `seed` orders its answer's values as the first received.
  `with_every_arrival` opts out: `tool_consumer` in zenkey-fleet does (a
  tool shows what arrived), and the follower, whose fence orders. A read
  of several providers (`read_state`, `replay`) asks them all, then merges
  in the bindings' order, so one silent provider costs one timeout.
  An owner on a first hop (core 0.96 §8.1, #982 H2) is
  `ServiceConfig::first_hop` (`first_hop: true` in a config file, the
  owner example's `--first-hop`): `start()`
  refuses `archive.v1` or a governed interface first, nothing declared,
  then puts every implemented interface in the tokenless set and declares
  no contract queryable (§8.4), so it holds its instance token alone;
  `tests/constrained.rs`'s `s10_*` run `constrained.md` §10 through a
  proxy that copies what the device sends (`Link::capture_up`) and a
  router selecting the device's session by zid under `link.v2` §2.6's
  carve (`zenkey_model::link::zk_carve`); tools
  consume with `Consumer::for_tool` and read presence with
  `presence::liveliness_read`, which flags a GET that ran to its timeout,
  or whose session was cut off while it ran, as possibly incomplete (§8.1;
  `PresenceRead::cut_off_during`, core 0.38: the session is checked again
  when the read ends, by its links, since zenoh 1.10.1 still lists a
  closing transport in `transports()` when it answers the read at the
  cut); every liveliness subscriber goes through
  `presence::declare_subscriber`, which marks its session a watch session
  for good (the tools' through `zenkey_fleet::WatchSession`, in no
  namespace on the wire keys, and `scripts/check-liveliness-seam.sh` keeps
  every tool-side subscriber, barrier and watch session there, #875; the
  runtime's owner-side watches keep `subscriber_needs_history`), and
  `liveliness_read` refuses one (`Error::ReadBesideSubscriber`)
  and a session cut off (`Error::CutOff`), with `presence::settle` a watch
  session's one barrier GET (#830, core 0.37), asking `barrier_key(scope)`,
  the scope's chunks to its first `@zk` and then `@zk/settle`, a key no
  token holds (#851, core 0.41), or a key given, on the wire
  (`settle_at`, `Barrier::at`, #875), and `presence::Barrier` that GET kept,
  lost at the session's next transport event, its round trip one per
  transport state on a task of its own that every waiter shares
  (`Barrier::establish_within`: a waiter that stops waiting leaves it
  running and the next takes it up, its GET waiting the session's
  interests timeout; #882, core 0.44), and never asked at once at an
  open: within `presence::OPEN_MARGIN` (100 ms) of an open that is the
  session's latest transport event the round trip waits out the rest on
  its task, a move meanwhile ending it unasked (core §8.1, 0.56, #914:
  zenoh 1.10.1 tells an open before the session's router face declares
  the subscribers' interests again; `tests/presence.rs`'s
  `a_barrier_round_trip_after_an_open_follows_the_reopen`, 60 of 60); a
  GET whose time reaches the
  session's `routing/interests/timeout` is possibly incomplete
  (`PresenceRead::at_interests_timeout`: zenoh 1.10.1 ends it there with no
  error reply), and the tools' sessions run with 120 s
  (`zenkey_fleet::TOOL_INTERESTS_TIMEOUT`) unless their config states one
  (every liveliness GET goes
  through `presence` too, counted per session by
  `presence::liveliness_gets`, and `scripts/check-liveliness-seam.sh`
  keeps the seam the only one). The
  archive hears owners on `ArchiveConfig::watch` or reads presence every
  500 ms, and R5's wait reads presence. `state`
  stamps every put and delete in band (the `Minter`, core 0.73 §4.3, #976
  A3: `Stamped { stamp, time }`, which `StateWriter::put`/`delete` and the
  typed handles return; one state and event seq per run, never wrapping:
  before it would pass 2^24 − 1 the minter takes a new run and puts the
  descriptor stating it under its own lock, then hands out seq 0,
  `Minter::simulate_seq` for tests; one seq per stream key per run,
  wrapping, kept across a publisher declared again, a takeover or a
  member's writer made again, and a new run past 65,536 stream keys; the
  run from `run::RunStore`, `FileRunStore`'s 2-byte record made durable
  before use, spent at 0xFFFF, an unreadable one read as spent and never
  reset, `ServiceBuilder::run_store` refused once a run is taken and, at
  `start()`, beside `redundancy()`; else a random 32-bit run, drawn again
  while it equals one used; `new_epoch` takes a new run, puts the new
  instance's descriptor stating it, then alarms' and desired's re-puts
  under it, then the tokens; `Service::new_run` takes one within the
  instance, as a spent seq does (`Minter::new_run`, the descriptor put
  under the runs lock), nothing else moved or re-put, never for a counter
  reset (core §1.5: that is `new_epoch`); §4.3's table's Zenoh timestamps still minted
  above the last, catch-up included; the clock guard stops only a state
  write that carries a Zenoh timestamp since #978 F6 (`mint_state`
  refuses when `timed` or the session stamps; `new_epoch` refuses early
  only for desired's authors, or alarms on a stamping session; a covered
  member's held write clears its store bit, not `set_vouched`'s switch,
  until a put goes through, core 0.90's F-461, a candidate's stamping
  session the case: `s2_a_candidates_held_put_clears_its_bit`); `start()` reads the session's timestamping for its mode,
  `Minter::session_timestamping`, and warns naming core §8.2) and answers
  GETs with the bytes put, a `reply_del` whose attachment is the delete's
  envelope, each with the mutation's Zenoh timestamp where it had one,
  within the window (a `freshness.v2` member's last confirmation in its
  place, a tombstone's the timestamp minted at its delete, core 0.89); `Consumer::get` is S4's owner-only
  `All`+`None` GET (core 0.100, #977 E3), silence being `StateGet::Silent`
  and a complete snapshot of no entry `Answered` with none; `ValueOrder` is
  S7's consumer rule, per key, a value under an id other than the held
  value's accepted, handed every value from a consumer's first on, a
  seed's replies included (core 0.68; since 0.73 by run and seq,
  `state.rs`'s `s7_late_joiners_across_runs`); `Consumer::get` returns
  every reply at the GET's end, so inside a seed a consumer holds the
  value of the run that answered until the key's next value (core 0.69,
  `s7_late_joiners_across_runs_inside_the_seed`). `examples/archive.rs`
  (#977) is its black box, driven from its `--help` (`--record`, `ready`,
  `aligned`, `held`/`gone`, stdin `align`/`last-known`/`quit`;
  `tests/archive_example.rs`). Since #1101 the archive holds a clone of
  the watch session handed in (`Watch::Subscribed::_session`): zenoh closes
  a session when its last handle drops, and the example handed in its
  only one, so its subscribers had been silent from `start` on;
  `the_archive_example_aligns_after_a_link_cut{,_in_a_namespace}` cut and
  heal a router link and see the alignment it then makes alone. `archive` is a
  minimal `archive.v1` (§4.4): records, refuses outdated puts, aligns on
  positive evidence only, and `last_known` reads it as last-known, never
  current (`LastKnown::inband` and `mark()`, its in-band stamp, A3; the
  typed reads alike since A4: `typed::LastKnown::inband`/`mark()`, and
  `typed::get_answer` → `typed::StateAnswer` keeping each key's in-band
  stamp, which `typed::get` and codegen's `get_*` drop, a generated
  consumer reaching it through `inner()`).
  `freshness.v2` (#978 F3, core 0.82; `heartbeat`): `implement` of a contract that uses it and has a collection covers it in the `Store` (each collection's `Digest` toggled at each put and delete, each live member's bit) and the `Minter` (`Writer::is_stamped` drops §4.3's row 1: its puts carry no Zenoh timestamp), and implements `freshness.v2`'s standard contract beside it (`heartbeat::BUNDLE`, `spec/profiles/.history/freshness.v2/`, `stream/heartbeat/{iface}` exposed; implementing it again is no change); `start()` spawns one task per covered interface after the tokens (`Beat`: every `REFRESH_LEAD` × half the shortest horizon, the body from the store's books, the map bit per collection exposed, available and not gated off, the key's own stream seq, its writer through the interface's gate so a standby sends none, the time from the minter's clock under the service's deployment epoch (`Beat::epoch` from `Service::deployment_epoch`, the catalog's as its frames', else 0; v2 0.6 §2.4, #1080: `heartbeat::EPOCH` is gone, and `heartbeat::time_at` writes an instant with no code, before the epoch or 2^32 s on, as the unknown time; `profile_freshness_v2.rs`'s `a_heartbeats_time_counts_from_the_catalogs_epoch`), the time unknown while the clock guard holds, every bit as at any other time since F6; `Store::heartbeat` takes no `vouch`), and `close()` stops them first (`heartbeat::Tasks` aborts on drop); the body is written before its seq is minted, and a put that fails gives its seq back (`Minter::unmint_stream`), so readers read no false gap, and one instant from `Minter::now` before the put is both the body's time and the confirmation its replies carry (the clock's reading, never `Minter::time`'s minted one, so a clock stepped back gives a time behind the last: core 0.128 §4.3's "A collection's times", #1279; a snapshot's time and a put's confirmation the same; `Store::confirm` replaces a confirmation made before the heartbeat read its time whatever it reads, never one a put made after; `profile_freshness_v2.rs`'s `a_collections_times_follow_the_owners_clock_back`); a covered `StateWriter` runs no refresher, `set_vouched` is its bit (`set_refresh` its old name, `is_vouched`, `is_covered`), and its replies carry the last confirmation (`Entry::confirmed`, set at each put and at each heartbeat that vouched for the stamp it read); a subscription re-reads a provider's collection by S4's GET after two divergences, on `zenkey_model::grammar::template_selector`'s base-relative selector, an answer replacing the view only when complete (no error reply, zenoh's `Timeout` at the GET's timeout among them, no page refused, every snapshot's pages, no cut-off; `tests/heartbeat.rs`'s namespace test). Since #1263 the session's interests timeout is no term: zenoh ends a liveliness GET at it, never a data GET, and every face zenoh-modem ships states it below the reply timeout, so a slow face's whole answer was thrown away and asked again at every heartbeat. A re-read that replaced nothing is counted (`Subscription::rereads_incomplete`) and logged at info, and `reread_once` asks that provider's collection again only after a back-off of the re-read's timeout from its end (`Seen::reread_after`, lifted by a complete one); `tests/constrained.rs` holds both (`a_re_read_slower_than_the_interests_timeout_replaces_the_view` behind `common::delayed_link_to`, `an_incomplete_re_read_is_counted_and_asked_again_after_a_back_off` behind a queryable that holds the GET) (`Subscription::rereads`/`last_reread`, `Consumer::with_reread_timeout`, `REREAD_TIMEOUT` 5 s; `View::reread`, what was heard since the ask kept where newer), and `Subscription::seed` folds a late joiner's own GET; `tests/profile_freshness_v2.rs` is `scenarios-v2.md` §1–§7 over `tests/contracts/beacon.v2.toml`; the owner example's `vouch <iface> <resource> [<value>...] on|off` sets a member's bit.
  `health`, `alarms` and `config_v1` (#978 F4): each embeds its standard contract's revision 1.1, which uses `freshness.v2` (`health::FINGERPRINT` 60a43745…, `alarms::FINGERPRINT` e2b48d58…, `config_v1::FINGERPRINT` 4778b0aa…), so its states are covered and never re-put: the heartbeat covering the interface vouches for the status, each firing alarm, the view and the status. `set_confirming` is the member's bit, `is_confirming` reads `StateWriter::confirm_period` (`REFRESH_LEAD` × ttl/2 whoever confirms) and `is_vouched`; an alarm's bit is cleared before its resolved put; health's `clock_ahead` repeats at the period of the heartbeat covering `health.v1` (`heartbeat::period`, 28.5 s; #978 F6, which also frees the status: no `Health` call is held unless the session stamps). `alarms_with` still takes a `freshness.v1` revision, which re-puts. `health_with`, `health_v2_with` and `config_v1_with` (#1151) implement another revision of their interface, refused when it is another interface: its `freshness.ttl_s` sets the heartbeat's period and, under `health.v1`, the `clock_ahead` fault's (`Inner::period`). The scenario suites run their horizon waits on `tests/common::short_horizon`'s copy (`freshness.ttl_s = 6`, in memory; alarms' stays 4), every reader holding it, and keep the standard contract's in the slow tier (`…_at_60_s`, `#[ignore]`d). A resolve whose put fails restores the alarm's bit as it was (`StateWriter::is_vouched` read before it is cleared, #978 F5): an alarm its owner stopped confirming stays unconfirmed. `tests/contracts/configs.v1.toml` uses `freshness.v2` since F5 (its one state has ttl 0, so no heartbeat covers it); `beacon.v1` and `tasking.v1` keep `freshness.v1`, as their scenarios state them. `tests/common`'s `heartbeats`/`assert_cadence` read a profile's heartbeats raw; the profile suites judge each owner fresh past its horizon with no re-put.
  Snapshots (#977 E2, core 0.97 §7.5's form 7, read, `Latest` kept): `inband::Read::Snapshot` (the page as it arrived, its body read or refused), `Undecodable::Snapshot` (`snapshot` where a record is read, a subscription's included; a refused body by its token), `inband::replies` (a page's entries as the per-key replies they stand for, on their member keys, no Zenoh timestamp), `is_snapshot`; `Consumer::get_answer` reads each entry of its resource's collection (`collection::coll_of`) as a value or a deletion with its stamp, one value per key by §4.3's consumer rule, and `StateAnswer::snapshots` holds each `collection::Heard` (`complete` false while one is incomplete: under `Latest` a paged snapshot arrives as its last page); the freshness re-read reads entries; `archive`'s alignment records an owner's entries (`entries_of`, filtered by the recorded selector), a page from a peer or heard live never recorded; `tests/snapshot.rs` over `tests/common/snapshot_owner.rs`, which the fleet's `seeding.rs` and zenctl's `live_zk2.rs` include too. E3 (core 0.100, the flip): `Store::answer` answers per collection (`state::Answered`, from `service::answered`: each exposed state resource's snapshot key, coll, tag, per-key-ness — §4.3's table, a desired resource, a metric, a governed interface — and horizon), a collection read (`<snapshot key>/**` included) with its snapshot in pages of `ServiceConfig::snapshot_page_bytes` (`DEFAULT_PAGE_BYTES` 1,024), a member read with each member's, a concrete key at no member with a snapshot of no entry, a per-key resource with a reply per key; asof from `Minter::as_of` (seqs pending from `mint_recorded`/`mint_seq` until `settle`), a live entry's confirmation 1 while its bit is set else 2 with its last confirmation; `Consumer::get_selectors` (the collection read where nothing is bound) and `get_answer` under `None`, entries filtered by `collection::is_member`, `StateAnswer::confirmations`/`omitted`, the omission rule (`collection::omit`) applied once the owner's descriptor stating the snapshot's run names the consumer's revision (`answer::runs_revision`, F-497; none answering, the deployment's word; a read that failed, an error reply, its timeout or a descriptor that does not read, drops nothing, logged once: review-bot on #1086, `tests/snapshot.rs`' `a_failed_descriptor_read_drops_nothing`); the re-read a collection read under `None`, `View::confirm` from each entry's confirmation, and `Subscription::seed` the same; desired's slice GET under `None`; the archive aligns by `owner_reads` (collection reads), dropping what the owner's complete snapshot omits (`Rec::heard` for the guard; judged again as it drops, after the descriptor's read, #1028), `last_known` under `None`; `tests/state.rs`' `s14_*`, `s10_*`, `s5_an_archive_drops_*`. E4 (the old read path removed): a `reply_del` on a member of a collection the owner's revision answers by snapshot (`collection::stray_reply_del`; since core 0.102 the revision the owner's descriptor stating the deletion's run names, retrieved by fingerprint where it is not the reader's, the reader's own where no descriptor answers, none for a failed read: `answer::stray_reply_del`, in `get_answer` and the archive's `entries_of`; `tests/state.rs`' `s15_an_owner_on_an_earlier_revision_answers_per_key`, health.v1 1.0 against 1.1) is no owner's answer: `get_answer` counts it undecodable, `Undecodable::Envelope(collection::STRAY_REPLY_DEL)`, token `form`, never merged; the freshness re-read skips one on a followed collection that is no per-key resource (`Followed::per_key`); the archive aligns from none of the owner's (`entries_of`), a peer's staying a deletion. `Store::answer` answers per key only a per-key resource's members: a key under the root that no exposed collection holds is not answered. `answer` is public for `answer::owner_revision` (`OwnerRevision::{Named, Unreached, Unread}`, the owner's descriptors read under the key's namespace prefix; descriptors that reach the reader with none stating the run are `Unread`, a lone one stating no run among them since core 0.102, F-507), what the fleet's seed maps an index by; `runs_revision` reads it. `tests/snapshot.rs`' `a_reply_del_on_a_collections_member_is_undecodable`. Every state GET in the tests is `None`: `Latest` stays only in `operations.rs` (two calls, O6's control) and as `Why None`'s control on a state GET, `state.rs`' §14 step 4 and `snapshot.rs`' `a_paged_snapshot_is_read_whole_under_none`, each saying so. #980 C2b (core 0.101's event, read both ways, no writer change until C2c): `inband::read` reads an event (form 4) as `Read::Enveloped`, its record the payload and its key's occurrence chunk its stamp, so `Delivery::inband` is the key's; `inband::event_time` reads its time from the put as it arrived, which `Delivery::occurred` carries; `Consumer::replay` filters by an occurrence's time (its event's under the consumer's epoch, or its ULID's; an unknown one never judged) and orders by it, then by the run's value (a fixed tiebreak, not an order of runs: review-bot on #1093) and seq, the unknown after (`replay_order`); `tests/state.rs`' `a_replay_reads_ulid_and_occurrence_keys_in_order`. #980 C2c and C2d (core 0.103, the flip): `EventWriter` keys each occurrence by its stamp, `Minter::mint_event`'s or `put_sealed`'s (`…/<template>/<occurrence>`, `wire::Event::chunk`), and writes form 4 with its time under the service's deployment epoch, which `EventWriter::new` takes: `put` the clock's, unknown while the clock guard holds (`Minter::is_ahead`), `put_at` the time given (its key still the next seq), `put_untimed` unknown. `writer::{ulid, ulid_time}` are gone; a request id is `call::request_id` (a lowercase ULID, no key's chunk). `Consumer::replay` reads the event's time alone. Core 0.104 (zk2py round 107's F-514): a put on an events key whose payload is no event (a mutation, or a sample with no envelope) is neither delivered by a subscription nor replayed, `inband::Undecodable::NoEvent`, token `form` (`Subscription::undecodable` counts it; a replay warns and skips it); a delete is unchanged. `tests/state.rs`' `s8_events_replay` is §8's 1,003 occurrences across a restart and step 4's two puts that carry none, on a subscription opened before them, each refused as `NoEvent` (`Consumer::with_refused`) on a key that reads as an occurrence (review-bot on #1104), and the order test is `a_replay_orders_by_time_then_by_run_and_seq`, a ULID's key refused; `tests/common`'s `instant` and `occurred` read an event's time. Core 0.105 (round 108's F-521, F-522): a delete on an events key is never delivered either, heard or replayed; both paths ask one helper, `inband::admit_event` (a refused envelope by its token, then `form` for a sample that carries no event, then an event's record by its layout, so a heartbeat, a packed event with no envelope and a mutation whose record the layout refuses are `form`; a delete's attachment parsed there as §7.5 parses it, `trailing` say, since `inband::read` reads one that does not parse as no envelope), and `Consumer::replay` hands each occurrence it skips to `with_refused`'s callback, a replay's count; `s8_events_replay`'s step 4 deletes a third key (its union storage drops a key on a delete, as a tombstone answers nothing) and counts the subscription's three and the replay's two, each `form`.
  Heartbeats (#978 F2, core 0.81's form 6, read): `inband::Read::Heartbeat` (the body as the payload, its key's stamp, its revision's tag), refused where a record is read (`Undecodable::Heartbeat`, `Read::undecodable`; desired and the archive too); a subscription to a collection (a state with a horizon, no template parameter bound) also subscribes each provider's `zk2/<sys>/<svc>/freshness.v2/stream/heartbeat/<iface>` and folds it into a `freshness::View` per provider from its deliveries, so `Subscription::freshness` ages a member from its last confirmation and reads a heartbeat lost as incomplete (`confirmed`, `heartbeats`, `heartbeats_unread`, `reread_due`; `Consumer::subscribe_confirmed` hands each `Confirmation` over, and `Consumer::subscribe_heartbeats` (#990 V6) each heartbeat the view read, a `HeartbeatRead`: its stamp, `lost` from `Applied::Read`'s gap, and its section `Confirmed(keys)`, `Diverged` or `Absent`, a section not followed none; `subscribe_confirmed` is it filtered to `Confirmed`); `tests/heartbeat.rs` puts hand-written heartbeats.
  Owner heartbeats read (#1110's H2b, `freshness.v2` 0.9 §2.5; no owner sends one until H3): `heartbeat::BUNDLE` is the standard contract's revision 1.1 (`9e07704d…`), whose optional `stream/heartbeats/{class}` (`heartbeat::OWNER_HEARTBEATS`) a service that sends heartbeats alone lists `unavailable` (cause `config` since H3, below), so every descriptor of a `freshness.v2` owner gained that entry. A subscription to a collection also subscribes each provider's owner heartbeat key of the collection's class (`heartbeat::owner_key`; the key says the layout, `owner_class`, never the bytes) and holds a `freshness::Views` per provider, one view in it. Each owner heartbeat is read by `Views::apply_owner` through the catalogs the consumer holds (`Consumer::with_catalogs`, which `with_catalog` and a service's own consumers set; `catalogs()`) and the one its owner names: `answer::owner_catalog(session, key, run, timeout)` → `OwnerCatalog::{Named, Unreached, Unread}`, the descriptor stating the put's run, read once a run on a task of the subscription's within `Consumer::with_owner_catalog_timeout` (`OWNER_CATALOG_TIMEOUT`, 5 s; `across` floors it at the face's reply timeout, as it does `with_reread_timeout`'s; #1146, where a descriptor took 5.7 s over RF and a 5 s read named nothing for minutes), the owner heartbeats heard meanwhile kept in order (`Named::pending`). With presence unavailable (`with_presence(Presence::Unavailable)`, the providers across a face where no descriptor crosses) no descriptor is read: the last catalog given is the deployment's word at once (#1146; the fleet's tool consumers set it for `--across-face`). `Unreached` (no descriptor reaches the reader, as across a face) is the deployment's word, the last catalog given; `Unread` names none for its run and stands for `OWNER_CATALOG_RETRY` (30 s) before the next read, never a GET a put (`Subscription::owner_catalog_reads`); at most `OWNER_QUEUE` (64) owner heartbeats wait behind a read; one past it waits for no read but keeps its place, read in its turn behind them through the catalog known when it arrived, or with none (`OwnerBeat::decided`; counted as heard, `owner_heartbeats_unqueued`), never ahead of the held ones, whose sequence it would move so they read `older` (#1146's comment, `freshness.v2` §2.5's "in the order of arrival"); an owner naming none reads every group `unknown_catalog`, never fresh; and a consumer that holds no catalog declares no class key at all, since it could read no group and its members go stale either way (observer §7.5 gives a tool given none no such scope; `Subscription::followed_class` is the class of the collection followed, `None` with none, so a tool can say which key it did not declare, as `zenctl watch` does). Outside a tokio runtime no descriptor is read and no group is. The groups read are handed to the callback under no lock of the subscription's, in order (`Outbox`, `OwnerReader::deliver`), so a callback may call back into its subscription (review of #1139). `Consumer::subscribe_heartbeats` hands one `HeartbeatRead` per group read for the interface, `group: Some(OwnerGroup { class, index })`, `heartbeat` the class key's stamp and `lost` that key's gap; `Subscription::owner_heartbeats()` counts those read on the key, `lost(key)` is `Views::is_lost`, and `freshness()` is incomplete while it holds. A group refused, of another revision, or at an index not read counts in `heartbeats_unread`. Across a face with `arq = false` the class key is declared again after two of `link::redeclare_owner_heartbeat_horizon`. `tests/owner_heartbeat.rs` writes owner heartbeats through the model's writer over `tests/contracts/trio/` (three interfaces confirmed by one put, one lost on the key, a divergence in one group, an unknown index beside a known one, no catalog, an owner naming none, a successor catalog and the `link` key, a failed descriptor read asked once, the queue's order past its bound behind a read held open, a reader with presence unavailable asking no descriptor, a descriptor slower than 5 s behind a stalled `common::Link` waited for by `with_owner_catalog_timeout` and by `across`, and a callback that reads its subscription).
  Owner heartbeats sent (#1110's H3, `freshness.v2` 0.10 §2.4, §3): `ServiceConfig::owner_heartbeat` (`owner_heartbeat: true` in a config file, the builder method, the owner example's `--owner-heartbeat`), **off unless set**, since a reader given no catalog declares no class key and reads a covered interface stale (§2.4's "Readers first"): turning it on is the deployment's decision, and no default was flipped. It needs a catalog: `start()` refuses the option without one at step 2, nothing declared (`ServiceBuilder::settle_owner_heartbeats`, `Error::NotExposed`), and the example refuses `--owner-heartbeat` without `--catalog` at its parse. Covered (`heartbeat::cover`, `Service::owner_heartbeat_cover`): each implemented interface with a collection whose revision the catalog lists, in ascending order of the indices, at most 15 groups a key, an interface that would be a sixteenth on either of its classes' keys keeping its heartbeat whole; one the catalog does not list keeps its heartbeat too. `start_heartbeats` spawns no `Beat` for a covered interface (never both forms) and one `heartbeat::OwnerBeat` per class that a covered interface has a collection of: its writer on `stream/heartbeats/{class}` (`OWNER_HEARTBEATS`, `OWNER_PARAM`), ungated, each group (`heartbeat::Covered`) asking its own interface's gate at once and never waiting (`Gate::try_write`, review of #1144: `Gate::write` refuses a standby at once too, but queues behind a step-down's `close_writes`, which waits for every write in flight, and the owner heartbeat held the other groups' guards meanwhile; `gate::tests::try_write_never_waits_behind_a_step_down`), so a standby's group, or one whose step-down is closing its writes, is left out of that put and takes nothing from the groups beside it, a serving one's write guard held from there to the put, the only await under it; a put that would hold no group is not sent; each group's map the exposed collections of the key's class alone (`Store::heartbeat` under that mask, `Group::of`); every `REFRESH_LEAD` × half the shortest horizon among the covered collections of the class (`heartbeat::owner_period`); the body written before the seq, a failed put's seq given back, one instant the time and the confirmation of every member any group vouched for, as `Beat`; the stamp `Minter::mint_stream`'s on the class key, so the run is the one the descriptor states, which a reader finds the owner's catalog by. The descriptor's row is decided at `start()`, no longer in `implement`: `stream/heartbeats/{class}` exposed while an interface is covered, else listed `unavailable`, cause **`config`** (it was `build` while the runtime could send none: core §3.3's cause says "why the resource is absent here", and here the deployment's configuration leaves it out, the option or the catalog; `freshness.v2` 0.10 §3 says so), an application that listed it itself taken at its word and covering none; both rows go through `ServiceBuilder::expose` and `unavailable`, and a service on a revision of `freshness.v2` without the resource (1.0, implemented by the application first) covers none, lists no row, logs once when the option is set, and `start_heartbeats` looks the resource up only when something is covered (review of #1144: H2b's `implement` refused such a service, and H3's start did). `cover` counts a revision's classes whatever the instance exposes, as §2.4's "one group for each covered interface whose revision has a collection of that class" says, the exposure being the group's map bits. `tests/profile_freshness_v2.rs`'s `s8_an_owner_heartbeat` is `scenarios-v2.md` §8's steps 1 and 2 over `tests/contracts/{beacon.v2,dial.v1,pulse.v1}.toml` (16-bit runs from a `FileRunStore`: 34 and 19 bytes; S behind a second router and a `Link` it cuts) and `s8_an_owner_heartbeat_across_a_face` its steps 3 and 4 (R1 running each plan: its denies under `allow` on the sessions the face selects by link protocol, a unix stream socket, and its downsampling block; the `host` key's 36 bytes on a 32-bit run read on the near side); beside them `the_owner_heartbeat_is_off_unless_the_deployment_sets_it`, `an_interface_the_catalog_does_not_list_keeps_its_heartbeat` `a_standbys_group_is_left_out` (a candidate of a governed interface alone sends nothing on either key until it takes over), `a_standby_interface_never_stalls_the_groups_beside_it` (a standby on a governed interface beside an ungoverned one: its `host` key at its period for 5 s with the ungoverned group alone, both groups after the takeover, one sequence throughout) and `an_owner_on_the_first_revision_sends_heartbeats_alone` (revision 1.0 from its bundle, option off and on). `health`'s `clock_ahead` still repeats at `heartbeat::period` of `health.v1`'s own layout, 28.5 s, whatever the class key's period: within `health.v1` §2.5's 30 s, and longer than an owner heartbeat's period where another covered interface has a shorter horizon.
  Frames (#981 K2, core 0.83 §7.7, no writer until K3): `inband::Read::Framed` (the body as the payload, record 0's stamp, the frame form's tag), `inband::admit_frame` on a frame resource (`Frame::parse` by its layout, `Undecodable::Frame(refusal)`, a mutation or a put with no envelope `Undecodable::Mutation`), a frame anywhere else `Undecodable::Framed`; a subscription to a frame resource keeps a `frame::Reader` per key (base-relative, as a namespaced session hands it; a refused frame noted by `Reader::refuse`, so `Applied::refused` names it in the next frame's gap), `Delivery::frame` a `consumer::FrameRead` (layout, `Applied` and the consumer's deployment epoch, which its record type's `time` fields read under as a packed record's do: `reading`, `field`); `tests/frame_reader.rs` puts hand-written frames on `tests/contracts/frames/linkframes.v1.toml`. Frames written (#981 K3, core 0.87): `frame::FrameWriter` from `ServiceBuilder::declare_frame_writer` or `Service::frame_writer` (the resource's one key, its QoS, budget and gate), over `zenkey_model::frame::Framer`: `record`/`record_at` (a §7.6 record's bytes), `record_json`/`record_json_at`, `record_slots_at`, `flush`, `open`; a completed frame's `n` seqs from `Minter::mint_stream_n` (record 0's in the envelope, the next frame's after its last record's), its body written under that run, given back by `unmint_stream_n` when the put fails, the framer told only once it is sent; record 0's time from the minter's clock less the record's age, under the deployment epoch, unknown while the clock guard holds; `simulate_loss` takes the next frame's seqs and puts nothing (`frames.md`'s lost frame). A plain `Writer` of a frame resource is refused (`declare_gated`; `declare_framed` is the frame writer's own), so no mutation reaches its key. `typed::FrameWriter<C>` is codegen's. `tests/frames.rs` is `spec/scenarios/frames.md` §1–§6; the owner example's `--frames` drives `linkframes.v1` (`owner/frames.rs`: `frame record|flush|lose|mutation <resource>`, `frame new-epoch|new-run`).
  `inband` (#976 A2) reads every data sample as core §4.3 writes it: an envelope's record as the payload and its run and seq as `Delivery::inband`/`StateAnswer::inband` (`mark()`, `ValueOrder::accept_mark`, the one way in since A4 removed `ValueOrder::accept`); a refused one undecodable, never delivered (`Subscription::undecodable`); a sample with no envelope (an `@stream` sample, a foreign key's, one that broke §4.3) read as it arrived and ordered by its Zenoh timestamp (core §4.2); the archive orders by it, refusing an outdated put only within a run.
  Operations (#621, FH): `operation` serves a `complete` queryable that
  refuses fan-out (O2) and answers `unavailable` with its cause before any
  handler runs (O3), and a call left without its reply gets `internal`,
  never silence, as does one whose handler panicked, or ran past the bound
  `OperationServer::within` states (each handler is a task of its own,
  `operation::ended`; no bound unless stated, since past it the handler is
  aborted at its await, #1280); `client`'s `Client` calls one explicit address
  (`BestMatching`, retrying only idempotent operations, O4), and its
  `Outcome` keeps a value, an envelope and silence apart (O5); `Fleet` fans
  out only to `fanout = "allowed"` (`All` + `None`), attributing each reply
  by its key (O6); `ownership::split_brain` is §6's token check. At most
  once holds only while one instance serves: exclusivity is
  `redundancy.v1`'s (#613).
  The forms alone (#985 C4b; C4d, core 0.99, removed the bare wire):
  `client::classify` reads a `reply_err` by `envelope::read_error` into
  `ErrorReply::{Refused, Transport}`, any other `Encoding` than
  `zenoh/bytes` the transport's, an earlier core's envelope included;
  `call::Refusal` (`code`, `message`, `cause` by name, a form's detail its
  `Detail::Bytes`, `form: Option<ErrorMark>` with tag, as-of mark and
  whether a message came, `None` only for `From<OpError>`, an `Api`
  double's; `detail_as::<C>(wire)`, `relay`) is `Outcome::Refused` and
  `Replies::refusals`; `OpError` holds the same fields (`code`, `message`,
  `cause`, `detail`); `call::Transport` (`encoding`, `payload`,
  `refusal`; `Display` `zenoh/bytes: Timeout (no error form:
  sample_kind)`, hex for non-UTF-8) is `Silence::transport` and
  `Replies::transport`, silence that an idempotent call retries after; an
  `Answer` reads its value form (`Answer::new(addr, sample, op.encoding)`,
  `form()` → `ReplyForm::{Value, Refused, NoForm}`, the last two
  malformed and answers all the same, `mark`, `tag`, `record` →
  `Result<_, FormRefusal>`, `value` on the contract's encoding), and
  `typed::call` decodes the record by CH's tag. `tests/common/forms_owner.rs`
  is a raw owner answering in the forms, beside an earlier core's
  envelope and a value under `application/json`, which `operations.rs`'s
  `a_caller_reads_the_forms_alone`, the fleet's `zk2_core.rs` and
  zenctl's `live_zk2.rs` include.
  The flip (#985 C4c, core 0.94): an `OpSpec` holds the operation's
  `zenkey_model::forms::Forms`, the service's `Minter` and deployment
  epoch; `Call::reply`/`summary` write the value form (tag the
  `response`/`summary` type's) and `refuse` the error form (tag the
  `error` type's or 0, `operation::error_form`: code and cause by number,
  an empty message none, an `app` detail in the type's own bytes, a JSON
  Schema value as JSON or CBOR, bytes only when they parse so, a protobuf
  or raw detail its bytes, a packed value by its layout under the epoch;
  anything else `internal`), every one under `zenoh/bytes` with
  `Call::mark` (`Minter::mark`: the run, the last state or event seq
  minted, 0 for none; a reply mints none). `value_form`, `error_form`,
  `reply_form`, `refuse_form` send bytes made earlier: config.v1 keeps
  each idempotency key's first answer's bytes while the model
  `holds_key`, and answers a retry the model `replays` with them, its mark
  the first's. A request is read before the handler (`invalid_request`
  on §7.5's refusal or a packed record refused under CH's tag); one under
  another `Encoding` carries no request form, `invalid_request` before any
  handler (core 0.99 §5.1, §9 step 8); `Call::record`, `request_tag` (a
  `Tag`), `deployment_epoch`.
  `Client`/`Fleet` write `CH · record` under `zenoh/bytes`, and carry a
  deployment epoch (`with_deployment_epoch`, a role's client the
  service's), the typed calls and serving encoding and decoding packed
  records under it (`Sink::new_in`). `Raw::detail` and `Packed::detail`
  changed for the form (bytes; the JSON reading). `operations.rs`'s
  `s9_a_calls_forms` is `operations.md` §9, steps 7 and 8 an earlier
  core's envelope (silence: `set` once, `ping` twice) and a request under
  `application/json` (`invalid_request`, no handler). The `consume` example
  prints a value's record alone (`call_line`, F-479) and runs in process
  as `consume::run`, which `owner_example.rs` drives.
  Everything session-free stays in `zenkey-model`, including `decode`, the
  bundle-only decoder tools use (§7.2).
  Codegen's runtime half (#611, FI): `codec` (a Rust type and how it is
  carried), `typed` (the generic handles generated code is written
  against), and `call`, the session-free vocabulary (`OpError`,
  `CallInfo`, `Sink`, `Outcome<T>`, `Replies<V, S>`). Packed records
  (#979 B2, core §7.6): `packed` (session-free) is what a generated packed
  type is written against (`PackedRecord`, `Coded<T>` for reserved codes,
  `Open<E>` for an escape, the model's `BitWriter`/`BitReader`/`Fixed`/
  `time_code` helpers; since core 0.124, #1236, a `text` field is a
  `String`, written and read by the model's `BitWriter::text` and
  `BitReader::text`, from JSON by `json_text`; #1281: `PackedRecord::fit`,
  a step the application takes before a write, over `Layout::fit`: a
  reading out of range becomes `out_of_range` or the bound, each named in
  `Fitted::replaced`; no writer does it by itself, core §7.6), and `codec::Packed<T>` carries one, its `time`
  fields under the deployment epoch its writer or reader holds
  (`Codec::encode_in`/`decode_record_in`; `encode`/`decode` read under 0)
  (`Codec::decode_record` by the envelope's tag, `Codec::tag`, a typed
  writer refusing a type of another tag). The deployment catalog (#980
  C1c, core §8.6): `ServiceBuilder::catalog(Catalog)`, refused once a
  resource is exposed or a catalog was given, states the id as the
  descriptor's `catalog` (`descriptor::Identity::catalog`) and its epoch is
  every packed writer's (`PackedType::epoch`, `Writer`/`StateWriter`/
  `EventWriter::deployment_epoch`, `Service::deployment_epoch`), else 0; a
  service's consumers read under it (`Consumer::with_deployment_epoch`,
  `with_catalog` for a tool's); the owner example's `--catalog PATH`
  (`tests/owner_example.rs`' `the_owner_example_states_its_catalog`), and
  codegen-test's `a_time_field_counts_from_the_catalogs_epoch`. Each writer of a packed resource
  (`writer::PackedType`, from the contract's artifact) seals with its
  layout's tag in CH (`Stamped::seal_tagged`) and refuses a record its
  layout refuses, `Error::Payload`, nothing published; `inband::admit`
  (and the consumer's subscribe, replay and GET) refuses a record by its
  layout under the tag CH carried, a packed put with no envelope as `tag`
  (`inband::Undecodable`, `Delivery::tag`, `StateAnswer::tags`);
  `tests/packed.rs` runs `spec/conformance/packed/vectors.json` through it
  and refuses another revision live by tag and by length
  (`tests/contracts/packed/`, `packed-wide.v1`, `packed-collide.v1`).
  The default `zenoh`
  feature gates everything holding a session; without it the crate is the
  model, `config`, `Implementation`, `call` and `codec`, so a contract
  crate's traits build without zenoh.
  `hostid` (#719, a feature of its own that `zenoh` turns on: it reads the
  host and holds no session) is `hostid.v1`'s runtime: `ServiceBuilder::new`
  resolves `address = "@hostid.v1/<svc>"` through `HostIdMinter::global()`,
  once per run, and spells out `self.system/<svc>` providers (core 0.20);
  a test hands `ServiceBuilder::with_hostid` a minter over a temp root,
  never the host's `/etc/machine-id`.
  `freshness.v1` (#720): a `StateWriter` on a resource whose contract
  declares `freshness.ttl_s` above 0 re-puts its member unchanged, under a
  fresh `Minter` stamp, whenever 95 % of ttl/2 passes without a put; on by
  default (the contract asks it of every owner), off through
  `set_refresh(false)`, stopped by the writer's drop, the service's close
  or drop, a delete, and the clock guard. The judgement is
  `zenkey_model::freshness`; `Subscription::freshness`/`clock_trust` and
  `Current::freshness` make its observations.
  `health` (#721, PE) is `health.v1`'s owner on the embedded standard
  bundle: `ServiceBuilder::health_v1()` → a `Health` (also
  `Service::health()`) whose status is the declared level raised to the
  worst check, with §2.2's put order, put before step 3 (`UNSPECIFIED`,
  `"starting"` by default) and never deleted; checks on change, faults on
  the stream, and `clock_ahead` while the guard holds (the `Minter`'s hold
  watch). The owner example drives it from stdin.
  `health.v2` (#986's Q2, text 0.1) is the same handle on the other
  embedded bundle (`health::v2::{BUNDLE, FINGERPRINT, iface(),
  implementation()}`, `bundles/health.v2/`, revision 2.0 `b447f613…`,
  and the model's records and words re-exported), and the default since
  0.33 (#1335): `ServiceBuilder::health()`, with `health_v2()` another
  name for it. **One major per instance** (v2 §2.3):
  `health_v1()` beside `health()`, either order, and `implement` of the
  other major's contract are refused, `Error::Contract` naming §2.3
  (`service.rs`'s `other_health_major`). `Health::major()` says which;
  `Inner` holds the major, the checks' `PackedType`, the deployment
  epoch (the catalog's, so the catalog comes first) and the instance's
  tables. What v2 changes in `health.rs`: a status and a check are
  `v2::Status`/`v2::Check` written through `record()` and sealed by
  their writers under tag 3, a fault a `v2::Fault` under tag 11 put
  through `Writer::put` (no Zenoh timestamp of the owner's, where v1's
  `publish_fault` sets one with `put_at`); `since` and `at` are
  `seconds(ns, epoch)`, absent where the epoch has no code; a reason, a
  detail and a code are given as text and written by `Health::word`
  (`v2::write_word` over `Health::tables()`), an unnamed text
  `out_of_range` with an `info` line on `zenkey::health` naming the
  service and the words; a status raised to a check carries the
  profile's `check`; "unchanged" compares the record, so the level and
  the word (`Published::word`, `CheckState::word`, `Effective::word`),
  never the text. **The tables** are
  `ServiceBuilder::health_tables()` (`v2::Tables::of_instance` over every
  implemented contract's `Tables::of`), read at `health()` and again
  at each `implement` (`Health::retable`); `bring_up` puts again a check
  or a status whose word they now write otherwise, the status's `since`
  kept. A contract that carries a table and does not list `health.v2`
  (`not_used`, which the model reads as none) implements and adds none.
  **The clock** (v2 §2.5): `clock_ahead_once` publishes
  `Fault::clock_ahead(offset, at)` when `Minter::held()` goes to
  `Some`, then waits for `None`: one per hold, where v1's `clock_ahead`
  repeats each heartbeat period. The heartbeat's ahead time is Q0's.
  `Health::fault(code, level, detail)` under v2 logs the detail and
  writes `not_available`; `Health::fault_argument(code, level,
  Option<u16>)` gives the number, refused under v1 and for 65,535; a
  code of the profile's table is the runtime's and refused; a malformed
  one is written `out_of_range`, where v1 refuses it. **One instant**
  (v2 §2.2): `Store::answer` takes its mark once per GET, so the
  status's and the checks' snapshots share a run and an asof, and since
  Q2 it takes the mark again (`AS_OF_TAKES`, 4) while an entry of that
  run under the queryable's root shows above it: a put recorded between
  the mark and the store read; a `desired.v2` resource's GET, which the
  store keeps for its author before answering (J4), takes the mark and
  the map again after it (the `take` closure), so both hold.
  `tests/profile_health_v2.rs` runs `scenarios-v2.md` §1 to §5 and §9,
  and `under_a_catalog_every_time_counts_from_its_epoch` (no scenario
  gives an owner a catalog: a status's `since`, a check's and a fault's
  `at` and a snapshot's time count from the catalog's epoch, its
  descriptor naming it) (eleven tests; `lab/svc` and
  `lab/ahead` on a `FileRunStore` for the 12- and 16-byte figures, a
  32-bit run's put being 14), `tests/common`'s `Beat` gained `len`,
  `tests/contracts/health/` holds §9's `tc.v1` and the earlier revision
  T2 holds, and `health.rs`'s unit tests hold the bundle to the model's
  tags. The owner example: `--health` or `--health-v2` (or the standard
  `health.v2` contract among the files), `--health-status` and
  `--health-check` then taking words, `--health-v1` the first major, `fault <code> <LEVEL> [<argument>]`, every answer
  ending ` word=<n>`, `clock-guard` → `clock-guard held|released`, and
  `zenkey::health=info` in its default log filter
  (`owner_example.rs`'s `the_owner_example_implements_health_v2`).
  `config_v1` (#768, CB; `config` is the deployment's) is `config.v1`'s
  owner on the embedded standard bundle: `ServiceBuilder::config_v1(startup,
  device)` wraps `zenkey_model::config`'s `Owner` over the application's
  `Device` (apply, undo, persist; async, fallible, run on a task of its
  own), serves the five operations, puts the view and the status before
  the tokens and after every step that moves them, runs the deadline timer
  at `Owner::next_due`, and converges desired state; its clock
  (`config_v1::OwnerClock`, `config_v2`'s too) counts every window on the
  time elapsed since the start and sets the model's wall offset before
  each call, so a step of the system clock moves no window (#1278). The
  time elapsed is `CLOCK_BOOTTIME`'s on Linux (`clock::since_boot`), which
  counts a suspend, and
  `OwnerClock::until` reads it again every second, since a tokio timer
  stops with the host (#1287):
  `simulate_offset` moves both clocks, as time passing would,
  `simulate_step` the wall clock alone, and both suites'
  `a_{forward,backward}_clock_step_moves_no_window` step it across a
  pending change; a restart is a new
  service from `Startup`, and `new_epoch` restarts it in place (§2.12,
  #1055): `Configuration::restarting` cancels a pending change, sends
  `Owner::restart_plan` to `Device::restore_startup` (by default refused)
  when a parameter runs off its startup value, and holds the owner, then
  `Restarting::start` runs `Owner::restart` and puts the view and the
  status before the new tokens; refused while an act is in flight, for a
  runtime value that starts unknown, and when fed through `desired.v1`
  (§2.16). The
  owner example's `--config` drives it from stdin.
  `config_v2` (#985 G2) is `config.v2`'s owner over the service's own
  config contract, implemented first: `ServiceBuilder::config_v2(Startup,
  Device)` (the `Device` is `config_v1`'s) refuses none or two contracts
  that use `config.v2`, `config.v1` beside it, a contract whose
  `config::v2::lint_contract` has a finding, and a `Startup::device_schema`
  that differs from the contract's by a group, class, parameter, kind,
  bound, resolution, enum value or sensitive mark (Appendix B; since
  config.v2 0.7, #1235, a device's schema names an enum or a fixed-point
  parameter as `Kind::Enum` or `Kind::Fixed`, its values a `Value::Text`
  holding the name or the decimal, and `config_v1` refuses a schema that
  holds either kind; since config.v2 0.8, #1236, a text parameter's
  device schema states its bound, `Kind::bounded_text(n)`, compared like
  an int's, and `config_v1` refuses a text with a bound); it wraps
  `zenkey_model::config::v2::Owner` over a `Mint` of the service's
  `Minter` (`Minter::mint_seq`, `new_run`; each run's counter start drawn
  once, `Configuration::simulate_counter_start` a test's), and writes each
  `Output` in its order from one flush: the puts as stamped
  (`StateWriter::put_sealed`), the reply as written (`Call::reply_form`/
  `refuse_form`), the events under their stamps (`EventWriter::put_sealed`).
  One queryable per settable group's `set/<g>`, none for a contract group;
  `persist` without a layer is listed unavailable; a request reaches the
  model as the query's payload, the runtime having refused any other form
  before the handler. `set_desired` converges through
  `Owner::converge`/`report_desired`, and `desired_config` (desired.v1
  §2.16) feeds it as it feeds config.v1's (`desired::Configured`,
  `profile_desired.rs`'s `config_v2_as_a_target`). Its re-mint is
  config_v1's (#1064): `restarting` (the cancel written as a `Control`
  request) and `Restarting::start`, which runs `v2::Owner::restart_in`
  under the run `new_epoch` took, so the instance number is that run.
  `tests/profile_config_v2.rs` is `scenarios-v2.md` §1–§12 and §15 (#1277,
  a clock before the catalog's epoch: a windowed `set` is `unavailable`,
  where it was a panic in the handler's task and silence; a refusal's log
  line's `why` is the words sent, else `v2::Reply::note`, the model's,
  which the error form does not carry; a start with the clock outside the
  epoch warns once, never at a refusal, since row 4's allowlist is
  `unavailable` too) over the
  spec's `rfcfg.v1`, and the re-mint; the owner example's `--config-v2`
  embeds it (`owner/config.rs`'s `rfcfg`, `rfcfg_startup`) and drives it
  with `config`'s commands, plus `config counter <n>` and `config record`.
  `tests/zenoh_modem_config.rs` is zenoh-modem's `config.v2-binding.md`
  §15 on `sx1262_config.v1` (#985 G4): the reach round trip across an
  ACL face, under a fixed run and counter, with the binding's bytes.
  `alarms` (#800, AB) is `alarms.v1`'s owner on the embedded standard
  bundle: `ServiceBuilder::alarms_v1(Startup)` → `Alarms` (also
  `Service::alarms_v1()`). `raise(Condition)` makes §2.5's act from what is
  held — raised, escalated, refreshed, or unchanged with nothing put —
  keyed by `zenkey_model::alarms::derive`; `resolve` puts the resolved
  document, then deletes at once; each firing alarm's `StateWriter`
  confirms it every 427.5 s from the contract's ttl until
  `set_confirming(key, false)`; a raise past the bound is the budget's
  `Error::Budget`, nothing evicted. A restart adopts inside `alarms_v1()`,
  before anything is alive: from the application's `Record` (`FileRecord`,
  a JSON file), else an explicit archive read, never an S4 GET of its own
  keys, retiring, resolving and re-putting in §2.9's order. `new_epoch`
  re-puts every alarm first, a clean close touches none, `alarms_v1_with`
  takes another revision (a test's short-ttl copy), and the owner
  example's `--alarms-v1` drives it from stdin (`alarm raise|resolve|confirm|
  list|adoption`).
  `alarms::v2` (#984's S2, text 0.1, `src/alarms/v2.rs`) is `alarms.v2`'s
  owner on its embedded bundle (`bundles/alarms.v2/`, revision 2.0
  `2292477c…`), and the default since 0.33 (#1335):
  `ServiceBuilder::alarms(v2::Startup)` (`alarms_with` for a short-ttl
  copy) → `v2::Alarms` (also `Service::alarms()`), with `alarms_v2()`,
  `alarms_v2_with()` and `Service::alarms_v2()` other names for them. **One major per instance** (v2 §2.1): either
  major's call beside the other, either order, and `implement` of the
  other's contract are `Error::Contract` naming §2.1 (`service.rs`'s
  `other_alarms_major`, beside health's). The slots are the model's
  `Slots<u64>` (by alert key, `Condition::identity` = v1's `derive`
  through its sanitizing step); one `StateWriter` per slot on
  `state/alarms/{slot}` sealed under tag 11 (`PackedType`), and one per
  slot on `state/words/{slot}` for alarms by words, its `Words` put
  first; keys from the model's `alarm_key`/`words_key`. **The record
  by table or by words** is `model::write_alarm` over the instance's
  table (`ServiceBuilder::alarms_table()`, read again at each
  `implement`, `Alarms::retable`), fixed for an identity when it takes
  its slot (§2.5's "what stays"): a table implemented after
  `alarms()` names only identities that take a slot after it, so the
  example and the tests implement the table's contract first.
  `raise(v2::Condition)` (v1's with a `reading`, a decimal, from JSON a
  string or a number) → `Act::{Raised, Escalated, Refreshed, Deferred,
  Unchanged}`: a refresh within half the horizon of the last one put is
  `Deferred`, nothing put, the reading kept for the next act (§2.5's
  SHOULD NOT); no timer puts it later unless
  `Startup::with_deferred_put` (#1274): one task a slot then puts the
  latest reading at the window's end, never with the alarm's
  confirmation off. `resolve` is the resolved
  record, severity kept, argument the latest reading, bit cleared
  first, and no delete; the slot is free and keeps the record.
  Confirmation is the heartbeat's bit (`set_vouched`), set again after
  each firing put. Every slot firing: `Error::Budget` built by hand
  (`Refusal`, member `the alarm <key> (<rule>)`), nothing put. **The
  record** is the application's `OwnerRecord` (`v2::FileRecord`:
  `{"profile": "alarms.v2", "slots": {"<n>": {record, words,
  alert_key, reading?}}}`, record and words as JSON so an entry that
  does not read survives), saved whole after every act; `load` gives
  `Found::V2(Vec<Kept>)` or, from an `alarms.v1` `FileRecord`'s file,
  `Found::V1`. Adoption (inside `alarms()`, before anything is
  alive) is `Slots::restart`'s steps on the record's slots, each alarm
  written again by name (`write_alarm` over this instance's table, its
  severity kept, `at` kept or new for a resolve), or from v1 each firing
  document onto the lowest free slot, `at` = `adopted_at`; a failed put
  is `Slots::forget` and kept unsettled. No archive is read.
  `new_epoch` calls `Alarms::new_instance` after the descriptor, before
  the tokens: resolved slots freed (`Store::forget`, the budget
  released, nothing put), each firing record `reput`, `at` kept.
  `tests/profile_alarms_v2.rs` runs `scenarios-v2.md` §1 to §7, §9 and
  §12 (§2, §3, §6 fast on a ttl-4 copy, `#[ignore]`d at 900 s), and a
  re-mint; every owner on a `FileRunStore` (16-bit run);
  `tests/contracts/alarms/` holds `tc.v1` (T1), the later revision
  (`disk_full` at 6) and the earlier one §9's T2 holds. §8, §10 and §11
  are S3's. The owner example's `--alarms` (or `--alarms-v2`) drives it with the same
  `alarm` verbs, answers `alarm <act> <key> <slot> {"record", "words"}`
  (`owner_example.rs`'s `the_owner_example_implements_alarms_v2`).
  `telemetry` (#819, TB) holds an owner to `telemetry.v1`: every
  `Writer`/`StateWriter` of a metric resource (declaration `declared`, raw
  excepted) decodes each put strictly (`zenkey_model::telemetry::Datum::
  decode`), runs the model's `check`, and refuses an in-band epoch other
  than its own and a counter or histogram below the last value it put in
  the epoch (judged by `pair`; a delete keeps it, since a reader pairs
  across one), all `Error::Telemetry`, nothing published; it fills a
  counter's or histogram's Point `epoch`, and a bare one's Epoch
  attachment, with the instance id, or the member's epoch on the template
  that declares `epoch`; `new_epoch` moves it. No off switch: a raw
  publisher or the session is unchecked, which is how a test writes what
  the text refuses. The owner example's `--telemetry` embeds `meter.v1`
  and drives it from stdin (`telemetry put|raw|new-epoch|instance`).
  `telemetry.v2` (#983 T3): a `FrameWriter` of a frame resource whose
  contract uses the profile and declares its `telemetry.series`
  (`telemetry::frame_series`, `ImplState::series`, an invalid one logged)
  holds a `FrameMeter` under its framer lock: each series field's code
  read by its field (`Reason::FieldCode`), each counter's count taken
  unwrapped (`record_json`, `record_slots_at`, a typed record's `u64` via
  `Codec::json_reading` → `record_counted`; a record's bytes carry a
  narrow one's code alone, unwrapped by its least increase) and refused
  below its field's last count of the run (`Reason::FieldDecreased`,
  `Error::Telemetry` naming `telemetry.v2` by `Reason::profile`), then
  every counter reduced modulo 2^w (on any frame resource); a code past
  its field's width is the framer's `range`, its one width guard. A count is of
  the run its frame is put under, a record in the open frame of the run
  it will take, so a restart flushes, then `new_epoch`; an increase past
  2^(w−1) is a warning. It builds no `Sampled` and calls no `pair`.
  `tests/profile_telemetry_v2.rs` is `scenarios-v2.md` §1–§7 over the
  spec's `meterframe.v1`, R a `telemetry::frames::Fold` per key; the
  owner example's `--telemetry-v2` embeds that contract and drives it
  (`telemetry frame record|flush|lose|mutation|raw <resource>`, `telemetry
  frame new-epoch|new-run`; `owner/frames.rs`, its K3 drive generalised);
  `a_config_v1_owners_device_reset_is_a_new_instance` is #1055's (the
  frames reset in band, the bare counter by presence).
  `desired` (#840, DC) is `desired.v1`'s runtime over
  `zenkey_model::desired`'s state machine.
  `ServiceBuilder::desired_author(iface, resource, AuthorStartup)` →
  `Author` puts a target's document only on a content change within the
  instance (`Written::Unchanged`), deletes on its own word, and keeps a
  `Record` (`FileRecord`: each document and each delete within the window,
  with stamps). At a restart it catches the minter up, makes each kept
  delete again (its tombstone aged to what is left of its window,
  `StateWriter::delete_aged`), then puts each document again before the
  instance token, or paced (`Pace::Spread`), never from a GET of its own
  keys; `new_epoch` re-puts them first. `ServiceBuilder::desired_target(
  role, author, resource, ReportAt, Handler, TargetStartup)` → `Target`
  reads the role's binding by `model::binding` (an optional role left
  unbound is the kill switch: `{"source":"baseline"}`, nothing read; a
  role on two desired resources (a requirement naming none, or a
  manifest's role, names every one) refused `not started: …`
  (`Error::NotExposed`), and `start()` refused too, nothing declared,
  core §8.2 step 2, #840 DF) and
  puts its baseline report before the tokens. From `start()` on it
  subscribes to the slice and seeds by S4's GET at start, at each
  appearance of the author's instance token (a watch session's subscriber,
  without history unless the session is in a namespace, its round trip kept
  and asked before a presence read, a read made without it possibly
  incomplete, a transport move a reason to seed, core 0.41, #851; else a
  500 ms poll; retried while the author is present and silent) and
  on `set_reread`. It reads the archive's last-known only after a complete
  read shows the author absent (core §8.1, 0.37), checks each act against
  the author's bundle (`undecodable`, `invalid`) and runs it on the
  application's `Handler` on a task of its own, putting the report after
  every change. `desired_config` is config.v1's owner as a target (a
  delete reverts what the documents set to the startup values, and the
  view drops `desired`; its re-mint is a restart, desired.v1 §2.16, so
  `new_epoch` stays refused while it runs and a restart acts again,
  scenarios §12, `s12_a_config_v1_owners_re_mint_is_a_restart`). The owner example's `--desired-author` and
  `--desired-target` drive it from stdin (`desired put|delete|report|…`);
  `desired put` puts the line byte for byte once it reads as strict JSON,
  `desired seeds` says what the last seed found, and `desired gets` counts
  the GETs that reached a slice (`Author::gets`, text 0.4).
  `desired.v2` (#986's J3, text 0.1) is the same three calls, the major
  read from the author's revision (`desired::Major`, `Author::major`,
  `Target::major`; §2.18): a service holds authors and roles of either
  major side by side, and `desired.v1`'s paths are untouched. **Author:**
  `implement` of a contract that lists `desired.v2` tells the `Minter`
  (`version_in_band`), so `Writer::is_stamped` leaves its desired
  resources out of §4.3's table (no Zenoh timestamp unless the session
  stamps) and `service::answered` answers them by snapshot, where
  `Store::held_answer` answers a conditional read; `Author::put`/`delete`
  return `Written::PutV2`/`DeletedV2` (`Written::version`), nothing is
  caught up at a restart, a new instance's new run orders its re-puts
  (`new_epoch` refuses for the clock only for a `desired.v1` author), and
  `Kept::major` makes `FileRecord` write `"profile": "desired.v2"` with
  no `stamp`. `Author::reads(target)` lists each GET of the one key the
  store answered (`state::Asked { held, unchanged }`, the latest 1,024;
  kept for a `desired.v2` desired resource's keys alone, `Answered::reads`,
  the held stamp parsed once in `Store::held_answer` through the model's
  `collection::answers_carried`, and recorded under no other lock of the
  store's, review of #1156: `a_get_is_kept_only_for_a_desired_v2_resource`),
  and `Author::delete_unheld` puts a delete where no document is held
  (§2.8's residual, scenarios §15 step 2). **Target** (`desired/v2.rs`,
  over `model::desired::v2::Target`): every read of the slice is one seed
  at a time through `seed_soon`, its GET carrying `Target::held()`'s stamp
  read at the GET, the next read waiting until the last was judged on the
  target's one task; a GET that ran to its timeout is never made again
  before the next trigger; a period below `TargetStartup::timeout` refuses
  the role and the start (`not started: … below its read's timeout`), and
  `set_reread` returns the same refusal (`Result<()>`, review of #1156),
  the period it had kept; `TargetStartup::across` is the
  face's reply timeout. A reply is a held stamp (`unchanged`, confirming a
  last-known version; one not sent is no answer), a snapshot's entry, or
  a snapshot with no entry, given to `observe_no_entry` with the page's
  run and asof. **The watch:** where the author's desired resource is a
  collection of its heartbeat, the target subscribes to
  `…/freshness.v2/stream/heartbeat/<iface>`, and to the owner heartbeat
  key of the collection's class when the service holds a catalog (the
  owner's catalog read once a run by `answer::owner_catalog` within
  `TargetStartup::timeout`, the service's own where no descriptor
  reaches it), reads each into a
  `v2::Beat` and asks `v2::Watch`; a `read` decision while any read is
  outstanding is told to the watch as no answer (the text's
  `outstanding`); the reference moves the digest it expects at a version
  heard live; the period re-reads only while no heartbeat was read within
  the horizon, logged once (`Target::watching()` → `Watching { watches,
  expects, read, unread, last, asked, silent }`, `Target::reads()`). **The
  report** is the packed `Report` on the report resource the caller names,
  which must declare `desired.report` for the role (`tables_of`), put
  before the tokens and after each change (`Target::report_v2`;
  `Target::report` stays the baseline for such a role). The `Handler` is
  the one trait: it refuses in words, and the runtime writes the place and
  the line as indices by the tables, `out_of_range` logged with its words;
  `Document::inband` is the version (`version.stamp` zero), and
  `Handler::revert_v2(Option<&Version>)` defaults to `revert`. §2.4's
  bound is refused before the handler at `desired::REVISION_POINTER` with
  `desired::REVISION_LINE`. `desired_config` feeds `config.v1`'s or
  `config.v2`'s owner from a `desired.v2` author with no code of its own
  (§2.16; `config.v2` §2.18 names `desired.v1` alone). The three places
  the text is silent keep the model's choices. **Both majors** (text 0.2
  §2.18, zk2py rounds 116–123): `Target::declare` refuses, before any
  declaration, a role whose report resource is of the other major than
  its author's given revision (`report_major`: a `desired.report` or the
  packed `Report` is v2's, a `json:desired.v1.Report` v1's), naming the
  role and §2.18, and `start()` refuses too. After the start a target
  reads its author's revision from its descriptor: every descriptor at
  the start's seed and at each appearance or withdrawal
  (`answer::owner_revisions`), and a version's run it does not hold once
  (`answer::owner_revision`); a fingerprint it was not given is retrieved
  (`answer::retrieved`) for its major. A version under a run whose
  revision is of the other major is never judged (`TargetInner::admits`,
  logged once a run): the role is stopped while the descriptor names it,
  its report as it was. No descriptor, a read that failed or a revision
  not retrieved take the deployment's word. **None states the run yet**
  (text 0.3, F-621, F-627, F-628): where descriptors reach the target,
  the deployment's word (anywhere but across a face:
  `TargetStartup::across_face`, set by `across(far)`, by a first hop, and
  by the owner example's `--desired-across-face`), a read that answers
  and states not the run (`answer::run_revision`'s `NotStated`), or
  answers nothing, holds the run (`Revisions::pending`, its samples and
  read entries kept) until `read_revisions` states it, or reads after an
  instance token of the author's appeared once the run was first seen
  (`TargetInner::appearances`, counted by the watch and the poll) and
  states it not, which leaves the word (`by_word`, kept); that read is
  made again up to `SEED_RETRIES_AT_TOKEN` (4) times, 100 ms more apart
  each, while a held run stays unstated. The held versions are then sent
  again as samples. The hold is bounded: `TargetStartup::hold`
  (`hold_s`, `HOLD` 10 s; the owner example's `--desired-hold-ms`) ends
  it by the word (`Event::HoldDue`, `hold_due`, `s16_a_hold_ends_at_hold_s`).
  `by_word` lets a run go once a read states it, and holds `BY_WORD` (16)
  at most. An archive's version (`Via::Archive`, §2.9) is never
  held: an unknown run's takes the word, in every role, a desired.v1
  role's included (e19d78b1). §13's P answers a descriptor stating R
  (`author_descriptor`, `answer_descriptor`) before its token. `Seeded::revision`
  (`AuthorRevision::{NotRead, Word, Given, Another, Stopped, Unread}`)
  says what it read, and the owner example's `desired seeds` writes it
  `revision=…`. `TargetStartup::word_alone` (`by_word_alone`, the owner
  example's `--desired-word-alone`) plays a target built before this
  major, which reads the given revision alone. The runtime holds one
  report resource per role, so a role reports one major. `tests/profile_desired_v2.rs`
  is `scenarios-v2.md` §1–§8 and §10–§16 over `tests/contracts/{tasking,
  worker}.v2.toml` (§13 a played author, §14 an author on a runtime of its
  own that the test stops, behind a router denying the target's session
  `@zk`; §16's five runs at once, A and B by `by_word_alone` through R1
  with timestamping off and on, C both directions of the refusal, D the
  stop, E the new run read first: an author killed and restarted on run
  C's revision under a new run, its two puts never judged, the stop's
  warning read from the binary's `zenkey::desired` log, `desired_log`),
  `s16_a_version_put_before_its_descriptor_waits_for_its_token` (X plays
  the next instance: a put, then the descriptor, then the token, and the
  held put acted on only after the token; §2's step 4 plays a new instance
  so too, both through `answer_descriptor`),
  `s16_a_target_before_its_author_holds_a_version_put_before_its_descriptor`
  (no author yet: X's put held, released at its token; then a run no
  descriptor states, the word at the next token), §14's target told
  `across_face`,
  with `config_v2_as_a_target`; the owner example's `--desired-v2`,
  `--desired-ttl <s>` and `--desired-timeout-ms <ms>` drive it (`desired
  gets` listing `<held>=<unchanged|whole>`, `desired delete-unheld`,
  `desired watch`).
  `redundancy` (#841, RB) is `redundancy.v1`'s candidate:
  `ServiceBuilder::redundancy(RedundancyStartup)` → `Redundancy` (also
  `Service::redundancy()`) elects every governed interface the service
  implements (its contract lists `redundancy.v1` in `uses`), each by
  `zenkey_model::redundancy`'s `Elector`, the runtime deciding nothing
  itself. The claim is `start()`'s steps 3 and 4 (the descriptor marking
  the interface `"standby": true`, the instance token, no interface
  token), then a liveliness watch on `@zk/**` on the watch session handed
  in (else a poll every 500 ms) with its round trip, and a round trip on
  the claim's session; every read goes on `RedundancyStartup::reader`, a
  session holding neither a liveliness subscriber nor the claim (text
  0.2, F-204: a session can answer its own tokens even through a refusing
  router, not always, #992). A governed interface's publishers, state,
  operation and
  `unavailable` queryables and member tokens are slots of a crate-private
  gate, declared only while it serves; a write while it stands by is
  `Error::Standby`, nothing published, and raw `declare_publisher`/
  `declare_queryable` are refused on it. A takeover declares the
  resources, runs the application's `Takeover` hook, puts the descriptor
  unmarked and declares the token last; a step-down stops its writes,
  withdraws the tokens, undeclares the resources and forgets their state,
  then puts the descriptor marked. `external` asks a `Lock` (`FileLock`'s
  flock, `ManualLock`) at the start, every second and on `lock_changed()`,
  and `refuse_without_lock` refuses to start without it; `new_epoch` tells
  each elector first (F-209). A governed interface without
  `redundancy()`, an invalid declaration, or a governed interface in the
  tokenless set is refused at start, nothing declared; `zenctl gen` and
  `serve` elect (RC). `redundancy()` refuses a service whose session runs
  without timestamping (§2.10, core 0.93, F-467): tests open candidates'
  sessions stamping (`common::stamping_peer`). Its scenarios §1–§11
  are `tests/profile_redundancy.rs`, and the owner example's `--standby`
  drives it from stdin (`redundancy role|reads|lock|calls|hold-heal|wait|
  new-epoch|zid`, one JSON line each; `reads` gives each poll's `poll_log`;
  `--wait-go` opens every session and starts at a `go` line, text 0.3,
  F-216, reading stdin from its start, `command_lines`, F-220).
  `Service::holds_member` (#841, RD) says whether a member token is held,
  so an application declaring members at each takeover never cycles one
  by declaring it twice.
  `redundancy.v2` (#987's N2) is the same candidate for a contract
  listing it: `elections()` reads every contract by
  `either_declaration_of` (`majors` and `explicit_stream` refuse the
  start, nothing declared), each `Governed` carrying its `Major`. F-467
  is v1's alone: `redundancy()` refuses a session without timestamping
  only when a v1 interface is implemented already, `start()` when one is
  implemented after (`redundancy::stamps_for_v1`); a v2 candidate's
  session runs as any owner's, so its puts carry the in-band stamp alone,
  and its states are no per-key resource (`answered`, snapshot answers,
  v2 §2.6). Each campaign's read of the lower ids' descriptors compares
  their runs with its own, and a match takes `Minter::new_run` (its
  descriptor put first) before the election decides (v2 §2.10's draw).
  `Minter::simulate_run` (hidden) chooses an instance's first run. The
  refusals and messages on a governed interface name its major.
  `follow` (#987's N2) is the follower either major asks for:
  `Consumer::follow(resource, on_event)` / `follow_with(resource,
  FollowStartup, …)` → `Following` (`incumbent`, `value`/`values`, the
  address's word for a state, `counts`), over N1's
  `zenkey_model::redundancy::Fence`, deciding nothing itself; refused
  without `Consumer::with_watch` and for a revision neither major
  governs. A watch on each provider's `@zk/alive/<iface>/**` (round trip,
  then a read on the consumer's session; a read again `BURST` after a
  withdrawal), each holder's descriptor GET when none is held, every
  descriptor put heard (`FollowStartup::descriptor_delay`, hidden, is
  scenarios-v2 §14's hook), its major the consumer's own revision's where
  the fingerprints agree, else the one major its `profiles` lists, else
  unknown and read by run; each sample of the subscription to
  `Fence::offer` (a state by key), a held one's read of the address's
  `@zk/instance/*` one at a time (`follow::read_descriptors`); and, for a
  state, a seed at each change of incumbent: `Consumer::get_gated`, the
  state read through a `ReplyGate` that judges each GET's replies once
  it ended (a snapshot page by its header's run and asof, an
  unattributed one after one descriptor read, discarded so), the
  admitted merged into the view by core §4.3's consumer rule, then the
  omission rule over each complete snapshot of the incumbent's (a member
  put under its run past its asof stays). `FollowEvent::{Incumbent,
  Accepted{seeded}, Discarded, Held, Superseded, SeedDiscarded, Omitted,
  Seeded}` in decision order from a task of its own. Heartbeats (#987's
  N3, v2 §2.10 "A heartbeat"): the follower subscribes through
  `Consumer::subscribe_gated` (crate-private), whose `BeatGate` gets each
  admitted heartbeat covering the interface and each owner heartbeat
  before the view reads it, with a closure that reads it; `follow`'s
  `FollowGate` offers it to the same fence (`Member::Alone`, its
  envelope's stamp, `follow::beat_sample`), the fence's item now
  `Item::{Data, Beat}`, so the view reads only the incumbent's, now or
  once a read of the descriptors attributes it
  (`FollowEvent::{Heartbeat, HeartbeatDiscarded, HeartbeatHeld}`,
  `FollowCounts::{heartbeats, heartbeats_discarded, heartbeats_held}`;
  `consume --follow` prints them). Without a gate nothing moved.
  `profile_redundancy_v2.rs`'s `a_follower_reads_its_incumbents_heartbeats_alone`
  over `tests/contracts/beacon-governed-run.v2.toml` (hand-built
  holders: another holder's two heartbeats discarded and never read, so
  K's view is not due a read where P's is; one under no stated run held
  then discarded `unattributed`; the incumbent's new run read after its
  descriptor's GET). scenarios-v2.md §1–§11 and §13–§15 are
  `tests/profile_redundancy_v2.rs` (v1's harness restated over
  `tests/contracts/{ledger-run,valve-run}.v1.toml`, no session stamping,
  S recording runs and stamp ids; K is `Consumer::follow`, §15's K1 the
  model's fence read as v1's); v1's suite is unchanged. The owner
  example's `--first-run <hex>`, `--takeover-puts-nothing` and
  `redundancy run|new-run` are v2's hooks, its session stamping only for
  a v1 candidate, and `consume --follow [--descriptor-delay-ms <ms>]` is
  K as a black box (one JSON line per `FollowEvent`; `values`, `counts`,
  `incumbent <address>`). Observer 0.38 §3.6 (round 128's F-629, a read
  never undoes a token heard since it was asked): the follower lost its
  incumbent in 6 of 39 takeovers because a complete read again replaced
  the fence's holders whole, B's token included, which the watch's
  callback had applied while the read ran; each presence read now asks
  the fence first (`Fence::ask`) and carries the `Asked` back.
  `FollowStartup::reread_hold` (hidden) holds a read again's answer for
  `a_read_again_never_undoes_a_token_heard_since_it_was_asked`, which
  fails without the rule, and `s13_k_never_reads_b_gone_over_the_takeovers`
  is §13's step on `beacon-governed-run.v2` (`Opts::beacon`; heartbeats
  accepted once K follows B, none discarded; `ZK2_S13_TAKEOVERS`, 3 in
  the suite; 39 of 39 once, and in process 39 of 39 with the rule
  turned off too, so the held read is the test that fails without it).
  `arbitration` asks the arbiter and the incumbents
  (`Core::ask`) and folds what its watch queued before a read again is
  asked and again before its answer is applied (`read_presence`,
  `apply_read`); `timing`'s presence follower the same (`Follower::drain`),
  its seed and the read a withdrawal owes deciding no token key heard
  while they ran, one heard withdrawn then owing its own read.
  `timing` (#908, MB) is `timing.v1`'s runtime over
  `zenkey_model::timing`, never re-deriving a verdict. Every `Delivery`
  carries its `arrival` (an `Instant` read in the subscriber's callback),
  its `stamp` and its `lifespan`'s judgement. A subscription to a timed
  stream runs an engine: a `Tracker` per provider address, member = key,
  a one-shot timer at `next_due` re-armed at each change, never an idle
  tick; the owners' interface and member tokens followed on a watch
  session handed in (`Consumer::with_watch`), each withdrawal leaving
  none read again 100 ms later on the consumer's own session, absent
  only by a complete read, a member token seen at the seed, heard
  declared or withdrawn; a `LifespanReader` per provider under ε, the
  binding's `clock_bound_ms` (`Consumer::with_clock_bound` for a tool),
  `meta.zid` from the descriptors' puts, a GET at the start and again at
  an id not held. An expired sample is discarded, counted
  (`Subscription::expired`) and no arrival.
  `Consumer::subscribe_timed` hands `TimingEvent` (missed, met, ended,
  beyond_bound, expired, an expired one with its arrival's `wall`, text
  0.3, F-276) to a second callback, in order, from a task of its own;
  `subscribe` drops them, so its callers are unchanged. Without
  a watch session the owner stays unseen: no never-heard wait, a member
  ended only forgotten. A writer of a stream declaring a lifespan stamps
  each put from the service's `Minter` clock, its id the session's zid
  (`Writer::is_stamped`, `Writer::timing` for the period), and a
  configuration stating another `meta.zid` is refused at start, nothing
  declared. Scenarios §1–§5 are `tests/profile_timing.rs` over
  `tests/contracts/pace.v1.toml`; the owner example's `--timing` (with
  `--no-hlc`) drives `pace.v1` from stdin, and `consume --timing` is
  scenarios.md's C as a black box, one JSON line per event. Since core
  0.73 the owner example's session runs without timestamping unless
  `--hlc` or `--standby` (§8.2; `--standby` whatever `--clock-offset-ms`,
  F-467), `--run-file PATH` takes its runs from a
  `FileRunStore`, and a `seq <n>` line sets the next seq (`state.md` §7
  step 3).
  `arbitration` (#909, BB) is `arbitration.v1`'s runtime over
  `zenkey_model::arbitration`'s `Arbiter`, deciding nothing itself.
  `ServiceBuilder::arbitrate(role, revision)` reads the role's declaration
  over the revision of the required interface held at once, refusing an
  invalid one with the start's own error (text 0.3, F-274: so an owner
  that puts a state's value before its tokens calls it first and puts
  nothing of an instance that never starts), and `start()` reads every
  role carrying `arbitration.policy` again (checks 1 to 5 without a
  revision), refusing an invalid declaration with nothing declared: `not
  started: <address>: role "cmd" (steer.v1): arbitration.v1 invalid:
  <reason>`.
  `Consumer::arbitrate(on_event)` subscribes the role's one stream per
  entry (a sample two entries' subscribers hear handed over once, by the
  first), hands the arbiter each sample at its instant (never earlier
  than the last event's), `timing.v1`'s expiry from `subscribe_timed`'s
  engine with its deadline left to the arbiter, a governed interface's
  sample not the incumbent's `not_incumbent` (the lowest holder's
  `meta.zid`, its holders read once at start, redundancy.v1 §2.10; since
  arbitration.v1 0.7, #987's N2, through `Fence::offer` under the major
  the revision held lists, by run under redundancy.v2, an unattributed
  sample counted `not_incumbent` and its descriptor read asked on a task
  of its own), and
  tells `ArbitrationEvent::{Switched{from, to, cause, at, last},
  Delivered{source, delivery}}` in decision order from a task of its own,
  the `start` switch to the dead-man first. Withdrawals and declarations
  come from a liveliness subscriber per entry on the watch session handed
  in (`Consumer::with_watch`), without one the deadline alone; a read again
  0.1 s after a withdrawal leaving none known held, on the consumer's
  session. A move begins at the watch session's transport event or at a
  withdrawal heard while it holds no link (F-268, core 0.56); its round
  trip is asked through the barrier, which asks the one after an open
  `presence::OPEN_MARGIN` (100 ms) after it (an open is told before the
  subscribers' interests are declared again, core 0.56, #914), what the
  watch heard before
  the reply taken first, and asked again until one stands. A one-shot
  timer at `Arbiter::due`. `Arbitration` reads `active`, `counts`,
  `discards`, `reads`, `round_trips`, `moving`, `watching`. Scenarios
  §1–§9 and §11 are `tests/profile_arbitration.rs` over
  `tests/contracts/{steer,rudder,steer-governed}.v1.toml`, §7 with its
  control, §11 again under redundancy.v2 over
  `steer-governed-run.v1.toml` (no stamping session, X's samples in an
  envelope under C_s2's run); `tests/walkthrough.rs`'s `w4_2_a_control_loop_arbitrated` is
  architecture §4.2. The owner example's `--arbitrate <entry>,...` is an
  actuator printing its switches as JSON lines and answering `arbitrate
  counts|state|reads`, refused before anything of it is declared or put
  (F-274), and `--commander` a commander (`commander
  hold|resume|raw on|off|sent|new-epoch|zid`, its first put 500 ms after
  its tokens, `raw on` putting `standby <n>` round its writer, scenarios
  §11's `X`, F-276).
  `tests/` runs `spec/scenarios/` sections as in-process routers and
  clients, one test per section, named after it; `common::Link`, the TCP
  proxy a test cuts, stalls and heals, also counts and can copy what it
  forwards toward the side that connected (`sent_down`, `capture_down`),
  which `constrained.rs`'s `s7_keys_across_the_face` reads (core §8.5,
  #980 C1b: 45–46 B a put by exact key, 82 B under `zk2/**`). `tests/budget.rs`'s §1
  routers state `wait_before_close` 5 s (`ROUTER_WAIT_BEFORE_CLOSE`),
  never zenoh's default, which zenoh-modem's fork `zm-1.10.2-r1` makes
  10 s (#1011). #988 L4 (core 0.91 §8.1, §8.5): `Client::across` /
  `Fleet::across` (the face's `reply_timeout_ms` a floor under the
  contract's `timeout_ms` and 10 s, a `with_timeout` taken at its word),
  `TargetStartup::across`, `Consumer::across` (every GET, replay and
  re-read floored; with `arq = false` each subscriber with a horizon goes
  through `redeclare::Redeclaring`, `Subscription::redeclared`).
  `redeclare` undeclares then declares (zenoh joins a twin subscriber and
  sends nothing), counts silence from the latest of the declaration, the
  last sample and a transport event, and skips a session cut off; it
  repairs a lost `DeclareSubscriber`, never a lost `DeclareKeyExpr`
  (zenoh declares a prefix once a transport, core Appendix B). #1047: it
  awaits nothing under the slots lock (takes the due subscribers, declares
  with it released, in `spawn_blocking` since zenoh declares in place and
  a declaration behind a slow link held a worker and the runtime's timers,
  stores by id; a slot unwatched meanwhile has its fresh subscriber
  undeclared), and a failed declaration is counted
  (`Redeclaring::failed`, `Subscription::redeclare_failed`) and warned of
  once a horizon per slot; its unit test refuses declarations through a
  `cfg(test)` counter (`Inner::refuse`). #1189 (core 0.123 §8.5): a
  run's first time due declares the slot again and its next repair
  beside it (`What::Declare { old, beside }`, `Done::Declared(sub,
  beside)`; a repair that fails there is counted and left for the next
  time due, and a declaration that fails skips it), where 0.121 waited
  two more horizons for the repair. #1185 (core 0.121 §8.5): a slot
  due again after its re-declaration declares one more repair instead,
  `link::repair_key(key, n)` (`$*` in the literal prefix's last chunk,
  each later one a character further left, up to `link::REPAIRS` = 3,
  then re-declared again), kept in the slot (`repairs`) until it is
  undeclared, three in the slot's life (the next is `repairs.len() + 1`,
  so a second silent run re-declares only, #1185's review), its callback delivering nothing (the session hands each
  sample to every matching subscriber, so the slot's own delivers it
  once and a key only the repair matches is dropped); the run (`dues`)
  ends at a sample heard after the last act (`heard` > `acted`). It fixes
  a second reader of the key behind the same router (a router declares a
  key expression toward another once) and a lost `DeclareKeyExpr` (the
  repair's prefix is a chunk shorter). A slot declared with no horizon
  (`declare(key, None, cb)`, an event's or a `freshness.v2` state's)
  follows: due at a check where a slot with one is due, if quiet as long.
  The slots lock is a `std::sync::Mutex` now; `Counts` per slot
  (`counts(&ids)`), totals `redeclared`/`repaired`/`failed`,
  `repair_keys()`, and `forget(&ids)` for a holder's `Drop`. A
  `Consumer` holds one `Redeclaring` for itself and its clones (an
  `Arc<OnceCell>`, fresh at `across`), so its event subscription follows
  its stream's; a `Subscription` keeps its slot ids and forgets them on
  drop (`Subscription::repaired`), and one that fails partway forgets
  those it declared (`Slots`, a guard; `consumer::tests`, through the
  `cfg(test)` `Redeclaring::refuse_after`). Tests: `redeclare::tests`' run,
  `constrained.rs` §9 step 4 (a lost key expression repaired at four
  horizons) and step 5 (two readers behind a far router via
  `common::router_via`, the proxy losing every batch for 1.5 s,
  `Link::lose_up_for`; `faced.v1` gained `events/trip`).
  #1028 (the suite's timing windows): a step waits for its condition,
  never a longer sleep. A put before its writer matches is dropped at its
  source (`Writer::matching`, a publisher's `matching_status`), and a
  call to a queryable declared a moment before reaches none (`operations.rs`'
  `routed`, a querier's `matching_status`); a GET can
  end at its timeout before the owner's reply under load, so `state.rs`'
  `answer` and `raw_get_answered` ask again within `SETTLE`; an order the
  spec states at the source is read on the owner's own session, whose
  local subscribers see it as made, never at a reader past a router,
  which can carry a token's declaration ahead of a put on another
  priority (`profile_telemetry_v2.rs`' device reset); a deadline a step
  is not about is `SETTLE`; and a session reconnected
  is one whose GET crossed to its router, never one with a link alone:
  zenoh 1.10.1 lists a reopened transport's link before the router's face
  exists, and a GET asked between the two ends at once with no reply
  (`presence.rs`' s10 step 9 reads a token past the router; the window
  #914's `OPEN_MARGIN` waits out for the runtime's barrier). Until the
  router answers a writer's interest in subscribers, zenoh 1.10.2's
  client sends its puts to the router anyway, so a put made as its owner
  starts can reach a subscriber declared after it (`frames.rs`' s6 has
  another reader hear the frames before S joins, then waits for O to
  know it gone); and a presence wait whose first round its deadline cuts
  reads once, so `bindings.rs`' r5 first waits for the token that read
  finds. A peer that answered a read says nothing of the reader having
  judged the answer: a `desired.v2` target counts a read when its GET is
  sent and expects a section once its task judged the reply, so
  `owner_example.rs` asks `desired watch` until it does. Two counts taken
  along one path agree only once its source rests: an arbiter counts a
  sample as it decides it and its application is told later, from a task
  of its own, so `profile_arbitration.rs`' §9 holds its commander and
  compares them until they agree. A read that reports silence as nothing
  held shows a drop only where the holder says it: `archive::last_known`
  reads a GET that drew no reply as no record, so `state.rs`' §5 reads the
  drop in the archive's own store (`Archive::confirmed`) and asks the key
  that stands until the archive answers. What a judgement drops is judged
  again once a read made between the two returns: the archive's alignment
  reads the owner's descriptor before it drops what a snapshot omits, and
  a put it records meanwhile stands (`Inner::align`; `state.rs`'
  `s5_an_archive_keeps_a_put_it_records_while_it_reads_the_owners_descriptor`
  holds that read with a queryable on an instance key of the owner's
  address, as `bindings.rs`' r5 does, its archive's watch session on a
  router no owner is on so that no other alignment runs).
  `common::lossy_link_to` + `Link::lose_up(text)` / `lose_next_up()` drop
  the next batch the dialler sends holding `text`, or the next but a
  keep-alive (stream-link framing), for `constrained.rs`'s §9; §8 is a 1.5 s raw queryable against
  `tests/contracts/faced.v1.toml`'s 1 s `timeout_ms`. v1's `zenkey` 0.11.x stays
  on crates.io, from the `v1` branch; no member of `main` links it.
  Core 0.109 §7.5, "Another form on a heartbeat's key" (review-bot on
  #1143): `inband::admit_heartbeat(Read)` is the gate of the consumer's
  heartbeat reader and of its owner heartbeat reader: form 6 alone gives
  its sample, stamp and tag; an envelope the parse refused keeps its
  refusal (`NoHeartbeat::Envelope`); any other sample is
  `NoHeartbeat::Form`, `form`: a mutation, a frame, a put with no
  envelope, a delete. Both readers count it in `heartbeats_unread`, as
  they did, before a tag or a body is read and before the owner's
  catalog is asked for (`tests/owner_heartbeat.rs`'
  `another_form_on_a_heartbeats_key_is_refused_and_never_read`).
  The conditional read (#986's J1, core 0.110 §4.2, §7.5; no profile's
  runtime uses it yet). **Owner:** `Store::answer` reads the query's
  payload and Encoding (`Store::held_answer`, over the model's
  `collection::answers_held`) and answers the held stamp alone, one reply
  on the member's key under `zenoh/bytes`, exactly where the SHOULD
  applies: a selector with no wildcard, at a member of a collection
  answered by snapshot, whose last mutation (its put, or its delete
  within the window) carries the stamp the GET names. Everything else is
  answered as before: a wildcard or a collection read, a per-key
  resource, no member held, another stamp, a refused payload, another
  Encoding, no byte. The reference withholds the held answer nowhere the
  SHOULD allows it. **Consumer:** `Consumer::get_conditional(resource,
  values, held: &BTreeMap<String, wire::Stamp>, timeout)` →
  `state::ConditionalAnswer { answer: StateAnswer, unchanged, read_again
  }`; `held` is a previous answer's `StateAnswer::inband` (key → the
  stamp of the mutation held), and only a GET on one concrete key that it
  names carries a held stamp, so a collection read never does.
  `get_answer` is the same read with none. A held stamp that answers its
  GET puts the key in `unchanged` and merges nothing; any other is
  `answer.undecodable`, `Undecodable::Envelope(Refusal::Held)`, token
  `held`; a snapshot in answer merges as any member read's. The omission
  rule reads the mutation a GET named as held from before the GET, heard
  again once its answer came: another instance's complete snapshot of no
  entry before the answer drops it (`answer.omitted`) and the key is in
  `read_again`. `ConditionalAnswer` is no `StateGet`: unchanged is
  neither silence nor an empty answer. `inband::read` refuses a held
  stamp as `held` (`tag` where its tag is not 0) for every other reader,
  a subscription, the archive, desired and the freshness re-read among
  them, and `inband::held(&Sample)` is what the conditional read takes
  first. `tests/state.rs`: `s16_a_conditional_read_is_answered_by_the_held_stamp_alone`
  (§16 steps 1 to 8, the runtime's owner on a 16-bit run, W 2 s, two
  restarts), `s16_a_consumer_reads_a_held_stamp_as_unchanged_only_in_answer`
  (steps 9 and 10, a played owner, `Played`), `a_conditional_read_beside_another_instances_snapshot_of_no_entry`,
  and, `#[ignore]`d, `an_owner_built_before_core_0_110_answers_a_conditional_read_whole`,
  which drives an owner black box named by `ZK2_OWNER_BEFORE_0_110`
  (passed against `bin/547d202a/owner`).
  A heartbeat's ahead time (#986's Q0, core 0.113, `freshness.v2` 0.12
  §2.10): `heartbeat::time_at(guard, wall, epoch)` is
  `zenkey_model::heartbeat::Time::written`, and both writers call it with
  `Minter::is_ahead()`: `Beat::once` (a heartbeat) and `OwnerBeat::once`
  (an owner heartbeat, one time for every group). While the clock guard
  holds the time is `Time::Ahead`, whatever the clock reads, never
  `Time::Unknown`, which is left to a clock the epoch does not code. A
  frame's, an event's and a snapshot's times have no ahead code and are
  unchanged (`EventWriter::now` still writes unknown under the guard).
  `consumer::Confirmation::owner_time` and `HeartbeatRead::owner_time`
  hand the time over as read, `Some(Time::Ahead)` among them; it takes no
  part in what a heartbeat confirms. Tests:
  `heartbeat::tests::a_time_is_ahead_while_the_guard_holds_whatever_the_clock_reads`;
  `tests/profile_freshness_v2.rs`'s `s2_a_vouch_withdrawn_goes_stale`
  (§2 step 4) and `s2_a_candidates_held_put_clears_its_bit` (step 6)
  assert the ahead time while held and an instant after the release, and
  `an_owner_heartbeat_says_ahead_while_the_guard_holds` the same of the
  `host` key's put, its two groups confirming to a subscriber that is
  handed `Some(Time::Ahead)`; `tests/profile_health.rs`'s
  `s4_clock_ahead` (health.v1 §4) reads the heartbeats through
  `health::Heard::heartbeat`, and its answers are as before.

  The compact descriptor read (#980 C5b, core 0.120 §3.3; no writer
  change, C5c's): every descriptor reader tells the two forms apart by the
  reply's `Encoding` alone (`zenkey_model::descriptor::Form::of`:
  `zenoh/bytes` exactly the compact form, any other JSON). In `presence`:
  `Served { form, bytes }` (`of(sample)`, `names(catalogs)` the pairs a
  compact head names through the catalogs, `read(addr, instance, catalogs,
  revisions)` → `Found`, `decode` the descriptor and its no-contract
  report), `Held` (catalogs, revisions, `retrieving()`), `descriptor_reply`,
  `descriptor_held`, `read_held` (each revision named and not held
  retrieved first where `Held` retrieves); `descriptor` holds nothing, so
  a compact one is `Found::Unread` (new: `unknown_catalog`,
  `unknown_index`, `unknown_revision`, the token first) and one refused
  for its bytes `Found::Invalid`. `serving` takes a `Held`: a consumer's
  is its catalogs and contract, retrieving (`Consumer::held`), a client's
  its contract alone; an `Unread` leaves the address undescribed, `not
  read: unknown_catalog …` in `errors`. `answer::owner_revision_held` and
  `owner_catalog_held` read either form by a reply's instance key (the run
  a compact one's envelope's), `owner_revision`/`owner_catalog` holding
  nothing (a compact one no word, `Unread`); `runs_revision` and
  `stray_reply_del` take a `Held` (the consumer's; the archive's holds
  none). `retrieval::revisions(session, named, held, timeout)` the
  revisions a compact descriptor names that a reader lacks. Not taught:
  `timing`'s own descriptor read (JSON-sniffed for `meta.zid`, so a
  compact one attributes nothing), `redundancy`, `arbitration` and
  `ownership`, which read through `presence::descriptor` (a compact one
  not read). `tests/compact_descriptor.rs` over
  `tests/common/compact_owner.rs` (a raw owner answering either form, its
  revisions held on their contract keys; the fleet's `zk2_core.rs` and
  `zk2_doctor.rs` and zenctl's `live_zk2.rs` include it): both forms read
  alike, `unknown_catalog` and `unknown_revision`, a revision retrieved,
  `serving` and `owner_revision_held`. Test owners that hand-write a JSON
  descriptor state `application/json` (`owner_heartbeat.rs`).

  C5b2 (#980): every runtime descriptor reader goes through `presence::Held`,
  the profiles' readers aside (`Scope::owners`, #1322, below).
  `presence::heard(sample, held)` reads a descriptor put by its form, here
  and now (no retrieval, a callback cannot wait), and `Found::zid` its
  `meta.zid`: `timing`'s subscriber and `read_descriptors` (whose GET reads
  each reply through `read_held`), `arbitration`'s `described` and
  `describe` (`Inputs::held`, the consumer's), and `timing::Sources::held`.
  `redundancy`'s `Driver::held` is `Service::held()` (the catalog it writes
  under and the revisions it implements, retrieving). `ownership::split_brain_held`.
  `Client::with_catalogs` and `Fleet::with_catalogs` (`Settings::catalogs`;
  a role's client holds the service's catalog, `operation.rs`).
  `Archive::start_through(session, config, catalogs)` (`Inner::held`: the
  catalogs and the revisions it records), which `runs_revision` and
  `entries_of`'s `stray_reply_del` read through; `start` holds none.
  `desired`'s target (`TargetInner::held`: the service's catalog and the
  author's revision) reads `owner_revisions` (now taking a `Held`),
  `run_revision` (taking one too; `owner_revision_held` reads through it)
  and `owner_catalog_held`. #987's follower (`follow`) reads through
  `Consumer::held()`: a put by `heard`, `read_descriptors` each reply
  through `read_held` (the arbitration fence's reads too), a holder's
  descriptor by `descriptor_held`; `Found::json` is the read as the JSON
  form's members, what `redundancy::read_descriptor` reads. Left
  catalog-less: the pub `presence::descriptor`, `answer::owner_revision`
  and `owner_catalog`, which read either form and leave a compact one
  unread.

  rc-023's part B (#975, core §8.4): `standard` (new, `pub`) is the one
  list of the six embedded standard contracts (`implementations()`,
  `contract(iface, fp)`), its test pinning it to `bundles/`, and the
  fleet's `model::standard` reads it. `Held` reads every standard contract
  a compact descriptor names beside its revisions, never retrieved
  (`Held::with_standard`, used by `held_for` and `heard`; `revisions()`
  stays what was given), so a consumer holding only its own contract and
  the catalog reads a first-hop device's descriptor and binds where it
  retrieved `health.v1` and `freshness.v2` from no holder before.
  `tests/compact_descriptor.rs`'s
  `a_consumer_holding_its_own_contract_binds_a_first_hop_device`, over
  the runtime's own first-hop owner of `health.v1` and `ping.v1`.
  `tests/compact_descriptor.rs`' `a_client_and_a_put_read_the_compact_form`.

  C5c (#980, core 0.120's §8.1 SHOULD): the owner writes the compact form.
  `ServiceConfig::compact_descriptor: Option<bool>` (serde
  `compact_descriptor`, builder `.compact_descriptor(bool)`) and
  `writes_compact(catalog, role)`: `None` is the compact form on a first hop
  given a catalog that holds no role, JSON otherwise. `Some(true)` without a
  catalog or beside a role is refused at start (`descriptor_form`, step 2,
  nothing declared). `Served` keeps `Bytes { bytes, form }` (the queryable
  answers under its form's Encoding) and the minter: `encode_with(instance,
  run, seq)` checks the JSON descriptor, then `descriptor::encode_compact`
  (the catalog and the impls' revisions), a descriptor with no compact form
  written as JSON and said once (`fell_back`). The seq is the as-of mark's,
  `Minter::last_seq(run)` (0 for a run not written under now), read before
  any `Served` lock (lock order: the minter's runs, then `putting`); at
  `run_changed`, under the minter's lock, `publish_at(run, 0)`. A compact put
  carries no Zenoh timestamp, the JSON one keeps its. The compact form
  carries `meta.zid` (§3.3's SHOULD), 16 B: the probe device of
  `constrained.md` §10 is 36 B (32-bit run), 47 B across the hop against
  JSON's 695 B. `Service::descriptor_form()`; `descriptor_bytes()` is the
  served form's bytes. The owner example's `--compact-descriptor` (needs
  `--catalog`), and `--first-hop --catalog` writes it by default; the
  consume example's `--catalog <path>` (the service's catalog, so its
  consumer reads a compact descriptor). Tests: `constrained.rs`'s
  `s10_a_first_hop_device_writes_its_descriptor_compact` (step 7: the bytes
  across the hop, the tool and the consumer with the catalog and without)
  and `the_compact_form_asked_for_needs_a_catalog_and_no_role`;
  `owner_example.rs`'s `the_owner_example_writes_its_descriptor_compact`
  (consume found it through `--catalog`); `config.rs`'s default.

  C3 (#980, core 0.120 §4.4): the archive's compact attachment.
  `Archive::start_under(session, config, catalog)` (`start_with`'s
  `under`): the service is given the catalog (its descriptor names it), it
  reads owners' compact descriptors through it, and `Inner::identity` keeps
  each record's `Compact` (index, resource) where the catalog lists the
  revision, so `answer` writes the 3 bytes with the record's `confirmed`, the
  JSON form otherwise. Aligning from a peer reads `confirmed` in either form
  (`attachment::read` with no catalog). `LastKnown::unresolved` (why the
  identity is unknown, its token first; the identity's members then null);
  `last_known_through` and `last_known_all_through` (a `Held`: the catalog
  the archive's descriptor names, asked once of its instances when a compact
  attachment came, `Through::catalog`); `last_known`/`last_known_all` hold
  none. The archive example's `--catalog <path>`. Tests: `state.rs`'s
  `s5_the_compact_attachment` (state.md §5 step 4: 3 B against 196 B of
  JSON; the vehicle's archive, starting empty, aligns from the peer's
  compact bit; the identity through the catalog equals the JSON twin's, and
  `unknown_catalog` without). Its owner-side archives watch a router no
  owner reaches, so they align only when asked: their own alignment at the
  owner's token, still retrying when the owner went, read nothing and left
  the key unconfirmed, the peer's bit 0, in about one run in four under
  load. The vehicle's wait re-asks `align` too; `archive_example.rs`'s
  `the_archive_example_writes_the_compact_attachment_under_a_catalog`.

- **A call's deadline** (#1212, core 0.122 O8). Caller:
  `Client::with_expiry` and `with_deadline` (and `Fleet`'s) beside an
  operation's `expires_ms`; `client::Settings::deadline` states it once
  per call, `attachment` writes it through `zenkey_model::deadline::write`,
  compact only when the client holds catalogs whose epoch is its own
  (`catalog_epoch`), and the retry loop sends nothing once `passed`: a
  first attempt past its deadline answers `Outcome::Refused` with
  `expired` and no mark (`expired_unsent`). Owner:
  `operation::OpSpec::deadline` is step 4 of the order of refusals, after
  `gate` and the member, before `read_request`, judged by
  `Minter::clock_trust` (unknown by `set_clock_unknown`, ahead under the
  clock guard, else the session's clock with `simulate_offset`) with
  `HLC_DELTA` as the tolerance; `Availability` holds the two counts
  (`Service::calls_expired`, `calls_run_untrusted`). `OpError::expired`
  is `pub(crate)`: no handler sends it. `Call::not_after` and
  `CallInfo::not_after` give a handler the deadline. Test:
  `operations.rs`'s `s10_a_calls_deadline` (operations.md §10, contract
  `tests/contracts/orders.v1.toml`).

- **An owner that does not trust its clock** (#1272; `freshness.v2`
  0.17 §2.4, core 0.129 §7.7). `Minter::set_clock_unknown(true)` now
  also writes the unknown time in heartbeats and owner heartbeats
  (`heartbeat::owner_time`: the guard's ahead time first, then unknown,
  then the instant; `time_at` takes `Option<SystemTime>`) and all ones
  as a frame's record 0 (`FrameWriter::wall`). Each such put that went
  is counted (`Minter::unknown_times_written`,
  `Service::unknown_times_written`), a heartbeat or a frame written
  unknown for any cause, a frame under the guard included. Events and
  snapshots are unchanged (`put_untimed` stays the caller's). Tests:
  `profile_freshness_v2.rs`'s `s11_an_owner_that_does_not_trust_its_clock`
  (scenarios-v2.md §11, an owner under `simulate_offset(-10000)` across
  a `clocks_agree` face) and
  `an_owner_heartbeat_says_unknown_while_its_clock_is_unknown`,
  `frames.rs`'s `a_frame_says_unknown_while_its_clock_is_unknown`.
- **A put with no time across a face** (#1213's rest; `freshness.v2` 0.16
  §2.5, `freshness.v1` 0.8 §2.5). `on_sample`'s late check yields the
  put's `Evidence` (`NoWord` when the consumer has no check, and for a
  delete). `Evidence::NoTime` on a subscription that follows the
  member's collection (`subscribe_heartbeats`) is the unconfirmed put:
  `Delivery::unconfirmed`, `Seen::unconfirmed`, `Seen::last` and the
  member's confirmation left where they were, `MemberSeen::waiting` set
  at the first one where no confirmation stands, and
  `View::put_unconfirmed` for the view. `Subscription::freshness` reads
  `(not late, no confirmation, waiting)` as `Last::Unconfirmed`.
  A plain `subscribe` follows no heartbeat, so its puts with no time
  confirm at arrival, as do a replay's, an arbitration's and a follow's.
  A router that stamps the puts it routes gives each a time, and then
  the put is read by it: the test turns `timestamping` off at both
  routers. Test: `profile_freshness_v2.rs`'s `s10_a_put_a_face_held`
  (scenarios-v2.md §10).
- **A late delivery across a face** (#1213; `freshness.v1` 0.7 §2.5,
  `freshness.v2` 0.15 §2.5, `link.v2` 0.33 §2.22). Only a consumer made
  `Consumer::across` a face whose `FarSide::refuses_late` reads a
  delivery's time (`Consumer::late_check`). `on_sample` reads a put's or
  a sample's own time (`own_time_ms`: a frame's last record's under the
  consumer's epoch, else its Zenoh timestamp) through
  `zenkey_model::freshness::evidence`: `Late` sets `Delivery::late`,
  counts `Seen::late`, leaves `Seen::last` and the member's confirmation
  where they were (`MemberSeen::confirmed`; a v2 view takes it by
  `View::put_late`), and is still delivered; `ClockUntrusted` counts
  `Seen::read_untrusted` and confirms at arrival. A heartbeat and an
  owner heartbeat are read with `freshness::Across` captured at their
  arrival (`View::apply_across`, `Views::apply_owner_across`):
  `HeartbeatSection::Late`, counted once per heartbeat that was late for
  a collection the subscription follows. The reader's clock is
  `ReaderClock`: a service's consumer reads its `Minter::clock_trust`
  (`Service::consumer` passes it by `with_minter`), a tool's the host's
  wall clock, unknown only by `Consumer::set_clock_unknown`; the
  tolerance is `HLC_DELTA`. `Subscription::deliveries_late` and
  `deliveries_read_untrusted` are the counts, named as
  `Service::calls_expired` and `calls_run_untrusted` are.
  `Subscription::freshness` judges a member only late deliveries showed
  as `Last::Late`. A replay's, an arbitration's and a follow's
  `Delivery::late` is `false`. Tests: `profile_freshness.rs`'s
  `s7_a_late_delivery_across_a_face` (scenarios.md §7, an owner under
  `simulate_offset(-4000)`) and `profile_freshness_v2.rs`'s
  `s9_a_heartbeat_a_face_held` (scenarios-v2.md §9, two routers and
  `common::Link::stall`).
- **The profiles' readers** (#1270; `reader`, `alarms::v2::Reader`,
  `health::v2::Reader`, `config_v2::Client`). `reader::collect` is the one
  collection read kept page by page (target `All`, consolidation `None`),
  and the fleet engine's alarms, health and config reads are it. `Scope`
  is what the two readers share: the presence read with its descriptors
  (none across a face: `Seen::AcrossFace`), one read a provider with the
  pages by owner, and the revisions a descriptor names, held, embedded or
  retrieved once. A read answers one question and keeps nothing but those
  bundles. A compact descriptor's revisions are among them (#1322):
  `Scope::owners` takes each instance's reply (`presence::descriptor_reply`),
  has what all of them name (`Served::names`) through `Scope::revisions`,
  once and only where one names any, then reads each with the revisions it
  names (`Served::read`), in a task as it is asked for, so one whose task
  panicked is not read. It reads through no `Held`: a retrieving one's
  retrievals last one read. A revision that cannot be had is not kept, and
  the next read asks again. `Revision::of` refuses a contract the
  `config.v2` lint finds fault with; `Client` over a `crate::Client` keeps
  that one's settings, and writes a request without its CH, which
  `Client::call` adds. Tests:
  `a_reader_names_what_fires` and
  `a_reader_across_a_face_takes_the_deployments_word`
  (`profile_alarms_v2.rs`), `a_reader_reads_why_in_words`
  (`profile_health_v2.rs`), `a_client_changes_and_reads_a_configuration`
  (`profile_config_v2.rs`), and `compact_descriptor.rs`'s
  `a_reader_retrieves_a_revision_a_compact_descriptor_names_once`,
  `a_reader_retrieves_once_a_revision_two_instances_name` and
  `a_reader_finds_at_its_third_step_the_revision_its_first_kept`, which
  count a holder's GETs.
- **What a subscription computes of its contract** (#1317). A revision's
  heartbeat layout holds its fingerprint, the canonical bytes and the hash
  of the whole contract: 16 ms for `modem.v3` in a debug build, where
  declaring the subscriber takes 0.3 ms. `Consumer::layout` is the one
  place a subscription computes it: for a collection alone
  (`is_collection`), and once. Its heartbeat's and owner heartbeat's
  horizons across a face are read from that layout
  (`Followed::heartbeat_horizon`, `owner_heartbeat_horizon`), never through
  `link::redeclare_heartbeat_horizon` and its owner twin, which compute a
  layout each. Three unit tests hold `subscribe` to that. A `cfg(test)`
  counter (`Consumer::layouts`) counts the calls of `Consumer::layout`:
  none for a resource that is no collection, one for a collection. It
  cannot see a layout computed inside the model's helpers, so
  `the_consumer_computes_a_layout_in_one_place` reads `consumer.rs`'s own
  text: outside its tests, one call of `heartbeat::Layout::of` and none of
  either helper. `a_collection_and_its_horizons_are_the_layouts` holds
  `is_collection` and the two horizons to the model's by value, an
  `@state` collection among them. A collection still pays one layout a
  subscription. Computing it once a revision would need the layout handed
  to the consumer, a public item.
- **A subscription whose host was suspended** (#1305; `freshness.v1` 0.10
  §2.5, "A suspend"). `Instant` is `CLOCK_MONOTONIC` on Linux and stops
  with the host, so a member kept the age it had when the host went to
  sleep. The public types keep `Instant` (`Delivery::arrival`,
  `Subscription::confirmed`, `since`, `last_seen`); what a subscription
  holds for an age is `clock::Moment`, crate-private: the `Instant`, with
  how far `CLOCK_BOOTTIME` (`clock::since_boot`) read ahead of the
  monotonic time just before it and just after it.
  - **The bound.** `Moment::slept_since` is the reading before the later
    instant less the reading after the earlier. It is never more than the
    host was suspended between the two, so a thread preempted or stopped
    between two clock reads is never a sleep, and it is exactly zero where
    the host did not sleep. It falls short by the time the two moments
    took to read. A difference of the two clocks kept once a subscription
    would err both ways.
  - **What reads it.** `Moment` is the model's `Arrival`, so
    `Delivered<Moment>` and `Views<Moment>` age with the sleep counted:
    `Subscription::freshness` and `listened`. `Consumer::liveness` across
    a face judges its window from the provider's last delivery, a `Moment`
    too (`Seen::last`; `freshness.v1` §2.9), and `last_seen` returns its
    instant. `Turn` (core §4.3),
    `timing.v1`'s engine and every back-off stay on `Instant`, and so does
    the time a deletion is kept (`Members::forget`): what a face held
    arrives after the resume, and a put older than a deletion must still
    find it. `Moment::of` wraps an instant a caller hands over (`seed`'s
    `asked`), and counts no sleep.
  - **The loss.** `freshness` takes the time slept since the confirmation
    the member's age runs from. For a heartbeat's, or a snapshot's entry
    that a seed or a re-read brought, that is `Moment::slept_since`. For
    the last delivery's it is what its age holds beyond the same instant
    with no sleep counted. Where it is not zero, `complete` is false until
    the member's next confirmation, so past ttl it is `incomplete`, never
    stale by the sleep. With no confirmation (never heard, late,
    unconfirmed) the sleep counts from the declaration. The mark has no
    end of its own. Never the difference of two ages that two
    confirmations give: an entry its owner vouched for some time before
    the snapshot (`confirmed_at`, `Moment::earlier`) has an earlier instant
    than a put heard before the sleep, and was read after it.
  - **`None`.** On a host that is neither Linux nor Android `since_boot`
    is `None`: a `Moment` counts no sleep and the subscription reads as it
    did, on whatever `Instant` is there.
  - **The hook.** `Subscription::simulate_suspend` (`#[doc(hidden)]`) adds
    to what every later `Moment` of that subscription reads, as the boot
    clock does over a suspend, up to `u64::MAX` ns, where it stays. It
    works on every host. No test suspends one. `tests/heartbeat.rs`' last
    five tests use the hook on a copy of `beacon.v1` with a 60 s horizon,
    so no wall time decides them; the last seeds from a GET's answer into
    which it writes the entry's confirmation. `owner_heartbeat.rs`' last
    test crosses a suspend on an owner heartbeat, and `constrained.rs`'
    `s3_liveness_across_a_face_counts_a_suspend` on a liveness with a 60 s
    window. `clock.rs`'s unit tests hold the bound over a busy 50 ms.
