//! The zk2 access-control plan (spec §11, #612 FJ7): what an enrollment
//! asks for, the router block it compiles to, and how a router's configured
//! block compares.
//!
//! Six documents cross the wire here. [`Enrollment`] comes *in*: the TOML
//! a deployment writes, binding transport identities (certificate CNs,
//! usrpwd user names) to the services, archives and tools they run, with
//! each one's bindings and calls. It is here rather than beside the planner
//! because a `Deserialize` shape is somebody else's file format, which is
//! the placement rule's whole test. [`AclPlan`] goes *out* as the plan,
//! [`AclCheck`] as `--check`'s verdict, [`AclExplain`] as `--explain`'s
//! answer, [`FaceCheck`] as `check face`'s verdict on a router's
//! constrained faces (`link.v1` §2.15), and [`AclConfigDoc`] and
//! [`DownsamplingDoc`] are the `access_control` and `downsampling` blocks
//! as zenoh's own loader parsed them, the observed side of a check.
//!
//! A face policy's plan is `link.v1`'s own shape (§2.3, `plan.json`),
//! [`FacePlan`], carried whole in [`AclPlan::faces`]: `zenkey-model` owns
//! it, and its conformance fixture pins it field for field. What is pinned
//! here is where it sits in the plan, and the router's `downsampling` block
//! beside the `access_control` one (#769, LB).
//!
//! The rule, subject and policy vocabulary is **zenoh 1.10's**, verbatim:
//! `zenoh-config-1.10.1/src/lib.rs`, `AclConfig` (`enabled`,
//! `default_permission`, `rules`, `subjects`, `policies`), `AclConfigRule`
//! (`id`, `key_exprs`, `messages`, `flows`, `permission`), `AclMessage` (the
//! nine snake_case message kinds), `InterceptorFlow` (`egress`, `ingress`),
//! `AclConfigSubjects`, `AclConfigPolicyEntry` and `DownsamplingItemConf`;
//! the gateway's is `zenoh-config-1.10.1/src/gateway.rs`. The planner is
//! [`crate::model::acl`]; nothing here computes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use zenkey_model::link::{Binding, Downsampling, FacePlan, Finding as LinkFinding, Transport};

use super::asked::Asked;
use super::judgement::Judgement;

// ── The enrollment file ───────────────────────────────────────────────────

/// The enrollment file `zenctl acl gen --enrollment` reads (spec §11).
///
/// A **principal** is a transport identity: a certificate CN or a usrpwd
/// user name, never a zid (§11.3: `zids` subjects are unauthenticated). It
/// runs **services** (Own on each, plus what their bindings consume and the
/// operations they call), **archives** (Own, plus Consume on what they
/// record, §4.4) and **tools** (bindings and calls, with no address of their
/// own). The services, archives and tools are declared once and named by
/// the principals that run them, so two principals can run one service and
/// one principal can run many (device-as-service, §1.5).
///
/// A binding's shape is the tcgui frontend's (`examples/zk2/tcgui/
/// frontend.bindings.toml`, R1): a role, the interface, the providers, and
/// R2's parameter bindings. A role the contract declares in `[requires]`
/// takes its interface and resources from there.
///
/// ```toml
/// namespace = "fleet-a"                      # optional; default --namespace / context / ""
/// revoked   = ["node-7.fleet-a"]             # optional: the CNs no router lets anything through for
///
/// [[principal]]
/// user     = "thruster-l"                    # a usrpwd user name …
/// # cn     = "thruster-l.vehicle-01"         # … or the mTLS certificate CN, never both (§11.1)
/// services = ["vehicle-01/thruster-l"]
///
/// [[service]]
/// address    = "vehicle-01/thruster-l"
/// implements = ["thruster.v1"]               # its contracts: history, and the allow posture's complement
///
/// [service.bindings.cmd]                     # the role thruster.v1 requires
/// providers = ["vehicle-01/safety", "vehicle-01/teleop", "vehicle-01/autopilot"]
///
/// [[service]]
/// address = "vehicle-01/executor"
/// [service.bindings.plan]                    # a role of the component's own manifest
/// interface = "mission_plan.v1"
/// providers = ["ground/fleet-mgr"]
/// params    = { vehicle = "self.system" }    # R2
///
/// [[service.calls]]
/// interface  = "nav.v2"
/// providers  = ["vehicle-01/navigation"]
/// operations = ["set_origin"]                # default: every operation of the interface
///
/// [[archive]]
/// address = "vehicle-01/archive"
/// records = ["zk2/ground/fleet-mgr/mission_plan.v1/state/plans/vehicle-01"]
/// peers   = ["ground/archive"]
///
/// [[tool]]
/// name = "ops"
/// [tool.bindings.netif]
/// interface = "tc.netif.v1"
/// providers = ["*/tc"]
/// ```
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Enrollment {
    /// The deployment namespace (§1.6): the router sees every key with it in
    /// front. `None` takes the resolved `--namespace`, the empty namespace
    /// being the bus-root deployment.
    pub namespace: Option<String>,
    /// The revoked certificate names (§11.1, #1283): each a CN of the
    /// deployment's authority that no longer stands for anyone, a lost
    /// node's among them. A name a principal is bound by is refused here.
    #[serde(default)]
    pub revoked: Vec<String>,
    #[serde(default)]
    pub principal: Vec<PrincipalSpec>,
    #[serde(default)]
    pub service: Vec<ServiceSpec>,
    #[serde(default)]
    pub archive: Vec<ArchiveSpec>,
    #[serde(default)]
    pub tool: Vec<ToolSpec>,
}

/// One enrolled transport identity.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrincipalSpec {
    /// The subject id in the emitted config. Defaults to the user name, else
    /// the CN.
    pub id: Option<String>,
    /// The certificate common name, backed by the mTLS handshake.
    pub cn: Option<String>,
    /// A zenoh usrpwd user name.
    pub user: Option<String>,
    /// A zenoh id. Parsed only to be **refused** with its reason (§11.3):
    /// a zid is not backed by authentication.
    pub zid: Option<String>,
    /// The `[[service]]` addresses this principal runs.
    #[serde(default)]
    pub services: Vec<String>,
    /// The `[[archive]]` addresses this principal runs.
    #[serde(default)]
    pub archives: Vec<String>,
    /// The `[[tool]]` names this principal runs.
    #[serde(default)]
    pub tools: Vec<String>,
}

/// One service of the deployment (§1.5): its address, the interfaces it
/// implements, its bindings (R1, R2) and the operations it calls.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceSpec {
    /// `<system>/<service>`.
    pub address: String,
    /// The interfaces it implements, `<name>.v<major>`; none for a pure
    /// consumer. What its contracts say decides whether it uses advanced
    /// publication (§2.5), which roles it must bind (§3.2), which wildcard
    /// selectors its egress grant carries (§11.2: only those over what it
    /// serves), and, under the allow posture, the complement another
    /// principal is denied.
    #[serde(default)]
    pub implements: Vec<String>,
    /// Role → binding.
    #[serde(default)]
    pub bindings: BTreeMap<String, BindingSpec>,
    /// The operations it calls.
    #[serde(default)]
    pub calls: Vec<CallsSpec>,
    /// Whether the deployment turns its owner heartbeats on
    /// (`freshness.v2` §2.4, `zenkey::ServiceConfig::owner_heartbeat`):
    /// read by a face policy's plan alone, which warns of a `link.v1` face
    /// that a heartbeat of one of its interfaces crosses, since no owner
    /// heartbeat crosses one (`link.v1` §2.3, §2.9; #1145). It changes no
    /// grant: a consumer is granted both keys already (§11.1 Consume).
    #[serde(default)]
    pub owner_heartbeat: bool,
}

/// An archive (§4.4): Own on its prefix, Consume on what it records.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveSpec {
    /// `<system>/<service>`.
    pub address: String,
    /// The origin selectors it records: zk2 keys or key expressions over an
    /// owner's state, positions 2 and 3 naming the owner (`*` allowed).
    #[serde(default)]
    pub records: Vec<String>,
    /// The archives on the owners' side it aligns from (§4.4), by address.
    #[serde(default)]
    pub peers: Vec<String>,
}

/// A tool: bindings, calls and inspected services, and no address of its
/// own. A tool appears in no binding graph (it holds no instance token),
/// and `self.system` / `self.service` mean nothing to it (R2). "Tool" is a
/// role a principal plays (§11.1, 0.27): a principal that runs services
/// may run a tool too, and holds both sets of grants.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolSpec {
    /// A plain chunk, naming the tool in rule ids.
    pub name: String,
    /// Reads the routers' admin space, for S4's check, the doctor and the
    /// mesh (§4.2, §11.1 Tool, 0.15, 0.50): `@/*/router`, the storage
    /// manager's status subtree and `@/*/*`, and none of the routers'
    /// declaration records, which a GET can freeze a router with (#894).
    /// Under `deny`, no grant reaches the admin space otherwise.
    #[serde(default)]
    pub admin: bool,
    #[serde(default)]
    pub bindings: BTreeMap<String, BindingSpec>,
    #[serde(default)]
    pub calls: Vec<CallsSpec>,
    /// The services it inspects without binding or calling them (§11.1,
    /// 0.27): presence alone — liveliness reads and the descriptor, on each
    /// one's `…/@zk/**` — and none of their data. Service addresses, exact
    /// or wildcard, as a binding's providers: a doctor or `zenctl service
    /// list` reads `*/*`.
    #[serde(default)]
    pub inspects: Vec<String>,
}

/// One role's binding (R1, R2).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindingSpec {
    /// The required interface. Taken from the contract's `[requires.<role>]`
    /// when the holder implements one that declares the role; required
    /// otherwise (a role of the component's own manifest, §3.1).
    pub interface: Option<String>,
    /// Service addresses, exact (`vehicle-01/teleop`) or wildcard
    /// (`vehicle-01/*`, `*/tc`).
    #[serde(default)]
    pub providers: Vec<String>,
    /// The resources consumed, by template. Default: the contract's
    /// requirement, else every stream, state and event resource.
    pub resources: Option<Vec<String>>,
    /// R2: template parameter → value, `self.system` or `self.service`.
    #[serde(default)]
    pub params: BTreeMap<String, String>,
    /// The consumer reads with history (§2.5): it is granted the `@adv`
    /// subtrees of the resources that declare `history`.
    #[serde(default)]
    pub history: bool,
}

/// The operations one holder calls on one interface (§11.1 Call).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallsSpec {
    pub interface: String,
    /// The services called, exact or wildcard. A wildcard is a fan-out
    /// (O2, O6) only to an operation declared `fanout = "allowed"`; any
    /// other one refuses it, and the grant lets that refusal through.
    #[serde(default)]
    pub providers: Vec<String>,
    /// Operation templates, or templated operations with their parameters
    /// given in place (`set/duty` for `set/{group}`): each a grant of its
    /// own, so a deployment grants `config.v1`'s acts one by one, group by
    /// group (config.v1 §2.21). Default: every operation of the interface.
    pub operations: Option<Vec<String>>,
    /// Template parameter → value, as a binding's (R2).
    #[serde(default)]
    pub params: BTreeMap<String, String>,
}

// ── zenoh 1.10's vocabulary ───────────────────────────────────────────────

/// `AclMessage` as zenoh 1.10 spells it (`zenoh-config-1.10.1/src/lib.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AclMessage {
    Put,
    Delete,
    DeclareSubscriber,
    Query,
    DeclareQueryable,
    Reply,
    LivelinessToken,
    DeclareLivelinessSubscriber,
    LivelinessQuery,
}

impl AclMessage {
    /// Every kind, in zenoh's declaration order.
    pub const ALL: [AclMessage; 9] = [
        AclMessage::Put,
        AclMessage::Delete,
        AclMessage::DeclareSubscriber,
        AclMessage::Query,
        AclMessage::DeclareQueryable,
        AclMessage::Reply,
        AclMessage::LivelinessToken,
        AclMessage::DeclareLivelinessSubscriber,
        AclMessage::LivelinessQuery,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            AclMessage::Put => "put",
            AclMessage::Delete => "delete",
            AclMessage::DeclareSubscriber => "declare_subscriber",
            AclMessage::Query => "query",
            AclMessage::DeclareQueryable => "declare_queryable",
            AclMessage::Reply => "reply",
            AclMessage::LivelinessToken => "liveliness_token",
            AclMessage::DeclareLivelinessSubscriber => "declare_liveliness_subscriber",
            AclMessage::LivelinessQuery => "liveliness_query",
        }
    }

    /// The snake_case token back to the kind, which `--explain` reads.
    pub fn parse(token: &str) -> Option<AclMessage> {
        AclMessage::ALL.into_iter().find(|m| m.as_str() == token)
    }
}

/// `InterceptorFlow` as zenoh 1.10 spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AclFlow {
    Egress,
    Ingress,
}

impl AclFlow {
    pub fn as_str(self) -> &'static str {
        match self {
            AclFlow::Egress => "egress",
            AclFlow::Ingress => "ingress",
        }
    }
}

/// `Permission` as zenoh 1.10 spells it: a rule's permission, and the
/// block's `default_permission` (the posture, §11.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AclPermission {
    Allow,
    Deny,
}

impl AclPermission {
    pub fn as_str(self) -> &'static str {
        match self {
            AclPermission::Allow => "allow",
            AclPermission::Deny => "deny",
        }
    }
}

// ── The plan ──────────────────────────────────────────────────────────────

/// `zenctl acl gen`: the `access_control` block, every rule naming the grant
/// it instantiates and the spec fact it exists for.
#[derive(Debug, Clone, Serialize)]
pub struct AclPlan {
    /// The namespace every key expression below starts with (§1.6); empty
    /// for the bus-root deployment.
    pub namespace: String,
    /// The posture (§11.2): `deny`, where grants are allows (RECOMMENDED),
    /// or `allow`, where each grant is compiled into denies of its
    /// complement.
    pub default_permission: AclPermission,
    /// The contract revisions the plan was compiled from, as
    /// `<iface>@sha256:<hex>`, sorted. Under `allow` the complement is
    /// these revisions' resources: a later revision's new ones are not
    /// denied until the plan is regenerated (§11.2).
    pub contracts: Vec<String>,
    /// The constrained faces this block also guards (§8.5), from a face
    /// policy: each one's `link.v1` plan (§2.3), faces sorted by name. Its
    /// denies are rules `face:<face>:<id>` in the far principal's policy
    /// (`link.v1` §2.4).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub faces: Vec<FacePlan>,
    /// The zenoh the router runs, from a `link.v2` face policy (`link.v2`
    /// §2.4): it names the defaults a check reads a transport key the
    /// router's configuration omits at (§2.19). Absent with no transport.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binding: Option<Binding>,
    /// The binding's name as the policy spells it, with `binding` (#1204):
    /// `zm-1.10.2-r2` where `binding` is `zm-1.10.2-r1`'s, which it reads as
    /// (`link.v2` §2.4). What the generated block's comment names; the
    /// report's `binding` stays the binding's own name.
    #[serde(skip)]
    pub binding_name: Option<String>,
    /// The router's transport, from a `link.v2` face policy (§2.16): the
    /// `transport`, `routing` and `timestamping` blocks the generator
    /// writes beside `access_control`, and for the far end (§2.18). Absent for a
    /// `link.v1` policy, which states none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<Transport>,
    /// The id of the catalog the far side decodes with, when the policy
    /// names one (`link.v2` §2.1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalog: Option<String>,
    pub rules: Vec<AclRule>,
    pub subjects: Vec<AclSubject>,
    pub policies: Vec<AclPolicy>,
    /// The router's `downsampling` block, as `DownsamplingItemConf` will
    /// carry it: one item per face whose plan has a rule (`link.v1` §2.8),
    /// its key expressions under the namespace.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub downsampling: Vec<Downsampling>,
    /// The near router's `gateway` block, for a far router attached in a
    /// south region (§8.5, U23).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gateway: Option<AclGateway>,
    /// The near router's `region_name`, for a face whose far router holds
    /// its region south (link.v2 §2.5, `north-region`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_name: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<AclWarning>,
    /// Principals the plan could not place, and why. A refused principal is
    /// **omitted** from `subjects` and `policies` and named here: the plan
    /// is still emitted around it, and the verb exits 1 for it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub refusals: Vec<AclRefusal>,
}

/// One rule, as `AclConfigRule` will carry it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AclRule {
    pub id: String,
    pub permission: AclPermission,
    /// Always spelled: zenoh warns about a rule without `flows` and reads it
    /// as both.
    pub flows: Vec<AclFlow>,
    pub messages: Vec<AclMessage>,
    pub key_exprs: Vec<String>,
    /// The grant shape this rule instantiates (§11.1, §11.2, §8.5).
    pub grant: AclGrantKind,
    /// The service, archive or tool whose grant it is (`<system>/<service>`,
    /// or `tool.<name>`), or the principal whose complement it denies.
    /// Absent on a rule every principal shares, and on a deny of a face
    /// with several far principals, which stands in the policy of each
    /// (`link.v2` §2.5): its id names the face.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holder: Option<String>,
    /// The spec fact it exists for.
    pub cite: String,
}

/// The closed vocabulary of grant shapes a rule instantiates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AclGrantKind {
    /// Own (§11.1): writes, queryables and tokens under the service's
    /// prefix and its verbatim subtrees; and on egress, the interest in its
    /// own keys.
    Own,
    /// §11.2: the consumer and caller selectors that intersect a provider's
    /// keys without being included in them, granted on the provider's
    /// egress (egress is checked by inclusion against the selector).
    FanIn,
    /// §11.2: the same selectors, for the provider's ingress `reply`,
    /// refusals included.
    FanInReply,
    /// Consume (§11.1): subscribe or GET on what the bindings name.
    Consume,
    /// Consume's `@adv` subtrees, for a consumer that reads with history
    /// (§2.5, §11.1).
    History,
    /// Consume and Call (0.8): liveliness reads on the `@zk` subtree of each
    /// service named (§8.1), and the descriptor (0.14); a tool's inspected
    /// services hold this alone (0.27).
    Presence,
    /// Call (§11.1): query on specific `…/@op/<op>` keys.
    Call,
    /// Contract bundles are open (§11.1).
    Contracts,
    /// Under `allow` (§11.2): another service's writes, serving and tokens,
    /// denied.
    DenyWrite,
    /// Under `allow`: the reads a principal's grants do not name, denied on
    /// ingress.
    DenyRead,
    /// Under `allow`: the same complement, denied on egress toward the
    /// principal, which a wildcard selector does not escape: puts, tokens
    /// and value replies are checked against their own concrete keys.
    DenyReceive,
    /// Under `allow` (#684, F-80): no principal declares a queryable in the
    /// routers' admin space, `@/**`, which the routers serve themselves.
    DenyAdminSpace,
    /// A tool that reads the routers' admin space (§4.2, §11.1 Tool, 0.15):
    /// query on the router documents and their subtree, never namespaced.
    AdminRead,
    /// A far router in a south region (§8.5, U23): this router's queryables
    /// over what the far side may query, declared toward it, without which
    /// it routes no query here (measured, #612 FJ7).
    FaceDeclarations,
    /// A constrained face's `zk` deny (§8.5, `link.v1` §2.6): no `@zk`
    /// traffic across it, never omitted.
    FacePresence,
    /// A constrained face's `adv` deny (`link.v1` §2.6): advanced
    /// publication's tokens, heartbeats and history stay home.
    FaceAdv,
    /// A constrained face's `admin` deny (`link.v1` §2.6): the routers'
    /// admin space, never namespaced.
    FaceAdmin,
    /// A constrained face's exposure denies (`link.v1` §2.7): the pushes of
    /// every resource that does not cross, wholesale per kind token or per
    /// interface.
    FaceExposure,
    /// The revoked certificate names (§11.2, #1283): every message, both
    /// ways, on every key a zk2 deployment spells.
    DenyRevoked,
}

impl AclGrantKind {
    pub fn as_str(self) -> &'static str {
        match self {
            AclGrantKind::Own => "own",
            AclGrantKind::FanIn => "fan_in",
            AclGrantKind::FanInReply => "fan_in_reply",
            AclGrantKind::Consume => "consume",
            AclGrantKind::History => "history",
            AclGrantKind::Presence => "presence",
            AclGrantKind::Call => "call",
            AclGrantKind::Contracts => "contracts",
            AclGrantKind::DenyWrite => "deny_write",
            AclGrantKind::DenyRead => "deny_read",
            AclGrantKind::DenyReceive => "deny_receive",
            AclGrantKind::DenyAdminSpace => "deny_admin_space",
            AclGrantKind::AdminRead => "admin_read",
            AclGrantKind::FaceDeclarations => "face_declarations",
            AclGrantKind::FacePresence => "face_presence",
            AclGrantKind::FaceAdv => "face_adv",
            AclGrantKind::FaceAdmin => "face_admin",
            AclGrantKind::FaceExposure => "face_exposure",
            AclGrantKind::DenyRevoked => "deny_revoked",
        }
    }
}

/// One subject, as `AclConfigSubjects` will carry it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AclSubject {
    pub id: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cert_common_names: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub usernames: Vec<String>,
    /// The link protocols it is selected by, empty for every one. A router
    /// with constrained faces narrows each principal's subject off the faces
    /// whose far principal it is not, and under `allow` each face has a
    /// subject of its own, bound by no identity, selected by its link
    /// protocols alone (`link.v1` §2.4, 0.3).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub link_protocols: Vec<String>,
    /// What it runs: service and archive addresses, `tool.<name>`; empty
    /// for a face's own subject. Not a zenoh field: the JSON5 block carries
    /// it as a comment.
    pub runs: Vec<String>,
}

/// One policy, as `AclConfigPolicyEntry` will carry it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AclPolicy {
    pub id: String,
    pub rules: Vec<String>,
    pub subjects: Vec<String>,
}

/// The near router's `gateway` block, as `GatewayConf` will carry it
/// (`zenoh-config-1.10.1/src/gateway.rs`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AclGateway {
    /// One entry per south subregion; a remote takes the first whose
    /// filters match it.
    pub south: Vec<GatewaySouth>,
}

/// One south subregion: a remote matches it when it matches any filter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GatewaySouth {
    pub filters: Vec<GatewayFilter>,
}

/// One filter: a remote matches it when it matches every field given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GatewayFilter {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub modes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub region_names: Vec<String>,
}

/// One thing the plan wants said beside a principal or a holder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AclWarning {
    pub kind: AclWarningKind,
    /// The principal, service, archive or tool it is about, when it is about
    /// one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    pub text: String,
    pub cite: String,
}

/// The closed vocabulary of plan warnings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AclWarningKind {
    /// The posture is `allow`: the facts it rests on are stated (§11.2,
    /// §11.3).
    AllowPosture,
    /// A service implements a contract whose required role the enrollment
    /// leaves unbound: the owner will not start (§3.2).
    RoleUnbound,
    /// A binding or call names an exact provider no `[[service]]` or
    /// `[[archive]]` declares: it gets no Own grant from this plan.
    ProviderNotEnrolled,
    /// A binding or call names an enrolled provider whose `implements` does
    /// not list the interface.
    ProviderDoesNotImplement,
    /// A service, archive or tool no placed principal runs: none of its
    /// grants is emitted.
    NotRun,
    /// `history = true` on a binding none of whose resources declares
    /// `history`: no `@adv` subtree is granted.
    HistoryNotDeclared,
    /// `implements` names an interface whose contract was not given: the
    /// service's `@adv` subtrees and, under `allow`, its complement are not
    /// known from it.
    ContractNotGiven,
    /// Under `allow`: part of a surface is granted and the rest cannot be
    /// denied by inclusion (§11.3), so the members no other principal is
    /// granted stay readable.
    ComplementPartial,
    /// A warning of the face policy's linter (`link.v1` §2.1): a batch that
    /// takes more than a third of the lease to cross (§2.10). The plan's
    /// own warnings are each face's `findings`.
    FacePolicy,
    /// A far principal reads with history: across a constrained face the
    /// plan denies `@adv` (`link.v1` §2.6), so its history grant is
    /// withheld, and it reads live.
    HistoryAcrossFace,
    /// Another subject of the plan can match a session that shows a revoked
    /// certificate, and what any subject of a session allows is allowed
    /// (§11.2, #1283).
    RevokedStillMatched,
}

impl AclWarningKind {
    pub fn as_str(self) -> &'static str {
        match self {
            AclWarningKind::AllowPosture => "allow_posture",
            AclWarningKind::RoleUnbound => "role_unbound",
            AclWarningKind::ProviderNotEnrolled => "provider_not_enrolled",
            AclWarningKind::ProviderDoesNotImplement => "provider_does_not_implement",
            AclWarningKind::NotRun => "not_run",
            AclWarningKind::HistoryNotDeclared => "history_not_declared",
            AclWarningKind::ContractNotGiven => "contract_not_given",
            AclWarningKind::ComplementPartial => "complement_partial",
            AclWarningKind::FacePolicy => "face_policy",
            AclWarningKind::HistoryAcrossFace => "history_across_face",
            AclWarningKind::RevokedStillMatched => "revoked_still_matched",
        }
    }
}

/// One principal the plan refused to place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AclRefusal {
    /// The principal as the file named it: its id, user or CN, zid, or index.
    pub principal: String,
    pub reason: String,
    pub cite: String,
}

// ── The observed block ────────────────────────────────────────────────────

/// How a router's configuration file was read (#1044). Under stock zenoh's
/// binding, through zenoh's own loader, so what is judged is what `zenohd`
/// would parse. Under another binding (`link.v2` §2.4), as data, by the
/// keys the check reads: the loader this crate links is one release's, and
/// the fork's releases differ in what they take. A file with a rule that
/// states `keep_last` is read as data under every binding
/// ([`ConfigRead::of_file`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigRead {
    /// Through zenoh's own loader: 1.10.2's, which reads a file as
    /// 1.10.1's does (`link.v2` §2.19).
    #[default]
    Zenoh,
    /// As data: the file's own tree, read by the keys checked.
    Data,
}

impl ConfigRead {
    /// How the configuration of a router of `binding` is read: stock
    /// zenoh's, 1.10.1's and 1.10.2's, through its loader, any other as
    /// data.
    #[must_use]
    pub fn of(binding: Binding) -> ConfigRead {
        match binding {
            Binding::Zenoh1_10_1 | Binding::Zenoh1_10_2 => ConfigRead::Zenoh,
            Binding::Zm1_10_2R1 | Binding::Zm1_10_2R3 | Binding::Zm1_10_2R10 => ConfigRead::Data,
        }
    }

    /// How this one file of a router of `binding` is read, `stated` its own
    /// tree ([`crate::RouterConfig::stated_tree`]): as [`ConfigRead::of`]
    /// says, but as data where a `downsampling` rule names `keep_last`
    /// (`link.v2` §2.19, #1332). Whether a loader takes that field depends
    /// on the zenoh this crate is built on, and the finding may not.
    #[must_use]
    pub fn of_file(binding: Binding, stated: &serde_json::Value) -> ConfigRead {
        let list = |v: &serde_json::Value, key| {
            v.get(key)
                .and_then(serde_json::Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        let named = list(stated, "downsampling")
            .iter()
            .flat_map(|item| list(item, "rules"))
            .any(|rule| rule.get("keep_last").is_some());
        if named {
            ConfigRead::Data
        } else {
            ConfigRead::of(binding)
        }
    }

    /// Whether zenoh's own loader read it.
    #[must_use]
    pub fn is_zenoh(&self) -> bool {
        *self == ConfigRead::Zenoh
    }
}

/// The `access_control` block as zenoh's own loader parsed it: the observed
/// side of `--check --against <router.json5>`, or, read as data
/// ([`ConfigRead::Data`]), the file's own block with zenoh's defaults.
///
/// Field for field `AclConfig` (`zenoh-config-1.10.1/src/lib.rs`), so what
/// is compared is what `zenohd` would run. Read from the router's config
/// **file**: zenoh 1.10's admin space serves no GET under `config/**` (a
/// subscriber there takes runtime edits; `zenoh-1.10.1/src/net/runtime/
/// adminspace.rs`), so the running block is not observable (§11.3).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AclConfigDoc {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "deny")]
    pub default_permission: String,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub rules: Vec<AclRuleDoc>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub subjects: Vec<AclSubjectDoc>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub policies: Vec<AclPolicyDoc>,
}

fn deny() -> String {
    "deny".to_string()
}

/// zenoh serializes an absent list as `null` (`rules: Option<Vec<_>>`,
/// `flows: Option<NEVec<_>>`), and serde's `default` covers a *missing*
/// field only: a `null` into a `Vec` is an error. Read both as empty.
fn null_as_empty<'de, D, T>(d: D) -> std::result::Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

/// `AclConfigRule`, as parsed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AclRuleDoc {
    pub id: String,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub key_exprs: Vec<String>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub messages: Vec<String>,
    #[serde(default)]
    pub flows: Option<Vec<String>>,
    #[serde(default = "deny")]
    pub permission: String,
}

/// `AclConfigSubjects`, as parsed: every property zenoh 1.10 knows, so a
/// check compares the ones the plan carries and names the ones it does not.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AclSubjectDoc {
    pub id: String,
    #[serde(default)]
    pub cert_common_names: Option<Vec<String>>,
    #[serde(default)]
    pub zids: Option<Vec<String>>,
    #[serde(default)]
    pub interfaces: Option<Vec<String>>,
    #[serde(default)]
    pub usernames: Option<Vec<String>>,
    #[serde(default)]
    pub link_protocols: Option<Vec<String>>,
}

/// `AclConfigPolicyEntry`, as parsed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AclPolicyDoc {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub rules: Vec<String>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub subjects: Vec<String>,
}

/// One item of the router's `downsampling` block, as zenoh's loader parsed
/// it: `DownsamplingItemConf` (`zenoh-config-1.10.1/src/lib.rs`), field for
/// field, the observed side of a face's downsampling (`link.v1` §2.8).
///
/// An item with neither `interfaces` nor `link_protocols` applies to every
/// transport; one with `flows` absent to both directions.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DownsamplingDoc {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub interfaces: Option<Vec<String>>,
    #[serde(default)]
    pub link_protocols: Option<Vec<String>>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub messages: Vec<String>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub rules: Vec<DownsamplingRuleDoc>,
    #[serde(default)]
    pub flows: Option<Vec<String>>,
}

/// `DownsamplingRuleConf`, as parsed: a key expression and its maximum
/// frequency, in hertz.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DownsamplingRuleDoc {
    pub key_expr: String,
    pub freq: f64,
    /// Whether the rule sends the newest put it held back when its interval
    /// ends, an option of the fork's from `zm-1.10.2-r10` (`link.v2` §2.24,
    /// #1332). `None` where the file does not name it: any other zenoh
    /// refuses a file that does, whatever it says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_last: Option<bool>,
}

// ── --check ───────────────────────────────────────────────────────────────

/// `zenctl acl gen --check --against <router.json5>`: the plan against the
/// block a router would run.
#[derive(Debug, Clone, Serialize)]
pub struct AclCheck {
    pub namespace: String,
    /// Where the observed block came from.
    pub against: String,
    /// How it was read (#1044): absent through zenoh's own loader.
    #[serde(default, skip_serializing_if = "ConfigRead::is_zenoh")]
    pub read: ConfigRead,
    pub planned_rules: usize,
    pub observed_rules: usize,
    pub planned_subjects: usize,
    pub observed_subjects: usize,
    pub findings: Vec<AclFinding>,
    /// The claim judged is *the block differs from the plan*: a finding is
    /// `established`, a block carrying the plan whole is `not_established`.
    pub judgement: Judgement,
}

/// One way the configured block differs from the plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AclFinding {
    pub kind: AclFindingKind,
    /// The rule, subject or policy id concerned; the identity, for
    /// `unknown_identity`; `gateway.south`, for `gateway_differs`;
    /// `region_name`, for `region_name_differs`.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planned: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observed: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AclFindingKind {
    /// `enabled: false`: the block is there and does nothing.
    Disabled,
    DefaultPermissionDiffers,
    /// Planned, and the block does not carry it.
    RuleMissing,
    /// Configured, and the plan does not name it.
    RuleExtra,
    /// Same id, a different permission, flows, messages or key expressions.
    RuleDiffers,
    SubjectMissing,
    SubjectExtra,
    /// Same id, a different value of a property the plan carries.
    SubjectDiffers,
    /// A configured subject bound by a property the plan never carries
    /// (`zids`, `interfaces`, `link_protocols`), or by one it does not carry
    /// for that subject.
    SubjectUnplannedProperty,
    /// A planned policy (rule set × subject set) the block does not carry.
    PolicyMissing,
    /// A configured policy the plan does not carry.
    PolicyExtra,
    /// A configured CN or user name the enrollment does not know.
    UnknownIdentity,
    /// The near router's `gateway.south` does not place the far region as
    /// planned (§8.5).
    ///
    /// Under a `link.v2` policy, also a `gateway.south` in the file of a
    /// router whose plan has none (`link.v2` §2.15).
    GatewayDiffers,
    /// The plan names the router's region, and the configuration names none
    /// or another (`link.v2` §2.5, §2.15): its far router holds that name
    /// south, and holds this router for one of its own region. `id` is
    /// `region_name`.
    RegionNameDiffers,
    /// A planned `downsampling` item (one face's, `link.v1` §2.8) the
    /// block does not carry.
    DownsamplingMissing,
    /// A configured `downsampling` item the plan does not carry.
    DownsamplingExtra,
    /// Same id, a different selection, flows, messages or rules.
    DownsamplingDiffers,
    /// A transport key (`link.v2` §2.19) the configuration runs at another
    /// value than the plan's: as stated, or at the binding's default where
    /// it states none. `id` is zenoh's configuration key.
    TransportDiffers,
}

impl AclFindingKind {
    pub fn as_str(self) -> &'static str {
        match self {
            AclFindingKind::Disabled => "disabled",
            AclFindingKind::DefaultPermissionDiffers => "default_permission_differs",
            AclFindingKind::RuleMissing => "rule_missing",
            AclFindingKind::RuleExtra => "rule_extra",
            AclFindingKind::RuleDiffers => "rule_differs",
            AclFindingKind::SubjectMissing => "subject_missing",
            AclFindingKind::SubjectExtra => "subject_extra",
            AclFindingKind::SubjectDiffers => "subject_differs",
            AclFindingKind::SubjectUnplannedProperty => "subject_unplanned_property",
            AclFindingKind::PolicyMissing => "policy_missing",
            AclFindingKind::PolicyExtra => "policy_extra",
            AclFindingKind::UnknownIdentity => "unknown_identity",
            AclFindingKind::GatewayDiffers => "gateway_differs",
            AclFindingKind::RegionNameDiffers => "region_name_differs",
            AclFindingKind::DownsamplingMissing => "downsampling_missing",
            AclFindingKind::DownsamplingExtra => "downsampling_extra",
            AclFindingKind::DownsamplingDiffers => "downsampling_differs",
            AclFindingKind::TransportDiffers => "transport_differs",
        }
    }
}

// ── check face ────────────────────────────────────────────────────────────

/// `zenctl check face <router.json5> --face-policy <FILE>`: a router's
/// configuration against the constrained faces it guards (`link.v1`
/// §2.15), and against the whole plan.
///
/// The claim judged is *the router does not guard its faces as planned*: a
/// finding of §2.15, a window below the outage (§2.11, when windows were
/// given), or a difference from the plan is `established`; none is
/// `not_established`. What the router runs is not on the bus (core §11.3):
/// the block judged is the file somebody says it runs.
#[derive(Debug, Clone, Serialize)]
pub struct FaceCheck {
    pub namespace: String,
    /// Where the block came from.
    pub against: String,
    /// How it was read (#1044): absent through zenoh's own loader, `data`
    /// under a binding whose zenoh is not stock (`link.v2` §2.4).
    #[serde(default, skip_serializing_if = "ConfigRead::is_zenoh")]
    pub read: ConfigRead,
    /// What of the block was read for each face of the policy.
    pub faces: Vec<FaceBlock>,
    /// The findings of `link.v1` §2.15 over each face's block, and of
    /// §2.11 over the windows given, sorted as the profile sorts them.
    pub findings: Vec<LinkFinding>,
    /// Each listed owner of state's window against each face's outage
    /// (§2.11). Absent when no window was given: not asked (§5).
    #[serde(default, skip_serializing_if = "Asked::is_not_asked")]
    pub windows: Asked<Vec<FaceWindow>>,
    /// The binding a `link.v2` policy names, whose defaults the transport
    /// rows read an omitted key at (`link.v2` §2.19). Absent for a
    /// `link.v1` policy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding: Option<Binding>,
    /// The binding's name as the policy spells it, with `binding` (#1208):
    /// `zm-1.10.2-r2` where `binding` is `zm-1.10.2-r1`'s, which it reads as
    /// (`link.v2` §2.4). What a reader's words name; the report's `binding`
    /// stays the binding's own name.
    #[serde(skip)]
    pub binding_name: Option<String>,
    /// Each transport key of a `link.v2` policy against the router's
    /// configuration, and the far end's when it was read (§2.19). Empty for
    /// a `link.v1` policy, which states no transport.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transport: Vec<FaceTransportKey>,
    /// The catalog the far side holds against the policy's (§2.19). Absent
    /// when no catalog was given: not asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catalog: Option<FaceCatalog>,
    /// The block against the plan, as `acl gen --check` compares them.
    pub comparison: AclCheck,
    /// The plan's own warnings, [`AclPlan::warnings`], the face policy
    /// linter's among them (#1173). Each is a word about the plan, never
    /// about the block: none moves the judgement.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<AclWarning>,
    /// Each face plan's warnings (`link.v1` §2.3), as
    /// [`FacePlan::findings`] holds them, faces in the plan's order:
    /// `owner_heartbeat_denied` at its service, `interval_over_horizon` at
    /// its resource, each with its face (#1173). None moves the judgement.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub face_warnings: Vec<LinkFinding>,
    /// The principals the plan refused to place, [`AclPlan::refusals`]
    /// (#1173): left out of the plan, so of the comparison too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refusals: Vec<AclRefusal>,
    pub judgement: Judgement,
}

/// One transport key of a router's configuration against a `link.v2`
/// policy (§2.19).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FaceTransportKey {
    /// The policy's key, `transport.lease_ms`: where a finding points.
    pub key: String,
    /// zenoh 1.10.1's configuration key.
    pub path: String,
    /// What the generator writes, in zenoh's units.
    pub planned: serde_json::Value,
    /// What the configuration runs: its value, or the binding's default.
    pub observed: serde_json::Value,
    /// Whether the configuration states the key. A `null`
    /// `routing/interests/timeout` states none: zenoh fills it with its
    /// default, so it reads as left out (`link.v2` §2.19).
    pub stated: bool,
    /// What the far end's configuration runs, read alike, when it was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer: Option<serde_json::Value>,
}

/// The catalog the far side holds, by id, against the policy's (§2.19).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FaceCatalog {
    /// The policy's `catalog`; absent when it names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<String>,
    /// The id of the catalog given.
    pub held: String,
}

/// One face, and the part of the block that guards it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FaceBlock {
    pub face: String,
    /// The far principal, or each of several, as the policy names them.
    pub far: zenkey_model::link::Far,
    /// The block's subjects that can match a session of the far principal
    /// on the face (`link.v1` §2.4): bound by an identity it holds, or by
    /// no identity and a link protocol of the face's. Their policies' denies
    /// are what §2.15 reads, subject by subject.
    pub subjects: Vec<String>,
    /// The deny rules those subjects' policies carry.
    pub denies: usize,
    /// The downsampling rules of the items that apply to the face's
    /// transports, in the block's order.
    pub rules: usize,
}

/// One listed owner of state's tombstone window against one face's outage
/// (`link.v1` §2.11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FaceWindow {
    pub face: String,
    /// `<system>/<service>`.
    pub service: String,
    /// The window, in seconds: as given, or the core's 60 (S3).
    pub window_s: u64,
    /// Whether the window was given, or is the default.
    pub given: bool,
    /// The face's `max_outage_s`: the window's floor.
    pub min_s: u64,
}

// ── --explain ─────────────────────────────────────────────────────────────

/// `zenctl acl gen --explain <principal> <key> <message>`: does this
/// principal hold this message on this key, via which rules, in which
/// direction.
#[derive(Debug, Clone, Serialize)]
pub struct AclExplain {
    pub principal: String,
    pub key: String,
    pub message: AclMessage,
    pub namespace: String,
    /// One answer per direction: a grant that holds on ingress and not on
    /// egress is exactly how a fan-in fails (§11.2).
    pub ingress: AclDirection,
    pub egress: AclDirection,
}

/// The decision in one direction, with the rules that made it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AclDirection {
    pub decision: AclDecision,
    /// Every rule of the principal's policies whose messages carry the kind
    /// and whose key expressions include the key, in this direction: deny
    /// and allow both, so the reader sees what a deny beat.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub via: Vec<AclVia>,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AclDecision {
    Allowed,
    /// A deny rule includes it (deny wins).
    Denied,
    /// No rule of the principal's includes it: `default_permission: deny`.
    DeniedByDefault,
    /// No deny of the principal's includes it: `default_permission: allow`.
    AllowedByDefault,
}

impl AclDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            AclDecision::Allowed => "allowed",
            AclDecision::Denied => "denied",
            AclDecision::DeniedByDefault => "denied by default",
            AclDecision::AllowedByDefault => "allowed by default",
        }
    }
}

/// One rule that includes the key for the message kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AclVia {
    pub rule: String,
    pub permission: AclPermission,
    /// The key expression of the rule that includes the key.
    pub key_expr: String,
    pub grant: AclGrantKind,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The enrollment parses as its doc comment shows it, and a typo is a
    /// refusal, not a silently ignored intent.
    #[test]
    fn the_enrollment_file_parses_as_documented() {
        let e: Enrollment = toml::from_str(
            r#"
namespace = "fleet-a"

[[principal]]
user     = "thruster-l"
services = ["vehicle-01/thruster-l"]

[[service]]
address    = "vehicle-01/thruster-l"
implements = ["thruster.v1"]

[service.bindings.cmd]
providers = ["vehicle-01/safety", "vehicle-01/teleop", "vehicle-01/autopilot"]

[[service]]
address = "vehicle-01/executor"
[service.bindings.plan]
interface = "mission_plan.v1"
providers = ["ground/fleet-mgr"]
params    = { vehicle = "self.system" }

[[service.calls]]
interface  = "nav.v2"
providers  = ["vehicle-01/navigation"]
operations = ["set_origin"]

[[archive]]
address = "vehicle-01/archive"
records = ["zk2/ground/fleet-mgr/mission_plan.v1/state/plans/vehicle-01"]
peers   = ["ground/archive"]

[[tool]]
name = "ops"
[tool.bindings.netif]
interface = "tc.netif.v1"
providers = ["*/tc"]
history   = true
"#,
        )
        .unwrap();
        assert_eq!(e.namespace.as_deref(), Some("fleet-a"));
        assert_eq!(e.principal[0].user.as_deref(), Some("thruster-l"));
        assert_eq!(e.principal[0].services, ["vehicle-01/thruster-l"]);
        assert_eq!(e.service.len(), 2);
        assert_eq!(e.service[0].implements, ["thruster.v1"]);
        let cmd = &e.service[0].bindings["cmd"];
        assert_eq!(cmd.interface, None);
        assert_eq!(cmd.providers.len(), 3);
        let plan = &e.service[1].bindings["plan"];
        assert_eq!(plan.params["vehicle"], "self.system");
        assert_eq!(
            e.service[1].calls[0].operations.as_deref().unwrap(),
            ["set_origin"]
        );
        assert_eq!(e.archive[0].peers, ["ground/archive"]);
        assert!(e.tool[0].bindings["netif"].history);

        for bad in [
            "[[principal]]\nuser = \"x\"\nservice = [\"a/b\"]\n",
            "[[service]]\naddress = \"a/b\"\n[service.bindings.r]\nprovider = [\"a/c\"]\n",
            "[[principal]]\nuser = \"x\"\nrole = \"host\"\n",
        ] {
            assert!(toml::from_str::<Enrollment>(bad).is_err(), "{bad}");
        }
    }

    /// The nine message kinds spell exactly what zenoh 1.10's `AclMessage`
    /// spells, and round-trip.
    #[test]
    fn the_message_vocabulary_is_zenohs() {
        let spelled: Vec<serde_json::Value> = AclMessage::ALL
            .iter()
            .map(|m| serde_json::to_value(m).unwrap())
            .collect();
        assert_eq!(
            spelled,
            vec![
                json!("put"),
                json!("delete"),
                json!("declare_subscriber"),
                json!("query"),
                json!("declare_queryable"),
                json!("reply"),
                json!("liveliness_token"),
                json!("declare_liveliness_subscriber"),
                json!("liveliness_query"),
            ]
        );
        for m in AclMessage::ALL {
            assert_eq!(AclMessage::parse(m.as_str()), Some(m));
        }
        assert_eq!(AclMessage::parse("declare_publisher"), None);
        assert_eq!(
            serde_json::to_value(AclFlow::Egress).unwrap(),
            json!("egress")
        );
        assert_eq!(
            serde_json::to_value(AclPermission::Deny).unwrap(),
            json!("deny")
        );
    }

    #[test]
    fn the_plan_pins_its_shape() {
        let plan = AclPlan {
            namespace: "fleet-a".into(),
            default_permission: AclPermission::Deny,
            contracts: vec!["tc.netif.v1@sha256:00".into()],
            faces: vec![],
            binding: None,
            binding_name: None,
            transport: None,
            catalog: None,
            rules: vec![AclRule {
                id: "own-in:h1/tc".into(),
                permission: AclPermission::Allow,
                flows: vec![AclFlow::Ingress],
                messages: vec![AclMessage::Put, AclMessage::Delete],
                key_exprs: vec!["fleet-a/zk2/h1/tc/**".into()],
                grant: AclGrantKind::Own,
                holder: Some("h1/tc".into()),
                cite: "§11.1 Own".into(),
            }],
            subjects: vec![AclSubject {
                id: "tc-h1".into(),
                cert_common_names: vec![],
                usernames: vec!["tc-h1".into()],
                link_protocols: vec![],
                runs: vec!["h1/tc".into()],
            }],
            policies: vec![AclPolicy {
                id: "tc-h1".into(),
                rules: vec!["own-in:h1/tc".into()],
                subjects: vec!["tc-h1".into()],
            }],
            downsampling: vec![],
            gateway: None,
            region_name: None,
            warnings: vec![AclWarning {
                kind: AclWarningKind::RoleUnbound,
                about: Some("h1/tc".into()),
                text: "unbound".into(),
                cite: "§3.2".into(),
            }],
            refusals: vec![AclRefusal {
                principal: "principal #2".into(),
                reason: "a zid".into(),
                cite: "§11.3".into(),
            }],
        };
        assert_eq!(
            serde_json::to_value(&plan).unwrap(),
            json!({
                "namespace": "fleet-a",
                "default_permission": "deny",
                "contracts": ["tc.netif.v1@sha256:00"],
                "rules": [{
                    "id": "own-in:h1/tc",
                    "permission": "allow",
                    "flows": ["ingress"],
                    "messages": ["put", "delete"],
                    "key_exprs": ["fleet-a/zk2/h1/tc/**"],
                    "grant": "own",
                    "holder": "h1/tc",
                    "cite": "§11.1 Own",
                }],
                "subjects": [{
                    "id": "tc-h1",
                    "usernames": ["tc-h1"],
                    "runs": ["h1/tc"],
                }],
                "policies": [{
                    "id": "tc-h1",
                    "rules": ["own-in:h1/tc"],
                    "subjects": ["tc-h1"],
                }],
                "warnings": [{
                    "kind": "role_unbound",
                    "about": "h1/tc",
                    "text": "unbound",
                    "cite": "§3.2",
                }],
                "refusals": [{
                    "principal": "principal #2",
                    "reason": "a zid",
                    "cite": "§11.3",
                }],
            }),
            "no face, no downsampling, no gateway: absent; empty CNs and link protocols: absent"
        );

        // A south-region face, its downsampling, and a shared rule without
        // a holder. The face is link.v1's own plan, carried whole (§2.3).
        let mut plan = plan;
        let gateway = zenkey_model::link::gateway("ground");
        plan.faces = vec![FacePlan {
            name: "rf".into(),
            far: "ground".into(),
            attach: zenkey_model::link::AttachPlan::SouthRegion {
                region: Some("ground".into()),
                regions: None,
                owners: Vec::new(),
                gateway: gateway.clone(),
            },
            deny: vec![zenkey_model::link::Deny {
                id: "zk".into(),
                flows: vec!["egress", "ingress"],
                messages: vec!["put"],
                key_exprs: vec!["zk2/**/@zk/**".into()],
            }],
            downsampling: None,
            windows: vec![zenkey_model::link::Window {
                service: "lab/radio-a".into(),
                min_s: 600,
            }],
            liveness: vec![zenkey_model::link::Liveness {
                service: "lab/radio-a".into(),
                evidence: vec![],
            }],
            reply_timeout_ms: None,
            frames: None,
            clocks_agree: false,
            trunk: None,
            findings: vec![],
            crossing: Default::default(),
            idle: None,
            limits: None,
        }];
        plan.downsampling = vec![Downsampling {
            id: "rf".into(),
            link_protocols: vec!["unixsock-stream".into()],
            flows: vec!["egress"],
            messages: vec!["put"],
            rules: vec![zenkey_model::link::Rule {
                key_expr: "fleet-a/zk2/lab/radio-a/radio.v1/stream/air/dropped_total".into(),
                freq: 1.0 / 60.0,
                keep_last: false,
            }],
        }];
        plan.gateway = Some(AclGateway {
            south: vec![
                GatewaySouth {
                    filters: vec![GatewayFilter {
                        modes: vec!["peer".into(), "client".into()],
                        region_names: vec![],
                    }],
                },
                GatewaySouth {
                    filters: vec![GatewayFilter {
                        modes: vec![],
                        region_names: vec!["ground".into()],
                    }],
                },
            ],
        });
        plan.rules[0].holder = None;
        plan.warnings.clear();
        plan.refusals.clear();
        // A principal narrowed off the face, and under allow the face's own
        // subject, bound by no identity (link.v1 §2.4, 0.3).
        plan.subjects[0].link_protocols = vec!["tcp".into(), "udp".into()];
        plan.subjects.push(AclSubject {
            id: "face:rf".into(),
            cert_common_names: vec![],
            usernames: vec![],
            link_protocols: vec!["unixsock-stream".into()],
            runs: vec![],
        });
        let v = serde_json::to_value(&plan).unwrap();
        assert_eq!(
            v["subjects"],
            json!([
                {"id": "tc-h1", "usernames": ["tc-h1"], "link_protocols": ["tcp", "udp"], "runs": ["h1/tc"]},
                {"id": "face:rf", "link_protocols": ["unixsock-stream"], "runs": []},
            ]),
            "zenoh's AclConfigSubjects, link_protocols kebab-case"
        );
        assert_eq!(
            v["faces"],
            json!([{
                "name": "rf",
                "far": "ground",
                "attach": {
                    "shape": "south-region",
                    "region": "ground",
                    "gateway": serde_json::to_value(&gateway).unwrap(),
                },
                "deny": [{
                    "id": "zk",
                    "flows": ["egress", "ingress"],
                    "messages": ["put"],
                    "key_exprs": ["zk2/**/@zk/**"],
                }],
                "downsampling": null,
                "windows": [{"service": "lab/radio-a", "min_s": 600}],
                "liveness": [{"service": "lab/radio-a", "evidence": []}],
                "findings": [],
            }]),
            "link.v1's plan.json shape, base-relative"
        );
        assert_eq!(
            v["downsampling"],
            json!([{
                "id": "rf",
                "link_protocols": ["unixsock-stream"],
                "flows": ["egress"],
                "messages": ["put"],
                "rules": [{
                    "key_expr": "fleet-a/zk2/lab/radio-a/radio.v1/stream/air/dropped_total",
                    "freq": 1.0 / 60.0,
                }],
            }]),
            "zenoh's DownsamplingItemConf, under the namespace"
        );
        assert_eq!(
            v["gateway"],
            json!({"south": [
                {"filters": [{"modes": ["peer", "client"]}]},
                {"filters": [{"region_names": ["ground"]}]},
            ]})
        );
        assert!(v["rules"][0].get("holder").is_none());
        assert!(v.get("warnings").is_none());
        assert!(v.get("refusals").is_none());
        assert!(
            v.get("transport").is_none() && v.get("binding").is_none(),
            "a link.v1 face: no transport"
        );

        // A link.v2 face policy's transport, binding and catalog, and the
        // face's reply timeout (link.v2 §2.18).
        plan.binding = Some(Binding::Zm1_10_2R1);
        plan.transport = Some(Transport {
            lease_ms: 240_000,
            keep_alive: 4,
            wait_before_close_ms: 240_000,
            sequence: zenkey_model::link::Sequence::Bit16,
            batch_bytes: 222,
            open_timeout_ms: 10_000,
            accept_timeout_ms: 10_000,
            interests_timeout_ms: 10_000,
        });
        plan.catalog = Some("50a01c11".into());
        plan.faces[0].reply_timeout_ms = Some(15_000);
        let v = serde_json::to_value(&plan).unwrap();
        assert_eq!(v["binding"], json!("zm-1.10.2-r1"));
        assert_eq!(
            v["transport"],
            json!({
                "lease_ms": 240000,
                "keep_alive": 4,
                "wait_before_close_ms": 240000,
                "sequence": "16bit",
                "batch_bytes": 222,
                "open_timeout_ms": 10000,
                "accept_timeout_ms": 10000,
                "interests_timeout_ms": 10000,
            })
        );
        assert_eq!(v["catalog"], json!("50a01c11"));
        assert_eq!(v["faces"][0]["reply_timeout_ms"], json!(15000));
    }

    #[test]
    fn the_observed_block_parses_zenohs_shape() {
        // The shape zenoh's own config carries once loaded: `flows` absent
        // and `id`-less policies are both legal there.
        let doc: AclConfigDoc = serde_json::from_value(json!({
            "enabled": true,
            "default_permission": "deny",
            "rules": [{
                "id": "r1",
                "key_exprs": ["zk2/**"],
                "messages": ["put"],
                "permission": "allow",
            }],
            "subjects": [{ "id": "s1", "usernames": ["u1"] }],
            "policies": [{ "rules": ["r1"], "subjects": ["s1"] }],
        }))
        .unwrap();
        assert!(doc.enabled);
        assert_eq!(doc.rules[0].flows, None);
        assert_eq!(doc.policies[0].id, None);
        assert_eq!(
            doc.subjects[0].usernames.as_deref(),
            Some(&["u1".to_string()][..])
        );
        // What zenoh's loader hands back for an empty block: nulls, not
        // absences.
        let empty: AclConfigDoc = serde_json::from_value(json!({
            "enabled": false, "default_permission": "deny",
            "rules": null, "subjects": null, "policies": null,
        }))
        .unwrap();
        assert!(empty.rules.is_empty() && empty.subjects.is_empty() && empty.policies.is_empty());
    }

    #[test]
    fn the_check_pins_its_shape() {
        let check = AclCheck {
            namespace: String::new(),
            against: "router.json5".into(),
            read: ConfigRead::Zenoh,
            planned_rules: 3,
            observed_rules: 2,
            planned_subjects: 1,
            observed_subjects: 1,
            findings: vec![AclFinding {
                kind: AclFindingKind::RuleMissing,
                id: "fan-in:h1/tc".into(),
                planned: Some("allow egress query zk2/*/tc/**".into()),
                observed: None,
            }],
            judgement: Judgement::Established,
        };
        assert_eq!(
            serde_json::to_value(&check).unwrap(),
            json!({
                "namespace": "",
                "against": "router.json5",
                "planned_rules": 3,
                "observed_rules": 2,
                "planned_subjects": 1,
                "observed_subjects": 1,
                "findings": [{
                    "kind": "rule_missing",
                    "id": "fan-in:h1/tc",
                    "planned": "allow egress query zk2/*/tc/**",
                }],
                "judgement": { "answer": "established" },
            })
        );
    }

    /// The `downsampling` block as zenoh's loader hands it back: an item's
    /// optional selectors absent or null, its rules with their frequency.
    #[test]
    fn the_observed_downsampling_parses_zenohs_shape() {
        let items: Vec<DownsamplingDoc> = serde_json::from_value(json!([
            {
                "id": "radio",
                "interfaces": null,
                "link_protocols": ["unixsock-stream"],
                "messages": ["put"],
                "rules": [{"key_expr": "zk2/lab/radio-a/radio.v1/stream/air/dropped_total", "freq": 1.0}],
                "flows": ["egress"],
            },
            { "messages": ["put", "delete"], "rules": [{"key_expr": "a/**", "freq": 0.5}] },
        ]))
        .unwrap();
        assert_eq!(items[0].id.as_deref(), Some("radio"));
        assert_eq!(items[0].interfaces, None);
        assert_eq!(
            items[0].link_protocols.as_deref(),
            Some(&["unixsock-stream".to_owned()][..])
        );
        assert_eq!(items[0].rules[0].freq, 1.0);
        assert_eq!(items[1].id, None);
        assert_eq!(items[1].flows, None, "absent flows: both");
    }

    #[test]
    fn the_face_check_pins_its_shape() {
        let comparison = AclCheck {
            namespace: String::new(),
            against: "router.json5".into(),
            read: ConfigRead::Zenoh,
            planned_rules: 2,
            observed_rules: 2,
            planned_subjects: 1,
            observed_subjects: 1,
            findings: vec![],
            judgement: Judgement::NotEstablished {
                reason: "whole".into(),
            },
        };
        let check = FaceCheck {
            namespace: String::new(),
            against: "router.json5".into(),
            read: ConfigRead::Zenoh,
            faces: vec![FaceBlock {
                face: "radio".into(),
                far: "ground".into(),
                subjects: vec!["ground".into()],
                denies: 8,
                rules: 1,
            }],
            findings: vec![LinkFinding::new(
                zenkey_model::link::Code::WildcardDownsampling,
                Some("radio"),
                "zk2/lab/*/radio.v1/stream/air/dropped_total",
            )],
            windows: Asked::NotAsked,
            binding: None,
            binding_name: None,
            transport: Vec::new(),
            catalog: None,
            comparison,
            warnings: Vec::new(),
            face_warnings: Vec::new(),
            refusals: Vec::new(),
            judgement: Judgement::Established,
        };
        let v = serde_json::to_value(&check).unwrap();
        assert_eq!(
            v,
            json!({
                "namespace": "",
                "against": "router.json5",
                "faces": [{
                    "face": "radio",
                    "far": "ground",
                    "subjects": ["ground"],
                    "denies": 8,
                    "rules": 1,
                }],
                "findings": [{
                    "code": "wildcard_downsampling",
                    "severity": "error",
                    "face": "radio",
                    "at": "zk2/lab/*/radio.v1/stream/air/dropped_total",
                }],
                "comparison": {
                    "namespace": "",
                    "against": "router.json5",
                    "planned_rules": 2,
                    "observed_rules": 2,
                    "planned_subjects": 1,
                    "observed_subjects": 1,
                    "findings": [],
                    "judgement": { "answer": "not_established", "reason": "whole" },
                },
                "judgement": { "answer": "established" },
            }),
            "windows not asked: absent; read through zenoh's loader: absent; the plan \
             warning of nothing and refusing nobody: absent"
        );
        // The plan's warnings and refusals (#1173), as `AclPlan` carries
        // them, beside the verdict.
        let warned = FaceCheck {
            warnings: vec![AclWarning {
                kind: AclWarningKind::FacePolicy,
                about: Some("radio".into()),
                text: "no_arq at arq: …".into(),
                cite: "link.v2 §2.1".into(),
            }],
            face_warnings: vec![LinkFinding::new(
                zenkey_model::link::Code::OwnerHeartbeatDenied,
                Some("rf"),
                "b1",
            )],
            refusals: vec![AclRefusal {
                principal: "ghost".into(),
                reason: "it runs service \"h9/tc\", which the enrollment does not declare".into(),
                cite: "§11.1".into(),
            }],
            ..check.clone()
        };
        let v = serde_json::to_value(&warned).unwrap();
        assert_eq!(
            (&v["warnings"], &v["face_warnings"], &v["refusals"]),
            (
                &json!([{
                    "kind": "face_policy",
                    "about": "radio",
                    "text": "no_arq at arq: …",
                    "cite": "link.v2 §2.1",
                }]),
                &json!([{
                    "code": "owner_heartbeat_denied",
                    "severity": "warning",
                    "face": "rf",
                    "at": "b1",
                }]),
                &json!([{
                    "principal": "ghost",
                    "reason": "it runs service \"h9/tc\", which the enrollment does not declare",
                    "cite": "§11.1",
                }]),
            )
        );
        // Read as data (#1044): said, beside the comparison's own.
        let data = FaceCheck {
            read: ConfigRead::Data,
            comparison: AclCheck {
                read: ConfigRead::Data,
                ..check.comparison.clone()
            },
            ..check.clone()
        };
        let v = serde_json::to_value(&data).unwrap();
        assert_eq!(
            (&v["read"], &v["comparison"]["read"]),
            (&json!("data"), &json!("data"))
        );
        let asked = FaceCheck {
            windows: Asked::Asked(vec![FaceWindow {
                face: "radio".into(),
                service: "lab/radio-a".into(),
                window_s: 2,
                given: true,
                min_s: 6,
            }]),
            ..check
        };
        assert_eq!(
            serde_json::to_value(&asked).unwrap()["windows"],
            json!([{
                "face": "radio",
                "service": "lab/radio-a",
                "window_s": 2,
                "given": true,
                "min_s": 6,
            }])
        );
        // A link.v2 policy's transport and catalog (link.v2 §2.19).
        let v2 = FaceCheck {
            binding: Some(Binding::Zenoh1_10_1),
            transport: vec![FaceTransportKey {
                key: "transport.lease_ms".into(),
                path: "transport/link/tx/lease".into(),
                planned: json!(240000),
                observed: json!(10000),
                stated: false,
                peer: Some(json!(10000)),
            }],
            catalog: Some(FaceCatalog {
                policy: None,
                held: "50a01c11".into(),
            }),
            ..asked
        };
        let v = serde_json::to_value(&v2).unwrap();
        assert_eq!(v["binding"], json!("zenoh-1.10.1"));
        assert_eq!(
            v["transport"],
            json!([{
                "key": "transport.lease_ms",
                "path": "transport/link/tx/lease",
                "planned": 240000,
                "observed": 10000,
                "stated": false,
                "peer": 10000,
            }])
        );
        assert_eq!(v["catalog"], json!({"held": "50a01c11"}));
    }

    #[test]
    fn the_explain_pins_its_shape() {
        let explain = AclExplain {
            principal: "frontend".into(),
            key: "zk2/*/tc/tc.netif.v1/state/**".into(),
            message: AclMessage::Query,
            namespace: String::new(),
            ingress: AclDirection {
                decision: AclDecision::Allowed,
                via: vec![AclVia {
                    rule: "consume-in:ops/frontend".into(),
                    permission: AclPermission::Allow,
                    key_expr: "zk2/*/tc/tc.netif.v1/state/**".into(),
                    grant: AclGrantKind::Consume,
                }],
                reason: "consume-in:ops/frontend includes it".into(),
            },
            egress: AclDirection {
                decision: AclDecision::DeniedByDefault,
                via: vec![],
                reason: "no rule includes it".into(),
            },
        };
        assert_eq!(
            serde_json::to_value(&explain).unwrap(),
            json!({
                "principal": "frontend",
                "key": "zk2/*/tc/tc.netif.v1/state/**",
                "message": "query",
                "namespace": "",
                "ingress": {
                    "decision": "allowed",
                    "via": [{
                        "rule": "consume-in:ops/frontend",
                        "permission": "allow",
                        "key_expr": "zk2/*/tc/tc.netif.v1/state/**",
                        "grant": "consume",
                    }],
                    "reason": "consume-in:ops/frontend includes it",
                },
                "egress": {
                    "decision": "denied_by_default",
                    "reason": "no rule includes it",
                },
            })
        );
    }

    /// Each stock binding's file is read through zenoh's own loader, the
    /// fork's as data, since stock zenoh refuses the link protocol its
    /// first releases added, and its loader is not this crate's
    /// (`link.v2` §2.4, §2.19; #1044, #1165, #1219).
    #[test]
    fn a_stock_bindings_file_is_read_through_zenohs_loader() {
        for b in Binding::ALL {
            let read = ConfigRead::of(b);
            let fork = !matches!(b, Binding::Zenoh1_10_1 | Binding::Zenoh1_10_2);
            assert_eq!(read.is_zenoh(), !fork, "{b}");
        }
        assert_eq!(ConfigRead::of(Binding::Zenoh1_10_2), ConfigRead::Zenoh);
    }
}
