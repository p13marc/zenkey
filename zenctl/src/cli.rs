//! The clap tree: the derive structs and nothing else that can be helped.
//!
//! Split out of `main.rs` when the crate grew a library (#198/#201). Two
//! reasons, and neither is tidiness:
//!
//! * a `tests/` corpus can only assert that every leaf verb is covered if it
//!   can *walk* the tree, which means the tree has to be importable;
//! * `docs/redesign-2026-07.md` names this file, and #209 names the directory
//!   it becomes (`cli/`, one module per family, with the bus arguments in
//!   `cli/bus.rs`). This is the first step of that, taken now because the
//!   renderer rewrite has to move every call site anyway.
//!
//! ## The shape of the tree (#307)
//!
//! Three kinds of thing, and the depth says which:
//!
//! * a **noun** is something declared, alive or persisted, and gets a family
//!   with verbs under it — `service`, `iface`, `schema`, `namespace`,
//!   `storage`, `acl`, `admin`, `key`, `bench`, `catalog`;
//! * a **wire verb** is an act or an observation on live traffic, and hangs
//!   off the root — `get`, `call`, `watch`, `echo`, `pub`, `rate`, `field`,
//!   `record`, `replay`, `timeline`, `snapshot`, `graph`, `compat`, `serve`,
//!   `gen`, `scout`;
//! * a **judgement** is exit-coded under the one contract in [`crate::exit`],
//!   and the exit-coded assertions live together under `check`.
//!
//! That is what moved `echo`/`pub` out of `topic` (they are not
//! things a registry declares), collapsed `topic hz` and `topic bw` into
//! `rate --bytes`, turned the `schema` noun/verb hybrid into `schema show`,
//! and gathered `expect`/`probe`/`schema check` under `check`. No aliases
//! and no shims: the old spellings are gone, and `zenctl/CHANGELOG.md`
//! carries the table.
//!
//! ## v1 left at FJ9 (#612)
//!
//! v1's registry (`--registry`, its introspection, the slice cache),
//! its composed selectors (`--origin`/`--class`/`--producer`), its judges
//! (`why`, `check cutover|conform|retired`) and the profile-backed nouns
//! (`config`, `blob`, `export`) are gone from `main`; the `v1` branch keeps
//! them. Every verb left takes `SessionArgs` (a connection, no namespace)
//! or `NamespaceArgs` (a deployment namespace and a connection).
//!
//! ## zk2's nouns (#612, FJ4)
//!
//! `service list|show`, `iface list|show`, `schema show`, `graph` and a live
//! `compat` are **resolved** verbs: they read zk2's base-relative keys
//! through a session opened *in* the deployment's namespace
//! (`NamespaceArgs`: `--namespace`, with `--base` as its alias and the
//! context file's `base` as its rung), which ends v1's "explorers are
//! never namespaced" for zk2 (decided 2026-10-08). `namespace list` is the
//! raw half: it looks across namespaces, so its session (`SessionArgs`)
//! takes none. They replaced v1's `topic`, `node`, `base`, `interface` and
//! `registry`, and v1's `service list|info` and `schema show <producer>`.
//!
//! ## zk2's acts and reads (#612, FJ5)
//!
//! `call`, `get state` and `watch` are resolved too: each aims at an
//! address (or a pattern), one interface revision and one resource, and
//! goes through the runtime's `Client`/`Fleet` and `Consumer`. `call`
//! replaced v1's `service call`. `get` keeps two forms that cannot be
//! confused: `get <SELECTOR>` is raw (a wire selector, un-namespaced, any
//! bus), and `get state <ADDRESS> <IFACE> <STATE>` is resolved (the
//! owner's current state, or `--last-known <ARCHIVE>`'s). `pub` refuses a
//! zk2 service's own key (P3) and `retire` is gone; `replay --namespace`
//! publishes through a session in the deployment namespace.
//!
//! ## The flag vocabulary (#307)
//!
//! One spelling per concept, and every duration is `f64` seconds:
//!
//! * `--for <SECS>` — **every** passive observation window (it replaced
//!   `--window`, `--within`, `--duration`-as-a-window and `--listen-for`);
//! * `--timeout <SECS>` — reply-wait, and nothing else;
//! * `--duration <SECS>` — bounds **generated output**, so only `gen` has it;
//! * `--watch` is a bare bool and `--every <SECS>` is the one period;
//! * `--count <N>` is a stop bound, and only that — `expect` asserts with
//!   `--at-least`, `bench` issues `--calls`, `pub` repeats `--times`;
//! * `--from` names an input *source*, never an origin;
//! * `--i-know` is one guard per verb, and a verb with two guards spells the
//!   second one out (`gen --wide`).
//!
//! Everything here except `Cli` is `pub(crate)`. `Cli` is public because a
//! test walks the tree through it; the rest staying internal is what keeps
//! the rustdoc surface — which CI lints with `-D warnings` — to what this
//! crate actually publishes. For the same reason the prose here names types
//! in backticks rather than linking them: a public doc must not link a
//! private bound (#213's `88970a5`, and this module tripped it once already).
//!
//! The resolution policy — the `flag`-then-`env`-then-`context`-then-default
//! ladders — is `crate::resolve`'s, as pure functions (#209), and
//! `crate::bus` climbs them once per invocation.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use clap_complete::ArgValueCandidates;

use crate::completion;
use crate::input::Source;

// The four `ValueEnum`s below live here rather than beside the code that
// consumes them (#239's neighbour): a `pub` clap tree referencing a type in a
// crate-private `cmd` module is the `private_interfaces` lint, which is
// warn-by-default and therefore fatal under this workspace's `-D warnings`.
// They are clap types; this is where clap types live.

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum Pattern {
    Steady,
    Jitter,
    Burst,
    Ramp,
}

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum ScoutWhat {
    Router,
    Peer,
    Client,
}

/// Which clock `timeline` orders on (#216).
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum OrderArg {
    /// The observer's monotonic clock, µs since the window epoch. Every
    /// sample has one; breaks sit where they fell.
    Arrival,
    /// The sample's HLC. Only stamped samples have one — the rest are
    /// counted as excluded, never defaulted to their arrival time — and
    /// the report states whether one stamper (happened-before) or several
    /// (skewed wall clocks) produced the axis.
    Hlc,
}

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum PubSource {
    /// The echo/export row shape, one JSON object per stdin line.
    Ndjson,
}

/// How output is rendered: which format, and whether it may carry colour.
///
/// One struct rather than two loose flags, and flattened everywhere either is
/// wanted, so that **adding a `--format` without a `--color` beside it is not
/// something you can do by forgetting** — the same move the `Render` trait
/// makes for the `Json`/`Ndjson` collapse. Before this there were five
/// separate `format` fields and it would have been five separate omissions.
#[derive(Args, Clone, Copy)]
pub(crate) struct OutputArgs {
    /// Output format: table for humans, json (one document) or ndjson (one
    /// object per row) for scripts; auto = table on a tty, ndjson piped.
    #[arg(long, env = "ZENCTL_FORMAT", value_enum, default_value_t = crate::render::Format::Auto)]
    pub(crate) format: crate::render::Format,
    /// Colour: auto (a terminal gets it, a pipe does not), always, never.
    ///
    /// Colour only ever re-encodes a distinction the plain text already makes,
    /// so stripping every escape leaves the same information. `NO_COLOR` and
    /// `CLICOLOR_FORCE` are honoured under `auto`, and `--format json|ndjson`
    /// never carries an escape whatever this says.
    #[arg(long, value_enum, default_value_t = crate::render::ColorChoice::Auto)]
    pub(crate) color: crate::render::ColorChoice,
}

/// `--explicit`, the explicit kinds opted into (#924): one struct, flattened
/// into every raw observer whose default scope is `<ns>/zk2/**`, so its
/// words cannot drift between them (`snapshot`, which reads state alone,
/// has its own).
#[derive(Args, Clone, Copy)]
pub(crate) struct ExplicitArgs {
    /// Also watch the deployment's explicit kinds, each named on its own:
    /// `<ns>/zk2/*/*/*/@stream/**` and `<ns>/zk2/*/*/*/@state/**`, beside
    /// the default `<ns>/zk2/**`. The three are the deployment's whole data
    /// plane apart from its operations and control keys (O5). Opt-in, never
    /// the default: an explicit kind is kept off every wildcard because it
    /// is high rate or large (core §1.3). Not with a SELECTOR (exit 2): it
    /// would add every service's explicit traffic to the scope you typed,
    /// so name the kind under your own prefix instead
    /// (`<ns>/zk2/<system>/*/*/@stream/**`).
    #[arg(long)]
    pub(crate) explicit: bool,
}

/// `--across-face`, a raw observer's scope across a constrained face (core
/// §8.5, observer §7.5; #980 C1b): one struct, flattened into every raw
/// observer, so its words cannot drift between them.
#[derive(Args, Clone)]
pub(crate) struct AcrossFaceArgs {
    /// A service across a constrained face, SYSTEM/SERVICE, repeatable. The
    /// scope is then built from the contracts in hand (--contracts, the
    /// deployment's word, since no descriptor crosses): under each address,
    /// each concrete resource by its exact key and each template by its key
    /// with every parameter a wildcard. Never `<ns>/zk2/**`, under which
    /// every put would carry its key's text across the face (core §8.5). A
    /// selector given beside it, typed or a rule's, is narrowed to that
    /// scope, and --explicit, where the verb has it, adds the explicit
    /// resources. No presence is read: keys resolve through --contracts
    /// alone.
    #[arg(long = "across-face", value_name = "SYSTEM/SERVICE")]
    pub(crate) across_face: Vec<String>,
    /// With --face, the face policy (TOML, `link.v2` §2.1) whose face the
    /// tool reads across (#988 L4). Where its own link is on the face (an
    /// endpoint over a protocol the face selects), its session runs the
    /// face's `[transport]` (`link.v2` §2.16, §2.20), so both ends run one
    /// lease and keep_alive, but a key the --zenoh-config file states wins;
    /// a client of the far router keeps its own link's. The
    /// interests timeout stays at least the tool's 120 s; the default
    /// --timeout is the face's `reply_timeout_ms`
    /// (core §8.1); and where the face says `arq = false`, each selector
    /// with a horizon in the contracts in hand is declared again after two
    /// horizons of silence while the transport stays up, which repairs a
    /// subscriber's declaration its medium lost, and repaired beside it,
    /// and once more each later two horizons, by a subscriber on its key
    /// with `$*` in its literal prefix's last chunk (`…/frames/fast$*`),
    /// which its router declares across even beside another reader of the
    /// key, and which repairs a lost key expression too; a selector with no horizon (an
    /// event's) is declared again and repaired beside them (core §8.5,
    /// observer §7.5). A `link.v1` policy states none of that and is
    /// refused, exit 2. A raw observer reads no delivery's own time: where
    /// the face states `clocks_agree = true`, what it held through an
    /// outage is shown as it arrived, however old (`watch` and `alarms`
    /// read the time, `link.v2` §2.22).
    #[arg(long = "face-policy", value_name = "FILE", requires_all = ["across_face", "face"])]
    pub(crate) face_policy: Option<PathBuf>,
    /// The face of --face-policy, by its name (`[face.<name>]`).
    #[arg(long = "face", value_name = "NAME", requires = "face_policy")]
    pub(crate) face: Option<String>,
}

/// The face a verb naming one owner reads across (#990 V8): `get state`,
/// `watch` and `call`.
#[derive(clap::Args, Clone, Default)]
pub(crate) struct OwnerFaceArgs {
    /// The owner sits across a constrained face (core §8.5), where presence
    /// and descriptors do not cross: its revision is the one --contracts
    /// holds, the deployment's word, never read from presence (exit 2 when
    /// --contracts holds none that the revision names). Without
    /// --face-policy or --timeout a reply is waited for no longer than on
    /// any link, and the verb says so.
    #[arg(long = "across-face")]
    pub(crate) across_face: bool,
    /// With --face, the `link.v2` face policy the owner sits across (#990
    /// V8, as #988 L4's verbs): the session runs the face's `[transport]`
    /// where its own link is on the face (`link.v2` §2.16, §2.20), a key the
    /// --zenoh-config file states winning;
    /// the default --timeout is the face's `reply_timeout_ms`, and `call`'s
    /// a floor under its contract's `timeout_ms` (core §8.1); and `watch`
    /// declares each subscriber again after two horizons of silence where
    /// the face says `arq = false`, and repairs it beside that and each
    /// later two (core §8.5). A `link.v1` policy states none of that and is refused, exit
    /// 2.
    #[arg(long = "face-policy", value_name = "FILE", requires_all = ["across_face", "face"])]
    pub(crate) face_policy: Option<PathBuf>,
    /// The face of --face-policy, by its name (`[face.<name>]`).
    #[arg(long = "face", value_name = "NAME", requires = "face_policy")]
    pub(crate) face: Option<String>,
}

#[derive(Parser)]
#[command(
    name = "zenctl",
    about = "Explore, query and check a keyspace-v2 Zenoh bus",
    // The crate version, then the build (#513): `git describe` from
    // `build.rs`, or `unknown` where that is not a fact — releases are
    // source-only, so the commit is what names a production binary.
    version = concat!(env!("CARGO_PKG_VERSION"), " (", env!("ZENCTL_GIT_DESCRIBE"), ")")
)]
pub struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

/// The `gen` verb's flags (#612, FJ8a) — one struct so the verb's whole
/// body lives in `cmd/generate.rs` (#209's rule: `run()` dispatches, it
/// does not compute).
#[derive(clap::Args)]
pub(crate) struct GenArgs {
    /// The address the mock owner runs at, `<system>/<service>`: yours to
    /// name. One whose instance token is already present is refused
    /// unless --i-know.
    #[arg(value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: zenkey_model::grammar::Addr,
    /// The interfaces it implements, `<name>.v<major>[@<fingerprint>]`,
    /// each from --contracts or retrieved from the bus (spec §8.4).
    /// Omitted: every contract --contracts loads, one revision each.
    #[arg(value_name = "IFACE[@FP]", value_parser = revision_arg,
          add = ArgValueCandidates::new(completion::ifaces))]
    pub(crate) ifaces: Vec<RevisionSpec>,
    /// The members a templated resource publishes, repeatable:
    /// `<resource>=<member>[,<member>…]`, each member its parameter values
    /// in template order joined by `/` (`bandwidth/{ns}/{iface}=
    /// default/eth0,default/eth1`). A resource named by none gets two
    /// synthetic members (`<param>-1`, `<param>-2`), stated in the plan.
    #[arg(long = "member", value_name = "RESOURCE=MEMBERS")]
    pub(crate) members: Vec<String>,
    /// A role binding, `ROLE=SYSTEM/SERVICE[,…]`, repeatable (R1): a
    /// contract's required role must be bound, or a service does not
    /// start.
    #[arg(long = "bind", value_name = "ROLE=PROVIDERS")]
    pub(crate) binds: Vec<String>,
    /// Override every stream's and state's rate (Hz). Default: 1 Hz for a
    /// stream, a state re-put every 2 s; an event keeps its declared rate
    /// whatever this says, and the plan says so where this asks for more
    /// (spec §2.7).
    #[arg(long, value_name = "HZ")]
    pub(crate) rate: Option<f64>,
    /// Send-timing shape (all deterministic under --seed).
    #[arg(long, value_enum, default_value = "steady")]
    pub(crate) pattern: Pattern,
    /// How long to keep generating, seconds. The one `--duration` in the
    /// tool, and it bounds OUTPUT: a passive window is `--for` everywhere
    /// (#307).
    #[arg(long, value_name = "SECS", default_value_t = 10.0)]
    pub(crate) duration: f64,
    /// Synthesis/jitter seed — same seed, same run.
    #[arg(long, default_value_t = 42)]
    pub(crate) seed: u64,
    /// Print the plan and bring nothing up (no session is opened when
    /// --contracts holds every interface).
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Take the mock owner's runs from this record (core §4.3): 2 bytes,
    /// the last 16-bit run issued, each instance's next run made durable
    /// there before anything is written under it. A file that does not
    /// exist yet starts at run 0. Keep it with the service wherever it
    /// runs. Without it, each instance draws a random 32-bit run. Refused
    /// (exit 2) beside an interface a major of redundancy governs, whose
    /// candidates draw 32-bit runs.
    #[arg(long = "run-file", value_name = "PATH")]
    pub(crate) run_file: Option<PathBuf>,
    /// Confirm the mock owner's interfaces by owner heartbeats
    /// (freshness.v2 §2.4): one put per class of exposure, on
    /// `…/freshness.v2/stream/heartbeats/link` and `…/host`, in place of
    /// the heartbeat of each interface --catalog lists. Needs --catalog,
    /// and is refused without it (exit 2): a group names its interface by
    /// its index there. Off unless given: a reader with no catalog, or one
    /// that reads heartbeats alone, reads a covered interface's members
    /// stale.
    #[arg(long = "owner-heartbeat")]
    pub(crate) owner_heartbeat: bool,
    /// Start beside an instance already running at the address: a second
    /// writer of its keys (P3) and a split-brain on every exclusive
    /// resource (spec §6).
    #[arg(long = "i-know")]
    pub(crate) i_know: bool,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The `echo` verb's flags (#612, FJ8b) — one struct, the `GenArgs`
/// pattern. A raw verb: the selector is a wire key, on a session in no
/// namespace; `--namespace` says which deployment the keys are resolved
/// against, through a second session in it.
#[derive(clap::Args)]
pub(crate) struct EchoArgs {
    /// Full wire selector to watch — this session is in no namespace, so a
    /// selector is the key as the wire carries it (`prod/zk2/**`). Default:
    /// the deployment's zk2 data, `<ns>/zk2/**`, whose `**` reaches no
    /// verbatim chunk (`@stream`, `@state`, `@op`, `@zk`, `@adv`): name one
    /// to see it (`prod/zk2/*/*/*/@stream/**`), or pass --explicit.
    #[arg(value_name = "SELECTOR", add = ArgValueCandidates::new(completion::keys))]
    pub(crate) selector: Option<String>,
    #[command(flatten)]
    pub(crate) explicit: ExplicitArgs,
    #[command(flatten)]
    pub(crate) face: AcrossFaceArgs,
    /// kcat-style format string: %k wire key, %K the key relative to the
    /// namespace, %A address, %i interface, %r resource (`<kind>/<template>`,
    /// when a contract resolved it), %t declared type, %v value, %e
    /// encoding, %l payload bytes, %n counter, %T timestamp, %a attachment
    /// (empty when none arrived), %q QoS axes
    /// (priority/congestion/reliability, +express — the wire's actual axes,
    /// #120), %S source zid:eid#sn (empty when the publisher attaches no
    /// SourceInfo), %{a.b.c} a decoded payload field by dot-path, %% literal
    /// percent.
    #[arg(long)]
    pub(crate) fmt: Option<String>,
    /// Print raw payload bytes as hex instead of decoding.
    #[arg(long)]
    pub(crate) raw: bool,
    /// Decode the type tag but show the payload as hex.
    #[arg(long)]
    pub(crate) hex: bool,
    /// Append the live aggregate sample rate to each line.
    #[arg(long)]
    pub(crate) rate: bool,
    /// Skip contract resolution: no presence read, no bundle retrieved,
    /// every payload rendered structurally (and said to be).
    #[arg(long)]
    pub(crate) no_decode: bool,
    /// Stop after this many samples (0 = run until interrupted).
    #[arg(long, value_name = "N", default_value_t = 0)]
    pub(crate) count: usize,
    /// Print a `.zrec` capture through the offline lens, opening no session
    /// (the tooling guide's §5): a version-4 file resolves its keys through
    /// its header's revisions and bundles, and dates its times under its
    /// catalog, or under --catalog when that is the header's or a successor
    /// of it (else refused, exit 2). --contracts holds what the header does
    /// not carry; with --across-face a key no revision of the header serves
    /// reads through them, as across a face.
    #[arg(long, value_name = "FILE", conflicts_with_all = ["selector", "explicit", "rate"])]
    pub(crate) from: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The `pub` verb's flags (issue #47) — one struct, the `GenArgs` pattern.
// The two shapes — `<KEY> <BODY>` or `--from ndjson` — are the parser's
// business, not the dispatch's (#209): exactly one source is required, and
// a key without a body is a usage error rather than an `anyhow` message
// four frames later. That moves the refusal's exit code from 1 to 2, which
// is what clap exits with for every other mis-shaped invocation here.
// Deliberately a `//` comment: it is an argument about the parser, not
// help text, and `///` would print it under `pub --help`.
#[derive(clap::Args)]
#[command(group(clap::ArgGroup::new("source").required(true).args(["from", "key"])))]
pub(crate) struct PubArgs {
    /// Full wire key to publish on (concrete — wildcards are refused; omit
    /// with --from ndjson).
    #[arg(requires = "body", add = ArgValueCandidates::new(completion::keys))]
    pub(crate) key: Option<String>,
    /// Payload: inline text, `@file`, or `-` for stdin (omit with --from).
    pub(crate) body: Option<Source>,
    /// Read rows from stdin instead: `--from ndjson` accepts the exact
    /// row shape `echo --format ndjson` emits — key + value per row,
    /// optionally encoding/qos_axes/delete/attachment. One
    /// shape, both directions; malformed rows are counted and reported,
    /// never silently skipped, and echo's tagged meta lines
    /// (`"row":"dropped"`/`"row":"seed"`) are skipped as stream metadata —
    /// counted as skipped, not malformed.
    #[arg(long, value_enum)]
    pub(crate) from: Option<PubSource>,
    /// With --from: delete rows are refused (and counted) unless this is
    /// passed — a tombstone on a key no contract describes is the
    /// operator's act, even in a pipe. A row on a wildcard key, or on a
    /// key a zk2 service owns, is refused either way.
    // `conflicts_with = "key"`, not `requires = "from"`: on the
    // positional-key shape there is nothing this flag can acknowledge,
    // and an accepted-but-inert flag is a mis-shape — refused at exit 2
    // like every other one here. (`requires` cannot say it: clap resolves
    // the requirement through the `source` group, so the positional key
    // satisfies it.)
    #[arg(long = "i-know", conflicts_with = "key")]
    pub(crate) i_know: bool,
    /// QoS axes, `priority/congestion/reliability[+express]` — the token
    /// `echo` prints as `qos_axes` (`data_high/block/reliable`). Default:
    /// zenoh's own, `data/drop/reliable`. With --from, a row's recorded
    /// `qos_axes` win over this. The choice is printed either way (#158).
    #[arg(long, value_name = "AXES", value_parser = qos_arg)]
    pub(crate) qos: Option<zenkey_fleet::WireQos>,
    /// Wire encoding to declare (e.g. application/json). None by default:
    /// the bytes go out as typed.
    #[arg(long)]
    pub(crate) encoding: Option<String>,
    /// Publish this many times.
    //
    // `--times`, default 1, not `--repeat` default 0 (#307): a count flag
    // whose 0 and 1 both mean "once" has one spelling too many, and the one
    // that reads as "none" is the one people typed.
    #[arg(long, value_name = "N", default_value_t = 1)]
    pub(crate) times: usize,
    /// Seconds between repeats — the one period flag (#307).
    #[arg(long, value_name = "SECS", default_value_t = 1.0)]
    pub(crate) every: f64,
    /// Attachment riding beside the payload: inline text, `@file`, or
    /// `-` for stdin, sent verbatim (#117).
    #[arg(long, value_name = "TEXT|@FILE|-")]
    pub(crate) attachment: Option<Source>,
    #[command(flatten)]
    pub(crate) session: SessionArgs,
}

/// A `--qos` token, `priority/congestion/reliability[+express]` — clap's
/// refusal, exit 2, naming the grammar.
pub(crate) fn qos_arg(s: &str) -> Result<zenkey_fleet::WireQos, String> {
    zenkey_fleet::WireQos::parse(s).ok_or_else(|| {
        "not QoS axes: priority/congestion/reliability[+express], e.g. data/drop/reliable or \
         real_time/block/reliable+express (priority real_time|interactive_high|interactive_low|\
         data_high|data|data_low|background; congestion drop|block; reliability \
         best_effort|reliable)"
            .to_owned()
    })
}

/// `doctor`'s flags — one struct, the `GenArgs` pattern.
#[derive(clap::Args)]
pub(crate) struct DoctorArgs {
    /// Seconds between the two presence reads split-brain and token-missing
    /// compare (spec §6): a token in both reads lasted. Keep it above the
    /// longest re-mint overlap the deployment allows; an owner SHOULD keep
    /// one below a second.
    #[arg(long, value_name = "SECS", default_value_t = 2.0)]
    pub(crate) grace: f64,
    /// Also ask the checks that GET every owner's state: state-stamp-foreign
    /// (each reply's in-band stamp, and on core §4.3's table whose clock
    /// stamped it, spec §4.2 S1–S2) and
    /// population-over-bound (more live members of a templated state than
    /// its bound, §2.7). One GET per owner interface serves both. Costs the
    /// owners' data plane, so it is asked only here.
    #[arg(long)]
    pub(crate) deep: bool,
    /// The token count presence-over-budget judges the presence domain
    /// against (spec §8.3: about 10–15k tokens per domain).
    #[arg(long, value_name = "N", default_value_t = zenkey_fleet::DEFAULT_PRESENCE_BUDGET)]
    pub(crate) presence_budget: usize,
    /// Trust every answer from the routers' admin space. Without it, an
    /// answer counts only when it is verifiably a router's own, from a router
    /// this session is connected to: any session can answer under
    /// `@/<zid>/router` (spec §4.2, 0.12). Pass it only when the deployment's
    /// grants deny `@/**` queryables to every principal (§11.1).
    #[arg(long)]
    pub(crate) trust_admin_space: bool,
    /// This host's clock and the owners' agree within the HLC delta (500
    /// ms), as the deployment keeps them: a health.v1 status reply's stamp
    /// is then aged against this clock (freshness.v1 §2.6). The doctor
    /// listens to no status, so without it the health-* checks of every
    /// service implementing health.v1 are unobservable, and
    /// state-unconfirmed is not asked.
    #[arg(long)]
    pub(crate) clocks_synced: bool,
    /// How long a desired.v1 target may be "not yet" converged on a version
    /// its author stamped before desired-behind finds it, seconds, by a
    /// clock --clocks-synced trusts (desired.v1 §2.17): the doctor makes one
    /// reading, and one reading without a trusted clock never finds a target
    /// behind. A desired.v2 version has no time (desired.v2 §2.17): no clock
    /// dates it, so such a target not yet converged is unjudged here, and
    /// `zenctl desired --for` reads it over a window.
    #[arg(long, value_name = "SECS",
          default_value_t = zenkey_fleet::judge::doctor::DEFAULT_DESIRED_BEHIND.as_secs_f64())]
    pub(crate) desired_behind: f64,
    /// Ask only this check (repeatable); every other is not asked.
    #[arg(long = "check", value_name = "CHECK-ID", value_parser = check_id,
          conflicts_with = "skip", add = ArgValueCandidates::new(completion::check_ids))]
    pub(crate) checks: Vec<zenkey_fleet::report::CheckId>,
    /// Do not ask this check (repeatable): it reads `not_asked`, which
    /// neither passes nor fails the run.
    #[arg(long, value_name = "CHECK-ID", value_parser = check_id,
          add = ArgValueCandidates::new(completion::check_ids))]
    pub(crate) skip: Vec<zenkey_fleet::report::CheckId>,
    /// The lowest severity whose finding exits 1 (default: warning; an info
    /// finding is worth knowing, not a failure). With no finding at or above
    /// it, a check left unobservable — or an empty scope, no zk2 token
    /// visible — exits 2: it could be hiding one.
    #[arg(long, value_enum, value_name = "SEVERITY")]
    pub(crate) fail_on: Option<FailOn>,
    /// Re-run the checks on an interval and report CHECK-ID TRANSITIONS as
    /// ndjson (#227): the first run states the baseline (one line per check
    /// asked, from null), every later run prints only genuine changes. A
    /// check is `firing` on a finding, `ok` when established clean, and
    /// `unobservable` otherwise — never silently `ok`.
    //
    // `--transitions`, not `--watch` (#307): `--watch` is a bare bool that
    // re-renders a *state* on the list verbs, and this emits a stream of
    // *changes*, which is the opposite kind of output. Folding it into
    // `watchdog --rule 'doctor <check-id>'` was the alternative and does not
    // fit: that rule names one check id, and the baseline this prints is one
    // line per check id there is.
    #[arg(long)]
    pub(crate) transitions: bool,
    /// With --transitions: seconds between runs.
    #[arg(
        long,
        value_name = "SECS",
        default_value_t = 10.0,
        requires = "transitions"
    )]
    pub(crate) every: f64,
    /// With --transitions: stop after N runs (default: run until interrupted).
    #[arg(long, value_name = "N", requires = "transitions")]
    pub(crate) count: Option<u64>,
    /// The deployment catalog (core §8.6), repeatable: `catalog-missing`
    /// judges every running revision against the one its descriptor names,
    /// or against every one given where it names none, and an owner's
    /// compact descriptor (core §3.3) reads through it. Without one,
    /// `catalog-missing` is not asked, and a compact descriptor is not read,
    /// never guessed: a catalog is a file the deployment provisions, never
    /// served. A file that is not a catalog is refused (exit 2).
    #[arg(long = "catalog", value_name = "PATH")]
    pub(crate) catalog: Vec<PathBuf>,
    /// Contracts known offline, repeatable: an authoring file (`*.toml`), a
    /// directory of them, or a `.history` root.
    ///
    /// A compact descriptor reads through --catalog and every revision it
    /// names: one held here, a standard one every tool holds compiled in
    /// (health.v1, health.v2, freshness.v2, alarms.v1, alarms.v2,
    /// config.v1), or one a holder serves. An owner on a first hop holds
    /// no bundle (core §8.4): give its other contracts here where no
    /// holder on this side of its hop serves them. A revision held here is
    /// never retrieved (§8.5), so contract-unavailable does not ask its
    /// holders. A standard one compiled in proves nothing of an owner: its
    /// holders are asked unless every owner naming it is a device
    /// --face-policy lists. A path that loads nothing is refused (exit 2).
    #[arg(long = "contracts", value_name = "PATH")]
    pub(crate) contracts: Vec<PathBuf>,
    /// A `link.v2` face policy whose device faces (`attach = "device"`)
    /// list owners on a first hop (link.v2 §2.5): `first-hop-token` asks
    /// whether each holds an interface token or a contract queryable, which
    /// an owner on a first hop holds none of (core §8.1, §8.4). Without
    /// one, `first-hop-token` is not asked. A policy the linter refuses, or
    /// one with no device face, is refused (exit 2).
    #[arg(long = "face-policy", value_name = "FILE")]
    pub(crate) face_policy: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `why`'s flags (#702) — one struct, the `GenArgs` pattern.
#[derive(clap::Args)]
pub(crate) struct WhyArgs {
    /// A wire key, the namespace included (`prod/zk2/<system>/<service>/…`),
    /// or a service address, `<system>/<service>`. A key expression with a
    /// wildcard is refused: `why` explains one key.
    #[arg(value_name = "KEY|SYSTEM/SERVICE", add = ArgValueCandidates::new(completion::services))]
    pub(crate) target: String,
    /// How long a stream key is listened to for a sample, seconds.
    #[arg(long = "for", value_name = "SECS", default_value_t = 3.0)]
    pub(crate) for_secs: f64,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// A doctor check id, refused with the vocabulary when it is not one.
fn check_id(s: &str) -> Result<zenkey_fleet::report::CheckId, String> {
    use zenkey_fleet::report::CheckId;
    CheckId::parse(s).ok_or_else(|| {
        format!(
            "not a check id; one of: {}",
            CheckId::ALL.map(CheckId::as_str).join(", ")
        )
    })
}

/// The zenoh the deployment's routers run (#1011's item 3): flattened into
/// every verb that takes `--lease` or `--wait-before-close`, each of which
/// resolves the three through `cmd::zk2::routers`. `watchdog` and `record
/// --on` take neither flag and state `--binding` in their own words, for
/// their `alert-firing` readers, through the same rule
/// (`cmd::watchdog::rule_routers`).
#[derive(clap::Args, Clone, Copy, Default)]
pub(crate) struct BindingArgs {
    // Parsed by `Binding`'s `FromStr`, the model's one list of names.
    /// The zenoh the deployment's routers run, by its `link.v2` name
    /// (§2.4): zenoh-1.10.1, zenoh-1.10.2, zm-1.10.2-r1, zm-1.10.2-r3 or
    /// zm-1.10.2-r10. Its defaults are those of --lease and
    /// --wait-before-close, and its keep-alives the stall bound's, where no
    /// flag and no --face-policy states them (`link.v2` §2.19):
    /// zm-1.10.2-r1 waits 10 s before it closes, and every other 5 s.
    /// Omitted, zenoh 1.10.1's.
    #[arg(long, value_name = "NAME", add = ArgValueCandidates::new(completion::bindings))]
    pub(crate) binding: Option<zenkey_model::link::Binding>,
}

/// A `check conform` case id, for `--skip`.
fn case_id(s: &str) -> Result<zenkey_fleet::report::CaseId, String> {
    use zenkey_fleet::report::CaseId;
    CaseId::parse(s).ok_or_else(|| {
        format!(
            "not a case id; one of: {}",
            CaseId::ALL.map(CaseId::as_str).join(", ")
        )
    })
}

#[derive(Subcommand)]
pub(crate) enum Command {
    // ── Nouns: what is declared, alive, or persisted ──────────────────────
    /// Running services: their instances, interfaces and descriptors.
    ///
    /// zk2's presence plane (spec §8.1, §3.3): every instance holds an
    /// instance token and a token per interface it provides, and serves a
    /// descriptor naming each interface's full contract fingerprint, its
    /// tokenless set and its roles' bindings. `list` and `show` read both
    /// through a session in the deployment's namespace. Calling a service's
    /// operation is `zenctl call`.
    #[command(subcommand)]
    Service(ServiceCmd),
    /// Interfaces: who provides each, who requires it, and its contract.
    ///
    /// A zk2 interface is a contract, `<name>.v<major>`, and each revision of
    /// it is a fingerprint (spec §9). Providers come from interface tokens
    /// and, for the tokenless set, from descriptors; consumers from the roles
    /// descriptors declare (R3); contracts from `--contracts` or retrieved
    /// from their holders by fingerprint (§8.4).
    #[command(subcommand)]
    Iface(IfaceCmd),
    /// Payload schemas, as a contract's bundle carries them.
    ///
    /// The schema artifacts of one revision (spec §7.1, §9.5): JSON Schema
    /// documents and protobuf descriptor sets, and which resource member
    /// names which type. Offline from `--contracts`, or retrieved from the
    /// bus. Validating one payload against a revision's type is `check
    /// schema`.
    #[command(subcommand)]
    Schema(SchemaCmd),
    /// Deployment namespaces in use on the bus (needs no --namespace).
    #[command(subcommand)]
    Namespace(NamespaceCmd),
    /// Storages: what the mesh persists, and the router config behind it.
    ///
    /// What the routers' admin space says the mesh persists — and the router
    /// block that makes it persist (tooling guide §8.4).
    #[command(subcommand)]
    Storage(StorageCmd),
    /// Router access control, generated from an enrollment and the contracts.
    ///
    /// zk2's grant shapes (spec §11), compiled from an enrollment and the
    /// contracts into a router's `access_control` block (#612).
    #[command(subcommand)]
    Acl(AclCmd),
    /// Zenoh's own introspection: routers, peers and the mesh graph.
    ///
    /// The admin space (`@/**`) — the middleware's own introspection.
    #[command(subcommand)]
    Admin(AdminCmd),
    /// Key-expression algebra, offline: inclusion, intersection, canon.
    ///
    /// No session is opened. Verbatim chunks' footguns (core §1.3), diagnosed.
    #[command(subcommand)]
    Key(KeyCmd),
    /// A running service's configuration, through config.v1 or config.v2.
    ///
    /// config.v1 (spec/profiles/config/v1.md), through a session in the
    /// deployment's namespace: `get` reads a service's view (the served schema
    /// beside every running value, where each came from, and what a restart
    /// would run) or its compact status, with what a tool may conclude from
    /// them (§5); `set` changes one group, its values typed and checked
    /// against the served schema before anything is sent; `confirm`,
    /// `cancel`, `extend` and `persist` drive a pending change to its end.
    /// Each act is its own key, so a deployment grants each separately
    /// (§2.21). A service whose descriptor's profiles list config.v2
    /// (spec/profiles/config/v2.md) is read through its own config contract,
    /// held (--contracts) or retrieved: its one record stands for the view,
    /// its schema is the contract's, and every act answers the record.
    #[command(subcommand)]
    Config(ConfigCmd),
    /// This host's system, as hostid.v1 mints it from the machine id.
    ///
    /// The system a service on this host gets when it asks for
    /// `@hostid.v1/<service>` (spec/profiles/hostid/v1.md): the inputs read in
    /// order, `/etc/machine-id`, `/var/lib/dbus/machine-id`, then the shared
    /// file `/var/lib/zk2/hostid`, and the system derived from the first that
    /// holds a machine id (§2.1–§2.4). No session is opened and nothing is
    /// written: where a service would create the shared file, this says so
    /// instead. No machine id is ever printed. `--machine-id` derives from a
    /// given id instead; each `--v1-salt` adds the v1 origin the same id had
    /// under that v1 application's salt, for the migration table (Appendix
    /// B). Exit 0 with a system; 2 when the host has no id a service could
    /// use, each path named with its outcome, or when `--machine-id` is not a
    /// machine id.
    Hostid(HostidArgs),
    /// Measure how a deployment answers its operations.
    #[command(subcommand)]
    Bench(BenchCmd),
    /// The deployment catalog: a file the deployment provisions.
    ///
    /// Core §8.6's catalog, a `zk2-catalog/1` document, given by `--catalog`: the deployment epoch
    /// a packed record's `time` fields count from, and an index per contract
    /// revision a later form carries in place of its interface id and
    /// fingerprint. It is never fetched and never served on the bus, so no
    /// session is opened. `show` reads it; `check` judges it, against the
    /// catalog it succeeds and the contracts in hand. `zk2 catalog new|add`
    /// writes one.
    #[command(subcommand)]
    Catalog(CatalogCmd),

    // ── Wire verbs: acts and observations on live traffic ─────────────────
    /// Query a raw selector, or read a zk2 state resource (`get state`).
    ///
    /// Two forms, never confused. `get <SELECTOR>` is RAW: any key
    /// expression, on a session in no namespace, so the selector is the wire
    /// key as it is (`prod/zk2/…`, `v1/…`, `@/*/router` for a router's admin
    /// document). A selector reaching a node's declaration records
    /// (`@/**`, `@/*/router/subscriber/**`, `@/*/peer/queryable/**`, …)
    /// can freeze a zenoh 1.10.1 node: it answers them under its routing
    /// tables' read lock, and another client's declaration in between
    /// deadlocks it (#890).
    /// The fleet discipline (core §5.1): target All, consolidation None,
    /// every reply attributed by its own key; error envelopes render as
    /// errors, and each reply is resolved through the deployment in
    /// --namespace as `echo` resolves a sample: a zk2 key decoded as its
    /// declared type, a foreign one rendered structurally. `get state
    /// <ADDRESS> <IFACE> <STATE>` is RESOLVED: one zk2 state resource of one
    /// owner, read through its contract in the deployment's namespace — see
    /// `zenctl get state --help`. Exit codes, both forms: 0 values only, 1
    /// an error reply, 2 silence.
    Get(GetArgs),
    /// Call one operation of a zk2 service, through its contract.
    ///
    /// The operation is resolved through its contract (the bundle the bus
    /// serves, or `--contracts`), and the request — JSON, or bytes for a raw
    /// type — is encoded as the operation's request type: JSON or CBOR for a
    /// JSON Schema type (checked against it first, §7.3: a request that
    /// does not satisfy it is refused with its violations, exit 2, and
    /// nothing is sent), protobuf from its JSON form through the bundle's
    /// descriptor set. One address is called on its concrete key (target
    /// BestMatching, consolidation None; spec §5.1 O1), and only an
    /// idempotent operation is retried, after silence (O4). A `*` in the
    /// address or a template parameter not given makes the call a FAN-OUT:
    /// target All, consolidation None, only to an operation declaring
    /// `fanout = "allowed"` — any other is refused before anything is sent
    /// (O2). A value, an envelope and silence are kept apart (O5): silence
    /// is attributed through presence, and "no token visible" is what this
    /// reader could see, since a refused presence read is empty too (§8.1).
    /// A fan-out's envelopes are unattributed (a `reply_err` carries no
    /// key); a replier with no summary, or two, is possibly partial (O6).
    /// Exit codes: 0 a value and no error reply, 1 an envelope (the
    /// finding), 2 silence or a refused input.
    Call(CallArgs),
    /// Subscribe to a zk2 resource and print every sample, decoded.
    ///
    /// A stream, state or event resource of one address or a pattern
    /// (`*/tc`), subscribed through the runtime's consumer (spec §3.2: at
    /// once, without presence), every sample rendered through the contract
    /// (§7.2). A sample put on a wildcard key is discarded by rule (R6) and
    /// counted apart from what this tool lagged behind. Ends at `--count`
    /// samples, after `--for` seconds, or on ctrl-c, with a summary. Exit 0
    /// when a sample arrived, 2 when none did: silence is never a verdict.
    /// A heartbeat's `confirmation` row is no sample: a collection nothing
    /// was put on exits 2, however often its members were confirmed.
    Watch(WatchArgs),
    /// Subscribe to wire keys and print every sample, decoded where it can be.
    ///
    /// RAW: a wire selector on a session in no namespace, so every key is
    /// shown — another deployment's, v1's, rmw_zenoh's (the tooling guide's
    /// O1). A key in the deployment's namespace (`--namespace`) that parses
    /// as zk2 is resolved through presence and its contract — the provider,
    /// the revision its descriptor names, the bundle (from `--contracts` or
    /// its holders, spec §8.4), the resource — and its payload decoded as
    /// the declared type (§7.2), a JSON Schema value also validated (§7.3).
    /// Where the ladder stops, the payload renders structurally and the rung
    /// is named (O2): not in this namespace, not a zk2 key, no provider, no
    /// revision, contract unavailable, no resource; bytes that do not decode
    /// are named as their declared type. `--format ndjson` is the row
    /// dialect `pub --from ndjson` and `.zrec` read, with `identity` beside.
    Echo(EchoArgs),
    /// Publish a value to a key that no zk2 service owns.
    ///
    /// Through a declared publisher, never an ad-hoc put (P7, issue #47). A
    /// key is written only by the service that owns it (P3, spec §6): a
    /// zk2 service's own key is refused (exit 2) — act on a service through
    /// its operations, `zenctl call`. Foreign keys are written as typed.
    Pub(PubArgs),
    /// Measure publish rate over a window (ros2-style), or bytes with --bytes.
    ///
    /// One verb, because they are one observation: `topic hz` and `topic bw`
    /// watched the same window through the same Monitor and differed only in
    /// which column the table led with (#307). RAW: a wire selector on a
    /// session in no namespace; each key is resolved against the deployment
    /// (`--namespace`) and the window is reported grouped by zk2 address and
    /// resource, a key that is not this deployment's zk2 data in a group of
    /// its own (O1). `--per-key` adds each concrete key. Keys the bounded
    /// table retired are counted, never silently missing (O6).
    Rate(RateArgs),
    /// Per-field statistics over a window: vanished and new fields.
    ///
    /// Field intelligence (#223; zk2's since #612, FJ8b): per-dotted-path
    /// statistics over each payload decoded through its contract, as `echo`
    /// decodes it — presence, type stability, change count, numeric range,
    /// small-domain values — plus the findings per-sample validation cannot
    /// see. field-vanished: a path SEEN then absent while later payloads
    /// still decode (a type that declares it optional validates without it
    /// by construction); field-new: a path the declared type never declares
    /// — drift at field granularity, judged from the bundle's own type (a
    /// JSON Schema's properties, a protobuf message's fields). field-stuck
    /// needs a declared freshness, which is the freshness.v1 profile's
    /// (#613): not asked, and the report says so. A key no contract resolves
    /// is observed structurally and judged for nothing it would need a type
    /// for (O4). The path table is bounded and reports what it dropped (O6).
    /// Findings are output, not verdicts — exit 0 unless you opt in with
    /// `--fail-on`.
    Field(FieldArgs),
    /// Capture wire selectors' traffic to a .zrec file.
    ///
    /// A capture (`.zrec` version 4, the tooling guide's §5), taken through
    /// the Monitor on a session in no namespace, so rows keep their full wire
    /// keys and their payloads lossless (base64 `bytes`), with the QoS axes
    /// they rode with and the stamp they carried, informatively. The header
    /// carries the namespace you stated (`--namespace`, alias `--base`) and
    /// the exact selectors, and names the verbatim chunks none of them reach
    /// (`@stream`, `@state`, `@op`, `@zk`, `@adv`: O5) — a `zk2/**` capture
    /// excludes them, it does not find them empty, and `--explicit` opts
    /// into `@stream` and `@state` by name. A bus that outruns the
    /// disk surfaces as drop records in the file, where the gaps happened
    /// (O6). Replay with `zenctl replay --namespace`; the file is ndjson, so
    /// `jq` reads it too.
    Record(RecordArgs),
    /// Replay a .zrec capture onto the bus (this publishes).
    ///
    /// Replay is PUBLISHING: real puts through declared publishers, at the capture's own pacing
    /// (scaled by --speed), re-stamped with this session's HLC: re-stamped
    /// old data WINS last-writer-wins against a live fleet, which is why
    /// the etiquette is enforced (tooling guide §5) — dry-run first, and the
    /// capture header's base is a contract (`--force-base` to override).
    /// `--namespace` moves every key into a deployment namespace of its own,
    /// through a session in it: a replayer standing in for the owners it
    /// recorded (spike S13). A zk2 service's own key replayed where that
    /// service runs is refused unless --i-know (P3).
    Replay(ReplayArgs),
    /// One merged ordering of a window's samples, a lane per zk2 resource.
    ///
    /// The fleet timeline (#216): a lane per zk2 address and resource (a
    /// key outside the namespace, or not zk2, in a foreign lane, never
    /// dropped), the clock stated per report and the stamper per lane —
    /// each stamp the owner's own (its id the session zid the owner's
    /// descriptor states as `meta.zid`), another clock's, or unattributable
    /// (O7) — and DELIBERATELY NO EDGES. A line between two lanes would claim a causality no observer on this
    /// bus can establish. What it can say: on the arrival axis, when each
    /// sample was seen here; on the HLC axis (`--order hlc`), the
    /// happened-before of ONE stamping node, or a comparison of skewed wall
    /// clocks when several stamped (observer §8.3). A sample in its owner's
    /// envelope keeps its resource's lane and shows its run and seq beside
    /// its HLC, never as a time (core §4.3); a sample with neither stamp
    /// gets the unstamped lane on arrival, and a sample with no HLC cannot
    /// be placed on the HLC axis at all; drops and coalescing render as
    /// breaks where they fell (O6). The
    /// per-publisher sequence-number lane is reported UNAVAILABLE on this
    /// zenoh, not empty. `--from <FILE>` reads a .zrec through the same
    /// projection, so live and replay render identically.
    Timeline(TimelineArgs),
    /// Take a deployment's state to a .zsnap file, or compare two with `diff`.
    ///
    /// v1's snapshot, re-cut for zk2 (tooling guide §5): the owners' current
    /// state, one GET per selector — target All, consolidation Latest, the
    /// owner alone answering (spec §4.2 S4), a reply on a wildcard key
    /// discarded (R6) — each row carrying what the observer could establish:
    /// the exact payload; its zk2 address and resource, or the rung its key
    /// stopped at (O2); the payload against its declared type (valid,
    /// invalid, undecodable, not checked); whose clock stamped it — the
    /// owner's (its descriptor's `meta.zid`), another's, or unattributable
    /// (O7); and who HOLDS it — `live` (its address held an instance token,
    /// and whether the owner's session answered), `no_instance` (a value
    /// answered and presence shows no instance), or `unattributed`. A
    /// snapshot is collected OVER a span, never at an instant, and every
    /// rendering says so. Exit 0 wrote the file, 2 nobody answered (silence
    /// is not a snapshot).
    Snapshot(SnapshotArgs),
    /// The data-flow graph: each role bound to the providers it selects.
    ///
    /// Read from descriptors and interface tokens only, never inferred from
    /// traffic (spec §3.2 R3): a node per service, and an edge per binding
    /// that selects a provider present now — the edges the runtime itself
    /// computes. A role whose bindings select nothing stays on its node with
    /// no edge; whether that is wrong is `doctor`'s question. An instance
    /// whose descriptor did not answer is listed, because its roles and its
    /// tokenless interfaces are missing from the graph. `--dot` emits
    /// Graphviz (pipe to `dot -Tsvg`).
    Graph(GraphArgs),
    /// Compare two contract revisions: compatible, review or breaking.
    ///
    /// The contract CI's own classifier (spec §9.8, FULL_TRANSITIVE within a
    /// major, both directions), on two revisions each given as an authoring
    /// file (`*.toml`), a bundle file (`*.bundle.json`), or `<iface>[@<fp>]`
    /// — a revision `--contracts` holds, or one a provider's descriptor
    /// names, retrieved from its holder (spec §8.4); a fingerprint prefix is
    /// enough when it names one revision. Exit 0 compatible, 1 review or
    /// breaking (the finding), 2 no verdict: an input that does not read, or
    /// a revision that could not be had.
    Compat(CompatArgs),
    /// Serve one operation of an interface as a mock owner, and log each call.
    ///
    /// A real zk2 service at the address you name (P3, spec §6): an
    /// instance, a descriptor (its `meta` carrying the synthetic marker) and
    /// tokens, brought up by the runtime in §8.2's order. The operation
    /// answers every call with one fixed reply — JSON encoded as the
    /// contract's response type, as `call` encodes a request; bytes for a
    /// raw type; synthesized when omitted — or refuses it with --refuse.
    /// Every other operation of the interface is answered too, never silent
    /// (O3): an optional one `unavailable`, a required one `internal`. Each
    /// call is logged as it is answered: its key, what it binds, the request
    /// decoded through the bundle, and the metadata the caller claims (O7).
    /// An address whose instance token is already present is refused unless
    /// --i-know. Ends at --count calls, after --for, or on ctrl-c.
    Serve(ServeArgs),
    /// Bring up a mock owner publishing every resource of its contracts.
    ///
    /// Contract-driven (#612, FJ8a): a real zk2 service at the address you
    /// name (P3, spec §6) — an instance, a descriptor (its `meta` carrying
    /// the synthetic marker {"synthetic":true,"tool":…,"seed":…}) and tokens
    /// — publishing every stream, state and event resource of each interface
    /// through the runtime's writers: the contract's QoS and `Encoding`,
    /// every value stamped in band under the instance's run (S1, §4.3; runs
    /// from --run-file when given), each event on its own key, its run and
    /// seq (§2.6),
    /// events within their declared rate. Every operation answers each call
    /// with one synthesized response. Payloads are synthesized from the
    /// bundle, deterministic per --seed: JSON Schema values that validate,
    /// protobuf messages with every field filled, raw bytes of the media
    /// type's size class. The full plan prints BEFORE anything is brought up.
    /// An address whose instance token is already present is refused unless
    /// --i-know.
    Gen(GenArgs),
    /// Listen for raw scouting Hellos: zid, whatami, locators.
    ///
    /// The layer *below* `namespace list`: no session is opened, so this answers
    /// "is anything out there at all" and "is multicast working on this
    /// segment". It is also the one zenctl verb where multicast is ON by
    /// default — scouting is the point, and a scout only listens for Hellos
    /// and joins nothing.
    Scout(ScoutArgs),

    // ── Judgement: exit-coded, under one contract (`crate::exit`) ─────────
    /// Exit-coded assertions: 0 clean, 1 a finding, 2 no verdict.
    ///
    /// All on one contract: 0 = clean, 1 = a finding, 2 = no verdict (the
    /// question could not be asked or proven). Everything under here reserves
    /// its 2 — which is what makes `check expect --absent` legitimate at all,
    /// and what stops a dead bus reading as a pass. CI recipes should run
    /// isolated (tooling guide §8.1): multicast scouting off, gossip on, explicit
    /// endpoints — a test that scouts is not isolated, and the contamination
    /// flows both ways.
    #[command(subcommand)]
    Check(CheckCmd),
    /// Explain why a key or a service is silent, rung by rung
    ///
    /// zk2's ladder (#702), read through a session in the deployment's
    /// namespace and stopped at the first rung that establishes a cause:
    ///
    ///   namespace   the wire key sits under --namespace (spec §1.6); a key of
    ///               another deployment is not guessed at
    ///   key         it is a zk2 key (§1.1); a control key is judged as its
    ///               service
    ///   presence    a token of its service is visible to this reader (§8.1);
    ///               none is "no token visible to this reader", since a read
    ///               access control refuses is complete and empty too
    ///   descriptor  served, implementing the interface, exposing the
    ///               resource — or `unavailable` with its cause, or gated on
    ///               a capability not held (§3.3)
    ///   contract    the revision it names is retrievable and verifies, and
    ///               declares the resource (§8.4)
    ///   answer      the owner's state GET (S4: a deletion is a cause), a
    ///               stream's sample within --for, a union storage's
    ///               occurrence (§2.6); an operation is never called
    ///   last-known  after the owner's silence only: what an archive still
    ///               holds — last-known, never current (S6)
    ///
    /// TARGET is a wire key, the namespace included (`prod/zk2/…`), or a
    /// service address `<system>/<service>`, judged up to its contracts. Exit
    /// 1 when a cause is established — a cause is the finding — 0 when every
    /// rung is healthy and the key answers, 2 when a rung is unobservable (a
    /// read that timed out, a descriptor or an owner that did not answer), an
    /// operation's answer was not asked, or the run could not start.
    #[command(verbatim_doc_comment)]
    Why(WhyArgs),
    /// Judge a zk2 deployment against the core: one verdict per check.
    ///
    /// Thirty-seven checks, each a question whose finding is the yes:
    /// split-brain (§6; of an interface a major of redundancy governs, its
    /// first question's split, whatever the holders' marks), binding-unsatisfied
    /// (§3.2), contract-drift (§9.8), contract-unavailable (§8.4),
    /// descriptor-invalid (§3.3), token-missing (§8.1), presence-over-budget
    /// (§8.3), storage-on-state (§4.2 S4), archive-unaligned (§4.4),
    /// state-stamp-foreign (S1–S2, with --deep), shm-memlock-low (§7.4),
    /// admin-unreachable, router-version-skew; health.v1's health-failed and
    /// health-degraded (a service at that level), health-stale (a status not
    /// confirmed within 60 s, never a level) and health-inconsistent (a
    /// status better than a check, in both readings), a status's age read
    /// only with --clocks-synced; and hostid.v1's hostid-duplicate (two
    /// sessions claiming one minted address, the cause undecided);
    /// population-over-bound (§2.7, with --deep: an owner holding more live
    /// members of a templated state than its bound, by its own GET); and
    /// config.v1's config-projection (a status off its view's projection in
    /// both of two readings), config-overdue (a view its owner's own clock
    /// put past its pending change's deadline by more than 60 s),
    /// config-unpersisted (info: a value a restart would not keep) and
    /// config-desired (a desired document refused or failed), the last two
    /// read only with --clocks-synced; and alarms.v1's alarm-key (a key that
    /// does not re-derive from its document; a warning when it does only
    /// through the sanitizing step) and alarm-stale (a present owner's firing
    /// alarm unconfirmed beyond 900 s, read only with --clocks-synced); and
    /// telemetry.v1's telemetry-declaration (a warning: a metric resource
    /// whose declaration is invalid, so no reader reads its members) and
    /// telemetry-sample (with --deep: a state metric member's reply that does
    /// not conform; one that does not decode, or under an invalid
    /// declaration, leaves it unobservable); and desired.v1's desired-refused
    /// (a target whose last act on its author's document was refused or
    /// failed), desired-behind (a target not yet converged on a version its
    /// author stamped longer ago than --desired-behind, read only with
    /// --clocks-synced: one reading never finds a target behind) and
    /// desired-last-known (info: a target running a document read from an
    /// archive), each reading a desired.v2 role by its own major, whose
    /// version has no time for desired-behind to age; and redundancy's
    /// redundancy-vacancy (a warning: an interface either major governs,
    /// with candidates and no incumbent in both of two complete presence
    /// reads); and timing.v1's timing-declaration (a
    /// warning, from the contracts: an invalid timing value, a deadline
    /// below its period, or timing keys on a resource that is not a stream
    /// or on a requirement); and arbitration.v1's arbitration-declaration (a
    /// running consumer's role carrying arbitration.policy, read from its
    /// descriptor and contracts over every revision of the required
    /// interface in hand: an error when its declaration is invalid, a
    /// warning when its binding has a wildcard or a shadowed entry); and,
    /// with --deep, off state-stamp-foreign's GET, packed-refused (§7.6, an
    /// error: a packed state value its layout refuses under CH's tag, the
    /// refusal named) and freshness.v2's state-unconfirmed (a warning: a
    /// collection's member last confirmed longer ago than its horizon, read
    /// only with --clocks-synced, dated through --catalog). A
    /// standby is never token-missing, and
    /// hostid-duplicate does not count a recognised one. The deployment is
    /// read through a session in its namespace; the routers' admin space and
    /// the presence domain through one in no namespace. A check whose input
    /// could not be had is unobservable, with the reason — never clean — and
    /// so is every check that reads presence when no zk2 token is visible.
    /// Exit 0 every check asked is clean, 1 a finding at or above --fail-on
    /// (default warning), 2 no verdict: a check left unobservable, an empty
    /// scope, or a run that could not start.
    Doctor(DoctorArgs),
    /// Read every service's health.v1 or health.v2, or one's: healthy, unhealthy, stale.
    ///
    /// health.v1's and health.v2's reader (spec/profiles/health/v1.md
    /// §2.11, v2.md §2.11), through a session in the deployment's
    /// namespace: presence and each descriptor — a service implements a
    /// major when its descriptor lists it, token or not (§2.7), and is read
    /// by health.v2 where it lists both (v2 §2.12) — then two readings, each
    /// two GETs, of the owners' health.v2/state/** and health.v1/state/**,
    /// each of which answers a status and its checks together (§2.4), after
    /// a window's subscription to every status and to the faults. Per
    /// service, §5's questions: is it healthy (healthy; unhealthy at its
    /// level, by its status or a current check worse than it; stale, which
    /// is never FAILED and never down); does its status agree with its
    /// checks (a break seen in both readings is the finding, and under
    /// health.v2 one seen in one reading whose two snapshots are one
    /// instant); is its clock ahead (under health.v1, a clock_ahead fault
    /// no heartbeat with its time known followed; under health.v2, the last
    /// heartbeat read has its time ahead, and a fault answers nothing); and
    /// the roll-up, the worst established level over both majors, with
    /// every verdict counted apart. A health.v2 word is shown by its name
    /// where the tables of the revisions its owner's descriptor names name
    /// it (--contracts, else retrieved from the bus), as its number where
    /// none in hand does, and never as another revision's name. An absent service is not asked — presence's word, not
    /// a level — and an archive's status for it is shown last-known, never
    /// current. A status reply's age needs a trusted clock: the window
    /// measures one on the owners' live puts, or --clocks-synced takes the
    /// deployment's word. Exit 0 every service asked is healthy, 1 a finding
    /// (unhealthy, stale, a break, a clock ahead), 2 no verdict: a service
    /// unobservable, none asked, or a run that could not start.
    Health(HealthArgs),
    /// Read the alarms a selector reaches, either major's: is anything firing?
    ///
    /// alarms.v1's and alarms.v2's reader (spec/profiles/alarms/v1.md §2.14,
    /// §2.15; v2.md), through a session in the deployment's namespace:
    /// presence and each descriptor — an owner implements a major when its
    /// descriptor lists it, token or not (§2.13), and one listing alarms.v2
    /// is read by that text (v2 §2.1) — then S4's GET of the alarms the
    /// selector reaches, merged by the owner's stamp with what a subscription
    /// heard when --for listens; a selector names owners, not a major, so
    /// each owner it reaches is read by the major its descriptor lists (v2
    /// §2.17). An alarms.v2 owner's slots are read by identity, named by the
    /// table of the revision its descriptor names (--contracts, else
    /// retrieved) or its slot's words, and its alarms are known whole by one
    /// complete snapshot, with an entry or with none (v2 §2.15). Every
    /// archive's last-known documents, which
    /// are shown, never current, and name owners a complete presence read
    /// no longer finds (absent, not asked). Per alarm, §5's questions: is it
    /// firing (a fresh firing document of the present instance; resolved, a
    /// delete, or a key its owner's alarms, known whole, do not hold, is
    /// no; stale, a loss no GET has healed, an earlier instance's put, are
    /// never yes or no); is it past its horizon, its owner present; does its
    /// key re-derive from its document. Per owner, whether its alarms are
    /// known whole: a complete GET it answered, or a complete empty one and
    /// a lossless window longer than 900 s, the owner present throughout.
    /// Over the scope, "is anything firing at or above --at-least?": yes on
    /// any alarm firing at or above it, whatever else is known; no only
    /// when the presence read that found the owners was complete, every
    /// owner asked is known whole, and none of its alarms that may be at or
    /// above it is unobservable. A reply's age needs a trusted
    /// clock: --clocks-synced is the deployment's word, or the window
    /// measures one on a live put. Exit 1 an alarm firing at or above the
    /// floor (the finding), 0 none, every owner asked known whole, 2 no
    /// verdict: an owner or an alarm unobservable, a presence read possibly
    /// incomplete, no owner asked, or a run that could not start.
    Alarms(AlarmsArgs),
    /// Read telemetry.v1 metrics: kind and unit, conformance, continuity, rate
    ///
    /// telemetry.v1's reader (spec/profiles/telemetry/v1.md §2.5–§2.11),
    /// through a session in the deployment's namespace: presence and each
    /// descriptor, the revisions they name, and every metric resource those
    /// declare (a stream or state with a telemetry.* annotation, or typed by
    /// the profile's Point, known by its artifact's id) — those the
    /// selector reaches when one is given. Then one queue fed by the owners'
    /// instance and member tokens and each resource's members, a seed of
    /// presence, and, over --for, S4's GET of each state metric resource,
    /// merged by the owner's stamp. Per resource, whether its declaration is
    /// valid;
    /// per member, its kind and unit (the declared ones, else a Point's; a
    /// unit absent is unknown, never dimensionless), each sample's
    /// conformance with its reasons, and each pair of consecutive conforming
    /// samples: its continuity (same_epoch, reset, decreased), with how its
    /// epoch was had — in-band (a Point's epoch, a bare counter's Epoch
    /// attachment), by presence (one instance alone throughout, with no
    /// loss), or assumed — and a counter's rate with its unit. A decrease
    /// with no established epoch is a reset, never a finding and never a
    /// negative rate. No clock is trusted: a rate is timed by the Points'
    /// timestamps, the owner's stamps, or this host's receipt. Per counter
    /// or histogram read, did it go backwards within one epoch: it could not
    /// tell when no pair of it formed (one sample in the window, say), or
    /// when its every pair was assumed — and another member's established
    /// pair answers nothing of it (telemetry.v1 §5, 0.4). A sample that does
    /// not decode, or any of a member whose declaration is invalid, leaves
    /// "did every sample conform?" unanswered, whatever conformed beside it
    /// (§5, 0.5). Exit 1 a sample that does not conform, or a decrease within
    /// an established epoch (the findings); 0 every question asked answered
    /// without one; 2 no verdict: no metric resource in scope, no sample in
    /// the window, a sample that could not be read (undecodable, or under an
    /// invalid declaration), a counter or histogram that could not tell (no
    /// pair formed, or every counter's or histogram's pair assumed: no
    /// in-band epoch, and presence unobservable or establishing none), or a
    /// run that could not start; its reason names the first member that
    /// could not tell, and a narrower selector asks the rest.
    ///
    /// telemetry.v2 (spec/profiles/telemetry/v2.md §2.16–§2.21, #983): a
    /// frame resource of a contract that uses it reads by its
    /// telemetry.series, each series field a member of its own, the frame
    /// key and the field, beside any stream it mirrors and never paired with
    /// it. A record that includes the field with a value is a sample; every
    /// other reading is none, never 0. A counter's pairs are of one epoch
    /// within one run, in band, with no presence: a 64-bit one's decrease is
    /// the finding, a narrower one read in its serial window, a step outside
    /// it unobservable (wrap_or_decrease) and the member could not tell. Its
    /// rate is timed by its records, its basis named; a scheduled one is
    /// reported with its bound, never as measured.
    ///
    /// --format json is one document: `report` ("telemetry"), `namespace`,
    /// `selector`, `presence` (the seed's `selector`, `complete`, `services`
    /// and `basis`; absent across a face), `across_face`, `window_s` (from
    /// the window's opening), `asked`, `totals` (`resources`, `invalid`,
    /// `members`, `samples`, `conforms`, `does_not`, `unobservable`, `pairs`,
    /// `decreased`, `established`, `assumed`, and `unanswered`: the members
    /// whose continuity could not be told), `judgement`, `rows` and `notes`;
    /// and `lost`, `refused`, `unresolved`, `skipped` and `unobservable` when
    /// there is something to say. The `judgement` is the exit code's:
    /// `answer` `established` (a finding, 1), `not_established` (none, 0) or
    /// `unobservable` (no verdict, 2), with its `reason`. A `resource` row:
    /// `address`, `iface`, `fingerprint`, `resource`, `selector`,
    /// `declaration` (`answer` `declared` or `invalid`, its `reasons`, and the
    /// `carrier`, `kind`, `unit`, `buckets`, `semantic` and `epoch_in` it
    /// declares, a frame resource's carrier `frame` with its `series` or its
    /// `problems`, `says` in words) and `members` heard. A `member` row:
    /// `key`, `address`, `iface`, `resource`, a frame's `field` and the
    /// `mirrors` it borrows its kind and unit from, `kind` and `kind_from`,
    /// `unit` and `unit_from` (absent when unknown, never dimensionless),
    /// `samples` (`received`, `conforms`, `does_not`, `unobservable`,
    /// `problems`, a frame's `no_sample` by reading, …),
    /// `latest`, `rate`, `continuity` and `pairs`. `continuity` is the
    /// member's answer in the judgement's tokens (`answer`, `reason`;
    /// `not_asked` for neither a counter nor a histogram), `pairs` (every
    /// pair formed), `pairs_listed` (how many the row's `pairs` holds: the
    /// latest 16, fewer than `pairs` when it is a tail), then the pairs
    /// counted by answer and by how their epoch was had. Each of `pairs`,
    /// oldest first: `earlier` and `later`, `continuity` (`same_epoch`,
    /// `reset`, `decreased`, `unobservable` for incomparable, `not_asked`),
    /// `epoch` (`established` or `assumed`), `via` (`in_band` or `presence`;
    /// absent when assumed), `presence` (`observed`; `spans_loss`, a loss
    /// between the two arrivals; `none`, no presence at either, as across a
    /// face), `rate` and `rate_unit` or `no_rate` (`reset`, `decreased`,
    /// `elapsed`, `kind`, `wrap_or_decrease`), `base` (the rate's time base:
    /// `timestamp`, `stamp` or `arrival`, a frame's `record` or `arrival`),
    /// `elapsed_s`, and a frame's `time_basis` (`measured`, `scheduled` with
    /// its `jitter_ms`, `arrival`). A field absent is a question
    /// not asked, never null; ndjson carries the same, the envelope first,
    /// then a line per row.
    Telemetry(TelemetryArgs),
    /// Read timing.v1 streams: deadline met, period kept, a sample expired
    ///
    /// timing.v1's tool (spec/profiles/timing/v1.md §2.7, §5), through a session
    /// in the deployment's namespace: presence and each descriptor, the
    /// revisions they name, and every timed stream those declare (a stream
    /// with a timing.* annotation) — those the selector reaches when one is
    /// given. The owners' instance, interface and member tokens are followed
    /// on a watch session of their own, each member's samples subscribed to,
    /// both into one queue, each arrival read in the subscriber's callback on
    /// this host's monotonic clock and its wall clock. The window starts once
    /// a presence read made after the watch session's round trip, and the
    /// descriptor of every instance it shows, both stand (text 0.2, F-263),
    /// when stderr says "listening"; that is every member's subscription start.
    /// Per member it held: did it meet its deadline (a miss reported while its
    /// owner was present, nothing lost, is the finding; one only while its
    /// owner was unconfirmed, absent or unseen is unobservable, and a miss is
    /// never "down"), did the owner keep its period ((arrivals + 2) × period
    /// at least the span, over a span of three periods or more; not kept with
    /// the owner present throughout and nothing lost is the finding), and did
    /// a sample arrive expired (its age, this host's wall clock at its arrival
    /// less the owner's stamp, less ε above the lifespan; only on a stated
    /// --clock-bound, never the HLC's delta, and only on a stamp whose id is a
    /// descriptor's meta.zid). Each in the fixtures' tokens (yes, no,
    /// unobservable, not_asked, not_this_profiles) with its reason, and each
    /// read over a resource and the run by its finding (text 0.2, F-264).
    /// Across a constrained face the deadline and the period are unobservable
    /// (§2.8) and the lifespan is judged on the meta.zids --owner-zid states.
    /// Exit 1 on a finding (a deadline missed with the owner present and
    /// nothing lost, a period not kept likewise, a sample expired); 0 when
    /// every question asked is answered on its other pole over the run; 2 no
    /// verdict: no timed resource in scope, no member held, a question
    /// unobservable (a lifespan with no --clock-bound, `no_bound`, among them),
    /// or a run that could not start.
    ///
    /// --format json is one document: `report` ("timing"), `namespace`,
    /// `selector`, `across_face`, `clock_bound_ms`, `opening` (`presence`:
    /// `complete`, `incomplete`, `cut_off`, `unsettled`, `failed` or
    /// `across_face`; `selector`, `instances`, `descriptors` answered,
    /// `unanswered`, and `stood`: whether the window's start is §2.7's),
    /// `window_s`, `asked`, `run` (the three questions over every member:
    /// `deadline`, `period`, `lifespan`, each `answer`, `first` member giving
    /// it with its `reason`, `members` counted by answer, `finding`),
    /// `judgement`, `rows` and `notes`; and `lost`, `refused`, `unresolved`,
    /// `skipped` and `unobservable` when there is something to say. A
    /// `resource` row: `address`, `iface`, `fingerprint`, `resource`,
    /// `selector`, `declaration` (`declared` or `invalid`, its `reasons`,
    /// `period_ms`, `deadline_ms`, `lifespan_ms`, `below_period`, `says`),
    /// `bound`, `owner` (`present_throughout`, `at_end`, `zids`, `tokenless`),
    /// `members`, `beyond_bound` and `questions`, as `run`'s. A `member` row:
    /// `key`, `address`, `iface`, `resource`, `known`, `held_ms`, `arrivals`,
    /// `span_ms`, `missed`, `missed_present`, `misses` (each `at_ms`, `due_ms`,
    /// `by_ms` from the window's start, and the `owner`'s state), `met`,
    /// `ended` (`at_ms`, `reason`: `gone` or `forgotten`), `deletes`,
    /// `lifespans` (`judged`, `live`, `expired`, `unobservable`, `reasons`),
    /// and `deadline`, `period` and `lifespan`, each `answer`, `reason`,
    /// `says` and `finding`. A field absent is a question not asked, never
    /// null; ndjson carries the same, the envelope first, then a line per row.
    Timing(TimingArgs),
    /// Read desired.v1 and v2 targets: has each converged on its author's document?
    ///
    /// desired.v1's tool (spec/profiles/desired/v1.md §2.17, §5), through a
    /// session in the deployment's namespace: presence and each descriptor — a
    /// target lists a role on a desired resource, bound to one author (§2.3) —
    /// the revisions they name (retrieved, or held by --contracts), the
    /// target's report of each role's slice, found by type identity
    /// (desired.v1.Report, §2.10), and S4's GET of the slice from its author;
    /// an absent author's slice is read from every archive's last-known, shown
    /// and never current. The slice is the author's declaration and the
    /// target's binding; with no revision of the author's interface in hand,
    /// every template the target's requirement names, filled as its binding
    /// says, under either kind token, state or @state, is a candidate, and the
    /// one its report's key claims is the slice (text 0.5). A role a revision
    /// in hand, named or held, shows on no desired resource is not the
    /// profile's: not asked, not_a_target; one whose requirement names two
    /// desired resources is an invalid binding, two_documents, with no slice
    /// (text 0.6). A role whose declaring contract the descriptor names and no
    /// revision of it in hand declares has its requirement unread: no binding
    /// problem is read, never every resource, and it answers unobservable,
    /// no_report, requirement_unread beside (text 0.8). Per role, §5's four
    /// questions: has the target converged on its author's current document
    /// (yes: the same stamp, converged or reverted; no: refused or failed; not
    /// yet: no act, an earlier time of the same id, or another id); is its last
    /// act refused or failed; is what it acted on last-known; is a desired
    /// document in force. An absent target, or a role unbound (the kill switch)
    /// or not listed, is not asked; a presence read possibly incomplete, a
    /// descriptor or a report not read, a report unreadable, malformed or
    /// stale, its author absent, or its author's GET silent or incomplete,
    /// answer nothing. With --for, the reading is made again every 500 ms while
    /// an answer may move: a target "not yet" on one version of its author's
    /// for the whole window is behind (the finding, text 0.4: every reading
    /// over the window, the first and the last that far apart, text 0.5), and
    /// with --clocks-synced one not yet on a version stamped more than the
    /// window and the delta before its slice GET was answered is at once. Exit
    /// 1 a refused or failed act, or a target behind past --for (the findings);
    /// 0 every role asked converged on its author's current document, none
    /// refused; 2 no verdict: not yet, unobservable, an author absent, nothing
    /// asked, or a run that could not start.
    ///
    /// desired.v2 (spec/profiles/desired/v2.md §2.10, §2.17, §2.18) is read
    /// beside it, per role: a role whose author's revision lists desired.v2 is
    /// read by it, and each row names its `profile`. Its report is the packed
    /// Report on the resource of the target's contract whose `desired.report`
    /// names the role, read under its envelope's tag: a record core §7.6
    /// refuses is unreadable, with its token, and one with a finding
    /// malformed, its record shown; neither answers anything. A refusal's
    /// place and line are indices, shown as the words that contract's
    /// `desired.pointers` and `desired.details` hold, an index no table in
    /// hand names as its number. The author's version is its member read's
    /// snapshot: an entry's or a tombstone's in-band stamp, written
    /// <run>/<seq>, never a time; a snapshot with no entry is the author's
    /// word that it holds no document, read only under the run of the report's
    /// observed version (not yet, behind, or yes, reverted), and under another
    /// run unobservable, author_silent. The versions compare by run and seq:
    /// a lower seq of the same run is behind, another run other_epoch. With no
    /// revision of the author's interface in hand such a role has no slice,
    /// the target alone giving none: no GET is made, converged is not asked
    /// where the author is absent and unobservable, author_not_read,
    /// otherwise, and the three other questions are answered from the report;
    /// --contracts gives the revision. A version has no time, so only --for's
    /// readings find a target behind, never --clocks-synced. With no revision
    /// of the author's in hand, a role is read as desired.v2's when a
    /// `desired.report` of its target's contract names it, unless only a
    /// desired.v1.Report claims it.
    ///
    /// Across a constrained face (--across-face; desired.v1 §2.14, §2.17
    /// step 2; desired.v2 §2.14), where presence and descriptors do not
    /// cross, the deployment's word stands for both: the target and --role,
    /// bound to --author, or unbound, the kill switch (--unbound), its
    /// parameters as the author's declaration in --contracts orders them
    /// (or --param); the revisions are the ones --contracts holds, the
    /// role's declaring contract and the author's. Nothing of presence is
    /// read; the target's report and the author's slice are one GET each,
    /// each waiting at least the face's reply_timeout_ms with --face-policy
    /// and --face (observer §7.5). A report that did not cross answers
    /// unobservable, nothing_crossed.
    ///
    /// --format json is one document: `report` ("desired"), `namespace`,
    /// `target` and `role` when asked, `presence` (`selector`, `complete`,
    /// `services`), `window_s`, `readings`, `clock`, `asked`, `judgement`,
    /// `rows` and `notes`, and `unobservable` when the reading could not be
    /// made. A `desired` row: `target`, `role`, `profile` (`desired.v1` or
    /// `desired.v2`, the major it was read by), `listing` (`bound`, `unbound`,
    /// `not_listed`, `unread`), `interface`, `resource`, `slice` and
    /// `slice_from` (`author_contract`, `offline_contract`, `requirement`),
    /// `declaration_invalid` and `binding_invalid` when there is something to
    /// say, `requirement_unread` (the declaring contract, when no revision of
    /// it in hand declares the role), `report` (`key`, `document` as the target
    /// put it, or `unreadable`, with `differing`, the other reports' keys, when
    /// two claim the slice and differ; `findings`, `stamp`, `freshness`; for a
    /// desired.v2 one `document` is the profile's reading, a version
    /// `<run>/<seq>` and a refusal's `pointer` and `detail` indices, with
    /// `place` and `line`, the contract's words, where a table in hand names
    /// them, `record`, a malformed one's fields, and `inband`, its put's own
    /// stamp), `author` (`address`, `presence`, `current`: `put`, `delete`,
    /// `silent`, `incomplete` or `not_read`, and under desired.v2 `entry`,
    /// `tombstone`, `no_entry` or `unstamped`; its `stamp` as the profile
    /// writes one, a no-entry snapshot's `run`, `why`), `archived` (an archive's last-known, never current), `answers`
    /// (`converged`, `refused`, `last_known`, `in_force`, each an `answer` —
    /// `yes`, `no`, `not_yet`, `unobservable`, `not_asked` — a `reason` in
    /// conclusions.json's tokens and `says` in words) and `behind` (`version`,
    /// `since_s`, `by`: `window` or `clock`) when a target was behind past
    /// --for.
    Desired(DesiredArgs),
    /// Read redundancy: does exactly one instance serve each governed interface?
    ///
    /// redundancy's tool, of either major (spec/profiles/redundancy/v1.md
    /// §2.15, §5; v2.md §2.15), through a session in the deployment's
    /// namespace that holds no liveliness subscriber and no claim: two reads
    /// of the address's @zk/** a grace apart (core §6), each with the
    /// descriptor of every instance it found, and the revisions they name
    /// (retrieved, or held by --contracts). An interface is governed when
    /// its contract lists redundancy.v1 or redundancy.v2 in uses, the
    /// governance read from every candidate's revision: a redundancy.v1
    /// candidate and a redundancy.v2 one with one election are one
    /// election. Every one in scope is asked, an interface not governed only
    /// when named by --iface. Each instance is shown with the run and the
    /// zid its descriptor states. Per address and interface, §5's
    /// four questions: is it served by exactly one incumbent (no: a split,
    /// two or more holders of its token in both reads, or a vacancy in
    /// both); is there a vacancy (yes, lasting: no holder in either read,
    /// a candidate present); how many stand by (informative, exact or a
    /// lower bound); and, of each instance, is it a standby or a twin (yes:
    /// a holder of a split, a holder marked standby, a holder not listing
    /// it, or a listing unmarked with no token, each in both reads). A read
    /// not complete answers nothing it decides; a session cut off makes no
    /// read. Exit 1 a split, a vacancy in both reads, or a twin (the
    /// findings); 0 every governed interface asked served by exactly one
    /// incumbent, each instance the incumbent, a standby or no candidate; 2
    /// no verdict: an answer unobservable, nothing governed in scope, an
    /// interface not this profile's, or a run that could not start.
    ///
    /// --format json is one document: `report` ("redundancy"), `namespace`,
    /// `service` and `iface` when asked, `apart_s`, `across_face`, `asked`,
    /// `reads` (each `complete`, `reason`, `instances`), `judgement`, `rows`
    /// and `notes`, and `unobservable` when nothing could be read. An
    /// `interface` row, one per governed interface: `address`, `iface`,
    /// `governance` (`claim`, `external`, `not_governed`, `no_contract`,
    /// `disagree`) and `governance_says`, `majors` (the majors its governed
    /// revisions use, `redundancy.v1`, `redundancy.v2`), `holders`, `one_incumbent`,
    /// `vacancy` and `standbys` (each an `answer` — `yes`, `no`,
    /// `unobservable`, `not_asked`, `not_this_profiles` — a `reason` in
    /// conclusions.json's tokens and `says` in words; `standbys` with its
    /// `count` and `exact`), and `instances` (each `instance`, `run` and
    /// `zid` as its descriptor states them, `first` and `second` as the
    /// reads showed it — `token`, `listing` — its `twin`
    /// answer and its `role`: `incumbent`, `standby`, `twin`,
    /// `not_a_candidate`, `unknown`).
    Redundancy(RedundancyArgs),
    /// Read arbitration.v1: which provider does each arbitrated role follow?
    ///
    /// arbitration.v1's tool (spec/profiles/arbitration/v1.md §2.14, §5),
    /// through a session in the deployment's namespace: presence and each
    /// descriptor of the consumers in scope (the address given, or every
    /// one), the revisions they name, and the bound providers' descriptors
    /// and revisions. Each role a descriptor's requires lists that carries
    /// arbitration.policy (or whose declaring contract is not in hand; or the
    /// one --role names) is read from the contract declared_by names at the
    /// revision the descriptor lists, over every revision of the required
    /// interface in hand (offline or retrieved), its binding in order and its
    /// parameter bindings (self.system and self.service the consumer's own).
    /// With --role and no consumer's descriptor listing it, each contract in
    /// --contracts declaring the role is read with no descriptor: the
    /// selection and the binding are not asked (no_descriptor, text 0.2,
    /// F-272). The tool then listens --for seconds with a view of its own:
    /// the providers' interface tokens followed on a watch session of its
    /// own, each entry's stream subscribed to, every arrival read in its
    /// subscriber's callback, decided by the profile's arbiter on this
    /// host's monotonic clock. That view is the tool's, never the consumer's:
    /// its samples ride another path, with another latency and loss. Per
    /// role, §5's three questions in the fixtures' tokens (yes, no,
    /// unobservable, not_asked, not_this_profiles) with their reasons: is
    /// the declaration valid (no, invalid, with its reasons in §2.2's order:
    /// the consumer refuses to start); which provider does the tool's view
    /// select (no, dead_man after listening one deadline; unbound is
    /// informative; unobservable, listening, before one deadline with
    /// nothing eligible, and lost when the tool lost samples within the
    /// last deadline); and does the binding leave a priority to an order
    /// nobody chose (yes, a warning: a wildcard entry, or a shadowed one,
    /// each named). Exit 1 on any question's finding (a declaration invalid,
    /// the view in the dead-man, a wildcard or shadowed entry); 0 when every
    /// question asked answers its other pole; 2 no verdict: an answer
    /// unobservable, nothing arbitrated in scope, or a run that could not
    /// start.
    ///
    /// --format json is one document: `report` ("arbitration"), `namespace`,
    /// `target` and `role` when asked, `listen_s`, `asked`, `judgement`,
    /// `rows` and `notes`, and `skipped` and `unobservable` when there is
    /// something to say. A `role` row: `consumer` and `instance` (absent with
    /// no descriptor), `role`, `iface` (the required interface),
    /// `declared_by`, `declaring`, `bindings` (null with no descriptor),
    /// `params`, `revisions` (the required interface's read over), and
    /// `declaration` (`answer`, `reason`, `says`, `reasons`, and a valid
    /// one's `policy`, `resource`, `deadline_ms`, `period_ms`), `selection`
    /// (`answer`, `reason`, `says`, `provider`, and `whose`: always "the
    /// tool's own view"), `binding` (`answer`, `reason`, `says`, `wildcards`
    /// and `shadowed` as 0-based positions, `wildcard_entries`,
    /// `shadowed_entries`), each with `finding` when it is one; `view` when
    /// it listened (`whose`, `listened_ms`, `lost`, `active`, `watching`,
    /// `governed`, `switches`, each `from`, `to`, `cause`, `at_ms`, `last_ms`
    /// from the view's start, `providers` in rank order, each `address`,
    /// `delivered`, `not_active`, `deleted`, `expired`, `not_incumbent`,
    /// `withdrawn`, `discards`, `reads`, `round_trips`); and `notes`.
    Arbitration(ArbitrationArgs),
    /// Watch conditions on the bus and print each state change as ndjson.
    ///
    /// Emits TRANSITIONS (#227). A foreground observer — explicitly launched, one process per
    /// invocation, no shared state; not a daemon. Each --rule is one
    /// condition from a CLOSED vocabulary (no expressions, no templating);
    /// every genuine state change prints one line
    /// {"row":"transition","rule":…,"from":…,"to":…,"at":…,"evidence":…} and
    /// an unchanged tick prints nothing. Three states, not two (observer §1; tooling guide O6):
    /// ok / firing / unobservable — a drop under a completeness claim is
    /// "could not tell", never "ok", which is what keeps a 3am page honest.
    /// The first evaluation states each rule's baseline once, from null.
    /// Selectors are wire keys; a payload, a QoS and an address are judged
    /// against the deployment in `--namespace` (zk2's since #612, FJ8b).
    Watchdog(WatchdogArgs),

    // ── Meta ──────────────────────────────────────────────────────────────
    /// Manage named connection contexts (config file).
    #[command(subcommand)]
    Context(ContextCmd),
    /// Inspect, refresh or clear the name cache that feeds shell completion.
    #[command(subcommand)]
    Cache(CacheCmd),
    /// Generate shell completions (bash, zsh, fish, elvish, powershell).
    ///
    /// e.g. `zenctl completions bash > ~/.local/share/bash-completion/completions/zenctl`
    ///
    /// The default script is **dynamic** (issue #54): it calls back into
    /// `zenctl` so service addresses, interfaces and namespaces come from
    /// what the last presence read and `namespace list` saw, cached per
    /// context. Completion never touches the bus, so a `<TAB>` cannot hang
    /// on a deployment that is down. `--static` emits the self-contained
    /// script instead.
    Completions {
        shell: clap_complete::Shell,
        /// Emit the self-contained script: no callbacks, no cached names.
        #[arg(long = "static")]
        static_only: bool,
    },
}

/// The exit-coded assertions (#307). One family, one contract — see
/// `crate::exit`.
#[derive(Subcommand)]
pub(crate) enum CheckCmd {
    /// Wait for an expectation on a zk2 resource, exit-coded for CI.
    ///
    /// An await (#160), written over an address and a resource of its
    /// contract (zk2's since #612, FJ8b): samples (`--at-least`,
    /// `--absent`), rates (`--rate-min`, `--rate-max`), values
    /// (`--valid-payload`: each payload conforms to its declared type),
    /// QoS (`--qos declared`) and presence (`--present`: the address holds
    /// the interface's token). The subscription is the runtime's consumer,
    /// declared BEFORE the window opens (not-asked is not "no", O4); R6's
    /// discards and unresolved samples are counted apart from the lag. Exit
    /// 0 = met; 1 = not met on a clean observation; 2 = the observation
    /// cannot carry the claim (drops under a completeness claim, which
    /// --absent, --rate-max, --valid-payload and --qos declared are; a
    /// presence read that timed out; session failure). `--absent` is
    /// legitimate ONLY because of that 2.
    Expect(CheckExpectArgs),
    /// Read a zk2 resource as a consumer does; do values arrive in a window?
    ///
    /// The consumer-shaped acceptance probe (zk2's since #612, FJ8b): "a
    /// probe MUST build its keys the way the product builds them", and a
    /// zk2 consumer binds a role to providers and reads through the
    /// runtime's consumer (spec §3.2) — so this does exactly that, the
    /// address as its binding, the template values as R2 bindings, a state
    /// resource's current state read from its owner first (S4). The finding
    /// is the NO: exit 0 a value that conforms to its declared type arrived;
    /// 1 nothing usable arrived while a complete presence read shows a
    /// provider holding its token, or no token visible to this reader, or
    /// values arrived and none decoded as their type; 2 the presence read
    /// timed out, or the probe could not stand up.
    Probe(CheckProbeArgs),
    /// Run one service against the contract revision it claims, as a suite
    ///
    /// zk2's conformance suite (#703): the service at SYSTEM/SERVICE, against
    /// the revision of IFACE its descriptor claims (spec §3.3), read through
    /// a session in the deployment's namespace. Every case is one verdict,
    /// on one resource:
    ///
    ///   contract-served  the bundle the descriptor names is served and
    ///                    verifies (§8.4); not asked of an owner on a first
    ///                    hop, which holds none, where no holder serves it
    ///   resource-served  each exposed stream, state and event resource is
    ///                    heard in the --for window, or answers a GET (§8.2)
    ///   payload-type     every sample and reply decodes as its declared type
    ///                    and satisfies it (§7.2, §7.3)
    ///   qos              every sample rode the declared QoS (§2.4)
    ///   operation        a call draws a value on its own key or a valid
    ///                    envelope, never silence (O3); one summary per
    ///                    replier (O6); a response of its type
    ///   fanout-refused   a call over a template's wildcard to an operation
    ///                    that forbids fan-out is refused fanout_forbidden
    ///                    (O2)
    ///   state-stamp      every state mutation and reply carries the owner's
    ///                    in-band stamp, and on core §4.3's table a Zenoh
    ///                    timestamp whose clock is the descriptor's
    ///                    meta.zid, compared by value (S1)
    ///   state-get        the owner answers a GET, each reply carrying its
    ///                    mutation's stamps (S2)
    ///   freshness        each member of a stream or state resource that
    ///                    declares freshness.ttl_s is confirmed within it at
    ///                    the end of the window: by this run's receive
    ///                    clock, or a reply's stamp against a clock trusted
    ///                    to the HLC delta (freshness.v1); a resource with no
    ///                    horizon is not asked
    ///   budget           each templated state holds no more live members
    ///                    than its bound, the descriptor's lowered
    ///                    cardinality else the contract's (§2.7), by the
    ///                    owner's GET: more is the finding, within it a pass
    ///                    only when the GET ran to its final reply; no
    ///                    ceiling and an operation are not asked
    ///   health           the service, when its descriptor lists health.v1,
    ///                    is healthy: unhealthy or stale is the finding
    ///                    (health.v1 §5)
    ///   health-aggregation  its status agrees with its checks: a check
    ///                    worse than a fresh status in both readings is the
    ///                    finding (health.v1 §2.2)
    ///   rate             an event's occurrences per member within its rate
    ///                    (§2.7): n + 1 less than the period apart is the
    ///                    finding in any window; kept is a pass only over a
    ///                    window of a whole period (a minute for low, an
    ///                    hour for rare and burst) that lost no delivery,
    ///                    the owner present throughout
    ///   budget-window    each templated stream or event holds no more live
    ///                    members than its bound, over the window (§2.7): a
    ///                    stream's heard within an hour, an event's within
    ///                    its retention; more is the finding in any window,
    ///                    within it a pass only over a window of at least
    ///                    that span (--for), lost no delivery, the owner
    ///                    present throughout
    ///   config-projection  when its descriptor lists config.v1, its status
    ///                    is its view's projection: a mismatch as the window
    ///                    opens and at its end is the finding (config.v1
    ///                    §2.19)
    ///   config-fresh     its view and its status are each confirmed within
    ///                    60 s at the window's end, never deleted (§2.3)
    ///   config-view      its view is well-formed: its own address and
    ///                    instance, names unique, bounds ordered, no
    ///                    sensitive value carried, no pending change past
    ///                    its deadline by its own clock (§2.2, §2.15)
    ///   config-refusal   each refusal checkable without changing anything,
    ///                    one subject per probe: a set on an undeclared
    ///                    group not_found, on a group outside the allowlist
    ///                    unavailable (config), over the wildcard
    ///                    fanout_forbidden; confirm, cancel and extend with
    ///                    a token naming nothing not_found; persist listed
    ///                    unavailable answered so (§2.5, §2.10, §2.13). Each
    ///                    probe is a dry run against a revision no owner
    ///                    holds; one a broken owner could act on (a control
    ///                    while a change is pending, persist with a last
    ///                    change) only under --i-know
    ///   config-dry-run   a dry run of a hot group's running values answers
    ///                    applied, the revision and the changes as they
    ///                    were (§2.9)
    ///   alarm-key        when its descriptor lists alarms.v1, every alarm
    ///                    key it holds re-derives from its document: a key
    ///                    that is not its document's is the finding, one
    ///                    only through the sanitizing step a pass naming
    ///                    §2.3's SHOULD (alarms.v1 §2.2, §2.3)
    ///   alarm-document   every alarm document it puts is an owner's: strict
    ///                    JSON of the schema, its times in range,
    ///                    observed_at_ms not before timestamp nor on a
    ///                    resolved document (alarms.v1 §2.4)
    ///   telemetry-declaration
    ///                    every metric resource of the interface declares
    ///                    itself validly: an invalid declaration, read from
    ///                    the contract, is the violation (telemetry.v1 §2.2)
    ///   telemetry-sample every sample of a metric resource the window hears
    ///                    conforms, its reasons named when one does not; one
    ///                    that does not decode leaves the case unobservable,
    ///                    never a pass (telemetry.v1 §2.6, §5)
    ///   telemetry-continuity
    ///                    no counter or histogram decreased within an
    ///                    established epoch, in-band or by presence watched
    ///                    over the window; a member that formed no pair, or
    ///                    only pairs whose epoch was assumed, could not tell,
    ///                    and neither can the case (telemetry.v1 §2.10, §5)
    ///   desired-report   when its contract declares a role on a desired
    ///                    resource or a desired.v1.Report resource, every
    ///                    report it puts reads strict and consistent, and
    ///                    each such role has its report: of its slice, or
    ///                    keyless for a role left unbound (desired.v1 §2.10);
    ///                    a desired.v2 role's is the packed report on the
    ///                    resource whose desired.report names it (desired.v2
    ///                    §2.10)
    ///   desired-binding  its descriptor lists each such role with a
    ///                    binding §2.3 reads: one exact author, each target
    ///                    parameter its own self, the author's declaration
    ///                    valid; or unbound and optional, the kill switch
    ///                    (desired.v1 §2.3, §2.12)
    ///   desired-author   every desired resource the interface declares
    ///                    declares itself validly, a target refusing to bind
    ///                    one that does not; a document put again unchanged
    ///                    in the window with no horizon passes, naming
    ///                    §2.11's SHOULD (desired.v1 §2.2, §2.11)
    ///   redundancy-declaration
    ///                    when its revision uses a major of redundancy, the
    ///                    declaration is valid, read by that major, and no
    ///                    descriptor puts the interface in a tokenless set:
    ///                    one running under an invalid one is the
    ///                    violation, since a runtime refuses to start it
    ///                    (redundancy.v1 §2.2, §2.14; redundancy.v2 §2.2)
    ///   redundancy-standby
    ///                    when a descriptor marks the interface standby,
    ///                    every instance so marked in two presence reads
    ///                    holds none of its tokens and answers none of the
    ///                    GETs between them over each state resource's and
    ///                    each fan-out-forbidden operation's wildcard, by
    ///                    replier zid; a pass needs an operation probed,
    ///                    since every operation queryable answers such a
    ///                    call before any handler runs, and a state one
    ///                    holding nothing answers nothing (redundancy.v1
    ///                    §2.4)
    ///   timing-period    each exposed timed stream with a period kept it
    ///                    over the window, read by timing.v1's tool reader:
    ///                    not kept with the owner present throughout and
    ///                    nothing lost is the violation (timing.v1 §2.7, §5)
    ///   timing-deadline  each exposed timed stream with a deadline met it
    ///                    over the window: a miss while the owner was
    ///                    present, nothing lost, is the violation; one only
    ///                    while it was not present is unobservable
    ///                    (timing.v1 §2.5, §5)
    ///
    /// "Lost no delivery" is established, never assumed (§2.7, 0.25): this
    /// run lost nothing, and the resource is reliable with block, which no
    /// router queue drops. A best-effort or drop resource's window never
    /// is, whatever its length, and its case names the QoS. A window's span
    /// counts from its subscription plus --timeout, and the owner is
    /// watched past its end, where a window could pass: the longer of
    /// --lease and --wait-before-close, and --timeout (observer §5.2).
    /// Over the same span this run watches itself (0.27): a transport
    /// of its own session that closed, or a stall of its process longer
    /// than --wait-before-close (or --lease less one keep-alive), means a
    /// router may have given up on it, and no window is lossless.
    ///
    /// A reply's stamp is aged only against a clock this run measured on a
    /// live put of the same clock, or on --clocks-synced; otherwise its age
    /// is unobservable, never fresh. A stale member is a finding about the
    /// value, never about the owner's presence.
    ///
    /// Only operations declared idempotent are called — with a request
    /// synthesized from the bundle — unless --i-know: every other call is a
    /// write. A resource silent in the window is unobservable, never a pass
    /// and never unserved; an operation silent while its service holds its
    /// tokens is a finding (O3), its message naming the access control that
    /// returns empty too (O5).
    ///
    /// Exit 0 every case asked passed, 1 a violation, 2 no verdict: a case
    /// left unobservable, the service not visible, or the run could not
    /// start. A case this run cannot judge here — budget-window over a
    /// window shorter than an hour, or of a best-effort stream — is
    /// --skip'ped rather than left to read 2: not asked neither passes nor
    /// fails. --junit FILE also writes
    /// the suite as JUnit XML: a failure per violation, an error per
    /// unobservable case, skipped per case not asked.
    #[command(verbatim_doc_comment)]
    Conform(CheckConformArgs),
    /// Check one payload against a type of a zk2 contract, exit-coded for CI.
    ///
    /// No bus write (#159): 0 = it conforms, 1 = it does not, 2 = could not
    /// check. The type is the revision's own (zk2's since #612, FJ8b), from
    /// `--contracts` or retrieved from its holders (spec §8.4) — no session
    /// when `--contracts` holds it. A JSON Schema type decodes as JSON or
    /// CBOR and is validated against the type (§7.3); a protobuf type
    /// decodes through the bundle's descriptor set (§7.2); a raw type
    /// declares no structure and cannot be checked (exit 2).
    Schema(CheckSchemaArgs),
    /// Check a router's config against its constrained faces, exit-coded
    ///
    /// `link.v1` §2.15 (#769): for each face of the policy (`--face-policy`),
    /// the router config's block as it guards that face, read from the FILE
    /// through zenoh's own loader. Under a release of the fork, and where
    /// a rule of the FILE states keep_last, it is read as data in zenoh's
    /// shapes, each key that does not read named (#1044, #1332):
    ///
    ///   zk_not_denied              a pair of the nine messages and both
    ///                              flows that no deny of the far principal's
    ///                              policies denies on the namespace's
    ///                              zk2/**/@zk/**; read subject by subject,
    ///                              since any allow wins across subjects. On
    ///                              a link.v2 device face, link.v2 §2.6's
    ///                              carve: every @zk form but the instance
    ///                              subtree on every pair, and that on the
    ///                              eleven outside core §11.2's Own row
    ///   wildcard_downsampling      a downsampling rule on the face's
    ///                              transports that is not one concrete key
    ///   intersecting_downsampling  two of them that intersect
    ///   block_disabled             access control not enabled, `enabled`
    ///                              false or absent, as zenoh reads it: no
    ///                              rule is enforced, so everything crosses;
    ///                              reported beside the rest, which read the
    ///                              block as written (0.7)
    ///   near_subject_on_face       a subject bound to another principal,
    ///                              whatever else it names, or naming a
    ///                              user name and a CN both (0.5), whose
    ///                              link protocols do not keep it off the
    ///                              face's: zenoh ties no credential to a
    ///                              link (§2.4, 0.3, 0.4)
    ///   face_subject_beyond_face   a subject bound by no identity on the
    ///                              face that selects a link protocol
    ///                              outside it, or every one (0.4)
    ///   face_subject_misplaced     a subject bound by no identity on the
    ///                              face not listed in exactly the far
    ///                              principal's policies (0.4)
    ///   face_subject_missing       under allow, a link protocol of the
    ///                              face that no subject bound by no
    ///                              identity selects (§2.4, 0.3)
    ///   narrowed_too_far           under allow, a name whose session over
    ///                              a link protocol it is not kept off
    ///                              matches no subject (0.4); a user name
    ///                              and a CN are each answered by subjects
    ///                              naming that kind alone (0.5)
    ///   window_under_outage        with --window: a listed owner of state
    ///                              whose tombstone window is below the
    ///                              face's max_outage_s (§2.11)
    ///
    /// For a link.v2 policy (#988), the router's transport too (link.v2
    /// §2.19), each key read at the binding's default where the FILE omits
    /// it, or writes routing/interests/timeout as `null`, which zenoh fills
    /// with its default (link.v2 0.18):
    ///
    ///   transport_differs          a key the router runs at another value
    ///                              than the policy's
    ///   wait_under_lease           the router's wait_before_close below
    ///                              its lease, whatever the policy says
    ///   peer_differs               with --peer-config: the far end's lease
    ///                              or keep_alive not the router's (a
    ///                              warning: neither is negotiated)
    ///   face_timestamping          the router stamps what it routes onto
    ///                              the face, read at its mode, `router`
    ///                              where the FILE states none (a warning,
    ///                              core §8.2; link.v2 0.13)
    ///   catalog_mismatch           with --catalog: the catalog the far side
    ///                              holds is not the policy's
    ///   keep_last_unsupported      a downsampling rule on the face's
    ///                              transports that states keep_last, under
    ///                              a binding whose zenoh has no such
    ///                              option and refuses the file (link.v2
    ///                              0.49)
    ///
    /// and the block against the whole plan the same face policy, enrollment
    /// and contracts compile to, as `acl gen --check` compares them: rules,
    /// subjects, policies, the downsampling items, the south region. Opens
    /// no session: what a router runs is not on the bus (core §11.3), so the
    /// block judged is the file somebody says it runs.
    ///
    /// Exit 0 every face guarded as planned, 1 a finding or a difference, 2
    /// no verdict: a file that does not load, a face policy its linter
    /// refuses, or a plan that cannot be made.
    #[command(verbatim_doc_comment)]
    Face(CheckFaceArgs),
}

#[derive(Subcommand)]
pub(crate) enum KeyCmd {
    /// Does `a` include every key `b` can name? Exit 0 yes / 1 no / 2 invalid.
    Includes(KeyIncludesArgs),
    /// Can `a` and `b` name a common key? Exit 0 yes / 1 no / 2 invalid.
    ///
    /// When a 'no' is the convention's doing — `**` never crosses an
    /// `@`-chunk, `*` never matches a verbatim one (core §1.3) — the
    /// output says so, with the citation.
    Intersects(KeyIntersectsArgs),
    /// Canonicalize an expression, or print its parse error verbatim.
    Canon {
        expr: String,
        #[command(flatten)]
        out: OutputArgs,
    },
}

/// The `--fail-on` severity ceiling (scripting hook; opt-in).
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum FailOn {
    /// Fail on error-severity findings only.
    Error,
    /// Fail on warnings or errors.
    Warning,
}

#[derive(Subcommand)]
pub(crate) enum CacheCmd {
    /// Print the cache directory for the active context, and what is in it.
    Show {
        #[command(flatten)]
        session: SessionArgs,
    },
    /// Read presence in a namespace and rewrite what the cache holds of it.
    ///
    /// Every command already answers from the bus live — this exists so a
    /// *completion* can be brought up to date without running one, and so
    /// "why is it suggesting a service we retired" has an answer. One
    /// presence read of the namespace, the read `service list` makes.
    Refresh {
        #[command(flatten)]
        ns: NamespaceArgs,
    },
    /// Delete the cache for the active context.
    Clear {
        #[command(flatten)]
        session: SessionArgs,
    },
}

#[derive(Subcommand)]
pub(crate) enum BenchCmd {
    /// Time a zk2 operation's replies, per replier key.
    ///
    /// Latency is measured **per reply**, where it arrives, on this tool's
    /// clock (a round trip, never a stamp), and attributed by the key it
    /// went on (spec §5.1 O3), so a fast replier in a fan-out is not charged
    /// the slowest one's round trip. The calls go out as `call`'s do: one
    /// address `BestMatching`, a `*` or an unbound parameter a fan-out
    /// (`All`), only to an operation declaring `fanout = "allowed"` (O2).
    /// Envelopes are a population of their own, unattributed; a call that
    /// drew nothing is silence, counted and never averaged in (O5); each
    /// token holder of the selection is tallied against the calls it sent no
    /// value in. Only an operation declared `idempotent` benches by default:
    /// a benchmark repeats, and repeating a write is a different act from
    /// measuring it. Exit 0 values only, 1 an envelope among them, 2 no
    /// value at all.
    Call(BenchCallArgs),
}

#[derive(Subcommand)]
pub(crate) enum CatalogCmd {
    /// One catalog: its id, its epoch, its lineage and every entry.
    ///
    /// Read as core §8.6 reads it, refused naming the refusal's token (exit
    /// 2). With `--contracts`, each entry says whether that revision is in
    /// hand. Exactly one `--catalog`.
    Show(CatalogShowArgs),
    /// Judge one catalog: refused, no successor, or a revision it lacks.
    ///
    /// Exit 1 when the document is refused, when it does not succeed
    /// `--previous`, or when a revision `--contracts` holds is not in it.
    /// The checks a deployment makes before it provisions a catalog, and a
    /// far side makes of the one it holds against its own contracts: the
    /// document read as core §8.6 reads it; succession (`epoch_moved`,
    /// `reassigned`, `removed`, `lineage`, the first that applies); and each
    /// revision in hand, by its index or as missing. Exit 0 when none
    /// applies, 2 when the file cannot be read or nothing is given. Exactly
    /// one `--catalog`.
    Check(CatalogCheckArgs),
}

/// `catalog show`'s flags.
#[derive(clap::Args)]
pub(crate) struct CatalogShowArgs {
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) out: OutputArgs,
}

/// `catalog check`'s flags.
#[derive(clap::Args)]
pub(crate) struct CatalogCheckArgs {
    /// The catalog this one should succeed (core §8.6): its lineage then
    /// ends with that catalog's id and count, its epoch is that one's, and
    /// that one's entries are its first, each at its own index.
    #[arg(long = "previous", value_name = "PATH")]
    pub(crate) previous: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) out: OutputArgs,
}

#[derive(Subcommand)]
pub(crate) enum SchemaCmd {
    /// One revision's schema artifacts, and the type each member names.
    ///
    /// `<iface>` alone is the one revision `--contracts` holds or the
    /// deployment's descriptors name; `@<fingerprint>` (or a prefix of one)
    /// picks one among several. Without `--full` each artifact is listed by
    /// id, kind and name; with it, or with a resource named, its document
    /// follows — a JSON Schema as carried, a protobuf descriptor set read as
    /// its messages and enums. Answered from `--contracts` with no session
    /// when it holds the revision. Exit 2 when the revision cannot be had.
    Show(SchemaShowArgs),
}

#[derive(Subcommand)]
pub(crate) enum IfaceCmd {
    /// Every interface provided or required, and by whom.
    ///
    /// From one presence read and every instance's descriptor: providers by
    /// interface token or, for the tokenless set, by descriptor; consumers
    /// by the roles descriptors declare; the revisions providers name. A read
    /// that ran to its timeout, or to its session's interests timeout
    /// (`routing/interests/timeout`), is possibly incomplete, and says so.
    List(IfaceListArgs),
    /// One interface: providers, consumers, and each revision's contract.
    ///
    /// Each provider with its token and its descriptor's fingerprint, the
    /// resources it exposes by the compact rule (spec §3.3) when its
    /// revision is in hand, its unavailable list and cardinality bounds; each
    /// role bound to the interface; and each revision's contract —
    /// resources, kinds, QoS, fan-out, types — from `--contracts` or
    /// retrieved from its holders (spec §8.4). `@<fingerprint>` narrows the
    /// view to one revision, and shows its contract even when no provider
    /// names it now. Exit 2 when nothing provides, requires or describes the
    /// interface: silence is not an answer.
    Show(IfaceShowArgs),
}

#[derive(Subcommand)]
pub(crate) enum NamespaceCmd {
    /// The namespaces zk2 services hold instance tokens in.
    ///
    /// The command to run *before* you have a namespace: one liveliness read
    /// of `**/zk2/*/*/@zk/instance/*` on a session in no namespace, every
    /// token attributed to the prefix before its `zk2/`. The bus-root
    /// deployment (no namespace) is listed as `(empty)` and selected with
    /// `--namespace ''`.
    List(NamespaceListArgs),
}

#[derive(Subcommand)]
pub(crate) enum AdminCmd {
    // `admin get` was folded into the first-class `zenctl get` (#114): the
    // generic browse lost its misleading name, and the new verb keeps the
    // admin space reachable (`zenctl get '@/**'`) with strictly more honest
    // rendering (error envelopes, typed payloads, non-lossy bytes).
    /// Enumerate routers/peers (zid, version, locators).
    Routers {
        #[command(flatten)]
        session: SessionArgs,
    },
    /// The mesh as the admin space answers it, with each zk2 instance on it.
    ///
    /// #118: nodes, edges, and who only got mentioned. Their pictures are
    /// unlabeled circles; ours says which of admin space and liveliness backs
    /// each element. Nodes whose admin space is off render "heard of, not
    /// queryable" — never omitted.
    ///
    /// #705: every zk2 instance of the deployment (`--namespace`) is joined
    /// onto the routers by the session zid its descriptor states (`meta.zid`,
    /// spec §3.3), compared by value: it is attached to each router whose
    /// session list names that zid. Only a verified router's list counts — its
    /// own answer, outward from the routers this session is connected to
    /// (§4.2, 0.12–0.13), as the doctor verifies them. An instance no verified
    /// router lists is reported unattached, and one whose descriptor names no
    /// zid unattributable — never omitted. The admin space is read in no
    /// namespace, presence in the deployment's.
    Graph(AdminGraphArgs),
}

#[derive(Subcommand)]
pub(crate) enum AclCmd {
    /// Generate the router's `access_control` block from an enrollment
    ///
    /// zk2's three grant shapes (spec §11.1), compiled per principal from
    /// the enrollment and the contracts (`--contracts`):
    ///
    ///   Own      put, delete, serve and declare tokens under the service's
    ///            prefix, each verbatim subtree spelled out (`**` never
    ///            crosses one): */@stream/**, */@state/**, */@op/**, @zk/**;
    ///            and the @adv subtrees where its contracts declare history
    ///   Consume  subscribe or GET on what its bindings name (R1, R2), the
    ///            @adv subtrees where it reads with history, and liveliness
    ///            reads on each provider's @zk/** (0.8)
    ///   Call     query on the specific …/@op/<op> keys, and the same
    ///            liveliness reads on each service called
    ///   Tool     a role a principal plays: Consume and Call on what it
    ///            binds and calls, presence alone on what it inspects, and
    ///            with admin the routers' admin space (0.15, 0.27)
    ///
    /// Egress is checked by inclusion against the query's or subscription's
    /// own key (§11.2): every consumer or caller selector over what a
    /// provider serves joins its egress grant, and its ingress reply; every
    /// wildcard presence selector over its @zk/** joins its egress, since a
    /// descriptor read travels to it (0.27). Contract bundles are open. Under --default-permission allow, zenoh evaluates no
    /// allow rule, so each grant compiles into denies of its complement,
    /// enumerated from the contracts. Every rule names its grant and the fact
    /// it exists for. A principal the plan cannot place is refused, never
    /// dropped: exit 1. A principal enrolled with both a user and a cn is
    /// refused with no plan, since zenoh would match only a session
    /// presenting both: exit 2 (§11.1, 0.33).
    ///
    /// The enrollment file (examples/zk2/acl/ holds two):
    ///
    ///   namespace = "fleet-a"                  # optional; default --namespace
    ///   [[principal]]
    ///   user     = "thruster-l"                # a usrpwd user or cn = "…", never both; never a zid
    ///   services = ["vehicle-01/thruster-l"]   # and archives = […], tools = […]
    ///   [[service]]
    ///   address    = "vehicle-01/thruster-l"
    ///   implements = ["thruster.v1"]
    ///   [service.bindings.cmd]                 # a role; interface and resources
    ///   providers = ["vehicle-01/teleop"]      #   from the contract's [requires]
    ///   [[service]]
    ///   address = "vehicle-01/executor"
    ///   [service.bindings.plan]
    ///   interface = "mission_plan.v1"          # a role of its own manifest
    ///   providers = ["ground/fleet-mgr"]
    ///   params    = { vehicle = "self.system" }
    ///   [[service.calls]]
    ///   interface  = "nav.v2"
    ///   providers  = ["vehicle-01/navigation"]
    ///   operations = ["set_origin"]            # default: every operation;
    ///                                          #   "set/duty": one member
    ///   [[archive]]
    ///   address = "vehicle-01/archive"
    ///   records = ["zk2/ground/fleet-mgr/mission_plan.v1/state/plans/vehicle-01"]
    ///   peers   = ["ground/archive"]
    ///   [[tool]]
    ///   name     = "ops"                       # bindings and calls, no address
    ///   admin    = true                        # the routers' admin space
    ///   inspects = ["*/*"]                     # presence alone, no data
    ///
    /// With --face-policy, the router's constrained faces (link.v1, #769;
    /// examples/zk2/link/ holds one):
    ///
    ///   system   = "lab"                       # the near router's system
    ///   services = ["radio-a"]                 # the services it carries
    ///   [face.radio]
    ///   far          = "ground"                # the far principal: its policy gets the denies
    ///   attach       = "client"                # or "south-region", with region = "…"
    ///                                          #   (link.v2: and the far owners behind
    ///                                          #   its router, owners = ["<system>/<service>", …]);
    ///                                          #   or link.v2's "device", with
    ///                                          #   devices = ["<system>/<service>", …]
    ///   select       = { link_protocols = ["unixsock-stream"] }
    ///   class        = "constrained"
    ///   expose       = "link"                  # or "none": no push crosses
    ///   interval_s   = 1                       # one put per exposed stream key per second
    ///   max_outage_s = 6                       # each listed owner's tombstone window floor
    ///   batch_bytes  = 1000
    ///   link_bps     = 1000000
    ///
    /// The plan (link.v1 §2.3) denies @zk, @adv and the admin space, and the
    /// pushes of every resource whose contract does not mark it
    /// link.exposure = "link", in the far principal's policy; downsamples
    /// each crossing stream key of a listed service, egress, put; and lets
    /// GETs and calls cross by grant. Every other principal's subject is
    /// selected by the link protocols outside the face's (§2.4), and under
    /// allow the face has a subject of its own in the far principal's
    /// policy. `zenctl check face` judges a router's config against it.
    // Verbatim, so the table and the enrollment example keep their lines:
    // clap would otherwise fold them into one.
    #[command(verbatim_doc_comment)]
    Gen(AclGenArgs),
}

#[derive(Subcommand)]
pub(crate) enum StorageCmd {
    /// List the storages the routers' admin space reports.
    ///
    /// Each storage with its key expression, strip prefix and volume, as
    /// the admin space states them; a field the layout omits is absent, not
    /// agreeing. An admin space that answers nothing is a fact about
    /// reachability, never an empty mesh. v1's coverage column (declared
    /// state families against the storages) left with the v1 registry; a
    /// storage on an owner's state keys is the doctor's `storage-on-state`.
    List(StorageListArgs),
    /// Generate the router's storage config from the deployment
    ///
    /// Plan the router's storages, and emit the `plugins.storage_manager`
    /// block (tooling guide §8.4, #393; zk2's since #704), from either or both of:
    ///
    ///   --enrollment   the enrollment `acl gen` reads, with --contracts: a
    ///                  UNION STORAGE per event resource of every interface an
    ///                  enrolled service implements (spec §2.6), keyed
    ///                  zk2/*/*/<iface>/events/<template>/<occurrence>, its
    ///                  garbage_collection.lifespan the contract's retention
    ///   --deployment   a file naming volumes, storages by selector, and the
    ///                  [events] block the union storages use
    ///
    /// NEVER ON STATE (spec §4.2 S4): nothing is derived on any owner's
    /// state/** or @state/**, and a file's selector that intersects one is
    /// refused, citing S4 — exit 2, whatever else the plan holds. Current
    /// state is the owner's answer; last-known state is an archive's. An
    /// enrolled archive is listed and never planned: zenoh 1.10.1's storage
    /// manager accepts a put older than a delete it holds, so it cannot be an
    /// archive's store (§4.4).
    ///
    /// Each storage's `strip_prefix` is derived as its selector's literal
    /// leftmost run, and a volume's capability pair comes from tooling guide §8.4's
    /// table (per volume — one volume per history mode from the same plugin).
    /// A file's storage takes its lifespan from the file, or zenoh's 24 h
    /// default, and says which. With no [events] volume, the union storages
    /// use an implicit memory volume, and the plan says it is volatile.
    ///
    /// The plan refuses what the router would refuse — replication on an
    /// all-mode volume, a volume nobody declared, a selector that is not a
    /// key expression — and warns where a caveat applies: overlapping
    /// selectors, `complete = true` off a replicated latest-mode storage,
    /// retention that is the database's and not zenoh's or a replay's and
    /// not the storage's (spec §2.6), redb's mandatory retention in all mode.
    /// The tooling guide's §8.4 explains each caveat, and spec §2.6 the replay's.
    ///
    /// Four ways out. The plan report (`--format` as everywhere); `--json5`,
    /// the zenohd block with every derivation and warning as a comment beside
    /// the storage it concerns; `--check`, an exit-coded comparison (0 as
    /// planned, 1 a difference, 2 no verdict) with a router config file
    /// (`--against`, as `acl gen` has it) or, without it, with what a live
    /// router's admin space reports; and `--explain <key>`, which planned
    /// storage takes a key and why. `gen` alone is an act: exit 0, or 2 when
    /// every storage was refused or one sits on owners' state.
    ///
    /// The deployment file, in full:
    ///
    ///   base = "fleet-a"               # the namespace; default = the enrollment's / --namespace / ""
    ///
    ///   [volumes.fs]                   # id; `backend` is emitted when it differs
    ///   plugin = "fs"                  # memory | fs | rocksdb | influxdb | redb | other
    ///   # history = "latest"           # fixed by the plugin; per volume for redb
    ///   dir = "/var/lib/zenoh/fs"      # any other key passes through verbatim
    ///
    ///   [events]                       # where the enrollment's union storages go
    ///   volume = "fs"
    ///   replication = true             # as below; the selector and lifespan are derived
    ///   params = { dir = "events" }
    ///
    ///   [storages.plant]
    ///   selector = "plant/**"          # relative to the namespace; never on state/**
    ///   volume = "fs"
    ///   replication = true             # or { interval = 10.0, … } (tooling guide §8.4)
    ///   complete = true                # honoured only on a replicated latest-mode storage
    ///   params = { dir = "plant" }     # merged into `volume: { id: "fs", … }`
    ///   # retention = { … }            # the backend's own block (redb), verbatim
    ///   # gc_period_s = 30             # garbage_collection.period
    ///   # gc_lifespan_s = 86400        # garbage_collection.lifespan; default zenoh's 24 h
    #[command(verbatim_doc_comment)]
    Gen(StorageGenArgs),
}

#[derive(Subcommand)]
pub(crate) enum ContextCmd {
    /// Create (or update) a named context.
    Create {
        name: String,
        /// The deployment base this context pins.
        #[arg(long)]
        base: Option<String>,
        /// Endpoint to connect to, repeatable.
        #[arg(long, short = 'c')]
        connect: Vec<String>,
        /// Endpoint to listen on, repeatable — a context that listens opens
        /// a peer session, where every other context opens a client.
        #[arg(long, short = 'l')]
        listen: Vec<String>,
        /// Enable multicast scouting for this context.
        #[arg(long)]
        scouting: bool,
        /// Default reply timeout in seconds.
        #[arg(long, value_name = "SECS")]
        timeout: Option<u64>,
        /// Zenoh JSON5 config file for this context (#122) — the
        /// passthrough that reaches a secured bus; explorer knobs apply
        /// on top (flag > env > context > file).
        #[arg(long, value_name = "FILE")]
        zenoh_config: Option<PathBuf>,
        /// Select it as the current context.
        #[arg(long)]
        select: bool,
        #[command(flatten)]
        out: OutputArgs,
    },
    /// List contexts (the `*` marks the current one).
    List {
        #[command(flatten)]
        out: OutputArgs,
    },
    /// Show one context (default: the current one).
    ///
    /// `--format json` is how a CI job asks which deployment a runner is
    /// pinned to: `zenctl context show --format json | jq -r .base`.
    Show {
        name: Option<String>,
        #[command(flatten)]
        out: OutputArgs,
    },
    /// Select the current context.
    Select {
        name: String,
        #[command(flatten)]
        out: OutputArgs,
    },
    /// Remove a context.
    Rm {
        name: String,
        #[command(flatten)]
        out: OutputArgs,
    },
    /// Open the whole config file in $VISUAL/$EDITOR, validating afterwards.
    Edit {
        #[command(flatten)]
        out: OutputArgs,
    },
}

#[derive(Subcommand)]
pub(crate) enum ServiceCmd {
    /// Every running service: instances, interfaces, descriptors.
    ///
    /// One liveliness read of `zk2/*/*/@zk/**` in the deployment's namespace
    /// (spec §8.1), then every instance's descriptor (§3.3). Each interface
    /// row keeps its two sources apart — the token's fingerprint prefix
    /// beside the descriptor's full fingerprint — and an interface in the
    /// tokenless set (U22) is known from the descriptor alone. A pure
    /// consumer is listed too: every instance holds an instance token. A read
    /// that ran to its timeout, or to its session's interests timeout
    /// (`routing/interests/timeout`), is possibly incomplete, and says so: a
    /// service missing from it may still be up. A compact descriptor (§3.3,
    /// under `zenoh/bytes`) is read through --catalog, each revision it
    /// names held by --contracts or retrieved; without the catalog it names
    /// it is not read (`unknown_catalog`), and lists nothing.
    List(ServiceListArgs),
    /// One service: each instance's tokens and the descriptor it serves.
    ///
    /// The descriptor as served (spec §3.3): its interfaces with their full
    /// fingerprints, the tokenless set, capabilities, unavailable resources
    /// and cardinality bounds, and every role with its bindings. A compact
    /// descriptor (under `zenoh/bytes`) is shown as the JSON form's members,
    /// read through --catalog and each revision it names, held by
    /// --contracts or retrieved; without the catalog it names it is not read
    /// (`unknown_catalog`), never guessed. Exit 2 when presence shows no
    /// instance: silence is not an answer.
    Show(ServiceShowArgs),
}

/// How a session reaches the bus, and nothing about which deployment it
/// reads: the connection half of every verb (#612, FJ4).
///
/// A raw verb (`namespace list`, `pub`, `admin`, `storage list`) takes it
/// alone, because it reads no deployment; every resolved verb takes it
/// inside `NamespaceArgs`. Every ladder is flag > env > active context >
/// default.
#[derive(Args, Clone)]
pub(crate) struct SessionArgs {
    /// Use a named context from the config file for this invocation
    /// (default: the file's `current` pointer; env `ZENCTL_CONTEXT`).
    #[arg(long, value_name = "NAME", add = ArgValueCandidates::new(completion::contexts))]
    pub(crate) context: Option<String>,
    /// Endpoint to connect to, repeatable (e.g. `tcp/127.0.0.1:7447`).
    ///
    /// The session is a zenoh client of these endpoints: no listener of its
    /// own, no gossip, nothing the mesh can route through. An endpoint
    /// nothing answers fails the command (exit 2) rather than reading as an
    /// empty bus, and one that does not parse is refused by name (exit 2).
    #[arg(long, short = 'c')]
    pub(crate) connect: Vec<String>,
    /// Endpoint to listen on, repeatable — which makes the session a peer.
    #[arg(long, short = 'l')]
    pub(crate) listen: Vec<String>,
    /// Enable multicast scouting (off by default, and think first).
    #[arg(long)]
    pub(crate) scouting: bool,
    /// Seconds to wait for replies (default 5; a context may override the
    /// default). Bounds the presence read, each descriptor GET and each
    /// contract retrieval, a state GET, and a call — which, given none,
    /// waits what its operation recommends (`timeout_ms`).
    #[arg(long, value_name = "SECS")]
    pub(crate) timeout: Option<u64>,
    /// Zenoh JSON5 config file: the passthrough that reaches a secured bus.
    ///
    /// Loaded as the base layer; --connect/--listen/--scouting apply on top
    /// when given. A file that sets a session namespace is refused: the
    /// namespace is `--namespace`'s to set.
    #[arg(long, value_name = "FILE", env = "ZENCTL_ZENOH_CONFIG")]
    pub(crate) zenoh_config: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) out: OutputArgs,
}

/// A zk2 resolved verb's bus: the deployment's namespace, and the
/// connection (#612, FJ4).
#[derive(Args, Clone)]
pub(crate) struct NamespaceArgs {
    /// The deployment namespace: the session is opened in it.
    ///
    /// zk2 keys are base-relative (`zk2/<system>/<service>/…`), and a
    /// deployment's services run in a zenoh session namespace that prefixes
    /// them on the wire. A resolved verb opens its session in the same one,
    /// so it reads what a consumer of the deployment reads. `--base` is the
    /// same flag, and so is the active context's `base`. Resolution: flag >
    /// env > active context > empty — the bus-root deployment, no namespace.
    /// `zenctl namespace list` finds the namespaces in use.
    #[arg(long, visible_alias = "base", value_name = "NS", env = "ZENCTL_BASE",
          add = ArgValueCandidates::new(completion::namespaces))]
    pub(crate) namespace: Option<String>,
    #[command(flatten)]
    pub(crate) session: SessionArgs,
}

/// Contracts known without the bus (#612, FJ4).
#[derive(Args, Clone)]
pub(crate) struct ContractArgs {
    /// Contracts known offline, repeatable: an authoring file (`*.toml`), a
    /// directory of them, or a `.history` root.
    ///
    /// They seed the contract store, so a revision held here is never
    /// retrieved from the bus (spec §8.5) — and a question they answer alone
    /// opens no session at all. A file that is not a valid contract is
    /// reported on stderr; a path that loads nothing is refused (exit 2).
    #[arg(long = "contracts", value_name = "PATH")]
    pub(crate) contracts: Vec<PathBuf>,
    /// The deployment catalog (core §8.6), repeatable: a `zk2-catalog/1`
    /// file the deployment provisions, never fetched from the bus.
    ///
    /// An owner's packed `time` fields are then read under the epoch of the
    /// catalog its descriptor names, read through these (a successor
    /// included); with no descriptor in hand, across a constrained face or
    /// from a capture, these state it, the deployment's word. Without one,
    /// an owner whose descriptor names no catalog counts from 0, and one
    /// that names a catalog none of these is or succeeds is refused
    /// (`unknown_catalog`). `gen` and `serve` write under the one given, and
    /// state its id in their descriptor; the doctor's `catalog-missing`
    /// judges each running revision against it; `check face` compares the
    /// one the far side holds with the face policy's `catalog` (link.v2
    /// §2.19). A file that is not a catalog is refused (exit 2).
    #[arg(long = "catalog", value_name = "PATH")]
    pub(crate) catalog: Vec<PathBuf>,
}

/// `service list`'s flags.
#[derive(clap::Args)]
pub(crate) struct ServiceListArgs {
    /// Only this system's services (`zk2/<system>/*`).
    #[arg(long, value_name = "SYSTEM")]
    pub(crate) system: Option<String>,
    #[command(flatten)]
    pub(crate) first_hop: FirstHopArgs,
    /// An owner's compact descriptor (core §3.3) is read through --catalog,
    /// each revision it names held here, a standard one, or retrieved;
    /// without the catalog it names it is not read, never guessed.
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The owners on a first hop a reader is told of (observer §3.11; #982 H3).
#[derive(clap::Args, Clone, Default)]
pub(crate) struct FirstHopArgs {
    /// A `link.v2` face policy whose device faces (`attach = "device"`)
    /// list owners on a first hop (link.v2 §2.5): each device's instance
    /// token follows its link, so its absence reads `link_closed`, never
    /// down (observer §3.11). A policy the linter refuses, or one with no
    /// device face, is refused (exit 2).
    #[arg(long = "face-policy", value_name = "FILE")]
    pub(crate) face_policy: Option<PathBuf>,
}

/// `service show`'s flags.
#[derive(clap::Args)]
pub(crate) struct ServiceShowArgs {
    /// The service address, `<system>/<service>`.
    #[arg(value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: zenkey_model::grammar::Addr,
    #[command(flatten)]
    pub(crate) first_hop: FirstHopArgs,
    /// An owner's compact descriptor (core §3.3) is read through --catalog,
    /// each revision it names held here, a standard one, or retrieved, and
    /// shown as the JSON form's members; without the catalog it names it is
    /// not read, never guessed.
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `iface list`'s flags.
#[derive(clap::Args)]
pub(crate) struct IfaceListArgs {
    /// An owner's compact descriptor (core §3.3) is read through --catalog,
    /// each revision it names held here, a standard one, or retrieved;
    /// without the catalog it names it is not read, never guessed.
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `iface show`'s flags.
#[derive(clap::Args)]
pub(crate) struct IfaceShowArgs {
    /// `<name>.v<major>`, optionally `@<fingerprint>` (or a prefix of one).
    #[arg(value_name = "IFACE[@FP]", value_parser = revision_arg,
          add = ArgValueCandidates::new(completion::ifaces))]
    pub(crate) target: RevisionSpec,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `schema show`'s flags.
#[derive(clap::Args)]
pub(crate) struct SchemaShowArgs {
    /// `<name>.v<major>`, optionally `@<fingerprint>` (or a prefix of one).
    #[arg(value_name = "IFACE[@FP]", value_parser = revision_arg,
          add = ArgValueCandidates::new(completion::ifaces))]
    pub(crate) target: RevisionSpec,
    /// Only this resource: `<kind token>/<template>`
    /// (`stream/bandwidth/{ns}/{iface}`), or its template alone when only
    /// one resource has it. Implies the full documents.
    pub(crate) resource: Option<String>,
    /// Print every artifact's document, not just its id, kind and name.
    #[arg(long)]
    pub(crate) full: bool,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `namespace list`'s flags: a connection, and no namespace.
#[derive(clap::Args)]
pub(crate) struct NamespaceListArgs {
    #[command(flatten)]
    pub(crate) session: SessionArgs,
}

/// `graph`'s flags.
#[derive(clap::Args)]
pub(crate) struct GraphArgs {
    /// Emit Graphviz instead of the table (pipe to `dot -Tsvg`).
    ///
    /// A foreign schema, so `--format` has no say over it: passing both is
    /// a usage error, not a silent preference.
    // #243, and see `refuse_foreign_format` for why not `conflicts_with`.
    #[arg(long)]
    pub(crate) dot: bool,
    /// An owner's compact descriptor (core §3.3) is read through --catalog,
    /// so its roles and tokenless interfaces are in the graph.
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `compat`'s flags.
#[derive(clap::Args)]
pub(crate) struct CompatArgs {
    /// The earlier revision: `*.toml`, `*.bundle.json`, or `<iface>[@<fp>]`.
    pub(crate) old: String,
    /// The candidate revision, in any of the same spellings.
    pub(crate) new: String,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `<name>.v<major>[@<fingerprint>]`, as `iface show`, `schema show` and
/// `compat` take it: an interface, and optionally which revision of it —
/// the full fingerprint (`sha256:` optional) or a prefix of its hex.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RevisionSpec {
    pub(crate) iface: zenkey_model::grammar::IfaceId,
    /// Lowercase hex, 1 to 64 digits, without `sha256:`.
    pub(crate) fingerprint: Option<String>,
}

impl std::fmt::Display for RevisionSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.fingerprint {
            Some(fp) => write!(f, "{}@{fp}", self.iface),
            None => write!(f, "{}", self.iface),
        }
    }
}

/// Parse a `RevisionSpec` — clap's refusal, exit 2, naming the argument.
pub(crate) fn revision_arg(s: &str) -> Result<RevisionSpec, String> {
    let (iface, fp) = match s.split_once('@') {
        Some((i, f)) => (i, Some(f)),
        None => (s, None),
    };
    let iface = iface
        .parse::<zenkey_model::grammar::IfaceId>()
        .map_err(|e| format!("{e} (e.g. `tc.netif.v1`)"))?;
    let fingerprint = match fp {
        None => None,
        Some(f) => {
            let hex = f.strip_prefix("sha256:").unwrap_or(f);
            if hex.is_empty()
                || hex.len() > 64
                || !hex
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            {
                return Err(format!(
                    "{f:?} is not a fingerprint: 1 to 64 lowercase hex digits, \
                     `sha256:` optional"
                ));
            }
            Some(hex.to_owned())
        }
    };
    Ok(RevisionSpec { iface, fingerprint })
}

/// Parse a service address, `<system>/<service>`.
fn addr_arg(s: &str) -> Result<zenkey_model::grammar::Addr, String> {
    s.parse().map_err(|e| format!("{e}"))
}

/// `--format` selects among **zenkey's own three renderings** of a report. A
/// foreign document format — `--dot` (`admin graph`, `graph`),
/// `--json5`, `export --prom` — is somebody else's schema, so the two are
/// mutually exclusive (#243).
///
/// ## Why this is not `conflicts_with`
///
/// It was, for about ten minutes. `--format` carries `env = "ZENCTL_FORMAT"`,
/// and clap counts an env-sourced value as *present* for conflict purposes —
/// so a shell that exports a format preference could no longer run `admin
/// graph --dot` at all, with no way to unset it for one invocation short of
/// `env -u`. An exported default is a preference, not a request; only what the
/// user typed on this command line can conflict with what else they typed on
/// it.
///
/// Clap will not answer that from a derived struct, so this asks the
/// `ArgMatches` directly, once, at the edge.
pub(crate) fn refuse_foreign_format(matches: &clap::ArgMatches) {
    use clap::CommandFactory as _;
    use clap::parser::ValueSource;

    // Walk to the leaf: `admin graph` and `storage gen` are both two deep,
    // and the flags live on the leaf's own matches.
    let mut m = matches;
    while let Some((_, sub)) = m.subcommand() {
        m = sub;
    }
    // `value_source` panics on an id this subcommand does not define, so ask
    // whether it is defined here first — most leaves have neither flag.
    let typed = |id: &str| {
        m.ids().any(|i| i.as_str() == id) && m.value_source(id) == Some(ValueSource::CommandLine)
    };
    if !typed("format") {
        return;
    }
    for (id, flag) in [
        ("dot", "--dot"),
        ("json5", "--json5"),
        ("prom", "--prom"),
        ("into", "--into"),
    ] {
        if typed(id) {
            // A clap error, not an `anyhow` one: this is a usage error, and
            // usage errors in this tool exit 2 and print a usage line. The
            // only reason it is not a `conflicts_with` attribute is the env
            // var, and that is no reason for it to look different.
            Cli::command()
                .error(
                    clap::error::ErrorKind::ArgumentConflict,
                    format!(
                        "the argument '{flag}' cannot be used with '--format <FORMAT>'\n\n\
                         {flag} emits a foreign document format — somebody else's \
                         schema — while --format chooses among zenctl's own three \
                         renderings of a report. Drop one."
                    ),
                )
                .exit();
        }
    }
}

/// `--format json` promises **one document**, and a stream never has one —
/// `echo`, `watch`, `serve`, `watchdog` and `doctor --transitions` emit rows as they
/// happen (bounded runs included: `echo --count N` is N rows, not a
/// document). Answering ndjson to a request for json is a silent lie, so a
/// *typed* `--format json` on a streaming verb is refused here, at the same
/// edge and on the same terms as [`refuse_foreign_format`]: an exported
/// `ZENCTL_FORMAT=json` is a preference, not a request, and falls back to
/// rows exactly as `auto` piped would.
pub(crate) fn refuse_stream_json(matches: &clap::ArgMatches) {
    use clap::CommandFactory as _;
    use clap::parser::ValueSource;

    let mut m = matches;
    let mut path: Vec<&str> = Vec::new();
    while let Some((name, sub)) = m.subcommand() {
        path.push(name);
        m = sub;
    }
    let streaming = match path.as_slice() {
        ["echo"] | ["serve"] | ["watchdog"] | ["watch"] => true,
        // Plain `doctor` is a report and renders json honestly; only the
        // transition stream cannot.
        ["doctor"] => m.get_flag("transitions"),
        _ => false,
    };
    if !streaming {
        return;
    }
    let typed_json = m.ids().any(|i| i.as_str() == "format")
        && m.value_source("format") == Some(ValueSource::CommandLine)
        && m.get_one::<crate::render::Format>("format") == Some(&crate::render::Format::Json);
    if typed_json {
        Cli::command()
            .error(
                clap::error::ErrorKind::InvalidValue,
                "`--format json` promises one document, and a stream has no single \
                 document to emit — use `--format ndjson` (one object per line).",
            )
            .exit();
    }
}

/// The `get` verb's flags — one struct the dispatcher hands over whole,
/// destructured in the verb rather than in `run()` (#354). The raw form's,
/// with `get state` beside it as a subcommand (#612, FJ5): the
/// `snapshot diff` shape, so the two forms never share a positional.
#[derive(clap::Args)]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
pub(crate) struct GetArgs {
    /// Any key expression, params included (`key?k=v`): a WIRE selector, on
    /// a session in no namespace (`prod/zk2/…`). Each reply is resolved
    /// through the deployment in --namespace, as `echo` resolves a sample.
    /// For a zk2 state resource through its contract, use `get state`.
    #[arg(required = true, add = ArgValueCandidates::new(completion::keys))]
    pub(crate) selector: Option<String>,
    /// Query body: inline text, `@file`, or `-` for stdin, sent as typed.
    /// Calling a zk2 operation through its contract is `zenctl call`.
    #[arg(long, value_name = "TEXT|@FILE|-")]
    pub(crate) body: Option<Source>,
    /// Print payloads as hex; no decode.
    #[arg(long)]
    pub(crate) raw: bool,
    /// Resolve the declared type, print the payload as hex.
    #[arg(long)]
    pub(crate) hex: bool,
    /// Per-reply line template — the `echo` % vocabulary
    /// (%k %K %A %i %r %t %v %e %l %n %a %{a.b.c}). %T renders `-`
    /// and %q/%S render empty here: a reply carries no arrival stamp,
    /// QoS axes or SourceInfo — those are subscription-side facts (#120).
    #[arg(long, value_name = "TEMPLATE")]
    pub(crate) fmt: Option<String>,
    /// Skip contract resolution: no presence read, no bundle retrieved,
    /// every payload rendered structurally (and said to be).
    #[arg(long)]
    pub(crate) no_decode: bool,
    #[command(subcommand)]
    pub(crate) cmd: Option<GetSub>,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

#[derive(Subcommand)]
pub(crate) enum GetSub {
    /// Read one zk2 state resource of one owner, through its contract.
    ///
    /// RESOLVED, unlike `get <SELECTOR>`: the state resource of
    /// `<IFACE>`'s contract (from the bus, or `--contracts`) on the owner
    /// `<ADDRESS>`, in the deployment's namespace. A GET on the owner's keys
    /// for it — target All, consolidation Latest, the owner alone answering
    /// (spec §4.2 S4) — one member when every template parameter is given,
    /// every member otherwise. Each value is rendered through the contract
    /// (§7.2), a deletion within the owner's window is a deletion, and each
    /// stamp names its clock. Silence is not "no value": exit 2 (S6).
    ///
    /// `--last-known <ARCHIVE>` asks an `archive.v1` service instead
    /// (S5): the value it recorded, its stamp, its type identity and whether
    /// alignment confirmed it — LAST-KNOWN, never current, and every
    /// rendering says so — one member, or every member a parameter left out
    /// selects. Exit codes: 0 an answer, 2 silence or a refused input.
    State(Box<StateGetArgs>),
}

/// A template parameter, `NAME=VALUE`, as `call`, `get state` and `watch`
/// take it (`--param`).
pub(crate) fn param_arg(s: &str) -> Result<(String, String), String> {
    match s.split_once('=') {
        Some((name, value)) if !name.is_empty() => Ok((name.to_owned(), value.to_owned())),
        _ => {
            Err("expected NAME=VALUE, the template parameter's name and its unslugged value".into())
        }
    }
}

/// `get state`'s flags.
#[derive(clap::Args)]
pub(crate) struct StateGetArgs {
    /// The owner, `<system>/<service>`: one service, since the owner alone
    /// answers for its state (S4).
    #[arg(value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: zenkey_model::grammar::Addr,
    /// `<name>.v<major>`, optionally `@<fingerprint>` (or a prefix of one).
    #[arg(value_name = "IFACE[@FP]", value_parser = revision_arg,
          add = ArgValueCandidates::new(completion::ifaces))]
    pub(crate) target: RevisionSpec,
    /// The state resource: its template (`interfaces/{ns}/{iface}`), or
    /// `state/<template>` / `@state/<template>`.
    pub(crate) resource: String,
    /// A template parameter, `NAME=VALUE` with the value unslugged,
    /// repeatable. A parameter not given is a wildcard: every member.
    #[arg(long = "param", value_name = "NAME=VALUE", value_parser = param_arg)]
    pub(crate) params: Vec<(String, String)>,
    /// Read LAST-KNOWN state from this archive (`<system>/<service>`, an
    /// `archive.v1` service) instead of asking the owner (S5). Never
    /// current, and labelled so in every format. A parameter not given is a
    /// wildcard: every member the archive holds (#671).
    #[arg(long, value_name = "ARCHIVE", value_parser = addr_arg)]
    pub(crate) last_known: Option<zenkey_model::grammar::Addr>,
    #[command(flatten)]
    pub(crate) face: OwnerFaceArgs,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `call`'s flags.
#[derive(clap::Args)]
pub(crate) struct CallArgs {
    /// The service, `<system>/<service>`. A `*` in either position fans
    /// the call out over every service it selects.
    #[arg(value_name = "SYSTEM/SERVICE", add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: String,
    /// `<name>.v<major>`, optionally `@<fingerprint>` (or a prefix of one).
    #[arg(value_name = "IFACE[@FP]", value_parser = revision_arg,
          add = ArgValueCandidates::new(completion::ifaces))]
    pub(crate) target: RevisionSpec,
    /// The operation: its template (`interfaces/{ns}/{iface}/set`,
    /// `diagnostics`), or `@op/<template>`.
    pub(crate) operation: String,
    /// The request: inline JSON, `@file`, or `-` for stdin — the bytes as
    /// given for a raw request type. Omitted: `{}`, or no bytes for a raw
    /// type. A JSON Schema request is checked against its type first
    /// (spec §7.3) and refused with every violation, exit 2, before
    /// anything is sent; then encoded as the contract says.
    #[arg(value_name = "JSON|@FILE|-")]
    pub(crate) request: Option<Source>,
    /// A template parameter, `NAME=VALUE` with the value unslugged,
    /// repeatable; a rest parameter takes one per chunk. A parameter not
    /// given is a wildcard, which makes the call a fan-out.
    #[arg(long = "param", value_name = "NAME=VALUE", value_parser = param_arg)]
    pub(crate) params: Vec<(String, String)>,
    /// Retries after silence (O4). Honoured only for an idempotent
    /// operation: any other is called once whatever this says, and a
    /// fan-out is never retried.
    #[arg(long, value_name = "N", default_value_t = 0)]
    pub(crate) retries: u32,
    /// The call is void this many milliseconds after it is made (core
    /// §5.1, O8): it states a deadline, and an owner that receives it
    /// later, by more than the clock tolerance, answers `expired` and does
    /// not run it. For a call that must not run late, across a face that
    /// holds traffic through an outage. An operation that declares
    /// `expires_ms` has every call state one, and the sooner of the two
    /// holds. The deadline is this host's clock's, judged by the owner's.
    #[arg(long, value_name = "MS", value_parser = clap::value_parser!(u64).range(1..))]
    pub(crate) expires_ms: Option<u64>,
    #[command(flatten)]
    pub(crate) face: OwnerFaceArgs,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `watch`'s flags.
#[derive(clap::Args)]
pub(crate) struct WatchArgs {
    /// The service, `<system>/<service>`, either position `*` (`*/tc`).
    #[arg(value_name = "SYSTEM/SERVICE", add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: String,
    /// `<name>.v<major>`, optionally `@<fingerprint>` (or a prefix of one).
    #[arg(value_name = "IFACE[@FP]", value_parser = revision_arg,
          add = ArgValueCandidates::new(completion::ifaces))]
    pub(crate) target: RevisionSpec,
    /// The stream, state or event resource: its template
    /// (`bandwidth/{ns}/{iface}`), or `<kind token>/<template>`.
    pub(crate) resource: String,
    /// A template parameter, `NAME=VALUE` with the value unslugged,
    /// repeatable. A parameter not given is a wildcard.
    #[arg(long = "param", value_name = "NAME=VALUE", value_parser = param_arg)]
    pub(crate) params: Vec<(String, String)>,
    /// Stop after this many seconds (default: until interrupted).
    #[arg(long = "for", value_name = "SECS")]
    pub(crate) for_secs: Option<f64>,
    /// Stop after this many samples (default: until interrupted).
    #[arg(long, value_name = "N")]
    pub(crate) count: Option<u64>,
    #[command(flatten)]
    pub(crate) face: OwnerFaceArgs,
    /// This host's clock reads no time to trust. Across a face whose
    /// policy states `clocks_agree = true`, a delivery older than its
    /// horizon is otherwise shown late and confirms nothing (`link.v2`
    /// §2.22; `freshness.v1` §2.5 and `freshness.v2` §2.5). With this, none
    /// is read as late: each
    /// is read as it arrived, and each one that carries a time is counted
    /// in the closing line. Without such a face it changes nothing.
    #[arg(long = "clock-unknown")]
    pub(crate) clock_unknown: bool,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The `rate` verb's flags — one struct the dispatcher hands over whole,
/// destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct RateArgs {
    /// Full wire selector to watch — this session is in no namespace, so a
    /// selector is the key as the wire carries it. Default: the deployment's
    /// zk2 data, `<ns>/zk2/**`, whose `**` reaches no verbatim chunk
    /// (`@stream`, `@state`, …): name one to see it.
    #[arg(value_name = "SELECTOR", add = ArgValueCandidates::new(completion::keys))]
    pub(crate) selector: Option<String>,
    /// Measurement window, seconds.
    #[arg(long = "for", value_name = "SECS", default_value_t = 10.0)]
    pub(crate) for_secs: f64,
    /// Lead with payload bandwidth instead of sample rate.
    #[arg(long)]
    pub(crate) bytes: bool,
    /// Report each concrete key separately.
    #[arg(long)]
    pub(crate) per_key: bool,
    /// Also report source-sequence gaps (needs publishers that attach
    /// SourceInfo; absent info reads as zero, honestly labeled).
    #[arg(long)]
    pub(crate) loss: bool,
    /// Also report observed pub→sub latency per key (implies --per-key):
    /// arrival wall-clock minus publisher HLC — contains clock skew, and
    /// is labeled as such; negative values are the skew evidence
    /// (#119). Unstamped samples are counted, never treated as zero, and
    /// each stamper is named as the owner's clock (its descriptor's
    /// `meta.zid`), another's, or unattributable (O7).
    #[arg(long)]
    pub(crate) latency: bool,
    #[command(flatten)]
    pub(crate) face: AcrossFaceArgs,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The `field` verb's flags — one struct the dispatcher hands over whole,
/// destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct FieldArgs {
    /// Full wire selector to watch — this session is in no namespace, so a
    /// selector is the key as the wire carries it. Default: the deployment's
    /// zk2 data, `<ns>/zk2/**`, whose `**` reaches no verbatim chunk
    /// (`@stream`, `@state`, …): name one to see it.
    #[arg(value_name = "SELECTOR", add = ArgValueCandidates::new(completion::keys))]
    pub(crate) selector: Option<String>,
    /// Observation window, seconds.
    #[arg(long = "for", value_name = "SECS", default_value_t = 30.0)]
    pub(crate) for_secs: f64,
    /// Bound on the per-path table, across every key the window sees.
    #[arg(long, value_name = "N", default_value_t = 512)]
    pub(crate) max_paths: usize,
    /// Exit 1 when a finding at (or above) this severity exists —
    /// `doctor`'s opt-in, on the verb that grew the same findings (#307).
    /// Default: always exit 0.
    #[arg(long, value_enum, value_name = "SEVERITY")]
    pub(crate) fail_on: Option<FailOn>,
    #[command(flatten)]
    pub(crate) face: AcrossFaceArgs,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The `record` verb's flags — one struct the dispatcher hands over whole,
/// destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct RecordArgs {
    /// Full wire selectors to capture, repeatable — this session is in no
    /// namespace, so a selector is the key as the wire carries it
    /// (`prod/zk2/**`). Default: the deployment's zk2 data, `<ns>/zk2/**`,
    /// whose `**` reaches no verbatim chunk (`@stream`, `@state`, …): name
    /// one to capture it (`prod/zk2/*/*/*/@stream/**`), or pass --explicit.
    #[arg(value_name = "SELECTOR", add = ArgValueCandidates::new(completion::keys))]
    pub(crate) selectors: Vec<String>,
    #[command(flatten)]
    pub(crate) explicit: ExplicitArgs,
    #[command(flatten)]
    pub(crate) face: AcrossFaceArgs,
    /// Output file. An existing file is refused (exit 2) unless
    /// --overwrite: a capture is the one artifact this verb exists to keep.
    #[arg(long, short = 'o', value_name = "FILE")]
    pub(crate) out: String,
    /// Replace an existing --out file instead of refusing it.
    #[arg(long)]
    pub(crate) overwrite: bool,
    /// Stop after this many seconds. With --on: give up waiting for a
    /// rule after this long (nothing is written; a rule not firing is
    /// not a finding).
    #[arg(long = "for", value_name = "SECS")]
    pub(crate) for_secs: Option<f64>,
    /// Stop after this many samples (0 = until ctrl-c or --for). With
    /// --on: the post-roll's stop bound.
    #[arg(long, value_name = "N", default_value_t = 0)]
    pub(crate) count: u64,
    /// Arm instead of record (#218): write a file only when this rule
    /// transitions to `firing`, with `--pre` seconds of retained traffic
    /// before it. Repeatable; the watchdog's vocabulary — `rate-above <SEL>
    /// <HZ>`, `rate-below <SEL> <HZ>`, `silent-for <SEL> <SECS>`,
    /// `invalid-payload <SEL>`, `qos-mismatch <SEL>`, `instance-gone
    /// <SYSTEM/SERVICE>`, `doctor <CHECK-ID>`, `alert-firing <SEL>
    /// [info|warning|critical]`, `dropped` — the rules that read the
    /// deployment reading it in the namespace, `instance-gone` per address
    /// on the live presence projection, as the watchdog's and zenwatch's
    /// (#747), `alert-firing` alarms.v1 as the watchdog's. The file carries a
    /// state preamble (the owners' own answer, spec §4.2 S4), the pre-roll,
    /// the trigger record where it fired, then `--post` seconds more.
    #[arg(long, value_name = "RULE", requires = "pre")]
    pub(crate) on: Vec<String>,
    /// Seconds of traffic to retain before the trigger — the ring's age
    /// budget. The pre-roll covers only the watched selectors (O5), and
    /// the header says how much of it the ring could give (O6).
    #[arg(long, value_name = "SECS", requires = "on")]
    pub(crate) pre: Option<f64>,
    /// Seconds to keep recording after the trigger.
    #[arg(long, value_name = "SECS", default_value_t = 10.0, requires = "on")]
    pub(crate) post: f64,
    /// Seconds between rule evaluations — the one period flag (#307).
    #[arg(long, value_name = "SECS", default_value_t = 1.0, requires = "on")]
    pub(crate) every: f64,
    /// What the state preamble is a snapshot of (tooling guide §5): the
    /// current state of only the keys the ring cannot show, the full
    /// current state under the watched selectors, or none at all.
    #[arg(
        long,
        value_enum,
        default_value = "absent-from-window",
        requires = "on"
    )]
    pub(crate) preamble: PreambleMode,
    /// With --on: this host's clock and the owners' agree within the HLC
    /// delta (500 ms), for a `doctor health-*` rule, as `watchdog
    /// --clocks-synced`. Without it, those rules read unobservable.
    #[arg(long, requires = "on")]
    pub(crate) clocks_synced: bool,
    /// With --on: the zenoh the deployment's routers run, by its `link.v2`
    /// name (§2.4), zenoh-1.10.1, zenoh-1.10.2, zm-1.10.2-r1,
    /// zm-1.10.2-r3 or zm-1.10.2-r10, for an `alert-firing` rule's reader,
    /// as `watchdog --binding`. Omitted, zenoh 1.10.1's (#1011).
    #[arg(long, value_name = "NAME", requires = "on",
          add = ArgValueCandidates::new(completion::bindings))]
    pub(crate) binding: Option<zenkey_model::link::Binding>,
    /// Leave the revisions' bundles out of the header (`.zrec` version 4):
    /// a reader of the file then needs --contracts to decode it.
    #[arg(long)]
    pub(crate) no_bundles: bool,
    /// Revisions known offline: across a face, the scope and the header's
    /// revisions and bundles; with --on, for the rules that judge a payload
    /// or a QoS against its contract. --catalog (one) is stated in the
    /// header, the catalog the capture's times count from (`.zrec` version
    /// 4); two are refused.
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `record --preamble`: what a triggered capture's state preamble is a
/// snapshot of — the preamble's two semantics (tooling guide §5) plus
/// "none" (#218).
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum PreambleMode {
    /// Only the state keys absent from the retained window, fetched at
    /// trigger time: what the ring cannot tell you.
    AbsentFromWindow,
    /// Every state key under the watched selectors, fetched at trigger
    /// time, ring or no ring.
    Full,
    /// No preamble — the pre-roll's `state` rows are then deltas with no
    /// base, and the file says nothing to the contrary.
    None,
}

/// The `timeline` verb's flags (#216; zk2's since #612, FJ8b) — one struct,
/// the `GenArgs` pattern.
#[derive(clap::Args)]
pub(crate) struct TimelineArgs {
    /// Full wire selectors to watch — this session is in no namespace, so a
    /// selector is the key as the wire carries it. Default: the deployment's
    /// zk2 data, `<ns>/zk2/**`, whose `**` reaches no verbatim chunk
    /// (`@stream`, `@state`, …) — excluded, not empty, and the report says
    /// so (O5); --explicit names them. Not with --from.
    #[arg(value_name = "SELECTOR", add = ArgValueCandidates::new(completion::keys))]
    pub(crate) selectors: Vec<String>,
    #[command(flatten)]
    pub(crate) explicit: ExplicitArgs,
    #[command(flatten)]
    pub(crate) face: AcrossFaceArgs,
    /// The passive window, seconds. Not with --from: a capture's span is in
    /// its rows.
    #[arg(long = "for", value_name = "SECS", required_unless_present = "from")]
    pub(crate) for_secs: Option<f64>,
    /// Which clock to order on. Every emitted row carries `order_by`, so a
    /// line cut out of the stream still says which axis its `pos` is on.
    #[arg(long, value_enum, default_value = "arrival")]
    pub(crate) order: OrderArg,
    /// Read the window from a .zrec capture instead of the bus — the same
    /// projection, so the same window rendered live and from its file is
    /// identical. Keys are read under the capture's stated namespace, and
    /// resolved through `--contracts` alone: a file names no owner.
    #[arg(long, value_name = "FILE",
          conflicts_with_all = ["selectors", "for_secs", "explicit", "across_face"])]
    pub(crate) from: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The `snapshot` verb's flags (zk2's since #612, FJ8b) — one struct the dispatcher
/// hands over whole, destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
pub(crate) struct SnapshotArgs {
    /// Full wire selectors, repeatable — this session is in no namespace,
    /// so a selector is the key as the wire carries it. Each is narrowed to
    /// its state keys (only `state` and `@state` answer a GET, spec §1.3),
    /// one GET each. Default: the deployment's zk2 data, `<ns>/zk2/**`,
    /// which reaches every `state` key and no `@state` one (O5): name
    /// `@state` to snapshot it, or pass --explicit.
    #[arg(value_name = "SELECTOR", add = ArgValueCandidates::new(completion::keys))]
    pub(crate) selectors: Vec<String>,
    /// Also take the deployment's explicit state, `<ns>/zk2/*/*/*/@state/**`,
    /// beside the default `<ns>/zk2/**`, so every state key is asked,
    /// `@state` included (#924). `@stream` is not added: a stream answers
    /// no GET (spec §1.3). Opt-in, never the default: an explicit kind is
    /// kept off every wildcard because it is large (core §1.3). Not with a
    /// SELECTOR (exit 2): it would add every service's `@state` to the
    /// scope you typed, so name it under your own prefix instead
    /// (`<ns>/zk2/<system>/*/*/@state/**`).
    #[arg(long)]
    pub(crate) explicit: bool,
    #[command(flatten)]
    pub(crate) face: AcrossFaceArgs,
    /// Output file. Refused (exit 2) when nobody answered: a file of
    /// silence would read as an empty deployment. An existing file is
    /// refused too (exit 2), before any session, unless --overwrite.
    #[arg(long, short = 'o', value_name = "FILE", required = true)]
    pub(crate) out: Option<String>,
    /// Replace an existing --out file instead of refusing it.
    #[arg(long)]
    pub(crate) overwrite: bool,
    /// Replies kept per selector; past it they are drained, counted, and
    /// the header says how many (O6).
    #[arg(long, value_name = "N", default_value_t = zenkey_fleet::DEFAULT_MAX_REPLIES)]
    pub(crate) max_replies: usize,
    /// Skip the presence read. Cheaper, and then every holder is
    /// `unattributed`, every stamp unattributable, and a key resolves past
    /// its address only through --contracts — the file says so rather than
    /// guessing.
    #[arg(long)]
    pub(crate) no_presence: bool,
    #[command(subcommand)]
    pub(crate) cmd: Option<SnapshotSub>,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

#[derive(Subcommand)]
pub(crate) enum SnapshotSub {
    /// Compare two .zsnap files by zk2 key, offline.
    ///
    /// No bus. Each row's key is read relative to its own file's namespace,
    /// so two deployments of the same services line up on the keys those
    /// services publish (a key outside its file's namespace keeps its wire
    /// spelling). Both spans are stated, and the facets (value, conformance,
    /// holder) stay apart; between two namespaces a stamp that moved alone
    /// is not a change — two deployments, two clocks. Exit 0 identical, 1
    /// they differ, 2 a file could not be read.
    Diff(SnapshotDiffArgs),
}

#[derive(clap::Args)]
pub(crate) struct SnapshotDiffArgs {
    /// The earlier snapshot.
    pub(crate) a: String,
    /// The later snapshot.
    pub(crate) b: String,
    /// Field-level changes listed per key before the rest are counted.
    #[arg(long, value_name = "N", default_value_t = 20)]
    pub(crate) max_changes: usize,
    #[command(flatten)]
    pub(crate) out: OutputArgs,
}

#[derive(clap::Args)]
pub(crate) struct ReplayArgs {
    /// The .zrec file to replay.
    pub(crate) file: String,
    /// Pacing scale: 2.0 replays twice as fast as captured.
    #[arg(long, default_value_t = 1.0)]
    pub(crate) speed: f64,
    /// List every would-be put and publish nothing (no session is
    /// even opened). Preview pacing is not simulated.
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Replay even though the resolved base differs from the capture
    /// header's — or both are empty, which cannot tell two deployments
    /// apart.
    #[arg(long)]
    pub(crate) force_base: bool,
    /// Write what is not this replay's to write: recorded deletes (a
    /// tombstone on a key no contract describes is the operator's act),
    /// and a zk2 service's own keys where that service runs (P3, spec §6).
    #[arg(long = "i-know")]
    pub(crate) i_know: bool,
    /// Publish into this deployment namespace, through a session opened in
    /// it: every key is moved from the capture's base into NS, so a
    /// replayer stands in for the owners it recorded in a namespace of its
    /// own (spike S13). Typed only, never read from the environment or a
    /// context. A zk2 service's own key replayed into the namespace it was
    /// recorded in — NS equal to the capture's base, or no --namespace at
    /// all — is refused unless --i-know (P3).
    #[arg(long, value_name = "NS")]
    pub(crate) namespace: Option<String>,
    /// Publish a version-2 capture's preamble rows too — state at capture
    /// start, re-stamped now (tooling guide §5). Off by default: re-stamped
    /// state wins last-writer-wins, so the preamble republishes a whole
    /// snapshot over the live fleet with no pacing between the rows; the
    /// rows are skipped and counted instead.
    #[arg(long)]
    pub(crate) seed_state: bool,
    /// QoS axes for rows that recorded none (a version-1 or 2 capture):
    /// `priority/congestion/reliability[+express]`. A version-3 row
    /// publishes with the axes it rode with.
    #[arg(long, value_name = "AXES", value_parser = qos_arg, default_value = "data/drop/reliable")]
    pub(crate) qos: zenkey_fleet::WireQos,
    /// The deployment this bus carries, which the capture's base must match
    /// unless --force-base (without --namespace). Resolution: flag > env >
    /// active context > empty, the bus-root deployment.
    #[arg(long, value_name = "BASE", env = "ZENCTL_BASE")]
    pub(crate) base: Option<String>,
    #[command(flatten)]
    pub(crate) session: SessionArgs,
}

/// The `serve` verb's flags (#612, FJ8a) — one struct the dispatcher hands
/// over whole, destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct ServeArgs {
    /// The address the mock owner runs at, `<system>/<service>`: yours to
    /// name. One whose instance token is already present is refused
    /// unless --i-know.
    #[arg(value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: zenkey_model::grammar::Addr,
    /// `<name>.v<major>`, optionally `@<fingerprint>` (or a prefix of one).
    #[arg(value_name = "IFACE[@FP]", value_parser = revision_arg,
          add = ArgValueCandidates::new(completion::ifaces))]
    pub(crate) target: RevisionSpec,
    /// The operation: its template (`diagnostics`), or `@op/<template>`.
    pub(crate) operation: String,
    /// The fixed reply: inline JSON, `@file`, or `-` for stdin (read once)
    /// — the bytes as given for a raw response type — encoded as the
    /// contract's response type, as `call` encodes a request. Omitted: a
    /// synthesized response (--seed). Not with --refuse.
    #[arg(value_name = "JSON|@FILE|-", conflicts_with = "refuse")]
    pub(crate) reply: Option<Source>,
    /// Refuse every call with this envelope code instead of replying
    /// (spec §5.2).
    #[arg(long, value_enum, value_name = "CODE")]
    pub(crate) refuse: Option<RefuseCode>,
    /// The refusal's message, for a human (never parsed).
    #[arg(long, value_name = "TEXT", requires = "refuse")]
    pub(crate) message: Option<String>,
    /// The refusal's cause: required by `unavailable`, refused with any
    /// other code (spec §5.2).
    #[arg(long, value_enum, value_name = "CAUSE", requires = "refuse")]
    pub(crate) cause: Option<CauseArg>,
    /// A role binding, `ROLE=SYSTEM/SERVICE[,…]`, repeatable (R1): a
    /// contract's required role must be bound, or a service does not
    /// start.
    #[arg(long = "bind", value_name = "ROLE=PROVIDERS")]
    pub(crate) binds: Vec<String>,
    /// The seed a synthesized reply is made with.
    #[arg(long, default_value_t = 42)]
    pub(crate) seed: u64,
    /// Exit after N calls (default: until interrupted).
    #[arg(long, value_name = "N")]
    pub(crate) count: Option<u64>,
    /// Stop after this many seconds (default: until interrupted).
    #[arg(long = "for", value_name = "SECS")]
    pub(crate) for_secs: Option<f64>,
    /// Take the mock owner's runs from this record (core §4.3): 2 bytes,
    /// the last 16-bit run issued, each instance's next run made durable
    /// there before anything is written under it. A file that does not
    /// exist yet starts at run 0. Keep it with the service wherever it
    /// runs. Without it, each instance draws a random 32-bit run. Refused
    /// (exit 2) beside an interface a major of redundancy governs, whose
    /// candidates draw 32-bit runs.
    #[arg(long = "run-file", value_name = "PATH")]
    pub(crate) run_file: Option<PathBuf>,
    /// Start beside an instance already running at the address: a second
    /// answerer of its operations (P3) and a split-brain on every exclusive
    /// resource (spec §6).
    #[arg(long = "i-know")]
    pub(crate) i_know: bool,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The envelope codes a mock owner may refuse a call with (spec §5.2).
/// `fanout_forbidden` (O2) and `expired` (O8) are the runtime's own, never
/// a handler's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum RefuseCode {
    #[value(name = "invalid_request")]
    InvalidRequest,
    #[value(name = "not_found")]
    NotFound,
    Unavailable,
    Forbidden,
    Busy,
    Internal,
    App,
}

/// An `unavailable` envelope's cause (spec §2.3, §5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum CauseArg {
    Build,
    Config,
    Capability,
}

/// The `scout` verb's flags — one struct the dispatcher hands over whole,
/// destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct ScoutArgs {
    /// Filter by advertised kind. Repeatable; default: all three.
    #[arg(long, value_enum)]
    pub(crate) what: Vec<ScoutWhat>,
    /// Seconds to wait for Hellos (default 5; a context may override).
    #[arg(long, value_name = "SECS")]
    pub(crate) timeout: Option<u64>,
    /// Endpoint to connect to, repeatable — reaches gossip scouting
    /// where multicast is filtered.
    #[arg(long, short = 'c')]
    pub(crate) connect: Vec<String>,
    /// Endpoint to listen on, repeatable.
    #[arg(long, short = 'l')]
    pub(crate) listen: Vec<String>,
    /// Use a named context for endpoints/timeout defaults.
    #[arg(long, value_name = "NAME", add = ArgValueCandidates::new(completion::contexts))]
    pub(crate) context: Option<String>,
    /// table = census (deduped by zid); ndjson = arrival log, one Hello
    /// per line as heard.
    #[command(flatten)]
    pub(crate) out: OutputArgs,
}

/// The `watchdog` verb's flags — one struct the dispatcher hands over whole,
/// destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct WatchdogArgs {
    /// One rule (repeatable): `rate-above <SEL> <HZ>`,
    /// `rate-below <SEL> <HZ>`, `silent-for <SEL> <SECS>`,
    /// `invalid-payload <SEL>` (a payload that does not decode as its
    /// declared type, or fails its JSON Schema), `qos-mismatch <SEL>` (a
    /// sample whose priority, congestion control or express differs from
    /// its resource's, spec §2.4), `instance-gone <SYSTEM/SERVICE>` (`*`
    /// in either position: each address the pattern matches is up while an
    /// instance token is held, and gone when none is with a complete read
    /// behind it, read from the live presence projection, §8.1 — under a
    /// wildcard only an address seen held can go, and an exact address is
    /// watched from the start; the rule fires while any address is gone,
    /// zenwatch's rule notifying per address from the same reading; v1's
    /// origin-down), `doctor <CHECK-ID>`, `alert-firing <SEL>
    /// [info|warning|critical]` (alarms.v1 §2.15: an alarm firing at or
    /// above the floor, default warning, under a base-relative selector
    /// `zk2/…` that reaches alarm keys; ok only when every owner in scope is
    /// known whole and none fires, unobservable otherwise, never ok),
    /// `dropped`. Selectors are wire keys (this session is in no namespace),
    /// but alert-firing's, which is read in the namespace; the rules that
    /// read the deployment read it through a second session in its namespace
    /// (`--namespace`): the lens and the doctor once per tick, beside the
    /// drain, presence as it moves, the alarms by a subscription seeded by
    /// S4's GET and re-read each tick.
    #[arg(long = "rule", value_name = "RULE", required = true)]
    pub(crate) rules: Vec<String>,
    // Across a constrained face the rules' selectors are narrowed to the
    // contracts' scope, and a rule that reads presence or the doctor is
    // refused, exit 2: neither crosses a face (`cmd/watchdog.rs`).
    #[command(flatten)]
    pub(crate) face: AcrossFaceArgs,
    /// Seconds between evaluations — the one period flag (#307).
    #[arg(long, value_name = "SECS", default_value_t = 5.0)]
    pub(crate) every: f64,
    /// Stop after N evaluations (default: run until interrupted). A bounded
    /// run exits on how its rules ended: 1 if any is firing, else 2 if any
    /// is unobservable, else 0.
    #[arg(long, value_name = "N")]
    pub(crate) count: Option<u64>,
    /// This host's clock and the owners' agree within the HLC delta (500
    /// ms), as the deployment keeps them: a `doctor health-*` rule's doctor
    /// then ages a health.v1 status reply's stamp against this clock
    /// (freshness.v1 §2.6), as `doctor --clocks-synced` does. The doctor
    /// listens to no status, so without it those rules read unobservable.
    #[arg(long)]
    pub(crate) clocks_synced: bool,
    /// The zenoh the deployment's routers run, by its `link.v2` name
    /// (§2.4): zenoh-1.10.1, zenoh-1.10.2, zm-1.10.2-r1, zm-1.10.2-r3 or
    /// zm-1.10.2-r10. An `alert-firing` rule's reader reads its window and
    /// its own stall by that zenoh's lease, keep-alives and
    /// wait_before_close (`link.v2` §2.19): zm-1.10.2-r1 waits 10 s before
    /// it closes, and every other 5 s. No other rule reads them. Omitted,
    /// zenoh 1.10.1's (#1011).
    #[arg(long, value_name = "NAME", add = ArgValueCandidates::new(completion::bindings))]
    pub(crate) binding: Option<zenkey_model::link::Binding>,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The `check expect` verb's flags (zk2's since #612, FJ8b) — one struct the
/// dispatcher hands over whole, destructured in the verb rather than in
/// `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct CheckExpectArgs {
    /// The service, `<system>/<service>`, either position `*`.
    #[arg(value_name = "SYSTEM/SERVICE", add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: String,
    /// `<name>.v<major>`, optionally `@<fingerprint>` (or a prefix of one).
    #[arg(value_name = "IFACE[@FP]", value_parser = revision_arg,
          add = ArgValueCandidates::new(completion::ifaces))]
    pub(crate) target: RevisionSpec,
    /// The stream, state or event resource whose samples are expected: its
    /// template, or `<kind token>/<template>`. Omitted, only --present is
    /// asked.
    pub(crate) resource: Option<String>,
    /// A template parameter, `NAME=VALUE` with the value unslugged,
    /// repeatable. A parameter not given is a wildcard.
    #[arg(long = "param", value_name = "NAME=VALUE", value_parser = param_arg)]
    pub(crate) params: Vec<(String, String)>,
    /// Observation window, seconds. It closes early once every claim holds,
    /// but only --at-least and --present can end it: a rate, --absent,
    /// --valid-payload and --qos declared read it whole.
    #[arg(long = "for", value_name = "SECS", default_value_t = 30.0)]
    pub(crate) for_secs: f64,
    /// Require at least N samples (default 1 unless --absent).
    //
    // `--at-least`, not `--count` (#307): `--count` is a stop bound
    // everywhere else in the tool, and here it was an assertion.
    #[arg(long, value_name = "N")]
    pub(crate) at_least: Option<u64>,
    /// Samples/second floor, measured over the full window.
    #[arg(long, value_name = "HZ")]
    pub(crate) rate_min: Option<f64>,
    /// Samples/second ceiling, measured over the full window.
    #[arg(long, value_name = "HZ")]
    pub(crate) rate_max: Option<f64>,
    /// Require every payload in the window to conform to its declared type:
    /// it decodes as the type, and a JSON Schema value satisfies it (spec
    /// §7.2, §7.3). "Not checked" fails the assertion, with the reason. The
    /// window is read whole, and a drop cannot carry it (exit 2).
    #[arg(long)]
    pub(crate) valid_payload: bool,
    /// Require every sample in the window to ride its resource's declared
    /// QoS: priority, congestion control and express (spec §2.4). The
    /// window is read whole, and a drop cannot carry it (exit 2).
    #[arg(long, value_name = "declared", value_parser = ["declared"])]
    pub(crate) qos: Option<String>,
    /// Assert silence: no sample may arrive within the window.
    #[arg(long, conflicts_with_all = ["at_least", "rate_min", "rate_max", "valid_payload", "qos"])]
    pub(crate) absent: bool,
    /// Require the address to hold the interface's token within the window
    /// (spec §8.1). A complete read with none is "no token visible to this
    /// reader" (not met); one that ended at its timeout cannot carry it
    /// (exit 2).
    #[arg(long)]
    pub(crate) present: bool,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The `check probe` verb's flags (zk2's since #612, FJ8b) — one struct the
/// dispatcher hands over whole, destructured in the verb rather than in
/// `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct CheckProbeArgs {
    /// The provider, `<system>/<service>` — bound as a consumer binds a
    /// role, either position `*`.
    #[arg(value_name = "SYSTEM/SERVICE", add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: String,
    /// `<name>.v<major>`, optionally `@<fingerprint>` (or a prefix of one).
    #[arg(value_name = "IFACE[@FP]", value_parser = revision_arg,
          add = ArgValueCandidates::new(completion::ifaces))]
    pub(crate) target: RevisionSpec,
    /// The stream, state or event resource: its template, or `<kind
    /// token>/<template>`.
    pub(crate) resource: String,
    /// A template parameter, `NAME=VALUE` with the value unslugged,
    /// repeatable (R2). A parameter not given is a wildcard.
    #[arg(long = "param", value_name = "NAME=VALUE", value_parser = param_arg)]
    pub(crate) params: Vec<(String, String)>,
    /// How long a value has to arrive, seconds.
    #[arg(long = "for", value_name = "SECS", default_value_t = 10.0)]
    pub(crate) for_secs: f64,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The `check conform` verb's flags (#703) — one struct the dispatcher
/// hands over whole, destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct CheckConformArgs {
    /// The service, `<system>/<service>`: one service, since a suite judges
    /// one owner.
    #[arg(value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: zenkey_model::grammar::Addr,
    /// `<name>.v<major>`, optionally `@<fingerprint>` (or a prefix of one):
    /// the revision under test is the one the service's descriptor claims,
    /// and a fingerprint given here must be it.
    #[arg(value_name = "IFACE[@FP]", value_parser = revision_arg,
          add = ArgValueCandidates::new(completion::ifaces))]
    pub(crate) target: RevisionSpec,
    /// How long the stream, state and event resources are listened to,
    /// seconds.
    #[arg(long = "for", value_name = "SECS", default_value_t = 5.0)]
    pub(crate) for_secs: f64,
    /// Call every exposed operation, not only those declared idempotent:
    /// each call is a write, with a synthesized request.
    #[arg(long = "i-know")]
    pub(crate) i_know: bool,
    /// Also write the suite as JUnit XML to FILE.
    #[arg(long, value_name = "FILE")]
    pub(crate) junit: Option<PathBuf>,
    /// The seed requests are synthesized with — same seed, same requests.
    #[arg(long, default_value_t = 42)]
    pub(crate) seed: u64,
    /// Trust every admin-space answer, not only a verified router's: an
    /// owner's own Zenoh timestamp, on a resource core §4.3's table lists,
    /// passes `state-stamp` only against the routers this run verified
    /// (spec §4.2, 0.17). Pass it only when the deployment's grants deny
    /// `@/**` queryables to every principal (§11.1).
    #[arg(long)]
    pub(crate) trust_admin_space: bool,
    /// This tool's grants let it call the service, or the deployment runs no
    /// access control: a silent call to a present service is then a finding
    /// (O3). No tool can observe its grants (spec §5.1, 0.17), so without
    /// this flag such a silence is unobservable.
    #[arg(long)]
    pub(crate) calls_granted: bool,
    /// This host's clock and the owners' agree within the HLC delta (500
    /// ms), as the deployment keeps them: a state reply's stamp is then aged
    /// against this clock (freshness.v1 §2.6). Without it, a stamp is aged
    /// only against a clock this run measured on a live put.
    #[arg(long)]
    pub(crate) clocks_synced: bool,
    /// The deployment's link lease, seconds (zenoh's
    /// `transport/link/tx/lease`): a path gone silent withdraws the owner's
    /// token only when it runs out, so a window that could pass is followed
    /// by this, or --wait-before-close when longer, and --timeout, of
    /// watching the owner (spec §2.7, 0.25; observer §5.2). Default:
    /// --face-policy's, else --binding's, else zenoh 1.10.1's 10 s.
    #[arg(long, value_name = "SECS")]
    pub(crate) lease: Option<f64>,
    /// The routers' wait_before_close, seconds (zenoh's
    /// `transport/link/tx/queue/congestion_control/block/wait_before_close`):
    /// a router waits that long on this run's full queue, then closes the
    /// transport. A window is lossless only if this run never stalled longer
    /// than it, nor than --lease less one of the routers' keep-alive
    /// intervals (spec §2.7, 0.27). A router that waits it tells a
    /// withdrawal that late, so where it is longer than --lease, a window's
    /// owner is watched for it (observer §5.2). Default: --face-policy's,
    /// else --binding's, else zenoh 1.10.1's 5 s.
    #[arg(long, value_name = "SECS")]
    pub(crate) wait_before_close: Option<f64>,
    /// The routers' face policy (TOML, `link.v2` §2.1): its `[transport]`
    /// is what they run, so its lease and wait_before_close are the
    /// defaults of --lease and --wait-before-close, and its keep_alive the
    /// stall bound's (#1011). A device its device faces list (`attach =
    /// "device"`, link.v2 §2.5) is on a first hop (observer §3.11) and
    /// holds no bundle (core §8.4), so contract-served asks it none. A
    /// `link.v1` policy states no transport and is refused, exit 2.
    #[arg(long = "face-policy", value_name = "FILE")]
    pub(crate) face_policy: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) binding: BindingArgs,
    /// Do not ask this case (repeatable): every row of it reads `not_asked`,
    /// which neither passes nor fails the run, and nothing it alone would
    /// send is sent: no call for `operation`, no fan-out probe for
    /// `fanout-refused`, no standby probe for `redundancy-standby`.
    #[arg(long, value_name = "CASE", value_parser = case_id,
          add = ArgValueCandidates::new(completion::case_ids))]
    pub(crate) skip: Vec<zenkey_fleet::report::CaseId>,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `zenctl config`'s verbs (#768, CC): config.v1's reads and acts.
#[derive(Subcommand)]
pub(crate) enum ConfigCmd {
    /// Read a service's configuration: the view, or the compact status.
    ///
    /// One S4 GET of the owner's config.v1 view and status (core §4.2), or of
    /// the status alone (--status: two radio frames where the view takes
    /// six, §2.19), after presence and the descriptor (the premise of every
    /// answer: a service implements config.v1 when its descriptor lists it,
    /// §2.1). Each document is judged fresh, stale or unobservable by
    /// freshness.v1 at its 60 s horizon: a reply's stamp is aged only
    /// against a clock trusted to the HLC delta, measured on a live put
    /// during --for, or on the deployment's word, --clocks-synced. Then
    /// what a tool may conclude (§5), each answer yes, no, not yet,
    /// unobservable or not asked: is a change pending; did a change land
    /// and was its undo clean (--token); is each group writable; will each
    /// value survive a restart; has the owner converged to its desired
    /// document. Only a fresh document is the owner's word: a stale one, or
    /// a GET that drew nothing, answers nothing, never no. A sensitive value
    /// is never shown. Exit 0 a document read, 1 the owner answered with one
    /// that does not decode, 2 nothing read (silence, an absent service, one
    /// whose descriptor does not list config.v1).
    Get(ConfigGetArgs),
    /// Change one group's parameters, checked against the served schema first.
    ///
    /// The view is read first (S4), each NAME=VALUE typed as the kind the
    /// schema declares, and the change run through the owner's own checks
    /// (§2.5): what the owner would refuse is refused here, in its words,
    /// and nothing is sent (exit 2; --no-precheck sends it anyway, typed by
    /// spelling). A sensitive parameter is given only from a file or
    /// standard input, NAME=@FILE or NAME=@-, never inline, and is never
    /// echoed (§2.15); a text beginning with @ is written @@. A reach group
    /// can cut the link its reply travels on (§2.4): it needs --confirm-s
    /// (or --join), and the operator's yes at a terminal or --i-know from a
    /// script, as does any change with a window to a group whose class could
    /// not be read. A hot group answers `applied`, the read-back after the
    /// apply; a reach group `pending`, its token, apply_at and deadline on
    /// the owner's clock, before the apply: read the view over the new link,
    /// then `config confirm`. Exit 0 an answer of the reply type, 1 a
    /// refusal, 2 silence (a set that drew nothing started nothing a tool
    /// can name) or an input refused here.
    Set(ConfigSetArgs),
    /// Keep the pending change: it becomes the last change.
    ///
    /// config.v1 §2.10. Answered with the view after the act, or the compact
    /// status with --status. A confirm before every group of the change is
    /// applied is `busy`; one after the deadline, `busy` until the undo has
    /// run and `not_found` after. No control operation is idempotent: a confirm
    /// retried after a lost reply finds nothing pending, so read the last
    /// change instead (`config get --token`). Exit 0 answered, 1 refused, 2
    /// silence.
    Confirm(ConfigTokenArgs),
    /// Undo the pending change now, as its deadline would.
    ///
    /// config.v1 §2.10, §2.11. Answered as `confirm` is. Exit 0 answered, 1
    /// refused, 2 silence.
    Cancel(ConfigTokenArgs),
    /// Move the pending change's deadline to now plus --confirm-s.
    ///
    /// config.v1 §2.10: earlier or later than before; the window is raised to the owner's
    /// floor (§2.8). Answered as `confirm` is. Exit 0 answered, 1 refused, 2
    /// silence.
    Extend(ConfigExtendArgs),
    /// Make the last change survive a restart: its own key, its own grant.
    ///
    /// config.v1 §2.13: TOKEN is the last change's: the pending change's is `busy` (confirm
    /// it first), an older one `not_found`, one that set a sensitive value
    /// `forbidden`; an owner with no persisted layer answers `unavailable`,
    /// cause config. Answered as `confirm` is. A deployment can grant a
    /// change and withhold persist (§2.21): a refusal by access control is
    /// silence, never not_found. Exit 0 answered, 1 refused, 2 silence.
    Persist(ConfigTokenArgs),
}

/// `zenctl config get`'s flags (#768, CC).
#[derive(clap::Args)]
pub(crate) struct ConfigGetArgs {
    /// The service, `<system>/<service>`.
    #[arg(value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: zenkey_model::grammar::Addr,
    /// Read the compact status alone: its values, instance, revision, floor,
    /// pending change, last change and desired report, never the view's
    /// schema (§2.19).
    #[arg(long)]
    pub(crate) status: bool,
    /// A change you made, by the token its set was answered with: did it
    /// land, and was its undo clean (§5)? Its events are read where a window
    /// hears them, or a union storage replays them.
    #[arg(long, value_name = "TOKEN")]
    pub(crate) token: Option<String>,
    /// The instance that answered that set (the view's `instance`): a
    /// restart since is then a rollback this reader can name (§2.12).
    #[arg(long, value_name = "ID", requires = "token")]
    pub(crate) instance: Option<String>,
    /// The revision of the desired document you put: has the owner
    /// converged to it (§2.18)? Default: the last document it acted on.
    #[arg(long, value_name = "REVISION")]
    pub(crate) desired_revision: Option<u64>,
    /// Listen to the view, the status and the change events this many
    /// seconds before the GET: a put heard confirms its document on this
    /// host's clock and measures the owner's clock (freshness.v1 §2.5,
    /// §2.6). 31 hears every owner's re-put at least once.
    #[arg(long = "for", value_name = "SECS")]
    pub(crate) for_secs: Option<f64>,
    /// This host's clock and the owner's agree within the HLC delta (500
    /// ms), as the deployment keeps them: a reply's stamp is then aged
    /// against this clock (freshness.v1 §2.6).
    #[arg(long)]
    pub(crate) clocks_synced: bool,
    /// The service sits across a constrained face (spec §8.5), where
    /// presence and descriptors do not cross: the deployment's word that it
    /// implements config.v1, the one revision of it in --contracts if one is,
    /// or, with a revision in --contracts that uses config.v2, that config
    /// interface (§2.19, R7).
    #[arg(long)]
    pub(crate) across_face: bool,
    #[command(flatten)]
    pub(crate) v2: ConfigV2Args,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `config.v2`'s flags on every `config` verb (#985 G3): the contracts a
/// `config.v2` owner's record and requests are read by, the catalog its
/// times count from, and across a face which interface and which face.
#[derive(Args, Clone)]
pub(crate) struct ConfigV2Args {
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    /// Across a face, the config interface (`<name>.v<major>`) among the
    /// revisions in hand that use config.v2: the deployment's word for the
    /// service's, since no descriptor crosses (config.v2 §2.1).
    #[arg(long, value_name = "IFACE", requires = "across_face")]
    pub(crate) iface: Option<String>,
    /// With --face, the `link.v2` face policy the service sits across: the
    /// default --timeout is the face's `reply_timeout_ms` (core §8.1), and
    /// the session runs its `[transport]` where its own link is on the face
    /// (#988 L4, `link.v2` §2.20). A `link.v1` policy is refused, exit 2.
    #[arg(long = "face-policy", value_name = "FILE", requires_all = ["across_face", "face"])]
    pub(crate) face_policy: Option<PathBuf>,
    /// The face of --face-policy, by its name (`[face.<name>]`).
    #[arg(long = "face", value_name = "NAME", requires = "face_policy")]
    pub(crate) face: Option<String>,
}

/// The call metadata an act claims (core O7): never authentication.
#[derive(Args, Clone)]
pub(crate) struct ClaimArgs {
    /// Who is asking, as the change event records it: claimed, never
    /// authentication; the access control is the authority (§2.17). Default:
    /// $USER, when set.
    #[arg(long, value_name = "NAME")]
    pub(crate) actor: Option<String>,
    /// The request id the change event records. Default: a fresh ULID.
    #[arg(long, value_name = "ID")]
    pub(crate) request_id: Option<String>,
}

/// `zenctl config set`'s flags (#768, CC).
#[derive(clap::Args)]
pub(crate) struct ConfigSetArgs {
    /// The service, `<system>/<service>`.
    #[arg(value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: zenkey_model::grammar::Addr,
    /// The group: the parameters that change together, the unit that has a
    /// class and that the key names (`@op/set/<GROUP>`).
    #[arg(value_name = "GROUP")]
    pub(crate) group: String,
    /// The values, NAME=VALUE, NAME=@FILE or NAME=@- (standard input, once):
    /// a subset of the group changes those alone, and none at all is a
    /// change of nothing (§2.5).
    #[arg(value_name = "NAME=VALUE")]
    pub(crate) values: Vec<String>,
    /// The window, seconds: the change is undone at its deadline unless
    /// confirmed, the window raised to the owner's floor (§2.8). Required
    /// for a reach group, unless --join.
    #[arg(long, value_name = "SECS", value_parser = clap::value_parser!(u64).range(1..))]
    pub(crate) confirm_s: Option<u64>,
    /// Join the pending change by its token (§2.7): the group is applied
    /// under its window, confirmed, cancelled or undone with it. A joining
    /// set takes no window of its own, and does not move the deadline.
    #[arg(long, value_name = "TOKEN", conflicts_with = "confirm_s")]
    pub(crate) join: Option<String>,
    /// Refused unless the owner's revision is this one: the revision you
    /// read (§2.5, row 7).
    #[arg(long, value_name = "REVISION")]
    pub(crate) expected_revision: Option<u64>,
    /// A key that makes a resend safe for 300 s: the owner answers its first
    /// answer again, and applies nothing twice (§2.14).
    #[arg(long, value_name = "KEY")]
    pub(crate) idempotency_key: Option<String>,
    /// Check, and answer the view as it would read with these values
    /// applied, touching nothing (§2.9).
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Send without reading the view first: values typed by their spelling,
    /// nothing checked here, and the class unread, so a window asks for the
    /// operator's yes as a reach change does (§2.4).
    #[arg(long)]
    pub(crate) no_precheck: bool,
    /// The service sits across a constrained face: the status is read first
    /// rather than the view (two frames, not six; values typed by its
    /// values, the class unread), and a silence is unattributed, since
    /// presence does not cross (§2.19, R7).
    #[arg(long)]
    pub(crate) across_face: bool,
    /// Send a change that can cut the link without being asked: a reach
    /// group, or a window to a group whose class could not be read (§2.4).
    #[arg(long)]
    pub(crate) i_know: bool,
    #[command(flatten)]
    pub(crate) claim: ClaimArgs,
    #[command(flatten)]
    pub(crate) v2: ConfigV2Args,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `zenctl config confirm|cancel|persist`'s flags (#768, CC): a change named
/// by its token.
#[derive(clap::Args)]
pub(crate) struct ConfigTokenArgs {
    /// The service, `<system>/<service>`.
    #[arg(value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: zenkey_model::grammar::Addr,
    /// The change's token, as its set was answered (or the view's `pending`
    /// and `last_change` show it).
    #[arg(value_name = "TOKEN")]
    pub(crate) token: String,
    /// Answer with the compact status, not the view (`answer = "status"`):
    /// on a radio link the view is six frames, the status two (§2.10).
    #[arg(long)]
    pub(crate) status: bool,
    /// The service sits across a constrained face: a silence is
    /// unattributed, since presence does not cross (§2.19, R7).
    #[arg(long)]
    pub(crate) across_face: bool,
    #[command(flatten)]
    pub(crate) claim: ClaimArgs,
    #[command(flatten)]
    pub(crate) v2: ConfigV2Args,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `zenctl config extend`'s flags (#768, CC).
#[derive(clap::Args)]
pub(crate) struct ConfigExtendArgs {
    #[command(flatten)]
    pub(crate) change: ConfigTokenArgs,
    /// The new window, seconds from the owner's receipt of the extend,
    /// raised to its floor (§2.8, §2.10).
    #[arg(long, value_name = "SECS", required = true,
          value_parser = clap::value_parser!(u64).range(1..))]
    pub(crate) confirm_s: u64,
}

/// `zenctl health`'s flags (#721, PF) — one struct the dispatcher hands over
/// whole, destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct HealthArgs {
    /// One service, `<system>/<service>`; omitted, every service presence
    /// shows in the namespace.
    #[arg(value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: Option<zenkey_model::grammar::Addr>,
    /// This host's clock and the owners' agree within the HLC delta (500
    /// ms), as the deployment keeps them: a status reply's stamp is then aged
    /// against this clock (freshness.v1 §2.6), and no window is needed.
    #[arg(long)]
    pub(crate) clocks_synced: bool,
    /// The reading's window, seconds: a subscription to every status and to
    /// the faults, which measures this host's clock on the owners' live puts,
    /// confirms each status, and answers "is its clock ahead?". It opens
    /// once the subscription is declared and presence was read after it,
    /// when stderr says "listening"; across a face, where no presence is
    /// read, once the first reading's GET was answered after it. Default 31, just over the 30 s an owner
    /// re-puts its status within; with --clocks-synced, no window unless
    /// given.
    #[arg(long = "for", value_name = "SECS")]
    pub(crate) for_secs: Option<f64>,
    /// Seconds between the two readings when no window separates them: a
    /// status better than a check is reported from two readings a grace
    /// apart (health.v1 §2.2).
    #[arg(long, value_name = "SECS", default_value_t = 2.0)]
    pub(crate) grace: f64,
    /// The service sits across a constrained face (spec §8.5), where
    /// presence and descriptors do not cross: the deployment's word that it
    /// implements health.v2, or with --iface health.v1 that major (R7).
    /// `crosses` when the face lets its state/status cross, `denied` when
    /// it does not — health is then unobservable, never unhealthy or down
    /// (health.v2 §2.8).
    #[arg(long, value_enum, value_name = "STATUS", requires = "address")]
    pub(crate) across_face: Option<FaceStatus>,
    /// Across a face, the major the deployment's word says the service
    /// implements, since no descriptor crosses (health.v2 §2.10):
    /// health.v2 (the default) or health.v1.
    #[arg(long, value_enum, value_name = "IFACE", requires = "across_face")]
    pub(crate) iface: Option<HealthIface>,
    /// Contracts known offline, repeatable: an authoring file, a directory
    /// of them, or a `.history` root. A health.v2 owner's words are read by
    /// the tables (health.reasons, health.details, health.codes) of the
    /// revisions its descriptor names, these first, one not held retrieved
    /// from the bus (spec §8.4); never a revision it does not name. Across
    /// a face, the tables of these alone, the deployment's word, and the
    /// one revision of the face's major among them is the owner's: the
    /// status is confirmed within its horizon. A path that loads nothing is
    /// refused (exit 2).
    #[arg(long = "contracts", value_name = "PATH")]
    pub(crate) contracts: Vec<PathBuf>,
    /// The deployment catalog (core §8.6), repeatable: a `zk2-catalog/1`
    /// file the deployment provisions. A snapshot's confirmations are dated
    /// under the epoch of the catalog an owner's descriptor names, read
    /// through these; without one, an owner naming a catalog leaves them
    /// undated, so its members read unconfirmed by time. A file that is not
    /// a catalog is refused (exit 2).
    #[arg(long = "catalog", value_name = "PATH")]
    pub(crate) catalog: Vec<PathBuf>,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `zenctl alarms`'s flags (#800, AC) — one struct the dispatcher hands
/// over whole, destructured in the verb (#354).
#[derive(clap::Args)]
pub(crate) struct AlarmsArgs {
    /// The alarms asked of: a key expression, base-relative (`zk2/…`), that
    /// reaches alarms.v1 or alarms.v2 keys — one alarm
    /// (`zk2/lab/svc/alarms.v1/state/alarms/a659f813308ad1da`), one slot
    /// (`zk2/lab/svc/alarms.v2/state/alarms/0`), one owner's
    /// (`zk2/lab/svc/**`), a system's (`zk2/lab/**`). It names owners, not a
    /// major: each owner it reaches is read by the major its descriptor
    /// lists (alarms.v2 §2.17). Omitted, every alarm in the namespace.
    #[arg(
        value_name = "SELECTOR",
        default_value = "zk2/*/*/alarms.v1/state/alarms/*"
    )]
    pub(crate) selector: String,
    /// The floor of "is anything firing at or above it?" (alarms.v1 §2.15):
    /// info, warning or critical, in that order.
    #[arg(long, value_enum, value_name = "SEVERITY", default_value = "warning")]
    pub(crate) at_least: SeverityArg,
    /// This host's clock and the owners' agree within the HLC delta (500
    /// ms), as the deployment keeps them: a reply's stamp is then aged
    /// against this clock (freshness.v1 §2.6). Without it, only a clock the
    /// window measured on a live put of it is trusted.
    #[arg(long)]
    pub(crate) clocks_synced: bool,
    /// The reading's window, seconds: a subscription to the alarms and to
    /// the owners' instance tokens, declared before the GET, then the longer
    /// of --lease and --wait-before-close, and --timeout, more while the
    /// owners are watched (spec §2.7, 0.25; observer §5.2).
    /// It opens once the subscriptions are declared and the first presence
    /// read and GET were made after them, when stderr says "listening". An
    /// owner whose GET drew nothing is known whole only by a lossless window
    /// longer than 900 s, the owner present throughout (§2.15). Omitted, no
    /// subscription: the GET alone.
    #[arg(long = "for", value_name = "SECS")]
    pub(crate) for_secs: Option<f64>,
    /// The deployment's link lease, seconds: a window's owner is watched for
    /// this, or --wait-before-close when longer, and --timeout, past the
    /// window's end (spec §2.7, 0.25; observer §5.2). Default:
    /// --face-policy's, else --binding's, else zenoh 1.10.1's 10 s.
    #[arg(long, value_name = "SECS")]
    pub(crate) lease: Option<f64>,
    /// The routers' wait_before_close, seconds: a window is lossless only if
    /// this reader never stalled longer than it, nor than --lease less one
    /// of the routers' keep-alive intervals (spec §2.7, 0.27). Where it is
    /// longer than --lease, a window's owner is watched for it (observer
    /// §5.2). Default: --face-policy's, else --binding's, else zenoh
    /// 1.10.1's 5 s.
    #[arg(long, value_name = "SECS")]
    pub(crate) wait_before_close: Option<f64>,
    /// The routers' face policy (TOML, `link.v2` §2.1): its `[transport]`
    /// is what they run, so its lease and wait_before_close are the
    /// defaults of --lease and --wait-before-close, and its keep_alive the
    /// stall bound's (#1011). A `link.v1` policy states no transport and
    /// is refused, exit 2.
    #[arg(long = "face-policy", value_name = "FILE")]
    pub(crate) face_policy: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) binding: BindingArgs,
    /// The one owner the selector names sits across a constrained face
    /// (spec §8.5), where presence and descriptors do not cross: the
    /// deployment's word that it implements the major the selector spells
    /// (alarms.v2 where it spells that alone, else alarms.v1). `granted` when
    /// the face grants this reader a GET of them (link.v1 §2.9), `denied`
    /// when it does not — then every question is unobservable, never
    /// "nothing fires" (alarms.v1 §2.11, alarms.v2 §2.11).
    #[arg(long, value_enum, value_name = "GRANT")]
    pub(crate) across_face: Option<FaceGrant>,
    /// With --across-face and --face-policy, the face the owner sits
    /// across, by its name (`[face.<name>]`). Where that face states
    /// `clocks_agree = true` (`link.v2` §2.22), a heartbeat whose time is
    /// behind this host's clock by more than the alarms' ttl plus 500 ms
    /// confirms nothing, so an alarm it would have vouched for ages on
    /// from what confirmed it last (`freshness.v2` §2.5). A put that late,
    /// or one with no time, brings its document and confirms nothing
    /// either. A policy with one face needs no name. One with several,
    /// read with --across-face and no --face, is refused, exit 2.
    #[arg(long = "face", value_name = "NAME", requires_all = ["face_policy", "across_face"])]
    pub(crate) face: Option<String>,
    /// This host's clock reads no time to trust: no heartbeat and no put
    /// is then read as late across the face, whatever the face's policy
    /// states. A put with no time still confirms nothing.
    #[arg(long = "clock-unknown")]
    pub(crate) clock_unknown: bool,
    /// Contracts known offline, repeatable: an authoring file (`*.toml`), a
    /// directory of them, or a `.history` root. An alarms.v2 owner's table
    /// (`alarms.rules`) is read from the revisions its descriptor names,
    /// these first, one not held retrieved by fingerprint, never another
    /// revision's; with no descriptor of it in hand (an absent owner, across
    /// a face), from these, the deployment's word (alarms.v2 §4). Without a
    /// table, an alarm is shown by its numbers, unnamed.
    #[arg(long = "contracts", value_name = "PATH")]
    pub(crate) contracts: Vec<PathBuf>,
    /// The deployment catalog (core §8.6), repeatable: a `zk2-catalog/1`
    /// file the deployment provisions. A snapshot's confirmations are dated
    /// under the epoch of the catalog an owner's descriptor names, read
    /// through these; without one, an owner naming a catalog leaves them
    /// undated, so its members read unconfirmed by time. A file that is not
    /// a catalog is refused (exit 2).
    #[arg(long = "catalog", value_name = "PATH")]
    pub(crate) catalog: Vec<PathBuf>,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `zenctl redundancy`'s flags (#841, RC) — one struct the dispatcher hands
/// over whole, destructured in the verb (#354).
#[derive(clap::Args)]
pub(crate) struct RedundancyArgs {
    /// One address, `<system>/<service>`. Omitted, every governed interface
    /// in the namespace.
    #[arg(value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: Option<zenkey_model::grammar::Addr>,
    /// Only this interface, `<name>.v<major>`: asked even when its contract
    /// uses no major of redundancy, which answers not this profile's.
    #[arg(long, value_name = "IFACE", value_parser = iface_arg)]
    pub(crate) iface: Option<zenkey_model::grammar::IfaceId>,
    /// Seconds between the two presence reads (core §6): longer than the
    /// deployment's longest re-mint overlap. A positive number.
    #[arg(long, value_name = "SECS", default_value_t = 2.0)]
    pub(crate) grace: f64,
    /// The address sits across a constrained face (spec §8.5), where
    /// presence and descriptors do not cross: the deployment's word names
    /// the address and --iface, nothing is read, and every answer is
    /// unobservable, across_face (redundancy.v1 §2.13).
    #[arg(long, requires_all = ["address", "iface"])]
    pub(crate) across_face: bool,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `zenctl arbitration`'s flags (#909, BC) — one struct the dispatcher
/// hands over whole, destructured in the verb (#354).
#[derive(clap::Args)]
pub(crate) struct ArbitrationArgs {
    /// One consumer, `<system>/<service>`. Omitted, every consumer in the
    /// namespace whose descriptor requires a role carrying
    /// arbitration.policy.
    #[arg(value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: Option<zenkey_model::grammar::Addr>,
    /// Only this role: asked even when it carries no policy, which answers
    /// not this profile's. With no consumer's descriptor listing it, read
    /// from each contract in --contracts that declares it.
    #[arg(long, value_name = "ROLE")]
    pub(crate) role: Option<String>,
    /// How long the tool's own view listens, seconds: at least one
    /// deadline, or a view in the dead-man answers nothing (listening). 0
    /// listens not at all: the selection is not asked (not_listened).
    #[arg(long = "for", value_name = "SECS", default_value_t = 2.0)]
    pub(crate) for_secs: f64,
    /// The deployment's link lease, seconds: with --wait-before-close, the
    /// longest this reader may stall before it counts a loss (spec §2.7,
    /// 0.27), which leaves its view's answer unobservable (lost). Default:
    /// --face-policy's, else --binding's, else zenoh 1.10.1's 10 s.
    #[arg(long, value_name = "SECS")]
    pub(crate) lease: Option<f64>,
    /// The routers' wait_before_close, seconds (spec §2.7, 0.27): this
    /// reader may stall no longer than it, nor than --lease less one of the
    /// routers' keep-alive intervals. Default: --face-policy's, else
    /// --binding's, else zenoh 1.10.1's 5 s.
    #[arg(long, value_name = "SECS")]
    pub(crate) wait_before_close: Option<f64>,
    /// The routers' face policy (TOML, `link.v2` §2.1): its `[transport]`
    /// is what they run, so its lease and wait_before_close are the
    /// defaults of --lease and --wait-before-close, and its keep_alive the
    /// stall bound's (#1011). A `link.v1` policy states no transport and
    /// is refused, exit 2.
    #[arg(long = "face-policy", value_name = "FILE")]
    pub(crate) face_policy: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) binding: BindingArgs,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// An interface id, `<name>.v<major>` — clap's refusal, exit 2, naming the
/// argument.
fn iface_arg(s: &str) -> Result<zenkey_model::grammar::IfaceId, String> {
    s.parse().map_err(|e| format!("{e} (e.g. `ledger.v1`)"))
}

/// `zenctl desired`'s flags (#840, DD) — one struct the dispatcher hands
/// over whole, destructured in the verb (#354).
#[derive(clap::Args)]
pub(crate) struct DesiredArgs {
    /// The target, `<system>/<service>`. Omitted, every service in the
    /// namespace whose descriptor lists a role on a desired resource.
    #[arg(value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          add = ArgValueCandidates::new(completion::services))]
    pub(crate) target: Option<zenkey_model::grammar::Addr>,
    /// Only this role, as the target's descriptor lists it.
    #[arg(long, value_name = "ROLE")]
    pub(crate) role: Option<String>,
    /// The longest a target may be behind its author's current version, seconds
    /// (desired.v1 §2.17, text 0.5): the reading is made again every 500 ms
    /// while an answer may still move, until this has passed, and a target "not
    /// yet" on one version of its author's in every reading, the first and the
    /// last this far apart, is behind, the finding; any other answer between
    /// them starts the window again. A positive number: 0 is refused, since
    /// leaving --for out already makes one reading, in which "not yet" is never
    /// a finding.
    #[arg(long = "for", value_name = "SECS")]
    pub(crate) for_secs: Option<f64>,
    /// This host's clock and the owners' agree within the HLC delta (500 ms),
    /// as the deployment keeps them: a report's stamp is aged against this
    /// clock (freshness.v1 §2.6), and with --for an author's version stamped
    /// more than the window and the delta before its slice GET was answered is
    /// one a target "not yet" on it is behind, at once (desired.v1 §2.17, text
    /// 0.5). Without it, a report whose resource declares a horizon has an
    /// unobservable age.
    #[arg(long)]
    pub(crate) clocks_synced: bool,
    /// The target sits across a constrained face (spec §8.5; desired.v1
    /// §2.14, §2.17 step 2; desired.v2 §2.14), where presence and
    /// descriptors do not cross: the deployment's word that it serves
    /// --role, bound to --author or, with --unbound, the kill switch. No
    /// presence is read, the target's nor its author's, and the revisions
    /// are the ones --contracts holds: the one declaring the role, and the
    /// author's, which gives the slice (observer §7.5). The target's report
    /// and the author's slice are each one GET. Needs the target and
    /// --role, and one of --author and --unbound (exit 2 without).
    #[arg(long, requires_all = ["target", "role"])]
    pub(crate) across_face: bool,
    /// Across a face, the role's author, `<system>/<service>`, as the
    /// target's binding names it (desired.v1 §2.3).
    #[arg(long, value_name = "SYSTEM/SERVICE", value_parser = addr_arg,
          requires = "across_face", conflicts_with = "unbound")]
    pub(crate) author: Option<zenkey_model::grammar::Addr>,
    /// Across a face, the deployment's word that the role is listed unbound:
    /// the kill switch (desired.v1 §2.12), answered before any report.
    #[arg(long, requires = "across_face")]
    pub(crate) unbound: bool,
    /// Across a face, a target parameter's binding, `NAME=self.system` or
    /// `NAME=self.service`, repeatable, as the target's descriptor would
    /// list it (core R2). Omitted, each is bound as the author's declaration
    /// in --contracts orders its target parameters, the first `self.system`
    /// and the second `self.service` (desired.v1 §2.2); a declaration of one
    /// target parameter needs it, since which of the two it binds is the
    /// deployment's (exit 2 without). Given at all, it replaces that
    /// derivation: name every parameter. Each name once (exit 2 twice).
    #[arg(long = "param", value_name = "NAME=SELF", value_parser = param_arg,
          requires = "author")]
    pub(crate) params: Vec<(String, String)>,
    /// With --face, the `link.v2` face policy the target sits across (as
    /// #988 L4's verbs): the session runs the face's `[transport]` where
    /// its own link is on the face (`link.v2` §2.16, §2.20), a key the
    /// --zenoh-config file states winning, and every read waits at least the face's `reply_timeout_ms`, whatever
    /// --timeout says (core §8.1, observer §7.5). A `link.v1` policy states
    /// none of that and is refused, exit 2.
    #[arg(long = "face-policy", value_name = "FILE", requires_all = ["across_face", "face"])]
    pub(crate) face_policy: Option<PathBuf>,
    /// The face of --face-policy, by its name (`[face.<name>]`).
    #[arg(long = "face", value_name = "NAME", requires = "face_policy")]
    pub(crate) face: Option<String>,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `zenctl telemetry`'s flags (#819, TC) — one struct the dispatcher hands
/// over whole, destructured in the verb (#354).
#[derive(clap::Args)]
pub(crate) struct TelemetryArgs {
    /// The members asked of: a key expression, base-relative (`zk2/…`) —
    /// one member (`zk2/lab/meter/meter.v1/stream/drops`), one owner's
    /// (`zk2/lab/meter/**`), a system's (`zk2/lab/**`). Omitted, every
    /// metric resource the descriptors in the namespace declare.
    #[arg(value_name = "SELECTOR")]
    pub(crate) selector: Option<String>,
    /// The reading's window, seconds. It opens once the subscriptions are
    /// declared, presence is seeded, and each owner instance in scope
    /// answered its descriptor GET, when stderr says "listening": a sample
    /// put from then on is inside it (an owner that did not answer, the
    /// line names). Across a face, where no
    /// presence is read, it opens once S4's GET of a state metric resource
    /// in scope was answered after the subscriptions; with none in scope,
    /// after --settle, a margin and never proof, as the line says. A pair
    /// needs two conforming samples of one member within it.
    #[arg(long = "for", value_name = "SECS", default_value_t = 10.0)]
    pub(crate) for_secs: f64,
    /// The deployment's link lease, seconds: with --wait-before-close, the
    /// longest this reader may stall before it counts a loss, which leaves
    /// every pair across it without presence (spec §2.7, 0.27). Default:
    /// across a face, the `[transport]` of --face-policy, which here is
    /// given only with --across-face and --face; else --binding's; else
    /// zenoh 1.10.1's 10 s.
    #[arg(long, value_name = "SECS")]
    pub(crate) lease: Option<f64>,
    /// The routers' wait_before_close, seconds (spec §2.7, 0.27): this
    /// reader may stall no longer than it, nor than --lease less one of the
    /// routers' keep-alive intervals. Default: across a face, the
    /// `[transport]` of --face-policy, which here is given only with
    /// --across-face and --face; else --binding's; else zenoh 1.10.1's 5 s.
    #[arg(long, value_name = "SECS")]
    pub(crate) wait_before_close: Option<f64>,
    #[command(flatten)]
    pub(crate) binding: BindingArgs,
    /// The one owner the selector names sits across a constrained face
    /// (spec §8.5), where presence and descriptors do not cross: the
    /// deployment's word that it implements the contracts --contracts
    /// holds. No presence is read, so only an in-band epoch establishes one
    /// (telemetry.v1 §2.14), and a decrease without one reads as a reset.
    #[arg(long)]
    pub(crate) across_face: bool,
    /// Across a face with no state metric resource in scope, seconds to
    /// wait after the subscriptions are declared before the window opens:
    /// a margin for the declarations to cross the face, never proof that
    /// they did. With a state metric resource in scope, S4's GET of it is
    /// the proof and this is not used. Set it to the link's round trip; 0
    /// opens at once. Default 0.25, five times what a loopback face needed.
    #[arg(long, value_name = "SECS",
          default_value_t = zenkey_fleet::TELEMETRY_DEFAULT_SETTLE.as_secs_f64())]
    pub(crate) settle: f64,
    /// With --face, the `link.v2` face policy the owner sits across (#990
    /// V8, as #988 L4's verbs): the session runs the face's `[transport]`
    /// where its own link is on the face (`link.v2` §2.16, §2.20), a key the
    /// --zenoh-config file states winning, the
    /// default --timeout is the face's `reply_timeout_ms` (core §8.1), and
    /// that transport's lease and wait_before_close are the defaults of
    /// --lease and --wait-before-close, its keep_alive the stall bound's
    /// (#1011). The file is read once, before any session opens, and only
    /// with --across-face and --face: without them the flag is refused, so
    /// a reader on the routers' own side names their zenoh with --binding,
    /// or states --lease and --wait-before-close. A `link.v1` policy
    /// states none of that and is refused, exit 2.
    #[arg(long = "face-policy", value_name = "FILE", requires_all = ["across_face", "face"])]
    pub(crate) face_policy: Option<PathBuf>,
    /// The face of --face-policy, by its name (`[face.<name>]`).
    #[arg(long = "face", value_name = "NAME", requires = "face_policy")]
    pub(crate) face: Option<String>,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `zenctl timing`'s flags (#908, MC) — one struct the dispatcher hands
/// over whole, destructured in the verb (#354).
#[derive(clap::Args)]
pub(crate) struct TimingArgs {
    /// The members asked of: a key expression, base-relative (`zk2/…`) —
    /// one member (`zk2/lab/pace/pace.v1/stream/cmd`), one owner's
    /// (`zk2/lab/pace/**`), a system's (`zk2/lab/**`). Omitted, every timed
    /// stream the descriptors in the namespace declare.
    #[arg(value_name = "SELECTOR")]
    pub(crate) selector: Option<String>,
    /// The window, seconds, from its start (stderr's "listening"). A
    /// member's period needs a span of three periods, and its deadline a
    /// member held for longer than the deadline.
    #[arg(long = "for", value_name = "SECS", default_value_t = 10.0)]
    pub(crate) for_secs: f64,
    /// ε, the deployment's stated bound on how far an owner's stamps and
    /// this host's wall clock disagree, whole milliseconds (timing.v1 §2.6).
    /// Without it every sample's lifespan is unobservable (`no_bound`):
    /// never the HLC's delta, nor any number of this tool's own.
    #[arg(long, value_name = "MS")]
    pub(crate) clock_bound: Option<u64>,
    /// The deployment's link lease, seconds: with --wait-before-close, the
    /// longest this reader may stall before it counts a loss (spec §2.7,
    /// 0.27), which leaves no miss and no period not kept the owner's.
    /// Default: --face-policy's, else --binding's, else zenoh 1.10.1's 10 s.
    #[arg(long, value_name = "SECS")]
    pub(crate) lease: Option<f64>,
    /// The routers' wait_before_close, seconds (spec §2.7, 0.27): this
    /// reader may stall no longer than it, nor than --lease less one of the
    /// routers' keep-alive intervals. Default: --face-policy's, else
    /// --binding's, else zenoh 1.10.1's 5 s.
    #[arg(long, value_name = "SECS")]
    pub(crate) wait_before_close: Option<f64>,
    /// The routers' face policy (TOML, `link.v2` §2.1): its `[transport]`
    /// is what they run, so its lease and wait_before_close are the
    /// defaults of --lease and --wait-before-close, and its keep_alive the
    /// stall bound's (#1011). A `link.v1` policy states no transport and
    /// is refused, exit 2.
    #[arg(long = "face-policy", value_name = "FILE")]
    pub(crate) face_policy: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) binding: BindingArgs,
    /// The one owner the selector names sits across a constrained face
    /// (spec §8.5), where presence and descriptors do not cross: the
    /// deployment's word that it implements the contracts --contracts
    /// holds. The deadline and the period are unobservable (timing.v1
    /// §2.8): no owner is seen present, and the face's rate is not the
    /// owner's.
    #[arg(long)]
    pub(crate) across_face: bool,
    /// Across a face, an owner instance's session zid as its descriptor
    /// would state it as `meta.zid`: the deployment's word, since no
    /// descriptor crosses (timing.v1 §2.8, text 0.3). Repeatable. Without
    /// one, every sample's lifespan across the face is unobservable
    /// (`unattributed`).
    #[arg(long, value_name = "ZID", requires = "across_face")]
    pub(crate) owner_zid: Vec<String>,
    /// Across a face, seconds to wait after the subscriptions before the
    /// window starts: a margin for them to cross, never proof.
    #[arg(long, value_name = "SECS",
          default_value_t = zenkey_fleet::TELEMETRY_DEFAULT_SETTLE.as_secs_f64())]
    pub(crate) settle: f64,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// An alarm's severity (alarms.v1 §2.4), as a flag spells it.
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum SeverityArg {
    Info,
    Warning,
    Critical,
}

impl SeverityArg {
    pub(crate) fn severity(self) -> zenkey_model::alarms::Severity {
        match self {
            SeverityArg::Info => zenkey_model::alarms::Severity::Info,
            SeverityArg::Warning => zenkey_model::alarms::Severity::Warning,
            SeverityArg::Critical => zenkey_model::alarms::Severity::Critical,
        }
    }
}

/// `alarms --across-face`: whether the face grants this reader a GET of the
/// alarms.
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum FaceGrant {
    /// The face grants this reader a GET of the alarms (link.v1 §2.9).
    Granted,
    /// It does not: every question is unobservable across it.
    Denied,
}

/// `health --iface`: the major across a face (health.v2 §2.10).
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum HealthIface {
    /// Protobuf records with free text.
    #[value(name = "health.v1")]
    V1,
    /// Packed records, their words numbers into tables.
    #[value(name = "health.v2")]
    V2,
}

/// `health --across-face`: whether the face lets a status cross.
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum FaceStatus {
    /// The face lets `state/status` cross: its puts are the service's
    /// liveness and its health.
    Crosses,
    /// The face does not: health is unobservable across it.
    Denied,
}

/// The `check schema` verb's flags (zk2's since #612, FJ8b) — one struct the
/// dispatcher hands over whole, destructured in the verb rather than in
/// `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct CheckSchemaArgs {
    /// `<name>.v<major>`, optionally `@<fingerprint>` (or a prefix of one):
    /// the revision whose type the payload is checked against.
    #[arg(value_name = "IFACE[@FP]", value_parser = revision_arg,
          add = ArgValueCandidates::new(completion::ifaces))]
    pub(crate) target: RevisionSpec,
    /// The resource: its template, or `<kind token>/<template>`.
    pub(crate) resource: String,
    /// Which of the resource's types: a sample's `type` or `attachment`, an
    /// operation's `request`, `response`, `error` or `summary`.
    #[arg(long, value_enum, default_value = "type")]
    pub(crate) member: MemberArg,
    /// Payload: inline text, `@file`, or `-` for stdin.
    #[arg(long, value_name = "TEXT|@FILE|-")]
    pub(crate) from: Source,
    /// The payload's encoding (`application/json`, `application/cbor`,
    /// `application/protobuf`). Default: the contract's.
    #[arg(long, value_name = "ENCODING")]
    pub(crate) encoding: Option<String>,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `check schema --member`: which of a resource's types (spec §7.1).
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum MemberArg {
    Type,
    Attachment,
    Request,
    Response,
    Error,
    Summary,
}

impl From<MemberArg> for zenkey_fleet::Member {
    fn from(m: MemberArg) -> zenkey_fleet::Member {
        match m {
            MemberArg::Type => zenkey_fleet::Member::Type,
            MemberArg::Attachment => zenkey_fleet::Member::Attachment,
            MemberArg::Request => zenkey_fleet::Member::Request,
            MemberArg::Response => zenkey_fleet::Member::Response,
            MemberArg::Error => zenkey_fleet::Member::Error,
            MemberArg::Summary => zenkey_fleet::Member::Summary,
        }
    }
}

/// `zenctl hostid`'s flags (#719).
#[derive(clap::Args)]
pub(crate) struct HostidArgs {
    /// Derive from this machine id (32 hex digits) instead of reading the
    /// host's.
    #[arg(long, value_name = "HEX")]
    pub(crate) machine_id: Option<String>,
    /// Add the v1 origin the same id had under this v1 salt, such as
    /// `tcgui-host-id-v1`. Repeatable.
    #[arg(long, value_name = "SALT")]
    pub(crate) v1_salt: Vec<String>,
    /// Read the inputs under this directory instead of `/`, its links
    /// resolved in it (hostid.v1 §2.4): the seam the tests use.
    #[arg(long, value_name = "DIR", hide = true)]
    pub(crate) root: Option<std::path::PathBuf>,
    #[command(flatten)]
    pub(crate) out: OutputArgs,
}

/// The `key includes` verb's flags — one struct the dispatcher hands over whole,
/// destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct KeyIncludesArgs {
    pub(crate) a: String,
    pub(crate) b: String,
    #[command(flatten)]
    pub(crate) out: OutputArgs,
}

/// The `key intersects` verb's flags — one struct the dispatcher hands over whole,
/// destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct KeyIntersectsArgs {
    pub(crate) a: String,
    pub(crate) b: String,
    #[command(flatten)]
    pub(crate) out: OutputArgs,
}

/// The `bench call` verb's flags (#612, FJ8a) — one struct the dispatcher
/// hands over whole, destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct BenchCallArgs {
    /// The service, `<system>/<service>`. A `*` in either position fans
    /// each call out over every service it selects.
    #[arg(value_name = "SYSTEM/SERVICE", add = ArgValueCandidates::new(completion::services))]
    pub(crate) address: String,
    /// `<name>.v<major>`, optionally `@<fingerprint>` (or a prefix of one).
    #[arg(value_name = "IFACE[@FP]", value_parser = revision_arg,
          add = ArgValueCandidates::new(completion::ifaces))]
    pub(crate) target: RevisionSpec,
    /// The operation: its template, or `@op/<template>`.
    pub(crate) operation: String,
    /// The request, as `call` takes it: inline JSON, `@file`, or `-` for
    /// stdin. Omitted: `{}`, or no bytes for a raw type.
    #[arg(value_name = "JSON|@FILE|-")]
    pub(crate) request: Option<Source>,
    /// A template parameter, `NAME=VALUE` with the value unslugged,
    /// repeatable. A parameter not given is a wildcard: a fan-out.
    #[arg(long = "param", value_name = "NAME=VALUE", value_parser = param_arg)]
    pub(crate) params: Vec<(String, String)>,
    /// Calls to issue (default 100).
    //
    // `--calls`, not `--count` (#307): `--count` is a stop bound on a
    // stream everywhere else, and this is the size of the experiment.
    #[arg(long, value_name = "N")]
    pub(crate) calls: Option<usize>,
    /// Calls in flight at once (1 = strictly sequential).
    #[arg(long, default_value_t = 1)]
    pub(crate) concurrency: usize,
    /// Bench an operation not declared `idempotent`: each call is a write,
    /// repeated. A fan-out the operation forbids stays refused (O2).
    #[arg(long = "i-know")]
    pub(crate) i_know: bool,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The `admin graph` verb's flags — one struct the dispatcher hands over whole,
/// destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct AdminGraphArgs {
    /// Emit Graphviz instead of the table (pipe to `dot -Tsvg`).
    ///
    /// A foreign schema, so `--format` has no say over it: passing both is
    /// a usage error, not a silent preference.
    // #243, and see `refuse_foreign_format` for why not `conflicts_with`.
    #[arg(long)]
    pub(crate) dot: bool,
    /// Trust every answer from the routers' admin space. Without it, a
    /// router's session list attaches an instance only when its answer is
    /// verifiably the router's own, outward from the routers this session is
    /// connected to (spec §4.2, 0.12–0.13). Pass it only when the
    /// deployment's grants deny `@/**` queryables to every principal (§11.1).
    #[arg(long)]
    pub(crate) trust_admin_space: bool,
    /// An instance's compact descriptor (core §3.3) is read through
    /// --catalog, so its `meta.zid` joins it onto its router.
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The `acl gen` verb's flags — one struct the dispatcher hands over whole,
/// destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
#[command(group(clap::ArgGroup::new("compared").args(["against", "into"])))]
pub(crate) struct AclGenArgs {
    /// The enrollment file (TOML): principals, the services, archives and
    /// tools they run, their bindings and calls. See `zenctl acl gen --help`
    /// for the shape.
    #[arg(long, value_name = "FILE")]
    pub(crate) enrollment: PathBuf,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    /// The router's default_permission (spec §11.2): `deny`, where grants are
    /// allow rules (RECOMMENDED), or `allow`, where zenoh evaluates no allow
    /// rule and each grant compiles into denies of its complement.
    #[arg(long, visible_alias = "posture", value_enum, value_name = "PERMISSION",
          default_value_t = DefaultPermission::Deny)]
    pub(crate) default_permission: DefaultPermission,
    /// Emit the router config fragment on stdout: the `access_control` block,
    /// a comment per rule naming its grant and its fact, and for a south
    /// region the `gateway` block. A foreign schema, zenoh's, so `--format`
    /// has no say over it.
    // #243, and see `refuse_foreign_format` for why not `conflicts_with`.
    #[arg(long, conflicts_with_all = ["check", "explain"])]
    pub(crate) json5: bool,
    /// Compare the plan against a router config file (`--against`): missing,
    /// extra and changed rules, subjects and policies, an identity the
    /// enrollment does not know, a south region not placed. Exit 0
    /// identical / 1 findings / 2 not asked.
    ///
    /// A file, not the bus: access control is enforced per hop and the
    /// running configuration is not observable (spec §11.3).
    ///
    /// With --into in its place: what --into would change in the file, as a
    /// unified diff that quotes the file's lines. Exit 0 nothing / 1 a
    /// change / 2 not asked. Nothing is written.
    #[arg(long, requires = "compared", conflicts_with = "explain")]
    pub(crate) check: bool,
    /// With --check: the router's JSON5 config file, read through zenoh's
    /// own loader so what is compared is what zenohd would run; as data
    /// under a --face-policy whose binding is not stock zenoh, and where a
    /// rule of the file states keep_last (#1044, #1332).
    #[arg(long, value_name = "FILE", requires = "check")]
    pub(crate) against: Option<PathBuf>,
    /// Write the plan into the router's own config file (JSON5), and keep
    /// everything else in it. What the plan owns whole (`access_control`,
    /// `downsampling`, and the `gateway` and `region_name` it plans) goes
    /// between two comment lines, `// zenctl acl gen: begin` and
    /// `// zenctl acl gen: end`, which the next run writes over. A
    /// `link.v2` policy's transport is set key by key where the file has it,
    /// so that its `transport` keeps its authentication and its TLS
    /// (link.v2 §2.18). Run twice, it changes nothing the second time.
    ///
    /// Without the two lines, it replaces the members of those names. What
    /// it takes out that the plan does not hold is named. The file is read
    /// again before it is written, as --check --against reads it, and left
    /// as it was where that finds a difference, or where a principal is
    /// refused.
    #[arg(long, value_name = "FILE", conflicts_with_all = ["json5", "against", "explain"])]
    pub(crate) into: Option<PathBuf>,
    /// Does PRINCIPAL (a subject id, user or CN) hold MESSAGE on KEY (the
    /// wire key, namespace included), via which rules, in which direction?
    /// Inclusion by zenoh-keyexpr. Exit 0.
    #[arg(long, num_args = 3, value_names = ["PRINCIPAL", "KEY", "MESSAGE"])]
    pub(crate) explain: Option<Vec<String>>,
    /// Guard the router's constrained faces too: its face policy (TOML,
    /// `link.v1` §2.1). Each face's denies (`@zk`, `@adv`, the admin space,
    /// and every push its exposure does not let cross) go into its far
    /// principal's policy, which loses its presence, history, admin-space
    /// and contract grants; its crossing streams get one downsampling rule
    /// per key; a south region gets `gateway.south` and the declarations of
    /// every queryable it may query. Router to router is refused. A
    /// `link.v2` policy adds the router's `transport` and `routing` blocks,
    /// and its timestamping off (link.v2 §2.18). Given one --catalog, the far side's, a `link.v2`
    /// plan refuses a crossing revision it does not list (link.v2 §2.18). A face the near
    /// router opens (`opens = "near"`) to a far principal bound by a user name is refused:
    /// zenoh's usrpwd binds a user name to the end that opens a link alone (link.v2 §2.5).
    #[arg(long, value_name = "FILE")]
    pub(crate) face_policy: Option<PathBuf>,
    /// Emit the far end's `transport` and `routing` blocks on stdout, and
    /// its timestamping off, for the far router's config or the gateway
    /// client's session config, so that both ends run one lease and
    /// keep_alive (link.v2 §2.16, §2.18). Where the enrollment binds the
    /// far principal by a user name, the block names it as the usrpwd user
    /// the far end opens the face with, beside placeholders for its
    /// password and the far end's dictionary (link.v2 §2.5).
    /// Needs a `link.v2` --face-policy. A foreign schema, zenoh's.
    #[arg(long, requires = "face_policy", conflicts_with_all = ["json5", "check", "explain", "into"])]
    pub(crate) far_config: bool,
    /// Replaced by --face-policy (#769): refused by name, exit 2.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "")]
    pub(crate) face: Option<String>,
    /// Replaced by --face-policy's `attach` (#769): refused by name.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "")]
    pub(crate) attach: Option<String>,
    /// Replaced by --face-policy's `far` (#769): refused by name.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "")]
    pub(crate) far: Option<String>,
    /// Replaced by --face-policy's `region` (#769): refused by name.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "")]
    pub(crate) region: Option<String>,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// `--default-permission`: the router's posture (spec §11.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum DefaultPermission {
    Deny,
    Allow,
}

/// The `check face` verb's flags (`link.v1` §2.15; #769, LB) — one struct
/// the dispatcher hands over whole, destructured in the verb (#354).
#[derive(clap::Args)]
pub(crate) struct CheckFaceArgs {
    /// The router's JSON5 config file, read through zenoh's own loader: its
    /// `access_control`, `downsampling` and `gateway` blocks. Under a
    /// binding whose zenoh is not stock (`link.v2` §2.4), and where a rule
    /// states `keep_last`, read as data in zenoh's shapes.
    #[arg(value_name = "ROUTER-CONFIG")]
    pub(crate) router: PathBuf,
    /// The router's face policy (TOML, `link.v1` §2.1).
    #[arg(long, value_name = "FILE")]
    pub(crate) face_policy: PathBuf,
    /// The enrollment `acl gen` reads: the listed services' interfaces, and
    /// the plan the block is compared with.
    #[arg(long, value_name = "FILE")]
    pub(crate) enrollment: PathBuf,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    /// The posture the plan is compiled under (spec §11.2), as `acl gen`'s.
    #[arg(long, visible_alias = "posture", value_enum, value_name = "PERMISSION",
          default_value_t = DefaultPermission::Deny)]
    pub(crate) default_permission: DefaultPermission,
    /// A listed owner's tombstone window as the deployment configures it,
    /// ADDRESS=SECS, repeatable (`link.v1` §2.11). With one, every listed
    /// owner of state is checked against each face's outage, a window not
    /// given being the core's 60 s; with none, windows are not asked.
    #[arg(long, value_name = "ADDRESS=SECS")]
    pub(crate) window: Vec<String>,
    /// The far end's config file, the far router's or the gateway client's,
    /// read as the router's is: its lease and keep_alive against the
    /// router's (`link.v2` §2.19, `peer_differs`). Needs a link.v2 policy.
    #[arg(long, value_name = "FAR-CONFIG")]
    pub(crate) peer_config: Option<PathBuf>,
    // `--catalog`, the deployment catalog the far side holds, is
    // `ContractArgs`'s (#980 C1c): its id against the policy's `catalog`
    // (`link.v2` §2.19, `catalog_mismatch`), one at most.
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}

/// The `storage list` verb's flags — one struct the dispatcher hands over whole,
/// destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
pub(crate) struct StorageListArgs {
    /// Re-render on change.
    #[arg(long)]
    pub(crate) watch: bool,
    /// With --watch: seconds between re-renders.
    #[arg(long, value_name = "SECS", default_value_t = 2.0, requires = "watch")]
    pub(crate) every: f64,
    #[command(flatten)]
    pub(crate) session: SessionArgs,
}

/// The `storage gen` verb's flags (#393, #704) — one struct the dispatcher
/// hands over whole, destructured in the verb rather than in `run()` (#354).
#[derive(clap::Args)]
#[command(group(clap::ArgGroup::new("input").required(true).multiple(true)
    .args(["enrollment", "deployment"])))]
pub(crate) struct StorageGenArgs {
    /// The enrollment (TOML) `acl gen` reads: the services and the
    /// interfaces they implement, whose contracts' event resources become
    /// union storages (spec §2.6). Needs --contracts.
    #[arg(long, value_name = "FILE")]
    pub(crate) enrollment: Option<PathBuf>,
    /// The deployment file (TOML) — see the long help for its shape.
    #[arg(long, value_name = "FILE")]
    pub(crate) deployment: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) contracts: ContractArgs,
    /// Emit the zenohd `plugins.storage_manager` block (JSON5, with every
    /// derivation and warning as a comment beside the storage it concerns)
    /// instead of the plan report.
    ///
    /// A foreign schema, so `--format` has no say over it: passing both is
    /// a usage error, not a silent preference.
    // #243, and see `refuse_foreign_format` for why not `conflicts_with`.
    #[arg(long, conflicts_with_all = ["check", "explain"])]
    pub(crate) json5: bool,
    /// Compare the plan against what a router runs: missing, extra, a
    /// differing key_expr / strip_prefix / volume, a gc.lifespan below the
    /// plan's, and any storage on owners' state (S4). Against a router config
    /// file with --against; otherwise the storages a live router's admin
    /// space reports. Exit 0 = as planned, 1 = a difference, 2 = no verdict
    /// (an admin space that answered nothing, a file zenoh refuses, or a
    /// question that could not be put).
    #[arg(long, conflicts_with = "explain")]
    pub(crate) check: bool,
    /// With --check: the router's JSON5 config file, read through zenoh's
    /// own loader, so what is compared is what zenohd would run. Opens no
    /// session.
    #[arg(long, value_name = "FILE", requires = "check")]
    pub(crate) against: Option<PathBuf>,
    /// Which planned storage(s) would take this key, and why — pure over the
    /// plan, exit 0.
    #[arg(long, value_name = "KEY")]
    pub(crate) explain: Option<String>,
    #[command(flatten)]
    pub(crate) ns: NamespaceArgs,
}
