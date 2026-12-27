//! `link.v1`: what crosses a constrained face
//! (`spec/profiles/link/v1.md`, #769), and `link.v2`: the transport it runs
//! (`spec/profiles/link/v2.md`, #988 L1).
//!
//! The profile's session-free half: the exposure a contract gives a
//! resource (§2.2), the face policy a deployment writes and its lints
//! (§2.1), the plan a generator derives from both (§2.3–§2.12), every
//! revision of an interface read together, how a generator keeps every
//! other principal's subject off a face (§2.4), and the checks of a
//! router's block (§2.15), whether its access control is enabled among
//! them (0.7, F-124). A far principal two faces name carries both plans'
//! denies on each, which the linter warns of (§2.1, §2.4, 0.7, F-125).
//!
//! ```text
//! exposure(kind, annotations)       ─▶ host │ link │ invalid │ ignored
//! crossing(token, templated, …)     ─▶ downsampled │ whole │ denied │ none, + reason
//! parse(face policy TOML)           ─▶ the policy, or the findings that refuse it
//! plan(policy, deployment)          ─▶ per face: denies, downsampling, attachment,
//!                                      window floors, liveness evidence, warnings
//! narrowed(policy, is_far)          ─▶ the link protocols a principal's subject keeps
//! check_windows / check_block /
//!   check_subjects /
//!   check_narrowing                 ─▶ findings
//! ```
//!
//! There is no session here and no router: a generator writes the plan
//! into a router's configuration (`zenkey-fleet`'s `acl gen`), and a tool
//! reads a block somebody says the router runs. The deployment's services
//! and the contracts come in as values.
//!
//! **`link.v2`** (#988 L1) is read by the same [`parse`]: a policy whose
//! `profile` is `"link.v2"` adds the router's [`Transport`] (v2 §2.16), the
//! [`Binding`] it runs, which names its link protocols (v2 §2.4) and its
//! defaults (v2 §2.19), the catalog's id, and per face the loss, the ARQ
//! and the reply timeout (v2 §2.1); one without `profile` is a `link.v1`
//! policy, read as it was. A v2 face's `batch_bytes` and `lease_ms` are
//! its `[transport]`'s, so the plan and §2.10 read both profiles alike.
//!
//! **link.v2's contract side** (#988 L3, v2 0.3): a contract that lists
//! `link.v2` types every resource it exposes as packed ([`contract_findings`],
//! `packed_required`, v2 §2.17); a face's `frames` lists the frame resources
//! that cross it, each at its cadence, and its `horizon_s` is the shortest
//! horizon it affords (v2 §2.1, §2.7, §2.12); and under a link.v2 policy the
//! plan denies a timed stream rather than downsample it (v2 §2.8), refuses a
//! crossing revision the deployment's catalog lacks (v2 §2.18), and weighs
//! what crosses against the face (`not_packed`, `frame_unlisted`,
//! `horizon_under_face`, `block_over_batch`, `keep_alive_not_suppressed`,
//! `timed_downsampled`).
//!
//! **What fits one batch** (#1136, link.v1 0.22, v2 0.30): `frame_over_batch`
//! and `block_over_batch` weigh a put's payload with its [`allowance`], what
//! zenoh 1.10.1 writes beside it: the put's header and the payload's length,
//! the push's and the frame's QoS extensions where the resource's QoS
//! ([`PutQos`]) has them, the frame's header at the sequence width's widest
//! ([`Sequence::max_bytes`], 32 bits under a link.v1 policy), and the
//! batch's 2-byte length on a link that may be streamed. Measured at the
//! bound on zenoh-modem's RF face.
//!
//! **A device face** (#982 H1, v2 0.7): `attach = "device"` with `devices`,
//! the owners on a first hop by address (v2 §2.1, §2.5). Each device is a
//! listed owner on every face ([`FacePolicy::owners`]), but for
//! downsampling on its own face (v2 §2.8); the plan refuses one that
//! implements `archive.v1` or a governed interface (`presence_required`),
//! warns of its `epoch` templates (`epoch_on_device`), and carves `zk` into
//! three denies, so that an instance key crosses on core §11.2's Own row's
//! pairs alone ([`OWN_PAIRS`], v2 §2.6); [`check_block`] reads that carve
//! on a device face (v2 §2.15).
//!
//! ```text
//! crossing_v2(token, shape, …)      ─▶ link.v2's reading of one resource
//! contract_findings(contract)       ─▶ packed_required, per exposed resource
//! lint_contract(contract)           ─▶ the same, as a linter's errors
//! ```
//!
//! ```text
//! Transport::value(key)             ─▶ the value a generator writes at zenoh's key
//! StatedTransport::read(config)     ─▶ the keys a router's configuration states
//! check_transport(policy, router,
//!                 peer)             ─▶ transport_differs, wait_under_lease, peer_differs,
//!                                      face_timestamping
//! check_catalog(policy, held)       ─▶ catalog_mismatch
//! ```

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Serialize;
use serde_json::Value;
use zenoh_keyexpr::keyexpr;

use crate::authoring::Kind;
use crate::chunk::is_plain_chunk;
use crate::contract::{Contract, Resource};
use crate::freshness::{self, Horizon};
use crate::grammar::KindToken;
use crate::template::{Segment, Template};

mod idle;
pub use idle::{Idle, Load, Source, Traffic};

/// The profile's id, as a contract lists it in `uses`.
pub const PROFILE: &str = "link.v1";

/// `archive.v1`'s interface id: a device implementing it is
/// `presence_required` (v2 §2.5).
const ARCHIVE: &str = "archive.v1";

/// The profile's name, as an annotation key's prefix carries it.
pub const NAME: &str = "link";

/// The one annotation key (§4).
pub const EXPOSURE: &str = "link.exposure";

/// The published vocabulary (§4): the keys under `link.`, which W105 reads
/// in place of core Appendix D's interim row (core 0.29).
pub const VOCABULARY: &[&str] = &["exposure"];

/// `link.v2`'s id, as a face policy's `profile` names it (v2 §2.1), and as
/// a contract lists it in `uses` (v2 §2.17).
pub const PROFILE_V2: &str = "link.v2";

/// Whether a contract lists `link.v2` in `uses`: it then types every
/// resource it exposes as packed (v2 §2.17).
#[must_use]
pub fn uses_v2(c: &Contract) -> bool {
    c.uses.iter().any(|u| u.to_string() == PROFILE_V2)
}

/// The bytes of the envelope a packed record or a frame travels in, with a
/// 32-bit run (core §7.5): CH, the run and the seq.
pub const ENVELOPE_BYTES: u64 = 8;

/// zenoh's transport lease, `transport.link.tx.lease`, when a face policy
/// gives none (§2.1).
pub const DEFAULT_LEASE_MS: u64 = 10_000;

/// The core's tombstone window when a deployment configures none (core S3).
pub const DEFAULT_WINDOW_S: u64 = 60;

/// Stock zenoh's link protocol names (`InterceptorLink`, kebab-case), the
/// values `select.link_protocols` takes (§2.1): 1.10.1's nine, and 1.10.2's,
/// the same (`zenoh-config`'s `lib.rs`, line 317 in 1.10.1 and 320 in
/// 1.10.2); `zm-1.10.2-r1` adds `unixsock-dgram` after `unixsock-stream`,
/// and `zm-1.10.2-r3` is back to these nine, as `zm-1.10.2-r10` is (v2 §2.4).
const STOCK_PROTOCOLS: &[&str] = &[
    "tcp",
    "udp",
    "tls",
    "quic",
    "serial",
    "unixpipe",
    "unixsock-stream",
    "vsock",
    "ws",
];

/// The fork's `InterceptorLink` (`commons/zenoh-config/src/lib.rs` at
/// `zm-1.10.2-r1`, lines 320–331), in its order.
const ZM_1_10_2_R1_PROTOCOLS: &[&str] = &[
    "tcp",
    "udp",
    "tls",
    "quic",
    "serial",
    "unixpipe",
    "unixsock-stream",
    "unixsock-dgram",
    "vsock",
    "ws",
];

/// The nine access-control messages, in the order a plan lists them (§0).
pub const MESSAGES: [&str; 9] = [
    "put",
    "delete",
    "declare_subscriber",
    "query",
    "declare_queryable",
    "reply",
    "liveliness_token",
    "declare_liveliness_subscriber",
    "liveliness_query",
];

/// The push messages, which an exposure deny names (§0, §2.7).
pub const PUSH_MESSAGES: [&str; 3] = ["put", "delete", "declare_subscriber"];

/// Both flows, in the order a plan lists them (§0).
pub const FLOWS: [&str; 2] = ["egress", "ingress"];

/// The `@zk` deny's key expression, base-relative (§2.6).
pub const ZK_DENY: &str = "zk2/**/@zk/**";

/// link.v2's `@zk` deny on every face but a device face, base-relative
/// (v2 §2.6, 0.39, #1193): the widest spelling, which includes a query on
/// `**/@zk/**` that [`ZK_DENY`] does not, and which would otherwise cross
/// the face and be refused only in its replies.
pub const ZK_DENY_V2: &str = "**/@zk/**";

/// link.v1's `@adv` deny, base-relative (§2.6).
pub const ADV_DENY: &str = "zk2/**/@adv/**";

/// link.v2's `@adv` deny on every face, base-relative (v2 §2.6, 0.43,
/// #1268): the widest spelling, as [`ZK_DENY_V2`] is. It includes a query on
/// `**/@adv/**` that [`ADV_DENY`] does not, and every other application's
/// `@adv` keys with it.
pub const ADV_DENY_V2: &str = "**/@adv/**";

/// The deny of a link.v2 face's own local keys (v2 §2.24): its id, which a
/// reader tells it by, since its key expressions are never namespaced.
pub const LOCAL: &str = "local";

/// The admin space's deny, never namespaced (§2.6).
pub const ADMIN_DENY: &str = "@/**";

/// The kind tokens whose pushes a plan denies, in its order (§2.7).
pub const PUSH_TOKENS: [KindToken; 5] = [
    KindToken::Stream,
    KindToken::ExplicitStream,
    KindToken::State,
    KindToken::ExplicitState,
    KindToken::Events,
];

const MAX_U32: u64 = u32::MAX as u64;
const MAX_BATCH: u64 = 65_535;
const MAX_REGION: usize = 32;
/// `keep_alive`'s bound (v2 §2.1): it keeps `keep_alive_flaps`'s exact
/// arithmetic small, and no medium runs more.
const MAX_KEEP_ALIVE: u64 = 255;
const MAX_LOSS_PPM: u64 = 1_000_000;

// ── link.v2: the profile, the binding, the transport (v2 §2.1, §2.4, §2.16) ─

/// Which text a face policy is read by (v2 §2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Profile {
    /// No `profile`: `link.v1`, read as its §2.1 says.
    #[default]
    V1,
    /// `profile = "link.v2"`.
    V2,
}

impl Profile {
    /// The profile's id.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V1 => PROFILE,
            Self::V2 => PROFILE_V2,
        }
    }
}

/// The prefix of a release of the fork on zenoh 1.10.2, `zm-1.10.2-r<n>`
/// (v2 §2.4).
const FORK_RELEASE: &str = "zm-1.10.2-r";

/// The releases of the fork on zenoh 1.10.2 that v2 §2.4 lists, each with
/// the binding it reads as, in order. A release between two reads as the
/// one before it, and one past the last as the last.
const FORK_RELEASES: [(u32, Binding); 3] = [
    (1, Binding::Zm1_10_2R1),
    (3, Binding::Zm1_10_2R3),
    (10, Binding::Zm1_10_2R10),
];

/// The zenoh a near router runs (v2 §2.4): it names the router's link
/// protocols, and the defaults a configuration that omits a transport key
/// runs with (v2 §2.19). A `link.v1` policy reads as `zenoh-1.10.1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Binding {
    /// Stock zenoh 1.10.1.
    #[default]
    Zenoh1_10_1,
    /// Stock zenoh 1.10.2 (#1165): 1.10.1's link protocols and defaults.
    Zenoh1_10_2,
    /// `zm-1.10.2-r1`, the fork zenoh-modem built on, and `zm-1.10.2-r2`,
    /// which changed none of what a plan reads (v2 §2.4).
    Zm1_10_2R1,
    /// `zm-1.10.2-r3` (#1219), which dropped the fork's `unixsock-dgram`
    /// link and its own `wait_before_close` default: stock 1.10.2's link
    /// protocols and defaults. `zm-1.10.2-r4` to `zm-1.10.2-r9` read as it.
    Zm1_10_2R3,
    /// `zm-1.10.2-r10` (#1332): `r3`'s link protocols and defaults, and a
    /// downsampling rule that keeps the last value ([`Binding::keeps_last`]).
    /// Each later release of the fork on zenoh 1.10.2 reads as it until v2
    /// §2.4 lists one that differs.
    Zm1_10_2R10,
}

impl Binding {
    /// Every binding, in the order v2 §2.4 lists them.
    pub const ALL: [Binding; 5] = [
        Binding::Zenoh1_10_1,
        Binding::Zenoh1_10_2,
        Binding::Zm1_10_2R1,
        Binding::Zm1_10_2R3,
        Binding::Zm1_10_2R10,
    ];

    /// Every binding's name, in [`Binding::ALL`]'s order: the one list a
    /// refusal offers ([`UnknownBinding`], and `Deserialize`'s).
    pub const NAMES: [&'static str; Binding::ALL.len()] = {
        let mut names = [""; Binding::ALL.len()];
        let mut i = 0;
        while i < names.len() {
            names[i] = Binding::ALL[i].as_str();
            i += 1;
        }
        names
    };

    /// Its name in a policy.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Zenoh1_10_1 => "zenoh-1.10.1",
            Self::Zenoh1_10_2 => "zenoh-1.10.2",
            Self::Zm1_10_2R1 => "zm-1.10.2-r1",
            Self::Zm1_10_2R3 => "zm-1.10.2-r3",
            Self::Zm1_10_2R10 => "zm-1.10.2-r10",
        }
    }

    /// The binding a policy's `binding` names, if any: a binding's name, or
    /// `zm-1.10.2-r<n>`, `n` a decimal from 1 with no leading zero, a
    /// release of the fork, which names the binding of the last release at
    /// or before it that v2 §2.4 lists: `r2` reads as `r1`, `r4` to `r9` as
    /// `r3`, `r11` and later as `r10`.
    #[must_use]
    pub fn parse(s: &str) -> Option<Binding> {
        Self::ALL.into_iter().find(|b| b.as_str() == s).or_else(|| {
            let n = s.strip_prefix(FORK_RELEASE)?;
            if n.is_empty() || n.starts_with('0') || !n.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            // A number too long to hold is past every release listed.
            let n = n.parse::<u32>().unwrap_or(u32::MAX);
            FORK_RELEASES
                .into_iter()
                .rev()
                .find(|(from, _)| *from <= n)
                .map(|(_, binding)| binding)
        })
    }

    /// The closed list of link protocols `select.link_protocols` takes and
    /// §2.4's narrowing reads, in its order (v2 §2.4).
    #[must_use]
    pub fn protocols(self) -> &'static [&'static str] {
        match self {
            Self::Zenoh1_10_1 | Self::Zenoh1_10_2 | Self::Zm1_10_2R3 | Self::Zm1_10_2R10 => {
                STOCK_PROTOCOLS
            }
            Self::Zm1_10_2R1 => ZM_1_10_2_R1_PROTOCOLS,
        }
    }

    /// What a router of this binding runs for a transport key its
    /// configuration omits (v2 §2.19; `zenoh-config`'s `defaults.rs`, the
    /// same in 1.10.1 and 1.10.2): the fork's `wait_before_close` was its
    /// lease, 10 s, its own change, in `r1` and `r2`, where stock zenoh's
    /// is 5 s, and `r3`'s again, and `r10`'s.
    #[must_use]
    pub fn defaults(self) -> Transport {
        Transport {
            lease_ms: 10_000,
            keep_alive: 4,
            wait_before_close_ms: match self {
                Self::Zenoh1_10_1 | Self::Zenoh1_10_2 | Self::Zm1_10_2R3 | Self::Zm1_10_2R10 => {
                    5_000
                }
                Self::Zm1_10_2R1 => 10_000,
            },
            sequence: Sequence::Bit32,
            batch_bytes: MAX_BATCH,
            open_timeout_ms: DEFAULT_TIMEOUT_MS,
            accept_timeout_ms: DEFAULT_TIMEOUT_MS,
            interests_timeout_ms: DEFAULT_TIMEOUT_MS,
        }
    }

    /// Whether a downsampling rule of a router of this binding may state
    /// `keep_last` (v2 §2.4, §2.24): it then sends the newest put it held
    /// back when its interval ends. Any other zenoh refuses a configuration
    /// that names the field. A `match` of every binding, so that a release
    /// listed later has to say.
    #[must_use]
    pub const fn keeps_last(self) -> bool {
        match self {
            Self::Zenoh1_10_1 | Self::Zenoh1_10_2 | Self::Zm1_10_2R1 | Self::Zm1_10_2R3 => false,
            Self::Zm1_10_2R10 => true,
        }
    }
}

impl fmt::Display for Binding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Binding {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

/// A name that is no binding (v2 §2.4): what [`Binding`]'s `FromStr`
/// refuses, said with the names it could have been.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownBinding(pub String);

impl fmt::Display for UnknownBinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "not a binding; one of: {}, or {FORK_RELEASE}<n> for another release of the fork",
            Binding::NAMES.join(", ")
        )
    }
}

impl std::error::Error for UnknownBinding {}

/// A binding by its name in a policy, for a tool's flag (`--binding`): any
/// other string is refused with the names it could have been.
impl std::str::FromStr for Binding {
    type Err = UnknownBinding;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Binding::parse(s).ok_or_else(|| UnknownBinding(s.to_owned()))
    }
}

/// A binding by its name in a policy, for a tool's own configuration (a
/// policy's `binding` is read by [`parse`], with its findings): any other
/// string is refused with the names it could have been.
impl<'de> serde::Deserialize<'de> for Binding {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let name = String::deserialize(d)?;
        Binding::parse(&name)
            .ok_or_else(|| serde::de::Error::unknown_variant(&name, &Binding::NAMES))
    }
}

/// zenoh 1.10.1's `open_timeout`, `accept_timeout` and interests timeout,
/// in ms: an optional `[transport]` key's default (v2 §2.1).
pub const DEFAULT_TIMEOUT_MS: u64 = 10_000;

/// The frame sequence number's resolution (v2 §2.16), as zenoh's `Bits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sequence {
    Bit8,
    Bit16,
    Bit32,
    Bit64,
}

impl Sequence {
    /// Every resolution.
    pub const ALL: [Sequence; 4] = [
        Sequence::Bit8,
        Sequence::Bit16,
        Sequence::Bit32,
        Sequence::Bit64,
    ];

    /// zenoh's spelling, `"16bit"`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bit8 => "8bit",
            Self::Bit16 => "16bit",
            Self::Bit32 => "32bit",
            Self::Bit64 => "64bit",
        }
    }

    /// The resolution a spelling names, if any.
    #[must_use]
    pub fn parse(s: &str) -> Option<Sequence> {
        Self::ALL.into_iter().find(|q| q.as_str() == s)
    }

    /// The window (v2 §2.16): a frame half the mask or more past the last
    /// one received is dropped as old. zenoh 1.10.1 masks a frame's sequence
    /// number to 7, 14, 28 and 32 bits (`common/seq_num.rs`, its
    /// `TransportSn` being 32 bits), so the window is 64, 8,192, 2^27 and
    /// 2^31 frames.
    #[must_use]
    pub fn window(self) -> u64 {
        match self {
            Self::Bit8 => 1 << 6,
            Self::Bit16 => 1 << 13,
            Self::Bit32 => 1 << 27,
            Self::Bit64 => 1 << 31,
        }
    }

    /// The most bytes a frame's sequence number takes (v2 §2.16, #1136):
    /// masked as [`window`](Self::window) says, and written 7 bits a byte,
    /// 1, 2, 4 and 5. Measured on rf0's face, a `16bit` number ran to
    /// 16,383 and then 0, and a `32bit` one to 268,435,455 and then 0.
    #[must_use]
    pub fn max_bytes(self) -> u64 {
        match self {
            Self::Bit8 => 1,
            Self::Bit16 => 2,
            Self::Bit32 => 4,
            Self::Bit64 => 5,
        }
    }
}

/// The link protocols on which zenoh 1.10.1 writes no batch length, a
/// datagram's: `serial`, `ws` and the fork's `unixsock-dgram` (link.v1
/// §2.8, v2 §2.16, #1136). Every other one may be streamed (`udp` where its
/// endpoint asks for a reliable link), and a streamed link spends 2 bytes of
/// its batch on the length.
pub const UNSTREAMED_PROTOCOLS: [&str; 3] = ["serial", "ws", "unixsock-dgram"];

/// What a put's QoS adds to its batch (link.v1 §2.8, core §2.4): the push's
/// QoS extension unless its priority is `data`, its congestion `drop` and
/// it is not express, and the frame's unless its priority is `data`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PutQos {
    /// Its congestion is `block`.
    pub block: bool,
    /// Its priority is `data`, zenoh's default.
    pub priority_data: bool,
    /// It is express.
    pub express: bool,
}

impl PutQos {
    /// zenoh's defaults: `data`, `drop`, not express. No extension.
    pub const DATA_DROP: PutQos = PutQos {
        block: false,
        priority_data: true,
        express: false,
    };
}

/// The most bytes zenoh 1.10.1 writes in a batch beside a put's payload of
/// `payload` bytes, on a key its far reader declared (link.v1 §2.8, #1136):
/// the put's 3 bytes and the payload's length, 7 bits a byte; the push's
/// and the frame's QoS extensions, 2 bytes each where `qos` has one; the
/// frame's header byte and its sequence number at `sequence`'s widest; and
/// the batch's 2-byte length unless no link of `protocols` is streamed
/// ([`UNSTREAMED_PROTOCOLS`]). Measured at the bound on zenoh-modem's RF
/// face (`docs/zk2/measurements/wire-baseline/`, "The batch's bound").
#[must_use]
pub fn allowance(payload: u64, qos: PutQos, sequence: Sequence, protocols: &[String]) -> u64 {
    let length = match payload {
        0..128 => 1,
        128..16_384 => 2,
        _ => 3,
    };
    let push_qos = if qos.priority_data && !qos.block && !qos.express {
        0
    } else {
        2
    };
    let frame_qos = if qos.priority_data { 0 } else { 2 };
    let batch_length = if protocols
        .iter()
        .all(|p| UNSTREAMED_PROTOCOLS.contains(&p.as_str()))
    {
        0
    } else {
        2
    };
    3 + length + push_qos + 1 + sequence.max_bytes() + frame_qos + batch_length
}

/// Whether a put of `payload` bytes fits one batch of `batch_bytes` with its
/// [`allowance`] (link.v1 §2.8): zenoh fragments one that does not.
#[must_use]
pub fn fits_batch(
    payload: u64,
    batch_bytes: u64,
    qos: PutQos,
    sequence: Sequence,
    protocols: &[String],
) -> bool {
    u128::from(payload) + u128::from(allowance(payload, qos, sequence, protocols))
        <= u128::from(batch_bytes)
}

impl Serialize for Sequence {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

/// A near router's transport, `[transport]` (v2 §2.16): zenoh 1.10.1 reads
/// it once per router, for every link. Every key resolved: an optional
/// one the policy omits is at its default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Transport {
    pub lease_ms: u64,
    pub keep_alive: u64,
    pub wait_before_close_ms: u64,
    pub sequence: Sequence,
    pub batch_bytes: u64,
    pub open_timeout_ms: u64,
    pub accept_timeout_ms: u64,
    pub interests_timeout_ms: u64,
}

impl Transport {
    /// The value a generator writes at `key`'s zenoh key (v2 §2.18), in
    /// zenoh's units: `wait_before_close` in µs, the rest as the policy
    /// states them.
    #[must_use]
    pub fn value(&self, key: TransportKey) -> Value {
        match key {
            TransportKey::Lease => Value::from(self.lease_ms),
            TransportKey::KeepAlive => Value::from(self.keep_alive),
            TransportKey::WaitBeforeClose => Value::from(self.wait_before_close_ms * 1_000),
            TransportKey::Sequence => Value::from(self.sequence.as_str()),
            TransportKey::BatchBytes => Value::from(self.batch_bytes),
            TransportKey::OpenTimeout => Value::from(self.open_timeout_ms),
            TransportKey::AcceptTimeout => Value::from(self.accept_timeout_ms),
            TransportKey::InterestsTimeout => Value::from(self.interests_timeout_ms),
        }
    }

    /// The keep-alive interval, `lease_ms` / `keep_alive`, in whole ms,
    /// rounded down.
    #[must_use]
    pub fn keep_alive_interval_ms(&self) -> u64 {
        self.lease_ms / self.keep_alive.max(1)
    }

    /// The keep-alive interval in words: `"60000 ms"`, or `"about 666 ms"`
    /// where the lease is no multiple of `keep_alive`.
    #[must_use]
    pub fn keep_alive_interval_words(&self) -> String {
        let exact = self.lease_ms.is_multiple_of(self.keep_alive.max(1));
        format!(
            "{}{} ms",
            if exact { "" } else { "about " },
            self.keep_alive_interval_ms()
        )
    }
}

/// One key of `[transport]` (v2 §2.1), with zenoh 1.10.1's configuration
/// key it is written at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TransportKey {
    Lease,
    KeepAlive,
    WaitBeforeClose,
    Sequence,
    BatchBytes,
    OpenTimeout,
    AcceptTimeout,
    InterestsTimeout,
}

impl TransportKey {
    /// Every key, in the policy's order (v2 §2.1).
    pub const ALL: [TransportKey; 8] = [
        TransportKey::Lease,
        TransportKey::KeepAlive,
        TransportKey::WaitBeforeClose,
        TransportKey::Sequence,
        TransportKey::BatchBytes,
        TransportKey::OpenTimeout,
        TransportKey::AcceptTimeout,
        TransportKey::InterestsTimeout,
    ];

    /// The key in `[transport]`.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Lease => "lease_ms",
            Self::KeepAlive => "keep_alive",
            Self::WaitBeforeClose => "wait_before_close_ms",
            Self::Sequence => "sequence",
            Self::BatchBytes => "batch_bytes",
            Self::OpenTimeout => "open_timeout_ms",
            Self::AcceptTimeout => "accept_timeout_ms",
            Self::InterestsTimeout => "interests_timeout_ms",
        }
    }

    /// A finding's `at` for it, `transport.<key>`.
    #[must_use]
    pub fn at(self) -> String {
        format!("transport.{}", self.key())
    }

    /// zenoh 1.10.1's configuration key, `/`-separated as
    /// `zenoh::Config::insert_json5` takes it (`zenoh-config`'s `lib.rs`).
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            Self::Lease => "transport/link/tx/lease",
            Self::KeepAlive => "transport/link/tx/keep_alive",
            Self::WaitBeforeClose => {
                "transport/link/tx/queue/congestion_control/block/wait_before_close"
            }
            Self::Sequence => "transport/link/tx/sequence_number_resolution",
            Self::BatchBytes => "transport/link/tx/batch_size",
            Self::OpenTimeout => "transport/unicast/open_timeout",
            Self::AcceptTimeout => "transport/unicast/accept_timeout",
            Self::InterestsTimeout => "routing/interests/timeout",
        }
    }

    /// The key whose zenoh key is `path`, if any.
    #[must_use]
    pub fn of_path(path: &str) -> Option<TransportKey> {
        Self::ALL.into_iter().find(|k| k.path() == path)
    }
}

/// What a generator writes beside the transport, at zenoh 1.10.1's
/// configuration key (`zenoh-config`'s `TimestampingConf`, a
/// `ModeDependentValue<bool>`): timestamping off for a router and a peer,
/// so that the near router stamps no put it routes onto the face, whichever
/// mode it runs in (v2 §2.18, core §8.2).
pub const TIMESTAMPING_OFF: [(&str, bool); 2] = [
    ("timestamping/enabled/router", false),
    ("timestamping/enabled/peer", false),
];

/// The keys a router's timestamping is read from (v2 §2.19): its mode, and
/// `timestamping/enabled`, a boolean or a value per mode.
pub const POSTURE_PATHS: [&str; 2] = ["mode", "timestamping/enabled"];

/// zenoh's three modes, the only `mode` strings its loader accepts
/// (`zenoh-protocol`'s `WhatAmI`): any other is read as left out.
const MODES: [&str; 3] = ["router", "peer", "client"];

/// The transport keys a router's configuration states, by zenoh key, as
/// the file writes them (v2 §2.19): a key it omits is absent, and read at
/// the binding's default. Its mode and `timestamping/enabled`
/// ([`POSTURE_PATHS`]) beside them, where it states them.
///
/// The map holds what the file writes, a `null` included. What a `null`
/// means is read where the key is: [`StatedTransport::states`] and
/// [`StatedTransport::runs`] for the eight keys, [`StatedTransport::stamps`]
/// for the mode and the timestamping. So a value built from a map, as a
/// fixture's is, reads as one [`StatedTransport::read`] made.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatedTransport(pub BTreeMap<String, Value>);

impl StatedTransport {
    /// The keys `config`, a router's configuration as a JSON tree, writes:
    /// each of [`TransportKey::ALL`]'s and [`POSTURE_PATHS`]' whose path it
    /// holds, a `null` kept as written. Whether a `null` is a value stated
    /// is its key's to say ([`StatedTransport::states`]).
    #[must_use]
    pub fn read(config: &Value) -> StatedTransport {
        let mut out = BTreeMap::new();
        let paths = TransportKey::ALL
            .into_iter()
            .map(TransportKey::path)
            .chain(POSTURE_PATHS);
        for path in paths {
            let v = path
                .split('/')
                .try_fold(config, |node, part| node.get(part));
            if let Some(v) = v {
                out.insert(path.to_owned(), v.clone());
            }
        }
        StatedTransport(out)
    }

    /// Whether the router stamps the puts it routes (v2 §2.19, core §4.1):
    /// `timestamping/enabled` as a boolean, or its value for the mode the
    /// configuration runs, `router` where it states none, as zenohd runs; a
    /// mode the value leaves out, or no value, at zenoh 1.10.1's default,
    /// on for a router and off for a peer and a client.
    ///
    /// A `null` is read as zenoh 1.10.1 reads it, as left out: each value
    /// is an `Option` it fills with its default (`zenoh-config`'s
    /// `ModeValues`, `unwrap_or_default!`). So is a `mode` of `null`. Any
    /// other value that is no boolean, or a `mode` that is none of zenoh's
    /// three, is one zenoh refuses to load ("bool or mode dependent bool";
    /// "unknown variant", `WhatAmI`'s visitor): no router runs it, and it
    /// is read at the default too, a refused `mode` as `router` (link.v2
    /// 0.22 §2.19, "As data").
    #[must_use]
    pub fn stamps(&self) -> bool {
        let mode = match self.0.get("mode") {
            Some(Value::String(mode)) if MODES.contains(&mode.as_str()) => mode.as_str(),
            // Unstated or `null`, as zenohd runs, or a value zenoh refuses:
            // a string that is none of its three, or no string.
            _ => "router",
        };
        let default = mode == "router";
        let read = |value: Option<&Value>| match value {
            Some(Value::Bool(b)) => *b,
            // Left out, `null` (which zenoh reads as left out), or a value
            // zenoh refuses to load.
            _ => default,
        };
        match self.0.get("timestamping/enabled") {
            Some(Value::Object(per_mode)) => read(per_mode.get(mode)),
            value => read(value),
        }
    }

    /// Whether the configuration writes a `null` at `key` that zenoh
    /// 1.10.1 reads as left out (v2 §2.19): only at
    /// [`TransportKey::InterestsTimeout`], `routing/interests/timeout`, an
    /// `Option<u64>` the router fills with its default
    /// (`unwrap_or_default!`), as `zm-1.10.2-r1` types it too. Each of the
    /// seven other keys is no `Option`: zenoh refuses a `null` there at
    /// load, so it stays a value stated, and no value zenoh runs.
    #[must_use]
    pub fn null_left_out(&self, key: TransportKey) -> bool {
        key == TransportKey::InterestsTimeout && matches!(self.0.get(key.path()), Some(Value::Null))
    }

    /// The value the configuration states for `key`: what it writes there,
    /// but for a `null` zenoh reads as left out
    /// ([`StatedTransport::null_left_out`]).
    fn stated(&self, key: TransportKey) -> Option<&Value> {
        self.0.get(key.path()).filter(|_| !self.null_left_out(key))
    }

    /// Whether the configuration states `key`: it writes it, and not as a
    /// `null` zenoh reads as left out.
    #[must_use]
    pub fn states(&self, key: TransportKey) -> bool {
        self.stated(key).is_some()
    }

    /// What the configuration runs for `key`: the value it states, or
    /// `defaults`'s (a binding's, [`Binding::defaults`]) where it states
    /// none ([`StatedTransport::states`]).
    #[must_use]
    pub fn runs(&self, key: TransportKey, defaults: &Transport) -> Value {
        self.stated(key)
            .cloned()
            .unwrap_or_else(|| defaults.value(key))
    }
}

// ── Exposure (§2.2) ──────────────────────────────────────────────────────

/// A resource's exposure, read from its resolved annotations (§2.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Exposure {
    /// `"host"`, or no `link.exposure`: it never crosses a constrained face.
    Host,
    /// `"link"`: it may cross a face that exposes.
    Link,
    /// A value that is no exposure, as JSON text: read as `host`.
    Invalid(String),
    /// On an operation, whatever the value: a call crosses by grant.
    Ignored,
}

impl Exposure {
    /// The fixture's token (`exposure.json`).
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Host => "host",
            Self::Link => "link",
            Self::Invalid(_) => "invalid",
            Self::Ignored => "ignored",
        }
    }
}

/// Reads the exposure of a resource of `kind` from its resolved annotations
/// (§2.2): `[defaults]`, then `[defaults.<kind>]`, then its own (core §9.3).
#[must_use]
pub fn exposure(kind: Kind, annotations: &BTreeMap<String, Value>) -> Exposure {
    if kind == Kind::Operation {
        return Exposure::Ignored;
    }
    match annotations.get(EXPOSURE) {
        None => Exposure::Host,
        Some(Value::String(s)) if s == "host" => Exposure::Host,
        Some(Value::String(s)) if s == "link" => Exposure::Link,
        Some(v) => Exposure::Invalid(v.to_string()),
    }
}

/// [`exposure`] of a resource of a contract.
#[must_use]
pub fn exposure_of(r: &Resource) -> Exposure {
    exposure(r.kind, &r.annotations)
}

/// What a face's policy lets cross (§2.1 `expose`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expose {
    /// Exposed resources cross.
    Link,
    /// No push crosses.
    None,
}

/// What happens to a resource's pushes on a face (§2.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pushes {
    /// A stream that crosses, one put per key per interval (§2.8).
    Downsampled,
    /// A state or an event that crosses, every put and delete (§2.7, §2.9).
    Whole,
    /// Denied on the face.
    Denied,
    /// An operation, which has no pushes (§2.9).
    None,
}

impl Pushes {
    /// The fixture's token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Downsampled => "downsampled",
            Self::Whole => "whole",
            Self::Denied => "denied",
            Self::None => "none",
        }
    }
}

/// Why, the first of these that holds, in this order (`exposure.json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// An operation: its calls cross by grant (§2.9).
    RequestsOnly,
    /// A value that is no exposure, read as `host` (§2.2).
    Invalid,
    /// `host`, or no annotation (§2.2).
    Host,
    /// The face exposes none (§2.1).
    FaceClosed,
    /// A stream whose template has a parameter: no rule names its members
    /// (§2.8).
    Templated,
    /// link.v2's: a frame resource on a face whose `frames` does not list it
    /// (v2 §2.7).
    Unlisted,
    /// link.v2's: a stream that would be downsampled, and declares
    /// `timing.deadline_ms` (v2 §2.8).
    Timed,
    /// It crosses.
    Exposed,
}

impl Reason {
    /// The fixture's token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RequestsOnly => "requests_only",
            Self::Invalid => "invalid",
            Self::Host => "host",
            Self::FaceClosed => "face_closed",
            Self::Templated => "templated",
            Self::Unlisted => "unlisted",
            Self::Timed => "timed",
            Self::Exposed => "exposed",
        }
    }
}

/// Whether a resource's pushes cross a face, and why (§2.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crossing {
    pub pushes: Pushes,
    pub reason: Reason,
}

impl Crossing {
    /// Whether its pushes cross (§0's "crossing").
    #[must_use]
    pub fn crosses(self) -> bool {
        matches!(self.pushes, Pushes::Downsampled | Pushes::Whole)
    }
}

/// Whether the pushes of a resource of `token` cross a face that exposes
/// `expose` (§2.7): `templated` when its template has a parameter.
#[must_use]
pub fn crossing(
    token: KindToken,
    templated: bool,
    exposure: &Exposure,
    expose: Expose,
) -> Crossing {
    let denied = |reason| Crossing {
        pushes: Pushes::Denied,
        reason,
    };
    if token == KindToken::Op {
        return Crossing {
            pushes: Pushes::None,
            reason: Reason::RequestsOnly,
        };
    }
    match exposure {
        Exposure::Ignored => Crossing {
            pushes: Pushes::None,
            reason: Reason::RequestsOnly,
        },
        Exposure::Invalid(_) => denied(Reason::Invalid),
        Exposure::Host => denied(Reason::Host),
        Exposure::Link if expose == Expose::None => denied(Reason::FaceClosed),
        Exposure::Link if is_stream(token) && templated => denied(Reason::Templated),
        Exposure::Link if is_stream(token) => Crossing {
            pushes: Pushes::Downsampled,
            reason: Reason::Exposed,
        },
        Exposure::Link => Crossing {
            pushes: Pushes::Whole,
            reason: Reason::Exposed,
        },
    }
}

/// What link.v2 reads of a resource's own declaration, beside its exposure,
/// to say whether it crosses (v2 §2.7, §2.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shape {
    /// Its template has a parameter.
    pub templated: bool,
    /// It is a frame resource (core §7.7): never downsampled.
    pub frame: bool,
    /// Its resolved annotations hold `timing.deadline_ms`, whatever its
    /// value ([`timed`]).
    pub timed: bool,
}

impl Shape {
    /// The shape of a resource of `token`: `templated` when its template
    /// has a parameter, `frame` when it is a frame resource, and timed when
    /// it is a stream whose `annotations` hold `timing.deadline_ms`.
    #[must_use]
    pub fn of(
        token: KindToken,
        templated: bool,
        frame: bool,
        annotations: &BTreeMap<String, Value>,
    ) -> Self {
        Shape {
            templated,
            frame,
            timed: is_stream(token) && timed(annotations),
        }
    }
}

/// Whether resolved annotations hold `timing.deadline_ms` (v2 §2.8). Its
/// value is not read: an invalid one still says the contract meant a
/// deadline, and the plan fails closed.
#[must_use]
pub fn timed(annotations: &BTreeMap<String, Value>) -> bool {
    annotations.contains_key(crate::timing::DEADLINE_MS)
}

/// link.v2's reading of whether a resource's pushes cross a face (v2 §2.7,
/// §2.8): [`crossing`]'s, and then a frame resource crosses whole, never
/// downsampled, unless the face's `frames` leaves it out (`listed`
/// `Some(false)`; `None` for a face with no `frames`), an exposed event
/// crosses whole unless the face's `events` leaves it out (`listed` alike,
/// from `events`), and a stream that would be downsampled is denied when
/// it is timed.
#[must_use]
pub fn crossing_v2(
    token: KindToken,
    shape: Shape,
    exposure: &Exposure,
    expose: Expose,
    listed: Option<bool>,
) -> Crossing {
    let c = crossing(token, shape.templated, exposure, expose);
    let denied = |reason| Crossing {
        pushes: Pushes::Denied,
        reason,
    };
    if token == KindToken::Events && c.pushes == Pushes::Whole && listed == Some(false) {
        return denied(Reason::Unlisted);
    }
    if c.pushes != Pushes::Downsampled {
        return c;
    }
    if shape.frame {
        if listed == Some(false) {
            return denied(Reason::Unlisted);
        }
        return Crossing {
            pushes: Pushes::Whole,
            reason: Reason::Exposed,
        };
    }
    if shape.timed {
        return denied(Reason::Timed);
    }
    c
}

/// Whether a resource breaks link.v2's packed requirement (v2 §2.17): its
/// contract lists `link.v2`, it is a stream, a state or an event exposed
/// `link`, and its type is not packed.
#[must_use]
pub fn packed_required(uses_v2: bool, token: KindToken, exposure: &Exposure, packed: bool) -> bool {
    uses_v2 && token != KindToken::Op && *exposure == Exposure::Link && !packed
}

/// A contract's findings under link.v2's contract side (v2 §2.17): for a
/// contract that lists `link.v2`, `packed_required` at each resource it
/// exposes `link` whose type is not packed, `at` its name (§0), with no
/// face. None for any other contract.
#[must_use]
pub fn contract_findings(c: &Contract) -> Vec<Finding> {
    let iface = c.iface.to_string();
    let mut out: Vec<Finding> = unpacked_exposed(c)
        .iter()
        .map(|r| Finding::new(Code::PackedRequired, None, res_name(&iface, r)))
        .collect();
    sort_findings(&mut out);
    out
}

/// The resources of `c` that break link.v2's packed requirement
/// ([`packed_required`]), in the contract's order: what
/// [`contract_findings`] and [`lint_contract`] both report.
fn unpacked_exposed(c: &Contract) -> Vec<Res> {
    let v2 = uses_v2(c);
    c.resources
        .iter()
        .map(|r| Res::of(c, r))
        .filter(|r| {
            packed_required(
                v2,
                r.token,
                &exposure(kind_of(r.token), &r.annotations),
                r.packed,
            )
        })
        .collect()
}

/// What a linter reports of a contract that lists `link.v2` (v2 §2.17):
/// `packed_required` at each resource [`contract_findings`] names, in its
/// order, each an error in the shape the profiles' contract lints share
/// ([`crate::words::Lint`]), which `zk2 contract lint` and a build print.
/// Its `at` is the resource's name (§0), as the text says, where the other
/// profiles' is [`crate::words::Lint::place`]. The words say what the
/// author can do: pack the type, or keep the resource on the host bus; an
/// explicit stream is never packed (§2.17's "No `@stream`", core E044), so
/// its words do not say to pack it. None for any other contract.
#[must_use]
pub fn lint_contract(c: &Contract) -> Vec<crate::words::Lint> {
    let iface = c.iface.to_string();
    let mut out: Vec<crate::words::Lint> = unpacked_exposed(c)
        .iter()
        .map(|r| crate::words::Lint {
            profile: PROFILE_V2,
            at: res_name(&iface, r),
            key: None,
            token: Code::PackedRequired.as_str(),
            says: if r.token == KindToken::ExplicitStream {
                "it is exposed `link`, and an explicit stream is never packed \
                 (core E044): keep it on the host bus, or declare a stream \
                 that is not explicit and pack it"
            } else {
                "it is exposed `link`, and its type is not packed (core §7.6): \
                 pack it, or keep it on the host bus"
            },
        })
        .collect();
    // In `contract_findings`' order, whatever `sort_findings` comes to
    // sort by: each of these is one of its findings, by its `at`.
    let order: Vec<String> = contract_findings(c).into_iter().map(|f| f.at).collect();
    out.sort_by_key(|l| order.iter().position(|at| *at == l.at));
    out
}

fn is_stream(token: KindToken) -> bool {
    matches!(token, KindToken::Stream | KindToken::ExplicitStream)
}

fn is_state(token: KindToken) -> bool {
    matches!(token, KindToken::State | KindToken::ExplicitState)
}

/// The kind a token carries (core §1.3).
#[must_use]
pub fn kind_of(token: KindToken) -> Kind {
    match token {
        KindToken::Stream | KindToken::ExplicitStream => Kind::Stream,
        KindToken::State | KindToken::ExplicitState => Kind::State,
        KindToken::Events => Kind::Event,
        KindToken::Op => Kind::Operation,
    }
}

// ── Findings (§2.1, §2.3, §2.11, §2.15) ───────────────────────────────────

/// The closed vocabulary of findings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Code {
    /// The file is not TOML 1.0 (§2.1).
    Toml,
    /// A key the format does not define (§2.1).
    UnknownField,
    /// A required key absent (§2.1).
    MissingField,
    /// A value of the wrong type or outside its range (§2.1).
    BadValue,
    /// `attach = "router"` (§2.5).
    RouterAttach,
    /// `select.interfaces` (§2.14).
    SelectInterfaces,
    /// A link protocol zenoh 1.10.1 does not name (§2.1).
    UnknownProtocol,
    /// Two faces with a common link protocol (§2.14).
    SharedProtocol,
    /// A batch over a third of the lease (§2.10).
    BatchOverLease,
    /// Two or more faces naming one far principal, whose policy then
    /// carries every one of their plans' denies on each of them (§2.1,
    /// §2.4, 0.7, F-125).
    FarOfTwoFaces,
    /// A listed service the deployment names no interfaces for (§2.3).
    ServiceUnknown,
    /// An interface whose contract is not given (§2.3).
    ContractUnknown,
    /// An exposed stream with a parameter, denied (§2.8).
    TemplatedExposure,
    /// An exposed resource a deny must include (§2.7).
    CarveOutOverlap,
    /// A crossing stream whose horizon is below twice the interval
    /// (§2.12).
    IntervalOverHorizon,
    /// Revisions of a listed interface that disagree on a resource's
    /// exposure, one `link` and another not: it does not cross (§2.3, 0.3).
    ExposureDisagrees,
    /// A crossing frame resource whose interval is shorter than the
    /// face's `interval_s`: never downsampled, it crosses at its own
    /// cadence (§2.8).
    FrameOverInterval,
    /// A crossing frame resource whose largest frame, with its
    /// [`allowance`], does not fit the face's batch: it is fragmented, and
    /// lost whole (§2.8).
    FrameOverBatch,
    /// A crossing frame resource that declares `history`: every put pays
    /// the advanced publisher's source info across the face, and its
    /// history stays home (§2.8).
    HistoryOnFrame,
    /// A listed service whose owner heartbeats the deployment turns on,
    /// implementing an interface whose heartbeat crosses a `link.v1` face:
    /// no owner heartbeat crosses one, so its far readers may hear no
    /// confirmation (§2.3, §2.9; #1145).
    OwnerHeartbeatDenied,
    /// A listed owner's tombstone window below the outage (§2.11).
    WindowUnderOutage,
    /// A block whose denies leave a pair of `@zk` open (§2.15).
    ZkNotDenied,
    /// A downsampling rule that is not one concrete key (§2.15).
    WildcardDownsampling,
    /// Two downsampling rules that intersect (§2.15).
    IntersectingDownsampling,
    /// A block whose access control is not enabled: zenoh enforces none of
    /// its rules (§2.15, 0.7, F-124).
    BlockDisabled,
    /// A subject on the face bound to another principal than the face's
    /// far one, whatever else it names (§2.4, §2.15, 0.3; widened in 0.4,
    /// F-120).
    NearSubjectOnFace,
    /// Under `allow`, a link protocol of the face that no face subject
    /// naming no interface and no zid selects (§2.4, §2.15, 0.3).
    FaceSubjectMissing,
    /// A face subject that also selects sessions off the face (§2.4,
    /// §2.15, 0.4, F-120).
    FaceSubjectBeyondFace,
    /// A face subject not listed in exactly the far principal's policies
    /// (§2.4, §2.15, 0.4, F-120).
    FaceSubjectMisplaced,
    /// Under `allow`, a name the block binds whose session over a link
    /// protocol it is not kept off matches no subject (§2.4, §2.15, 0.4,
    /// F-120).
    NarrowedTooFar,
    /// A link.v2 policy with no `[transport]` (v2 §2.1).
    TransportMissing,
    /// A face's `lease_ms` or `batch_bytes` in a link.v2 policy: they are
    /// `[transport]`'s (v2 §2.1).
    MovedField,
    /// `wait_before_close` below the lease, in a policy or a router's
    /// configuration (v2 §2.16, §2.19).
    WaitUnderLease,
    /// A face's loss makes more than one false close a day likely (v2
    /// §2.16).
    KeepAliveFlaps,
    /// One lease can carry the sequence window in full batches (v2 §2.16).
    SequenceWindow,
    /// An open or accept timeout below twice the handshake's air (v2
    /// §2.16).
    OpenUnderHandshake,
    /// A face's reply timeout below 16 full batches' air (v2 §2.1).
    ReplyTimeoutShort,
    /// A face whose medium repairs no lost frame (v2 §2.1).
    NoArq,
    /// A router's configuration runs a transport key other than the
    /// policy's (v2 §2.19).
    TransportDiffers,
    /// The far end's lease or keep-alive is not the near router's (v2
    /// §2.19).
    PeerDiffers,
    /// A router's configuration stamps the puts it routes onto the face
    /// (v2 §2.18, §2.19; core §8.2).
    FaceTimestamping,
    /// The catalog the far side holds is not the policy's (v2 §2.19).
    CatalogMismatch,
    /// A contract that lists `link.v2` exposes a resource whose type is not
    /// packed (v2 §2.17).
    PackedRequired,
    /// A crossing resource of a contract that does not list `link.v2`,
    /// whose type is not packed (v2 §2.3, §2.17).
    NotPacked,
    /// A face's `frames` entry that names no frame resource of a listed
    /// interface (v2 §2.7).
    FrameUnknown,
    /// A face's `events` entry that names no event resource of a listed
    /// interface (v2 §2.7). An event that is listed but not exposed is
    /// denied, never this.
    EventUnknown,
    /// A face's `refuse_calls` entry that names no operation of a listed
    /// interface (v2 §2.9).
    CallUnknown,
    /// An operation a face's `refuse_calls` names that allows fan-out: a
    /// call on a wider key than the deny's reaches it (v2 §2.9; core O2).
    CallFansOut,
    /// A face that states no `clocks_agree`, whose `max_outage_s` is above
    /// the shortest horizon of what crosses it: a delivery it held through
    /// an outage confirms its member on arrival (v2 §2.22).
    ClocksUnstated,
    /// An exposed frame resource of a listed interface that a face's
    /// `frames` leaves out, and that crosses no face of the policy (v2
    /// §2.7).
    FrameUnlisted,
    /// A listed frame whose `keyframe_s` its contract's `keyframe_every`
    /// cannot reach at the face's `every_s` (v2 §2.7).
    KeyframeUnreachable,
    /// A crossing heartbeat, owner heartbeat or frame resource whose
    /// horizon is below the face's `horizon_s` (v2 §2.9, §2.12).
    HorizonUnderFace,
    /// A crossing `block` resource whose longest put, with its
    /// [`allowance`], does not fit the batch, or a crossing owner
    /// heartbeat's, `at` `freshness.v2/stream/heartbeats/link` (v2 §2.16).
    BlockOverBatch,
    /// A face whose shortest crossing cadence is the keep-alive interval
    /// or above it (v2 §2.16).
    KeepAliveNotSuppressed,
    /// A timed stream, denied rather than downsampled (v2 §2.8).
    TimedDownsampled,
    /// A revision of an interface that crosses the face, which the
    /// deployment's catalog does not list (v2 §2.18).
    CatalogMissing,
    /// A device the policy lists elsewhere: among `services`, or in
    /// another face's `devices` (v2 §2.1, §2.5).
    DeviceListed,
    /// A device that implements `archive.v1`, or an interface a revision
    /// given of which uses `redundancy.v1` or `redundancy.v2`: each needs
    /// presence on its peers' side of the face (v2 §2.5, 0.29; core §8.1,
    /// `redundancy.v2` §2.13).
    PresenceRequired,
    /// On a device face, a template of a device's interface that declares
    /// `epoch`: its member tokens cross the face at each transport, and the
    /// face denies them (v2 §2.5).
    EpochOnDevice,
    /// A face the near router opens (`opens = "near"`) whose far principal
    /// the deployment binds by a user name: zenoh's usrpwd binds a user
    /// name only to a link the router accepted (v2 §2.5).
    NearOpensUser,
    /// Under `allow`, a face the near router opens whose far principal is a
    /// user name: planned, and nobody across it is authenticated (v2 §2.5).
    NearOpensUnauthenticated,
    /// A policy with a `[trunk]` and more than one face (v2 §2.23).
    TrunkFaces,
    /// A link protocol of `[trunk]`'s that a face selects (v2 §2.23).
    TrunkOnFace,
    /// A policy with a `[trunk]` under `default_permission: deny` (v2
    /// §2.23).
    TrunkUnderDeny,
    /// A key of a face's `local` that can be zk2's, under the deployment's
    /// namespace too: the plan's to deny or slow (v2 §2.24).
    LocalInZk2,
    /// A face with several far principals, one of which no session over the
    /// face can present: the near router cannot tell it from the others (v2
    /// §2.5, 0.46). `at` is its name.
    FarShared,
    /// A `limit` entry of a face's `local` states `keep_last` true, or a
    /// rule of the router's block states it at all, under a binding whose
    /// zenoh has no such option (v2 §2.4, §2.15, §2.24, 0.49). `at` is the
    /// key.
    KeepLastUnsupported,
}

impl Code {
    /// The fixture's token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Toml => "toml",
            Self::UnknownField => "unknown_field",
            Self::MissingField => "missing_field",
            Self::BadValue => "bad_value",
            Self::RouterAttach => "router_attach",
            Self::SelectInterfaces => "select_interfaces",
            Self::UnknownProtocol => "unknown_protocol",
            Self::SharedProtocol => "shared_protocol",
            Self::BatchOverLease => "batch_over_lease",
            Self::FarOfTwoFaces => "far_of_two_faces",
            Self::ServiceUnknown => "service_unknown",
            Self::ContractUnknown => "contract_unknown",
            Self::TemplatedExposure => "templated_exposure",
            Self::CarveOutOverlap => "carve_out_overlap",
            Self::IntervalOverHorizon => "interval_over_horizon",
            Self::ExposureDisagrees => "exposure_disagrees",
            Self::FrameOverInterval => "frame_over_interval",
            Self::FrameOverBatch => "frame_over_batch",
            Self::HistoryOnFrame => "history_on_frame",
            Self::OwnerHeartbeatDenied => "owner_heartbeat_denied",
            Self::WindowUnderOutage => "window_under_outage",
            Self::ZkNotDenied => "zk_not_denied",
            Self::WildcardDownsampling => "wildcard_downsampling",
            Self::IntersectingDownsampling => "intersecting_downsampling",
            Self::BlockDisabled => "block_disabled",
            Self::NearSubjectOnFace => "near_subject_on_face",
            Self::FaceSubjectMissing => "face_subject_missing",
            Self::FaceSubjectBeyondFace => "face_subject_beyond_face",
            Self::FaceSubjectMisplaced => "face_subject_misplaced",
            Self::NarrowedTooFar => "narrowed_too_far",
            Self::TransportMissing => "transport_missing",
            Self::MovedField => "moved_field",
            Self::WaitUnderLease => "wait_under_lease",
            Self::KeepAliveFlaps => "keep_alive_flaps",
            Self::SequenceWindow => "sequence_window",
            Self::OpenUnderHandshake => "open_under_handshake",
            Self::ReplyTimeoutShort => "reply_timeout_short",
            Self::NoArq => "no_arq",
            Self::TransportDiffers => "transport_differs",
            Self::PeerDiffers => "peer_differs",
            Self::FaceTimestamping => "face_timestamping",
            Self::CatalogMismatch => "catalog_mismatch",
            Self::PackedRequired => "packed_required",
            Self::NotPacked => "not_packed",
            Self::FrameUnknown => "frame_unknown",
            Self::EventUnknown => "event_unknown",
            Self::CallUnknown => "call_unknown",
            Self::CallFansOut => "call_fans_out",
            Self::ClocksUnstated => "clocks_unstated",
            Self::FrameUnlisted => "frame_unlisted",
            Self::KeyframeUnreachable => "keyframe_unreachable",
            Self::HorizonUnderFace => "horizon_under_face",
            Self::BlockOverBatch => "block_over_batch",
            Self::KeepAliveNotSuppressed => "keep_alive_not_suppressed",
            Self::TimedDownsampled => "timed_downsampled",
            Self::CatalogMissing => "catalog_missing",
            Self::DeviceListed => "device_listed",
            Self::PresenceRequired => "presence_required",
            Self::EpochOnDevice => "epoch_on_device",
            Self::NearOpensUser => "near_opens_user",
            Self::NearOpensUnauthenticated => "near_opens_unauthenticated",
            Self::TrunkFaces => "trunk_faces",
            Self::TrunkOnFace => "trunk_on_face",
            Self::TrunkUnderDeny => "trunk_under_deny",
            Self::LocalInZk2 => "local_in_zk2",
            Self::FarShared => "far_shared",
            Self::KeepLastUnsupported => "keep_last_unsupported",
        }
    }

    /// Its severity, fixed per code.
    #[must_use]
    pub fn severity(self) -> Severity {
        match self {
            Self::BatchOverLease
            | Self::FarOfTwoFaces
            | Self::TemplatedExposure
            | Self::CarveOutOverlap
            | Self::IntervalOverHorizon
            | Self::ExposureDisagrees
            | Self::FrameOverInterval
            | Self::FrameOverBatch
            | Self::HistoryOnFrame
            | Self::OwnerHeartbeatDenied
            | Self::KeepAliveFlaps
            | Self::SequenceWindow
            | Self::OpenUnderHandshake
            | Self::ReplyTimeoutShort
            | Self::NoArq
            | Self::PeerDiffers
            | Self::FaceTimestamping
            | Self::NotPacked
            | Self::FrameUnlisted
            | Self::HorizonUnderFace
            | Self::BlockOverBatch
            | Self::KeepAliveNotSuppressed
            | Self::TimedDownsampled
            | Self::EpochOnDevice
            | Self::CallFansOut
            | Self::ClocksUnstated
            | Self::NearOpensUnauthenticated
            | Self::FarShared => Severity::Warning,
            _ => Severity::Error,
        }
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Code {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

/// An error refuses the policy, or the plan; a warning does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

/// One finding: what, about which face, at which key (§2.1).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct Finding {
    pub code: Code,
    pub severity: Severity,
    /// The face's name, or `None` for the top level and the deployment.
    pub face: Option<String>,
    /// The key it is about (§2.1), the service, the interface, the
    /// resource's name, or the rule's key expression.
    pub at: String,
}

impl Finding {
    /// A finding of `code`, with its fixed severity.
    #[must_use]
    pub fn new(code: Code, face: Option<&str>, at: impl Into<String>) -> Self {
        Finding {
            code,
            severity: code.severity(),
            face: face.map(str::to_owned),
            at: at.into(),
        }
    }

    /// Whether it refuses the policy or the plan.
    #[must_use]
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sev = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        match &self.face {
            Some(face) => write!(f, "{sev} {} [face {face}] {}", self.code, self.at),
            None => write!(f, "{sev} {} {}", self.code, self.at),
        }
    }
}

/// Sorts findings by face (none first), `at`, then code, each by its bytes,
/// and drops the repeated ones: findings are a set (§2.1).
pub fn sort_findings(findings: &mut Vec<Finding>) {
    findings.sort_by(|a, b| {
        a.face
            .cmp(&b.face)
            .then_with(|| a.at.cmp(&b.at))
            .then_with(|| a.code.as_str().cmp(b.code.as_str()))
    });
    findings.dedup();
}

// ── The face policy (§2.1) ───────────────────────────────────────────────

/// How the far side attaches (§2.5; v2 §2.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attach {
    /// One far-side session, or a gateway session, as a client.
    Client,
    /// A far router in a south region, named by its `region_name`.
    SouthRegion { region: String },
    /// link.v2's several far routers, each in a south region of its own
    /// (v2 §2.5): `region` given as an array, in the policy's order.
    SouthRegions { regions: Vec<String> },
    /// link.v2's (v2 §2.5): the near router is in `region`, which the far
    /// router holds south.
    NorthRegion { region: String },
    /// link.v2's (v2 §2.5): a far router of the near router's own
    /// link-state graph. Only in a policy with a `[trunk]`.
    Router,
    /// link.v2's device face (v2 §2.5): the sessions of owners on a first
    /// hop (core §8.1), each a client of the near router, by address
    /// `<system>/<service>`, sorted by their bytes.
    Device { devices: Vec<String> },
}

impl Attach {
    /// The devices a device face attaches; none for any other face.
    #[must_use]
    pub fn devices(&self) -> &[String] {
        match self {
            Attach::Device { devices } => devices,
            _ => &[],
        }
    }

    /// Whether it is a device face (v2 §2.5).
    #[must_use]
    pub fn is_device(&self) -> bool {
        matches!(self, Attach::Device { .. })
    }
}

/// Which end of a face opens its links (v2 §2.1, §2.5): connects, where
/// the other accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Opens {
    /// The far end: the far side's session, gateway or router connects to
    /// the near router. Every shape's default, and `client`'s and
    /// `device`'s only.
    #[default]
    Far,
    /// The near router connects to the far router: the shapes whose far
    /// side is a router (`south-region`, `north-region`, `router`).
    Near,
}

/// One constrained face of a router (§2.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Face {
    /// The far principal, a user name or a certificate CN (core §11.1), or
    /// each of the several a link.v2 face may have (v2 §2.1, 0.46).
    pub far: Far,
    pub attach: Attach,
    /// A `south-region` face's far owners (v2 §2.5, 0.40, #1230): owners
    /// of the far side behind its router, by address, sorted by their
    /// bytes. Empty on any other face, and where the face lists none.
    pub owners: Vec<String>,
    /// `select.link_protocols`, in the policy's order.
    pub link_protocols: Vec<String>,
    pub expose: Expose,
    /// Exactly when `expose` is [`Expose::Link`].
    pub interval_s: Option<u64>,
    pub max_outage_s: u64,
    /// The face's `batch_bytes` in a `link.v1` policy; `[transport]`'s in a
    /// link.v2 one (v2 §2.10).
    pub batch_bytes: u64,
    pub link_bps: u64,
    /// The face's `lease_ms` in a `link.v1` policy, [`DEFAULT_LEASE_MS`]
    /// when it gives none; `[transport]`'s in a link.v2 one.
    pub lease_ms: u64,
    /// link.v2's (v2 §2.1): the share of frames the medium loses, in parts
    /// per million. `None` in a `link.v1` policy, as the next two.
    pub loss_ppm: Option<u64>,
    /// link.v2's: whether the medium repairs a lost frame below zenoh.
    pub arq: Option<bool>,
    /// link.v2's: how long a caller across the face waits for a reply, the
    /// deployment's word to every caller.
    pub reply_timeout_ms: Option<u64>,
    /// link.v2's `frames` (v2 §2.7): the frame resources that cross the
    /// face, by their name (§0, `<iface>/stream/<template>`), each at its
    /// cadence. `None` when the face lists none: every exposed frame
    /// resource crosses, as `link.v1` §2.7 says.
    pub frames: Option<BTreeMap<String, FrameCadence>>,
    /// link.v2's `events` (v2 §2.7): the event resources that cross the
    /// face, by their name (§0, `<iface>/events/<template>`). `None` when
    /// the face lists none: every exposed event crosses, as `link.v1` §2.7
    /// says.
    pub events: Option<BTreeSet<String>>,
    /// link.v2's `horizon_s` (v2 §2.12): the shortest horizon the face
    /// affords a crossing heartbeat or frame resource.
    pub horizon_s: Option<u64>,
    /// link.v2's `opens` (v2 §2.1, §2.5): which end opens the face's links.
    /// [`Opens::Far`] in a `link.v1` policy, and where it states none.
    pub opens: Opens,
    /// link.v2's `clocks_agree` (v2 §2.1, §2.22): the deployment's word
    /// that the clocks on both sides of the face agree within the delta,
    /// so that a reader across it refuses a late delivery as a
    /// confirmation (`freshness.v1` §2.5). `false` in a `link.v1` policy,
    /// and where it states none.
    pub clocks_agree: bool,
    /// Whether the policy states `clocks_agree` at all, `true` or `false`
    /// (v2 §2.22): a face that states none, and holds traffic longer than
    /// something crossing it stays fresh, is warned of
    /// (`clocks_unstated`). `false` in a `link.v1` policy, which has no
    /// such key and draws no such warning.
    pub clocks_stated: bool,
    /// link.v2's `refuse_calls` (v2 §2.1, §2.9): the calls the near router
    /// refuses when they arrive across the face. [`RefuseCalls::None`] in
    /// a `link.v1` policy, and where it states none.
    pub refuse_calls: RefuseCalls,
    /// link.v2's `refuse_calls_out` (v2 §2.1, §2.9, 0.43): the calls the
    /// near router refuses to send across the face. [`RefuseCalls::None`]
    /// in a `link.v1` policy, and where it states none.
    pub refuse_calls_out: RefuseCalls,
    /// link.v2's `local` (v2 §2.1, §2.24, 0.44): the deployment's own keys,
    /// outside zk2, that the face denies or slows. Empty in a `link.v1`
    /// policy, and where it states none.
    pub local: Local,
}

/// A link.v2 face's `[face.<name>.local]` (v2 §2.24): keys of the
/// deployment's that are not zk2's, as the router routes them, never under
/// the deployment's namespace.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Local {
    /// The key expressions denied, every message on both flows.
    pub deny: BTreeSet<String>,
    /// Each concrete key whose puts cross at most once in so many seconds,
    /// toward the far side.
    pub limit: BTreeMap<String, Limit>,
}

/// How a face slows one local key: an entry of its `local.limit` (v2 §2.1,
/// §2.24).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Limit {
    /// The interval at most one put crosses in, in seconds.
    pub interval_s: u64,
    /// Whether the newest put held back in an interval crosses when it ends
    /// (0.49). `false` where the entry states none.
    pub keep_last: bool,
}

/// Whether a key that `key` matches can begin with `zk2`, under the
/// namespace `ns` when it is not empty (v2 §2.24): chunk for chunk, `**`
/// standing for any.
#[must_use]
pub fn may_be_zk2(key: &str, ns: &str) -> bool {
    let meets = |a: &str, b: &str| match (keyexpr::new(a), keyexpr::new(b)) {
        (Ok(a), Ok(b)) => a.intersects(b),
        _ => false,
    };
    let mut chunks = key.split('/');
    for want in ns.split('/').filter(|c| !c.is_empty()).chain(["zk2"]) {
        match chunks.next() {
            None => return false,
            Some("**") => return true,
            Some(c) if !meets(c, want) => return false,
            Some(_) => {}
        }
    }
    true
}

/// A face's far principals (§2.1; v2 §2.1, §2.5, 0.46): who attaches at its
/// far side, each a user name or a certificate CN. One where the policy
/// gives `far` a string, as every link.v1 policy does. In the policy's
/// order, and never none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Far(Vec<FarPrincipal>);

/// One of a face's far principals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarPrincipal {
    /// Its user name or its certificate's CN.
    pub name: String,
    /// The owners its entry of `far` says are its own, `owners` or
    /// `devices`, sorted. Empty where `far` is a string: the face's
    /// `owners` and `devices` are then its one principal's.
    pub owners: Vec<String>,
}

impl Far {
    /// The face's principals, in the policy's order.
    #[must_use]
    pub fn principals(&self) -> &[FarPrincipal] {
        &self.0
    }

    /// Their names.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|p| p.name.as_str())
    }

    /// Whether `name` is one of them.
    #[must_use]
    pub fn holds(&self, name: &str) -> bool {
        self.names().any(|n| n == name)
    }

    /// The face's one far principal, or `None` where it has several.
    #[must_use]
    pub fn sole(&self) -> Option<&str> {
        match &self.0[..] {
            [one] => Some(&one.name),
            _ => None,
        }
    }
}

impl From<String> for Far {
    fn from(name: String) -> Far {
        Far(vec![FarPrincipal {
            name,
            owners: Vec::new(),
        }])
    }
}

impl From<&str> for Far {
    fn from(name: &str) -> Far {
        name.to_owned().into()
    }
}

/// The names, joined by `, `.
impl fmt::Display for Far {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, name) in self.names().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            f.write_str(name)?;
        }
        Ok(())
    }
}

/// One name as a string, several as an array of them (v2 §2.3).
impl Serialize for Far {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self.sole() {
            Some(one) => s.serialize_str(one),
            None => s.collect_seq(self.names()),
        }
    }
}

/// The value of a link.v2 face's `refuse_calls` and `refuse_calls_out`
/// (v2 §2.1, §2.9): which calls the near router refuses, arriving across
/// the face or leaving over it, whatever is granted.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RefuseCalls {
    /// The face states none: a call crosses by grant (`link.v1` §2.9).
    #[default]
    None,
    /// `"all"`: every call.
    All,
    /// The calls on these keys, each `<iface>/<path>`: an interface id,
    /// then the chunks below `@op`, each a plain chunk or `*`.
    Named(BTreeSet<String>),
}

impl RefuseCalls {
    /// The deny's keys (v2 §2.9), sorted: `zk2/*/*/*/@op/**` for every
    /// call, or `zk2/*/*/<iface>/@op/<path>` for each entry. Empty where
    /// the face refuses none.
    #[must_use]
    pub fn key_exprs(&self) -> Vec<String> {
        match self {
            Self::None => Vec::new(),
            Self::All => vec![CALLS_DENY.to_owned()],
            Self::Named(entries) => entries
                .iter()
                .filter_map(|e| e.split_once('/'))
                .map(|(iface, path)| format!("zk2/*/*/{iface}/@op/{path}"))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
        }
    }
}

/// The key of every call (core §5): what `"all"` denies.
pub const CALLS_DENY: &str = "zk2/*/*/*/@op/**";

/// Whether `path`, the chunks an entry of [`RefuseCalls`] gives below
/// `@op`, each a plain chunk or `*`, can be a key of the operation at
/// `template` (v2 §2.9): chunk for chunk, where a literal chunk meets its
/// like or `*`, a parameter meets any chunk, and a rest parameter the
/// one or more chunks that remain.
#[must_use]
pub fn call_names(path: &str, template: &Template) -> bool {
    let chunks: Vec<&str> = path.split('/').collect();
    let segments = template.segments();
    for (i, seg) in segments.iter().enumerate() {
        match (seg, chunks.get(i)) {
            (Segment::Rest(_), Some(_)) => return true,
            (_, None) => return false,
            (Segment::Literal(l), Some(c)) if *c != "*" && c != l => return false,
            _ => {}
        }
    }
    chunks.len() == segments.len()
}

/// A listed frame's cadence on a face (v2 §2.7): the deployment's word to
/// the far side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct FrameCadence {
    /// How often its owner puts a frame on this face, in seconds.
    pub every_s: u64,
    /// The longest the face accepts between two full records, in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyframe_s: Option<u64>,
}

impl Face {
    /// Whether a batch takes at most a third of the lease to cross (§2.10):
    /// `batch_bytes` × 24,000 ≤ `lease_ms` × `link_bps`, in integers.
    #[must_use]
    pub fn batch_within_lease(&self) -> bool {
        within_lease(self.batch_bytes, self.link_bps, self.lease_ms)
    }

    /// The downsampling frequency, 1/`interval_s` Hz, the quotient as an
    /// IEEE 754 double (§2.8). `interval_s` is at most 2^32−1, which a
    /// double holds exactly.
    #[must_use]
    pub fn freq(&self) -> Option<f64> {
        self.interval_s.map(frequency)
    }
}

/// Once in `interval_s` seconds, as zenoh's `freq`: 1/`interval_s` Hz, the
/// quotient as an IEEE 754 double (§2.8).
fn frequency(interval_s: u64) -> f64 {
    1.0 / f64::from(u32::try_from(interval_s).unwrap_or(u32::MAX))
}

fn within_lease(batch_bytes: u64, link_bps: u64, lease_ms: u64) -> bool {
    u128::from(batch_bytes) * 24_000 <= u128::from(lease_ms) * u128::from(link_bps)
}

/// Whether more than one false close a day is expected (v2 §2.16): 2 ×
/// 86,400 × 1,000 × `keep_alive` × `loss_ppm`^(`keep_alive` − 1) >
/// `lease_ms` × 10^(6 × (`keep_alive` − 1)), exactly.
fn flaps(lease_ms: u64, keep_alive: u64, loss_ppm: u64) -> bool {
    use num_bigint::BigUint;
    let n = u32::try_from(keep_alive.saturating_sub(1)).unwrap_or(u32::MAX);
    let lhs = BigUint::from(172_800_000u64) * keep_alive * BigUint::from(loss_ppm).pow(n);
    let rhs = BigUint::from(lease_ms) * BigUint::from(1_000_000u64).pow(n);
    lhs > rhs
}

/// Whether one lease can carry the sequence window in full batches (v2
/// §2.16): window × 8 × `batch_bytes` × 1,000 ≤ `lease_ms` × `link_bps`.
fn window_filled(sequence: Sequence, batch_bytes: u64, lease_ms: u64, link_bps: u64) -> bool {
    u128::from(sequence.window()) * 8 * u128::from(batch_bytes) * 1_000
        <= u128::from(lease_ms) * u128::from(link_bps)
}

/// Whether a timeout is below twice the 384-byte handshake's air at
/// `link_bps` (v2 §2.16): timeout × `link_bps` < 2 × 384 × 8 × 1,000.
fn under_handshake(timeout_ms: u64, link_bps: u64) -> bool {
    u128::from(timeout_ms) * u128::from(link_bps) < 6_144_000
}

/// Whether a reply timeout is below 16 full batches' air (v2 §2.1):
/// `reply_timeout_ms` × `link_bps` < 16 × 8 × 1,000 × `batch_bytes`.
fn reply_short(reply_timeout_ms: u64, link_bps: u64, batch_bytes: u64) -> bool {
    u128::from(reply_timeout_ms) * u128::from(link_bps) < 128_000 * u128::from(batch_bytes)
}

/// A router's face policy (§2.1; v2 §2.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FacePolicy {
    /// The text it is read by.
    pub profile: Profile,
    pub system: String,
    /// The listed services, on `system`.
    pub services: Vec<String>,
    /// The faces, by name.
    pub faces: BTreeMap<String, Face>,
    /// The zenoh the near router runs (v2 §2.4); a `link.v1` policy's is
    /// `zenoh-1.10.1`.
    pub binding: Binding,
    /// The binding's name as the policy spells it (#1204): `binding` reads
    /// `zm-1.10.2-r2` as `zm-1.10.2-r1`'s binding (v2 §2.4), and what a plan
    /// writes for a reader names the release the policy names.
    pub binding_name: String,
    /// The near router's transport (v2 §2.16): a link.v2 policy's, `None`
    /// for a `link.v1` one.
    pub transport: Option<Transport>,
    /// The catalog's id the far side decodes with (v2 §2.1), when a
    /// link.v2 policy names one.
    pub catalog: Option<String>,
    /// The near router's trunk (v2 §2.23), when a link.v2 policy states
    /// one: the router is a link router, and its one face's denies are
    /// planned against the trunk too.
    pub trunk: Option<Trunk>,
}

/// A link router's trunk (v2 §2.23): its link to the router its own side's
/// sessions attach to, selected by link protocols no face selects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trunk {
    /// `trunk.select.link_protocols`, in the policy's order.
    pub link_protocols: Vec<String>,
}

impl FacePolicy {
    /// A listed service's address, `<system>/<service>`.
    #[must_use]
    pub fn address(&self, service: &str) -> String {
        format!("{}/{service}", self.system)
    }

    /// Every device a face of the policy attaches, by address, with its
    /// face's name (v2 §2.5), in the faces' order and each face's.
    pub fn devices(&self) -> impl Iterator<Item = (&str, &str)> {
        self.faces.iter().flat_map(|(name, f)| {
            f.attach
                .devices()
                .iter()
                .map(move |d| (name.as_str(), d.as_str()))
        })
    }

    /// The face that attaches the device at `address`, when one does. A
    /// device sits on one face only (`device_listed`, v2 §2.1): a policy
    /// the linter accepted never lists it twice.
    #[must_use]
    pub fn device_face(&self, address: &str) -> Option<&str> {
        debug_assert!(
            self.devices().filter(|(_, d)| *d == address).count() <= 1,
            "{address} on more than one device face: the linter's device_listed refuses it"
        );
        self.devices()
            .find(|(_, d)| *d == address)
            .map(|(name, _)| name)
    }

    /// Every far owner a `south-region` face of the policy lists, by
    /// address, with its face's name (v2 §2.5, 0.40), in the faces' order
    /// and each face's.
    pub fn far_owners(&self) -> impl Iterator<Item = (&str, &str)> {
        self.faces
            .iter()
            .flat_map(|(name, f)| f.owners.iter().map(move |d| (name.as_str(), d.as_str())))
    }

    /// The face that lists the owner at `address` by its address: as a
    /// device or as a far owner (v2 §2.5). The deployment names each such
    /// owner by its address (v2 §2.3).
    #[must_use]
    pub fn listing_face(&self, address: &str) -> Option<&str> {
        self.devices()
            .chain(self.far_owners())
            .find(|(_, d)| *d == address)
            .map(|(name, _)| name)
    }

    /// Every listed owner the plan reads (v2 §2.5): each listed service,
    /// then each device and each far owner, sorted by address. Each is
    /// `(address, the key the deployment's `implements` names it by, the
    /// face that attaches it when it is a device, the face that lists it
    /// when it is a far owner)`.
    #[must_use]
    pub fn owners(&self) -> Vec<Owner<'_>> {
        let mut out: Vec<Owner<'_>> = self
            .services
            .iter()
            .map(|s| Owner {
                address: self.address(s),
                key: s.as_str(),
                device_face: None,
                far_face: None,
            })
            .chain(self.devices().map(|(face, d)| Owner {
                address: d.to_owned(),
                key: d,
                device_face: Some(face),
                far_face: None,
            }))
            .chain(self.far_owners().map(|(face, d)| Owner {
                address: d.to_owned(),
                key: d,
                device_face: None,
                far_face: Some(face),
            }))
            .collect();
        out.sort_by(|a, b| a.address.cmp(&b.address));
        out
    }
}

/// One listed owner of a policy, as the plan reads it: a listed service,
/// or a device (v2 §2.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owner<'a> {
    /// `<system>/<service>`.
    pub address: String,
    /// The key the deployment's `implements` names it by: a listed
    /// service by its bare name (`radio-a`, on the policy's `system`), a
    /// device by its address (`lab/radio-a`), since a device may sit on
    /// any system (v2 §2.5).
    pub key: &'a str,
    /// The face that attaches it, for a device.
    pub device_face: Option<&'a str>,
    /// The `south-region` face that lists it, for a far owner (v2 §2.5,
    /// 0.40): read as a device, on a face that keeps the whole `zk`.
    pub far_face: Option<&'a str>,
}

impl Owner<'_> {
    /// The face that lists it: a device's or a far owner's (v2 §2.5). A
    /// stream of its is never downsampled there (v2 §2.8).
    #[must_use]
    pub fn own_face(&self) -> Option<&str> {
        self.device_face.or(self.far_face)
    }
}

impl FacePolicy {
    /// What a reader or a caller across `face` reads of this policy (v2
    /// §2.20, §2.21): a link.v2 policy's face. A `link.v1` policy states
    /// no reply timeout and no transport, and is refused, as a face it
    /// does not name is.
    pub fn far_side(&self, face: &str) -> Result<FarSide, FarSideRefusal> {
        let (Profile::V2, Some(transport)) = (self.profile, self.transport) else {
            return Err(FarSideRefusal::NotV2);
        };
        let Some(f) = self.faces.get(face) else {
            return Err(FarSideRefusal::NoFace {
                face: face.to_owned(),
                faces: self.faces.keys().cloned().collect(),
            });
        };
        // A link.v2 face that parsed states both (v2 §2.1).
        let (Some(reply_timeout_ms), Some(arq)) = (f.reply_timeout_ms, f.arq) else {
            return Err(FarSideRefusal::NotV2);
        };
        Ok(FarSide {
            face: face.to_owned(),
            reply_timeout_ms,
            arq,
            clocks_agree: f.clocks_agree,
            transport,
            link_protocols: f.link_protocols.clone(),
        })
    }
}

// ── link.v2: the far side's readers and callers (v2 §2.20, §2.21) ────────

/// How many horizons of silence a subscription across a face waits before
/// it is declared again (core §8.5, v2 §2.21).
pub const SILENT_HORIZONS: u32 = 2;

/// What a reader or a caller on the far side of one face of a link.v2
/// policy takes from the policy (v2 §2.20, §2.21; core §8.1, §8.5): how
/// long a reply may take, whether the medium repairs a lost frame, and the
/// transport its own session runs (v2 §2.16).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarSide {
    /// The face's name in the policy.
    pub face: String,
    /// `reply_timeout_ms`: the deployment's word to every caller across
    /// the face (v2 §2.1).
    pub reply_timeout_ms: u64,
    /// `arq`: whether the medium repairs a lost frame below zenoh.
    pub arq: bool,
    /// `clocks_agree`: the deployment's word that the clocks on both sides
    /// of the face agree within the delta (v2 §2.22). `false` where the
    /// face states none: a delivery's own time then takes no part in what
    /// it confirms.
    pub clocks_agree: bool,
    /// The router's `[transport]`, which both ends run (v2 §2.16).
    pub transport: Transport,
    /// The face's `select.link_protocols`: what tells a session whose own
    /// link is on the face from one behind it ([`FarSide::rides`]).
    pub link_protocols: Vec<String>,
}

impl FarSide {
    /// Whether a link to `endpoint` (a zenoh endpoint, `<protocol>/…`) is
    /// one the face selects (v2 §2.20, "Its session"). A tool on the far
    /// side is most often a client of the far router, on a link of its own:
    /// the face's transport is not that link's.
    #[must_use]
    pub fn rides(&self, endpoint: &str) -> bool {
        let protocol = endpoint.split('/').next().unwrap_or_default();
        self.link_protocols.iter().any(|p| p == protocol)
    }

    /// How long a caller across the face waits at least (core §8.1).
    #[must_use]
    pub fn reply_timeout(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.reply_timeout_ms)
    }

    /// `timeout`, raised to the face's reply timeout when it is shorter
    /// (core §8.1: at least the face's).
    #[must_use]
    pub fn at_least(&self, timeout: std::time::Duration) -> std::time::Duration {
        timeout.max(self.reply_timeout())
    }

    /// Whether a reader across the face declares a silent subscription
    /// again (core §8.5): where the medium repairs no lost frame. With
    /// ARQ, a frame arrives or the transport closes, and a transport that
    /// opens again declares everything anew.
    #[must_use]
    pub fn redeclares(&self) -> bool {
        !self.arq
    }

    /// Whether a reader across the face reads a delivery's own time as
    /// evidence of when it was written (v2 §2.22; `freshness.v1` §2.5,
    /// "A late delivery"): where the deployment gave its word on the
    /// clocks. Without it a delivery confirms by its arrival, whatever
    /// time it carries.
    #[must_use]
    pub fn refuses_late(&self) -> bool {
        self.clocks_agree
    }

    /// The configuration a session whose own link is on the face runs
    /// (v2 §2.16, §2.18, §2.20): each `[transport]` key at zenoh's key, in
    /// zenoh's units, as the far end's block writes it: a client of the near
    /// router is the gateway client's session.
    #[must_use]
    pub fn session_keys(&self) -> Vec<(TransportKey, Value)> {
        TransportKey::ALL
            .into_iter()
            .map(|k| (k, self.transport.value(k)))
            .collect()
    }

    /// The silence after which a subscription with `horizon` is declared
    /// again: [`SILENT_HORIZONS`] of it (core §8.5).
    #[must_use]
    pub fn silence(horizon: std::time::Duration) -> std::time::Duration {
        horizon.saturating_mul(SILENT_HORIZONS)
    }
}

/// Why [`FacePolicy::far_side`] gave no far side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FarSideRefusal {
    /// A `link.v1` policy: no reply timeout, no ARQ, no transport.
    NotV2,
    /// The policy has no face of that name; its faces, in order.
    NoFace { face: String, faces: Vec<String> },
}

impl fmt::Display for FarSideRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotV2 => f.write_str(
                "a link.v1 policy states no reply timeout and no transport: a far side reads a \
                 link.v2 policy (link.v2 §2.20)",
            ),
            Self::NoFace { face, faces } => write!(
                f,
                "the policy has no face {face:?}; its faces are {}",
                faces.join(", ")
            ),
        }
    }
}

/// The most repair subscriptions one subscription declares (core §8.5).
pub const REPAIRS: u32 = 3;

/// The key expression of `selector`'s `n`-th repair subscription (core
/// §8.5), `n` from 1: `selector` with `$*` placed in the last chunk of its
/// literal prefix, the chunks before its first wildcard, at that chunk's
/// end for the first repair and one character further left for each
/// later one (`…/frames/fast$*`, then `…/frames/fas$*t`; an event's
/// `…/face/device_fault$*/*`; a template's `…/port$*/*/rx`).
///
/// `$*` matches no character too, so a repair matches every key `selector`
/// does, and it is canonical. No reader's own subscription declares it, so
/// its router declares it toward the far side, and with a key expression
/// of its own: its literal prefix ends a chunk earlier than `selector`'s.
/// The selector may carry a namespace in front of `zk2`.
///
/// `None` for `n` past [`REPAIRS`] or past the chunk's first character,
/// and for a selector that is no zk2 data selector or whose literal prefix
/// ends before its resource (a template whose first chunk is a parameter):
/// `$*` on its kind or its interface would leave the far side's grants
/// (core §11.1).
#[must_use]
pub fn repair_key(selector: &str, n: u32) -> Option<String> {
    if n == 0 || n > REPAIRS {
        return None;
    }
    let chunks: Vec<&str> = selector.split('/').collect();
    // The kind's chunk: `zk2`, the address, an interface, a kind token,
    // and a resource after it.
    let kind = (0..chunks.len()).find(|&z| {
        chunks[z] == crate::grammar::GRAMMAR
            && z + 5 < chunks.len()
            && chunks[z + 3].parse::<crate::grammar::IfaceId>().is_ok()
            && chunks[z + 4].parse::<KindToken>().is_ok()
    })? + 4;
    // The literal prefix's last chunk: a plain chunk is ASCII and holds no
    // wildcard (core §1.2).
    let literal = chunks
        .iter()
        .position(|c| c.contains(['*', '$']))
        .unwrap_or(chunks.len());
    let at = literal.checked_sub(1).filter(|&i| i > kind)?;
    if !is_plain_chunk(chunks[at]) {
        return None;
    }
    let split = chunks[at].len().checked_sub(usize::try_from(n - 1).ok()?)?;
    let chunk = format!("{}$*{}", &chunks[at][..split], &chunks[at][split..]);
    let mut out = chunks.clone();
    out[at] = &chunk;
    let repair = out.join("/");
    keyexpr::new(repair.as_str()).ok()?;
    Some(repair)
}

/// The horizon of a subscription to `r`, a resource of `c`, that a reader
/// across a face declares again after silence (core §8.5): its
/// `freshness.ttl_s` above 0, where its owner puts at least once a
/// horizon. A state of a contract that uses `freshness.v2` has none of its
/// own: its owner re-puts nothing, and its heartbeat's subscription speaks
/// for it ([`redeclare_heartbeat_horizon`]). `None`: never silent this way.
#[must_use]
pub fn redeclare_horizon(c: &Contract, r: &Resource) -> Option<std::time::Duration> {
    if matches!(r.kind, Kind::State) && freshness::uses_v2(c) {
        return None;
    }
    freshness::horizon_of(r).ttl()
}

/// The horizon of a subscription to `c`'s heartbeat (core §8.5,
/// `freshness.v2` §2.4): the shortest of the collections it covers, where
/// `c` uses `freshness.v2` and has one.
#[must_use]
pub fn redeclare_heartbeat_horizon(c: &Contract) -> Option<std::time::Duration> {
    if !freshness::uses_v2(c) {
        return None;
    }
    crate::heartbeat::Layout::of(c).horizon()
}

/// The horizon of a subscription to an owner heartbeat key of `class`,
/// as a reader holding `c` alone can tell it (core §8.5, `freshness.v2`
/// §2.4): the shortest of `c`'s collections of that class, where `c` uses
/// `freshness.v2` and has one. A reader holding several revisions of one
/// provider takes the shortest among them
/// ([`freshness::Views::class_horizon`]).
#[must_use]
pub fn redeclare_owner_heartbeat_horizon(
    c: &Contract,
    class: crate::heartbeat::Class,
) -> Option<std::time::Duration> {
    if !freshness::uses_v2(c) {
        return None;
    }
    crate::heartbeat::Layout::of(c).class_horizon(class)
}

/// What [`parse`] read: the policy when no error refused it, and every
/// finding, sorted.
#[derive(Debug, Clone)]
pub struct Parsed {
    pub policy: Option<FacePolicy>,
    pub findings: Vec<Finding>,
    /// The text the file is read by, as its `profile` asks (v2 §2.1),
    /// whether or not the policy was refused; `None` when it does not
    /// parse as TOML.
    /// A `profile` of a wrong value is read as link.v2's, whose key it is.
    pub profile: Option<Profile>,
}

const TOP_KEYS_V1: &[&str] = &["system", "services", "face"];
const TOP_KEYS_V2: &[&str] = &[
    "profile",
    "system",
    "services",
    "binding",
    "catalog",
    "transport",
    "trunk",
    "face",
];

/// Reads a face policy, and lints it (§2.1): a `link.v1` one when it has
/// no `profile`, a link.v2 one when its `profile` is `"link.v2"` (v2 §2.1).
#[must_use]
pub fn parse(text: &str) -> Parsed {
    let refuse = |profile: Option<Profile>| Parsed {
        policy: None,
        findings: vec![Finding::new(Code::Toml, None, "")],
        profile,
    };
    let table: toml::Table = match toml::from_str(text) {
        Ok(t) => t,
        Err(_) => return refuse(None),
    };
    let mut out = Vec::new();
    // Any other `profile` is a wrong value, and the rest is read as a
    // link.v2 policy, whose key it is (v2 §2.1).
    let profile = match table.get("profile") {
        None => Profile::V1,
        Some(toml::Value::String(s)) if s == PROFILE_V2 => Profile::V2,
        Some(_) => {
            out.push(Finding::new(Code::BadValue, None, "profile"));
            Profile::V2
        }
    };
    // Beyond TOML 1.0, refused as no TOML is, by the profile it asks for.
    if crate::toml10::first_beyond_toml10(text).is_some() {
        return refuse(Some(profile));
    }
    let top = match profile {
        Profile::V1 => TOP_KEYS_V1,
        Profile::V2 => TOP_KEYS_V2,
    };
    for k in table.keys() {
        if !top.contains(&k.as_str()) {
            out.push(Finding::new(Code::UnknownField, None, k.clone()));
        }
    }
    let system = match table.get("system") {
        None => {
            out.push(Finding::new(Code::MissingField, None, "system"));
            None
        }
        Some(toml::Value::String(s)) if is_plain_chunk(s) => Some(s.clone()),
        Some(_) => {
            out.push(Finding::new(Code::BadValue, None, "system"));
            None
        }
    };
    let services = match table.get("services") {
        None => {
            out.push(Finding::new(Code::MissingField, None, "services"));
            None
        }
        Some(v) => match plain_list(v) {
            Some(l) => Some(l),
            None => {
                out.push(Finding::new(Code::BadValue, None, "services"));
                None
            }
        },
    };
    // link.v2's top level: the binding, the catalog, the transport.
    let (binding, catalog, transport) = match profile {
        Profile::V1 => (
            Some((
                Binding::Zenoh1_10_1,
                Binding::Zenoh1_10_1.as_str().to_owned(),
            )),
            None,
            None,
        ),
        Profile::V2 => {
            let binding = match table.get("binding") {
                None => {
                    out.push(Finding::new(Code::MissingField, None, "binding"));
                    None
                }
                Some(toml::Value::String(s)) => {
                    let b = Binding::parse(s);
                    if b.is_none() {
                        out.push(Finding::new(Code::BadValue, None, "binding"));
                    }
                    b.map(|b| (b, s.clone()))
                }
                Some(_) => {
                    out.push(Finding::new(Code::BadValue, None, "binding"));
                    None
                }
            };
            let catalog = match table.get("catalog") {
                None => None,
                Some(toml::Value::String(s)) if is_catalog_id(s) => Some(s.clone()),
                Some(_) => {
                    out.push(Finding::new(Code::BadValue, None, "catalog"));
                    None
                }
            };
            let transport = match table.get("transport") {
                None => {
                    out.push(Finding::new(Code::TransportMissing, None, "transport"));
                    None
                }
                Some(toml::Value::Table(t)) => Some(parse_transport(t, &mut out)),
                Some(_) => {
                    out.push(Finding::new(Code::BadValue, None, "transport"));
                    None
                }
            };
            (binding, catalog, transport)
        }
    };
    // link.v2's `[trunk]` (v2 §2.1, §2.23), each key checked alone.
    let known = binding.as_ref().map(|(b, _)| b.protocols());
    let trunk = match (profile, table.get("trunk")) {
        (Profile::V2, Some(v)) => parse_trunk(v, known, &mut out),
        _ => None,
    };
    let ctx = FaceCtx {
        profile,
        binding: binding.as_ref().map(|(b, _)| *b),
        transport: transport.as_ref(),
        trunk: profile == Profile::V2 && table.contains_key("trunk"),
    };
    let mut faces = BTreeMap::new();
    match table.get("face") {
        None => out.push(Finding::new(Code::MissingField, None, "face")),
        Some(toml::Value::Table(t)) if t.is_empty() => {
            out.push(Finding::new(Code::BadValue, None, "face"));
        }
        Some(toml::Value::Table(t)) => {
            for (name, v) in t {
                if !is_plain_chunk(name) {
                    out.push(Finding::new(Code::BadValue, Some(name), ""));
                }
                match v {
                    toml::Value::Table(ft) => {
                        if let Some(face) = parse_face(name, ft, &ctx, &mut out) {
                            faces.insert(name.clone(), face);
                        }
                    }
                    _ => out.push(Finding::new(Code::BadValue, Some(name), "")),
                }
            }
        }
        Some(_) => out.push(Finding::new(Code::BadValue, None, "face")),
    }
    if let Some(protocols) = known {
        shared_protocols(&table, protocols, &mut out);
    }
    if ctx.trunk {
        trunk_lints(&table, trunk.as_ref(), &mut out);
    }
    if profile == Profile::V2 {
        north_region_lints(&table, &mut out);
    }
    shared_far(profile, &table, &mut out);
    if profile == Profile::V2 {
        device_listed(&table, system.as_deref(), services.as_deref(), &mut out);
    }
    sort_findings(&mut out);
    let policy = if out.iter().any(Finding::is_error) {
        None
    } else {
        Some(FacePolicy {
            profile,
            system: system.unwrap_or_default(),
            services: services.unwrap_or_default(),
            faces,
            binding_name: binding.as_ref().map_or_else(
                || Binding::default().as_str().to_owned(),
                |(_, n)| n.clone(),
            ),
            binding: binding.map(|(b, _)| b).unwrap_or_default(),
            transport: transport.as_ref().and_then(TransportDraft::complete),
            catalog,
            trunk,
        })
    };
    Parsed {
        policy,
        findings: out,
        profile: Some(profile),
    }
}

/// `[trunk]` (v2 §2.1): a table whose one key is `select`, a table whose
/// one key is `link_protocols`, read as a face's. `None` when it is not
/// one, each fault found at its own key.
fn parse_trunk(v: &toml::Value, known: Option<&[&str]>, out: &mut Vec<Finding>) -> Option<Trunk> {
    let mut bad = |code: Code, at: &str| out.push(Finding::new(code, None, at));
    let toml::Value::Table(t) = v else {
        bad(Code::BadValue, "trunk");
        return None;
    };
    for k in t.keys() {
        if k != "select" {
            bad(Code::UnknownField, &format!("trunk.{k}"));
        }
    }
    let s = match t.get("select") {
        None => {
            bad(Code::MissingField, "trunk.select");
            return None;
        }
        Some(toml::Value::Table(s)) => s,
        Some(_) => {
            bad(Code::BadValue, "trunk.select");
            return None;
        }
    };
    for k in s.keys() {
        if k == "interfaces" {
            bad(Code::SelectInterfaces, "trunk.select.interfaces");
        } else if k != "link_protocols" {
            bad(Code::UnknownField, &format!("trunk.select.{k}"));
        }
    }
    let at = "trunk.select.link_protocols";
    match s.get("link_protocols") {
        None => {
            bad(Code::MissingField, at);
            None
        }
        Some(v) => match protocol_list(v) {
            None => {
                bad(Code::BadValue, at);
                None
            }
            Some(l) if known.is_some_and(|k| l.iter().any(|p| !k.contains(&p.as_str()))) => {
                bad(Code::UnknownProtocol, at);
                None
            }
            Some(l) => Some(Trunk { link_protocols: l }),
        },
    }
}

/// What a `[trunk]` asks of the faces (v2 §2.23), whatever else the policy
/// holds: `trunk_faces` for more than one face, and `trunk_on_face` where
/// a face selects a link protocol of the trunk's.
fn trunk_lints(table: &toml::Table, trunk: Option<&Trunk>, out: &mut Vec<Finding>) {
    let Some(toml::Value::Table(faces)) = table.get("face") else {
        return;
    };
    if faces.len() > 1 {
        out.push(Finding::new(Code::TrunkFaces, None, "trunk"));
    }
    let Some(trunk) = trunk else {
        return;
    };
    let on_face = faces.values().any(|v| {
        v.get("select")
            .and_then(|s| s.get("link_protocols"))
            .and_then(protocol_list)
            .is_some_and(|l| l.iter().any(|p| trunk.link_protocols.contains(p)))
    });
    if on_face {
        out.push(Finding::new(
            Code::TrunkOnFace,
            None,
            "trunk.select.link_protocols",
        ));
    }
}

/// A router is in one region (v2 §2.5): where `north-region` faces name
/// more than one, each of them draws `bad_value` at `region`. A face whose
/// `region` is not a region name has its own finding, and is not counted.
fn north_region_lints(table: &toml::Table, out: &mut Vec<Finding>) {
    let Some(toml::Value::Table(faces)) = table.get("face") else {
        return;
    };
    let north: Vec<(&String, &str)> = faces
        .iter()
        .filter(|(_, v)| v.get("attach").and_then(toml::Value::as_str) == Some("north-region"))
        .filter_map(|(name, v)| Some((name, v.get("region")?.as_str()?)))
        .filter(|(_, r)| !r.is_empty() && r.len() <= MAX_REGION)
        .collect();
    if north.iter().any(|(_, r)| *r != north[0].1) {
        for (name, _) in north {
            out.push(Finding::new(Code::BadValue, Some(name), "region"));
        }
    }
}

/// A face's `region` given as an array (v2 §2.1): non-empty, each a region
/// name, none repeated. `None` when it is not one: it is one value.
fn region_list(v: &toml::Value) -> Option<Vec<String>> {
    let a = v.as_array()?;
    if a.is_empty() {
        return None;
    }
    let mut out: Vec<String> = Vec::with_capacity(a.len());
    for x in a {
        let s = x.as_str()?;
        if s.is_empty() || s.len() > MAX_REGION || out.iter().any(|o| o == s) {
            return None;
        }
        out.push(s.to_owned());
    }
    Some(out)
}

/// A catalog's id: 8 lowercase hex digits (v2 §2.1).
fn is_catalog_id(s: &str) -> bool {
    s.len() == 8 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `[transport]` as read, each key valid or not (`None`), an optional one
/// the policy omits at its default (v2 §2.1).
#[derive(Debug, Clone, Default)]
struct TransportDraft {
    lease_ms: Option<u64>,
    keep_alive: Option<u64>,
    wait_before_close_ms: Option<u64>,
    sequence: Option<Sequence>,
    batch_bytes: Option<u64>,
    open_timeout_ms: Option<u64>,
    accept_timeout_ms: Option<u64>,
    interests_timeout_ms: Option<u64>,
}

impl TransportDraft {
    fn complete(&self) -> Option<Transport> {
        Some(Transport {
            lease_ms: self.lease_ms?,
            keep_alive: self.keep_alive?,
            wait_before_close_ms: self.wait_before_close_ms?,
            sequence: self.sequence?,
            batch_bytes: self.batch_bytes?,
            open_timeout_ms: self.open_timeout_ms?,
            accept_timeout_ms: self.accept_timeout_ms?,
            interests_timeout_ms: self.interests_timeout_ms?,
        })
    }
}

/// Reads `[transport]` (v2 §2.1), and checks `wait_under_lease` (v2 §2.16)
/// when both keys it reads are valid.
fn parse_transport(t: &toml::Table, out: &mut Vec<Finding>) -> TransportDraft {
    let keys: Vec<&str> = TransportKey::ALL.iter().map(|k| k.key()).collect();
    for k in t.keys() {
        if !keys.contains(&k.as_str()) {
            out.push(Finding::new(
                Code::UnknownField,
                None,
                format!("transport.{k}"),
            ));
        }
    }
    let mut int = |key: TransportKey, hi: u64, default: Option<u64>| match t.get(key.key()) {
        None => {
            if default.is_none() {
                out.push(Finding::new(Code::MissingField, None, key.at()));
            }
            default
        }
        Some(v) => {
            let n = int_in(v, 1, hi);
            if n.is_none() {
                out.push(Finding::new(Code::BadValue, None, key.at()));
            }
            n
        }
    };
    let mut d = TransportDraft {
        lease_ms: int(TransportKey::Lease, MAX_U32, None),
        keep_alive: int(TransportKey::KeepAlive, MAX_KEEP_ALIVE, None),
        wait_before_close_ms: int(TransportKey::WaitBeforeClose, MAX_U32, None),
        sequence: None,
        batch_bytes: int(TransportKey::BatchBytes, MAX_BATCH, Some(MAX_BATCH)),
        open_timeout_ms: int(TransportKey::OpenTimeout, MAX_U32, Some(DEFAULT_TIMEOUT_MS)),
        accept_timeout_ms: int(
            TransportKey::AcceptTimeout,
            MAX_U32,
            Some(DEFAULT_TIMEOUT_MS),
        ),
        interests_timeout_ms: int(
            TransportKey::InterestsTimeout,
            MAX_U32,
            Some(DEFAULT_TIMEOUT_MS),
        ),
    };
    d.sequence = match t.get(TransportKey::Sequence.key()) {
        None => {
            out.push(Finding::new(
                Code::MissingField,
                None,
                TransportKey::Sequence.at(),
            ));
            None
        }
        Some(toml::Value::String(s)) => {
            let q = Sequence::parse(s);
            if q.is_none() {
                out.push(Finding::new(
                    Code::BadValue,
                    None,
                    TransportKey::Sequence.at(),
                ));
            }
            q
        }
        Some(_) => {
            out.push(Finding::new(
                Code::BadValue,
                None,
                TransportKey::Sequence.at(),
            ));
            None
        }
    };
    if let (Some(lease), Some(wbc)) = (d.lease_ms, d.wait_before_close_ms)
        && wbc < lease
    {
        out.push(Finding::new(
            Code::WaitUnderLease,
            None,
            TransportKey::WaitBeforeClose.at(),
        ));
    }
    d
}

/// An array of plain chunks, none repeated.
fn plain_list(v: &toml::Value) -> Option<Vec<String>> {
    let a = v.as_array()?;
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(a.len());
    for x in a {
        let s = x.as_str().filter(|s| is_plain_chunk(s))?;
        if !seen.insert(s) {
            return None;
        }
        out.push(s.to_owned());
    }
    Some(out)
}

/// An integer of `v` within `lo..=hi`.
fn int_in(v: &toml::Value, lo: u64, hi: u64) -> Option<u64> {
    let i = v.as_integer()?;
    u64::try_from(i).ok().filter(|n| (lo..=hi).contains(n))
}

/// A link protocol list: non-empty strings, none repeated. `None` when it
/// is not one.
fn protocol_list(v: &toml::Value) -> Option<Vec<String>> {
    let a = v.as_array()?;
    if a.is_empty() {
        return None;
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(a.len());
    for x in a {
        let s = x.as_str()?;
        if !seen.insert(s) {
            return None;
        }
        out.push(s.to_owned());
    }
    Some(out)
}

const FACE_KEYS: &[&str] = &[
    "far",
    "attach",
    "region",
    "select",
    "class",
    "expose",
    "interval_s",
    "max_outage_s",
    "batch_bytes",
    "link_bps",
    "lease_ms",
];

/// A link.v2 face's keys (v2 §2.1): `link.v1`'s less `batch_bytes` and
/// `lease_ms`, which are `moved_field`, and the medium's three.
const FACE_KEYS_V2: &[&str] = &[
    "far",
    "attach",
    "region",
    "select",
    "class",
    "expose",
    "interval_s",
    "max_outage_s",
    "link_bps",
    "loss_ppm",
    "arq",
    "reply_timeout_ms",
    "horizon_s",
    "frames",
    "events",
    "devices",
    "owners",
    "opens",
    "clocks_agree",
    "refuse_calls",
    "refuse_calls_out",
    "local",
];

/// What a face's `attach` names, when it is valid (§2.1; v2 §2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AttachKind {
    Client,
    South,
    Device,
    North,
    Router,
}

/// A face's `region` as read (§2.1; v2 §2.1): a name, or link.v2's array
/// of them.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Region {
    One(String),
    Several(Vec<String>),
}

/// A device face's `devices` (v2 §2.1): a non-empty array of addresses
/// `<system>/<service>`, each two plain chunks (core §1.2), none repeated.
/// `None` when it is not one: `devices` is one value.
fn device_list(v: &toml::Value) -> Option<Vec<String>> {
    let a = v.as_array()?;
    if a.is_empty() {
        return None;
    }
    let mut seen = BTreeSet::new();
    for x in a {
        let s = x.as_str()?;
        let (system, service) = s.split_once('/')?;
        if !is_plain_chunk(system) || !is_plain_chunk(service) || !seen.insert(s) {
            return None;
        }
    }
    // Sorted by their bytes (v2 §2.3).
    Some(seen.into_iter().map(str::to_owned).collect())
}

/// An array `far` as read (v2 §2.1, 0.46), what its entries state together.
struct FarList {
    far: Far,
    /// A `south-region` face's regions, in the entries' order.
    regions: Vec<String>,
    /// Its far owners, or a `device` face's devices, sorted.
    owners: Vec<String>,
    devices: Vec<String>,
}

/// A face's `far` given as an array (v2 §2.1, 0.46): non-empty, each entry a
/// table of `principal`, a name no other entry has, and of what `attach`
/// asks: with `south-region` a `region`, as the face's, and `owners` or
/// none; with `device` its `devices`; with any other shape nothing more. No
/// region, owner or device twice. Its keys are checked against `attach`
/// only when `attach` is valid. `None` when it is not one: it is one value.
fn far_list(v: &toml::Value, attach: Option<AttachKind>) -> Option<FarList> {
    let entries = v.as_array().filter(|a| !a.is_empty())?;
    let mut far: Vec<FarPrincipal> = Vec::with_capacity(entries.len());
    let (mut regions, mut owners, mut devices) = (Vec::new(), Vec::new(), Vec::new());
    for e in entries {
        let e = e.as_table()?;
        let name = e.get("principal")?.as_str().filter(|n| !n.is_empty())?;
        if far.iter().any(|p| p.name == name) {
            return None;
        }
        for k in e.keys() {
            let known = match k.as_str() {
                "principal" => true,
                "region" | "owners" => matches!(attach, None | Some(AttachKind::South)),
                "devices" => matches!(attach, None | Some(AttachKind::Device)),
                _ => false,
            };
            if !known {
                return None;
            }
        }
        match e.get("region") {
            None if attach == Some(AttachKind::South) => return None,
            None => {}
            Some(toml::Value::String(s)) if !s.is_empty() && s.len() <= MAX_REGION => {
                regions.push(s.clone());
            }
            Some(v) => regions.extend(region_list(v)?),
        }
        let own = |key: &str| e.get(key).map_or(Some(Vec::new()), device_list);
        let (o, d) = (own("owners")?, own("devices")?);
        if attach == Some(AttachKind::Device) && d.is_empty() {
            return None;
        }
        far.push(FarPrincipal {
            name: name.to_owned(),
            owners: if d.is_empty() { o.clone() } else { d.clone() },
        });
        owners.extend(o);
        devices.extend(d);
    }
    let once = |l: &[String]| l.iter().collect::<BTreeSet<_>>().len() == l.len();
    if ![&regions, &owners, &devices].into_iter().all(|l| once(l)) {
        return None;
    }
    owners.sort_unstable();
    devices.sort_unstable();
    Some(FarList {
        far: Far(far),
        regions,
        owners,
        devices,
    })
}

/// A face's `frames` (v2 §2.1): a table of entries, each keyed
/// `<iface>/<template>`, an interface id and a template with no parameter,
/// and valued `{every_s, keyframe_s}`. Each wrong entry is reported once,
/// `at` `frames.<entry>` or a key within it; `None` when any is wrong.
fn parse_frames(
    face: &str,
    v: &toml::Value,
    out: &mut Vec<Finding>,
) -> Option<BTreeMap<String, FrameCadence>> {
    let at = Some(face);
    let toml::Value::Table(t) = v else {
        out.push(Finding::new(Code::BadValue, at, "frames"));
        return None;
    };
    let mut ok = true;
    let mut frames = BTreeMap::new();
    for (k, v) in t {
        let entry = format!("frames.{k}");
        let mut bad = |out: &mut Vec<Finding>, code: Code, key: String| {
            out.push(Finding::new(code, at, key));
            ok = false;
        };
        let name = k.split_once('/').and_then(|(i, rest)| {
            let iface: crate::grammar::IfaceId = i.parse().ok()?;
            let template = Template::parse(rest).ok().filter(|t| !t.has_params())?;
            Some(format!("{iface}/stream/{}", template.as_str()))
        });
        if name.is_none() {
            bad(out, Code::BadValue, entry.clone());
        }
        let toml::Value::Table(e) = v else {
            if name.is_some() {
                bad(out, Code::BadValue, entry);
            }
            continue;
        };
        for key in e.keys() {
            if key != "every_s" && key != "keyframe_s" {
                bad(out, Code::UnknownField, format!("{entry}.{key}"));
            }
        }
        let every_s = match e.get("every_s") {
            None => {
                bad(out, Code::MissingField, format!("{entry}.every_s"));
                None
            }
            Some(v) => {
                let n = int_in(v, 1, MAX_U32);
                if n.is_none() {
                    bad(out, Code::BadValue, format!("{entry}.every_s"));
                }
                n
            }
        };
        let keyframe_s = match e.get("keyframe_s") {
            None => Some(None),
            Some(v) => {
                let n = int_in(v, 1, MAX_U32);
                if n.is_none() {
                    bad(out, Code::BadValue, format!("{entry}.keyframe_s"));
                }
                n.map(Some)
            }
        };
        if let (Some(name), Some(every_s), Some(keyframe_s)) = (name, every_s, keyframe_s) {
            frames.insert(
                name,
                FrameCadence {
                    every_s,
                    keyframe_s,
                },
            );
        }
    }
    ok.then_some(frames)
}

/// A face's `refuse_calls` or `refuse_calls_out` (v2 §2.1): `"all"`, or a
/// non-empty array of entries `<iface>/<path>`, none repeated, the path one or more chunks,
/// each a plain chunk (core §1.2) or `*`. `None` for any other value.
fn parse_refuse_calls(v: &toml::Value) -> Option<RefuseCalls> {
    if v.as_str() == Some("all") {
        return Some(RefuseCalls::All);
    }
    let mut entries = BTreeSet::new();
    for x in v.as_array()? {
        let entry = x.as_str()?;
        let (i, path) = entry.split_once('/')?;
        let _: crate::grammar::IfaceId = i.parse().ok()?;
        if !path.split('/').all(|c| c == "*" || is_plain_chunk(c))
            || !entries.insert(entry.to_owned())
        {
            return None;
        }
    }
    (!entries.is_empty()).then_some(RefuseCalls::Named(entries))
}

/// A face's `local` (v2 §2.1, §2.24): a table of `deny`, a non-empty array
/// of key expressions, and `limit`, a non-empty array of `{key,
/// interval_s, keep_last}`, each key concrete and `keep_last` an optional
/// boolean; one of the two at least, and no key twice in either. A key that
/// can be zk2's is `local_in_zk2`, the plan's, and one that keeps its last
/// value under a `binding` without the option `keep_last_unsupported`
/// (0.49; not asked where the policy's binding is not one).
fn parse_local(
    v: &toml::Value,
    binding: Option<Binding>,
    bad: &mut dyn FnMut(Code, String),
) -> Option<Local> {
    let Some(t) = v.as_table() else {
        bad(Code::BadValue, "local".to_owned());
        return None;
    };
    let mut ok = true;
    for k in t.keys().filter(|k| !matches!(k.as_str(), "deny" | "limit")) {
        bad(Code::UnknownField, format!("local.{k}"));
        ok = false;
    }
    let mut local = Local::default();
    if !t.contains_key("deny") && !t.contains_key("limit") {
        bad(Code::BadValue, "local".to_owned());
        ok = false;
    }
    if let Some(v) = t.get("deny") {
        let read = v.as_array().filter(|a| !a.is_empty()).and_then(|a| {
            let keys: Option<BTreeSet<String>> = a
                .iter()
                .map(|k| k.as_str().filter(|k| keyexpr::new(*k).is_ok()))
                .map(|k| k.map(str::to_owned))
                .collect();
            keys.filter(|k| k.len() == a.len())
        });
        match read {
            Some(keys) => local.deny = keys,
            None => {
                bad(Code::BadValue, "local.deny".to_owned());
                ok = false;
            }
        }
    }
    if let Some(v) = t.get("limit") {
        let entry = |e: &toml::Value| -> Option<(String, Limit)> {
            let e = e.as_table()?;
            let key = e.get("key")?.as_str()?;
            let interval_s = u64::try_from(e.get("interval_s")?.as_integer()?).ok()?;
            let stated = e.get("keep_last");
            let keep_last = stated.map_or(Some(false), toml::Value::as_bool)?;
            (e.len() == 2 + usize::from(stated.is_some())
                && keyexpr::new(key).is_ok()
                && !key.contains('*')
                && (1..=MAX_U32).contains(&interval_s))
            .then(|| {
                let limit = Limit {
                    interval_s,
                    keep_last,
                };
                (key.to_owned(), limit)
            })
        };
        let read = v.as_array().filter(|a| !a.is_empty()).and_then(|a| {
            let keys: Option<BTreeMap<String, Limit>> = a.iter().map(entry).collect();
            keys.filter(|k| k.len() == a.len())
        });
        match read {
            Some(keys) => local.limit = keys,
            None => {
                bad(Code::BadValue, "local.limit".to_owned());
                ok = false;
            }
        }
    }
    let ours: BTreeSet<&String> = local
        .deny
        .iter()
        .chain(local.limit.keys())
        .filter(|k| may_be_zk2(k, ""))
        .collect();
    for k in ours {
        bad(Code::LocalInZk2, k.clone());
        ok = false;
    }
    if let Some(binding) = binding {
        for key in unkept(&local, binding) {
            bad(Code::KeepLastUnsupported, key.to_owned());
            ok = false;
        }
    }
    ok.then_some(local)
}

/// The keys of `local.limit` that keep their last value where `binding`'s
/// zenoh has no such option (v2 §2.4, §2.24).
fn unkept(local: &Local, binding: Binding) -> impl Iterator<Item = &str> {
    local
        .limit
        .iter()
        .filter(move |(_, l)| l.keep_last && !binding.keeps_last())
        .map(|(key, _)| key.as_str())
}

/// A face's `events` (v2 §2.1, §2.7): an array of entries
/// `<iface>/<template>`, an interface id and a template, none repeated,
/// possibly empty; each kept as the event resource's name (§0,
/// `<iface>/events/<template>`). `None` when it is not one: `events` is
/// one value, reported once.
fn parse_events(face: &str, v: &toml::Value, out: &mut Vec<Finding>) -> Option<BTreeSet<String>> {
    let read = || {
        let mut names = BTreeSet::new();
        for x in v.as_array()? {
            let (i, rest) = x.as_str()?.split_once('/')?;
            let iface: crate::grammar::IfaceId = i.parse().ok()?;
            let template = Template::parse(rest).ok()?;
            if !names.insert(format!("{iface}/events/{}", template.as_str())) {
                return None;
            }
        }
        Some(names)
    };
    let events = read();
    if events.is_none() {
        out.push(Finding::new(Code::BadValue, Some(face), "events"));
    }
    events
}

/// What a face is read against: its profile, its binding (`None` when the
/// policy's is not one: what reads it is skipped), and a link.v2 policy's
/// `[transport]`.
struct FaceCtx<'a> {
    profile: Profile,
    binding: Option<Binding>,
    transport: Option<&'a TransportDraft>,
    /// Whether the policy is a link.v2 one with a `trunk` key (v2 §2.5):
    /// `attach = "router"` is read only there.
    trunk: bool,
}

fn parse_face(
    name: &str,
    t: &toml::Table,
    ctx: &FaceCtx<'_>,
    out: &mut Vec<Finding>,
) -> Option<Face> {
    let at = Some(name);
    let v2 = ctx.profile == Profile::V2;
    let mut ok = true;
    let mut bad = |out: &mut Vec<Finding>, code: Code, key: &str| {
        out.push(Finding::new(code, at, key));
        ok = false;
    };
    for k in t.keys() {
        if v2 && (k == "batch_bytes" || k == "lease_ms") {
            bad(out, Code::MovedField, k);
        } else if !(if v2 { FACE_KEYS_V2 } else { FACE_KEYS }).contains(&k.as_str()) {
            bad(out, Code::UnknownField, k);
        }
    }
    // `far`: a name, or in a link.v2 policy an array of entries, one for
    // each far principal (v2 §2.1, 0.46), checked against `attach` below.
    let several = v2 && matches!(t.get("far"), Some(toml::Value::Array(_)));
    let mut far: Option<Far> = match t.get("far") {
        None => {
            bad(out, Code::MissingField, "far");
            None
        }
        Some(toml::Value::String(s)) if !s.is_empty() => Some(s.as_str().into()),
        Some(_) if several => None,
        Some(_) => {
            bad(out, Code::BadValue, "far");
            None
        }
    };
    // `attach`, when it is valid: `device` only in a link.v2 policy, which
    // a link.v1 one knows nothing of (v2 §2.1).
    let attach = match t.get("attach") {
        None => {
            bad(out, Code::MissingField, "attach");
            None
        }
        Some(toml::Value::String(s)) if s == "client" => Some(AttachKind::Client),
        Some(toml::Value::String(s)) if s == "south-region" => Some(AttachKind::South),
        Some(toml::Value::String(s)) if v2 && s == "device" => Some(AttachKind::Device),
        Some(toml::Value::String(s)) if v2 && s == "north-region" => Some(AttachKind::North),
        // A router of the near router's own graph, in a link.v2 policy
        // with a trunk alone (v2 §2.5): anywhere else its denied key
        // strings would cross (`link.v1` §2.5).
        Some(toml::Value::String(s)) if s == "router" && ctx.trunk => Some(AttachKind::Router),
        Some(toml::Value::String(s)) if s == "router" => {
            bad(out, Code::RouterAttach, "attach");
            None
        }
        Some(_) => {
            bad(out, Code::BadValue, "attach");
            None
        }
    };
    // An array `far` states what the far side of each principal is: its
    // region and owners, or its devices. The face then states none of them
    // but a `north-region` face's own region.
    let listed = t.get("far").filter(|_| several).and_then(|v| {
        let read = far_list(v, attach);
        if read.is_none() {
            bad(out, Code::BadValue, "far");
        }
        read
    });
    if several {
        for key in ["region", "owners", "devices"] {
            let own = key == "region" && !matches!(attach, Some(AttachKind::South));
            if t.contains_key(key) && !own {
                bad(out, Code::BadValue, key);
            }
        }
    }
    if let Some(l) = &listed {
        far = Some(l.far.clone());
    }
    // `region`: a name, or in a link.v2 policy an array of them, which
    // only `south-region` takes (v2 §2.1). It is one value, reported once.
    let region = match t.get("region") {
        None => None,
        Some(toml::Value::String(s)) if !s.is_empty() && s.len() <= MAX_REGION => {
            Some(Region::One(s.clone()))
        }
        Some(v @ toml::Value::Array(_)) if v2 => region_list(v).map(Region::Several),
        Some(_) => None,
    };
    let region_ok = match (attach, &region, t.contains_key("region")) {
        // An array `far`'s entries hold it, checked above.
        (Some(AttachKind::South), _, _) if several => true,
        (Some(AttachKind::South | AttachKind::North), _, false) => {
            bad(out, Code::MissingField, "region");
            true
        }
        (_, _, false) => true,
        (Some(AttachKind::Client | AttachKind::Device | AttachKind::Router), _, true) => false,
        (Some(AttachKind::North), Some(Region::Several(_)), true) => false,
        (_, None, true) => false,
        (_, Some(_), true) => true,
    };
    if !region_ok {
        bad(out, Code::BadValue, "region");
    }
    let region = match &listed {
        Some(l) if attach == Some(AttachKind::South) => Some(match &l.regions[..] {
            [one] => Region::One(one.clone()),
            all => Region::Several(all.to_vec()),
        }),
        _ => region,
    };
    // `devices` (v2 §2.1): one value, required with `device` and refused
    // with any other `attach`, each checked against `attach` only when
    // `attach` is valid. A link.v1 face's is `unknown_field`, above.
    let devices = match t.get("devices") {
        _ if several => listed.as_ref().map(|l| l.devices.clone()),
        Some(v) if v2 => {
            let l = device_list(v);
            if l.is_none()
                || matches!(
                    attach,
                    Some(
                        AttachKind::Client
                            | AttachKind::South
                            | AttachKind::North
                            | AttachKind::Router
                    )
                )
            {
                bad(out, Code::BadValue, "devices");
            }
            l
        }
        _ => None,
    };
    if attach == Some(AttachKind::Device) && !t.contains_key("devices") && !several {
        bad(out, Code::MissingField, "devices");
    }
    // `owners` (v2 §2.1, §2.5, 0.40): read as `devices` is, and refused
    // with any `attach` but `south-region`, checked against `attach` only
    // when `attach` is valid. A link.v1 face's is `unknown_field`, above.
    let owners = match t.get("owners") {
        _ if several => listed.as_ref().map(|l| l.owners.clone()),
        Some(v) if v2 => {
            let l = device_list(v);
            if l.is_none()
                || matches!(
                    attach,
                    Some(
                        AttachKind::Client
                            | AttachKind::Device
                            | AttachKind::North
                            | AttachKind::Router
                    )
                )
            {
                bad(out, Code::BadValue, "owners");
            }
            l
        }
        _ => None,
    };
    // `opens` (v2 §2.1, §2.5): `"near"` only where the far side is a
    // router (`south-region`, `north-region`, `router`), checked
    // against `attach` only when `attach` is valid. A link.v1 face's is
    // `unknown_field`, above.
    let opens = match t.get("opens") {
        Some(v) if v2 => match v.as_str() {
            Some("far") => Some(Opens::Far),
            Some("near") if !matches!(attach, Some(AttachKind::Client | AttachKind::Device)) => {
                Some(Opens::Near)
            }
            _ => {
                bad(out, Code::BadValue, "opens");
                None
            }
        },
        _ => Some(Opens::Far),
    };
    // `clocks_agree` (v2 §2.1, §2.22): a boolean, `false` where the face
    // states none. A link.v1 face's is `unknown_field`, above.
    let clocks_agree = match t.get("clocks_agree") {
        Some(toml::Value::Boolean(b)) if v2 => Some(*b),
        Some(_) if v2 => {
            bad(out, Code::BadValue, "clocks_agree");
            None
        }
        _ => Some(false),
    };
    // `refuse_calls` and `refuse_calls_out` (v2 §2.1, §2.9): each `"all"`,
    // or a non-empty array of `<iface>/<path>`, none repeated. A link.v1
    // face's is `unknown_field`, above.
    let mut refused_calls = |at: &str| match t.get(at) {
        Some(v) if v2 => {
            let read = parse_refuse_calls(v);
            if read.is_none() {
                bad(out, Code::BadValue, at);
            }
            read
        }
        _ => Some(RefuseCalls::None),
    };
    let refuse_calls = refused_calls("refuse_calls");
    let refuse_calls_out = refused_calls("refuse_calls_out");
    // `local` (v2 §2.1, §2.24). A link.v1 face's is `unknown_field`, above.
    let local = match t.get("local") {
        Some(v) if v2 => {
            let mut findings = Vec::new();
            let read = parse_local(v, ctx.binding, &mut |code, at| findings.push((code, at)));
            for (code, at) in findings {
                bad(out, code, &at);
            }
            read
        }
        _ => Some(Local::default()),
    };
    let link_protocols = match t.get("select") {
        None => {
            bad(out, Code::MissingField, "select");
            None
        }
        Some(toml::Value::Table(s)) => {
            for k in s.keys() {
                if k == "interfaces" {
                    bad(out, Code::SelectInterfaces, "select.interfaces");
                } else if k != "link_protocols" {
                    bad(out, Code::UnknownField, &format!("select.{k}"));
                }
            }
            match s.get("link_protocols") {
                None => {
                    bad(out, Code::MissingField, "select.link_protocols");
                    None
                }
                Some(v) => match protocol_list(v) {
                    None => {
                        bad(out, Code::BadValue, "select.link_protocols");
                        None
                    }
                    // Against the binding's list, when the binding is one
                    // (v2 §2.4): each key is checked alone.
                    Some(l)
                        if ctx.binding.is_some_and(|b| {
                            l.iter().any(|p| !b.protocols().contains(&p.as_str()))
                        }) =>
                    {
                        bad(out, Code::UnknownProtocol, "select.link_protocols");
                        None
                    }
                    Some(l) => Some(l),
                },
            }
        }
        Some(_) => {
            bad(out, Code::BadValue, "select");
            None
        }
    };
    match t.get("class") {
        None => bad(out, Code::MissingField, "class"),
        Some(toml::Value::String(s)) if s == "constrained" => {}
        Some(_) => bad(out, Code::BadValue, "class"),
    }
    let expose = match t.get("expose") {
        None => {
            bad(out, Code::MissingField, "expose");
            None
        }
        Some(toml::Value::String(s)) if s == "link" => Some(Expose::Link),
        Some(toml::Value::String(s)) if s == "none" => Some(Expose::None),
        Some(_) => {
            bad(out, Code::BadValue, "expose");
            None
        }
    };
    let interval_s = match t.get("interval_s") {
        None => None,
        Some(v) => match int_in(v, 1, MAX_U32) {
            Some(n) => Some(n),
            None => {
                bad(out, Code::BadValue, "interval_s");
                None
            }
        },
    };
    match (expose, t.contains_key("interval_s")) {
        (Some(Expose::Link), false) => bad(out, Code::MissingField, "interval_s"),
        (Some(Expose::None), true) => bad(out, Code::BadValue, "interval_s"),
        _ => {}
    }
    let mut int = |key: &str, lo: u64, hi: u64, required: bool| match t.get(key) {
        None => {
            if required {
                bad(out, Code::MissingField, key);
            }
            None
        }
        Some(v) => {
            let n = int_in(v, lo, hi);
            if n.is_none() {
                bad(out, Code::BadValue, key);
            }
            n
        }
    };
    let max_outage_s = int("max_outage_s", 1, MAX_U32, true);
    let link_bps = int("link_bps", 1, MAX_U32, true);
    if v2 {
        let loss_ppm = int("loss_ppm", 0, MAX_LOSS_PPM, true);
        let reply_timeout_ms = int("reply_timeout_ms", 1, MAX_U32, true);
        let horizon_s = int("horizon_s", 1, MAX_U32, false);
        let arq = match t.get("arq") {
            None => {
                bad(out, Code::MissingField, "arq");
                None
            }
            Some(toml::Value::Boolean(b)) => Some(*b),
            Some(_) => {
                bad(out, Code::BadValue, "arq");
                None
            }
        };
        let frames = match t.get("frames") {
            None => Some(None),
            Some(v) => {
                let f = parse_frames(name, v, out);
                if f.is_none() {
                    ok = false;
                }
                f.map(Some)
            }
        };
        let events = match t.get("events") {
            None => Some(None),
            Some(v) => {
                let e = parse_events(name, v, out);
                if e.is_none() {
                    ok = false;
                }
                e.map(Some)
            }
        };
        // Like `interval_s`, a face that exposes none lets nothing cross,
        // so it lists no frame and no event, and affords no horizon (v2
        // §2.1).
        if expose == Some(Expose::None) {
            for key in ["frames", "events", "horizon_s"] {
                if t.contains_key(key) {
                    out.push(Finding::new(Code::BadValue, at, key));
                    ok = false;
                }
            }
        }
        face_lints_v2(
            name,
            ctx.transport,
            link_bps,
            loss_ppm,
            reply_timeout_ms,
            arq,
            out,
        );
        if !ok {
            return None;
        }
        // The face is built only with its transport's batch and lease. When
        // either is missing, the policy is refused anyway, by the error that
        // `[transport]` itself pushed (`transport_missing`, or `bad_value` or
        // `missing_field` at its key, in `parse` and `parse_transport`), so
        // no policy is made of this face (`a_bad_transport_refuses_a_good_
        // face` holds it).
        let tr = ctx.transport?;
        return Some(Face {
            far: far?,
            attach: match (attach?, region) {
                (AttachKind::Client, _) => Attach::Client,
                (AttachKind::South, Some(Region::One(region))) => Attach::SouthRegion { region },
                (AttachKind::South, Some(Region::Several(regions))) => {
                    Attach::SouthRegions { regions }
                }
                (AttachKind::North, Some(Region::One(region))) => Attach::NorthRegion { region },
                (AttachKind::South | AttachKind::North, _) => return None,
                (AttachKind::Router, _) => Attach::Router,
                (AttachKind::Device, _) => Attach::Device { devices: devices? },
            },
            owners: if several || t.contains_key("owners") {
                owners?
            } else {
                Vec::new()
            },
            link_protocols: link_protocols?,
            expose: expose?,
            interval_s,
            max_outage_s: max_outage_s?,
            batch_bytes: tr.batch_bytes?,
            link_bps: link_bps?,
            lease_ms: tr.lease_ms?,
            loss_ppm,
            arq,
            reply_timeout_ms,
            frames: frames?,
            events: events?,
            horizon_s,
            opens: opens?,
            clocks_agree: clocks_agree?,
            clocks_stated: v2 && t.contains_key("clocks_agree"),
            refuse_calls: refuse_calls?,
            refuse_calls_out: refuse_calls_out?,
            local: local?,
        });
    }
    let batch_bytes = int("batch_bytes", 1, MAX_BATCH, true);
    let lease_ms = int("lease_ms", 1, MAX_U32, false);
    // `batch_over_lease` needs these three keys alone, so it is checked
    // whatever else the face holds (§2.1: each key is checked alone).
    let lease = if t.contains_key("lease_ms") {
        lease_ms
    } else {
        Some(DEFAULT_LEASE_MS)
    };
    if let (Some(b), Some(bps), Some(l)) = (batch_bytes, link_bps, lease)
        && !within_lease(b, bps, l)
    {
        out.push(Finding::new(Code::BatchOverLease, at, "batch_bytes"));
    }
    if !ok {
        return None;
    }
    Some(Face {
        far: far?,
        attach: match (attach?, region) {
            (AttachKind::Client, _) => Attach::Client,
            (AttachKind::South, Some(Region::One(region))) => Attach::SouthRegion { region },
            // A link.v1 policy has no device face, no north region, no
            // router and no array of regions: each is its `bad_value` or
            // `router_attach`, above.
            _ => return None,
        },
        owners: Vec::new(),
        link_protocols: link_protocols?,
        expose: expose?,
        interval_s,
        max_outage_s: max_outage_s?,
        batch_bytes: batch_bytes?,
        link_bps: link_bps?,
        lease_ms: if t.contains_key("lease_ms") {
            lease_ms?
        } else {
            DEFAULT_LEASE_MS
        },
        loss_ppm: None,
        arq: None,
        reply_timeout_ms: None,
        frames: None,
        events: None,
        horizon_s: None,
        opens: Opens::Far,
        clocks_agree: false,
        clocks_stated: false,
        refuse_calls: RefuseCalls::None,
        refuse_calls_out: RefuseCalls::None,
        local: Local::default(),
    })
}

/// A link.v2 face's checks that read `[transport]` (v2 §2.1, §2.10,
/// §2.16), each made when the keys it reads are valid, whatever else the
/// policy holds.
fn face_lints_v2(
    name: &str,
    tr: Option<&TransportDraft>,
    link_bps: Option<u64>,
    loss_ppm: Option<u64>,
    reply_timeout_ms: Option<u64>,
    arq: Option<bool>,
    out: &mut Vec<Finding>,
) {
    let at = Some(name);
    let tr = tr.cloned().unwrap_or_default();
    let mut warn = |code: Code, key: String| out.push(Finding::new(code, at, key));
    if let (Some(b), Some(bps), Some(l)) = (tr.batch_bytes, link_bps, tr.lease_ms)
        && !within_lease(b, bps, l)
    {
        warn(Code::BatchOverLease, TransportKey::BatchBytes.at());
    }
    // On a medium that repairs a lost frame, a keep-alive is late by a
    // repair, not lost: the lint reads no loss there (v2 §2.16, #1259).
    if let (Some(l), Some(k), Some(p)) = (tr.lease_ms, tr.keep_alive, loss_ppm)
        && flaps(l, k, if arq == Some(true) { 0 } else { p })
    {
        warn(Code::KeepAliveFlaps, TransportKey::KeepAlive.at());
    }
    if let (Some(q), Some(b), Some(l), Some(bps)) =
        (tr.sequence, tr.batch_bytes, tr.lease_ms, link_bps)
        && window_filled(q, b, l, bps)
    {
        warn(Code::SequenceWindow, TransportKey::Sequence.at());
    }
    for (key, timeout) in [
        (TransportKey::OpenTimeout, tr.open_timeout_ms),
        (TransportKey::AcceptTimeout, tr.accept_timeout_ms),
    ] {
        if let (Some(t), Some(bps)) = (timeout, link_bps)
            && under_handshake(t, bps)
        {
            warn(Code::OpenUnderHandshake, key.at());
        }
    }
    if let (Some(r), Some(bps), Some(b)) = (reply_timeout_ms, link_bps, tr.batch_bytes)
        && reply_short(r, bps, b)
    {
        warn(Code::ReplyTimeoutShort, "reply_timeout_ms".to_owned());
    }
    if arq == Some(false) {
        warn(Code::NoArq, "arq".to_owned());
    }
}

/// `shared_protocol` (§2.14), over every face whose protocol list is one
/// and names only link protocols of the binding's list: one naming another
/// is `unknown_protocol`, a wrong value, and checks that need it are
/// skipped (§2.1).
fn shared_protocols(table: &toml::Table, known: &[&str], out: &mut Vec<Finding>) {
    let Some(toml::Value::Table(faces)) = table.get("face") else {
        return;
    };
    let lists: Vec<(&String, Vec<String>)> = faces
        .iter()
        .filter_map(|(name, v)| {
            let l = protocol_list(v.get("select")?.get("link_protocols")?)?;
            l.iter()
                .all(|p| known.contains(&p.as_str()))
                .then_some((name, l))
        })
        .collect();
    for (i, (name, l)) in lists.iter().enumerate() {
        let shared = lists
            .iter()
            .enumerate()
            .any(|(j, (_, m))| i != j && l.iter().any(|p| m.contains(p)));
        if shared {
            out.push(Finding::new(
                Code::SharedProtocol,
                Some(name),
                "select.link_protocols",
            ));
        }
    }
}

/// `far_of_two_faces` (§2.1, §2.4, 0.7, F-125), over every face whose `far`
/// is one, whatever else the policy holds: one warning per far principal
/// two or more faces name, with no face, `at` its name. Its policy carries
/// every one of their plans' denies, and no zenoh rule is limited to a link
/// protocol, so each of its faces carries them all.
fn shared_far(profile: Profile, table: &toml::Table, out: &mut Vec<Finding>) {
    let Some(toml::Value::Table(faces)) = table.get("face") else {
        return;
    };
    let mut named: BTreeMap<&str, usize> = BTreeMap::new();
    for v in faces.values() {
        let names: Vec<&str> = match v.get("far") {
            Some(toml::Value::String(far)) => vec![far],
            // An array `far` whose entries are ones (v2 §2.1). A link.v1
            // policy has none: there an array names nobody.
            Some(l) if profile == Profile::V2 && far_list(l, None).is_some() => l
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|e| e.get("principal")?.as_str())
                .collect(),
            _ => Vec::new(),
        };
        for far in names.into_iter().filter(|n| !n.is_empty()) {
            *named.entry(far).or_default() += 1;
        }
    }
    for (far, n) in named {
        if n > 1 {
            out.push(Finding::new(Code::FarOfTwoFaces, None, far));
        }
    }
}

/// `device_listed` (v2 §2.1, §2.5), over every device face whose
/// `devices` is one and every `south-region` face whose `owners` is one
/// (0.40), whatever else the policy holds: an owner listed among
/// `services`, as `<system>/<service>`, or on another face. Each face
/// listing it has the finding, at the key that lists it.
fn device_listed(
    table: &toml::Table,
    system: Option<&str>,
    services: Option<&[String]>,
    out: &mut Vec<Finding>,
) {
    let Some(toml::Value::Table(faces)) = table.get("face") else {
        return;
    };
    let lists: Vec<(&String, &str, Vec<String>)> = faces
        .iter()
        .filter_map(|(name, v)| {
            let key = match v.get("attach").and_then(toml::Value::as_str) {
                Some("device") => "devices",
                Some("south-region") => "owners",
                _ => return None,
            };
            // An array `far`'s entries list them, and `far` is their key.
            if let Some(l @ toml::Value::Array(_)) = v.get("far") {
                let l = far_list(l, None)?;
                let listed = if key == "devices" {
                    l.devices
                } else {
                    l.owners
                };
                return Some((name, "far", listed));
            }
            Some((name, key, device_list(v.get(key)?)?))
        })
        .collect();
    let listed: BTreeSet<String> = match (system, services) {
        (Some(sys), Some(services)) => services.iter().map(|s| format!("{sys}/{s}")).collect(),
        _ => BTreeSet::new(),
    };
    for (i, (name, key, l)) in lists.iter().enumerate() {
        let elsewhere = l.iter().any(|d| {
            listed.contains(d)
                || lists
                    .iter()
                    .enumerate()
                    .any(|(j, (_, _, m))| i != j && m.contains(d))
        });
        if elsewhere {
            out.push(Finding::new(Code::DeviceListed, Some(name), *key));
        }
    }
}

// ── A router's transport (v2 §2.19) ───────────────────────────────────────

/// A transport value read as an integer: any u64, or a negative i64; `None`
/// for a value of another type.
fn integer(v: &Value) -> Option<i128> {
    v.as_u64()
        .map(i128::from)
        .or_else(|| v.as_i64().map(i128::from))
}

/// Whether two transport values say the same (v2 §2.19): integers by
/// value, anything else as JSON.
#[must_use]
pub fn same_value(a: &Value, b: &Value) -> bool {
    match (a.as_u64(), b.as_u64()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

/// Checks a router's configuration against a link.v2 policy's transport,
/// and the far end's against it (v2 §2.19): `router` and `peer` are the
/// keys each configuration states, a key it omits read at the binding's
/// default, and a `null` as zenoh reads one
/// ([`StatedTransport::null_left_out`]).
/// - `transport_differs`, each key whose router value is not the policy's;
/// - `wait_under_lease`, the router's `wait_before_close` below its lease,
///   whatever the policy says;
/// - `peer_differs`, the far end's lease or `keep_alive` not the router's;
/// - `face_timestamping`, the router stamping the puts it routes, read at
///   its mode ([`StatedTransport::stamps`]).
///
/// A `link.v1` policy states no transport: nothing to report.
#[must_use]
pub fn check_transport(
    policy: &FacePolicy,
    router: &StatedTransport,
    peer: Option<&StatedTransport>,
) -> Vec<Finding> {
    let mut out = Vec::new();
    let Some(planned) = &policy.transport else {
        return out;
    };
    let defaults = policy.binding.defaults();
    for key in TransportKey::ALL {
        if !same_value(&planned.value(key), &router.runs(key, &defaults)) {
            out.push(Finding::new(Code::TransportDiffers, None, key.at()));
        }
    }
    // Both read as integers, a u64's whole range among them; a negative
    // `wait_before_close`, which zenoh's i64 admits, is below any lease. A
    // value of another type (a string, a fraction) is no setting zenoh runs:
    // `transport_differs` has reported it above, since what the policy
    // plans is always an integer there, and this check has nothing to read.
    let lease_us = integer(&router.runs(TransportKey::Lease, &defaults)).map(|ms| ms * 1_000);
    let wbc_us = integer(&router.runs(TransportKey::WaitBeforeClose, &defaults));
    if let (Some(lease), Some(wbc)) = (lease_us, wbc_us)
        && wbc < lease
    {
        out.push(Finding::new(
            Code::WaitUnderLease,
            None,
            TransportKey::WaitBeforeClose.at(),
        ));
    }
    if let Some(peer) = peer {
        for key in [TransportKey::Lease, TransportKey::KeepAlive] {
            if !same_value(&router.runs(key, &defaults), &peer.runs(key, &defaults)) {
                out.push(Finding::new(Code::PeerDiffers, None, key.at()));
            }
        }
    }
    if router.stamps() {
        out.push(Finding::new(Code::FaceTimestamping, None, "timestamping"));
    }
    sort_findings(&mut out);
    out
}

/// The id of the deployment catalog the far side holds (v2 §2.19): the
/// catalog read as core §8.6 reads one, and its id §8.6's, as 8 lowercase
/// hex digits.
///
/// # Errors
/// The first refusal of §8.6's reading: such a file is no catalog, and
/// holds no id to compare.
pub fn catalog_id(text: &str) -> Result<String, crate::catalog::Refusal> {
    crate::catalog::Catalog::parse(text).map(|c| c.id().hex())
}

/// `catalog_mismatch` (v2 §2.19): the id of the catalog the far side holds,
/// `held`, is not the policy's, or the policy names none.
#[must_use]
pub fn check_catalog(policy: &FacePolicy, held: &str) -> Vec<Finding> {
    if policy.catalog.as_deref() == Some(held) {
        Vec::new()
    } else {
        vec![Finding::new(Code::CatalogMismatch, None, "catalog")]
    }
}

// ── The deployment ───────────────────────────────────────────────────────

/// One resource as the plan reads it: its template, its kind token, its
/// resolved annotations, whether it declares `history` (core §2.5), and,
/// for a frame resource (core §7.7), what the plan weighs of its frames;
/// and what link.v2 reads of it (v2 §2.16, §2.17): whether its type is
/// packed, whether its congestion is `block`, its longest put, and whether
/// its contract lists `link.v2`.
#[derive(Debug, Clone)]
pub struct Res {
    pub template: Template,
    pub token: KindToken,
    pub annotations: BTreeMap<String, Value>,
    pub history: bool,
    pub frame: Option<FrameFacts>,
    /// Its type is packed (core §7.6); a frame resource's always is. Read
    /// across revisions, packed only where every one types it packed (v2
    /// §2.3).
    pub packed: bool,
    /// Its congestion is `block` (core §2.4); across revisions, where any
    /// one declares it so.
    pub block: bool,
    /// Its priority is `data` (core §2.4); across revisions, where every
    /// one declares it so. Another priority adds a QoS extension to the
    /// push and the frame (link.v1 §2.8).
    pub priority_data: bool,
    /// It is express (core §2.4); across revisions, where any one is.
    pub express: bool,
    /// Its longest put's payload, in bytes: a packed record's longest
    /// (every optional field present) after an [`ENVELOPE_BYTES`] envelope,
    /// or a frame resource's largest frame. `None` for any other type.
    /// Across revisions, the longest of those that declare it `block`, or
    /// of every one where none does.
    pub longest_bytes: Option<u64>,
    /// The revision that declares it lists `link.v2` (v2 §2.17).
    pub link_v2: bool,
    /// The parameter its template declares as its epoch (core §4.3), whose
    /// members hold member tokens: on a device face, `epoch_on_device` (v2
    /// §2.5). Across revisions, any one's.
    pub epoch: Option<String>,
    /// A state whose deletes only a tombstone proves (v2 §2.11, 0.9; core
    /// S3): a per-key resource (core §4.2), or a template whose first chunk
    /// is a parameter, which has no snapshot key. [`tombstone_only`] reads
    /// it; across revisions, where any one is.
    pub tombstone_only: bool,
    /// A templated resource's cardinality (core §2.2), which an owner
    /// heartbeat's longest put reads of a collection (v2 §2.16): `None`
    /// for a template with no parameter, and for a templated one that
    /// states none, read there as no ceiling. Across revisions, the
    /// largest any one states.
    pub cardinality: Option<u64>,
    /// An operation that allows fan-out (core §5.1, O2): a call on a key
    /// with a wildcard reaches its handler. Across revisions, where any
    /// one allows it. `false` for a resource that is no operation.
    pub fans_out: bool,
    /// An event's declared rate (core §2.6), which the count of an idle day
    /// reads ([`Idle`]). Across revisions, the greatest any one states.
    pub rate: Option<crate::contract::Rate>,
}

impl Res {
    /// A resource of `token` at `template`, with resolved `annotations`, and
    /// nothing else stated: no history, no frame, a type that is not packed,
    /// `drop` at priority `data` and not express, no cardinality, in a
    /// revision that does not list `link.v2` and uses no profile
    /// ([`tombstone_only`]).
    #[must_use]
    pub fn new(template: Template, token: KindToken, annotations: BTreeMap<String, Value>) -> Self {
        Res {
            history: false,
            frame: None,
            packed: false,
            block: false,
            priority_data: true,
            express: false,
            longest_bytes: None,
            link_v2: false,
            epoch: None,
            tombstone_only: tombstone_only(token, &template, &annotations, |_| false),
            cardinality: None,
            fans_out: false,
            rate: None,
            template,
            token,
            annotations,
        }
    }

    /// Its shape, as [`crossing_v2`] reads it.
    #[must_use]
    pub fn shape(&self) -> Shape {
        Shape::of(
            self.token,
            self.template.has_params(),
            self.frame.is_some(),
            &self.annotations,
        )
    }
}

/// What the plan reads of a frame resource (§2.8): never downsampled, it
/// crosses at its own cadence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameFacts {
    /// Its interval (core §7.7): its span, else its `timing.period_ms`,
    /// else unstated.
    pub interval_ms: Option<u64>,
    /// The payload of the largest frame its owner writes, in bytes
    /// ([`crate::frame::Layout::largest_payload_bytes`]); `None` when its
    /// record type's layout does not read.
    pub largest_bytes: Option<u64>,
    /// Its `keyframe_every` (core §7.7): a full record at least once every
    /// this many records. Across revisions, the least (v2 §2.7).
    pub keyframe_every: u32,
}

impl Res {
    /// What its QoS adds to its batch (link.v1 §2.8).
    #[must_use]
    pub fn qos(&self) -> PutQos {
        PutQos {
            block: self.block,
            priority_data: self.priority_data,
            express: self.express,
        }
    }

    /// `r` of contract `c`, as the plan reads it.
    #[must_use]
    pub fn of(c: &Contract, r: &Resource) -> Self {
        let data = match &r.body {
            crate::contract::Body::Data(d) => Some(d),
            crate::contract::Body::Operation(_) => None,
        };
        let frame = data.and_then(|d| d.frame.as_ref()).map(|p| FrameFacts {
            interval_ms: p.interval_ms(&r.annotations),
            largest_bytes: crate::frame::Layout::of_resource(c, r)
                .ok()
                .flatten()
                .map(|l| l.largest_payload_bytes()),
            keyframe_every: p.keyframe_every,
        });
        let packed = data.is_some_and(|d| d.type_.is_packed());
        let longest_bytes = match (&frame, data) {
            (Some(f), _) => f.largest_bytes,
            (None, Some(d)) if packed => c
                .packed_layout(&d.type_)
                .ok()
                .flatten()
                .map(|l| ENVELOPE_BYTES + l.max_bits().div_ceil(8)),
            _ => None,
        };
        Res {
            template: r.template.clone(),
            token: r.token,
            annotations: r.annotations.clone(),
            history: data.is_some_and(|d| d.history.is_some()),
            frame,
            packed,
            block: data.is_some_and(|d| d.congestion == crate::authoring::Congestion::Block),
            priority_data: data.is_none_or(|d| d.priority == crate::authoring::Priority::Data),
            express: data.is_some_and(|d| d.express),
            longest_bytes,
            link_v2: uses_v2(c),
            epoch: r.epoch.clone(),
            tombstone_only: tombstone_only(r.token, &r.template, &r.annotations, |p| {
                c.uses.iter().any(|u| u.to_string() == p)
            }),
            cardinality: r.cardinality.filter(|_| r.template.has_params()),
            fans_out: matches!(
                &r.body,
                crate::contract::Body::Operation(o) if o.fanout == crate::authoring::Fanout::Allowed
            ),
            rate: data.and_then(|d| d.rate),
        }
    }
}

/// Whether a resource of `token` at `template`, with resolved
/// `annotations`, in a revision whose `uses` lists the profiles `uses`
/// says, is a state whose deletes only a tombstone proves (v2 §2.11, 0.9):
///
/// - a per-key resource (core §4.2,
///   [`crate::collection::per_key_in`]): a state that declares
///   `freshness.ttl_s` above 0, of a revision that does not use
///   `freshness.v2`; one whose annotations hold `desired.target_param`,
///   of a revision that does not use `desired.v2` (0.23); a metric
///   resource of `telemetry.v1` or `telemetry.v2` (a key of its
///   vocabulary), of a revision that uses one; any state of a revision
///   that uses `redundancy.v1`;
/// - a template whose first chunk is a parameter, which has no snapshot
///   key (core §4.2). A `desired.v2` desired resource at such a template
///   keeps its floor so, as 0.23's "unless its template's first chunk is
///   a parameter" says (`v2/plan.json`'s case 50, beside case 49's no
///   floor).
///
/// Every other state is read by snapshot, whose complete answer omits a
/// member deleted beyond the window.
#[must_use]
pub fn tombstone_only(
    token: KindToken,
    template: &Template,
    annotations: &BTreeMap<String, Value>,
    uses: impl Fn(&str) -> bool,
) -> bool {
    is_state(token)
        && (crate::collection::per_key_in(token, annotations, uses)
            || crate::collection::snapshot_prefix(template).is_none())
}

/// What the plan needs of the deployment (§2.3): the interfaces each listed
/// service implements, and the revisions given of each interface.
#[derive(Debug, Clone, Default)]
pub struct Deployment {
    /// A service's name → the interface ids it implements.
    pub implements: BTreeMap<String, Vec<String>>,
    /// An interface id → each revision given of it, as its resources. Two
    /// minors of one major are two revisions of one id: an annotation
    /// changed between them is a review (core §9.8), and two services of
    /// one deployment may run either (core §3.3). The plan reads them
    /// together, failing closed where they disagree (§2.3).
    pub interfaces: BTreeMap<String, Vec<Vec<Res>>>,
    /// The interface ids a revision given of which uses `freshness.v2`:
    /// their owners send a heartbeat covering them (`freshness.v2` §2.4),
    /// which crosses where a collection it covers does (§2.9).
    pub heartbeats: BTreeSet<String>,
    /// An interface id → the fingerprints of the revisions given of it as
    /// contracts, which link.v2's catalog check reads (v2 §2.18). A
    /// revision given as its resources alone has none.
    pub fingerprints: BTreeMap<String, BTreeSet<crate::canonical::Fingerprint>>,
    /// The catalog the far side decodes with (core §8.6), when the
    /// deployment gives it: a link.v2 plan then refuses a crossing revision
    /// it does not list (v2 §2.18).
    pub catalog: Option<crate::catalog::Catalog>,
    /// The interface ids a revision given of which uses either major of
    /// `redundancy` ([`crate::redundancy::is_governed`]): a device
    /// implementing one is `presence_required` (v2 §2.5, 0.29).
    pub governed: BTreeSet<String>,
    /// The principals the deployment binds by a usrpwd user name (core
    /// §11.1): a face the near router opens binds none of them, so a
    /// link.v2 plan refuses one whose far principal is (v2 §2.5).
    pub users: BTreeSet<String>,
    /// Whether the routers' `default_permission` is `allow` (core §11.2):
    /// a face the near router opens is then planned where its far principal
    /// is a user name, and warned of, since the face's subject, bound by its
    /// link protocols, carries the principal's denies whoever opened (v2
    /// §2.5). Under `deny`, the default, it is refused.
    pub default_allow: bool,
    /// The listed services, by name, whose owner heartbeats the deployment
    /// turns on (`freshness.v2` §2.4; §2.3, #1145). A `link.v1` plan warns
    /// of each that implements an interface whose heartbeat crosses a face
    /// (`owner_heartbeat_denied`, §2.9); a link.v2 plan reads none of it,
    /// its `link` owner heartbeat crossing where a heartbeat does.
    pub owner_heartbeats: BTreeSet<String>,
    /// The deployment's namespace (core §1.3), empty for none: a link.v2
    /// face's local keys, which are never under it, are held against it
    /// (v2 §2.24).
    pub namespace: String,
}

impl Deployment {
    /// Adds a contract's resources as a revision of its interface id, its
    /// heartbeat when it uses `freshness.v2`, and its fingerprint.
    pub fn add_contract(&mut self, c: &Contract) {
        if freshness::uses_v2(c) {
            self.heartbeats.insert(c.iface.to_string());
        }
        if crate::redundancy::is_governed(c) {
            self.governed.insert(c.iface.to_string());
        }
        self.fingerprints
            .entry(c.iface.to_string())
            .or_default()
            .insert(crate::canonical::Fingerprint::of(c));
        self.add_revision(
            c.iface.to_string(),
            c.resources.iter().map(|r| Res::of(c, r)).collect(),
        );
    }

    /// Adds one revision of `iface`, as its resources.
    pub fn add_revision(&mut self, iface: impl Into<String>, resources: Vec<Res>) {
        self.interfaces
            .entry(iface.into())
            .or_default()
            .push(resources);
    }
}

/// An interface's resources as the plan reads them across its revisions
/// (§2.3): each resource any revision declares, paired by kind token and
/// template, first revision first. A resource several revisions declare is
/// exposed only where every one of them reads `link` (§2.2 fails closed),
/// and has a horizon only where every one gives it a horizon above 0, the
/// least of them (§2.12). What link.v2 weighs is judged revision by
/// revision (v2 §2.3, 0.6, F-469), and so never hangs on their order: a
/// resource is packed only where every revision types it packed, timed
/// where any declares a deadline, and its longest put, for
/// `block_over_batch`, the longest a revision that declares it `block`
/// writes. A frame's largest frame is the largest any revision writes
/// (§2.3). The set holds the indices of the resources the revisions
/// disagree on: one reads `link`, another does not.
fn merge(revisions: &[Vec<Res>]) -> (Vec<Res>, BTreeSet<usize>) {
    let mut out: Vec<Res> = Vec::new();
    let mut readings: Vec<Vec<&Res>> = Vec::new();
    for rev in revisions {
        for r in rev {
            match out
                .iter()
                .position(|x| x.token == r.token && x.template == r.template)
            {
                Some(i) => readings[i].push(r),
                None => {
                    out.push(r.clone());
                    readings.push(vec![r]);
                }
            }
        }
    }
    let mut disagree = BTreeSet::new();
    for (i, rs) in readings.iter().enumerate() {
        let links = rs
            .iter()
            .filter(|r| exposure(kind_of(r.token), &r.annotations) == Exposure::Link)
            .count();
        // A frame's `history` is warned of where any revision declares it
        // (§2.8); its `frame` table is one in every revision of a major,
        // since a change to it is breaking (core §9.8), but for
        // `keyframe_every`, a review, of which the least binds (v2 §2.7).
        out[i].history = rs.iter().any(|r| r.history);
        // An operation fans out where any revision allows it (v2 §2.9): a
        // service on that revision runs a call on a wider key.
        out[i].fans_out = rs.iter().any(|r| r.fans_out);
        // Read by no rule: an idle day's ceiling is the greatest (#1276).
        out[i].rate = rs
            .iter()
            .filter_map(|r| r.rate)
            .max_by_key(|r| u64::from(r.limit().0) * 3600 / r.limit().1.as_secs().max(1));
        if out[i].epoch.is_none() {
            out[i].epoch = rs.iter().find_map(|r| r.epoch.clone());
        }
        if let Some(f) = &mut out[i].frame {
            f.keyframe_every = rs
                .iter()
                .filter_map(|r| r.frame.map(|f| f.keyframe_every))
                .min()
                .unwrap_or(f.keyframe_every);
            // Each revision's largest frame, with its own record type and
            // `keyframe_every`: the largest of them.
            f.largest_bytes = rs
                .iter()
                .filter_map(|r| r.frame.and_then(|f| f.largest_bytes))
                .max();
        }
        // Each revision judged alone (v2 §2.3): a raw type in one draws
        // `not_packed`, a deadline in one makes it timed, and a `block`
        // one's longest put draws `block_over_batch`. A packed type grows
        // by a minor (core §7.6), so the longest is any revision's where
        // none is `block`.
        out[i].packed = rs.iter().all(|r| r.packed);
        if !timed(&out[i].annotations)
            && let Some(d) = rs
                .iter()
                .find_map(|r| r.annotations.get(crate::timing::DEADLINE_MS))
        {
            out[i]
                .annotations
                .insert(crate::timing::DEADLINE_MS.to_owned(), d.clone());
        }
        let block = rs.iter().any(|r| r.block);
        out[i].block = block;
        // The widest QoS any revision puts with (link.v1 §2.8): an owner
        // of either minor may run.
        out[i].priority_data = rs.iter().all(|r| r.priority_data);
        out[i].express = rs.iter().any(|r| r.express);
        out[i].tombstone_only = rs.iter().any(|r| r.tombstone_only);
        // An owner heartbeat's longest put (v2 §2.16) is the longest any
        // revision writes: no ceiling where one states none.
        out[i].cardinality = if rs.iter().any(|r| r.cardinality.is_none()) {
            None
        } else {
            rs.iter().filter_map(|r| r.cardinality).max()
        };
        out[i].longest_bytes = rs
            .iter()
            .filter(|r| r.block || !block)
            .filter_map(|r| r.longest_bytes)
            .max();
        if links > 0 && links < rs.len() {
            disagree.insert(i);
            out[i]
                .annotations
                .insert(EXPOSURE.to_owned(), Value::String("host".to_owned()));
        }
        let ttls: Vec<Option<std::time::Duration>> = rs.iter().map(|r| horizon(r).ttl()).collect();
        if ttls.windows(2).any(|w| w[0] != w[1]) {
            match ttls.into_iter().collect::<Option<Vec<_>>>() {
                Some(all) => {
                    let least = all.into_iter().min().unwrap_or_default();
                    out[i]
                        .annotations
                        .insert(freshness::TTL_S.to_owned(), Value::from(least.as_secs()));
                }
                None => {
                    out[i].annotations.remove(freshness::TTL_S);
                }
            }
        }
    }
    (out, disagree)
}

// ── The plan (§2.3–§2.12) ────────────────────────────────────────────────

/// One deny (§2.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Deny {
    pub id: String,
    pub flows: Vec<&'static str>,
    pub messages: Vec<&'static str>,
    pub key_exprs: Vec<String>,
}

/// One downsampling rule (§2.8).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rule {
    pub key_expr: String,
    pub freq: f64,
    /// Whether the rule sends the newest put it held back when its interval
    /// ends (v2 §2.24, 0.49): a rule of a face's [`FacePlan::limits`] whose
    /// entry states it. Never a stream's. A plan states it only when true.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub keep_last: bool,
}

/// A face's downsampling block (§2.8).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Downsampling {
    pub id: String,
    pub link_protocols: Vec<String>,
    pub flows: Vec<&'static str>,
    pub messages: Vec<&'static str>,
    pub rules: Vec<Rule>,
}

/// One `gateway.south` filter (§2.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Filter {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub modes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub region_names: Vec<String>,
}

/// One south subregion (§2.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct South {
    pub filters: Vec<Filter>,
}

/// The near router's `gateway` block (§2.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Gateway {
    pub south: Vec<South>,
}

/// A link router's trunk, as the plan carries it (v2 §2.23).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TrunkPlan {
    pub link_protocols: Vec<String>,
    /// The face's denies, in the face's order, each id its own and each
    /// flow reversed: what the face keeps from leaving, the trunk keeps
    /// from arriving.
    pub deny: Vec<Deny>,
}

/// A deny as the trunk carries it (v2 §2.23): its flows reversed.
#[must_use]
pub fn reversed(d: &Deny) -> Deny {
    let mut flows: Vec<&'static str> = d
        .flows
        .iter()
        .map(|f| if *f == "egress" { "ingress" } else { "egress" })
        .collect();
    flows.sort_unstable();
    Deny {
        id: d.id.clone(),
        flows,
        messages: d.messages.clone(),
        key_exprs: d.key_exprs.clone(),
    }
}

/// The attachment, as the plan carries it (§2.5; v2 §2.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "shape")]
pub enum AttachPlan {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "south-region")]
    SouthRegion {
        /// The region, where the policy names one.
        #[serde(skip_serializing_if = "Option::is_none")]
        region: Option<String>,
        /// The regions, where the policy gives an array (v2 §2.5).
        #[serde(skip_serializing_if = "Option::is_none")]
        regions: Option<Vec<String>>,
        /// The far owners, sorted by their bytes, where the face lists
        /// them (v2 §2.3, 0.40).
        #[serde(skip_serializing_if = "Vec::is_empty")]
        owners: Vec<String>,
        gateway: Gateway,
    },
    /// The near router is in `region`, which the far router holds south
    /// (v2 §2.5): it names the region, and needs no `gateway` block.
    #[serde(rename = "north-region")]
    NorthRegion { region: String },
    /// A far router of the near router's own graph (v2 §2.5).
    #[serde(rename = "router")]
    Router,
    /// A device face's (v2 §2.3): its devices, sorted by their bytes.
    #[serde(rename = "device")]
    Device { devices: Vec<String> },
}

impl AttachPlan {
    /// Whether the far side is a router (§2.5; v2 §2.5): a south region's,
    /// the one that holds the near router's region south, or one of the
    /// near router's own graph. It learns of a queryable only from a
    /// declaration (§2.5).
    #[must_use]
    pub fn far_is_router(&self) -> bool {
        matches!(
            self,
            Self::SouthRegion { .. } | Self::NorthRegion { .. } | Self::Router
        )
    }

    /// The south regions the near router holds for the face, in the
    /// policy's order; none for any other shape.
    #[must_use]
    pub fn south_regions(&self) -> Vec<&str> {
        match self {
            Self::SouthRegion {
                region, regions, ..
            } => region
                .iter()
                .chain(regions.iter().flatten())
                .map(String::as_str)
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// A listed owner of state's tombstone window floor (§2.11): under a
/// link.v2 policy, an owner of state whose deletes only a tombstone proves
/// ([`Res::tombstone_only`], v2 §2.11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Window {
    pub service: String,
    pub min_s: u64,
}

/// A listed service's liveness evidence across the face (§2.12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Liveness {
    pub service: String,
    pub evidence: Vec<String>,
}

/// One face's plan (§2.3).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FacePlan {
    pub name: String,
    pub far: Far,
    pub attach: AttachPlan,
    pub deny: Vec<Deny>,
    pub downsampling: Option<Downsampling>,
    /// A link.v2 face's local limits (v2 §2.24), a downsampling item of its
    /// own, `<face>:local`, whose keys are never namespaced. Absent for a
    /// face that states none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<Downsampling>,
    pub windows: Vec<Window>,
    pub liveness: Vec<Liveness>,
    /// A link.v2 face's reply timeout, the deployment's word to every
    /// caller across it (v2 §2.18); absent for a `link.v1` face.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_timeout_ms: Option<u64>,
    /// A link.v2 face's listed frames that cross it, each at its cadence,
    /// sorted by name: the deployment's word to the far side (v2 §2.7,
    /// §2.18). Absent for a face with no `frames`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frames: Option<Vec<ListedFrame>>,
    /// A link.v2 face's `clocks_agree`, the deployment's word to every
    /// reader across it (v2 §2.22): present, and `true`, only where the
    /// face states it true.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub clocks_agree: bool,
    /// The trunk's plan (v2 §2.23), on the one face of a policy with a
    /// `[trunk]`: the face's denies, each with its flows reversed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trunk: Option<TrunkPlan>,
    pub findings: Vec<Finding>,
    /// What crosses the face, by name (§0): each resource of a listed
    /// interface whose pushes cross, overlapped ones set aside, each
    /// crossing heartbeat as `freshness.v2/stream/heartbeat/<iface>`
    /// (§2.9), and, on a link.v2 face, the `link` class's owner heartbeat
    /// key as `freshness.v2/stream/heartbeats/link` where it crosses (v2
    /// §2.9). A tool's scope across the face is read from it (observer
    /// §7.5). No router block carries it, so it is never serialized.
    #[serde(skip)]
    pub crossing: BTreeSet<String>,
    /// What a link.v2 face carries in a day in which nothing happens
    /// (#1276): a tool's arithmetic over v2 §2.16, which no router block
    /// carries, so it is never serialized here. `None` on a `link.v1` face,
    /// whose policy states no transport.
    #[serde(skip)]
    pub idle: Option<Idle>,
}

impl FacePlan {
    /// Whether resource `token`/`template` of `iface` crosses the face.
    #[must_use]
    pub fn crosses(&self, iface: &str, token: KindToken, template: &Template) -> bool {
        self.crossing
            .contains(&format!("{iface}/{}/{}", token.as_str(), template.as_str()))
    }

    /// Whether the heartbeat covering `iface` crosses the face (§2.9).
    #[must_use]
    pub fn heartbeat_crosses(&self, iface: &str) -> bool {
        self.crossing.contains(&heartbeat_name(iface))
    }

    /// Whether the owner heartbeat key of `class` crosses the face: the
    /// `link` class's on a link.v2 face a listed interface's heartbeat
    /// crosses (v2 §2.9), the `host` class's never, and neither on a
    /// `link.v1` face (§2.9).
    #[must_use]
    pub fn owner_heartbeat_crosses(&self, class: crate::heartbeat::Class) -> bool {
        self.crossing.contains(&owner_heartbeat_name(class))
    }
}

/// A heartbeat's name in a plan, `freshness.v2/stream/heartbeat/<iface>`.
fn heartbeat_name(iface: &str) -> String {
    format!("{}/stream/heartbeat/{iface}", freshness::PROFILE_V2)
}

/// An owner heartbeat key's name in a plan,
/// `freshness.v2/stream/heartbeats/<class>` (v2 §2.9).
#[must_use]
pub fn owner_heartbeat_name(class: crate::heartbeat::Class) -> String {
    format!("{}/stream/heartbeats/{class}", freshness::PROFILE_V2)
}

/// A listed frame that crosses, as the plan carries it (v2 §2.18).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListedFrame {
    /// Its name (§0).
    pub resource: String,
    #[serde(flatten)]
    pub cadence: FrameCadence,
}

/// What [`plan_face`] found that the policy's other faces need: the
/// resources crossing it, the exposed frames it leaves unlisted, and the
/// interfaces with something crossing it (v2 §2.7, §2.18).
#[derive(Debug, Default)]
struct FaceFacts {
    crossing: BTreeSet<String>,
    unlisted: BTreeSet<String>,
    ifaces: BTreeSet<String>,
}

/// A resource's name in a plan, `<iface>/<token>/<template>` (§0).
fn res_name(iface: &str, r: &Res) -> String {
    format!("{iface}/{}/{}", r.token.as_str(), r.template.as_str())
}

/// Derives each face's plan (§2.3), faces sorted by name; or the
/// deployment's errors, which refuse it.
pub fn plan(policy: &FacePolicy, deployment: &Deployment) -> Result<Vec<FacePlan>, Vec<Finding>> {
    let mut errors = Vec::new();
    let mut listed: BTreeSet<&str> = BTreeSet::new();
    // The listed services and the devices, each read alike (v2 §2.5): a
    // device is named in the deployment by its address, and a device the
    // deployment names none for is `service_unknown` there (v2 §2.3).
    let services = policy.owners();
    for s in &services {
        match deployment.implements.get(s.key) {
            None => errors.push(Finding::new(Code::ServiceUnknown, None, s.key)),
            Some(ifaces) => {
                for i in ifaces {
                    if deployment
                        .interfaces
                        .get(i)
                        .is_some_and(|revs| !revs.is_empty())
                    {
                        listed.insert(i);
                    } else {
                        errors.push(Finding::new(Code::ContractUnknown, None, i.clone()));
                    }
                    // An owner on a first hop implements neither (v2 §2.5,
                    // core §8.1).
                    if let Some(face) = s.device_face
                        && (i == ARCHIVE || deployment.governed.contains(i))
                    {
                        errors.push(Finding::new(Code::PresenceRequired, Some(face), i.clone()));
                    }
                }
            }
        }
    }
    // A face's local keys are outside zk2 under the namespace too (v2
    // §2.24), which the policy does not state.
    if !deployment.namespace.is_empty() {
        for (name, face) in &policy.faces {
            let keys: BTreeSet<&String> = face
                .local
                .deny
                .iter()
                .chain(face.local.limit.keys())
                .collect();
            for k in keys {
                if may_be_zk2(k, &deployment.namespace) {
                    errors.push(Finding::new(Code::LocalInZk2, Some(name), k.clone()));
                }
            }
        }
    }
    // No rule keeps its last value on a zenoh without the option (v2
    // §2.24). A policy that was read has been told so already: this holds
    // for one built by hand.
    for (name, face) in &policy.faces {
        for key in unkept(&face.local, policy.binding) {
            errors.push(Finding::new(Code::KeepLastUnsupported, Some(name), key));
        }
    }
    // A face the near router opens binds no user name (v2 §2.5): refused
    // under `deny`, where the far principal's grants would bind nothing, and
    // warned of under `allow`, where its denies hold through the face's
    // subject and nobody across the face is authenticated.
    let mut unauthenticated: BTreeSet<&str> = BTreeSet::new();
    for (name, face) in &policy.faces {
        let user = face.far.names().any(|n| deployment.users.contains(n));
        if face.opens == Opens::Near && user {
            if deployment.default_allow {
                unauthenticated.insert(name.as_str());
            } else {
                errors.push(Finding::new(Code::NearOpensUser, Some(name), "opens"));
            }
        }
    }
    // A trunk's subject is selected by its link protocols alone, and under
    // `deny` it would have to be granted its side's whole traffic (v2
    // §2.23).
    if policy.trunk.is_some() && !deployment.default_allow {
        errors.push(Finding::new(Code::TrunkUnderDeny, None, "trunk"));
    }
    if !errors.is_empty() {
        sort_findings(&mut errors);
        return Err(errors);
    }
    // Each listed interface read once across its revisions (§2.3).
    let view: View = listed
        .iter()
        .map(|i| ((*i).to_owned(), merge(&deployment.interfaces[*i])))
        .collect();
    let v2 = policy.profile == Profile::V2;
    // link.v2's contract side, read per revision given (v2 §2.17).
    if v2 {
        for i in &listed {
            for r in deployment.interfaces[*i].iter().flatten() {
                let e = exposure(kind_of(r.token), &r.annotations);
                if packed_required(r.link_v2, r.token, &e, r.packed) {
                    errors.push(Finding::new(Code::PackedRequired, None, res_name(i, r)));
                }
            }
        }
    }
    let mut faces: Vec<(FacePlan, FaceFacts)> = policy
        .faces
        .iter()
        .map(|(name, face)| {
            plan_face(
                policy,
                deployment,
                &view,
                &services,
                &listed,
                name,
                face,
                &mut errors,
            )
        })
        .collect();
    for (p, _) in &mut faces {
        if unauthenticated.contains(p.name.as_str()) {
            p.findings.push(Finding::new(
                Code::NearOpensUnauthenticated,
                Some(&p.name),
                "opens",
            ));
        }
        // Several far principals, one of which no session over the face can
        // be told by (v2 §2.5, 0.46).
        for name in far_shared(&policy.faces[&p.name], &deployment.users) {
            p.findings
                .push(Finding::new(Code::FarShared, Some(&p.name), name));
        }
        sort_findings(&mut p.findings);
    }
    if v2 {
        // An exposed frame no face lets across (v2 §2.7).
        let crossing: BTreeSet<String> = faces
            .iter()
            .flat_map(|(_, f)| f.crossing.iter().cloned())
            .collect();
        for (p, f) in &mut faces {
            for n in f.unlisted.iter().filter(|n| !crossing.contains(*n)) {
                p.findings
                    .push(Finding::new(Code::FrameUnlisted, Some(&p.name), n.clone()));
            }
            sort_findings(&mut p.findings);
        }
        // Every crossing revision is one the far side can decode (v2 §2.18).
        if let Some(cat) = &deployment.catalog {
            let ifaces: BTreeSet<&String> = faces.iter().flat_map(|(_, f)| &f.ifaces).collect();
            for i in ifaces {
                let Ok(id) = i.parse::<crate::grammar::IfaceId>() else {
                    continue;
                };
                for fp in deployment.fingerprints.get(i).into_iter().flatten() {
                    if cat.index_of(&id, fp).is_none() {
                        errors.push(Finding::new(
                            Code::CatalogMissing,
                            None,
                            format!("{i}@{fp}"),
                        ));
                    }
                }
            }
        }
    }
    if !errors.is_empty() {
        sort_findings(&mut errors);
        return Err(errors);
    }
    // The trunk carries its one face's denies, reversed (v2 §2.23).
    if let Some(trunk) = &policy.trunk {
        for (p, _) in &mut faces {
            p.trunk = Some(TrunkPlan {
                link_protocols: trunk.link_protocols.clone(),
                deny: p.deny.iter().map(reversed).collect(),
            });
        }
    }
    Ok(faces.into_iter().map(|(p, _)| p).collect())
}

/// Each listed interface's resources across its revisions, and the ones
/// they disagree on ([`merge`]).
type View = BTreeMap<String, (Vec<Res>, BTreeSet<usize>)>;

/// What a face's refused calls name among the operations of the interfaces
/// in `view` (v2 §2.9): each entry that names none, and the name of each
/// operation named that allows fan-out.
fn calls_named(refused: &RefuseCalls, view: &View) -> (BTreeSet<String>, BTreeSet<String>) {
    let operations = || {
        view.iter().flat_map(|(i, (resources, _))| {
            resources
                .iter()
                .filter(|r| r.token == KindToken::Op)
                .map(move |r| (i.as_str(), r))
        })
    };
    let (mut unknown, mut fan_out) = (BTreeSet::new(), BTreeSet::new());
    match refused {
        RefuseCalls::None => {}
        RefuseCalls::All => fan_out.extend(
            operations()
                .filter(|(_, r)| r.fans_out)
                .map(|(i, r)| res_name(i, r)),
        ),
        RefuseCalls::Named(entries) => {
            for entry in entries {
                let (iface, path) = entry.split_once('/').unwrap_or((entry, ""));
                let mut named = false;
                for (i, r) in operations() {
                    if i == iface && call_names(path, &r.template) {
                        named = true;
                        if r.fans_out {
                            fan_out.insert(res_name(i, r));
                        }
                    }
                }
                if !named {
                    unknown.insert(entry.clone());
                }
            }
        }
    }
    (unknown, fan_out)
}

#[allow(clippy::too_many_arguments)]
fn plan_face(
    policy: &FacePolicy,
    deployment: &Deployment,
    view: &View,
    services: &[Owner<'_>],
    listed: &BTreeSet<&str>,
    name: &str,
    face: &Face,
    errors: &mut Vec<Finding>,
) -> (FacePlan, FaceFacts) {
    let mut findings = Vec::new();
    let mut facts = FaceFacts::default();
    let v2 = policy.profile == Profile::V2;
    let resources_of = |iface: &str| -> &[Res] { &view[iface].0 };
    // A put of a payload in one batch, with its allowance (§2.8, #1136): at
    // the transport's sequence width, or zenoh's default, 32 bits, for a
    // link.v1 policy, which states none.
    let sequence = policy.transport.map_or(Sequence::Bit32, |t| t.sequence);
    let fits = |payload: u64, qos: PutQos| {
        fits_batch(
            payload,
            face.batch_bytes,
            qos,
            sequence,
            &face.link_protocols,
        )
    };
    // Whether each resource of each listed interface crosses (§2.7; v2
    // §2.7, §2.8).
    let crossing_of = |iface: &str, r: &Res| {
        let e = exposure(kind_of(r.token), &r.annotations);
        if v2 {
            let name = res_name(iface, r);
            let listed = if r.token == KindToken::Events {
                face.events.as_ref().map(|l| l.contains(&name))
            } else {
                face.frames.as_ref().map(|f| f.contains_key(&name))
            };
            crossing_v2(r.token, r.shape(), &e, face.expose, listed)
        } else {
            crossing(r.token, r.template.has_params(), &e, face.expose)
        }
    };
    // A listed frame's entry names a frame resource of a listed interface
    // (v2 §2.7).
    for entry in face.frames.iter().flat_map(BTreeMap::keys) {
        let known = listed.iter().any(|i| {
            resources_of(i)
                .iter()
                .any(|r| r.frame.is_some() && &res_name(i, r) == entry)
        });
        if !known {
            errors.push(Finding::new(Code::FrameUnknown, Some(name), entry.clone()));
        }
    }
    // A listed event's entry names an event resource of a listed
    // interface (v2 §2.7).
    for entry in face.events.iter().flatten() {
        let known = listed.iter().any(|i| {
            resources_of(i)
                .iter()
                .any(|r| r.token == KindToken::Events && &res_name(i, r) == entry)
        });
        if !known {
            errors.push(Finding::new(Code::EventUnknown, Some(name), entry.clone()));
        }
    }
    // An entry of `refuse_calls` names an operation of a listed interface,
    // whose owner is near. One of `refuse_calls_out` names an operation of
    // any interface given, since its owner is on the far side, which the
    // policy may not list (v2 §2.9). One either names that fans out is said.
    let (mut unknown, mut refused_fan_out) = calls_named(&face.refuse_calls, view);
    if face.refuse_calls_out != RefuseCalls::None {
        let given: View = deployment
            .interfaces
            .iter()
            .map(|(i, revisions)| (i.clone(), merge(revisions)))
            .collect();
        let (u, f) = calls_named(&face.refuse_calls_out, &given);
        unknown.extend(u);
        refused_fan_out.extend(f);
    }
    errors.extend(
        unknown
            .into_iter()
            .map(|entry| Finding::new(Code::CallUnknown, Some(name), entry)),
    );
    findings.extend(
        refused_fan_out
            .into_iter()
            .map(|at| Finding::new(Code::CallFansOut, Some(name), at)),
    );
    for iface in listed {
        let (resources, disagree) = &view[*iface];
        for (i, r) in resources.iter().enumerate() {
            match crossing_of(iface, r).reason {
                Reason::Templated => findings.push(Finding::new(
                    Code::TemplatedExposure,
                    Some(name),
                    res_name(iface, r),
                )),
                Reason::Timed => findings.push(Finding::new(
                    Code::TimedDownsampled,
                    Some(name),
                    res_name(iface, r),
                )),
                // An unlisted frame is warned of (v2 §2.7); an unlisted
                // event is not.
                Reason::Unlisted if r.frame.is_some() => {
                    facts.unlisted.insert(res_name(iface, r));
                }
                _ => {}
            }
            if face.expose == Expose::Link && disagree.contains(&i) {
                findings.push(Finding::new(
                    Code::ExposureDisagrees,
                    Some(name),
                    res_name(iface, r),
                ));
            }
        }
    }

    // `zk` whole, or a device face's carve (v2 §2.6), then `adv` and
    // `admin`.
    let mut deny = if face.attach.is_device() {
        zk_carve()
    } else if v2 {
        vec![plane("zk", ZK_DENY_V2)]
    } else {
        vec![plane("zk", ZK_DENY)]
    };
    // link.v2 spells `adv` as wide as `zk`, on a device face too (0.43).
    let adv = if v2 { ADV_DENY_V2 } else { ADV_DENY };
    deny.extend([plane("adv", adv), plane("admin", ADMIN_DENY)]);
    // The deployment's own keys (v2 §2.24), beside the other families the
    // face denies whole.
    if !face.local.deny.is_empty() {
        deny.push(Deny {
            key_exprs: face.local.deny.iter().cloned().collect(),
            ..plane(LOCAL, "")
        });
    }
    // Each template of a device's interface that declares `epoch`, on the
    // device's own face (v2 §2.5).
    for s in services.iter().filter(|s| s.device_face == Some(name)) {
        for iface in &deployment.implements[s.key] {
            for r in resources_of(iface).iter().filter(|r| r.epoch.is_some()) {
                findings.push(Finding::new(
                    Code::EpochOnDevice,
                    Some(name),
                    res_name(iface, r),
                ));
            }
        }
    }
    // The name (§0) of every overlapped resource.
    let mut overlapped: BTreeSet<String> = BTreeSet::new();
    // Each token's denies, computed with every stream last: a heartbeat
    // crosses where a collection it covers crosses, overlapped ones set
    // aside (§2.9), so the state tokens are carved first.
    let mut by_token: BTreeMap<usize, Vec<Deny>> = BTreeMap::new();
    let mut heartbeat_crosses: BTreeMap<String, bool> = BTreeMap::new();
    let order = [2usize, 3, 4, 0, 1];
    for t in order {
        let token = PUSH_TOKENS[t];
        if token == KindToken::Stream {
            heartbeat_crosses = heartbeats_of(deployment, listed, view, &|i: &str, r: &Res| {
                crossing_of(i, r).crosses() && !overlapped.contains(&res_name(i, r))
            });
        }
        // The listed interfaces' templates of the token, and, for
        // streams, each covered interface's heartbeat as a template of
        // `freshness.v2` of its own, in place of the profile's own
        // templated one (§2.9).
        // Each template with its own heartbeat's crossing, paired as one:
        // an interface id is a plain chunk, so every one parses, and one
        // that did not would drop out whole, never shift a pairing.
        let mut pseudo: Vec<(Template, bool)> = if token == KindToken::Stream {
            heartbeat_crosses
                .iter()
                .filter_map(|(i, crosses)| {
                    Template::parse(&format!("heartbeat/{i}"))
                        .ok()
                        .map(|t| (t, *crosses))
                })
                .collect()
        } else {
            Vec::new()
        };
        // The owner heartbeat keys with them (§2.9, v2 §2.9), whichever
        // revision of `freshness.v2`'s contract is given, and where none
        // is. A `link.v1` face lets neither class's cross, so the carve
        // holds the template `heartbeats/{class}`. A link.v2 face holds
        // the two keys: the `link` class's crosses exactly when a listed
        // interface's heartbeat does, the `host` class's never.
        if !pseudo.is_empty() {
            let link = heartbeat_crosses.values().any(|c| *c);
            let owner: Vec<(String, bool)> = if v2 {
                crate::heartbeat::Class::ALL
                    .into_iter()
                    .map(|c| {
                        (
                            format!("heartbeats/{c}"),
                            link && c == crate::heartbeat::Class::Link,
                        )
                    })
                    .collect()
            } else {
                vec![(crate::heartbeat::OWNER_RESOURCE.to_owned(), false)]
            };
            pseudo.extend(
                owner
                    .into_iter()
                    .filter_map(|(t, crosses)| Template::parse(&t).ok().map(|t| (t, crosses))),
            );
        }
        let mut groups: BTreeMap<String, Vec<Item<'_>>> = BTreeMap::new();
        for iface in listed {
            if !pseudo.is_empty() && *iface == freshness::PROFILE_V2 {
                continue;
            }
            groups.insert(
                (*iface).to_owned(),
                resources_of(iface)
                    .iter()
                    .filter(|r| r.token == token)
                    .map(|r| Item {
                        template: &r.template,
                        crosses: crossing_of(iface, r).crosses(),
                    })
                    .collect(),
            );
        }
        if !pseudo.is_empty() {
            groups.insert(
                freshness::PROFILE_V2.to_owned(),
                pseudo
                    .iter()
                    .map(|(template, crosses)| Item {
                        template,
                        crosses: *crosses,
                    })
                    .collect(),
            );
        }
        let any = groups.values().flatten().any(|i| i.crosses);
        if !any {
            by_token.insert(
                t,
                vec![push_deny(
                    token.as_str().to_owned(),
                    vec![format!("zk2/*/*/*/{}/**", token.as_str())],
                )],
            );
            continue;
        }
        let mut denies = Vec::new();
        for (iface, items) in &groups {
            let root = format!("zk2/*/*/{iface}/{}", token.as_str());
            let keys = if items.iter().any(|i| i.crosses) {
                let (keys, exact) = carve(&root, items);
                for c in items.iter().filter(|i| i.crosses) {
                    let hit = exact.iter().any(|&t| {
                        let t = items[t].template;
                        t.overlaps(c.template) && c.template.precedence(t) == Ordering::Greater
                    });
                    if hit {
                        let at = format!("{iface}/{}/{}", token.as_str(), c.template.as_str());
                        overlapped.insert(at.clone());
                        findings.push(Finding::new(Code::CarveOutOverlap, Some(name), at));
                    }
                }
                keys
            } else {
                vec![format!("{root}/**")]
            };
            if !keys.is_empty() {
                denies.push(push_deny(format!("{}:{iface}", token.as_str()), keys));
            }
        }
        by_token.insert(t, denies);
    }
    deny.extend(by_token.into_values().flatten());
    // The calls the face refuses (v2 §2.9), after every push deny: queries
    // arriving across it, then those that would leave over it.
    for (id, flow, refused) in [
        ("calls", "ingress", &face.refuse_calls),
        ("calls_out", "egress", &face.refuse_calls_out),
    ] {
        let key_exprs = refused.key_exprs();
        if !key_exprs.is_empty() {
            deny.push(Deny {
                id: id.to_owned(),
                flows: vec![flow],
                messages: vec!["query"],
                key_exprs,
            });
        }
    }

    // The resources that cross, overlapped ones set aside.
    let crosses = |iface: &str, r: &Res| {
        crossing_of(iface, r).crosses() && !overlapped.contains(&res_name(iface, r))
    };

    // Downsampling (§2.8), the interval against the horizon (§2.12). A
    // device's stream is never downsampled on its own face, where its puts
    // arrive (v2 §2.8).
    let mut rules = Vec::new();
    if let Some(freq) = face.freq() {
        for s in services.iter().filter(|s| s.own_face() != Some(name)) {
            for iface in &deployment.implements[s.key] {
                for r in resources_of(iface) {
                    // A frame is never downsampled (§2.8).
                    if is_stream(r.token) && r.frame.is_none() && crosses(iface, r) {
                        rules.push(Rule {
                            key_expr: format!(
                                "zk2/{}/{iface}/{}/{}",
                                s.address,
                                r.token.as_str(),
                                r.template.as_str()
                            ),
                            freq,
                            // A stream's rule never keeps its last sample:
                            // each stands alone (v2 §2.24, core §2.1).
                            keep_last: false,
                        });
                    }
                }
            }
        }
        rules.sort_by(|a, b| a.key_expr.cmp(&b.key_expr));
        rules.dedup_by(|a, b| a.key_expr == b.key_expr);
        for iface in listed {
            for r in resources_of(iface) {
                if r.frame.is_some() {
                    continue;
                }
                if let (true, Some(ttl), Some(n)) = (
                    is_stream(r.token) && crosses(iface, r),
                    horizon(r).ttl(),
                    face.interval_s,
                ) && u128::from(n) * 2 > u128::from(ttl.as_secs())
                {
                    findings.push(Finding::new(
                        Code::IntervalOverHorizon,
                        Some(name),
                        res_name(iface, r),
                    ));
                }
            }
        }
    }
    // A crossing frame resource (§2.8, §2.12): its own cadence, against
    // the face's interval, its batch and its horizon, and its history. A
    // listed frame's cadence is its entry's `every_s` (v2 §2.8).
    let mut listed_frames = Vec::new();
    let mut cadences: Vec<u64> = Vec::new();
    for iface in listed {
        for r in resources_of(iface) {
            let Some(f) = r.frame.filter(|_| crosses(iface, r)) else {
                continue;
            };
            let at = || res_name(iface, r);
            let entry = face.frames.as_ref().and_then(|l| l.get(&at())).copied();
            let cadence_ms = entry.map_or(f.interval_ms, |e| Some(e.every_s * 1000));
            cadences.extend(cadence_ms);
            if let Some(e) = entry {
                listed_frames.push(ListedFrame {
                    resource: at(),
                    cadence: e,
                });
                // The owner may write full records more often than its contract says,
                // never less (v2 §2.7).
                if let Some(k) = e.keyframe_s
                    && u128::from(k) > u128::from(f.keyframe_every) * u128::from(e.every_s)
                {
                    errors.push(Finding::new(Code::KeyframeUnreachable, Some(name), at()));
                }
            }
            if let (Some(i), Some(n)) = (cadence_ms, face.interval_s)
                && u128::from(i) < u128::from(n) * 1000
            {
                findings.push(Finding::new(Code::FrameOverInterval, Some(name), at()));
            }
            // Its largest frame, with what zenoh writes beside it, in one
            // batch (§2.8, #1136).
            if f.largest_bytes.is_some_and(|b| !fits(b, r.qos())) {
                findings.push(Finding::new(Code::FrameOverBatch, Some(name), at()));
            }
            if r.history {
                findings.push(Finding::new(Code::HistoryOnFrame, Some(name), at()));
            }
            if let (Some(ttl), Some(i)) = (horizon(r).ttl(), cadence_ms)
                && u128::from(i) * 2 > ttl.as_millis()
            {
                findings.push(Finding::new(Code::IntervalOverHorizon, Some(name), at()));
            }
            if let (true, Some(ttl), Some(h)) = (v2, horizon(r).ttl(), face.horizon_s)
                && ttl.as_secs() < h
            {
                findings.push(Finding::new(Code::HorizonUnderFace, Some(name), at()));
            }
        }
    }
    // What crosses, by name: a tool's scope across the face (observer
    // §7.5).
    let mut crossing: BTreeSet<String> = listed
        .iter()
        .flat_map(|iface| {
            resources_of(iface)
                .iter()
                .filter(|r| crosses(iface, r))
                .map(|r| res_name(iface, r))
        })
        .collect();
    crossing.extend(
        heartbeat_crosses
            .iter()
            .filter(|(_, c)| **c)
            .map(|(i, _)| heartbeat_name(i)),
    );
    // The `link` class's owner heartbeat key crosses a link.v2 face exactly
    // when a listed interface's heartbeat does (v2 §2.9).
    let owner_link = v2 && heartbeat_crosses.values().any(|c| *c);
    let owner_at = || owner_heartbeat_name(crate::heartbeat::Class::Link);
    if owner_link {
        crossing.insert(owner_at());
    }
    // What else link.v2 weighs of each crossing resource (v2 §2.3, §2.16).
    if v2 {
        // The horizons of what crosses, in seconds (v2 §2.22): each
        // crossing resource's, each crossing heartbeat's, and the owner
        // heartbeat's.
        let mut horizons: Vec<u64> = Vec::new();
        for iface in listed {
            for r in resources_of(iface).iter().filter(|r| crosses(iface, r)) {
                facts.crossing.insert(res_name(iface, r));
                facts.ifaces.insert((*iface).to_owned());
                horizons.extend(horizon(r).ttl().map(|t| t.as_secs()));
                if !r.packed {
                    findings.push(Finding::new(
                        Code::NotPacked,
                        Some(name),
                        res_name(iface, r),
                    ));
                }
                if r.block && r.longest_bytes.is_some_and(|b| !fits(b, r.qos())) {
                    findings.push(Finding::new(
                        Code::BlockOverBatch,
                        Some(name),
                        res_name(iface, r),
                    ));
                }
            }
        }
        // A crossing heartbeat: its horizon, the shortest of its
        // collections', and its period, half that (`freshness.v2` §2.4).
        for (iface, crosses) in &heartbeat_crosses {
            if !crosses {
                continue;
            }
            facts.ifaces.insert(iface.clone());
            let Some(ttl) = heartbeat_horizon(view, iface) else {
                continue;
            };
            cadences.push(ttl.as_secs() * 500);
            horizons.push(ttl.as_secs());
            if face.horizon_s.is_some_and(|h| ttl.as_secs() < h) {
                findings.push(Finding::new(
                    Code::HorizonUnderFace,
                    Some(name),
                    heartbeat_name(iface),
                ));
            }
        }
        // The `link` owner heartbeat, where it crosses (v2 §2.9, §2.16):
        // one finding of each code for the face, whichever service draws
        // it, since every service's rides the one key.
        if owner_link {
            let (mut under, mut over) = (false, false);
            for s in services {
                let ifaces = &deployment.implements[s.key];
                // A heartbeat of each listed service that implements an
                // interface whose heartbeat crosses: its horizon, the
                // shortest of the service's `link` collections, and its
                // period, half that.
                if ifaces
                    .iter()
                    .any(|i| heartbeat_crosses.get(i.as_str()) == Some(&true))
                    && let Some(ttl) = owner_heartbeat_horizon(view, &heartbeat_crosses, ifaces)
                {
                    cadences.push(ttl.as_secs() * 500);
                    horizons.push(ttl.as_secs());
                    under |= face.horizon_s.is_some_and(|h| ttl.as_secs() < h);
                }
                // Its put is `drop`, and fragments the same: any listed
                // service's longest one against the batch.
                // At its key's QoS, `data` and `drop` (`freshness.v2`).
                over |=
                    owner_heartbeat_longest(view, &heartbeat_crosses, ifaces).is_some_and(|b| {
                        u64::try_from(b)
                            .ok()
                            .is_none_or(|b| !fits(b, PutQos::DATA_DROP))
                    });
            }
            if under {
                findings.push(Finding::new(Code::HorizonUnderFace, Some(name), owner_at()));
            }
            if over {
                findings.push(Finding::new(Code::BlockOverBatch, Some(name), owner_at()));
            }
        }
        // A face that may hold a delivery longer than something crossing
        // it stays fresh, and says no word on the clocks across it (v2
        // §2.22): on arrival the delivery confirms its member, however
        // old. `clocks_agree = false` is a word too, and silences it.
        if !face.clocks_stated
            && horizons
                .iter()
                .min()
                .is_some_and(|h| face.max_outage_s > *h)
        {
            findings.push(Finding::new(
                Code::ClocksUnstated,
                Some(name),
                "clocks_agree",
            ));
        }
        // Data more often than the keep-alive interval spares the uplink
        // its keep-alives; at the interval itself each keep-alive races
        // the next batch, and goes first when that batch is late (v2
        // §2.16, #1108).
        if let (Some(t), Some(c)) = (&policy.transport, cadences.iter().min())
            && u128::from(*c) * u128::from(t.keep_alive) >= u128::from(t.lease_ms)
        {
            findings.push(Finding::new(
                Code::KeepAliveNotSuppressed,
                Some(name),
                TransportKey::KeepAlive.at(),
            ));
        }
    }
    listed_frames.sort_by(|a, b| a.resource.cmp(&b.resource));
    let downsampling = (!rules.is_empty()).then(|| Downsampling {
        id: name.to_owned(),
        link_protocols: face.link_protocols.clone(),
        flows: vec!["egress"],
        messages: vec!["put"],
        rules,
    });
    // The deployment's own limits (v2 §2.24), in an item of their own.
    let limits = (!face.local.limit.is_empty()).then(|| Downsampling {
        id: format!("{name}:{LOCAL}"),
        link_protocols: face.link_protocols.clone(),
        flows: vec!["egress"],
        messages: vec!["put"],
        rules: face
            .local
            .limit
            .iter()
            .map(|(key, limit)| Rule {
                key_expr: key.clone(),
                freq: frequency(limit.interval_s),
                keep_last: limit.keep_last,
            })
            .collect(),
    });

    // Windows (§2.11) and liveness (§2.12).
    let mut windows = Vec::new();
    let mut liveness = Vec::new();
    for s in services {
        let ifaces = &deployment.implements[s.key];
        let resources = || {
            ifaces
                .iter()
                .flat_map(|i| resources_of(i).iter().map(move |r| (i, r)))
        };
        // v2 §2.11 (0.9): a link.v2 policy floors only an owner of state
        // whose deletes only a tombstone proves; link.v1 every owner of
        // state.
        if resources().any(|(_, r)| is_state(r.token) && (!v2 || r.tombstone_only)) {
            windows.push(Window {
                service: s.address.clone(),
                min_s: face.max_outage_s,
            });
        }
        let mut evidence: Vec<String> = resources()
            .filter(|(i, r)| crosses(i, r) && horizon(r).ttl().is_some())
            .map(|(i, r)| res_name(i, r))
            .collect();
        // An owner that turns its owner heartbeats on behind a `link.v1`
        // face: none crosses, and an interface they cover sends no
        // heartbeat of its own, so its far readers may hear no confirmation
        // (§2.9, #1145). Once for the service: the plan cannot tell which
        // interfaces its catalog lets them cover.
        if !v2
            && deployment.owner_heartbeats.contains(s.key)
            && ifaces
                .iter()
                .any(|i| heartbeat_crosses.get(i.as_str()) == Some(&true))
        {
            findings.push(Finding::new(Code::OwnerHeartbeatDenied, Some(name), s.key));
        }
        // A crossing heartbeat is evidence too (§2.12): its horizon is the
        // shortest of the collections it covers (`freshness.v2` §2.4).
        evidence.extend(
            ifaces
                .iter()
                .filter(|i| heartbeat_crosses.get(i.as_str()) == Some(&true))
                .map(|i| heartbeat_name(i)),
        );
        // Whichever form the service sends (v2 §2.9): where the `link`
        // key crosses, it is evidence of each service that implements an
        // interface whose heartbeat crosses.
        if owner_link
            && ifaces
                .iter()
                .any(|i| heartbeat_crosses.get(i.as_str()) == Some(&true))
        {
            evidence.push(owner_at());
        }
        evidence.sort();
        evidence.dedup();
        liveness.push(Liveness {
            service: s.address.clone(),
            evidence,
        });
    }

    sort_findings(&mut findings);
    let plan = FacePlan {
        name: name.to_owned(),
        far: face.far.clone(),
        attach: match &face.attach {
            Attach::Client => AttachPlan::Client,
            Attach::SouthRegion { region } => AttachPlan::SouthRegion {
                region: Some(region.clone()),
                regions: None,
                owners: face.owners.clone(),
                gateway: gateway(region),
            },
            Attach::SouthRegions { regions } => AttachPlan::SouthRegion {
                region: None,
                regions: Some(regions.clone()),
                owners: face.owners.clone(),
                gateway: gateway_of(regions),
            },
            Attach::NorthRegion { region } => AttachPlan::NorthRegion {
                region: region.clone(),
            },
            Attach::Router => AttachPlan::Router,
            Attach::Device { devices } => AttachPlan::Device {
                devices: devices.clone(),
            },
        },
        deny,
        downsampling,
        limits,
        windows,
        liveness,
        reply_timeout_ms: face.reply_timeout_ms,
        frames: face.frames.as_ref().map(|_| listed_frames),
        clocks_agree: face.clocks_agree,
        trunk: None,
        findings,
        crossing,
        idle: policy.transport.as_ref().filter(|_| v2).map(|transport| {
            idle::idle(&idle::Ask {
                view,
                services,
                implements: &deployment.implements,
                name,
                face,
                transport,
                crosses: &crosses,
                heartbeats: &heartbeat_crosses,
            })
        }),
    };
    (plan, facts)
}

fn horizon(r: &Res) -> Horizon {
    freshness::horizon(kind_of(r.token), &r.annotations)
}

/// A heartbeat's horizon: the shortest of the collections of `iface` it
/// covers (`freshness.v2` §2.9).
fn heartbeat_horizon(view: &View, iface: &str) -> Option<std::time::Duration> {
    view.get(iface)?
        .0
        .iter()
        .filter(|r| is_state(r.token))
        .filter_map(|r| horizon(r).ttl())
        .min()
}

/// A resource the plan reads as a collection (core §7.5): a state with a
/// horizon above 0, the revisions read together (§2.3).
fn is_collection(r: &Res) -> bool {
    is_state(r.token) && horizon(r).ttl().is_some()
}

/// Whether the plan reads a collection's class as `link` (`freshness.v2`
/// §2.4): its exposure, the revisions read together (§2.3), so one they
/// disagree on is `host`.
fn is_link(r: &Res) -> bool {
    exposure(kind_of(r.token), &r.annotations) == Exposure::Link
}

/// The interfaces among `ifaces`, one service's, that a `link` owner
/// heartbeat of that service holds a group for (v2 §2.9, §2.16): each one
/// with a heartbeat (`heartbeats`, [`heartbeats_of`]'s) that has a `link`
/// collection, whether or not that collection crosses the face. An owner
/// covers an interface in place of its heartbeat (`freshness.v2` §2.4), so
/// one with no heartbeat has no group.
fn owner_heartbeat_groups<'a>(
    view: &'a View,
    heartbeats: &'a BTreeMap<String, bool>,
    ifaces: &'a [String],
) -> impl Iterator<Item = &'a [Res]> {
    let mut seen = BTreeSet::new();
    ifaces
        .iter()
        .filter(move |i| heartbeats.contains_key(i.as_str()) && seen.insert(i.as_str()))
        .filter_map(|i| view.get(i.as_str()))
        .map(|(resources, _)| resources.as_slice())
        .filter(|rs| rs.iter().any(|r| is_collection(r) && is_link(r)))
}

/// A service's `link` owner heartbeat's horizon (v2 §2.9): the shortest
/// among the `link` collections of its listed interfaces.
fn owner_heartbeat_horizon(
    view: &View,
    heartbeats: &BTreeMap<String, bool>,
    ifaces: &[String],
) -> Option<std::time::Duration> {
    owner_heartbeat_groups(view, heartbeats, ifaces)
        .flatten()
        .filter(|r| is_collection(r) && is_link(r))
        .filter_map(|r| horizon(r).ttl())
        .min()
}

/// A service's longest `link` owner heartbeat, a put's payload in bytes
/// (v2 §2.16): [`ENVELOPE_BYTES`] of envelope, then its body's bits
/// rounded up to whole bytes. `None` for a service with no group.
///
/// ```text
/// body      46 bits (the time, the count of groups), then each group
/// group     14 bits (index, tag) · size · a map bit per collection of the
///           interface · each `link` collection's longest section
/// section   one member: 33 bits; templated, of cardinality c:
///           33 + ⌈log₂(c + 1)⌉ + c, every member live, and the bitmap
/// size      core §7.5's integer over the bits after it: 8 bits below
///           128, 16 below 16,384, and so on
/// ```
fn owner_heartbeat_longest(
    view: &View,
    heartbeats: &BTreeMap<String, bool>,
    ifaces: &[String],
) -> Option<u128> {
    use crate::heartbeat::{GROUPS_BITS, INDEX_BITS, TIME_BITS};
    let mut body = u128::from(TIME_BITS + GROUPS_BITS);
    let mut groups = 0;
    for resources in owner_heartbeat_groups(view, heartbeats, ifaces) {
        let collections = || resources.iter().filter(|r| is_collection(r));
        let sections: u128 = collections().count() as u128
            + collections()
                .filter(|r| is_link(r))
                .map(|r| {
                    crate::heartbeat::longest_section_bits(
                        r.template
                            .has_params()
                            .then(|| r.cardinality.unwrap_or(u64::from(u32::MAX))),
                    )
                })
                .sum::<u128>();
        body += u128::from(INDEX_BITS + 4) + crate::heartbeat::size_bits(sections) + sections;
        groups += 1;
    }
    (groups > 0).then(|| u128::from(ENVELOPE_BYTES) + body.div_ceil(8))
}

/// Each listed interface whose owners send a heartbeat covering it
/// (`freshness.v2` §2.4: a revision uses the profile, and it has a
/// collection, a state with a horizon above 0), and whether that heartbeat
/// crosses the face: where a collection it covers crosses (§2.9). Never
/// downsampled (§2.8): no rule is derived for it.
fn heartbeats_of(
    deployment: &Deployment,
    listed: &BTreeSet<&str>,
    view: &View,
    crosses: &dyn Fn(&str, &Res) -> bool,
) -> BTreeMap<String, bool> {
    let mut out = BTreeMap::new();
    for iface in listed {
        if !deployment.heartbeats.contains(*iface) {
            continue;
        }
        let collections: Vec<&Res> = view[*iface]
            .0
            .iter()
            .filter(|r| is_state(r.token) && horizon(r).ttl().is_some())
            .collect();
        if collections.is_empty() {
            continue;
        }
        out.insert(
            (*iface).to_owned(),
            collections.iter().any(|r| crosses(iface, r)),
        );
    }
    out
}

fn plane(id: &str, key: &str) -> Deny {
    Deny {
        id: id.to_owned(),
        flows: FLOWS.to_vec(),
        messages: MESSAGES.to_vec(),
        key_exprs: vec![key.to_owned()],
    }
}

/// The pairs of core §11.2's Own row, `(flow, message)`: what a far
/// principal's Own grant lets cross a device face on an instance key (v2
/// §2.6). Ingress `put`, `delete`, `declare_queryable`, `reply` and
/// `liveliness_token`; egress `query` and `declare_subscriber`.
pub const OWN_PAIRS: [(&str, &str); 7] = [
    ("ingress", "put"),
    ("ingress", "delete"),
    ("ingress", "declare_queryable"),
    ("ingress", "reply"),
    ("ingress", "liveliness_token"),
    ("egress", "query"),
    ("egress", "declare_subscriber"),
];

/// A device face's `zk` keys (v2 §2.6): every `@zk` form of core §1.1 but
/// the instance subtree, denied on every pair.
pub const ZK_CARVED: [&str; 3] = [
    "zk2/*/*/@zk/alive/**",
    "zk2/*/*/@zk/member/**",
    "zk2/@zk/**",
];

/// The instance subtree a device face lets cross on [`OWN_PAIRS`] alone
/// (v2 §2.6).
pub const ZK_INSTANCE: &str = "zk2/*/*/@zk/instance/**";

/// The messages of `flow` outside core §11.2's Own row, in [`MESSAGES`]'
/// order.
fn outside_own(flow: &str) -> Vec<&'static str> {
    MESSAGES
        .iter()
        .copied()
        .filter(|m| !OWN_PAIRS.contains(&(flow, *m)))
        .collect()
}

/// A device face's three denies in place of `zk` (v2 §2.6): `zk` on the
/// interface tokens, member tokens and contract keys, every pair; and the
/// instance subtree on the eleven pairs outside the Own row, one deny per
/// flow. So an instance key crosses on the Own row's seven pairs alone,
/// and whose instance keys is the far principal's grants' to decide.
#[must_use]
pub fn zk_carve() -> Vec<Deny> {
    let mut out = vec![Deny {
        id: "zk".to_owned(),
        flows: FLOWS.to_vec(),
        messages: MESSAGES.to_vec(),
        key_exprs: ZK_CARVED.iter().map(|k| (*k).to_owned()).collect(),
    }];
    for flow in FLOWS {
        out.push(Deny {
            id: format!("zk:instance:{flow}"),
            flows: vec![flow],
            messages: outside_own(flow),
            key_exprs: vec![ZK_INSTANCE.to_owned()],
        });
    }
    out
}

fn push_deny(id: String, mut key_exprs: Vec<String>) -> Deny {
    key_exprs.sort();
    key_exprs.dedup();
    Deny {
        id,
        flows: FLOWS.to_vec(),
        messages: PUSH_MESSAGES.to_vec(),
        key_exprs,
    }
}

/// The near router's `gateway` block for a far router in `region` (§2.5):
/// its own peers and clients south first, then the region.
#[must_use]
pub fn gateway(region: &str) -> Gateway {
    gateway_of(std::slice::from_ref(&region.to_owned()))
}

/// [`gateway`] for several far routers (v2 §2.5): the near router's own
/// peers and clients south first, then each region a subregion of its
/// own, in the order given.
#[must_use]
pub fn gateway_of(regions: &[String]) -> Gateway {
    let mut south = vec![South {
        filters: vec![Filter {
            modes: vec!["peer".to_owned(), "client".to_owned()],
            region_names: Vec::new(),
        }],
    }];
    south.extend(regions.iter().map(|r| South {
        filters: vec![Filter {
            modes: Vec::new(),
            region_names: vec![r.clone()],
        }],
    }));
    Gateway { south }
}

// ── The carve-out (§2.7) ─────────────────────────────────────────────────

struct Item<'a> {
    template: &'a Template,
    crosses: bool,
}

/// A segment's place in a pattern, and its group.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Seg {
    Lit(String),
    Param,
    Rest,
}

impl Seg {
    fn of(s: &Segment) -> Self {
        match s {
            Segment::Literal(l) => Seg::Lit(l.clone()),
            Segment::Param(_) => Seg::Param,
            Segment::Rest(_) => Seg::Rest,
        }
    }

    fn kind(&self) -> u8 {
        match self {
            Seg::Lit(_) => 0,
            Seg::Param => 1,
            Seg::Rest => 2,
        }
    }

    /// A segment's pattern (§0): `{p}` is `*`, `{p...}` is `*/**`.
    fn pattern(&self) -> &str {
        match self {
            Seg::Lit(l) => l,
            Seg::Param => "*",
            Seg::Rest => "*/**",
        }
    }
}

/// `root`, the prefix's pattern, and `suffix`, with a `**` written once
/// before a `/**` that follows it.
fn key(root: &str, prefix: &[Seg], suffix: &str) -> String {
    let mut k = root.to_owned();
    for s in prefix {
        k.push('/');
        k.push_str(s.pattern());
    }
    k.push_str(suffix);
    while k.contains("/**/**") {
        k = k.replace("/**/**", "/**");
    }
    k
}

/// The carve-out of one interface's templates of one token (§2.7): the
/// denies, and the indices of the templates denied by their own pattern in
/// step 3.3.
fn carve(root: &str, items: &[Item<'_>]) -> (Vec<String>, Vec<usize>) {
    let mut keys = Vec::new();
    let mut exact = Vec::new();
    let all: Vec<usize> = (0..items.len()).collect();
    carve_at(root, items, &[], &all, &mut keys, &mut exact);
    keys.sort();
    keys.dedup();
    (keys, exact)
}

fn carve_at(
    root: &str,
    items: &[Item<'_>],
    prefix: &[Seg],
    here: &[usize],
    keys: &mut Vec<String>,
    exact: &mut Vec<usize>,
) {
    let d = prefix.len();
    let crosses = |i: &usize| items[*i].crosses;
    // 1. Nothing crosses: the subtree.
    if !here.iter().any(crosses) {
        keys.push(key(root, prefix, "/**"));
        return;
    }
    // 2. Everything crosses.
    if here.iter().all(crosses) {
        return;
    }
    let segs = |i: usize| items[i].template.segments();
    let (equal, longer): (Vec<usize>, Vec<usize>) = here.iter().partition(|&&i| segs(i).len() == d);
    // 3.1 The template equal to the prefix.
    if equal.iter().any(|i| !crosses(i)) {
        keys.push(key(root, prefix, ""));
    }
    // 3.2 Nothing longer crosses.
    if !longer.iter().any(crosses) {
        keys.push(key(root, prefix, "/*/**"));
        return;
    }
    // 3.3 More than one kind of next segment: template by template.
    let kinds: BTreeSet<u8> = longer
        .iter()
        .map(|&i| Seg::of(&segs(i)[d]).kind())
        .collect();
    if kinds.len() > 1 {
        for &i in &longer {
            if !items[i].crosses {
                let pattern: Vec<Seg> = segs(i).iter().map(Seg::of).collect();
                keys.push(key(root, &pattern, ""));
                exact.push(i);
            }
        }
        return;
    }
    // 3.4 Group by the next segment.
    let mut groups: BTreeMap<Seg, Vec<usize>> = BTreeMap::new();
    for &i in &longer {
        groups.entry(Seg::of(&segs(i)[d])).or_default().push(i);
    }
    for (seg, group) in groups {
        let mut p = prefix.to_vec();
        p.push(seg);
        carve_at(root, items, &p, &group, keys, exact);
    }
}

// ── Windows (§2.11) ──────────────────────────────────────────────────────

/// Each listed owner of state whose configured window (`windows`, by
/// address; [`DEFAULT_WINDOW_S`] when absent) is below a face's outage
/// (§2.11). Under a link.v2 policy, only an owner of state whose deletes
/// only a tombstone proves (v2 §2.11, [`Res::tombstone_only`]).
#[must_use]
pub fn check_windows(
    policy: &FacePolicy,
    deployment: &Deployment,
    windows: &BTreeMap<String, u64>,
) -> Vec<Finding> {
    let mut out = Vec::new();
    // The listed services and the devices (v2 §2.5).
    for s in policy.owners() {
        let Some(ifaces) = deployment.implements.get(s.key) else {
            continue;
        };
        // v2 §2.11 (0.9): under link.v2, only state whose deletes only a
        // tombstone proves, in any revision given.
        let v2 = policy.profile == Profile::V2;
        let owns_state = ifaces.iter().any(|i| {
            deployment.interfaces.get(i).is_some_and(|revs| {
                revs.iter()
                    .flatten()
                    .any(|r| is_state(r.token) && (!v2 || r.tombstone_only))
            })
        });
        if !owns_state {
            continue;
        }
        let addr = s.address;
        let w = windows.get(&addr).copied().unwrap_or(DEFAULT_WINDOW_S);
        for (name, face) in &policy.faces {
            if w < face.max_outage_s {
                out.push(Finding::new(
                    Code::WindowUnderOutage,
                    Some(name),
                    addr.clone(),
                ));
            }
        }
    }
    sort_findings(&mut out);
    out
}

// ── A router's block (§2.15) ─────────────────────────────────────────────

/// One deny of a router's block, as read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlockDeny {
    pub flows: Vec<String>,
    pub messages: Vec<String>,
    pub key_exprs: Vec<String>,
}

/// One downsampling rule of a router's block, as read.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockRule {
    pub key_expr: String,
    pub freq: f64,
    /// The rule's `keep_last`, `None` where the file does not name it (v2
    /// §2.15, 0.49): a zenoh without the option refuses a file that does,
    /// whatever it says.
    pub keep_last: Option<bool>,
}

/// zenoh's `default_permission`, as a router's block runs it (core §11.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Posture {
    Deny,
    Allow,
}

/// One subject of a router's block, as read (§2.4, §2.15): zenoh 1.10.1's
/// `AclConfigSubjects`. A session matches it when it matches every property
/// the subject names, and one value of each.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlockSubject {
    pub id: String,
    pub usernames: Vec<String>,
    pub cert_common_names: Vec<String>,
    /// `None` when the subject names no link protocol: it selects every one.
    /// An empty list, which zenoh 1.10.1 refuses to load (§2.15, 0.4), is
    /// read as `None`.
    pub link_protocols: Option<Vec<String>>,
    pub interfaces: Vec<String>,
    pub zids: Vec<String>,
}

impl BlockSubject {
    /// Whether it is bound to a principal: a user name or a CN.
    fn bound(&self) -> bool {
        !self.usernames.is_empty() || !self.cert_common_names.is_empty()
    }

    /// The link protocols it names; `None` for every one, an empty list
    /// included.
    fn protocols(&self) -> Option<&[String]> {
        self.link_protocols.as_deref().filter(|p| !p.is_empty())
    }

    /// Whether it selects the link protocol `p`.
    fn selects(&self, p: &str) -> bool {
        self.protocols().is_none_or(|l| l.iter().any(|x| x == p))
    }

    /// Whether it can match a session over `face` (§2.15): its link
    /// protocols are absent or name one of the face's. Interfaces and zids
    /// keep no session off a face: a zid is unauthenticated (core §11.3),
    /// and a face's link may report an interface.
    fn on_face(&self, face: &Face) -> bool {
        self.protocols()
            .is_none_or(|l| l.iter().any(|x| face.link_protocols.contains(x)))
    }

    /// Whether it is the far principal's (§2.15, 0.4, 0.5): it names `far`
    /// alone in one of its two lists, and nothing in the other. zenoh
    /// matches one value of each property a subject names, so a subject
    /// naming user names and CNs matches only a session presenting one of
    /// each (measured, 0.5, F-121), which the block cannot attribute to one
    /// principal.
    fn far_alone(&self, far: &str) -> bool {
        let only = |v: &[String]| !v.is_empty() && v.iter().all(|x| x == far);
        match (self.usernames.is_empty(), self.cert_common_names.is_empty()) {
            (false, true) => only(&self.usernames),
            (true, false) => only(&self.cert_common_names),
            _ => false,
        }
    }

    /// Whether it is one of `far`'s: one of the face's far principals',
    /// and no other's (v2 §2.15, 0.46). A subject that names two of them
    /// gives each the other's grants.
    fn one_far(&self, far: &Far) -> bool {
        far.names().any(|n| self.far_alone(n))
    }

    /// Whether it answers for the name `name` of the kind `kind` (§2.15,
    /// `narrowed_too_far`, 0.5): it names no interface and no zid, and
    /// either names no user name and no CN, or names `name` in the list of
    /// that kind and nothing in the other. A name no subject binds answers
    /// only to a subject bound to no principal.
    fn answers(&self, name: &str, kind: NameKind) -> bool {
        if !self.interfaces.is_empty() || !self.zids.is_empty() {
            return false;
        }
        if !self.bound() {
            return true;
        }
        let has = |v: &[String]| v.iter().any(|x| x == name);
        match kind {
            NameKind::User => self.cert_common_names.is_empty() && has(&self.usernames),
            NameKind::Cn => self.usernames.is_empty() && has(&self.cert_common_names),
            NameKind::Unbound => false,
        }
    }
}

/// The kind of a name `narrowed_too_far` reads (§2.15, 0.5): a user name
/// or a CN, as the list naming it says, or a face's `far` that no subject
/// names in either list, whose kind the block cannot tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum NameKind {
    User,
    Cn,
    Unbound,
}

/// One policy of a router's block, as read (§2.15, 0.4): the ids of the
/// subjects it lists. Its rules are not read here: which policies list a
/// subject is what the subject checks need.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlockPolicy {
    pub subjects: Vec<String>,
}

/// A block's posture, every subject it defines and every policy's subject
/// list, when they were read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockSubjects {
    pub posture: Posture,
    pub subjects: Vec<BlockSubject>,
    pub policies: Vec<BlockPolicy>,
}

impl BlockSubjects {
    /// The indices of the policies that list the subject `id`.
    fn listing(&self, id: &str) -> BTreeSet<usize> {
        self.policies
            .iter()
            .enumerate()
            .filter(|(_, p)| p.subjects.iter().any(|s| s == id))
            .map(|(i, _)| i)
            .collect()
    }
}

/// What a router runs for one face, as somebody read it (§2.15).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Block {
    /// The deployment's namespace, empty for none (core §1.6).
    pub namespace: String,
    /// The block's `enabled`, as read: `Some(false)` when access control is
    /// not enabled, which a tool reading a router's configuration also reads
    /// for an `enabled` absent from it, as zenoh 1.10.1 does (§2.15, 0.7,
    /// F-124); `None` when it was not read.
    pub enabled: Option<bool>,
    /// The denies of every policy that lists one subject that can match
    /// the far principal's sessions on the face (§2.15): a tool checks each
    /// such subject's denies alone, since any allow wins across subjects.
    pub deny: Vec<BlockDeny>,
    /// In the block's order.
    pub downsampling: Vec<BlockRule>,
    /// The block's posture, subjects and policies' subject lists, which
    /// [`check_subjects`] and [`check_narrowing`] read; `None` when they
    /// were not read.
    pub subjects: Option<BlockSubjects>,
}

/// Checks a router's block for the face `face` (§2.15): `block_disabled`
/// when its access control is not enabled (0.7, F-124), beside every other
/// finding, which reads the block as written; `zk_not_denied`;
/// `wildcard_downsampling` and `intersecting_downsampling`. On a device
/// face (`device`, v2 §2.15) `zk_not_denied` reads §2.6's carve: a whole
/// `zk` passes, and so does the carve; on any other face the carve fails.
#[must_use]
pub fn check_block(face: &str, device: bool, block: &Block) -> Vec<Finding> {
    let mut out = Vec::new();
    if block.enabled == Some(false) {
        out.push(Finding::new(Code::BlockDisabled, Some(face), "enabled"));
    }
    let ns = block.namespace.trim_matches('/');
    let with_ns = |k: &str| {
        if ns.is_empty() {
            k.to_owned()
        } else {
            format!("{ns}/{k}")
        }
    };
    let denied = if device {
        ZK_CARVED
            .iter()
            .all(|k| zk_denied_on(&with_ns(k), &block.deny, |_, _| true))
            && zk_denied_on(&with_ns(ZK_INSTANCE), &block.deny, |f, m| {
                !OWN_PAIRS.contains(&(f, m))
            })
    } else {
        zk_denied_on(&with_ns(ZK_DENY), &block.deny, |_, _| true)
    };
    if !denied {
        out.push(Finding::new(Code::ZkNotDenied, Some(face), "@zk"));
    }
    let parsed: Vec<Option<&keyexpr>> = block
        .downsampling
        .iter()
        .map(|r| keyexpr::new(r.key_expr.as_str()).ok())
        .collect();
    for (j, r) in block.downsampling.iter().enumerate() {
        // `*`, `**` and `$*` each carry a `*` (zenoh-keyexpr's own test).
        if parsed[j].is_none_or(|k| k.as_str().contains('*')) {
            out.push(Finding::new(
                Code::WildcardDownsampling,
                Some(face),
                r.key_expr.clone(),
            ));
        }
        let hit = (0..j).any(|i| match (parsed[i], parsed[j]) {
            (Some(a), Some(b)) => a.intersects(b),
            _ => false,
        });
        if hit {
            out.push(Finding::new(
                Code::IntersectingDownsampling,
                Some(face),
                r.key_expr.clone(),
            ));
        }
    }
    sort_findings(&mut out);
    out
}

/// Checks a router's block for the face `face` under the policy's
/// `binding` (v2 §2.15, 0.49): `keep_last_unsupported`, at each rule that
/// states `keep_last`, `true` or `false`, where that zenoh has no such
/// option. It refuses a file that names the field, whatever the value.
/// Of a `link.v2` policy's router alone: under a `link.v1` policy only the
/// comparison with the plan reports the rule.
#[must_use]
pub fn check_keep_last(face: &str, binding: Binding, block: &Block) -> Vec<Finding> {
    let mut out: Vec<Finding> = block
        .downsampling
        .iter()
        .filter(|r| r.keep_last.is_some() && !binding.keeps_last())
        .map(|r| Finding::new(Code::KeepLastUnsupported, Some(face), r.key_expr.clone()))
        .collect();
    sort_findings(&mut out);
    out
}

/// Whether every pair of the nine messages and both flows that `pairs`
/// holds is denied on a key expression that includes `target` (§2.15; v2
/// §2.15).
fn zk_denied_on(target: &str, deny: &[BlockDeny], pairs: impl Fn(&str, &str) -> bool) -> bool {
    let Ok(target) = keyexpr::new(target) else {
        return false;
    };
    FLOWS.iter().all(|flow| {
        MESSAGES.iter().filter(|m| pairs(flow, m)).all(|m| {
            deny.iter().any(|d| {
                d.flows.iter().any(|f| f == flow)
                    && d.messages.iter().any(|x| x == m)
                    && d.key_exprs
                        .iter()
                        .any(|k| keyexpr::new(k.as_str()).is_ok_and(|k| k.includes(target)))
            })
        })
    })
}

/// Checks a router's subjects against the face `name` they must keep to
/// its far principal (§2.4, §2.15):
/// - `near_subject_on_face`, each subject on the face bound by a user name
///   or a CN that is not the far principal's, whatever else it names
///   (0.4): zenoh ties no credential to a link, and matches one value of
///   each property, so a session over the face with another name the
///   subject binds matches it. The far principal's names it alone in one
///   list and nothing in the other (0.5): a subject naming user names and
///   CNs matches only a session presenting one of each, whose principal
///   the block cannot tell, and its policies are not the far principal's;
/// - `face_subject_beyond_face`, each face subject (on the face, bound by
///   no user name and no CN) whose link protocols are absent or name one
///   outside the face's: sessions off the face match it too (0.4);
/// - `face_subject_misplaced`, each face subject not listed in exactly the
///   policies that list a subject of the far principal's on the face, at
///   least one: it would grant every session over the face another
///   policy's rules, miss one of the far principal's denies, or, listed in
///   none, get the default (0.4);
/// - `face_subject_missing`, under `allow`, each link protocol of the face
///   that no face subject naming no interface and no zid names in its
///   `link_protocols`: a session over it that matches no other subject
///   gets the default, everything.
#[must_use]
pub fn check_subjects(name: &str, face: &Face, block: &BlockSubjects) -> Vec<Finding> {
    let mut out = Vec::new();
    let on_face: Vec<&BlockSubject> = block.subjects.iter().filter(|s| s.on_face(face)).collect();
    // The far principal's policies: those listing one of its subjects on
    // the face.
    let far_policies: BTreeSet<usize> = on_face
        .iter()
        .filter(|s| s.one_far(&face.far))
        .flat_map(|s| block.listing(&s.id))
        .collect();
    for s in &on_face {
        let mut found = |code: Code| out.push(Finding::new(code, Some(name), s.id.clone()));
        if s.bound() {
            if !s.one_far(&face.far) {
                found(Code::NearSubjectOnFace);
            }
            continue;
        }
        if s.protocols()
            .is_none_or(|l| l.iter().any(|x| !face.link_protocols.contains(x)))
        {
            found(Code::FaceSubjectBeyondFace);
        }
        let listed = block.listing(&s.id);
        if listed.is_empty() || listed != far_policies {
            found(Code::FaceSubjectMisplaced);
        }
    }
    if block.posture == Posture::Allow {
        for p in &face.link_protocols {
            let selected = block.subjects.iter().any(|s| {
                !s.bound()
                    && s.interfaces.is_empty()
                    && s.zids.is_empty()
                    && s.protocols().is_some_and(|l| l.contains(p))
            });
            if !selected {
                out.push(Finding::new(
                    Code::FaceSubjectMissing,
                    Some(name),
                    p.clone(),
                ));
            }
        }
    }
    sort_findings(&mut out);
    out
}

/// Checks a router's subjects against every face of `policy` at once
/// (§2.4, §2.15, 0.4, 0.5): under `allow`, `narrowed_too_far` (no face,
/// `at` the name) for each name the block binds, read by kind: each user
/// name a subject names, as a user name; each CN, as a CN; and each face's
/// far principal that no subject names in either list, of a kind the block
/// cannot tell. Such a name is reported with a link protocol of §2.1's
/// list, outside every face whose far principal it is not, that no subject
/// answering for it selects: one naming no interface and no zid, and either
/// naming no user name and no CN, or naming the name in the list of its
/// kind and nothing in the other (0.5, F-121). zenoh matches one value of
/// each property a subject names, so a session with that name alone over
/// that link protocol matches no subject, and is allowed everything (core
/// §11.3): a far principal with no subject at all among them. One finding
/// per name, whichever kinds fail. Under `deny`, such a session gets
/// nothing, and there is nothing to report.
#[must_use]
pub fn check_narrowing(policy: &FacePolicy, block: &BlockSubjects) -> Vec<Finding> {
    let mut out = Vec::new();
    if block.posture != Posture::Allow {
        return out;
    }
    let mut names: BTreeSet<(&str, NameKind)> = BTreeSet::new();
    for s in &block.subjects {
        names.extend(s.usernames.iter().map(|u| (u.as_str(), NameKind::User)));
        names.extend(
            s.cert_common_names
                .iter()
                .map(|c| (c.as_str(), NameKind::Cn)),
        );
    }
    for f in policy.faces.values() {
        // Named in either list, by any subject, interfaces and zids
        // included: it is then read by the kinds those lists give it.
        for far in f.far.names() {
            let bound = block.subjects.iter().any(|s| {
                s.usernames
                    .iter()
                    .chain(&s.cert_common_names)
                    .any(|x| x == far)
            });
            if !bound {
                names.insert((far, NameKind::Unbound));
            }
        }
    }
    let mut bare_names: BTreeSet<&str> = BTreeSet::new();
    for (name, kind) in names {
        let kept: Vec<String> = narrowed(policy, |f| policy.faces[f].far.holds(name))
            .unwrap_or_else(|| {
                policy
                    .binding
                    .protocols()
                    .iter()
                    .map(|p| (*p).to_owned())
                    .collect()
            });
        let bare = kept.iter().any(|p| {
            !block
                .subjects
                .iter()
                .any(|s| s.answers(name, kind) && s.selects(p))
        });
        if bare {
            bare_names.insert(name);
        }
    }
    for name in bare_names {
        out.push(Finding::new(Code::NarrowedTooFar, None, name));
    }
    sort_findings(&mut out);
    out
}

/// The link protocols whose links carry a certificate, so that a session
/// over one may present a CN (zenoh's `LinkAuthId`: `tls` and `quic`).
pub const CERT_PROTOCOLS: [&str; 2] = ["tls", "quic"];

/// The far principals a face with several cannot tell from another (v2
/// §2.5, 0.46): a user name, where the near router opens the face, since
/// usrpwd binds the opener alone; or a CN, where the face selects a link
/// protocol that carries no certificate. A session of theirs there matches
/// the face's own subject alone. None of a face with one.
fn far_shared<'a>(face: &'a Face, users: &BTreeSet<String>) -> Vec<&'a str> {
    if face.far.sole().is_some() {
        return Vec::new();
    }
    let certified = face
        .link_protocols
        .iter()
        .all(|p| CERT_PROTOCOLS.contains(&p.as_str()));
    let told = |name: &&str| {
        if users.contains(*name) {
            face.opens == Opens::Far
        } else {
            certified
        }
    };
    face.far.names().filter(|n| !told(n)).collect()
}

/// The link protocols a subject bound to a principal is selected by, on the
/// router of `policy` (§2.4): every one of the binding's closed list (v2
/// §2.4; §2.1's nine for a `link.v1` policy) outside the faces whose far
/// principal it is not (`is_far`, by the face's name), in the list's order.
/// `None` when no face excludes any: the subject names none. Empty when
/// every protocol is excluded: the principal could connect over none.
///
/// A link router's trunk excludes its link protocols from every subject
/// (v2 §2.23): a session over them is the trunk's, and a principal's
/// subject that matched there too would be allowed what the trunk's
/// policy does not deny (§2.4).
#[must_use]
pub fn narrowed(policy: &FacePolicy, is_far: impl Fn(&str) -> bool) -> Option<Vec<String>> {
    let excluded: BTreeSet<&str> = policy
        .faces
        .iter()
        .filter(|(name, _)| !is_far(name))
        .flat_map(|(_, f)| f.link_protocols.iter().map(String::as_str))
        .chain(
            policy
                .trunk
                .iter()
                .flat_map(|t| t.link_protocols.iter().map(String::as_str)),
        )
        .collect();
    (!excluded.is_empty()).then(|| {
        policy
            .binding
            .protocols()
            .iter()
            .filter(|p| !excluded.contains(*p))
            .map(|p| (*p).to_owned())
            .collect()
    })
}

// ── Lint (§2.1, §2.3, §2.11, §2.15) ──────────────────────────────────────

/// What a linter is given: the policy's text, and what else it has.
#[derive(Debug, Clone, Copy, Default)]
pub struct LintInput<'a> {
    pub text: &'a str,
    /// When given, the plan is derived, and its findings included.
    pub deployment: Option<&'a Deployment>,
    /// The windows the deployment configures, by address; needs the
    /// deployment.
    pub windows: Option<&'a BTreeMap<String, u64>>,
    /// A router's block, and the face it guards.
    pub block: Option<(&'a str, &'a Block)>,
}

/// Every finding of a face policy and of what comes with it, sorted. The
/// plan, the windows and the block are checked only when the policy has no
/// error.
#[must_use]
pub fn lint(input: &LintInput<'_>) -> Vec<Finding> {
    let parsed = parse(input.text);
    let mut out = parsed.findings;
    let Some(policy) = parsed.policy else {
        return out;
    };
    if let Some(d) = input.deployment {
        match plan(&policy, d) {
            Ok(plans) => out.extend(plans.into_iter().flat_map(|p| p.findings)),
            Err(f) => out.extend(f),
        }
        if let Some(w) = input.windows {
            out.extend(check_windows(&policy, d, w));
        }
    }
    if let Some((face, block)) = input.block {
        let device = policy.faces.get(face).is_some_and(|f| f.attach.is_device());
        out.extend(check_block(face, device, block));
        if policy.profile == Profile::V2 {
            out.extend(check_keep_last(face, policy.binding, block));
        }
        if let Some(s) = &block.subjects {
            if let Some(f) = policy.faces.get(face) {
                out.extend(check_subjects(face, f, s));
            }
            out.extend(check_narrowing(&policy, s));
        }
    }
    sort_findings(&mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ke(s: &str) -> &keyexpr {
        keyexpr::new(s).unwrap()
    }

    /// A binding reads from a tool's configuration by its policy name, and
    /// any other string is refused with the names it could have been.
    #[test]
    fn a_binding_deserializes_by_its_name() {
        for b in Binding::ALL {
            let read: Binding = serde_json::from_value(Value::from(b.as_str())).unwrap();
            assert_eq!(read, b);
            assert_eq!(serde_json::to_value(b).unwrap(), Value::from(b.as_str()));
        }
        let e = serde_json::from_value::<Binding>(Value::from("zenoh-1.10.0"))
            .unwrap_err()
            .to_string();
        assert!(
            e.contains("zenoh-1.10.0")
                && e.contains("`zenoh-1.10.1`")
                && e.contains("`zenoh-1.10.2`")
                && e.contains("`zm-1.10.2-r1`")
                && e.contains("`zm-1.10.2-r3`")
                && e.contains("`zm-1.10.2-r10`"),
            "{e}"
        );
        assert!(serde_json::from_value::<Binding>(Value::from(1)).is_err());
    }

    /// A binding parses from a tool's flag by its policy name, and any
    /// other string is refused with the names it could have been, from the
    /// one list, [`Binding::NAMES`], in [`Binding::ALL`]'s order.
    #[test]
    fn a_binding_parses_by_its_name() {
        assert_eq!(Binding::NAMES, Binding::ALL.map(Binding::as_str));
        for b in Binding::ALL {
            assert_eq!(b.as_str().parse::<Binding>(), Ok(b));
            assert_eq!(b.to_string().parse::<Binding>(), Ok(b));
        }
        let e = "zenoh-1.10.0".parse::<Binding>().unwrap_err();
        assert_eq!(e, UnknownBinding("zenoh-1.10.0".to_owned()));
        assert_eq!(
            e.to_string(),
            "not a binding; one of: zenoh-1.10.1, zenoh-1.10.2, zm-1.10.2-r1, zm-1.10.2-r3, \
             zm-1.10.2-r10, or zm-1.10.2-r<n> for another release of the fork"
        );
        assert!("".parse::<Binding>().is_err());
        assert!(
            "Zenoh-1.10.1".parse::<Binding>().is_err(),
            "names are exact"
        );
    }

    /// A release of the fork on zenoh 1.10.2 that v2 §2.4 does not list
    /// names the binding of the last one listed at or before it (#1191,
    /// #1219): `zm-1.10.2-r2` parses, from a policy and from a flag, as
    /// `zm-1.10.2-r1`, with its protocols and defaults, and a policy naming
    /// it plans as one naming `r1` does; `r4` to `r9` parse as `r3`, and
    /// `r11` and later as `r10` (#1332).
    /// `r0`, a leading zero, no number, or anything after it is no binding.
    #[test]
    fn a_release_of_the_fork_names_the_last_binding_listed_before_it() {
        for (name, binding) in [
            ("zm-1.10.2-r1", Binding::Zm1_10_2R1),
            ("zm-1.10.2-r2", Binding::Zm1_10_2R1),
            ("zm-1.10.2-r3", Binding::Zm1_10_2R3),
            ("zm-1.10.2-r4", Binding::Zm1_10_2R3),
            ("zm-1.10.2-r9", Binding::Zm1_10_2R3),
            ("zm-1.10.2-r10", Binding::Zm1_10_2R10),
            ("zm-1.10.2-r11", Binding::Zm1_10_2R10),
            ("zm-1.10.2-r123", Binding::Zm1_10_2R10),
            ("zm-1.10.2-r99999999999999999999", Binding::Zm1_10_2R10),
        ] {
            assert_eq!(Binding::parse(name), Some(binding), "{name}");
            assert_eq!(name.parse::<Binding>(), Ok(binding), "{name}");
            assert_eq!(
                serde_json::from_value::<Binding>(Value::from(name)).ok(),
                Some(binding),
                "{name}"
            );
        }
        for name in [
            "zm-1.10.2-r0",
            "zm-1.10.2-r01",
            "zm-1.10.2-r",
            "zm-1.10.2-r2x",
            "zm-1.10.2-r-2",
            "zm-1.10.3-r1",
            "zm-1.10.2",
        ] {
            assert_eq!(Binding::parse(name), None, "{name}");
        }
        let policy = |binding: &str| {
            format!(
                "profile  = \"link.v2\"\nsystem   = \"lab\"\nservices = [\"radio-a\"]\n\
                 binding  = \"{binding}\"\n\n[transport]\nlease_ms             = 240000\n\
                 keep_alive           = 4\nwait_before_close_ms = 240000\n\
                 sequence             = \"16bit\"\nbatch_bytes          = 222\n\n[face.radio]\n\
                 far              = \"ground\"\nattach           = \"client\"\n\
                 select           = {{ link_protocols = [\"unixsock-dgram\"] }}\n\
                 class            = \"constrained\"\nexpose           = \"link\"\n\
                 interval_s       = 60\nmax_outage_s     = 3600\nlink_bps         = 2400\n\
                 loss_ppm         = 0\narq              = true\nreply_timeout_ms = 15000\n"
            )
        };
        let r1 = parse(&policy("zm-1.10.2-r1"));
        let r2 = parse(&policy("zm-1.10.2-r2"));
        assert_eq!(
            r2.findings, r1.findings,
            "the same findings: none on unixsock-dgram"
        );
        let (r1, mut r2) = (r1.policy.expect("r1 reads"), r2.policy.expect("r2 reads"));
        assert_eq!(r2.binding, Binding::Zm1_10_2R1);
        // It keeps the name it was given, for what a plan writes (#1204).
        assert_eq!(r2.binding_name, "zm-1.10.2-r2");
        assert_eq!(r1.binding_name, "zm-1.10.2-r1");
        r2.binding_name = r1.binding_name.clone();
        assert_eq!(
            r2, r1,
            "but for its name, a policy naming r2 reads as one naming r1"
        );

        // r3 dropped the fork's datagram link (#1219): a policy naming it,
        // or a later release, may not select it.
        for (name, binding) in [
            ("zm-1.10.2-r3", Binding::Zm1_10_2R3),
            ("zm-1.10.2-r4", Binding::Zm1_10_2R3),
            ("zm-1.10.2-r10", Binding::Zm1_10_2R10),
        ] {
            let read = parse(&policy(name));
            assert_eq!(
                read.findings.iter().map(|f| f.code).collect::<Vec<_>>(),
                [Code::UnknownProtocol],
                "{name}: {:?}",
                read.findings
            );
            let stream = parse(&policy(name).replace("unixsock-dgram", "unixsock-stream"));
            assert!(stream.findings.is_empty(), "{name}: {:?}", stream.findings);
            let stream = stream.policy.expect("reads");
            assert_eq!(stream.binding, binding, "{name}");
            assert_eq!(stream.binding_name, name);
        }
    }

    /// `zm-1.10.2-r3` reads as stock 1.10.2 (v2 §2.4, §2.19; #1219): its
    /// nine link protocols and its 5 s `wait_before_close`. It is a binding
    /// of its own all the same: a plan names the zenoh its router runs.
    #[test]
    fn the_forks_third_release_reads_as_stock_zenoh() {
        let (stock, r1, r3) = (
            Binding::Zenoh1_10_2,
            Binding::Zm1_10_2R1,
            Binding::Zm1_10_2R3,
        );
        assert_eq!(r3.protocols(), stock.protocols());
        assert!(!r3.protocols().contains(&"unixsock-dgram"));
        assert_eq!(r3.defaults(), stock.defaults());
        assert_eq!(r3.defaults().wait_before_close_ms, 5_000);
        assert_eq!(r1.defaults().wait_before_close_ms, 10_000);
        assert_eq!(r3.as_str(), "zm-1.10.2-r3");
    }

    /// `zm-1.10.2-r10` reads as `r3` but for `keep_last` (v2 §2.4, §2.24;
    /// #1332), which no other binding's zenoh has.
    #[test]
    fn the_forks_tenth_release_is_its_third_with_keep_last() {
        let (r3, r10) = (Binding::Zm1_10_2R3, Binding::Zm1_10_2R10);
        assert_eq!(r10.as_str(), "zm-1.10.2-r10");
        assert_eq!(r10.protocols(), r3.protocols());
        assert_eq!(r10.defaults(), r3.defaults());
        for b in Binding::ALL {
            assert_eq!(b.keeps_last(), b == r10, "{b}");
        }
    }

    /// A link.v2 policy whose one face `rf` states `local`, under
    /// `binding`.
    fn with_local(binding: &str, local: &str) -> String {
        format!(
            "profile = \"link.v2\"\nsystem = \"lab\"\nservices = []\n\
             binding = \"{binding}\"\n[transport]\nlease_ms = 10000\nkeep_alive = 4\n\
             wait_before_close_ms = 10000\nsequence = \"16bit\"\nbatch_bytes = 222\n\
             [face.rf]\nfar = \"ground\"\nattach = \"client\"\n\
             select = {{ link_protocols = [\"unixsock-stream\"] }}\n\
             class = \"constrained\"\nexpose = \"none\"\nmax_outage_s = 3600\n\
             link_bps = 2400\nloss_ppm = 0\narq = true\nreply_timeout_ms = 15000\n\
             local = {local}\n"
        )
    }

    /// A `limit` entry's `keep_last` (v2 §2.1, §2.24; #1332) is a boolean,
    /// `false` when left out. True under a binding without the option is
    /// `keep_last_unsupported` at the key, false no finding; and neither is
    /// asked where the policy's binding is not one.
    #[test]
    fn a_limit_entry_may_keep_the_last_value() {
        let limit = |keep_last: &str| {
            format!("{{ limit = [{{ key = \"site/log\", interval_s = 60{keep_last} }}] }}")
        };
        let read = |binding: &str, keep_last: &str| {
            let p = parse(&with_local(binding, &limit(keep_last)));
            let limits = p.policy.map(|p| p.faces["rf"].local.limit.clone());
            (p.findings, limits)
        };
        let entry = |keep_last| {
            Some(BTreeMap::from([(
                "site/log".to_owned(),
                Limit {
                    interval_s: 60,
                    keep_last,
                },
            )]))
        };
        let at = |code, at: &str| vec![Finding::new(code, Some("rf"), at)];
        for b in Binding::ALL {
            for stated in ["", ", keep_last = false"] {
                assert_eq!(read(b.as_str(), stated), (vec![], entry(false)), "{b}");
            }
            let kept = read(b.as_str(), ", keep_last = true");
            if b.keeps_last() {
                assert_eq!(kept, (vec![], entry(true)), "{b}");
            } else {
                let refused = at(Code::KeepLastUnsupported, "site/log");
                assert_eq!(kept, (refused, None), "{b}");
            }
            for other in [
                ", keep_last = \"yes\"",
                ", keep_last = 1",
                ", keep_last = true, freq = 1",
                ", freq = 1",
            ] {
                let refused = at(Code::BadValue, "local.limit");
                assert_eq!(read(b.as_str(), other), (refused, None), "{b}{other}");
            }
        }
        assert_eq!(
            read("zenoh-1.10.0", ", keep_last = true"),
            (vec![Finding::new(Code::BadValue, None, "binding")], None)
        );
    }

    /// The generator's half (v2 §2.24; #1332): the option is on the rule of
    /// the entry that states it and on no other, a plan with none
    /// serializes no `keep_last`, and a policy built by hand cannot have a
    /// plan write the option for a zenoh without it.
    #[test]
    fn a_kept_last_value_is_planned_on_its_rule_alone() {
        let local = "{ limit = [{ key = \"site/log\", interval_s = 20, keep_last = true }, \
                     { key = \"site/map\", interval_s = 60 }] }";
        let mut policy = parse(&with_local("zm-1.10.2-r10", local))
            .policy
            .expect("reads");
        let plans = plan(&policy, &Deployment::default()).expect("plans");
        let limits = plans[0].limits.as_ref().expect("a limit each");
        assert_eq!(
            serde_json::to_value(&limits.rules).unwrap(),
            serde_json::json!([
                { "key_expr": "site/log", "freq": 0.05, "keep_last": true },
                { "key_expr": "site/map", "freq": 1.0 / 60.0 },
            ])
        );
        for b in Binding::ALL {
            policy.binding = b;
            let refused = plan(&policy, &Deployment::default()).err();
            let want = (!b.keeps_last()).then(|| {
                vec![Finding::new(
                    Code::KeepLastUnsupported,
                    Some("rf"),
                    "site/log",
                )]
            });
            assert_eq!(refused, want, "{b}");
        }
    }

    /// A router's rule that states `keep_last`, `true` or `false`, under a
    /// binding without the option (v2 §2.15; #1332): that zenoh refuses the
    /// file for the field.
    #[test]
    fn a_blocks_keep_last_is_the_bindings() {
        let block = |keep_last| Block {
            downsampling: vec![BlockRule {
                key_expr: "site/log".to_owned(),
                freq: 0.05,
                keep_last,
            }],
            ..Block::default()
        };
        for b in Binding::ALL {
            assert_eq!(check_keep_last("rf", b, &block(None)), [], "{b}");
            for stated in [true, false] {
                let found = check_keep_last("rf", b, &block(Some(stated)));
                if b.keeps_last() {
                    assert_eq!(found, [], "{b}, {stated}");
                } else {
                    let want = Finding::new(Code::KeepLastUnsupported, Some("rf"), "site/log");
                    assert_eq!(found, [want], "{b}, {stated}");
                }
            }
        }
    }

    /// Stock 1.10.2 reads as 1.10.1 (v2 §2.4, §2.19; #1165): one list of
    /// link protocols, `unixsock-dgram` not among them, and one column of
    /// defaults, whose 5 s `wait_before_close` is not the fork's 10 s. A
    /// policy names it all the same, and its plan carries it.
    #[test]
    fn zenoh_1_10_2_is_a_binding_that_reads_as_1_10_1() {
        let (stock, next, fork) = (
            Binding::Zenoh1_10_1,
            Binding::Zenoh1_10_2,
            Binding::Zm1_10_2R1,
        );
        assert_eq!(
            Binding::ALL,
            [stock, next, fork, Binding::Zm1_10_2R3, Binding::Zm1_10_2R10],
            "v2 §2.4's order"
        );
        assert_eq!(next.protocols(), stock.protocols());
        assert!(!next.protocols().contains(&"unixsock-dgram"));
        assert!(fork.protocols().contains(&"unixsock-dgram"));
        assert_eq!(next.defaults(), stock.defaults());
        assert_eq!(next.defaults().wait_before_close_ms, 5_000);
        assert_ne!(next.defaults(), fork.defaults());
        assert_eq!(
            Binding::default(),
            stock,
            "a link.v1 policy reads as 1.10.1"
        );

        let policy = |protocol: &str| {
            format!(
                "profile = \"link.v2\"\nsystem = \"lab\"\nservices = []\n\
                 binding = \"zenoh-1.10.2\"\n[transport]\nlease_ms = 10000\nkeep_alive = 4\n\
                 wait_before_close_ms = 10000\nsequence = \"16bit\"\nbatch_bytes = 222\n\
                 [face.rf]\nfar = \"ground\"\nattach = \"client\"\n\
                 select = {{ link_protocols = [\"{protocol}\"] }}\n\
                 class = \"constrained\"\nexpose = \"none\"\nmax_outage_s = 3600\n\
                 link_bps = 2400\nloss_ppm = 0\narq = true\nreply_timeout_ms = 15000\n"
            )
        };
        let read = parse(&policy("unixsock-stream"));
        assert!(read.findings.is_empty(), "{:?}", read.findings);
        assert_eq!(read.policy.map(|p| p.binding), Some(next));
        let refused = parse(&policy("unixsock-dgram"));
        assert_eq!(
            refused.findings.iter().map(|f| f.code).collect::<Vec<_>>(),
            [Code::UnknownProtocol],
            "{:?}",
            refused.findings
        );
    }

    /// The zenoh facts the plan rests on (§0, §2.6, §2.7).
    #[test]
    fn key_expression_facts() {
        // `**` matches zero chunks: a subtree deny includes its prefix, and
        // `zk2/**/@zk/**` the contract keys.
        assert!(ke("zk2/*/*/m.v1/stream/a/**").includes(ke("zk2/h/s/m.v1/stream/a")));
        assert!(ke(ZK_DENY).includes(ke("zk2/@zk/contract/m.v1/abc")));
        assert!(ke(ZK_DENY).includes(ke("zk2/h/s/@zk/instance/0123456789abcdef")));
        assert!(ke("**/@zk/**").includes(ke(ZK_DENY)));
        // A rest parameter takes one or more chunks: `*/**` leaves its prefix.
        assert!(!ke("zk2/*/*/m.v1/events/logs/*/**").includes(ke("zk2/h/s/m.v1/events/logs")));
        assert!(ke("zk2/*/*/m.v1/events/logs/*/**").includes(ke("zk2/h/s/m.v1/events/logs/a/b")));
        // `*` never matches a verbatim chunk, so a wholesale deny spells it.
        assert!(!ke("zk2/*/*/*/stream/**").includes(ke("zk2/h/s/m.v1/@stream/x")));
        assert!(ke("zk2/*/*/*/@stream/**").includes(ke("zk2/h/s/m.v1/@stream/x")));
        assert!(ke(ADV_DENY).includes(ke("zk2/h/s/m.v1/stream/x/@adv/pub/abc")));
        // A deny holds a query it includes (core §11.2): one on every `@adv`
        // key is held by the widest spelling alone (v2 §2.6, #1268).
        assert!(!ke(ADV_DENY).includes(ke("**/@adv/**")));
        assert!(ke(ADV_DENY_V2).includes(ke("**/@adv/**")));
        assert!(ke(ADV_DENY_V2).includes(ke("site/**/@adv/**")));
        assert!(ke(ADV_DENY_V2).includes(ke(ADV_DENY)));
    }

    /// A device face's carve (v2 §2.6): an instance key crosses on the Own
    /// row's seven pairs and no other, and every other `@zk` key on none.
    #[test]
    fn the_carve_lets_an_instance_key_cross_on_the_own_pairs_alone() {
        let carve = zk_carve();
        let denied = |key: &str, flow: &str, m: &str| {
            carve.iter().any(|d| {
                d.flows.contains(&flow)
                    && d.messages.contains(&m)
                    && d.key_exprs.iter().any(|k| ke(k).includes(ke(key)))
            })
        };
        let instance = "zk2/lab/probe-a/@zk/instance/0123456789abcdef";
        let mut open = Vec::new();
        for flow in FLOWS {
            for m in MESSAGES {
                for key in [
                    "zk2/lab/probe-a/@zk/alive/probe.v1",
                    "zk2/lab/probe-a/@zk/member/0123456789abcdef/x",
                    "zk2/@zk/contract/probe.v1/abc",
                ] {
                    assert!(denied(key, flow, m), "{key} {flow} {m}");
                }
                if !denied(instance, flow, m) {
                    open.push((flow, m));
                }
            }
        }
        open.sort_unstable();
        let mut own = OWN_PAIRS.to_vec();
        own.sort_unstable();
        assert_eq!(open, own);
        // The carve names no address: whose instance keys is the grants'.
        assert!(
            carve
                .iter()
                .flat_map(|d| &d.key_exprs)
                .all(|k| k.starts_with("zk2/*/*/") || k == "zk2/@zk/**")
        );
    }

    #[test]
    fn keys_collapse_a_trailing_rest() {
        assert_eq!(
            key("r", &[Seg::Lit("x".into()), Seg::Rest], "/**"),
            "r/x/*/**"
        );
        assert_eq!(key("r", &[], "/**"), "r/**");
        assert_eq!(key("r", &[Seg::Lit("a".into())], "/*/**"), "r/a/*/**");
    }

    fn res(template: &str, annotations: Value) -> Res {
        Res::new(
            Template::parse(template).unwrap(),
            KindToken::Stream,
            serde_json::from_value(annotations).unwrap(),
        )
    }

    /// Two revisions read together (§2.3, 0.3): exposed only where every
    /// one that declares a resource exposes it, a horizon only where every
    /// one gives one, the least; a resource one revision adds is its own.
    #[test]
    fn revisions_are_read_together_failing_closed() {
        let a = vec![
            res(
                "x",
                serde_json::json!({"link.exposure": "link", "freshness.ttl_s": 10}),
            ),
            res(
                "y",
                serde_json::json!({"link.exposure": "link", "freshness.ttl_s": 10}),
            ),
            res("w", serde_json::json!({"link.exposure": "LINK"})),
        ];
        let b = vec![
            res("x", serde_json::json!({"freshness.ttl_s": 4})),
            res(
                "y",
                serde_json::json!({"link.exposure": "link", "freshness.ttl_s": 0}),
            ),
            res("w", serde_json::json!({})),
            res("z", serde_json::json!({"link.exposure": "link"})),
        ];
        let (m, disagree) = merge(&[a, b]);
        let read = |t: &str| {
            let r = m.iter().find(|r| r.template.as_str() == t).unwrap();
            (exposure_of_res(r), horizon(r).ttl().map(|d| d.as_secs()))
        };
        assert_eq!(read("x"), (Exposure::Host, Some(4)));
        assert_eq!(read("y"), (Exposure::Link, None));
        assert_eq!(read("z"), (Exposure::Link, None));
        // Two readings of host, one invalid: no disagreement to report.
        assert_eq!(disagree, BTreeSet::from([0]));
    }

    /// What link.v2 weighs, each revision judged alone, in either order
    /// (v2 §2.3, 0.6, F-469): one raw revision makes it not packed, one
    /// deadline timed, and the longest put is a `block` revision's.
    #[test]
    fn link_v2_judges_each_revision_alone() {
        let raw = res("s", serde_json::json!({"link.exposure": "link"}));
        let mut packed = raw.clone();
        packed.packed = true;
        packed.block = true;
        packed.longest_bytes = Some(300);
        let mut timed = raw.clone();
        timed.packed = true;
        timed.longest_bytes = Some(400);
        timed
            .annotations
            .insert(crate::timing::DEADLINE_MS.to_owned(), Value::from(2000));
        for revs in [
            [vec![raw.clone()], vec![packed.clone()], vec![timed.clone()]],
            [vec![timed.clone()], vec![packed.clone()], vec![raw.clone()]],
        ] {
            let (m, _) = merge(&revs);
            let r = &m[0];
            assert!(!r.packed, "one revision's raw type");
            assert!(r.shape().timed, "one revision's deadline");
            assert!(r.block);
            assert_eq!(r.longest_bytes, Some(300), "the block revision's");
        }
        let (m, _) = merge(&[vec![packed.clone()], vec![timed.clone()]]);
        assert!(m[0].packed, "packed in every revision");
        let (m, _) = merge(&[vec![timed.clone()], vec![raw]]);
        assert_eq!(m[0].longest_bytes, Some(400), "none block: the longest");
    }

    fn exposure_of_res(r: &Res) -> Exposure {
        match exposure(kind_of(r.token), &r.annotations) {
            Exposure::Invalid(_) => Exposure::Host,
            e => e,
        }
    }

    fn face(far: &str, protocols: &[&str]) -> Face {
        Face {
            far: far.into(),
            attach: Attach::Client,
            owners: Vec::new(),
            link_protocols: protocols.iter().map(|p| (*p).to_owned()).collect(),
            expose: Expose::Link,
            interval_s: Some(1),
            max_outage_s: 1,
            batch_bytes: 1,
            link_bps: 1,
            lease_ms: DEFAULT_LEASE_MS,
            loss_ppm: None,
            arq: None,
            reply_timeout_ms: None,
            frames: None,
            events: None,
            horizon_s: None,
            opens: Opens::Far,
            clocks_agree: false,
            clocks_stated: false,
            refuse_calls: RefuseCalls::None,
            refuse_calls_out: RefuseCalls::None,
            local: Local::default(),
        }
    }

    /// A subject keeps the closed list outside every face whose far
    /// principal it is not (§2.4, 0.3).
    #[test]
    fn a_subject_is_narrowed_off_the_faces_it_is_not_far_of() {
        let policy = |faces: Vec<(&str, Face)>| FacePolicy {
            profile: Profile::V1,
            system: "lab".into(),
            services: vec![],
            faces: faces.into_iter().map(|(n, f)| (n.to_owned(), f)).collect(),
            binding: Binding::Zenoh1_10_1,
            binding_name: Binding::Zenoh1_10_1.as_str().to_owned(),
            transport: None,
            catalog: None,
            trunk: None,
        };
        let two = policy(vec![
            ("radio", face("ground", &["unixsock-stream"])),
            ("sat", face("sat", &["serial", "unixpipe"])),
        ]);
        let of = |p: &str| narrowed(&two, |name| two.faces[name].far.holds(p));
        assert_eq!(
            of("local").unwrap(),
            ["tcp", "udp", "tls", "quic", "vsock", "ws"]
        );
        assert_eq!(
            of("ground").unwrap(),
            [
                "tcp",
                "udp",
                "tls",
                "quic",
                "unixsock-stream",
                "vsock",
                "ws"
            ]
        );
        let one = policy(vec![("radio", face("ground", &["unixsock-stream"]))]);
        assert_eq!(narrowed(&one, |_| true), None);
        let all = policy(vec![("x", face("x", Binding::Zenoh1_10_1.protocols()))]);
        assert_eq!(narrowed(&all, |_| false), Some(Vec::new()));
        // The fork's list keeps `unixsock-dgram`, after `unixsock-stream`
        // (v2 §2.4).
        let fork = FacePolicy {
            binding: Binding::Zm1_10_2R1,
            binding_name: Binding::Zm1_10_2R1.as_str().to_owned(),
            ..policy(vec![("radio", face("ground", &["unixsock-stream"]))])
        };
        assert_eq!(
            narrowed(&fork, |_| false).unwrap(),
            [
                "tcp",
                "udp",
                "tls",
                "quic",
                "serial",
                "unixpipe",
                "unixsock-dgram",
                "vsock",
                "ws"
            ]
        );
    }

    /// `keep_alive_flaps` over v2's Appendix B (v2 §2.16): at 5 % loss,
    /// 240 s with 4 keep-alives expects 0.36 false closes a day, 120 s with
    /// 2 expects 144; at no loss 2 never flaps, and 1 always does.
    #[test]
    fn the_keep_alive_lint_is_exact() {
        assert!(!flaps(240_000, 4, 50_000));
        assert!(!flaps(120_000, 4, 50_000));
        assert!(!flaps(1_080_000, 4, 50_000));
        assert!(flaps(120_000, 2, 50_000));
        assert!(flaps(60_000, 2, 50_000));
        assert!(!flaps(3_600_000, 2, 0));
        assert!(flaps(3_600_000, 1, 0));
        // 2 × 86,400 × 1,000 × 4 × 0.05^3 = lease_ms exactly: not above.
        assert!(!flaps(86_400, 4, 50_000));
        assert!(flaps(86_399, 4, 50_000));
        // The bounds, exactly: 255 keep-alives at 99.9999 % delivery.
        assert!(flaps(MAX_U32, MAX_KEEP_ALIVE, MAX_LOSS_PPM - 1));
        assert!(!flaps(MAX_U32, MAX_KEEP_ALIVE, 0));
    }

    /// On a face whose medium repairs a lost frame, the lint reads no loss
    /// (v2 §2.16, #1259): zenoh-modem's 2,400 bit/s hop at 60 s with 4
    /// keep-alives and 5 % loss warns without `arq` and not with it, and
    /// one keep-alive a lease warns either way.
    #[test]
    fn the_keep_alive_lint_reads_no_loss_where_the_medium_repairs() {
        let policy = |keep_alive: u8, arq: bool| {
            format!(
                "profile = \"link.v2\"\nsystem = \"lab\"\nservices = []\n\
                 binding = \"zenoh-1.10.1\"\n[transport]\nlease_ms = 60000\n\
                 keep_alive = {keep_alive}\nwait_before_close_ms = 60000\n\
                 sequence = \"16bit\"\n[face.rf]\nfar = \"ground\"\nattach = \"client\"\n\
                 select = {{ link_protocols = [\"unixsock-stream\"] }}\n\
                 class = \"constrained\"\nexpose = \"none\"\nmax_outage_s = 3600\n\
                 link_bps = 2400\nloss_ppm = 50000\narq = {arq}\nreply_timeout_ms = 15000\n"
            )
        };
        let flaps_at = |keep_alive, arq| {
            let p = parse(&policy(keep_alive, arq));
            assert!(p.policy.is_some(), "{:?}", p.findings);
            p.findings.iter().any(|f| f.code == Code::KeepAliveFlaps)
        };
        assert!(flaps_at(4, false));
        assert!(!flaps_at(4, true));
        assert!(flaps_at(1, true));
    }

    /// A refused file keeps the profile it asks for, a file beyond TOML
    /// 1.0 included, so that its refusal cites that profile (#1258); a file
    /// that does not parse has none.
    #[test]
    fn a_refused_file_keeps_its_profile() {
        let v2 = "profile = \"link.v2\"\nsystem = \"lab\"\nt = { a = 1, }\n";
        let p = parse(v2);
        assert!(p.policy.is_none());
        assert_eq!(p.profile, Some(Profile::V2));
        assert!(p.findings.iter().any(|f| f.code == Code::Toml));
        let p = parse("system = \"lab\"\nt = { a = 1, }\n");
        assert_eq!(p.profile, Some(Profile::V1));
        assert_eq!(parse("profile = ").profile, None);
    }

    /// A good face beside a `[transport]` that is not one never makes a
    /// policy (v2 §2.1): the face takes its batch and lease from it, and the
    /// error `[transport]` pushed refuses the whole.
    #[test]
    fn a_bad_transport_refuses_a_good_face() {
        let face = "[face.rf]\nfar = \"ground\"\nattach = \"client\"\n\
                    select = { link_protocols = [\"unixsock-stream\"] }\n\
                    class = \"constrained\"\nexpose = \"none\"\nmax_outage_s = 3600\n\
                    link_bps = 2400\nloss_ppm = 0\narq = true\nreply_timeout_ms = 15000\n";
        let head = "profile = \"link.v2\"\nsystem = \"lab\"\nservices = []\n\
                    binding = \"zenoh-1.10.1\"\n";
        let good = "[transport]\nlease_ms = 10000\nkeep_alive = 4\n\
                    wait_before_close_ms = 10000\nsequence = \"16bit\"\n";
        let ok = parse(&format!("{head}{good}{face}"));
        assert!(ok.policy.is_some(), "{:?}", ok.findings);
        for (transport, code, at) in [
            ("", Code::TransportMissing, "transport"),
            ("transport = 1\n", Code::BadValue, "transport"),
            (
                &good.replace("lease_ms = 10000", "lease_ms = 0"),
                Code::BadValue,
                "transport.lease_ms",
            ),
            (
                &good.replace("lease_ms = 10000\n", ""),
                Code::MissingField,
                "transport.lease_ms",
            ),
            (
                &format!("{good}batch_bytes = 65536\n"),
                Code::BadValue,
                "transport.batch_bytes",
            ),
        ] {
            let p = parse(&format!("{head}{transport}{face}"));
            assert!(p.policy.is_none(), "{transport:?}");
            assert!(
                p.findings
                    .iter()
                    .any(|f| f.code == code && f.at == at && f.face.is_none()),
                "{transport:?}: {:?}",
                p.findings
            );
        }
    }

    /// `wait_under_lease` reads both values as integers (v2 §2.19): a u64
    /// above i64::MAX and a negative i64 among them; a value of another type
    /// is `transport_differs`, which the check of every key reports.
    #[test]
    fn wait_under_lease_reads_integers_and_a_wrong_type_differs() {
        let p = parse(
            "profile = \"link.v2\"\nsystem = \"lab\"\nservices = []\n\
             binding = \"zenoh-1.10.1\"\n[transport]\nlease_ms = 10000\nkeep_alive = 4\n\
             wait_before_close_ms = 10000\nsequence = \"32bit\"\n[face.rf]\n\
             far = \"ground\"\nattach = \"client\"\n\
             select = { link_protocols = [\"unixsock-stream\"] }\nclass = \"constrained\"\n\
             expose = \"none\"\nmax_outage_s = 3600\nlink_bps = 1000000\nloss_ppm = 0\n\
             arq = true\nreply_timeout_ms = 15000\n",
        )
        .policy
        .expect("a policy");
        let wbc = TransportKey::WaitBeforeClose.path();
        let lease = TransportKey::Lease.path();
        let found = |pairs: &[(&str, Value)]| -> Vec<(&'static str, String)> {
            // A router that stamps nothing, as the generator writes it.
            let stated = StatedTransport(
                pairs
                    .iter()
                    .map(|(k, v)| ((*k).to_owned(), v.clone()))
                    .chain([("timestamping/enabled".to_owned(), Value::from(false))])
                    .collect(),
            );
            check_transport(&p, &stated, None)
                .into_iter()
                .map(|f| (f.code.as_str(), f.at))
                .collect()
        };
        let at = || "transport.wait_before_close_ms".to_owned();
        let differs = || ("transport_differs", at());
        let under = || ("wait_under_lease", at());
        assert_eq!(found(&[(wbc, Value::from(10_000_000u64))]), []);
        assert_eq!(found(&[(wbc, Value::from(u64::MAX))]), [differs()]);
        assert_eq!(found(&[(wbc, Value::from(-1i64))]), [differs(), under()]);
        assert_eq!(found(&[(wbc, Value::from("10000000"))]), [differs()]);
        assert_eq!(found(&[(wbc, Value::from(1.0e7))]), [differs()]);
        assert_eq!(
            found(&[
                (lease, Value::from("10000")),
                (wbc, Value::from(10_000_000u64))
            ]),
            [("transport_differs", "transport.lease_ms".to_owned())]
        );
    }

    /// A `null` among the eight keys (v2 §2.19, 0.18): left out at
    /// `routing/interests/timeout`, which zenoh fills with its default, so
    /// the key is not stated and reads at the binding's; a value stated,
    /// and none zenoh runs, at each of the seven other keys.
    #[test]
    fn a_null_reads_as_left_out_at_the_interests_timeout_alone() {
        let policy = |interests_ms: u64| {
            parse(&format!(
                "profile = \"link.v2\"\nsystem = \"lab\"\nservices = []\n\
                 binding = \"zenoh-1.10.1\"\n[transport]\nlease_ms = 10000\nkeep_alive = 4\n\
                 wait_before_close_ms = 10000\nsequence = \"32bit\"\n\
                 interests_timeout_ms = {interests_ms}\n[face.rf]\n\
                 far = \"ground\"\nattach = \"client\"\n\
                 select = {{ link_protocols = [\"unixsock-stream\"] }}\nclass = \"constrained\"\n\
                 expose = \"none\"\nmax_outage_s = 3600\nlink_bps = 1000000\nloss_ppm = 0\n\
                 arq = true\nreply_timeout_ms = 15000\n"
            ))
            .policy
            .expect("a policy")
        };
        // The router's file, read from its tree: every key the policy's but
        // the one written `null`, and no stamp.
        let router = |null_at: TransportKey| {
            let mut tree = serde_json::json!({
                "transport": {
                    "link": {"tx": {
                        "lease": 10_000, "keep_alive": 4, "batch_size": 65_535,
                        "sequence_number_resolution": "32bit",
                        "queue": {"congestion_control": {"block": {
                            "wait_before_close": 10_000_000,
                        }}},
                    }},
                    "unicast": {"open_timeout": 10_000, "accept_timeout": 10_000},
                },
                "routing": {"interests": {"timeout": 10_000}},
                "timestamping": {"enabled": false},
            });
            let mut node = &mut tree;
            for part in null_at.path().split('/') {
                node = node.get_mut(part).expect("the path");
            }
            *node = Value::Null;
            StatedTransport::read(&tree)
        };
        let found = |p: &FacePolicy, r: &StatedTransport| -> Vec<(&'static str, String)> {
            check_transport(p, r, None)
                .into_iter()
                .map(|f| (f.code.as_str(), f.at))
                .collect()
        };
        let defaults = Binding::Zenoh1_10_1.defaults();
        let interests = TransportKey::InterestsTimeout;

        // At the interests timeout: kept as written, not stated, the default.
        let r = router(interests);
        assert_eq!(r.0.get(interests.path()), Some(&Value::Null));
        assert!(r.null_left_out(interests));
        assert!(!r.states(interests));
        assert_eq!(r.runs(interests, &defaults), Value::from(10_000u64));
        // Under a policy at the default it is the policy's: no finding.
        assert_eq!(found(&policy(10_000), &r), []);
        // Under another it is the default, not the policy's.
        assert_eq!(
            found(&policy(40_000), &r),
            [("transport_differs", interests.at())]
        );
        // The fork's default there is the same, so it reads alike.
        assert_eq!(
            r.runs(interests, &Binding::Zm1_10_2R1.defaults()),
            Value::from(10_000u64)
        );

        // At each other key: a value stated, which is no value zenoh runs.
        for key in TransportKey::ALL {
            if key == interests {
                continue;
            }
            let r = router(key);
            assert!(!r.null_left_out(key), "{}", key.key());
            assert!(r.states(key), "{}", key.key());
            assert_eq!(r.runs(key, &defaults), Value::Null, "{}", key.key());
            // `wait_under_lease` has no integer to read, and skips it.
            assert_eq!(
                found(&policy(10_000), &r),
                [("transport_differs", key.at())],
                "{}",
                key.key()
            );
        }

        // Left out and `null` read alike, as a file that omits the key.
        let omitted = StatedTransport::default();
        assert!(!omitted.states(interests) && !omitted.null_left_out(interests));
        assert_eq!(
            omitted.runs(interests, &defaults),
            r.runs(interests, &defaults)
        );
    }

    /// A router's timestamping read at its mode (v2 §2.19, core §4.1):
    /// a boolean whatever the mode, a value per mode, or zenoh 1.10.1's
    /// default where neither is stated, on for a router only; no mode is
    /// zenohd's `router`.
    #[test]
    fn a_routers_timestamping_is_read_at_its_mode() {
        let stamps = |mode: Option<&str>, enabled: Option<Value>| {
            let mut m = BTreeMap::new();
            if let Some(mode) = mode {
                m.insert("mode".to_owned(), Value::from(mode));
            }
            if let Some(e) = enabled {
                m.insert("timestamping/enabled".to_owned(), e);
            }
            StatedTransport(m).stamps()
        };
        assert!(stamps(None, None), "zenohd's router stamps by default");
        assert!(stamps(Some("router"), None));
        assert!(!stamps(Some("peer"), None));
        assert!(!stamps(Some("client"), None));
        assert!(stamps(Some("peer"), Some(Value::from(true))));
        assert!(!stamps(Some("router"), Some(Value::from(false))));
        let off = serde_json::json!({"router": false, "peer": false});
        assert!(!stamps(None, Some(off.clone())));
        assert!(!stamps(Some("peer"), Some(off)));
        // A per-mode value that leaves the router's mode out is its default.
        assert!(stamps(
            Some("router"),
            Some(serde_json::json!({"peer": false}))
        ));
        assert!(stamps(
            Some("peer"),
            Some(serde_json::json!({"peer": true}))
        ));
        // The generator's posture, read back: a router that stamps nothing.
        let written = StatedTransport::read(&serde_json::json!({
            "mode": "router",
            "timestamping": {"enabled": {"router": false, "peer": false}},
        }));
        assert!(!written.stamps());
        assert_eq!(TIMESTAMPING_OFF.len(), 2);
        // Both its paths, each off, whatever the order.
        for path in ["timestamping/enabled/router", "timestamping/enabled/peer"] {
            assert!(
                TIMESTAMPING_OFF.contains(&(path, false)),
                "{path} in {TIMESTAMPING_OFF:?}"
            );
        }
        // A `null`, as zenoh reads it: left out, at the mode's default.
        assert!(stamps(Some("router"), Some(serde_json::Value::Null)));
        assert!(stamps(
            Some("router"),
            Some(serde_json::json!({"router": null, "peer": false}))
        ));
        assert!(!stamps(
            Some("peer"),
            Some(serde_json::json!({"router": false, "peer": null}))
        ));
        let null_mode = StatedTransport::read(&serde_json::json!({
            "mode": null,
            "timestamping": {"enabled": {"peer": false}},
        }));
        assert!(null_mode.stamps(), "a `null` mode runs as a router");
        // A `mode` zenoh refuses, a string that is none of its three or no
        // string, reads as `router` too (link.v2 0.22 §2.19): never a mode
        // of its own, off by default and with no entry per mode.
        for refused in [
            serde_json::json!("bogus"),
            serde_json::json!("Router"),
            serde_json::json!(5),
        ] {
            let read = |enabled: Option<Value>| {
                let mut m = BTreeMap::from([("mode".to_owned(), refused.clone())]);
                if let Some(e) = enabled {
                    m.insert("timestamping/enabled".to_owned(), e);
                }
                StatedTransport(m).stamps()
            };
            assert!(read(None), "{refused}: a router's default, on");
            assert!(
                read(Some(serde_json::json!({"peer": false}))),
                "{refused}: the router's value left out"
            );
            assert!(
                !read(Some(serde_json::json!({"router": false, "peer": false}))),
                "{refused}: off at the mode read"
            );
            assert!(!read(Some(Value::from(false))), "{refused}");
            // Its own name is no mode `timestamping/enabled` is read at.
            assert!(
                read(Some(serde_json::json!({"bogus": false, "5": false}))),
                "{refused}"
            );
        }
    }

    /// The keep-alive interval in words: exact, or "about" where the lease
    /// is no multiple of `keep_alive`.
    #[test]
    fn the_keep_alive_interval_says_when_it_rounds() {
        let t = |lease_ms, keep_alive| Transport {
            lease_ms,
            keep_alive,
            ..Binding::Zenoh1_10_1.defaults()
        };
        assert_eq!(t(240_000, 4).keep_alive_interval_words(), "60000 ms");
        assert_eq!(t(2_000, 3).keep_alive_interval_words(), "about 666 ms");
    }

    /// A put's allowance is the bound measured on rf0's face (link.v1 §2.8,
    /// #1136; `docs/zk2/measurements/wire-baseline/results/bound-*`): on
    /// `unixsock-stream` at a 222-byte batch, the largest payload in one
    /// batch at 16 and 32 bits, by QoS, and one byte more fragmented.
    #[test]
    fn a_puts_allowance_is_the_measured_bound() {
        let lane = ["unixsock-stream".to_owned()];
        let block = PutQos {
            block: true,
            ..PutQos::DATA_DROP
        };
        let express = PutQos {
            express: true,
            ..PutQos::DATA_DROP
        };
        let low = PutQos {
            priority_data: false,
            ..PutQos::DATA_DROP
        };
        for (qos, bit16, bit32) in [
            (PutQos::DATA_DROP, 212, 210),
            (block, 210, 208),
            (express, 210, 208),
            (low, 208, 206),
        ] {
            for (sequence, largest) in [(Sequence::Bit16, bit16), (Sequence::Bit32, bit32)] {
                assert!(
                    fits_batch(largest, 222, qos, sequence, &lane),
                    "{qos:?} {sequence:?}"
                );
                assert!(!fits_batch(largest + 1, 222, qos, sequence, &lane));
            }
        }
        // A payload under 128 bytes has a 1-byte length; a datagram link
        // spends nothing on the batch's length; 8 and 64 bits.
        assert_eq!(allowance(100, PutQos::DATA_DROP, Sequence::Bit16, &lane), 9);
        assert_eq!(
            allowance(16_384, PutQos::DATA_DROP, Sequence::Bit16, &lane),
            11
        );
        let serial = ["serial".to_owned(), "ws".to_owned()];
        assert_eq!(
            allowance(200, PutQos::DATA_DROP, Sequence::Bit16, &serial),
            8
        );
        let mixed = ["serial".to_owned(), "udp".to_owned()];
        assert_eq!(
            allowance(200, PutQos::DATA_DROP, Sequence::Bit16, &mixed),
            10
        );
        assert_eq!(allowance(200, PutQos::DATA_DROP, Sequence::Bit8, &lane), 9);
        assert_eq!(
            allowance(200, PutQos::DATA_DROP, Sequence::Bit64, &lane),
            13
        );
    }

    /// The window and the handshake's air (v2 §2.16): RF's 324 full
    /// batches a lease fit 16 bits' window and not 8 bits'.
    #[test]
    fn the_sequence_window_and_the_handshake_are_integer_arithmetic() {
        assert!(!window_filled(Sequence::Bit16, 222, 240_000, 2_400));
        assert!(window_filled(Sequence::Bit8, 222, 240_000, 2_400));
        assert!(under_handshake(10_000, 293));
        assert!(!under_handshake(40_000, 293));
        assert!(!under_handshake(2_560, 2_400));
        assert!(under_handshake(2_559, 2_400));
        assert!(!reply_short(15_000, 2_400, 222));
        assert!(reply_short(11_000, 2_400, 222));
    }

    /// An empty `link_protocols`, which zenoh 1.10.1 refuses to load, is
    /// read as absent: the subject selects every link protocol (§2.15,
    /// 0.4).
    #[test]
    fn an_empty_link_protocol_list_reads_as_absent() {
        let radio = face("ground", &["unixsock-stream"]);
        let block = |links: Option<Vec<String>>| BlockSubjects {
            posture: Posture::Deny,
            subjects: vec![BlockSubject {
                id: "local".into(),
                usernames: vec!["local".into()],
                link_protocols: links,
                ..BlockSubject::default()
            }],
            policies: vec![BlockPolicy {
                subjects: vec!["local".into()],
            }],
        };
        let found = |links| check_subjects("radio", &radio, &block(links));
        assert_eq!(found(Some(Vec::new())), found(None));
        assert_eq!(found(None).len(), 1);
    }

    #[test]
    fn the_batch_against_the_lease_is_integer_arithmetic() {
        assert!(within_lease(1000, 2400, 10_000));
        assert!(!within_lease(1024, 2400, 10_000));
        assert!(within_lease(65_535, MAX_U32, MAX_U32));
    }

    /// The far side of a link.v2 face (v2 §2.20, §2.21): its reply timeout
    /// raises a shorter one, never a longer one; a face without ARQ
    /// re-declares; its session runs the eight `[transport]` keys; a
    /// `link.v1` policy and a face the policy does not name are refused.
    #[test]
    fn a_far_side_reads_its_face_of_a_link_v2_policy() {
        use std::time::Duration;
        let text = "profile = \"link.v2\"\nsystem = \"lab\"\nservices = []\n\
                    binding = \"zenoh-1.10.1\"\n\
                    [transport]\nlease_ms = 240000\nkeep_alive = 4\n\
                    wait_before_close_ms = 240000\nsequence = \"16bit\"\nbatch_bytes = 222\n\
                    [face.rf]\nfar = \"ground\"\nattach = \"client\"\n\
                    select = { link_protocols = [\"unixsock-stream\"] }\n\
                    class = \"constrained\"\nexpose = \"none\"\nmax_outage_s = 3600\n\
                    link_bps = 2400\nloss_ppm = 50000\narq = false\nreply_timeout_ms = 15000\n";
        let parsed = parse(text);
        let policy = parsed.policy.expect("a policy");
        let far = policy.far_side("rf").expect("its face");
        assert_eq!(far.reply_timeout(), Duration::from_secs(15));
        assert_eq!(
            far.at_least(Duration::from_secs(1)),
            Duration::from_secs(15)
        );
        assert_eq!(
            far.at_least(Duration::from_secs(30)),
            Duration::from_secs(30)
        );
        assert!(
            far.redeclares(),
            "no ARQ: a silent subscription is declared again"
        );
        assert_eq!(
            FarSide::silence(Duration::from_secs(300)),
            Duration::from_secs(600)
        );
        let keys = far.session_keys();
        assert_eq!(keys.len(), 8);
        assert_eq!(
            keys[2],
            (TransportKey::WaitBeforeClose, Value::from(240_000_000u64)),
            "wait_before_close in µs"
        );
        assert!(matches!(
            policy.far_side("sbd"),
            Err(FarSideRefusal::NoFace { faces, .. }) if faces == ["rf"]
        ));
        let v1 = FacePolicy {
            profile: Profile::V1,
            transport: None,
            ..policy
        };
        assert_eq!(v1.far_side("rf"), Err(FarSideRefusal::NotV2));
    }

    /// `clocks_agree` (v2 §2.1, §2.22): a boolean, `false` where the face
    /// states none; the far side reads it, and the plan states it only when
    /// true.
    #[test]
    fn a_face_states_whether_its_clocks_agree() {
        let text = |more: &str| {
            format!(
                "profile = \"link.v2\"\nsystem = \"lab\"\nservices = []\n\
                 binding = \"zenoh-1.10.1\"\n\
                 [transport]\nlease_ms = 240000\nkeep_alive = 4\n\
                 wait_before_close_ms = 240000\nsequence = \"16bit\"\nbatch_bytes = 222\n\
                 [face.rf]\nfar = \"ground\"\nattach = \"client\"\n\
                 select = {{ link_protocols = [\"unixsock-stream\"] }}\n\
                 class = \"constrained\"\nexpose = \"none\"\nmax_outage_s = 3600\n\
                 link_bps = 2400\nloss_ppm = 50000\narq = true\nreply_timeout_ms = 15000\n{more}"
            )
        };
        let far = |more: &str| {
            let policy = parse(&text(more)).policy.expect("a policy");
            policy.far_side("rf").expect("its face")
        };
        assert!(!far("").clocks_agree && !far("").refuses_late());
        assert!(!far("clocks_agree = false\n").refuses_late());
        assert!(far("clocks_agree = true\n").refuses_late());
        for bad in ["\"yes\"", "1", "[true]"] {
            let parsed = parse(&text(&format!("clocks_agree = {bad}\n")));
            assert!(parsed.policy.is_none(), "{bad}");
            assert!(
                parsed
                    .findings
                    .iter()
                    .any(|f| f.code == Code::BadValue && f.at == "clocks_agree"),
                "{bad}: {:?}",
                parsed.findings
            );
        }
    }

    /// v2 §2.17, as a linter words it (#979): [`lint_contract`] names what
    /// [`contract_findings`] names, in its order, each `packed_required`.
    /// A stream that can be packed is told to pack it; an explicit stream
    /// cannot (core E044), and is not. An operation is not bound, nor a
    /// resource on the host bus, nor a contract that lists `link.v1`.
    #[test]
    fn a_linter_words_the_packed_requirement_by_what_the_author_can_do() {
        let load = |uses: &str| {
            let text = format!(
                "[interface]\nname = \"box\"\nmajor = 1\nminor = 0\nuses = [\"{uses}\"]\n\n\
                 [resources.level]\nkind = \"stream\"\ntype = {{ raw = \"text/plain\" }}\n\
                 annotations = {{ \"link.exposure\" = \"link\" }}\n\n\
                 [resources.image]\nkind = \"stream\"\nexplicit = true\n\
                 type = {{ raw = \"image/jpeg\" }}\n\
                 annotations = {{ \"link.exposure\" = \"link\" }}\n\n\
                 [resources.reset]\nkind = \"operation\"\n\
                 request = {{ raw = \"text/plain\" }}\nresponse = {{ raw = \"text/plain\" }}\n\
                 annotations = {{ \"link.exposure\" = \"link\" }}\n\n\
                 [resources.home]\nkind = \"stream\"\ntype = {{ raw = \"text/plain\" }}\n"
            );
            let l = crate::contract::load_str(&text, std::path::Path::new("."), None);
            l.contract.unwrap_or_else(|| panic!("{uses}: {}", l.report))
        };
        let c = load(PROFILE_V2);
        let lints = lint_contract(&c);
        let found = contract_findings(&c);
        assert_eq!(
            lints.iter().map(|l| l.at.as_str()).collect::<Vec<_>>(),
            ["box.v1/@stream/image", "box.v1/stream/level"]
        );
        assert_eq!(
            found.iter().map(|f| f.at.as_str()).collect::<Vec<_>>(),
            lints.iter().map(|l| l.at.as_str()).collect::<Vec<_>>()
        );
        assert!(
            found
                .iter()
                .all(|f| f.code == Code::PackedRequired && f.is_error() && f.face.is_none()),
            "{found:?}"
        );
        assert!(
            lints
                .iter()
                .all(|l| l.profile == "link.v2" && l.token == "packed_required" && l.key.is_none()),
            "{lints:?}"
        );
        assert_eq!(
            lints[0].to_string(),
            "error[link.v2 packed_required] box.v1/@stream/image: it is exposed `link`, and \
             an explicit stream is never packed (core E044): keep it on the host bus, or \
             declare a stream that is not explicit and pack it"
        );
        assert_eq!(
            lints[1].to_string(),
            "error[link.v2 packed_required] box.v1/stream/level: it is exposed `link`, and \
             its type is not packed (core §7.6): pack it, or keep it on the host bus"
        );
        let v1 = load("link.v1");
        assert_eq!(lint_contract(&v1), []);
        assert_eq!(contract_findings(&v1), []);
    }
}
