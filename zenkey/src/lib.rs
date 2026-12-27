//! The zk2 runtime: the session half of zk2 (#610 onward).
//!
//! Everything that needs no session (keys, contracts, bundles, the
//! descriptor check, the error envelope) is `zenkey-model`'s, re-exported
//! here as [`model`]. This crate adds what a Zenoh session does with them,
//! rule by rule from the spec (`spec/core.md`):
//!
//! | Module | Spec |
//! |---|---|
//! | [`config`]: what a deployment configures | §1.5, §3.2 R1–R2, §8.1 (the tokenless set) |
//! | [`hostid`]: a system minted from the machine id, once per run | `hostid.v1` §2.3–§2.8, §2.13 |
//! | [`service`]: bring-up, the descriptor, tokens, epochs, members | §1.5, §3.3, §8.1–§8.2 |
//! | [`presence`]: reading tokens and descriptors | §8.1 |
//! | [`standard`]: the standard contracts embedded, every reader's own, so a first-hop owner's compact descriptor reads through the catalog alone | §3.3, §8.4; §10 |
//! | [`retrieval`]: fetching a contract bundle | §8.4 |
//! | [`writer`]: the contract's QoS and `Encoding` on every sample; events | §2.4–§2.6, §7.2 |
//! | [`budget`]: a new member refused at the bound, an occurrence beyond the rate (#741) | §2.7 |
//! | [`telemetry`]: a metric's writer refuses what `telemetry.v1` forbids, and writes the epoch: the instance's, or a member's | `telemetry.v1` §2.6–§2.9; §1.5, §8.1 |
//! | [`qos`]: the contract's QoS as zenoh spells it | §2.4 |
//! | [`consumer`]: data through a role's bindings | §3.2 R1–R7 |
//! | [`redeclare`]: across a face whose medium repairs no lost frame, a subscription silent for two horizons declared again, its transport up | §8.5, `link.v2` §2.21 |
//! | [`inband`]: a received sample read as §4.3 writes it: an envelope stripped, its in-band stamp what orders it; a sample with no envelope by its Zenoh timestamp | §4.2–§4.3, §7.5 |
//! | [`operation`]: serving calls; [`client`]: calling them, one address or a fleet; [`ownership`]: the split-brain diagnosis | §5.1 O1–O7, §5.2, §6 |
//! | [`call`]: what a handler receives and a caller gets back, without a session | §5.1 O3, O5–O7, §5.2 |
//! | [`shm`]: the memlock limit SHM falls back under | §7.4 |
//! | [`state`]: stamped mutations, tombstones, clocks, the owner-only GET | §4.1–§4.3, S1–S4, S6–S7 |
//! | [`heartbeat`]: `freshness.v2`'s owner, its standard contract embedded: a heartbeat per covered interface, after the tokens, each member's bit; no re-puts | `freshness.v2` §2.4, §2.10; §4.3, §7.5, §8.2 |
//! | [`health`]: `health.v2`'s owner, its standard contract embedded: the status, checks and faults, packed records, words by table, one `clock_ahead` per hold, and [`health::v2::Reader`]. `health.v1`'s too, for an owner that asks for it | `health.v1` §2.2–§2.6, §2.10; `health.v2` §2.2–§2.6, §2.10, §2.11; §4.3, §8.2 |
//! | [`alarms`]: the owner of either major, its standard contract embedded: the acts, confirmations every 450 s, the bound, adoption at a restart. `alarms.v2`'s, the default, in [`alarms::v2`]: a packed record on a slot, adopted from the owner's record, and [`alarms::v2::Reader`]; `alarms.v1`'s, keyed by the recipe, adopted from the record or an archive | `alarms.v1` §2.1–§2.9; `alarms.v2` §2.1–§2.15; §2.7, §4.3, §4.4 |
//! | [`config_v1`]: `config.v1`'s owner, its standard contract embedded: the five operations over a device, the view and the status, the change events, the deadline timer, the persisted layer, desired state | `config.v1` §2.1–§2.19; §2.6–§2.7, §5, §8.2 |
//! | [`config_v2`]: `config.v2`'s owner over the service's config contract: the record put as the model stamps it, the operations in the value and error forms, tokens from the minter's runs; and [`config_v2::Client`], which calls the operations and reads the record | `config.v2` §2.1–§2.18; §4.3, §5.1, §5.2, §8.2 |
//! | [`reader`]: what the profiles' readers share: a collection read kept page by page | §4.2, S4; §8.1, §8.4, §8.5 |
//! | [`desired`]: `desired.v1`'s author and target: documents put only on a change and again at a restart from the author's record; the target's subscription, seeds, last-known read, acts on the application's handler and report; `config.v1` as a target. `desired.v2`'s beside it, by the author's revision: a version the put's in-band stamp, each re-read conditional, the watch on the author's heartbeat, the packed report | `desired.v1` §2.2–§2.16; `desired.v2` §2.4–§2.11, §2.18; §4.2, §4.4, §8.1 |
//! | [`redundancy`]: `redundancy.v1`'s candidate: the claim, the reads on a session of their own, the watch, the acts of an [`zenkey_model::redundancy::Elector`]: a governed interface's resources declared only while it serves, its writes refused while it stands by | `redundancy.v1` §2.2–§2.14; §6, §8.1–§8.2 |
//! | [`archive`]: last-known state, recorded and aligned; the explicit read | §4.4, S5–S6 |
//! | [`codec`]: a Rust type and how it is carried; [`typed`]: the handles generated code is written against (#611) | §7.2 |
//! | [`packed`]: what a generated packed type is written against, its record sealed with its layout's tag and admitted by it (#979) | §7.5, §7.6 |
//!
//! **Zenoh stays reachable.** The runtime never owns the session: a
//! service holds a clone, every key is available as a key expression, and
//! raw resources are plain zenoh publishers and queryables declared with the
//! contract's QoS. The typed layers (streams #619, state #620, operations
//! #621, codegen #611) are built on these.
//!
//! **The `zenoh` feature** (default) is everything that holds a session.
//! Without it, this crate is the model, [`config`], [`Implementation`],
//! [`call`], [`codec`] and [`packed`]: what a contract crate generated by `zenkey-build`
//! needs for its types and its `Handlers`/`Api` traits, with no zenoh
//! dependency beyond `zenoh-keyexpr` (#611). **The `hostid` feature**, which
//! `zenoh` turns on, is `hostid.v1`'s runtime: it reads the host and holds no
//! session, so a tool can mint without one (#719).
//!
//! **The profiles' readers** (#1270): a program that reads or changes what
//! others own needs this crate alone. [`alarms::v2::Reader`] says which
//! alarms of the services it names fire, and [`health::v2::Reader`] whether
//! they are healthy and why, both in the words of each service's own
//! contract, retrieved by the fingerprint its descriptor names;
//! [`config_v2::Client`] sets, confirms and reads a configuration by the
//! contract in hand. Each takes `across(far)`, as
//! [`consumer::Consumer`] and [`Client`] do. They answer one question at a time: a tool that follows
//! every change keeps its own book over the model's judges, as the fleet
//! engine does.
//!
//! **The profiles' owner halves** (`spec/profiles/`): `hostid.v1` is
//! [`hostid`]; `freshness.v1` is the [`state`] writers' refresher (#720);
//! `freshness.v2` is [`heartbeat`] (#978): a service implementing a
//! contract that uses it implements the profile's standard contract beside
//! it, sends one heartbeat per covered interface from its tokens on, and
//! re-puts nothing, each [`state::StateWriter::set_vouched`] its member's
//! bit;
//! `health.v2` is [`health`], through [`ServiceBuilder::health`] (#986): the
//! status never better than its worst check, put before the tokens and
//! confirmed every 30 s, checks on change, faults, and `clock_ahead` once a
//! hold of the clock guard, and `health.v1` through
//! [`ServiceBuilder::health_v1`] (#721), one major per instance;
//! `config.v1` is [`config_v1`], through
//! [`ServiceBuilder::config_v1`] (#768): `zenkey_model::config`'s owner
//! wrapped over the application's device, its acts, timer, persisted layer
//! and puts. The module is `config_v1`, the profile's id as a path, because
//! [`config`] is the deployment's configuration; `config.v2` is
//! [`config_v2`], through [`ServiceBuilder::config_v2`] (#985 G2), over the
//! service's own config contract; `alarms.v1` is [`alarms`],
//! through [`ServiceBuilder::alarms_v1`] (#800): each act keyed by
//! `zenkey_model::alarms`'s recipe and put whole, each firing alarm
//! confirmed every 450 s until the owner stops evaluating it, a raise past
//! the bound refused, and a restart's adoption from the application's
//! record, else an archive on its own side, before anything is alive, and
//! `alarms.v2`, the default, [`alarms::v2`], through
//! [`ServiceBuilder::alarms`] (#984), one major per instance: each alarm one
//! packed record on a slot, by the service's table of rules or by words,
//! adopted by slot;
//! `telemetry.v1` is [`telemetry`] (#819): every writer of a metric resource
//! checks each sample against its declaration, refuses a counter or
//! histogram that goes down within its epoch, and writes the epoch a reader
//! reads (the instance id, or a member's epoch) where the application left
//! it out; `desired.v1` is [`desired`] (#840): an author's documents,
//! put on a content change only and again from its record at a restart,
//! through [`ServiceBuilder::desired_author`], and a target's role,
//! subscribed, seeded at start and whenever its author appears, read from
//! an archive with its author absent, and acted on once per version through
//! the application's handler, through [`ServiceBuilder::desired_target`]
//! (`config.v1`'s owner through [`ServiceBuilder::desired_config`]); an
//! author or a role whose author's contract lists `desired.v2` speaks that
//! major through the same three calls (#986);
//! `redundancy.v1` is [`redundancy`] (#841): through
//! [`ServiceBuilder::redundancy`], every governed interface the service
//! implements is claimed at its start (its descriptor marking it standby,
//! the instance token), followed on a watch session, read on a reader of
//! its own, and elected by `zenkey_model::redundancy`'s `Elector`; each of
//! its resources is declared only while the instance serves it, a write
//! while it stands by is refused, a takeover runs core §8.2's steps and a
//! step-down their reverse, and `external` serves only with the
//! application's lock; `timing.v1` is [`timing`] (#908): a consumer's
//! subscription to a timed stream carries each arrival's instant and stamp
//! in its [`consumer::Delivery`], judges each provider's members' deadline
//! with `zenkey_model::timing`'s tracker, on a one-shot timer, its owners'
//! presence followed on a watch session handed in, and discards a sample
//! that arrives expired on the binding's stated clock bound; a writer of a
//! stream declaring a lifespan stamps each put from the service's clock;
//! `arbitration.v1` is [`arbitration`] (#909): a role whose contract
//! declares `arbitration.policy` is refused at
//! [`ServiceBuilder::start`] when its declaration is invalid, and
//! [`consumer::Consumer::arbitrate`] follows one provider at a time, in
//! the binding's order, by `zenkey_model::arbitration`'s `Arbiter`: only
//! the active provider's arrivals delivered, each switch told, the
//! dead-man at start, withdrawals heard on a watch session and held back
//! across its moves; frames (core §7.7, #981) are [`frame`]: a frame
//! resource's records gathered into frames by a [`frame::FrameWriter`],
//! each put under its record 0's seq, a plain writer of one refused.

#[cfg(feature = "zenoh")]
pub mod alarms;
#[cfg(feature = "zenoh")]
pub mod answer;
#[cfg(feature = "zenoh")]
pub mod arbitration;
#[cfg(feature = "zenoh")]
pub mod archive;
pub mod budget;
pub mod call;
#[cfg(feature = "zenoh")]
pub mod client;
#[cfg(feature = "zenoh")]
mod clock;
pub mod codec;
pub mod config;
#[cfg(feature = "zenoh")]
pub mod config_v1;
#[cfg(feature = "zenoh")]
pub mod config_v2;
#[cfg(feature = "zenoh")]
pub mod consumer;
#[cfg(feature = "zenoh")]
mod descriptor;
#[cfg(feature = "zenoh")]
pub mod desired;
pub mod error;
#[cfg(feature = "zenoh")]
pub mod follow;
#[cfg(feature = "zenoh")]
pub mod frame;
#[cfg(feature = "zenoh")]
mod gate;
#[cfg(feature = "zenoh")]
pub mod health;
#[cfg(feature = "zenoh")]
pub mod heartbeat;
#[cfg(feature = "hostid")]
pub mod hostid;
pub mod implementation;
#[cfg(feature = "zenoh")]
pub mod inband;
#[cfg(feature = "zenoh")]
pub mod operation;
#[cfg(feature = "zenoh")]
pub mod ownership;
#[cfg(feature = "zenoh")]
pub mod pace;
pub mod packed;
#[cfg(feature = "zenoh")]
pub mod presence;
#[cfg(feature = "zenoh")]
pub mod qos;
#[cfg(feature = "zenoh")]
pub mod reader;
#[cfg(feature = "zenoh")]
pub mod redeclare;
#[cfg(feature = "zenoh")]
pub mod redundancy;
#[cfg(feature = "zenoh")]
pub mod retrieval;
#[cfg(feature = "zenoh")]
pub mod run;
#[cfg(feature = "zenoh")]
pub mod service;
#[cfg(feature = "zenoh")]
pub mod shm;
#[cfg(feature = "zenoh")]
pub mod standard;
#[cfg(feature = "zenoh")]
pub mod state;
pub mod telemetry;
#[cfg(feature = "zenoh")]
pub mod timing;
#[cfg(feature = "zenoh")]
pub mod typed;
#[cfg(feature = "zenoh")]
mod wait;
#[cfg(feature = "zenoh")]
pub mod writer;

/// The prost the [`codec::Protobuf`] codec is built on: generated message
/// types derive through it, so their `prost` is always this one.
pub use prost;
/// The well-known protobuf types, for generated code (`google.protobuf.*`).
pub use prost_types;
pub use zenkey_model as model;
/// The zenoh this runtime is built on: zenoh stays reachable, and generated
/// code names its session through it.
#[cfg(feature = "zenoh")]
pub use zenoh;

pub use call::{CallInfo, CallMetadata, OpError, Sink};
#[cfg(feature = "zenoh")]
pub use client::{Arrival, Client, Fleet, Outcome, Present, ReplyKind};
pub use config::{Address, Binding, ServiceConfig};
pub use error::{Error, Result};
#[cfg(feature = "hostid")]
pub use hostid::{HostIdError, HostIdMinter, HostIdSource, Minted};
pub use implementation::Implementation;
#[cfg(feature = "zenoh")]
pub use operation::Call;
#[cfg(feature = "zenoh")]
pub use service::{Service, ServiceBuilder};
