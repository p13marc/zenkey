# zenkey-model

The session-free half of [zk2](https://git.marcpardo.eu/marcpardo/zenkey),
typed interface contracts over [Zenoh](https://zenoh.io): everything about
keys and contracts that can be decided from files, with no Zenoh session.
Build scripts, CI tools, the [`zenkey`](https://crates.io/crates/zenkey)
runtime and the conformance runners stand on it.

- **Keys** (`grammar`, `template`, `slug`): the `zk2/` grammar as typed
  values over `zenoh_keyexpr::OwnedKeyExpr`, resource templates with
  most-literal-first precedence, and injective slugging.
- **Contracts** (`authoring`, `contract`, `diag`): the TOML authoring
  format, with defaults expanded, types resolved (protobuf
  through `protox`, JSON Schema, packed types, raw media types), and every
  lint reported with a stable code.
- **Identity** (`canonical`, `bundle`, `history`, `compat`): the canonical
  JSON form, its fingerprint, the bundle container verified Merkle-style,
  the append-only `.history` of published revisions, and the
  compatibility classifier between two revisions.
- **The rest of the spec that needs no session:** a late joiner's merge,
  the zk2c envelope, and the session-free half of each profile.

## Starting

An application rarely depends on this crate directly: it writes a
contract, generates its typed module with
[`zenkey-build`](https://crates.io/crates/zenkey-build) in `build.rs`,
and brings a service up with `zenkey::ServiceBuilder::new`
([`zenkey`'s README](https://crates.io/crates/zenkey) has the example).
This crate is what both stand on, re-exported as `zenkey::model`.

Its `zk2` binary is the contract CI:

```bash
cargo install zenkey-model
zk2 contract lint contracts/thruster.v1.toml
zk2 contract fingerprint contracts/thruster.v1.toml
zk2 contract compat --history contracts/.history contracts/thruster.v1.toml
zk2 contract bundle contracts/thruster.v1.toml --history contracts/.history
```

## Changes since 0.32

- **Breaking, the contract: a service's tables are the contract's own** (core
  0.137, authoring draft 7, [#1248](https://git.marcpardo.eu/marcpardo/zenkey/issues/1248)). `alarms.rules`, `health.reasons`,
  `health.details`, `health.codes` and `redundancy.election` move from
  `[defaults]` to `[annotations]`. One of them left on `[defaults]` or on a
  resource is E054, and so is a resource's key written in `[annotations]`.
  - The contract's fingerprint changes, and its canonical form states
    `zk2-contract/draft-2`. 0.32 refuses it by that tag, and this release
    reads no table from a 0.32 bundle: move its owners and readers together.
  - A contract that writes none of the five keeps its fingerprint.
- **Breaking, source, for the same** ([#1248](https://git.marcpardo.eu/marcpardo/zenkey/issues/1248)):
  - `contract::Contract` and `authoring::ContractFile` gain `annotations`.
  - The `declaration` functions of `alarms::v2`, `health::v2`, `redundancy`
    and `redundancy::v2` take the contract's value. `declaration_of`,
    `table_of` and `Tables::of` keep their signatures.
  - `Invalid::Disagrees` is `Invalid::Misplaced`.
  - `BundleError::Format` holds the tag and why it is refused, where it held
    the tag alone.
- **Breaking, a lint: a contract that lists `link.v2` packs what it exposes**
  ([#979](https://git.marcpardo.eu/marcpardo/zenkey/issues/979)). `link::lint_contract` is new. `zk2 contract lint` reports
  `packed_required`, and exits 1, for a JSON Schema, protobuf or raw resource
  or an `@stream` exposed `link`. Pack the type, or keep the resource on the
  host bus.
- **Breaking, source** ([#1332](https://git.marcpardo.eu/marcpardo/zenkey/issues/1332)):
  - `link::Local::limit` maps a key to a `link::Limit`, its `interval_s` and
    `keep_last`, where it mapped one to its interval.
  - `link::Rule` and `link::BlockRule` gain `keep_last`.
  - `link::Binding::Zm1_10_2R10` and `link::Code::KeepLastUnsupported` are new
    variants: an exhaustive match names them. `Binding::ALL` and
    `Binding::NAMES` are five long.
- **A limit on a deployment's own key may keep the last value** of its
  interval (link.v2 0.49, [#1332](https://git.marcpardo.eu/marcpardo/zenkey/issues/1332)). `Binding::keeps_last` says which zenoh
  has the option, and `check_keep_last` reads a router's rules against it.
- **Changed:** a policy that names `zm-1.10.2-r10` or a later release of the
  fork reads as `Binding::Zm1_10_2R10`, where it read as `Zm1_10_2R3`. Its
  link protocols and defaults are the same.
- **The spec texts read by the model** are core 0.137, freshness.v1 0.10,
  freshness.v2 0.20, health.v2 0.7, alarms.v1 0.16, alarms.v2 0.5,
  redundancy.v1 0.12, redundancy.v2 0.2, arbitration.v1 0.8 and link.v2 0.49.

## Changes since 0.31

- **Breaking, source:**
  - `link::Face::far` and `link::FacePlan::far` are a `link::Far`, one
    principal or several ([#1282](https://git.marcpardo.eu/marcpardo/zenkey/issues/1282)). It prints as the names, and `sole()`
    is the one of a face that has one.
  - **New public fields** of structs that are not `#[non_exhaustive]`, so a
    struct literal of one adds them: `link::Face::refuse_calls_out`
    ([#1273](https://git.marcpardo.eu/marcpardo/zenkey/issues/1273)) and `local` ([#1275](https://git.marcpardo.eu/marcpardo/zenkey/issues/1275)), `link::FacePlan::limits` ([#1275](https://git.marcpardo.eu/marcpardo/zenkey/issues/1275))
    and `idle` ([#1276](https://git.marcpardo.eu/marcpardo/zenkey/issues/1276)), `link::Res::rate` ([#1276](https://git.marcpardo.eu/marcpardo/zenkey/issues/1276)),
    `link::FarSide::link_protocols` ([#1265](https://git.marcpardo.eu/marcpardo/zenkey/issues/1265)), and
    `authoring::SchemasSection::standard` ([#1271](https://git.marcpardo.eu/marcpardo/zenkey/issues/1271)).
  - `freshness::Last::Forgotten` is a new variant ([#1267](https://git.marcpardo.eu/marcpardo/zenkey/issues/1267)): an exhaustive
    match names it.
- **A face's policy** (link.v2 0.43 to 0.48) also states the deployment's
  own keys, the calls refused before they leave, and several far
  principals. **Changed:** its `adv` deny is `**/@adv/**` ([#1268](https://git.marcpardo.eu/marcpardo/zenkey/issues/1268)), so a
  block an earlier release wrote needs regenerating.
- **`packed::Layout::fit`** and `frame::Layout::fit` replace what a record's
  bounds refuse and say what they replaced; `packed::coded_time` is a time,
  or none where the epoch has no code for it ([#1281](https://git.marcpardo.eu/marcpardo/zenkey/issues/1281)).
- **`standard`** embeds each published revision of the profiles' standard
  schemas, which `[schemas.standard]` names by its id (core 0.134,
  [#1271](https://git.marcpardo.eu/marcpardo/zenkey/issues/1271)). W109 warns of a listed copy that is none of them.
- **`freshness::Delivered`** holds the rule of what a delivery confirms once
  ([#1217](https://git.marcpardo.eu/marcpardo/zenkey/issues/1217)), with `View::arrived`, `View::unconfirmed` and
  `View::forget_deleted` ([#1267](https://git.marcpardo.eu/marcpardo/zenkey/issues/1267)).
- **`health::horizon_named`**, `soonest_horizon` and `status_horizon_of`: the
  horizon of the revision a service names, or none where it is not in hand
  ([#1316](https://git.marcpardo.eu/marcpardo/zenkey/issues/1316)).
- **The spec texts read by the model** are core 0.135, freshness.v1 0.9,
  freshness.v2 0.19, health.v1 0.12, health.v2 0.5, config.v1 0.16,
  config.v2 0.10 and link.v2 0.48.

## Changes since 0.30

- **Breaking, source:** two structs that are not `#[non_exhaustive]` gained
  a public field, so a struct literal of either no longer compiles.
  - `config::v2::Reply::note`, why a call was refused, for the owner's
    log and never sent ([#1277](https://git.marcpardo.eu/marcpardo/zenkey/issues/1277)).
  - `link::Parsed::profile`, the text a policy file asks to be read by,
    whether or not it was refused ([#1258](https://git.marcpardo.eu/marcpardo/zenkey/issues/1258)).
- **`config::Owner` acts on one clock and states another** ([#1278](https://git.marcpardo.eu/marcpardo/zenkey/issues/1278)).
  `set_wall_offset` gives it the wall clock's lead over the clock its
  windows count on, and `wall_offset`, `undo_due` and
  `config::Time::shifted` are new. **Changed:** `deadline()` and
  `apply_at()` return the instants the owner states. They are what they
  were while the lead is 0, its default.
- **A time the epoch has no code for is refused** ([#1277](https://git.marcpardo.eu/marcpardo/zenkey/issues/1277)):
  `config::Owner::coded_from`, `config::v2::coded` and
  `config::v2::Interface::internal` are new. A record that cannot be
  written is answered `internal`, where `v2::Owner` panicked.
- **No refusal of `config.v1` or `config.v2` repeats a value sent for a
  sensitive parameter** ([#1285](https://git.marcpardo.eu/marcpardo/zenkey/issues/1285)): the messages name the parameter
  and the kind it wants.
- **The flap lint reads no loss where the medium repairs** (link.v2 0.41
  §2.16, [#1259](https://git.marcpardo.eu/marcpardo/zenkey/issues/1259)): with `arq = true` it warns only at a `keep_alive`
  of 1.
- **The spec texts read by the model** are core 0.129, freshness.v2 0.17,
  health.v2 0.4, config.v1 0.15, config.v2 0.9 and link.v2 0.41.

## Changes since 0.29

- **A `south-region` face lists the far owners behind its router**
  (link.v2 0.40 §2.1, [#1230](https://git.marcpardo.eu/marcpardo/zenkey/issues/1230)). `owners`, a non-empty array
  of addresses, is read as `devices` is, at `owners`: `bad_value` with any
  other `attach`, `unknown_field` in a link.v1 policy. `Face::owners` and
  `Policy::far_owners` hold them, and every rule that reads a device reads
  them, but none of a first hop's.
  - **Breaking, source:** `Face` and the `AttachPlan::SouthRegion` variant
    gained a public `owners` field, and neither is `#[non_exhaustive]`. A
    struct literal of `Face` adds `owners`, empty for a face that lists
    none; a pattern on `AttachPlan::SouthRegion` adds `owners` or `..`.
- **The spec texts read by the model** are core 0.127 and link.v2 0.40:
  eleven places where two files disagreed or one was silent
  ([#1240](https://git.marcpardo.eu/marcpardo/zenkey/issues/1240)), and `zk` denied by its widest spelling (link.v2
  0.39 §2.6, [#1193](https://git.marcpardo.eu/marcpardo/zenkey/issues/1193)). No rule the model checks moved for the
  first; the second is `zenkey-fleet`'s plan.

## Changes since 0.28

- **E053, an annotation on a defaults table of a contract with no
  resource** (core 0.125 §9.2,
  [#1246](https://git.marcpardo.eu/marcpardo/zenkey/issues/1246)).
  A default is resolved onto resources, so `alarms.rules` or one of
  `health.v2`'s tables on `[defaults]` of such a contract was held
  nowhere. `contract::load` now refuses the file, and the message says
  what to add.
  - **Breaking:** a contract that loaded under 0.28 with such an
    annotation does not load. Its fingerprint, had it loaded, is the same.

## Changes since 0.27

- **`text`, a seventh packed field type** (core 0.124 §7.6,
  [#1236](https://git.marcpardo.eu/marcpardo/zenkey/issues/1236)):
  `{"type": "text", "max_bytes": N}`, N from 1 to 255. It is a length and
  then N bytes, so a record keeps one length whatever the text's.
  - `packed::FieldKind::Text { max_bytes }`. `Layout::read` and `write`
    carry it as a JSON string. A longer text is refused `range`, never
    shortened. A length past the bound, a bit set after the text or
    ill-formed UTF-8 is `code`.
  - Never in a frame's type (E047). A changed `max_bytes` is a breaking
    revision.
  - **Breaking:** `FieldKind` gains a variant, and `Field::code`, `value`
    and `check_code` refuse a text, which has no `u64` code. Walk a layout
    with `Field::put`, `take` and `skim`.
- **`config.v2` takes an enum, a fixed-point and a text parameter**
  (`config.v2` 0.7 and 0.8,
  [#1235](https://git.marcpardo.eu/marcpardo/zenkey/issues/1235), #1236).
  A value is spelt as core §7.6's JSON reading spells its field: an
  enum's name, a fixed-point value's shortest decimal, a text's string.
  - `config::v2::ParamKind` gains `Enum`, `Fixed` and `Text`.
  - **Breaking:** `ParamKind` is no longer `Copy` or `Hash`.
  - **Breaking:** the shared `config::Kind` gains `Enum` and `Fixed`, and
    `Kind::Text` becomes `Kind::Text { max_bytes }`. Write `Kind::text()`
    for `config.v1`'s any string, and `Kind::bounded_text(n)` for
    `config.v2`'s. None of the three reaches `config.v1`'s wire.
  - `config::Misfit` gains `NoCode` and `TooLong`.

## Changes since 0.26

- **A put with no time across a face** (`freshness.v2` 0.16 §2.5,
  `freshness.v1` 0.8 §2.5, [#1213](https://git.marcpardo.eu/marcpardo/zenkey/issues/1213)).
  - `freshness::View::put_unconfirmed` takes the value and the stamp of a
    put with no time, and no confirmation. The member's age runs on from
    its last confirmation. With none, it waits from its first such put.
  - `freshness::Last::Unconfirmed(age)` is that wait, and `judge` reads
    it after rules 1 to 3: `Unobservable`, `Reason::Unconfirmed`, while
    the age is ttl or less, and rule 4's stale after.
  - `Evidence::confirms_vouched` says whether a delivery read so confirms
    a member its heartbeat vouches for: neither `Late` nor `NoTime` does.
  - **Breaking:** `Last` and `Reason` each gain a variant, so a `match`
    over either without a wildcard arm needs one more.

- **A far router in three shapes, and a link router's trunk** (`link.v2`
  0.38 §2.5, §2.23). `link::Attach` gains `SouthRegions`, `NorthRegion`
  and `Router`, and `FacePolicy` gains `trunk`, a `Trunk` of link
  protocols. `AttachPlan::SouthRegion` carries `region` or `regions`,
  and `AttachPlan` gains `NorthRegion` and `Router`. A face's plan
  carries `trunk`, a `TrunkPlan`: the face's denies, each
  `link::reversed`. `link::narrowed` leaves the trunk's link protocols
  out. Three codes: `TrunkFaces`, `TrunkOnFace` and `TrunkUnderDeny`.
  - **Breaking:** `Attach`, `AttachPlan` and `Code` each gain variants,
    `AttachPlan::SouthRegion`'s `region` is an `Option`, and
    `FacePolicy` and `FacePlan` each gain a field.
- **A face that says nothing of the clocks is told** (`link.v2` 0.36
  §2.22, #1218). The plan warns `Code::ClocksUnstated`, at
  `clocks_agree`, of a link.v2 face that states no `clocks_agree` and
  whose `max_outage_s` is above the shortest horizon of what crosses it.
  `link::Face::clocks_stated` says whether the policy stated the member,
  `true` or `false`.
- **A face may refuse the calls that arrive across it** (`link.v2` 0.35
  §2.9). `link::Face::refuse_calls` is a `RefuseCalls`: `None`, `All`, or
  `Named` entries `<iface>/<path>`. The plan adds one deny, `calls`, the
  face's last: `query` on `ingress`, on `RefuseCalls::key_exprs()`. An
  entry that names no operation of a listed interface refuses the plan
  (`Code::CallUnknown`), and a named operation that allows fan-out is
  warned of (`Code::CallFansOut`). `link::call_names` says whether a path
  can be a key of an operation's template. `Res` gains `fans_out`.
  - `link.v2` 0.43 adds `link::Face::refuse_calls_out`, the same value for
    the calls that would leave over the face: one deny, `calls_out`,
    `query` on `egress`. Its entries read every interface the deployment
    gives, since the owner is on the far side.
- **`adv` by its widest spelling** (`link.v2` 0.43 §2.6): a link.v2 face's
  `adv` deny is `link::ADV_DENY_V2`, `**/@adv/**`. `link.v1`'s keeps
  `ADV_DENY`.
- **A face may have several far principals** (`link.v2` 0.46 §2.5).
  **Breaking:** `link::Face::far` and `link::FacePlan::far` are a
  `link::Far`, one name or several, each with the owners its entry lists.
  `Far::names`, `Far::holds` and `Far::sole` read it; it prints as the
  names, and serializes as a string where there is one. `Code::FarShared`
  warns of a principal no session over the face can be told by.
- **A face states the deployment's own keys** (`link.v2` 0.44 §2.24).
  `link::Face::local` is a `Local`: key expressions denied both ways, and
  concrete keys slowed toward the far side. The plan carries one deny,
  `local` (`link::LOCAL`), after `admin`, and `FacePlan::limits`, a
  downsampling item of its own. Neither is ever namespaced. A key that can
  be zk2's is `Code::LocalInZk2` (`link::may_be_zk2`), and
  `Deployment::namespace` is what the plan holds each against.
  - **Breaking, source:** `Face` gains `local`, `FacePlan` `limits` and
    `Deployment` `namespace`.
## Changes since 0.25

- **A late delivery across a face** (`link.v2` 0.33 §2.22,
  `freshness.v1` 0.7 §2.5, `freshness.v2` 0.15 §2.5, [#1213](https://git.marcpardo.eu/marcpardo/zenkey/issues/1213)).
  - `link`: a link.v2 face's `clocks_agree`, a boolean, `false` when
    absent, on `Face`, `FarSide` and `FacePlan`. `FarSide::refuses_late`
    says whether a reader across the face reads a delivery's time. A
    plan's JSON holds the member only when it is true.
  - `freshness::evidence(word, horizon, time_ms, clock, tolerance_ms)`
    reads one delivery's own time: `Evidence::Late` when it is behind
    the reader's clock by more than the horizon plus the tolerance, and
    five readings that confirm at arrival (`NoWord`, `NoHorizon`,
    `NoTime`, `ClockUntrusted`, `InTime`). The clock is a
    `deadline::Clock`.
  - `freshness::Across` is a reader across such a face at one
    heartbeat's arrival. `View::apply_across`, `View::apply_group_across`
    and `Views::apply_owner_across` take one, and read a collection the
    heartbeat is late for as `SectionRead::Late`. `apply`, `apply_group`
    and `apply_owner` read as before.
  - `View::put_late` takes a late put's value and no confirmation, and
    `View::last_confirmation` is where a member's age runs from.
    `Last::Late` is a member only late deliveries showed: `judge` reads
    it stale.
  - **Breaking:** `freshness::Last` and `freshness::SectionRead` each
    have a new variant, `Late`. A `Face`, `FarSide` or `FacePlan` struct
    literal needs `clocks_agree`.
  - **Wire:** no byte moved. A policy without the key plans as before.

- **A call's deadline** (core 0.122 §5.1, O8, [#1212](https://git.marcpardo.eu/marcpardo/zenkey/issues/1212)). The new
  module `deadline` reads and writes a request's attachment in its two
  forms, states a caller's deadline and judges one for an owner:
  `deadline::{read, write, compact, state, passed, judge}`.
  - `contract::Operation::expires_ms` and `authoring::ResourceSpec::expires_ms`:
    an expiring operation's bound, 1 to `contract::EXPIRES_MS_MAX`, E052
    outside it. The canonical form holds the member only when it is
    declared, so no other contract's fingerprint moves.
  - `compat` classes `expires_ms` added or removed as breaking
    (`expiry_added`, `expiry_removed`), and changed as review
    (`expiry_changed`).
  - `envelope::Code::Expired`, the ninth code, number 8. The error byte's
    bit 0 is the code's high bit, so `expired` is `0x01`.
  - **Breaking:** `envelope::Code` has a ninth variant, and `Code::ALL` and
    `envelope::CODES` nine entries. `wire::Refusal::Extension` is gone: an
    error byte whose bit 0 is 1 reads as a code from 8 to 15, and one
    from 9 up is refused `wire::Refusal::Code`. An `Operation` or a
    `ResourceSpec` struct literal needs `expires_ms`.
  - **Wire:** a reader built on 0.25 refuses `expired` as `extension`,
    and so reads that reply as the transport's. No other byte moved.

## Changes since 0.24

- **A face policy keeps the binding's name as it spells it**
  ([#1204](https://git.marcpardo.eu/marcpardo/zenkey/issues/1204)).
  `link::FacePolicy::binding_name` is `zm-1.10.2-r2` for a policy naming
  it, beside a `binding` that reads it as `Binding::Zm1_10_2R1`, so what a
  plan writes for a reader names the release the policy names.
  - **Breaking:** a `FacePolicy` struct literal needs `binding_name`, and
    two policies that differ only in the release they name are no longer
    equal (`==`), where 0.24 found them so.

## Changes since 0.23

- **A later release of the fork names the fork's binding** (`link.v2`
  0.31 §2.4, [#1191](https://git.marcpardo.eu/marcpardo/zenkey/issues/1191)). `link::Binding::parse` takes
  `zm-1.10.2-r<n>`, `n` a decimal from 1 with no leading zero, as
  `Binding::Zm1_10_2R1`: its link protocols and its defaults. A plan
  names the binding `zm-1.10.2-r1`. zenoh-modem ships on `zm-1.10.2-r2`.
- **A face the near router opens may name a user under `allow`**
  (`link.v2` 0.32 §2.5). Under `deny` it is refused, as before
  (`near_opens_user`). Under `allow` the plan is drawn, with the warning
  `near_opens_unauthenticated` at `opens`: `usrpwd` authenticates only the
  end that opens, so nothing authenticates the far principal, and its
  subject is selected by the face's link protocols alone. A link whose far
  end cannot open (an SBD remote dials the ground) is planned this way.
  - **Breaking:** `link::Code` gains `NearOpensUnauthenticated`, so a
    `match` over it without a wildcard arm needs one more. `link::Deployment`
    gains `default_allow: bool` (the deployment's posture, false by
    default), so a struct literal without `..Default::default()` needs it.

## Changes since 0.22

- **The wire breaks 0.22's: a 0.22 reader does not read a 0.23 owner's
  descriptor.** Move a deployment's readers first, then its owners: a
  0.23 reader reads a 0.22 owner's descriptor, which states minor 0.
  - `descriptor::InterfaceEntry::minor` is an `Option<u64>` (core 0.107,
    [#1127](https://git.marcpardo.eu/marcpardo/zenkey/issues/1127)). An
    entry states the minor of the revision it names, and none where its
    owner holds only the bundle, as generated code and the standard
    profiles do. 0.22 requires the member, and refuses the whole
    descriptor ("missing field `minor`").
  - The compact form (core 0.120,
    [#980](https://git.marcpardo.eu/marcpardo/zenkey/issues/980)'s C5):
    `descriptor::compact` encodes and decodes it through a catalog and
    the revisions it names, and `descriptor::Form` tells the two forms
    apart by their `Encoding`. An owner on a first hop given a catalog
    writes it. 0.22 reads none.
  - A heartbeat's time may be the ahead time (core 0.113): the owner's
    clock guard holds (`heartbeat::Time::Ahead`,
    `health::ClockReason::Ahead`). A reader before 0.113 refuses it.
  - `freshness.v2` 0.8 to 0.14: the owner heartbeat, one put per class of
    exposure with a group per interface
    ([#1110](https://git.marcpardo.eu/marcpardo/zenkey/issues/1110);
    `heartbeat::Collection::class`, `freshness::SectionRead::OtherClass`),
    and the standard contract's revision 1.1.
  - A conditional read (core 0.110,
    [#986](https://git.marcpardo.eu/marcpardo/zenkey/issues/986)'s J1):
    an unchanged member is answered by its held stamp alone
    (`wire::SampleKind::Get`, `wire::Refusal::{Held, HeldTag}`;
    `SampleKind::ALL` has six entries).
- **Four profiles' second majors,** session-free: `health::v2`,
  `alarms::v2`, `desired::v2` and `redundancy::v2`, each its text's.
- **`link.v2` 0.14 to 0.30, `link.v1` 0.19 to 0.22:**
  - subjects by user name, the far end opening the face
    ([#1107](https://git.marcpardo.eu/marcpardo/zenkey/issues/1107);
    `Face::opens`, `Deployment::users`, `Code::NearOpensUser`);
  - the owner heartbeat in the plans
    ([#1145](https://git.marcpardo.eu/marcpardo/zenkey/issues/1145);
    `Deployment::owner_heartbeats`, `Code::OwnerHeartbeatDenied`);
  - zenoh 1.10.2 ([#1165](https://git.marcpardo.eu/marcpardo/zenkey/issues/1165);
    `Binding::Zenoh1_10_2`, and `Binding: FromStr`);
  - a frame weighed with what zenoh writes beside it
    ([#1136](https://git.marcpardo.eu/marcpardo/zenkey/issues/1136);
    `Res::{priority_data, express}`), and `Res::cardinality`.
- **One lint more: E051** refuses a contract that declares a packed type
  at layout tag 0, a profile-derived type aside
  ([#1152](https://git.marcpardo.eu/marcpardo/zenkey/issues/1152)). The
  authoring format and the canonical form did not move: a contract that
  lints under 0.22 lints under 0.23, at the same fingerprint, unless
  E051 refuses it.
- **Grown, so a `match` over them or a literal of them needs the new
  members:** `desired::Finding::{Escape, RunFields}`,
  `desired::Invalid::HorizonV1`, `redundancy::Invalid::{Majors,
  ExplicitStream}`, eight `alarms::Reason`s (`Rebound`, `Snapshot`,
  `SnapshotIncomplete`, `SnapshotRun`, `Table`, `NoWords`, `NoRecord`,
  `Unreadable`), `arbitration::Event::Read`'s `asked` and
  `redundancy::Holding::Read`'s fourth field. `link::Code`'s
  discriminants moved, which only an `as` cast sees.
- **Moved:** `desired::Ended<R = Refusal>` takes the refusal's type
  ([#1153](https://git.marcpardo.eu/marcpardo/zenkey/issues/1153)), and
  `desired::{in_force, last_known, refused}` take one more type
  parameter with it. `arbitration::Incumbents` is `redundancy::Fence`
  ([#987](https://git.marcpardo.eu/marcpardo/zenkey/issues/987)'s N1).
- **The repair key** (core 0.121 §8.5, [#1185](https://git.marcpardo.eu/marcpardo/zenkey/issues/1185)): `link::repair_key` and `REPAIRS`, read against `conformance/repair/keys.json`.

## What 0.33 does not promise

zk2c, the bandwidth-first wire (epic [#975](https://git.marcpardo.eu/marcpardo/zenkey/issues/975)), is built, and its epic is
open. No part of the wire is declared stable yet. These may still change,
and a 0.34 may break them:

- **The texts no second implementation has read cold** ([#1337](https://git.marcpardo.eu/marcpardo/zenkey/issues/1337)). zk2py
  last read them on 2026-11-28, at core 0.119, observer 0.38, link.v2 0.29
  and freshness.v2 0.14. What they say since is the reference's reading
  alone, and a round may amend it: the compact descriptor and the archive's
  compact attachment, the repair subscription, a packed text, a contract's
  own annotations, and link.v2's later rules.
- **The authoring format** and the canonical form a fingerprint is taken
  over. A contract that lints under 0.33 may need editing under 0.34,
  and its fingerprint may change.

A 0.33.x patch release changes none of them. The rules are the spec's
([`spec/core.md`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/spec/core.md),
its version in its header), and a release implements the spec as it
stood when it was cut.

**Zenoh's unstable API:** none. The only zenoh crate this one depends on
is `zenoh-keyexpr`.

## Documentation

- [`docs/zk2/`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/docs/zk2/README.md):
  the design record (`architecture.md`, r4).
- [`examples/zk2/README.md`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/examples/zk2/README.md):
  the authoring format.
- [`spec/`](https://git.marcpardo.eu/marcpardo/zenkey/src/branch/main/spec/README.md):
  the rules. `spec/contract.schema.json` and the `spec/conformance/`
  fixtures come from this crate.
- Issues: [git.marcpardo.eu/marcpardo/zenkey](https://git.marcpardo.eu/marcpardo/zenkey/issues).
  The GitHub repository is a mirror.

MIT.
