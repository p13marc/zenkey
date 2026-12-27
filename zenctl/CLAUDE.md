# zenctl

Claude Code loads this file when working in `zenctl/`; the root `CLAUDE.md` is the index.

- `zenctl/` — the **bus explorer CLI** (Apache-2.0, **not published**:
  Forgejo release binaries via `release.yml` / `cargo install --git`; 0.1.x
  stays on crates.io un-yanked): app-neutral, and zk2's since FJ9 (#612),
  when what was left of v1 went — `why`, `check cutover|retired|conform`,
  `config`, `blob`, `export`, `--registry` and the slice cache — and the
  binary stopped linking v1's `zenkey` (`why` and `check conform` came back
  at FK1, `config` at #768). Verbs read contracts from the
  bundles the bus serves (spec §8.4) or `--contracts <path>`; resolved verbs
  open their session in the deployment namespace — `--namespace` (alias
  `--base`) resolves flag > env `ZENCTL_BASE` > the active named context
  (`zenctl context create …`) > **empty**; raw verbs (`get <selector>`,
  `echo`, `pub`, `admin`, `storage list`, `namespace list`) stay
  un-namespaced. Raw `get` resolves each reply through the lens, as `echo`
  does; `pub` and `replay` write a foreign key as bytes, on recorded or
  `--qos` axes (`priority/congestion/reliability[+express]`), a tombstone
  always behind `--i-know`. FJ5's acts and reads go
  through the runtime's own client and consumer: `call` (one address
  `BestMatching`, a fan-out only to `fanout = "allowed"`, refused before
  anything is sent otherwise), `get state` (the owner's S4 GET, or
  `--last-known <archive>`, never shown as current) beside the raw `get
  <selector>`, `watch` (R6 discards counted apart), `replay --namespace`;
  `pub` refuses a key a zk2 service owns (P3), and `retire` is gone.
  FJ6's `doctor` judges a zk2 deployment against the core: thirty-seven
  checks since #990 V5 (`packed-refused`, an error, and
  `state-unconfirmed`, a warning, both `--deep` and read off
  `state-stamp-foreign`'s GET, the second only with `--clocks-synced`),
  `catalog-missing` asked only with `doctor
  --catalog` and `first-hop-token` only with `doctor --face-policy`
  (`service list|show --face-policy` list each device of a device face,
  its link `up`, `link_closed` or `unobservable`, never down, `first_hop`
  in the report; observer §3.11, #982 H3;
  `zenkey_fleet::judge::doctor`, ids in `report::CheckId`,
  an appendable vocabulary whose JSON Schema is one open string branch
  since `zenwatch.v1` 1.1, so a new id leaves that contract unchanged), each a
  `Judgement` whose finding is the yes, read through a session in the
  namespace and one in none for the admin space and the presence domain
  (the admin space through `@/*/router` and the storage manager's status
  subtree, `bus::admin::STORAGES`, never a selector
  `zenkey_fleet::reaches_tables_lock` finds, which zenoh 1.10.1 answers
  under its routing tables' read lock: core §4.2, 0.48, #890);
  exit 1 on a finding at or above `--fail-on` (default warning), 2 when a
  check is unobservable or the scope is empty. The watchdog's `doctor` rule
  and `record --on` run it too.
  FJ7's `acl gen` compiles spec §11's grants offline from `--contracts` and
  an enrollment (`examples/zk2/acl/`: principals by user or CN, never a
  zid, running services, archives and tools with their bindings and calls,
  and a tool's `inspects`, presence alone, since core 0.27; a principal
  holds the union of what it runs) in `zenkey_fleet::model::acl`; a tool
  enrolled with `admin` holds the admin read, `query` and `reply` on
  `@/*/router`, the storage manager's status subtree and `@/*/*`
  (`model::acl::ADMIN_READ`, held equal to `bus::admin`'s `ROUTERS`,
  `STORAGES` and `TOPOLOGY`), never a key `reaches_tables_lock` finds, so
  under `deny` a router refuses a GET of its declaration records from any
  principal at its ingress, complete and empty (core §11.1, §11.2, 0.50,
  #894; `tests/acl_live.rs`' `s4_the_admin_read_reaches_no_declaration_
  record`, beside no writer); a
  wildcard presence selector joins each provider's egress, since the
  descriptor read travels to it (0.27); `--default-permission allow` compiles each
  grant into denies of its complement. `--face-policy <FILE>` (#769 LB)
  guards the router's constrained faces from a `link.v1` face policy
  (`examples/zk2/link/`, `examples/zk2/acl/walkthrough.face.toml`; the old
  `--face/--attach/--far/--region` are refused by name, exit 2): each
  face's plan (`zenkey_model::link`, carried whole in `AclPlan::faces`) as
  rules `face:<face>:<id>` in the far principal's policy alone, which loses
  its presence, history, admin-space and contract grants; every other
  principal's subject narrowed to the link protocols outside the faces
  whose far principal it is not (`AclSubject::link_protocols`; one left
  with none refused; a face's far principal is placed by its user name or
  CN, never by its id: link.v1 0.5, F-121, #769 LE; and, face or no face,
  an enrollment binding a principal by a `user` and a `cn` both is refused
  whole, exit 2: core 0.33 §11.1, #788),
  since zenoh ties no credential to a link, and under
  `allow` a subject `face:<face>` per face, selected by its link protocols
  alone and listed in the far principal's policy (link.v1 0.3, F-118, #769
  LC); zenoh's `downsampling` block beside `access_control`, one rule per
  crossing stream key; for a south region `gateway.south` and
  `face-declarations` over every queryable the far side may query as its
  owner declares it (`state/**`, an operation's pattern; core §8.5, 0.30).
  Several revisions of a listed interface go to the model, which lets a
  resource cross only where every one exposes it and warns
  `exposure_disagrees` (F-119). Two faces naming one far principal each
  carry both plans' denies, since no zenoh rule is limited to a link
  protocol: written so, and warned (`far_of_two_faces`, a linter warning
  with no face, never a refusal; text 0.7, F-125, #769 LH). An
  enrollment's `[[service]]` may say `owner_heartbeat = true`; a link.v1
  face's plan then warns `owner_heartbeat_denied` (`at` the service) where
  one of its interfaces' heartbeats crosses, since no owner heartbeat
  crosses a link.v1 face (text 0.21, #1145; `beacon.*` fixtures in both
  trycmd files). Router to
  router is the policy's `router_attach`, refused. `check face
  <ROUTER-CONFIG> --face-policy …
  --enrollment … [--window ADDRESS=SECS]` is its judgement
  (`zenkey_fleet::check_face`, report `FaceCheck`): `link.v1` §2.15 per face,
  `block_disabled` for access control not enabled (`enabled` false or
  absent, read as zenoh's loader reads it; beside every other finding, and
  beside the comparison's `disabled`: text 0.7, F-124, #769 LH), the
  denies read subject by subject; over every subject and the subject
  list of every policy (text 0.4, F-120, #769 LD), `near_subject_on_face`
  (bound to another principal, whatever else it names, or naming a user
  name and a CN both: text 0.5, F-121, #769 LE),
  `face_subject_beyond_face` and `face_subject_misplaced` (a subject bound
  to nobody on the face must select its link protocols alone and ride
  exactly the far principal's policies, those of its subjects naming it
  alone in one list and nothing in the other), and under `allow`
  `face_subject_missing` and `narrowed_too_far` (no face: a name whose
  session over a link protocol it is not kept off matches no subject, user
  names and CNs read apart since 0.5); the
  windows of §2.11 when given, and `acl gen --check`'s comparison, which
  now covers the downsampling items and a subject's link protocols. The
  plan's warnings ride beside the verdict and never move it (#1173):
  `cmd::acl::plan_notes` says them on stderr in every format, and the
  JSON carries them as rows, `face_warning` for each face plan's
  (`code`, `face`, `at`) and `warning` and `refusal` as `acl gen`'s, never
  among the notes, which would say them twice. Its
  plans are pinned (`tests/fixtures/acl/`, `ACL_BLESS=1`; every face plan
  passes its own `check face` in both postures) and judged by a live router
  (`tests/acl_live.rs`, `tests/acl_face.rs`, and `tests/link_face.rs`,
  `link.v1`'s scenarios §1–§13 one test per section over a `unixsock-stream`
  face, §7 in both postures, §9 and §10 the hand-edited blocks 0.4
  refuses, §11 those 0.5 refuses, one session over mTLS presenting a CN
  beside its user name, with certificates minted per run by `rcgen`; each
  with what it leaks; §12 the block's text without what zenoh defaults,
  `enabled`, `default_permission` and a rule's `flows`, and §13 two faces
  of one far principal, 0.7's). A `link.v2` device face (0.7, #982 H1,
  `attach = "device"`) plans each device as a listed owner, `zk` carved
  into three denies, `--far-config` naming each device, `check face`
  reading the carve there, and the table's attach `device <address>`. A
  `link.v2` face policy (#988 L2) adds
  the router's transport: `--json5` writes its `transport`, `routing` and
  (link.v2 0.13, #1106) `timestamping` blocks after the access control, `acl gen --far-config` the far end's
  (with the far principal's usrpwd `user` where the enrollment binds it by one, link.v2 0.15, #1107; a
  face the near router opens to a user name is refused, exit 2, `near_opens_user`)
  alone (`zenkey_fleet::acl_far_json5`; refused for a `link.v1` policy,
  exit 2), and `check face` reads each of its eight keys from the file,
  an omitted one at the binding's default (`cmd::acl::load_against` reads
  the file twice: zenoh's loader, then its own tree for what it states,
  in the dialect and with the parser zenoh used, `ConfigDialect`, into
  `zenkey_fleet::RouterConfig`; under a fork binding, and where a rule
  states `keep_last`, as data, #1044, #1332, `ConfigRead::of_file`,
  `load_against(path, binding)`, `load_peer` alike), with `--peer-config
  <FAR-CONFIG>` and `--catalog <FILE>` (both refused, exit 2, beside a
  `link.v1` policy); since link.v2 0.18 a `null`
  `routing/interests/timeout` reads as left out, `stated: false` at the
  binding's default (`router-rf-null-interests.json5`, exit 0), and
  `--far-config`'s comment says what follows from each placeholder left
  unfilled; `check-face.trycmd` runs the RF router of
  `examples/zk2/link/media/` and a hand-edited `wait_before_close`, and
  zenoh-modem's rf0 router on the fork's binding, read as data, with a
  hand edit that does not read (exit 2). Since link.v1 0.22 and link.v2
  0.30 (#1136) rf0's plan there warns `frame_over_batch` of `frames/fast`:
  its 216 B and the 10 B zenoh writes beside it do not fit the 222 B batch
  (`zenkey_model::link::allowance`).
  FJ8a's writes and captures: `gen <address>` and `serve <address> <iface>
  <operation>` are mock owners — real zk2 services through
  `zenkey::ServiceBuilder` (`zenkey_fleet::tape::{generate, mock}`), refused
  at an address whose instance token is present unless `--i-know`, marked
  synthetic in the descriptor's `meta`; `gen` synthesizes every member
  deterministically per (seed, tick) (`tape::synth`: the §7.3 JSON Schema
  subset, validated; protobuf with every field filled; raw bytes of the media
  type's size class; a metric resource's value by its declared kind, a
  counter or histogram never decreasing, so the runtime's checked writer
  accepts it, #819 TB). `bench call` times each reply where it arrives and
  attributes it by key, envelopes and silence counted apart. `.zrec` is
  version 4 since #990 V4 (version 3's header `excluded`, `@op`, `@zk`
  and `@adv` alone under `--explicit`; rows `qos_axes`; plus the header's
  `catalog`, the one `--catalog`, two refused, exit 2; `revisions`, one
  presence read as the capture begins with each descriptor's `named`
  catalog, or across a face the contracts in hand, no `named`; and
  `bundles`, base64, `--no-bundles` leaving them out; `record --on`'s
  header states them too, read as it arms (`Triggered::served`,
  `TriggerSpec::served`), and its preamble keeps a snapshot's pages as
  they arrived, which `replay --seed-state` writes as their entries (each
  live entry its mutation with its stamp, each tombstone a delete with its
  envelope; a replayed delete keeps its attachment, #990 V8); 1 to 3
  still read), `echo --from FILE`
  prints one through the offline lens with no session (the header in
  presence's place, `zenkey_fleet::model::recorded`; `--catalog` the
  header's or a successor, else exit 2, `unknown_catalog` or
  `epoch_moved`; none, the header's, said so; `--contracts` beside;
  `--across-face` reading a pair the header lists no revision for), and
  every date beside its number (O8: `dated`, `bounds`, the table's
  `t=… (<date>, catalog …)`, `±0.125`, `(mod 2^24)`; `watch` under the
  catalogs' `Dating`), and
  `record --on` refuses the rules that judge v1.
  FJ8b's observers and checks: the raw observers (`echo`, `rate`, `field`,
  `timeline`, `snapshot`, `watchdog`, `record --on`; `watchdog`, `record
  --on`, `alarms --for`, `telemetry` and `check conform` hold their
  liveliness subscribers on `Deployment::watch_session()`, #830, a
  `zenkey_fleet::WatchSession` in no namespace on the wire keys, #875;
  `gen` and `serve`'s candidates keep a namespaced watch, the runtime's)
  keep a wire selector in
  no namespace (the default `<ns>/zk2/**`; `--explicit` on `record`,
  `record --on`, `echo` and `timeline` adds `<ns>/zk2/*/*/*/@stream/**`
  and `<ns>/zk2/*/*/*/@state/**`, on `snapshot` the `@state` one alone,
  every verb's scope from `cmd::zk2::wire_scope`, refused beside a typed
  selector, exit 2; the three are the data plane but `@op` and `@zk`,
  `observer.md` §8.2, #924; `rate` and `field` keep one selector; with
  `--across-face SYSTEM/SERVICE`, repeatable, on all eight, the scope is
  `cmd::zk2::FaceScope`'s, core 0.78 §8.5 and observer 0.18 §7.5, #980
  C1b: one selector per resource of the contracts in hand under each
  address, an exact key or a template's key with each parameter a
  wildcard, never `<ns>/zk2/**`, a typed or rule selector narrowed to it
  (`FaceScope::narrow`), no presence read, refused without `--contracts`,
  and under `watchdog` and `record --on` a rule reading presence or the
  doctor refused, through the fleet's `watchdog_across`,
  `TriggerSpec::across_face` and `run_field_over`; `live_zk2.rs`'s
  `constrained_s7_a_tools_scope_across_a_face`; since #990 V1 (observer
  0.29 §7.5) the scope is the fleet's `zenkey_fleet::FaceScope`
  (`model::face_scope`, `cmd::zk2::FaceScope` its CLI wrapper): each
  interface in hand whose contract uses `freshness.v2` and has a
  collection adds its heartbeat's exact key, a `freshness.v2` contract
  none of its own, and with `--face-policy F --face N` the scopes are the
  face's plan (`link::plan`, each listed service implementing every
  contract in hand, `FacePlan::crossing`): crossing resources and
  heartbeats to subscribe, every state resource for `snapshot`'s GET; a
  refused plan, or one letting nothing cross, exit 2, and every typed or
  rule selector meeting no scope named, exit 2, never dropped
  (`spec/conformance/scope/faces.json` in the fleet's
  `tests/face_scope.rs`); and #990 V2 (observer 0.29 §7.3, §7.5): with no
  descriptor naming the owner's revision, each key's revision is the
  fleet's `model::choice` (the revisions held giving the key a resource,
  those `--catalog` lists, then CH's tag, then the catalog's latest of
  those reading it alike), `identity.chosen` and `echo`'s table line
  `revision <fp> by tag (step N, observer §7.5)` saying steps 2 and 3,
  `none_left` naming the step that left none, and a record under a tag
  other than 0 with no type held shown `<packed record, tag t, n bytes>`,
  never sniffed (a heartbeat's own key, `freshness.v2` not given, resolves
  to the standard revision every tool holds compiled in, since #990,
  never `none_left`); #990 V6: `watch` over a collection prints every
  heartbeat its view reads (`zenkey::consumer::subscribe_heartbeats`),
  each row's `lost` (its key's seqs skipped) and `diverged` (its section
  not the view's, nothing confirmed; `absent`, its map bit 0, omitted
  when false), and the summary's `heartbeats`, `heartbeats_lost` and
  `heartbeats_diverged`, each the reader's word, no finding about the
  owner (`freshness.v2` §5); #1110's H2c (observer 0.34): a group of an
  owner heartbeat is a `confirmation` row too (`group`, the class key,
  `render::confirmation_lines`' head line and loss words, pinned in
  `tests/render.rs`), read only with `--catalog`; `echo`, `get`,
  `record`, `timeline` and `replay` over a class key read it through the
  fleet's lens, the table a line per group
  (`inband::owner_heartbeat_lines`), an unread group naming its rung;
  `tests/cmd/owner-heartbeat.trycmd` over `fixtures/owner-heartbeat.zrec`
  and its catalog (written from real output, never `just snapshots`;
  regenerate the fixture with the fleet's `OWNER_HEARTBEAT_BLESS=1`); and
  every `--across-face` verb passes whether `--catalog` was given
  (`zk2::FaceScope::of_given`; `of`, given none, is the tests'), so the
  scope holds the class key that crosses; #1110's H3: `live_zk2.rs`'s
  `watch_reads_a_real_owners_owner_heartbeats` runs `watch --catalog`
  against the runtime's owner with `ServiceConfig::owner_heartbeat` set
  (`freshness.v2`'s scenarios §8's `lab/w2`): a `confirmation` row per
  group on the class key, `host` index 2 for `pulse.v1` and `link` index
  0 for `beacon.v2`'s status, the table's head line, and with no
  `--catalog` no row at all and `heartbeats` 0, the regression
  `freshness.v2` §2.4's "Readers first" names, and one line on stderr
  in every format (`cmd::subscribe::unheard_owner_heartbeats`,
  `freshness.v2` 0.11 §5, observer 0.35 §7.5): given no catalog, a
  collection followed (`Subscription::followed_class`) and no heartbeat
  read, it names the class key it did not subscribe, so the summary's
  `"heartbeats":0` is silence and no finding about the owner; it names
  no catalog's id, since `watch` reads no descriptor's `catalog`; `gen --owner-heartbeat`
  sets the option on its mock owner (`GenSpec::owner_heartbeat`), refused
  without `--catalog` before any session, exit 2
  (`tests/cmd/mock-owner.trycmd`); `serve` takes no such flag, and an owner with
  the option off lists `stream/heartbeats/{class}` unavailable, cause
  `config` (`build` before H3); #988 L4: `--face-policy F
  --face NAME` in `AcrossFaceArgs` (`zk2::far_side`, a `link.v2` face, exit
  2 otherwise), `FaceScope::deployment` → `Deployment::across` (the face's
  `reply_timeout_ms` the default `--timeout` below a flag or context, every
  session on the `_across` openers), `FaceScope::watch` →
  `Monitor::watch_across` by each selector's horizon (`FaceScope::horizon`)
  where `arq = false`, in `echo`, `rate`, `record`, `timeline` (since
  #1185, core 0.121, every selector, one with no horizon following the
  others, each repaired two horizons after its re-declaration; the stderr
  note and `--face-policy`'s help say so, `help-wire.trycmd`); `check
  conform` and `alarms` take `--face-policy` for the routers' lease and
  `wait_before_close` (`zk2::routers`; `--lease`/`--wait-before-close` are
  `Option` now, #1011's item 3; since its last chunk `zk2::routers` is the
  one rule of all five window verbs, `check conform`, `alarms`,
  `telemetry`, `timing` and `arbitration`: the flag, then `--face-policy`'s
  `[transport]`, then `--binding <NAME>`'s defaults, `cli::BindingArgs`,
  then zenoh 1.10.1's, the keep-alives the policy's or the binding's, never
  an assumed 4; `timing` and `arbitration` take the routers'
  `--face-policy`, `telemetry`'s stays the face's it reads across;
  `tests/cmd/routers-binding.trycmd`, and `live_zk2.rs`'s
  `alarms_told_the_forks_binding_watch_its_wait_before_close`; and
  `watchdog` and `record --on`, whose `alert-firing` rule builds the same
  reader, take `--binding` too, a flag of their own words since neither
  takes `--lease` or `--wait-before-close`, through
  `cmd::watchdog::rule_routers` → `zk2::routers_of` into
  `WatchdogSpec::routers` and `TriggerSpec::routers`; their `--face-policy`
  stays `AcrossFaceArgs`', the face read across, where no `alert-firing`
  rule is asked, so the routers' sense of it is not offered there;
  `zk2::routers_of` is the rule over a `[transport]` in hand, which a verb
  reading across a face takes from the far side it read for its session
  (`telemetry`, `watchdog`, `record --on`), so its policy is read once and
  refused in one place, and `zk2::routers` reads the routers' policy from
  its file; `--binding` parses by `Binding`'s `FromStr`, the model's one
  list of names; `record --on` opens its namespaced session for an
  `alert-firing` rule too, `cmd::watchdog::reads_deployment`, without
  which the rule alone had no reader and read unobservable, `live_zk2.rs`'s
  `record_on_an_alert_firing_rule_alone_reads_the_owners_alarms`); #990 V8: `get state`, `watch` and `call`
  take `cli::OwnerFaceArgs` (`--across-face`, the revision `--contracts`
  holds, never presence, `zk2::held_across` refusing one it does not
  name, exit 2; `--face-policy F --face N`, `zk2::across` →
  `Deployment::across`, `call`'s contract `timeout_ms` floored at the
  face's, `watch` through `zenkey_fleet::watch_resource_across`, the
  runtime's `Consumer::across`; since #1146 its `WatchReads` carry
  `--timeout`, which the owner's descriptor read for its catalog and a
  re-read wait, and `--across-face`, which reads no descriptor and takes
  the last `--catalog` as the word: `live_zk2.rs`'s
  `watch_waits_its_timeout_for_the_catalog_its_owner_names`), and `telemetry --across-face` the face
  pair beside it; #1087: `health --catalog` and `alarms --catalog`
  (`HealthSpec::catalogs`, `AlarmSpec::catalogs`) and `check conform`'s
  `--catalog` (`run_conform`'s `catalogs`), and the `alert-firing` rule
  of `watchdog --catalog` and `record --on` (`WatchdogSpec::catalogs`,
  `TriggerSpec::catalogs`), date a snapshot's confirmations under the
  catalog each owner's descriptor names, and
  `get state`'s dates name the catalog (`Catalogs::dating`); #980 C1c: `--catalog
  PATH` in `ContractArgs`, beside `--contracts`, loaded by
  `cmd::zk2::load_catalogs`, the lens's `.catalogs()` in `echo`, `get`,
  `rate`, `field` and `snapshot`, `get state` and `watch` under the
  catalogs' epoch with no descriptor read, `gen` and `serve` writing under
  one, `schema show` printing each index, `doctor --catalog` asking
  `catalog-missing`, and the noun `catalog show|check`, `cmd/catalog.rs`,
  `tests/cmd/catalog.trycmd`)
  and resolve every key through one session-free **lens**
  (`zenkey_fleet::model::lens`, fed by `bus::lens`): presence in
  `--namespace`, the contract each descriptor names, the rung named where
  resolution stops (O2). A `.zrec` reads through the same lens, so live and
  file windows are one projection, its zk2c envelopes read first (core §7.5, #976 A2): a record rendered as its type, a refused envelope undecodable with its refusal named, `--raw` sniffing the record. Their shapes — `KeyIdentity`/`KeyGroup`,
  `Conformance`, `QosMismatch`, `LensScope`, `PayloadCheck` — are in
  `report/observe.rs`. A stamp is the owner's when its id is the descriptor's
  `meta.zid`, by value (O7). `.zsnap` is version 2 and `snapshot diff`
  aligns by zk2 key (no origin alignment), compares records, never
  envelopes, and names a re-put "re-stamped in band (run r, seq s → …)"
  (#976 A4, `tests/cmd/fixtures/inband-{a,b}.zsnap`); `timeline` keeps an
  enveloped sample in its resource's lane, its run and seq beside its HLC
  (`in band run r, seq s`), the `unstamped` lane only for neither stamp
  (A4). `check expect`, `check probe` and
  `check schema` take an address, an interface revision and a resource;
  `origin-down` is `instance-gone` — judged per address on FL1's presence
  projection with zenwatch's meaning, and folded into one state per rule
  (firing while any address is gone; #747) — `alert-firing <SEL>
  [info|warning|critical]` reads alarms.v1 under a base-relative selector
  in the namespace (firing on yes, ok on no, unobservable otherwise, never
  ok; #800, AC), and field-stuck waits to be ported onto
  `freshness.v1`, which exists since #720 (`docs/zk2/tooling-guide.md`
  §6). FK1 (#585) brought back zk2's `why`, the ladder from `namespace`
  to `last-known` (#702), and `check conform`, one service against the
  revision its descriptor claims (#703). #800's AC added `alarms
  [SELECTOR] [--at-least SEV] [--for SECS] [--clocks-synced]`, a root
  judgement beside `health` (exit 1 an alarm firing at or above the floor,
  0 none with every owner asked known whole and the presence read that
  found them complete, 2 otherwise), and `check
  conform`'s `alarm-key` and `alarm-document` (21 cases). #984's S3:
  `alarms` reads `alarms.v2` beside v1, each owner by the major its
  descriptor lists, whichever major the selector spells (`--contracts`
  for an owner's table, the word for one never described); a v2 row is
  drawn `<owner> slot <n> · <rule> <labels>` (or its alert key, or `rule
  i, labels c` unnamed) with an `alarms.v2:` detail line, a displaced
  alarm `no slot`, its owner row `alarms.v2: … one slot each: …`;
  `render.rs`' `an_alarms_v2_reading_names_each_slot_by_its_words`, and
  `live_zk2.rs`' `alarms_v2_s8_*`, `alarms_v2_s10_*` (step 3 on the
  fleet's live reader, which holds what it read), `alarms_v2_s11_*` (T1
  the model's v1 judges) and `check_conform_reads_an_alarms_v2_owners_alarm_cases`.
  alarms.v2 0.2 (F-613): an alarm ages at its owner's revision's horizon,
  `--contracts` or retrieved; `alarms_v2_s6_a_hung_owner_goes_stale_at_the_copys_horizon`
  runs §6 on the conventions' 4-s copy (`alarms_v2_copy`, owner by
  `alarms_v2_owner_on`): A yes while its heartbeat vouches (read with the
  copy's layout), then unobservable `stale` 7 s after its bit cleared,
  given or retrieved, and `check conform`'s alarm cases on it;
  `alarms_v2_an_owner_naming_a_revision_not_in_hand_reads_unobservable`
  puts owners on a first hop (no bundle served): the copy not given reads
  A unobservable `not_a_horizon`, the standard revision A firing. #819's TC added
  `telemetry [SELECTOR] [--for SECS] [--across-face] [--settle SECS]`, a root judgement
  over `telemetry.v1` (exit 1 a sample that does not conform or a decrease
  within an established epoch, 0 everything asked answered clean, 2
  otherwise, a counter or histogram that formed no pair, or only assumed
  ones, text 0.4, and a sample that could not be read, text 0.5,
  included; no
  `--clocks-synced`, since every time base subtracts two readings of one
  clock), the doctor's `telemetry-declaration` (a warning, from contracts)
  and `telemetry-sample` (`--deep`), and `check conform`'s
  `telemetry-declaration`, `telemetry-sample` and `telemetry-continuity`
  (24 cases); since #983 T2 each reads `telemetry.v2`'s frame series too,
  a member per (frame key, field) with its `mirrors`, a pair's
  `time_basis` (a scheduled one `±J ms, never a measured rate`) and a
  narrow counter's `wrap_or_decrease` (`live_zk2.rs`'s
  `telemetry_reads_a_frames_series`); `gen` and `serve` open an owner's session (#825), since core
  0.73 with timestamping off, a governed interface's candidate's on (§8.2),
  and `--run-file PATH` gives each instance its next 16-bit run from a
  `FileRunStore`, refused beside a governed interface before any session,
  exit 2 (#976 A3); `get state`'s rows and `watch`'s samples carry
  `inband`, the run and seq, beside `timestamp`, which the table's detail
  line and the watch's head line say (`stamped in band: run 0003, seq 12`); since #978 F5 the tcgui contracts use `freshness.v2`, so `tests/render.rs`' `zk2fx::current` takes each interface's revision from its authoring file (the history holds two), `live_zk2.rs`' timeline runs `tc.netif.v1`'s revision 1.0 (`netif_1_0`) for core §4.3's row 1, and `compat.trycmd` names the current revision `@3d68`; since #978 F2 `watch` of a collection prints each heartbeat's confirmation as a `confirmation` row (`report::WatchConfirmation`, "confirmed by heartbeat: <key>"), never counted as a sample; since F3 (core 0.82) `get state` of a `freshness.v2` collection says each row's last confirmation, the reply's stamp (`StateRow::last_confirmation`, "last confirmed <time> (freshness.v2: …)"), and `acl gen --face-policy`'s plan lets a heartbeat cross where a collection it covers does, never downsampled (link.v1 0.11); since #981 K2 (observer 0.21 §7.6) a frame reads as its records and field states (`watch` by the runtime's reader, `echo` by one `model::frame::Readers` for the window's life, `get` each reply alone; the table form's `reading_lines`); since #977 E2 `get state` reads an owner answering in snapshots (core §7.5's form 7), each entry its member's row and `snapshots` beside the rows (a line each in the table, `INCOMPLETE` when a page was lost; a snapshot of no entry a note; since E3 exit 0 for a complete one, the owner's word, and the collection read `…/**` as its selector), and `get`/`echo` render a page resolved by its coll (`live_zk2.rs`' `get_state_reads_an_owner_answering_in_snapshots`, the runtime's `snapshot_owner`). #840's DD added `desired [SYSTEM/SERVICE] [--role R] [--for SECS]
  [--clocks-synced] [--contracts PATH]`, a root judgement over
  `desired.v1` (exit 1 a refused or failed act, or a target "not yet" on
  one version of its author's for the whole window, by the readings or a
  trusted clock; 0 every role asked converged on its author's current
  document; 2 otherwise; an absent author's slice read from the archives,
  never current), the doctor's `desired-refused`, `desired-behind` (under
  `--clocks-synced`, past `--desired-behind`, 60 s; one reading never
  finds a target behind) and `desired-last-known` (info), and `check
  conform`'s `desired-report` (a role covered only by its interface's own
  reports, DE), `desired-binding` and `desired-author` (27
  cases). Scenarios §9 run live in `tests/live_zk2.rs` on the owner
  example's drive. #986's J4 made `desired` read `desired.v2` beside
  `desired.v1`, each role by the major its author's revision lists (v2
  §2.18), with no flag: a row's `profile`, the packed report found by
  `desired.report` (`report.document` the profile's reading, `place` and
  `line` the contract's words beside its indices, `record` a malformed
  one's fields, `unreadable` core §7.6's token), the author's version its
  member read's snapshot (`author.current`: `entry`, `tombstone`,
  `no_entry` with its `run`, `unstamped`), every version `<run>/<seq>`,
  and a target behind by `--for`'s readings alone, never
  `--clocks-synced`; its exit contract is unchanged. The table's head
  line names the majors read (`desired.v1`, `desired.v2`, or both), a
  `desired.v2` row says `requiring <iface> (desired.v2)`, and a note
  says how such a role is read. `scenarios-v2.md` §9 runs live in
  `tests/live_zk2.rs` (`desired_v2_s9_*`: steps 1 to 3 and 6; 4 and 5;
  7 after §15's step 1 through the runtime's `Link`, `mod scenario`),
  with `desired_reads_both_majors_side_by_side`; `tests/render.rs`'s
  `a_desired_reading_of_both_majors_is_drawn_by_each_roles_major` is the
  table over `report-fixtures`' `desired_v2_report` (a v2 author and
  target, a refusal in words and one by number, an unreadable report, a
  snapshot with no entry under the observed run and under another, a
  role with no slice, and a `desired.v1` role beside them): a render
  snapshot, since no trycmd case reaches a bus. With its author absent
  and no revision of the author's interface in hand, a `desired.v2` role
  has no slice, so no archive's last-known is shown: `--contracts` gives
  the revision (§9 step 4 runs both ways). #986's J5 added `desired
  --across-face --role R --author A | --unbound [--param N=self.*]
  [--face-policy F --face N]` (desired.v1 §2.14, §2.17 step 2; observer
  §7.5): the engine's `DesiredSpec::face`, a `DesiredFaceWord` built by
  `of_contracts` (the parameters in the author's declaration's order,
  one target parameter never guessed), no presence read, the target's nor
  its author's, the revisions `--contracts` holds, and with a face
  policy every read floored at its `reply_timeout_ms`
  (`FarSide::at_least`, as `call` floors its contract's timeout).
  `desired_across_a_face_takes_the_deployments_word` runs it live (the
  floor by a report put back 2 s late), the refusals are
  `across-face.trycmd`'s, and #989's W2 harness reads its device's
  target with it (`measure-w2.sh` `V2=1`). #841's RC added `redundancy [SYSTEM/SERVICE] [--iface]
  [--grace] [--across-face] [--contracts]`, a root judgement beside
  `health`: exit 1 on a split, a twin or a lasting vacancy; 0 when each
  governed interface has one incumbent and every instance is accounted
  for; 2 otherwise. The doctor gains `redundancy-vacancy` and `check
  conform` `redundancy-declaration` and `redundancy-standby` (29 cases).
  `gen` and `serve` of a governed contract are candidates on a reader and
  a watch session of their own (`cmd/serve.rs`'s `elect`), with the
  address guard unchanged. §12 runs as `live_zk2.rs`'s `redundancy_s12_…`.
  #987's N3: every one of them reads either major (`redundancy.v2`),
  `redundancy` shows each instance's run (`(run r, zid z)`, the row's
  `majors`), and `cmd/serve.rs`'s `Governed` elects a candidate of either
  major and stamps (`owner_session(governed.stamps())`) for a
  `redundancy.v1` one alone. Each §12 test is a `s12_*(Ledger)` run twice,
  `redundancy_s12_…` on `ledger.v1` and `redundancy_v2_s12_…` on
  `ledger-run.v1` (`scenarios-v2.md` §12, step 10 in
  `s12_one_serves_one_stands_by`; `ledger-run-appendall.v1` for steps 8
  and 9); `redundancy_v2_s12_a_standby_of_the_other_major_on_a_minted_system`
  is `hostid.v1` scenarios §6 step 7 (text 0.10).
  #908's MC added `timing [SELECTOR] [--for SECS] [--clock-bound MS]
  [--across-face] [--owner-zid ZID]… [--settle] [--lease]
  [--wait-before-close] [--contracts]`, a root judgement beside
  `telemetry` over `run_timing`: §5's three questions per member in the
  fixtures' tokens, rolled up per resource and per run; exit 1 a deadline
  missed with the owner present and nothing lost, a period not kept
  likewise, or a sample expired; 0 every question asked on its other
  pole; 2 otherwise (no `--clock-bound` leaves every lifespan `no_bound`).
  The doctor gains `timing-declaration` (32 checks), and `check conform`
  `timing-period` and `timing-deadline` (31 cases). Given a selector,
  `timing` and `telemetry` report what it cannot reach (#950, F-287:
  `report::ScopeReach`, a `scope` field, the verbatim chunks it names
  none of through `zrec_excluded` and the timed streams or metric
  resources of the owners in scope it misses; a note, and stderr through
  `cmd::zk2::scope_note`, observer.md §8.2); `alarms` needs none, every
  alarms.v1 and alarms.v2 key being plain state, and `arbitration` offers
  no wildcard.
  grammar.md §1 step 5 runs as `live_zk2.rs`'s
  `grammar_s1_a_tools_wildcard_scope_names_what_it_excludes`, and
  operations.md §5 step 2 (O3 judged from outside, `--calls-granted` or
  not) as its `operations_s5_a_frozen_servers_silence_…`. timing scenarios §6
  runs as `live_zk2.rs`'s `timing_s6_a_tools_window`, on the owner
  example's timing drive compiled in (`timing every <member> <ms>` its
  step 3, `timing declare <axis>` a member token alone; text 0.5's step
  5, an owner publishing nothing closed 0.15 s in, `window_too_short`,
  F-278, and step 6, `timing remove x` then `timing add x`, read over its
  first life, F-280).
  #909's BC added `arbitration [SYSTEM/SERVICE] [--role R] [--for SECS]
  [--lease] [--wait-before-close] [--contracts]`, a root judgement beside
  `timing` and `redundancy` over `run_arbitration`: §5's three questions
  per consumer's arbitrated role in the fixtures' tokens, the selection
  labelled the tool's own view in every medium, the binding naming its
  wildcard and shadowed entries; exit 1 an invalid declaration, the view
  in the dead-man or a wildcard or shadowed entry (a warning); 0 every
  question asked on its other pole; 2 otherwise; `--for 0` listens not at
  all (`not_listened`). The doctor gains `arbitration-declaration` (33
  checks). arbitration scenarios §10 runs as `live_zk2.rs`'s
  `arbitration_s10_a_tools_questions`, against the actuator and the
  commanders brought up through the runtime as the owner example's
  `--arbitrate` and `--commander` do.
  `call` and `bench call` read the forms alone (#985 C4b; C4d, core
  0.99): a value form's record with its `mark` (`as of run r, seq s` in
  the table), an error form as an owner's error with its mark, a value
  under another `Encoding` undecodable, no form, and an earlier core's
  envelope and a router's `Timeout` the transport's, silence with its
  `Encoding` and bytes (`live_zk2.rs`'s
  `call_reads_an_owner_answering_in_the_forms_alone`); no `malformed`
  answer or count remains.
  `--skip` sends nothing: no call for `operation`, no fan-out probe for
  `fanout-refused`, no standby probe for `redundancy-standby` (#841, RD).
  PF's `health [SYSTEM/SERVICE]` (#721) reads health.v1 as its §2.11 reader
  does (the clock on `--clocks-synced` or a `--for` window), the doctor adds
  `health-*` and `hostid-duplicate`, and `check conform` a `health` and a
  `health-aggregation` case. #735 lights the population budget (core 0.24,
  §2.7) through `zenkey_model::budget`: `check conform`'s `budget` (per
  templated state, by the owner's GET), `budget-window` (per templated
  stream or event, complete over a whole liveness span, lossless, the owner
  present throughout: its instance tokens watched from no namespace on the
  wire keys, their barrier standing to the window's end, #872, #875) and
  `rate`
  (per event) cases, `--skip <CASE>`, and
  the doctor's `population-over-bound` under `--deep`. Core 0.25 (#740)
  establishes "lossless" rather than assuming it: the reader lost nothing
  and the resource is `reliable` with `block` (`budget::lossless`), the
  owner held its token until a lease after the window (`--lease`, zenoh's
  10 s by default), watched past it for the longer of `--lease` and
  `--wait-before-close`, plus the reply timeout
  (`zenkey_model::budget::presence_tail`, `ConformSpec::presence_tail`;
  observer text 0.6's F-320, which made `wait_before_close` lengthen it),
  and the window counts from its declaration plus the reply timeout; the run's subscription detects no misses. Core 0.27
  (#753) adds the reader's own stall: `bus::stall` watches the run's
  session's transport events and a ticker on a thread of its own over the
  window and the watch after it, and a closed transport or a gap past
  `budget::stall_bound` (`--wait-before-close`, 5 s, or `--lease` less a
  keep-alive) reads `reader_stalled`. Every `--wait-before-close` says
  its default: `--face-policy`'s, else `--binding`'s (`zm-1.10.2-r1`'s is
  10 s; `zenoh-1.10.2`'s, #1165, 1.10.1's 5 s), else zenoh 1.10.1's 5 s
  (#1011). The runtime
  keeps §2.7 (#741): `zenkey::budget` refuses a new member at the bound,
  an occurrence beyond the rate and a lowering below the live members
  (`Error::Budget`), so a test that needs an owner over its bound uses
  two instances of one service, or raw puts.
  CC's `config get|set|confirm|cancel|extend|persist <SYSTEM/SERVICE>`
  (#768) are `config.v1`'s, every rule the engine's: `bus::config`
  (`run_config` reads presence, the descriptor — the premise: listed, not
  listed, unread, absent, incomplete, across a face — then S4's GET of the
  view and status and a `--for` window on them and `events/change`;
  `call_config` makes one act through `zenkey::Client`), `model::config`
  (`freshness.v1` at 60 s, a GET's stamp aged only on a trusted clock; the
  projection; values typed by the view's schema, else the status, else
  their spelling; the owner's own `validate_set` run before anything is
  sent; consent for a reach change, `--i-know` or a terminal's yes; a
  sensitive value only from `@FILE`/`@-`, shown and scrubbed as
  `<redacted>`) and `judge::config` (§5's questions, each yes, no,
  `not_yet`, `unobservable` or `not_asked`: a stale document answers
  nothing, never a no). `config get` is a read (0 decoded, 1 undecodable,
  2 nothing read); an act exits 0 on a reply of its type, 1 on a refusal or
  a malformed reply, 2 on silence. The doctor adds `config-projection`,
  `config-overdue`, `config-unpersisted` and `config-desired` (the last two
  under `--clocks-synced`), `check conform` five `config-*` cases asked of
  any service whose descriptor lists `config.v1` (its refusal probes are
  dry runs against a revision no owner holds), and `acl gen` grants one
  member of a templated operation in place (`"set/duty"`,
  `examples/zk2/acl/config.enrollment.toml`). Scenarios §13–§14 run live
  in `tests/live_zk2.rs` against the owner example's simulated device.
  `config.v2` (#985 G3): the same verbs on an owner whose descriptor's
  `profiles` lists it, through its config interface (`--contracts`,
  `--catalog`; across a face `--iface` and `--face-policy F --face NAME`,
  `cli::ConfigV2Args`); the record stands for the view, every act answers
  `record`, a contract group's `set` and `--status` are refused here.
  `live_zk2.rs`'s `config_v2_*` run scenarios-v2 §13–§14 and the doctor
  and `check conform` against `rfcfg.v1` on the owner example's device;
  `config_v2_verbs_…` runs §11 step 2 too: a device refusal shows
  `"error": {"code": "device_refused"}` (table `Error device_refused`) and
  no `message` (table `refused — app, no message`), zk2py round 102's
  F-485.
  **Tree (#307)**, and the depth carries meaning: a **noun** is something
  declared, alive or persisted and gets verbs under it (`service
  list|show`, `iface list|show`, `schema show`, `namespace list`,
  `storage list|gen`, `acl gen`, `admin routers|graph`, `key`, `bench
  call`, `config get|set|confirm|cancel|extend|persist`); a **wire verb**
  is an act or observation on live traffic and
  hangs off the root (`get` and `get state`, `call`, `watch`, `echo`, `pub`,
  `rate`, `field`, `record`, `replay`, `timeline`, `snapshot`, `graph`,
  `serve`, `gen`, `scout`); `compat` compares two contract revisions
  offline, exit-coded like a judgement; a **judgement** is exit-coded
  (`check expect|probe|schema|face`, `doctor`, `health`, `alarms`,
  `telemetry`, `timing`, `desired`, `redundancy`, `arbitration`, `watchdog`).
  **Flag vocabulary**: `--for` is every passive window (f64 seconds),
  `--timeout` is reply-wait only, `--duration` bounds generated output (`gen`
  alone), `--watch` is a bare bool with `--every` as the one period,
  `--count` is a stop bound (`--at-least` asserts, `--calls` sizes a bench,
  `--times` repeats a publish), `--from` names an input source, `--i-know` is
  one guard per verb, `--explicit` is a bare bool opting a raw observer's
  default scope into the explicit kinds, never a default (#924). **Exit
  contract**, written once in `zenctl/src/exit.rs`
  and cited by every verb: 0 asked-and-clean, 1 asked-and-a-finding, 2 no
  verdict — which covers clap's
  usage errors, everything else this tool refuses of your input
  (`exit::Unaskable`), silence under fan-out, and any pre-run failure of a
  verdict verb (`exit::asked`). Verdicts exit through
  `zenkey_fleet::judgement_exit_code` over observer §1's `Judgement`, never
  a hand-rolled match. `zenctl/CHANGELOG.md` carries the old→new table.
  A sample read structurally (`cmd/sample.rs`, decode not asked) on a
  heartbeat's key or an owner heartbeat's that is no heartbeat is shown
  undecodable, `form`, never sniffed (core 0.109 §7.5,
  `zenkey_fleet::model::inband::no_heartbeat`).
  Core 0.110's conditional read (#986's J1): no flag was added. `get
  <key> --body @FILE` already makes one, since zenoh sends a query's
  payload under `zenoh/bytes` unless told otherwise (`GetOpts::payload`
  sets no Encoding), and an owner whose member is unchanged answers the
  bytes sent. Since observer 0.36 §4.1 (F-572), `cmd/get.rs` reads the
  body itself (`carried`: a held stamp, on one concrete key), and the
  reply on that key that is the same held stamp (`unchanged`) is shown as
  the owner's answer, `unchanged: …; the member's last mutation is run R,
  seq S`, its row `"unchanged": {run, seq}` with no `value`, `verdict`
  or `decode_error`; `--raw` and `--hex` show its bytes, and any other
  held stamp stays undecodable as `held`, never a page cut short
  (`a_held_stamp_that_is_the_body_given_is_shown_unchanged`, and
  `live_zk2.rs`'s
  `get_with_a_held_stamp_as_its_body_is_answered_by_the_held_stamp`).
  A `get --held RUN:SEQ` that writes the stamp is not built.
  A heartbeat's ahead time (#986's Q0, core 0.113 §7.5, `freshness.v2`
  0.12 §5): zenctl shows it through the fleet's lens and nowhere else.
  `echo`, `get`, `watch`, `record` and `timeline` over a heartbeat's key or
  a class key print `"time":"ahead"` in JSON, where the unknown time is
  `null`, and `time ahead` in an owner heartbeat's table line, never
  `time unknown` and never an instant. `tests/cmd/owner-heartbeat.trycmd`
  reads the capture's fifth row, an owner heartbeat written under the
  guard (edited from real output). `health`'s clock question under
  health.v1 reads the ahead time as `heartbeat_held`: its answers did not
  move. Under health.v2 (#986's Q2) the last read heartbeat answers it:
  ahead yes, `ahead`.
  `health` reads health.v2 beside health.v1 (#986's Q2, text 0.2), each
  service by the major its descriptor lists, health.v2 where it lists both;
  across a face by `--iface health.v1|health.v2` (requires
  `--across-face`, default health.v2, #1335). Its words are read by the tables of
  the revisions an owner's descriptor names: `--contracts` first (an
  authoring file, a directory, a `.history` root), else retrieved by
  fingerprint; across a face, `--contracts` alone, whose one revision of
  the face's major is also the owner's, its horizon the status's (#1151;
  `config get --across-face` reads a held `config.v1` so). `live_zk2.rs`'s
  `short_copy` writes a test's copy (`freshness.ttl_s = 6`) with its
  schemas under the bus's home: health's §8 (`HealthOn`) and config's
  §14 run on it, the standard's §8 in the slow tier. A row names its
  `profile`; a v2 status, check and fault carry `word` (`{number, read,
  name}`), `since_s`/`at_s` and a fault's `argument`, and the table shows
  a word as `name (n)`, `(#n)`, `(no word)` or `(a word no table names)`
  under a `read under health.v2` line. `tests/live_zk2.rs` runs
  `scenarios-v2.md` §6–§8 (`health_v2_s6_*`, `health_v2_s7_*` with a
  hand-made `lab/two` whose two snapshots are at two asofs, and
  `health_v2_s8_*`, three face runs at once, about 240 s) and
  `health_v2_reads_an_owner_under_a_catalog_by_its_epoch`; `render.rs`
  pins `health_v2_report`.

  The compact descriptor (#980 C5b, core 0.120 §3.3): `service list` and
  `service show` take `ContractArgs` (`--contracts`, `--catalog`) and read
  through `zk2::presence_through` with a `zenkey_fleet::Describing`
  (`cmd/service.rs`'s `describing`): a compact descriptor shows as the
  JSON form's members, `served`; one not read is `unread` (`reason`, the
  token first), the table's `descriptor: compact, not read — …`
  (`render/impls/zk2.rs`, the list's cell `descriptor not read`).
  `echo`'s lens (`LensFeed::open_through`), `redundancy` and `timing`
  (`spec.catalogs`) read through their `--catalog` too. `help-service.trycmd`
  re-blessed; `live_zk2.rs`'s
  `service_show_renders_a_compact_descriptor_through_the_catalog` over the
  runtime's `compact_owner`; a test owner's hand-written JSON descriptor
  states `application/json`.

  C5b2 (#980): `health`, `config` (`set_v2`'s pre-check included),
  `alarms`, `desired`, `telemetry` (`spec.catalogs`), `check conform`,
  `arbitration` (`spec.catalogs`), `why` (`run_why_through`) and the
  windowed verbs (`zk2::read_lens` takes the catalogs: `get`, `rate`,
  `field`, `snapshot`, `timeline`, `record`) read a compact descriptor
  through `--catalog`; `admin graph` takes `ContractArgs`
  (`help-admin.trycmd` re-blessed). `live_zk2.rs`'s
  `why_reads_a_compact_descriptor_through_the_catalog`.

  rc-023's part B (#975), on zenoh-modem's path: a first-hop device reads
  with `--catalog` alone, the standard revisions every tool's own
  (`zenkey_fleet::model::standard`, core §8.4). `zk2::describing` (moved
  from `cmd/service.rs`) is every verb's; `doctor` gains `--contracts`
  (its run's store seeded, `contract-unavailable` saying what it held;
  a compiled-in standard revision still asked of the holders for an owner
  `--face-policy` does not list),
  and `iface list` and `graph` gain `ContractArgs`, while `iface show`
  now reads through its `--catalog` (`help-doctor`, `help-iface`,
  `help-wire` re-blessed). `cache refresh` still reads none: it remembers
  addresses. `check conform --face-policy`: a device its device faces list
  is on a first hop (`zk2::devices_listed`, no refusal of a policy with
  none), so `contract-served` asks it no bundle (core §8.2, §8.4; the
  case's help in `check-conform.trycmd`). `check face`'s transport rows
  show `wait_before_close_ms` in ms, as the policy's key names it
  (`render/impls/acl.rs`'s `in_policy_units`, link.v2 §2.18), the JSON
  rows still in zenoh's units beside `path` (`check-face.trycmd`).
  `live_zk2.rs`'s `a_first_hop_owner_reads_with_the_catalog_alone`: a
  runtime owner on its first hop (`health.v1`, `meter.v1`), `unknown_revision`
  until a near-side holder serves `meter.v1` or `doctor --contracts` gives
  it, then `service show`, the doctor and `telemetry` with `--catalog`
  alone, and `check conform … health.v1` with and without a device policy.

  C3 (#980): `get state --last-known` reads through `--catalog`
  (`last_known_state_through`); `sample::attachment_display_at` and
  `attachment_json_at` (the keyed renderers, which replaced the unkeyed
  ones) show an archive's compact attachment by its fields (`get`'s raw and
  ndjson rows, `echo`'s lines, a namespaced key stripped first).
  `sample.rs`'s `an_archives_compact_attachment_renders_by_its_fields`.

- **`call --expires-ms`** (#1212, core 0.122 O8): the caller's own
  deadline, passed as `OperationCall::expiry`. It travels in the
  attachment's JSON form: the fleet's client is given no catalog, so it
  never writes the compact one. `iface show` prints `expires <ms>ms` on
  an expiring operation. `serve --refuse` does not take `expired`, the
  runtime's own code.

- **A late delivery across a face** (#1213; `link.v2` 0.33 §2.22,
  `freshness.v1` 0.7 §2.5). `acl gen` reads a face's `clocks_agree` and
  says so in the face's section, and its `face` row carries
  `clocks_agree: true`. Given `--face-policy` and `--face` of such a
  face, `watch` draws a late sample and a late heartbeat with a
  `<late: …>` line (`late: true` in the row) and its summary counts
  `late` and `read_untrusted`: its subscription is the runtime's
  `Consumer::across`. The raw observers judge no freshness and read no
  delivery's time. The reader's clock is this host's; zenctl has no flag
  that calls it unknown.

- **`revoked` in an enrollment** (core §11.2, #1283) is a list of CNs, planned
  as one subject, rule and policy named `revoked`; `--contracts` is still
  asked, and an enrollment may hold the list alone. `--check` tells a router
  whose file lacks a name (`subject_differs`).
- **`acl gen --into <router.json5>`** (#1276): the plan written into the
  router's own file (`zenkey_fleet::acl_into_json5`), judged by `check_acl`
  first and left alone where a difference would remain, then written beside
  it and renamed (`cmd::acl::replace_file`: its mode and owner kept, a link
  still a link). `--check --into` prints a unified diff (`similar`) and exits
  1; clap's group `compared` has `--check` take `--against` or `--into`. The
  table and the `idle` rows carry each `link.v2` face's idle day
  (`FacePlan::idle`). `tests/acl_into.rs` runs the binary on files.
- **A spawned `zenctl` and `COLUMNS`** (#1308): `render::term_width()` reads
  an exported `COLUMNS` before it looks at the terminal, and a table's rows
  are squeezed to it. A test that spawns the binary and reads a table keeps
  the shell's value out: `tests/cli.rs`'s `cases_in` pins it empty
  (`TestCases` removes no variable, and empty does not parse as a width),
  and `live_zk2.rs`'s `run_watched` removes it. Each has a test that runs
  its binary again with `COLUMNS=60` exported, on a table it first shows 60
  cells cut (`the_corpus_holds_where_columns_is_exported`,
  `a_table_is_whole_where_columns_is_exported`). `tests/live/harness.rs` and
  `tests/acl_into.rs` pass it on: no run of theirs asks for a table, and
  `auto` on a pipe is NDJSON. A run added there with `--format table`
  removes it first.
