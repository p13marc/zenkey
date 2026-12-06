//! zk2's catalog (spec §8.1, §3.3, §9): who provides which interface at
//! which revision, who requires it, and what each revision's contract says —
//! from presence, descriptors and the contracts in hand.
//!
//! **Session-free.** [`crate::bus::presence`] reads the tokens and the
//! descriptors into an [`Observed`], and [`crate::bus::contracts`] retrieves
//! bundles into a [`BundleStore`](crate::bus::contracts::BundleStore); this
//! module joins values already in hand, so a frontend can build the same
//! views from a recording, a fixture or a test as from the bus.
//!
//! Three things live here:
//!
//! - **[`Observed`]**, what one presence read brought back: parsed tokens,
//!   the keys that did not parse, the completeness flag (§8.1) and each
//!   instance's [`DescriptorRead`]. It is the bus layer's output and this
//!   layer's input.
//! - **Revisions in hand**: a [`Revision`] is one contract revision, its
//!   verified bundle and the contract read from it; [`Contracts`] is how a
//!   view asks for one by `(iface, fingerprint)`, answered by the
//!   retrieving [`BundleStore`](crate::bus::contracts::BundleStore) or by an
//!   offline [`ContractSet`] loaded from authoring files or a `.history`
//!   root (§9.7).
//! - **[`Catalog`]**, the index over an [`Observed`], and the views zenctl
//!   prints: [`Catalog::services`] (`service list`), [`Catalog::iface`]
//!   (`iface show`) and [`Catalog::graph`] (`graph`, through the runtime's
//!   own [`zenkey::presence::edges`], so the tool draws the graph the runtime
//!   computes).
//!
//! Nothing here judges. A token whose fingerprint prefix disagrees with its
//! descriptor, a role whose bindings match nothing, a second instance: all
//! are shown as found, and saying which of them is wrong is `doctor`'s
//! (FJ6).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;

use zenkey_model::authoring::Kind;
use zenkey_model::bundle::{Bundle, BundleError};
use zenkey_model::canonical::Fingerprint;
use zenkey_model::contract::{Body, Contract, Resource};
use zenkey_model::descriptor::{Descriptor, InterfaceEntry};
use zenkey_model::grammar::{Addr, Fp16, IfaceId, InstanceId, ZkKey};
use zenkey_model::schema::{ArtifactData, TypeId};
use zenkey_model::wire::Run;

use crate::bus::presence::Scope;
use crate::model::first_hop::FirstHop;
use crate::report::{
    AddressStatus, Asked, BindingGraph, ContractAnswer, ContractSource, ContractView,
    DescriptorAnswer, FirstHopSighting, GraphEdge, GraphNode, GraphRole, IfaceConsumer,
    IfaceListing, IfaceProvider, IfaceRevision, IfaceSighting, IfaceSummary, IfaceView,
    InstanceRef, InstanceSighting, MemberId, MemberSighting, NamespaceListing, NamespaceSighting,
    PresenceChange, PresenceTransition, RequirementView, ResourceBody, ResourceView,
    SchemaArtifact, SchemaDocument, SchemaMember, SchemaView, ServiceListing, ServiceSighting,
    ServiceView, TypeView,
};

// ─── what presence brought back ─────────────────────────────────────────────

/// What a report that keeps no more than a read's `complete` and
/// `cut_off_during` says of one that ended for its time (#882; core §8.1,
/// 0.41): its own timeout, or its session's interests timeout, where zenoh
/// ends it with no error reply, and nothing in the read says which. A view
/// that keeps the read names the one ([`Observed::incomplete_reason`]). The
/// `timeout` a tool's renderer passes to [`incomplete_reason`].
pub const RAN_OUT: &str =
    "ran to its timeout or to its session's interests timeout (routing/interests/timeout)";

/// Why a presence read is possibly incomplete (core §8.1), as a phrase after
/// "the presence read …": [`crate::bus::presence::CUT_OFF_DURING`] when its
/// session was cut off while it ran (0.38, F-185), else `timeout`, the
/// caller's own words for one that ended at its timeout. `None` when it is
/// complete. Every report that carries a read's `complete` and
/// `cut_off_during` says why through this, so the two are never told apart
/// by a guess.
pub fn incomplete_reason(complete: bool, cut_off_during: bool, timeout: &str) -> Option<&str> {
    if complete {
        None
    } else if cut_off_during {
        Some(crate::bus::presence::CUT_OFF_DURING)
    } else {
        Some(timeout)
    }
}

/// One presence read (§8.1), and the descriptors of the instances it named
/// (§3.3), as values.
#[derive(Debug, Clone, Default)]
pub struct Observed {
    /// The liveliness selector read, base-relative.
    pub selector: String,
    /// Whether the liveliness GET completed before its timeout. `false` is
    /// "possibly incomplete": what is missing here may still be up (O5).
    pub complete: bool,
    /// The read's session was cut off while it ran (core §8.1, 0.38,
    /// F-185): zenoh answered it at the cut, so `complete` is false, the
    /// tokens here were seen, and what it shows absent establishes nothing.
    /// `false` for a read that ended at its timeout, or one patched from
    /// presence ([`Observed::with_token`]).
    pub cut_off_during: bool,
    /// The read ran to its session's interests timeout (#851, core §8.1,
    /// 0.41; [`zenkey::presence::PresenceRead::at_interests_timeout`]):
    /// zenoh ended it with no error reply, so `complete` is false.
    pub at_interests_timeout: bool,
    /// The zk2 tokens read: instance, interface and member tokens.
    pub tokens: Vec<ZkKey>,
    /// Keys the selector matched that are not zk2 tokens, verbatim.
    pub unparsed: Vec<String>,
    /// Each instance's descriptor read, when descriptors were asked for;
    /// `None` when they were not.
    pub descriptors: Option<BTreeMap<(Addr, InstanceId), DescriptorRead>>,
}

impl Observed {
    /// The tokens of one liveliness read, parsed (§1.1). A key that is not a
    /// zk2 token is kept verbatim in `unparsed`, not dropped: under `@zk`
    /// it is a non-conforming key, which is a fact about the bus.
    pub fn from_keys(selector: impl Into<String>, keys: &[String], complete: bool) -> Observed {
        let mut tokens = Vec::new();
        let mut unparsed = Vec::new();
        for key in keys {
            match zenkey_model::grammar::parse(key) {
                Ok(k @ (ZkKey::Instance { .. } | ZkKey::Alive { .. } | ZkKey::Member { .. })) => {
                    tokens.push(k)
                }
                _ => unparsed.push(key.clone()),
            }
        }
        Observed {
            selector: selector.into(),
            complete,
            cut_off_during: false,
            at_interests_timeout: false,
            tokens,
            unparsed,
            descriptors: None,
        }
    }

    /// One liveliness read's tokens, parsed as [`Observed::from_keys`]
    /// parses them, with its completeness and whether its session was cut
    /// off while it ran (core §8.1, 0.38).
    pub fn from_read(
        selector: impl Into<String>,
        read: &zenkey::presence::PresenceRead,
    ) -> Observed {
        Observed {
            cut_off_during: read.cut_off_during,
            at_interests_timeout: read.at_interests_timeout,
            ..Observed::from_keys(selector, &read.keys, read.complete)
        }
    }

    /// Why the read is possibly incomplete, as a phrase after "the presence
    /// read …" (core §8.1): it was cut off while it ran
    /// ([`crate::bus::presence::CUT_OFF_DURING`], 0.38), it ran to its
    /// session's interests timeout ([`zenkey::presence::AT_INTERESTS_TIMEOUT`],
    /// 0.41; #882), else `timeout`, the caller's words for a read that ended
    /// at its timeout or with an error reply. `None` when it is complete.
    pub fn incomplete_reason<'a>(&self, timeout: &'a str) -> Option<&'a str> {
        if !self.complete && !self.cut_off_during && self.at_interests_timeout {
            return Some(zenkey::presence::AT_INTERESTS_TIMEOUT);
        }
        incomplete_reason(self.complete, self.cut_off_during, timeout)
    }

    /// Every instance a token names: by its instance token, or by an
    /// interface or member token alone. A member token's epoch is not an
    /// instance id, so it names the service but no instance.
    pub fn instances(&self) -> BTreeSet<(Addr, InstanceId)> {
        self.tokens
            .iter()
            .filter_map(|k| match k {
                ZkKey::Instance { addr, instance } | ZkKey::Alive { addr, instance, .. } => {
                    Some((addr.clone(), instance.clone()))
                }
                _ => None,
            })
            .collect()
    }

    // ─── patched from presence (#614, FL4) ──────────────────────────────────
    //
    // A read is a value, so a live feed keeps it current by patching it with
    // what presence moved rather than reading the whole scope again: an
    // instance that appears is described alone, and its interfaces resolve
    // at once — a tokenless one (U22) included, which no token selector
    // would ever show. Session-free, so a replay can patch a read from a
    // file's presence moves exactly as a live feed does. `complete` stays
    // the last full read's: a patch adds what an event showed, and says
    // nothing about what a read would have missed.

    /// Hold the presence token `key` (an instance, interface or member
    /// token), once. Returns whether it was new; any other key form is not a
    /// token, and is refused.
    pub fn with_token(&mut self, key: ZkKey) -> bool {
        let token = matches!(
            key,
            ZkKey::Instance { .. } | ZkKey::Alive { .. } | ZkKey::Member { .. }
        );
        if !token || self.tokens.contains(&key) {
            return false;
        }
        self.tokens.push(key);
        true
    }

    /// Forget the token `key`. Returns whether it was held.
    pub fn without_token(&mut self, key: &ZkKey) -> bool {
        let before = self.tokens.len();
        self.tokens.retain(|k| k != key);
        self.tokens.len() != before
    }

    /// Record what one instance's descriptor GET found, replacing an earlier
    /// read of it. A read whose descriptors were never asked for starts
    /// asking here.
    pub fn with_descriptor(&mut self, addr: &Addr, instance: &InstanceId, read: DescriptorRead) {
        self.descriptors
            .get_or_insert_with(BTreeMap::new)
            .insert((addr.clone(), instance.clone()), read);
    }

    /// What an instance that left takes with it: its instance token and its
    /// descriptor read. Its interface tokens are each their own move
    /// (`InterfaceGone`), and an interface token still held is still shown,
    /// as found. Returns whether anything was held.
    pub fn without_instance(&mut self, addr: &Addr, instance: &InstanceId) -> bool {
        let token = self.without_token(&ZkKey::Instance {
            addr: addr.clone(),
            instance: instance.clone(),
        });
        let read = self
            .descriptors
            .as_mut()
            .and_then(|d| d.remove(&(addr.clone(), instance.clone())))
            .is_some();
        token || read
    }

    /// Fold presence moves into the read, token by token
    /// ([`crate::model::presence_live::LivePresence`]'s transitions, a live
    /// feed's or a replay's), in order. A status move changes no token.
    /// Returns whether the read changed; [`Observed::undescribed`] then
    /// names the instances whose descriptor is owed.
    pub fn follow(&mut self, moved: &[PresenceTransition]) -> bool {
        let mut changed = false;
        for t in moved {
            let addr = t.address.clone();
            changed |= match &t.change {
                PresenceChange::Status { .. } => false,
                PresenceChange::InstanceAppeared { instance } => self.with_token(ZkKey::Instance {
                    addr,
                    instance: instance.clone(),
                }),
                PresenceChange::InstanceGone { instance } => self.without_instance(&addr, instance),
                PresenceChange::InterfaceAppeared {
                    instance,
                    iface,
                    fp,
                } => self.with_token(ZkKey::Alive {
                    addr,
                    iface: iface.clone(),
                    instance: instance.clone(),
                    fp: fp.clone(),
                }),
                PresenceChange::InterfaceGone {
                    instance,
                    iface,
                    fp,
                } => self.without_token(&ZkKey::Alive {
                    addr,
                    iface: iface.clone(),
                    instance: instance.clone(),
                    fp: fp.clone(),
                }),
                PresenceChange::MemberAppeared { member, epoch } => {
                    self.with_token(member_token(&addr, member, epoch))
                }
                PresenceChange::MemberHandover { member, from, to } => {
                    let gone = self.without_token(&member_token(&addr, member, from));
                    self.with_token(member_token(&addr, member, to)) || gone
                }
                PresenceChange::MemberGone { member, epoch } => {
                    self.without_token(&member_token(&addr, member, epoch))
                }
            };
        }
        changed
    }

    /// The instances holding an instance token whose descriptor was never
    /// read here: what a feed describes after [`Observed::follow`]. An
    /// instance whose read was silent or failed has its answer, and waits
    /// for the next full read.
    pub fn undescribed(&self) -> Vec<(Addr, InstanceId)> {
        self.tokens
            .iter()
            .filter_map(|k| match k {
                ZkKey::Instance { addr, instance } => Some((addr.clone(), instance.clone())),
                _ => None,
            })
            .filter(|key| {
                self.descriptors
                    .as_ref()
                    .is_none_or(|d| !d.contains_key(key))
            })
            .collect()
    }
}

/// How many descriptors a [`KeptDescriptors`] keeps of instances whose
/// instance token went, before it forgets the oldest.
pub const DEFAULT_MAX_KEPT: usize = 1_024;

/// How many runs a [`KeptDescriptors`] keeps as asked of one address
/// before it forgets the oldest: a run forgotten is read again at its next
/// put, one GET more at most.
pub const MAX_ASKED_RUNS: usize = 16;

/// Descriptors kept across an instance token's return (observer §3.11's
/// MAY; #982 H3): what an instance that left took with it, kept by its
/// address and instance id, so that its token's return under the same id
/// costs no descriptor GET.
///
/// **Why.** A first-hop owner's instance token follows its link: each
/// transport its session loses withdraws it, and each it opens declares it
/// again (core Appendix B), several times a day over a radio. A reader that
/// describes each instance that appears pays a descriptor GET across the
/// hop per reconnect, about 760 B on RF with the JSON descriptor.
///
/// **By (instance, run)** (#1074). One instance id is one session of the
/// owner (core §1.5): a new instance is a new id, described as any. The
/// descriptor kept states the run it wrote under
/// ([`KeptDescriptors::run_of`]), and a run can move within the instance
/// (core §4.3's MAY, `Service::new_run`). That moves no token, and the
/// descriptor put stating it is lost while the link is closed, so a reader
/// learns the run from what crosses: each put states its run in band
/// (§4.3), and [`Observed::heard_run`] reads it against what is kept.
///
/// - **Kept:** a descriptor that states another run than a put of its
///   address is forgotten, so its token's return owes the GET.
/// - **Reused:** the token's return comes before any put across the
///   reopened link, so a descriptor reused there stands **on trust**
///   ([`KeptDescriptors::on_trust`]). A put stating another run owes its
///   GET, and it stands on trust until a GET serves its descriptor
///   ([`KeptDescriptors::served`]): a silent GET proves nothing (§3.3).
///
/// **Asked once** (#1079). A put's `(address, run)` is read against what
/// is kept and on trust once ([`KeptDescriptors::asked`]): the GETs it
/// owed, in flight or answered silent, are not asked again, and a run that
/// owed none owes none, until a token of the address goes or comes, or
/// the next full read. A descriptor GET silent across a face is then one
/// GET however many puts follow, and two instances of one address putting
/// under two runs (an old session and a new one: a put names its address,
/// never its instance) cost at most one GET per instance on trust per run
/// heard.
///
/// What the owner put while its token was gone is lost to the reader
/// until its next put or the next full read, which the observer text
/// accepts.
///
/// Only a served descriptor is kept: a silent GET, a failed one or an
/// invalid reply proves nothing to keep. Bounded at [`DEFAULT_MAX_KEPT`],
/// the oldest kept forgotten first and counted (O6), and at
/// [`MAX_ASKED_RUNS`] runs asked of an address. Session-free.
#[derive(Debug, Clone)]
pub struct KeptDescriptors {
    kept: BTreeMap<(Addr, InstanceId), (u64, Box<Descriptor>)>,
    /// `kept`'s keys by their keep's order: the bound forgets the first.
    order: BTreeMap<u64, (Addr, InstanceId)>,
    /// The instances whose read is a kept descriptor reused, standing until
    /// a GET serves their descriptor, each by its reuse (the count of reuses
    /// at it): an answer asked of one reuse never lands on the next.
    on_trust: BTreeMap<(Addr, InstanceId), u64>,
    /// The runs a put of each address was read at since a token of it last
    /// moved or the last full read, oldest first: only of an address with a
    /// descriptor kept or on trust.
    asked: BTreeMap<Addr, Vec<Run>>,
    /// The next keep's order, for the bound.
    next: u64,
    max: usize,
    reused: u64,
    forgotten: u64,
    outrun: u64,
}

impl Default for KeptDescriptors {
    fn default() -> KeptDescriptors {
        KeptDescriptors {
            kept: BTreeMap::new(),
            order: BTreeMap::new(),
            on_trust: BTreeMap::new(),
            asked: BTreeMap::new(),
            next: 0,
            max: DEFAULT_MAX_KEPT,
            reused: 0,
            forgotten: 0,
            outrun: 0,
        }
    }
}

impl KeptDescriptors {
    /// At most `n` kept; zero is clamped to one.
    #[must_use]
    pub fn max(mut self, n: usize) -> KeptDescriptors {
        self.max = n.max(1);
        self
    }

    /// Keep what `read` found of one instance whose token went, replacing
    /// what was kept of it; anything but a served descriptor is not kept,
    /// and forgets what was. A read the instance held on trust leaves with
    /// it, and is kept as any.
    pub fn keep(&mut self, addr: &Addr, instance: &InstanceId, read: &DescriptorRead) {
        let key = (addr.clone(), instance.clone());
        self.on_trust.remove(&key);
        self.take(&key);
        let Some(d) = read.descriptor() else {
            self.prune(addr);
            return;
        };
        self.next += 1;
        self.order.insert(self.next, key.clone());
        self.kept.insert(key, (self.next, Box::new(d.clone())));
        while self.kept.len() > self.max {
            let Some((_, oldest)) = self.order.pop_first() else {
                break;
            };
            self.kept.remove(&oldest);
            self.forgotten += 1;
            self.prune(&oldest.0);
        }
    }

    /// The descriptor kept of an instance whose token returned, taken out
    /// and counted: the reader holds it again as the instance's read, on
    /// trust until a GET serves its descriptor ([`Observed::heard_run`]).
    pub fn reuse(&mut self, addr: &Addr, instance: &InstanceId) -> Option<DescriptorRead> {
        let key = (addr.clone(), instance.clone());
        let d = self.take(&key)?;
        self.reused += 1;
        self.on_trust.insert(key, self.reused);
        Some(DescriptorRead::Served(d))
    }

    /// Forget what is kept of every instance `observed` describes: a full
    /// read's descriptor is newer than what an instance took with it. The
    /// full read replaces the one a reused descriptor was held in, so none
    /// stands on trust after it, and no run is asked.
    pub fn forget_described(&mut self, observed: &Observed) {
        if let Some(d) = &observed.descriptors {
            let described: Vec<_> = self
                .kept
                .keys()
                .filter(|k| d.contains_key(*k))
                .cloned()
                .collect();
            for k in &described {
                self.take(k);
            }
        }
        self.on_trust.clear();
        self.asked.clear();
    }

    /// The run the descriptor kept of an instance states (core §4.3), when
    /// one is kept and states one.
    pub fn run_of(&self, addr: &Addr, instance: &InstanceId) -> Option<&str> {
        self.kept
            .get(&(addr.clone(), instance.clone()))
            .and_then(|(_, d)| d.run.as_deref())
    }

    /// Whether the instance's read is a kept descriptor reused that no GET
    /// has served yet.
    pub fn on_trust(&self, addr: &Addr, instance: &InstanceId) -> bool {
        self.on_trust
            .contains_key(&(addr.clone(), instance.clone()))
    }

    /// Which reuse the instance's read on trust is (the count of reuses at
    /// it), while it stands on trust: what a GET asked of it is answered
    /// against ([`KeptDescriptors::served`]).
    pub fn reuse_of(&self, addr: &Addr, instance: &InstanceId) -> Option<u64> {
        self.on_trust
            .get(&(addr.clone(), instance.clone()))
            .copied()
    }

    /// A GET asked of an instance on trust under `reuse`
    /// ([`KeptDescriptors::reuse_of`]) served its descriptor. Returns
    /// whether the instance still stood on trust under that reuse, and
    /// takes it off trust if so: the answer is then the latest word of it.
    /// `false` when something newer replaced the read meanwhile — its token
    /// went, or went and came back (a reuse of its own), a full read
    /// replaced it, or another GET's answer came first — and the answer is
    /// stale.
    pub fn served(&mut self, addr: &Addr, instance: &InstanceId, reuse: u64) -> bool {
        let key = (addr.clone(), instance.clone());
        if self.on_trust.get(&key) != Some(&reuse) {
            return false;
        }
        self.on_trust.remove(&key);
        self.prune(addr);
        true
    }

    /// Whether a put of `addr` under `run` was read already
    /// ([`Observed::heard_run`]), since a token of the address last went or
    /// came, or the last full read: its GETs owed are asked, in flight or
    /// answered silent, and none is asked again.
    pub fn asked(&self, addr: &Addr, run: Run) -> bool {
        self.asked.get(addr).is_some_and(|runs| runs.contains(&run))
    }

    /// The runs a put of `addr` was read at ([`KeptDescriptors::asked`]),
    /// oldest first.
    pub fn asked_of(&self, addr: &Addr) -> &[Run] {
        self.asked.get(addr).map_or(&[], Vec::as_slice)
    }

    /// The addresses a put's run tells something of: each with a descriptor
    /// kept, or one reused on trust. What a caller filters the puts it hands
    /// [`Observed::heard_run`] by.
    pub fn addresses(&self) -> BTreeSet<Addr> {
        self.kept
            .keys()
            .chain(self.on_trust.keys())
            .map(|(a, _)| a.clone())
            .collect()
    }

    /// How many descriptors are kept now.
    pub fn len(&self) -> usize {
        self.kept.len()
    }

    /// Whether none is kept.
    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }

    /// How many times a token's return reused a kept descriptor: each a
    /// descriptor GET not made.
    pub fn reused(&self) -> u64 {
        self.reused
    }

    /// How many kept descriptors the bound forgot.
    pub fn forgotten(&self) -> u64 {
        self.forgotten
    }

    /// How many descriptors, kept or reused on trust, a put under another
    /// run outran: each kept one forgotten, each on trust a descriptor GET
    /// owed again.
    pub fn outrun(&self) -> u64 {
        self.outrun
    }

    /// Take what is kept of one instance out, and its order with it.
    fn take(&mut self, key: &(Addr, InstanceId)) -> Option<Box<Descriptor>> {
        let (order, d) = self.kept.remove(key)?;
        self.order.remove(&order);
        Some(d)
    }

    /// Forget each descriptor kept of `addr` that states a run other than
    /// `run`, counted.
    fn forget_other_runs(&mut self, addr: &Addr, run: &str) {
        let outrun: Vec<_> = self
            .kept
            .range((addr.clone(), InstanceId::from_u64(0))..)
            .take_while(|((a, _), _)| a == addr)
            .filter(|(_, (_, d))| states_another_run(d, run))
            .map(|(k, _)| k.clone())
            .collect();
        for k in &outrun {
            self.take(k);
            self.outrun += 1;
        }
        self.prune(addr);
    }

    /// The instances of `addr` standing on trust.
    fn on_trust_of(&self, addr: &Addr) -> Vec<(Addr, InstanceId)> {
        self.on_trust
            .range((addr.clone(), InstanceId::from_u64(0))..)
            .take_while(|((a, _), _)| a == addr)
            .map(|(k, _)| k.clone())
            .collect()
    }

    /// Mark a put of `addr` under `run` read, while anything of the address
    /// is kept or on trust, the oldest run forgotten past
    /// [`MAX_ASKED_RUNS`].
    fn ask(&mut self, addr: &Addr, run: Run) {
        if !self.holds(addr) {
            self.asked.remove(addr);
            return;
        }
        let runs = self.asked.entry(addr.clone()).or_default();
        if !runs.contains(&run) {
            if runs.len() >= MAX_ASKED_RUNS {
                runs.remove(0);
            }
            runs.push(run);
        }
    }

    /// A token of `addr` went or came: every run asked of it is read again
    /// at its next put.
    fn moved(&mut self, addr: &Addr) {
        self.asked.remove(addr);
    }

    /// Whether anything of `addr` is kept or on trust.
    fn holds(&self, addr: &Addr) -> bool {
        let from = (addr.clone(), InstanceId::from_u64(0));
        self.kept
            .range(from.clone()..)
            .next()
            .is_some_and(|((a, _), _)| a == addr)
            || self
                .on_trust
                .range(from..)
                .next()
                .is_some_and(|((a, _), _)| a == addr)
    }

    /// Forget the runs asked of `addr` once nothing of it is kept or on
    /// trust.
    fn prune(&mut self, addr: &Addr) {
        if !self.holds(addr) {
            self.asked.remove(addr);
        }
    }
}

/// Whether `d` states a run other than `run` (a descriptor's spelling,
/// [`zenkey_model::wire::Run::hex`]). One that states none states no other.
fn states_another_run(d: &Descriptor, run: &str) -> bool {
    d.run.as_deref().is_some_and(|r| r != run)
}

impl Observed {
    /// What one instance's descriptor read found, when it was read.
    pub fn descriptor_of(&self, addr: &Addr, instance: &InstanceId) -> Option<&DescriptorRead> {
        self.descriptors
            .as_ref()?
            .get(&(addr.clone(), instance.clone()))
    }

    /// [`Observed::follow`], keeping in `kept` the descriptor each instance
    /// that leaves takes with it, and taking back from `kept` the
    /// descriptor of each instance whose token returns (observer §3.11's
    /// MAY; #982 H3): such an instance is not [undescribed](Observed::undescribed),
    /// and its read stands on trust until a GET serves its descriptor
    /// ([`Observed::heard_run`]). A token of an address gone or come reads
    /// every run asked of it again ([`KeptDescriptors::asked`]). Returns
    /// whether the read changed, and the instances whose kept descriptor
    /// was reused.
    pub fn follow_keeping(
        &mut self,
        moved: &[PresenceTransition],
        kept: &mut KeptDescriptors,
    ) -> (bool, Vec<(Addr, InstanceId)>) {
        for t in moved {
            if !matches!(t.change, PresenceChange::Status { .. }) {
                kept.moved(&t.address);
            }
            if let PresenceChange::InstanceGone { instance } = &t.change {
                match self.descriptor_of(&t.address, instance) {
                    Some(read) => kept.keep(&t.address, instance, read),
                    None => {
                        kept.on_trust.remove(&(t.address.clone(), instance.clone()));
                    }
                }
            }
        }
        if !self.follow(moved) {
            return (false, Vec::new());
        }
        let mut reused = Vec::new();
        for (addr, instance) in self.undescribed() {
            if let Some(read) = kept.reuse(&addr, &instance) {
                self.with_descriptor(&addr, &instance, read);
                reused.push((addr, instance));
            }
        }
        (true, reused)
    }

    /// A put of `addr` stated `run` in band (core §4.3; #1074): what it
    /// says of the descriptors kept of that address, and of those reused
    /// there on trust (see [`KeptDescriptors`], by instance and run). Read
    /// once per `(addr, run)` until a token of the address goes or comes,
    /// or the next full read ([`KeptDescriptors::asked`]; #1079): a pair
    /// asked again returns nothing.
    ///
    /// - **Kept:** each that states another run is forgotten, so its
    ///   token's return owes its GET.
    /// - **Reused on trust:** each instance whose read states another run
    ///   is returned, its descriptor owed again: the caller GETs it
    ///   ([`crate::LensFeed::on_runs`]), and takes it off trust only when
    ///   the GET serves it ([`KeptDescriptors::served`]). One stating `run`
    ///   stays on trust, so a later run is caught too.
    ///
    /// A put names its address, never its instance (§1.1), so a put of
    /// another instance of `addr` outruns one that did not move: that costs
    /// a GET, never a stale read, and at most one per instance on trust per
    /// run heard. A descriptor stating no run states no other. Hand it live
    /// puts: a GET's reply keeps the run it was put under (§4.3), so an old
    /// one costs a GET for nothing. Session-free.
    pub fn heard_run(
        &mut self,
        addr: &Addr,
        run: Run,
        kept: &mut KeptDescriptors,
    ) -> Vec<(Addr, InstanceId)> {
        if kept.asked(addr, run) {
            return Vec::new();
        }
        let hex = run.hex();
        kept.forget_other_runs(addr, &hex);
        let owed: Vec<_> = kept
            .on_trust_of(addr)
            .into_iter()
            .filter(|(a, i)| {
                self.descriptor_of(a, i)
                    .and_then(DescriptorRead::descriptor)
                    .is_some_and(|d| states_another_run(d, &hex))
            })
            .collect();
        kept.outrun += owed.len() as u64;
        kept.ask(addr, run);
        owed
    }
}

/// A member's token key, its address put back.
fn member_token(addr: &Addr, member: &MemberId, epoch: &InstanceId) -> ZkKey {
    ZkKey::Member {
        addr: addr.clone(),
        iface: member.iface.clone(),
        member: member.member.clone(),
        epoch: epoch.clone(),
    }
}

/// What one descriptor GET found (§3.3).
#[derive(Debug, Clone, PartialEq)]
pub enum DescriptorRead {
    /// A descriptor that passes the syntax checks.
    Served(Box<Descriptor>),
    /// A reply that fails the descriptor check, with its findings: a JSON
    /// one, or a compact one refused for its bytes (core §3.3).
    Invalid(String),
    /// A compact descriptor (core §3.3) not read for what the reader does
    /// not hold: the catalog it names (`--catalog`), an index, or a
    /// revision it lists. Never guessed (§8.6), and not a verdict: what it
    /// says of the instance is unknown.
    Unread(String),
    /// No reply within the timeout. Not a verdict.
    Silent,
    /// The GET could not be put on the bus.
    Failed(String),
}

impl From<zenkey::presence::Found> for DescriptorRead {
    fn from(found: zenkey::presence::Found) -> DescriptorRead {
        match found {
            zenkey::presence::Found::Descriptor(d, _) => DescriptorRead::Served(d),
            zenkey::presence::Found::Invalid(why) => DescriptorRead::Invalid(why),
            zenkey::presence::Found::Unread(why) => DescriptorRead::Unread(why),
            zenkey::presence::Found::Nothing => DescriptorRead::Silent,
        }
    }
}

impl DescriptorRead {
    /// The descriptor, when one was served.
    pub fn descriptor(&self) -> Option<&Descriptor> {
        match self {
            DescriptorRead::Served(d) => Some(d),
            _ => None,
        }
    }

    /// The answer as the report spells it.
    pub fn answer(&self) -> DescriptorAnswer {
        match self {
            DescriptorRead::Served(d) => DescriptorAnswer::Served {
                descriptor: d.clone(),
            },
            DescriptorRead::Invalid(findings) => DescriptorAnswer::Invalid {
                findings: findings.clone(),
            },
            DescriptorRead::Unread(reason) => DescriptorAnswer::Unread {
                reason: reason.clone(),
            },
            DescriptorRead::Silent => DescriptorAnswer::Silent,
            DescriptorRead::Failed(reason) => DescriptorAnswer::Failed {
                reason: reason.clone(),
            },
        }
    }

    /// The answer's tag: `served`, `invalid`, `unread`, `silent` or
    /// `failed`.
    pub fn tag(&self) -> &'static str {
        match self {
            DescriptorRead::Served(_) => "served",
            DescriptorRead::Invalid(_) => "invalid",
            DescriptorRead::Unread(_) => "unread",
            DescriptorRead::Silent => "silent",
            DescriptorRead::Failed(_) => "failed",
        }
    }
}

// ─── revisions in hand ──────────────────────────────────────────────────────

/// One contract revision in hand: its fingerprint, its verified bundle, and
/// the contract read from it.
///
/// The bundle is kept beside the contract because decoding a sample needs
/// it (`zenkey_model::decode` reads the schema artifacts it carries), and
/// the contract is shared because a consumer or a client built for a tool
/// takes an `Arc<Contract>` ([`zenkey::consumer::Consumer::for_tool`],
/// [`zenkey::Client::new`]).
#[derive(Debug, Clone)]
pub struct Revision {
    fingerprint: Fingerprint,
    bundle: Bundle,
    contract: Arc<Contract>,
    source: ContractSource,
}

impl Revision {
    /// The revision of a contract loaded from its authoring file. The
    /// bundle is built from it, so the fingerprint is the one a service
    /// implementing it would serve.
    pub fn from_contract(contract: Contract, source: ContractSource) -> Revision {
        let bundle = Bundle::build(&contract);
        Revision {
            fingerprint: bundle.fingerprint(),
            bundle,
            contract: Arc::new(contract),
            source,
        }
    }

    /// The revision a verified bundle carries, its contract read back with
    /// [`Contract::from_bundle`]. The bundle must already be verified
    /// (`Bundle::verify_expecting`); this only reads it.
    pub fn from_bundle(bundle: Bundle, source: ContractSource) -> Result<Revision, BundleError> {
        let contract = Contract::from_bundle(&bundle)?;
        Ok(Revision {
            fingerprint: bundle.fingerprint(),
            bundle,
            contract: Arc::new(contract),
            source,
        })
    }

    pub fn fingerprint(&self) -> &Fingerprint {
        &self.fingerprint
    }

    pub fn iface(&self) -> &IfaceId {
        &self.contract.iface
    }

    pub fn bundle(&self) -> &Bundle {
        &self.bundle
    }

    pub fn contract(&self) -> &Contract {
        &self.contract
    }

    /// The contract, shared: what a tool's consumer or client is built on.
    pub fn shared_contract(&self) -> Arc<Contract> {
        Arc::clone(&self.contract)
    }

    pub fn source(&self) -> ContractSource {
        self.source
    }

    /// The contract as `iface show` and `schema show` print it.
    pub fn view(&self) -> ContractView {
        let c = &*self.contract;
        ContractView {
            iface: c.iface.to_string(),
            fingerprint: self.fingerprint.to_string(),
            minor: c.minor,
            summary: c.summary.clone(),
            uses: c.uses.iter().map(ToString::to_string).collect(),
            resources: c.resources.iter().map(resource_view).collect(),
            requires: c
                .requires
                .iter()
                .map(|(role, r)| RequirementView {
                    role: role.clone(),
                    interface: r.interface.to_string(),
                    cardinality: r.cardinality,
                    optional: r.optional,
                    resources: r.resources.clone(),
                })
                .collect(),
            schemas: c
                .artifacts
                .iter()
                .map(|(id, a)| SchemaArtifact {
                    id: id.clone(),
                    kind: a.kind.as_str().to_owned(),
                    name: a.name.clone(),
                })
                .collect(),
        }
    }

    /// The resource `want` names among those of `kinds` (every kind when
    /// empty): `<kind token>/<template>` (`stream/bandwidth/{ns}/{iface}`,
    /// `@op/diagnostics`), or its template alone when only one such resource
    /// has it. What `schema show`, `call`, `get state` and `watch` take.
    ///
    /// The error is a sentence naming the resources there are: a resource
    /// the revision does not declare is the caller's input to fix.
    pub fn resource(&self, want: &str, kinds: &[Kind]) -> Result<&Resource, String> {
        let c = &*self.contract;
        let eligible = |r: &&Resource| kinds.is_empty() || kinds.contains(&r.kind);
        let exact: Vec<&Resource> = c
            .resources
            .iter()
            .filter(eligible)
            .filter(|r| zenkey::implementation::resource_name(r) == want)
            .collect();
        let by_template: Vec<&Resource> = c
            .resources
            .iter()
            .filter(eligible)
            .filter(|r| r.template.as_str() == want)
            .collect();
        let what = match kinds {
            [] => "resource".to_owned(),
            ks => format!(
                "{} resource",
                ks.iter()
                    .map(|k| k.as_str())
                    .collect::<Vec<_>>()
                    .join(" or ")
            ),
        };
        match (exact.as_slice(), by_template.as_slice()) {
            ([r], _) | ([], [r]) => Ok(*r),
            ([], []) => {
                let names: Vec<String> = c
                    .resources
                    .iter()
                    .filter(eligible)
                    .map(zenkey::implementation::resource_name)
                    .collect();
                Err(if names.is_empty() {
                    format!("{} declares no {what}", c.iface)
                } else {
                    format!(
                        "{} declares no {what} {want:?}; it declares: {}",
                        c.iface,
                        names.join(", ")
                    )
                })
            }
            (_, several) => {
                let names: Vec<String> = several
                    .iter()
                    .map(|r| zenkey::implementation::resource_name(r))
                    .collect();
                Err(format!(
                    "{want:?} is the template of more than one resource of {}: {} — \
                     name one with its kind token",
                    c.iface,
                    names.join(", ")
                ))
            }
        }
    }

    /// `schema show`: every member's type and the artifacts they live in,
    /// for the whole revision or one resource — named in full
    /// (`stream/bandwidth/{ns}/{iface}`) or by its template when only one
    /// resource has it. With `documents`, each artifact's document rides
    /// along ([`SchemaDocument::document`]).
    ///
    /// The error is a sentence naming the resources there are: a resource
    /// the revision does not declare is the caller's input to fix.
    pub fn schema_view(
        &self,
        resource: Option<&str>,
        documents: bool,
    ) -> Result<SchemaView, String> {
        let c = &*self.contract;
        let selected: Vec<&Resource> = match resource {
            None => c.resources.iter().collect(),
            Some(want) => vec![self.resource(want, &[])?],
        };
        let members: Vec<SchemaMember> = selected.iter().flat_map(|r| members_of(r)).collect();
        let wanted: BTreeSet<&str> = match resource {
            None => c.artifacts.keys().map(String::as_str).collect(),
            Some(_) => members
                .iter()
                .filter_map(|m| m.type_.schema.as_deref())
                .collect(),
        };
        let artifacts = c
            .artifacts
            .iter()
            .filter(|(id, _)| wanted.contains(id.as_str()))
            .map(|(id, a)| SchemaDocument {
                id: id.clone(),
                kind: a.kind.as_str().to_owned(),
                name: a.name.clone(),
                document: if documents {
                    Asked::Asked(artifact_document(&a.data))
                } else {
                    Asked::NotAsked
                },
            })
            .collect();
        Ok(SchemaView {
            iface: c.iface.to_string(),
            fingerprint: self.fingerprint.to_string(),
            source: self.source,
            resource: selected
                .first()
                .filter(|_| resource.is_some())
                .map(|r| zenkey::implementation::resource_name(r)),
            members,
            artifacts,
            catalogs: Vec::new(),
        })
    }
}

/// Every member of a resource that names a type, in the spec's order.
fn members_of(r: &Resource) -> Vec<SchemaMember> {
    let resource = zenkey::implementation::resource_name(r);
    let named: Vec<(&str, Option<&TypeId>)> = match &r.body {
        Body::Data(d) => vec![
            ("type", Some(&d.type_)),
            ("attachment", d.attachment.as_ref()),
        ],
        Body::Operation(o) => vec![
            ("request", Some(&o.request)),
            ("response", Some(&o.response)),
            ("error", o.error.as_ref()),
            ("summary", o.summary.as_ref()),
        ],
    };
    named
        .into_iter()
        .filter_map(|(member, t)| {
            Some(SchemaMember {
                resource: resource.clone(),
                member: member.to_owned(),
                type_: type_view(t?),
            })
        })
        .collect()
}

/// An artifact as a document a person or a script can read: a JSON Schema
/// as it is carried, a protobuf descriptor set as its files, messages and
/// enums. A set that does not decode says so in the document, never by
/// vanishing.
fn artifact_document(data: &ArtifactData) -> serde_json::Value {
    match data {
        ArtifactData::Json(v) => v.clone(),
        ArtifactData::Protobuf(bytes) => match prost_reflect::DescriptorPool::decode(&bytes[..]) {
            Ok(pool) => serde_json::json!({
                "files": pool.files().map(|f| serde_json::json!({
                    "name": f.name(),
                    "package": f.package_name(),
                    "messages": f.messages().flat_map(|m| message_docs(&m)).collect::<Vec<_>>(),
                    "enums": f.enums().map(|e| enum_doc(&e)).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            }),
            Err(e) => serde_json::json!({ "unreadable": e.to_string() }),
        },
    }
}

/// One message and every message and enum nested in it, flattened by full
/// name. A map's synthetic entry message is not a message anyone wrote, so
/// it is folded into its field's `map<K, V>` type instead.
fn message_docs(m: &prost_reflect::MessageDescriptor) -> Vec<serde_json::Value> {
    let fields: Vec<serde_json::Value> = m
        .fields()
        .map(|f| {
            let mut doc = serde_json::json!({
                "name": f.name(),
                "number": f.number(),
                "type": field_type(&f),
            });
            let label = if f.is_map() {
                None
            } else if f.is_list() {
                Some("repeated")
            } else if f.cardinality() == prost_reflect::Cardinality::Required {
                Some("required")
            } else if f.supports_presence() && f.containing_oneof().is_none() {
                Some("optional")
            } else {
                None
            };
            if let Some(label) = label {
                doc["label"] = label.into();
            }
            if let Some(o) = f.containing_oneof() {
                doc["oneof"] = o.name().into();
            }
            doc
        })
        .collect();
    let mut out = vec![serde_json::json!({ "name": m.full_name(), "fields": fields })];
    for e in m.child_enums() {
        out.push(enum_doc(&e));
    }
    for child in m.child_messages().filter(|c| !c.is_map_entry()) {
        out.extend(message_docs(&child));
    }
    out
}

fn enum_doc(e: &prost_reflect::EnumDescriptor) -> serde_json::Value {
    serde_json::json!({
        "name": e.full_name(),
        "values": e.values().map(|v| serde_json::json!({"name": v.name(), "number": v.number()})).collect::<Vec<_>>(),
    })
}

fn field_type(f: &prost_reflect::FieldDescriptor) -> String {
    use prost_reflect::Kind;
    fn scalar(k: &Kind) -> String {
        match k {
            Kind::Double => "double".into(),
            Kind::Float => "float".into(),
            Kind::Int32 => "int32".into(),
            Kind::Int64 => "int64".into(),
            Kind::Uint32 => "uint32".into(),
            Kind::Uint64 => "uint64".into(),
            Kind::Sint32 => "sint32".into(),
            Kind::Sint64 => "sint64".into(),
            Kind::Fixed32 => "fixed32".into(),
            Kind::Fixed64 => "fixed64".into(),
            Kind::Sfixed32 => "sfixed32".into(),
            Kind::Sfixed64 => "sfixed64".into(),
            Kind::Bool => "bool".into(),
            Kind::String => "string".into(),
            Kind::Bytes => "bytes".into(),
            Kind::Message(m) => m.full_name().to_owned(),
            Kind::Enum(e) => e.full_name().to_owned(),
        }
    }
    if f.is_map()
        && let Kind::Message(entry) = f.kind()
    {
        return format!(
            "map<{}, {}>",
            scalar(&entry.map_entry_key_field().kind()),
            scalar(&entry.map_entry_value_field().kind())
        );
    }
    scalar(&f.kind())
}

/// A resolved type as the report names it.
pub fn type_view(t: &TypeId) -> TypeView {
    match t {
        TypeId::Protobuf { name, schema } => TypeView {
            kind: "protobuf".into(),
            name: name.clone(),
            schema: Some(schema.clone()),
        },
        TypeId::JsonSchema { name, schema } => TypeView {
            kind: "jsonschema".into(),
            name: name.clone(),
            schema: Some(schema.clone()),
        },
        TypeId::Packed { name, schema } => TypeView {
            kind: "packed".into(),
            name: name.clone(),
            schema: Some(schema.clone()),
        },
        TypeId::Raw {
            media_type,
            media_param,
        } => TypeView {
            kind: "raw".into(),
            name: match media_param {
                Some(p) => format!("{media_type};{p}"),
                None => media_type.clone(),
            },
            schema: None,
        },
    }
}

fn resource_view(r: &Resource) -> ResourceView {
    let body = match &r.body {
        Body::Data(d) => ResourceBody::Data {
            type_: type_view(&d.type_),
            attachment: d.attachment.as_ref().map(type_view),
            encoding: d.encoding,
            attachment_encoding: d.attachment_encoding,
            reliability: d.reliability,
            congestion: d.congestion,
            priority: d.priority,
            express: d.express,
            history: d.history.clone(),
            rate: d.rate.map(|r| r.to_string()),
            retention_s: d.retention_s,
        },
        Body::Operation(o) => ResourceBody::Operation {
            request: type_view(&o.request),
            response: type_view(&o.response),
            error: o.error.as_ref().map(type_view),
            summary: o.summary.as_ref().map(type_view),
            encoding: o.encoding,
            idempotent: o.idempotent,
            fanout: o.fanout,
            serving: o.serving,
            replies: o.replies,
            timeout_ms: o.timeout_ms,
            expires_ms: o.expires_ms,
            priority: o.priority,
        },
    };
    ResourceView {
        name: zenkey::implementation::resource_name(r),
        kind: r.kind,
        token: r.token.as_str().to_owned(),
        template: r.template.as_str().to_owned(),
        params: r.params.clone(),
        optional: r.optional,
        gate: r.gate.clone(),
        cardinality: r.cardinality,
        epoch: r.epoch.clone(),
        deprecated: r.deprecated.clone(),
        doc: r.doc.clone(),
        body,
    }
}

/// What asking for one revision found.
#[derive(Debug, Clone)]
pub enum ContractState {
    /// In hand, verified.
    Held(Arc<Revision>),
    /// No reply verified after both attempts (§8.4), with each refused
    /// reply's tag.
    Unavailable { refused: Vec<String> },
    /// A bundle that verified and whose contract does not read.
    Unreadable { reason: String },
}

impl ContractState {
    /// The revision, when one is held.
    pub fn revision(&self) -> Option<&Arc<Revision>> {
        match self {
            ContractState::Held(r) => Some(r),
            _ => None,
        }
    }

    /// The answer as the report spells it.
    pub fn answer(&self) -> ContractAnswer {
        match self {
            ContractState::Held(r) => ContractAnswer::Held {
                source: r.source(),
                contract: Box::new(r.view()),
            },
            ContractState::Unavailable { refused } => ContractAnswer::Unavailable {
                refused: refused.clone(),
            },
            ContractState::Unreadable { reason } => ContractAnswer::Unreadable {
                reason: reason.clone(),
            },
        }
    }
}

/// Where a view finds a revision: the retrieving store, or an offline set.
///
/// `None` is "not asked": the revision was never looked for here, which a
/// view reports as absence, never as unavailable (O4).
pub trait Contracts {
    fn state(&self, iface: &IfaceId, fingerprint: &Fingerprint) -> Option<ContractState>;

    /// Every revision of `iface` in hand, for what only a held revision can
    /// answer: an interface token's fingerprint prefix (§8.1), which cannot
    /// be retrieved by (§8.4), matched against what is held. Empty by
    /// default, for a source that cannot list what it holds; that is "not
    /// asked", never "none held".
    fn held_of(&self, iface: &IfaceId) -> Vec<Arc<Revision>> {
        let _ = iface;
        Vec::new()
    }
}

/// Contract revisions loaded offline: from authoring files, or from a
/// `.history` root (§9.7). No session, no retrieval: what is here is what
/// was loaded, and a revision that is not here was not asked about.
#[derive(Debug, Clone, Default)]
pub struct ContractSet {
    revisions: BTreeMap<(IfaceId, Fingerprint), Arc<Revision>>,
}

/// Something that did not load into a [`ContractSet`]: a file that is not a
/// valid contract, a bundle that does not verify, a set-level lint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadProblem {
    /// The path, or `set` for a finding about the files together.
    pub at: String,
    pub message: String,
}

impl ContractSet {
    pub fn new() -> ContractSet {
        ContractSet::default()
    }

    /// Adds a revision; a revision already held under its fingerprint is
    /// kept (the fingerprint is the identity).
    pub fn insert(&mut self, revision: Revision) -> Arc<Revision> {
        let key = (revision.iface().clone(), revision.fingerprint().clone());
        Arc::clone(
            self.revisions
                .entry(key)
                .or_insert_with(|| Arc::new(revision)),
        )
    }

    pub fn get(&self, iface: &IfaceId, fingerprint: &Fingerprint) -> Option<&Arc<Revision>> {
        self.revisions.get(&(iface.clone(), fingerprint.clone()))
    }

    /// Every revision of `iface` held, by fingerprint.
    pub fn of_iface(&self, iface: &IfaceId) -> impl Iterator<Item = &Arc<Revision>> + use<'_> {
        let iface = iface.clone();
        self.revisions
            .iter()
            .filter(move |((i, _), _)| *i == iface)
            .map(|(_, r)| r)
    }

    /// Every revision held, by interface then fingerprint.
    pub fn iter(&self) -> impl Iterator<Item = &Arc<Revision>> {
        self.revisions.values()
    }

    pub fn len(&self) -> usize {
        self.revisions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.revisions.is_empty()
    }

    /// Loads authoring files (draft 2). Every lint runs (`load_path`), and
    /// so do the set-level checks (`check_set`) over what loaded: a file
    /// that is not a valid contract is a problem, never a silent skip.
    pub fn load_files<P: AsRef<Path>>(paths: &[P]) -> (ContractSet, Vec<LoadProblem>) {
        let mut set = ContractSet::new();
        let mut problems = Vec::new();
        let mut loaded = Vec::new();
        for path in paths {
            let path = path.as_ref();
            let l = zenkey_model::contract::load_path(path);
            match l.contract {
                Some(c) => loaded.push(c),
                None => problems.push(LoadProblem {
                    at: path.display().to_string(),
                    message: l.report.to_string().trim().to_owned(),
                }),
            }
        }
        let refs: Vec<&Contract> = loaded.iter().collect();
        let report = zenkey_model::contract::check_set(&refs);
        problems.extend(report.errors().map(|d| LoadProblem {
            at: "set".to_owned(),
            message: format!("{} {}: {}", d.code, d.at, d.message),
        }));
        for c in loaded {
            set.insert(Revision::from_contract(c, ContractSource::File));
        }
        (set, problems)
    }

    /// Loads every `*.toml` directly in `dir`, in name order, as
    /// [`ContractSet::load_files`] does. A file there that is not a
    /// contract (a bindings file, say) is reported, not guessed about.
    pub fn load_dir(dir: &Path) -> (ContractSet, Vec<LoadProblem>) {
        let files: Result<Vec<PathBuf>, _> = std::fs::read_dir(dir).map(|rd| {
            let mut v: Vec<PathBuf> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "toml"))
                .collect();
            v.sort();
            v
        });
        match files {
            Ok(files) => ContractSet::load_files(&files),
            Err(e) => (
                ContractSet::new(),
                vec![LoadProblem {
                    at: dir.display().to_string(),
                    message: e.to_string(),
                }],
            ),
        }
    }

    /// Loads whatever `path` is: an authoring file (`*.toml`), a directory
    /// holding authoring files, or else a `.history` root (§9.7). What a
    /// directory of authoring files is not — a bindings file beside them —
    /// is a problem, reported as [`ContractSet::load_dir`] reports it.
    pub fn load_path(path: &Path) -> (ContractSet, Vec<LoadProblem>) {
        if path.is_file() {
            return ContractSet::load_files(&[path]);
        }
        let authoring = std::fs::read_dir(path).is_ok_and(|rd| {
            rd.flatten().any(|e| {
                let p = e.path();
                p.is_file() && p.extension().is_some_and(|x| x == "toml")
            })
        });
        if authoring {
            ContractSet::load_dir(path)
        } else {
            ContractSet::load_history(path)
        }
    }

    /// Adds every revision of `other`; one already held is kept.
    pub fn extend(&mut self, other: ContractSet) {
        for (key, r) in other.revisions {
            self.revisions.entry(key).or_insert(r);
        }
    }

    /// Loads a `.history` root (§9.7): every bundle that verifies against
    /// its file name and lies in its interface's directory. What does not —
    /// the history check's findings (`history::check_tagged`), and a
    /// verified bundle whose contract does not read — is a problem.
    pub fn load_history(root: &Path) -> (ContractSet, Vec<LoadProblem>) {
        let mut set = ContractSet::new();
        if !root.is_dir() {
            return (
                set,
                vec![LoadProblem {
                    at: root.display().to_string(),
                    message: "not a directory".to_owned(),
                }],
            );
        }
        let mut problems: Vec<LoadProblem> = zenkey_model::history::check_tagged(root)
            .into_iter()
            .map(|p| LoadProblem {
                at: p.at,
                message: format!("{}: {}", p.tag, p.message),
            })
            .collect();
        let refused: BTreeSet<String> = problems.iter().map(|p| p.at.clone()).collect();
        let mut dirs: Vec<_> = std::fs::read_dir(root)
            .map(|rd| rd.flatten().collect())
            .unwrap_or_default();
        dirs.sort_by_key(std::fs::DirEntry::file_name);
        for d in dirs {
            let name = d.file_name().to_string_lossy().into_owned();
            if IfaceId::from_str(&name).is_err() {
                continue;
            }
            let mut files: Vec<_> = std::fs::read_dir(d.path())
                .map(|rd| rd.flatten().collect())
                .unwrap_or_default();
            files.sort_by_key(std::fs::DirEntry::file_name);
            for f in files {
                let at = format!("{name}/{}", f.file_name().to_string_lossy());
                if refused.contains(&at) {
                    continue;
                }
                let Some(fp) = f
                    .file_name()
                    .to_string_lossy()
                    .strip_suffix(".bundle.json")
                    .and_then(|h| Fingerprint::parse(&format!("sha256:{h}")).ok())
                else {
                    continue;
                };
                let read = std::fs::read(f.path())
                    .map_err(|e| e.to_string())
                    .and_then(|bytes| {
                        Bundle::verify_expecting(&bytes, &fp).map_err(|e| e.to_string())
                    })
                    .and_then(|b| {
                        Revision::from_bundle(b, ContractSource::History)
                            .map_err(|e| format!("unreadable: {e}"))
                    });
                match read {
                    Ok(r) => {
                        set.insert(r);
                    }
                    Err(message) => problems.push(LoadProblem { at, message }),
                }
            }
        }
        (set, problems)
    }
}

impl Contracts for ContractSet {
    fn state(&self, iface: &IfaceId, fingerprint: &Fingerprint) -> Option<ContractState> {
        self.get(iface, fingerprint)
            .map(|r| ContractState::Held(Arc::clone(r)))
    }

    fn held_of(&self, iface: &IfaceId) -> Vec<Arc<Revision>> {
        self.of_iface(iface).cloned().collect()
    }
}

/// A zid by its value (§3.3, 0.11): zenoh writes it as lowercase hex
/// without leading zeros, and another writer may not, so two spellings of
/// one id compare equal here. Text that is not hex is kept as written, and
/// so matches only itself.
pub fn zid_value(z: &str) -> String {
    let t = z.trim().to_ascii_lowercase();
    if t.is_empty() || !t.bytes().all(|b| b.is_ascii_hexdigit()) {
        return z.to_owned();
    }
    match t.trim_start_matches('0') {
        "" => "0".to_owned(),
        v => v.to_owned(),
    }
}

// ─── the catalog ────────────────────────────────────────────────────────────

/// One instance, as its tokens and descriptor show it.
#[derive(Debug, Clone, Default)]
struct Instance {
    instance_token: bool,
    /// Interface tokens, by interface: the fingerprint prefixes. One per
    /// interface on a conforming instance; kept as a set so a second one is
    /// shown rather than overwritten.
    alive: BTreeMap<IfaceId, BTreeSet<Fp16>>,
    /// `None` when descriptors were not asked for.
    descriptor: Option<DescriptorRead>,
}

/// The index over one [`Observed`]: services, their instances, and what
/// tokens and descriptors say each provides and requires.
#[derive(Debug, Clone)]
pub struct Catalog {
    selector: String,
    complete: bool,
    cut_off_during: bool,
    unparsed: Vec<String>,
    services: BTreeMap<Addr, BTreeMap<InstanceId, Instance>>,
    /// Member tokens, by service: `(iface, member, epoch)`. A member's epoch
    /// is not an instance id, so they belong to the service.
    members: BTreeMap<Addr, BTreeSet<(IfaceId, String, InstanceId)>>,
    /// Every token, for [`zenkey::presence::edges`].
    tokens: Vec<ZkKey>,
}

impl Catalog {
    pub fn new(observed: &Observed) -> Catalog {
        let mut services: BTreeMap<Addr, BTreeMap<InstanceId, Instance>> = BTreeMap::new();
        let mut members: BTreeMap<Addr, BTreeSet<(IfaceId, String, InstanceId)>> = BTreeMap::new();
        for k in &observed.tokens {
            match k {
                ZkKey::Instance { addr, instance } => {
                    services
                        .entry(addr.clone())
                        .or_default()
                        .entry(instance.clone())
                        .or_default()
                        .instance_token = true;
                }
                ZkKey::Alive {
                    addr,
                    iface,
                    instance,
                    fp,
                } => {
                    services
                        .entry(addr.clone())
                        .or_default()
                        .entry(instance.clone())
                        .or_default()
                        .alive
                        .entry(iface.clone())
                        .or_default()
                        .insert(fp.clone());
                }
                ZkKey::Member {
                    addr,
                    iface,
                    member,
                    epoch,
                } => {
                    services.entry(addr.clone()).or_default();
                    members.entry(addr.clone()).or_default().insert((
                        iface.clone(),
                        member.clone(),
                        epoch.clone(),
                    ));
                }
                ZkKey::Data { .. } | ZkKey::Contract { .. } => {}
            }
        }
        if let Some(descriptors) = &observed.descriptors {
            for ((addr, instance), read) in descriptors {
                services
                    .entry(addr.clone())
                    .or_default()
                    .entry(instance.clone())
                    .or_default()
                    .descriptor = Some(read.clone());
            }
        }
        Catalog {
            selector: observed.selector.clone(),
            complete: observed.complete,
            cut_off_during: observed.cut_off_during,
            unparsed: observed.unparsed.clone(),
            services,
            members,
            tokens: observed.tokens.clone(),
        }
    }

    /// Whether the presence read completed before its timeout (§8.1).
    pub fn complete(&self) -> bool {
        self.complete
    }

    /// Whether the presence read's session was cut off while it ran (core
    /// §8.1, 0.38): [`Observed::cut_off_during`].
    pub fn cut_off_during(&self) -> bool {
        self.cut_off_during
    }

    /// The liveliness selector the read was made with, base-relative.
    pub fn selector(&self) -> &str {
        &self.selector
    }

    /// How many services the read saw.
    pub fn service_count(&self) -> usize {
        self.services.len()
    }

    /// Whether some instance of `addr` holds its instance token in this
    /// read (§8.1).
    pub fn has_instance(&self, addr: &Addr) -> bool {
        self.services
            .get(addr)
            .is_some_and(|instances| instances.values().any(|i| i.instance_token))
    }

    /// Whether a descriptor of `addr` carries the synthetic marker a mock
    /// owner puts in `meta` (`gen`, `serve`; #612, FJ8a): traffic made to be
    /// judged, which a judge says out loud rather than paging on.
    pub fn is_synthetic(&self, addr: &Addr) -> bool {
        self.services
            .get(addr)
            .into_iter()
            .flat_map(|instances| instances.values())
            .filter_map(|i| i.descriptor.as_ref()?.descriptor())
            .any(|d| match d.meta.get("synthetic") {
                Some(serde_json::Value::Bool(b)) => *b,
                Some(serde_json::Value::Object(m)) => m.get("synthetic") == Some(&true.into()),
                _ => false,
            })
    }

    /// The session zids `addr`'s descriptors state as `meta.zid`, each by
    /// its value ([`zid_value`]): whose clock is the owner's (§3.3, 0.10).
    /// Empty when no descriptor of `addr` names one, and then a stamp's
    /// clock is unattributable, never foreign.
    pub fn owner_zids(&self, addr: &Addr) -> BTreeSet<String> {
        self.services
            .get(addr)
            .into_iter()
            .flat_map(|instances| instances.values())
            .filter_map(|i| i.descriptor.as_ref()?.descriptor())
            .filter_map(|d| d.meta.get("zid").and_then(|v| v.as_str()))
            .map(zid_value)
            .collect()
    }

    /// The catalogs `addr`'s descriptors name (core §3.3, §8.6), one per
    /// distinct value: `None` for a descriptor that names none. Empty when
    /// no descriptor of `addr` is in hand.
    pub fn stated_catalogs(
        &self,
        addr: &Addr,
    ) -> BTreeSet<Option<zenkey_model::catalog::CatalogId>> {
        self.services
            .get(addr)
            .into_iter()
            .flat_map(|instances| instances.values())
            .filter_map(|i| i.descriptor.as_ref()?.descriptor())
            .map(Descriptor::stated_catalog)
            .collect()
    }

    /// Every service address seen, sorted.
    pub fn addresses(&self) -> impl Iterator<Item = &Addr> {
        self.services.keys()
    }

    /// Every descriptor served, by address then instance.
    pub fn descriptors(&self) -> impl Iterator<Item = &Descriptor> {
        self.services
            .values()
            .flat_map(|instances| instances.values())
            .filter_map(|i| i.descriptor.as_ref()?.descriptor())
    }

    /// The revisions the descriptors name, deduplicated: what a
    /// [`BundleStore`](crate::bus::contracts::BundleStore) retrieves before
    /// a view is built. A token's fingerprint prefix cannot be retrieved by
    /// (§8.4), so only descriptors name revisions.
    pub fn wanted(&self) -> Vec<(IfaceId, Fingerprint)> {
        let set: BTreeSet<(IfaceId, Fingerprint)> = self
            .descriptors()
            .flat_map(|d| d.interfaces.iter())
            .filter_map(|e| {
                Some((
                    IfaceId::from_str(&e.iface).ok()?,
                    Fingerprint::parse(&e.contract).ok()?,
                ))
            })
            .collect();
        set.into_iter().collect()
    }

    /// Whether any instance of `addr` provides `iface`, by token or by
    /// descriptor.
    pub fn provides(&self, addr: &Addr, iface: &IfaceId) -> bool {
        self.services.get(addr).is_some_and(|instances| {
            instances.values().any(|i| {
                i.alive.contains_key(iface)
                    || i.descriptor
                        .as_ref()
                        .and_then(DescriptorRead::descriptor)
                        .is_some_and(|d| d.interfaces.iter().any(|e| e.iface == iface.to_string()))
            })
        })
    }

    /// Every address some instance of which provides `iface`, by token or
    /// by descriptor, sorted (#614, FL8a): the `archive.v1` providers a
    /// reader may ask for last-known state (§4.4, S5), among others. Empty
    /// is what this read showed — whether it was complete is
    /// [`Catalog::complete`]'s to say, never this list's.
    pub fn providers_of(&self, iface: &IfaceId) -> Vec<Addr> {
        self.addresses()
            .filter(|addr| self.provides(addr, iface))
            .cloned()
            .collect()
    }

    /// Every interface some instance of `addr` provides, by token or by
    /// descriptor, sorted. A tokenless interface (U22, `"token": false`) is
    /// here by its descriptor alone.
    pub fn provided(&self, addr: &Addr) -> BTreeSet<IfaceId> {
        let mut out = BTreeSet::new();
        for i in self.services.get(addr).into_iter().flat_map(|m| m.values()) {
            out.extend(i.alive.keys().cloned());
            if let Some(d) = i.descriptor.as_ref().and_then(DescriptorRead::descriptor) {
                out.extend(
                    d.interfaces
                        .iter()
                        .filter_map(|e| IfaceId::from_str(&e.iface).ok()),
                );
            }
        }
        out
    }

    /// The fingerprint prefixes `addr`'s interface tokens for `iface` carry
    /// (§8.1). A prefix cannot be retrieved by (§8.4): it can only be
    /// matched against a revision already held
    /// ([`Contracts::held_of`]).
    pub fn token_prefixes(&self, addr: &Addr, iface: &IfaceId) -> BTreeSet<Fp16> {
        self.services
            .get(addr)
            .into_iter()
            .flat_map(|m| m.values())
            .filter_map(|i| i.alive.get(iface))
            .flatten()
            .cloned()
            .collect()
    }

    /// The revisions of `iface` that `addr`'s instances' descriptors name.
    /// More than one is a rolling upgrade or a split brain; a data key
    /// names no instance, so a decode cannot choose between them.
    pub fn revisions_of(&self, addr: &Addr, iface: &IfaceId) -> BTreeSet<Fingerprint> {
        let want = iface.to_string();
        self.services
            .get(addr)
            .into_iter()
            .flat_map(|instances| instances.values())
            .filter_map(|i| i.descriptor.as_ref()?.descriptor())
            .flat_map(|d| d.interfaces.iter())
            .filter(|e| e.iface == want)
            .filter_map(|e| Fingerprint::parse(&e.contract).ok())
            .collect()
    }

    /// `service list`: every service, instance by instance, each interface
    /// with what its token and its descriptor say.
    pub fn services(&self) -> ServiceListing {
        let services = self
            .services
            .iter()
            .map(|(addr, instances)| ServiceSighting {
                address: addr.to_string(),
                instances: instances
                    .iter()
                    .map(|(id, inst)| InstanceSighting {
                        instance: id.to_string(),
                        instance_token: inst.instance_token,
                        interfaces: iface_rows(inst),
                        descriptor: inst.descriptor.as_ref().map(DescriptorRead::answer).into(),
                    })
                    .collect(),
                members: self
                    .members
                    .get(addr)
                    .into_iter()
                    .flatten()
                    .map(|(iface, member, epoch)| MemberSighting {
                        iface: iface.to_string(),
                        member: member.clone(),
                        epoch: epoch.to_string(),
                    })
                    .collect(),
            })
            .collect();
        ServiceListing {
            selector: self.selector.clone(),
            complete: self.complete,
            cut_off_during: self.cut_off_during,
            services,
            unparsed: self.unparsed.clone(),
            first_hop: Vec::new(),
        }
    }

    /// What this read says of a first-hop device's link (observer §3.11,
    /// #982 H3): up while one of its instance tokens is held, link closed
    /// when the read is complete and shows none — never down, since its
    /// token follows its link — and unobservable otherwise.
    pub fn first_hop_status(&self, addr: &Addr) -> AddressStatus {
        if self.has_instance(addr) {
            AddressStatus::Up
        } else if self.complete {
            AddressStatus::LinkClosed
        } else {
            AddressStatus::Unobservable
        }
    }

    /// Each device of `hop` that `scope` covers, with its face and
    /// [`Catalog::first_hop_status`]: what `service list --face-policy`
    /// adds to [`Catalog::services`].
    pub fn first_hop(&self, hop: &FirstHop, scope: &Scope) -> Vec<FirstHopSighting> {
        hop.devices()
            .filter(|(addr, _)| scope.contains(addr))
            .map(|(addr, face)| FirstHopSighting {
                address: addr.to_string(),
                face: face.to_owned(),
                status: self.first_hop_status(addr),
            })
            .collect()
    }

    /// `service show`: one address, as [`Catalog::services`] shows it. An
    /// address presence did not show has no instances, and the view says
    /// whether the read was complete enough for that to mean anything.
    pub fn service(&self, addr: &Addr) -> ServiceView {
        let want = addr.to_string();
        let found = self
            .services()
            .services
            .into_iter()
            .find(|s| s.address == want);
        let (instances, members) = found.map_or((vec![], vec![]), |s| (s.instances, s.members));
        ServiceView {
            address: want,
            selector: self.selector.clone(),
            complete: self.complete,
            cut_off_during: self.cut_off_during,
            instances,
            members,
            unparsed: self.unparsed.clone(),
            first_hop: None,
        }
    }

    /// [`Catalog::service`], with `addr`'s first hop when `hop` lists it
    /// (observer §3.11, #982 H3).
    pub fn service_given(&self, addr: &Addr, hop: &FirstHop) -> ServiceView {
        ServiceView {
            first_hop: hop.face(addr).map(|face| FirstHopSighting {
                address: addr.to_string(),
                face: face.to_owned(),
                status: self.first_hop_status(addr),
            }),
            ..self.service(addr)
        }
    }

    /// `iface list`: every interface a token or a descriptor names as
    /// provided, or a descriptor's role requires, with who and at which
    /// revisions.
    pub fn ifaces(&self) -> IfaceListing {
        #[derive(Default)]
        struct Seen {
            providers: BTreeSet<String>,
            consumers: BTreeSet<String>,
            revisions: BTreeSet<String>,
            tokenless: bool,
        }
        let mut by: BTreeMap<String, Seen> = BTreeMap::new();
        for (addr, instances) in &self.services {
            for inst in instances.values() {
                for row in iface_rows(inst) {
                    let seen = by.entry(row.iface).or_default();
                    seen.providers.insert(addr.to_string());
                    seen.revisions.extend(row.contract);
                    seen.tokenless |= row.tokenless;
                }
                let requires = inst
                    .descriptor
                    .as_ref()
                    .and_then(DescriptorRead::descriptor)
                    .map(|d| d.requires.as_slice())
                    .unwrap_or_default();
                for r in requires {
                    by.entry(r.interface.clone())
                        .or_default()
                        .consumers
                        .insert(addr.to_string());
                }
            }
        }
        IfaceListing {
            selector: self.selector.clone(),
            complete: self.complete,
            cut_off_during: self.cut_off_during,
            interfaces: by
                .into_iter()
                .map(|(iface, s)| IfaceSummary {
                    iface,
                    providers: s.providers.into_iter().collect(),
                    consumers: s.consumers.into_iter().collect(),
                    revisions: s.revisions.into_iter().collect(),
                    tokenless: s.tokenless,
                })
                .collect(),
            undescribed: self.undescribed(),
        }
    }

    /// Every fingerprint the descriptors name for `iface`, across every
    /// address: what an `<iface>@<prefix>` is resolved against.
    pub fn fingerprints_of(&self, iface: &IfaceId) -> BTreeSet<Fingerprint> {
        self.services
            .keys()
            .flat_map(|addr| self.revisions_of(addr, iface))
            .collect()
    }

    /// `iface show <iface>@<fingerprint>`: [`Catalog::iface`] narrowed to
    /// one revision — the providers whose descriptor names it, or whose
    /// token carries its prefix when no descriptor was read — and that
    /// revision's contract even when no provider names it now.
    pub fn iface_at(
        &self,
        iface: &IfaceId,
        fingerprint: &Fingerprint,
        contracts: &dyn Contracts,
    ) -> IfaceView {
        let mut view = self.iface(iface, contracts);
        let full = fingerprint.to_string();
        let prefix = fingerprint.hex().fp16().to_string();
        view.providers.retain(|p| match &p.contract {
            Some(c) => *c == full,
            None => p.token.as_deref() == Some(prefix.as_str()),
        });
        view.revisions.retain(|r| r.fingerprint == full);
        if view.revisions.is_empty() {
            view.revisions.push(IfaceRevision {
                fingerprint: full,
                providers: vec![],
                contract: contracts
                    .state(iface, fingerprint)
                    .map(|s| s.answer())
                    .into(),
            });
        }
        view
    }

    /// `iface show`: who provides `iface` at which revision, who requires
    /// it, and each revision's contract as `contracts` has it. An empty
    /// [`ContractSet`] asks nothing, and every contract is then absent.
    pub fn iface(&self, iface: &IfaceId, contracts: &dyn Contracts) -> IfaceView {
        let want = iface.to_string();
        let mut providers = Vec::new();
        let mut consumers = Vec::new();
        let mut revisions: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (addr, instances) in &self.services {
            for (id, inst) in instances {
                let descriptor = inst
                    .descriptor
                    .as_ref()
                    .and_then(DescriptorRead::descriptor);
                for row in iface_rows(inst).into_iter().filter(|r| r.iface == want) {
                    let entry = descriptor.and_then(|d| {
                        d.interfaces
                            .iter()
                            .find(|e| Some(&e.contract) == row.contract.as_ref())
                    });
                    let exposes = match (descriptor, entry) {
                        (Some(d), Some(e)) => Fingerprint::parse(&e.contract)
                            .ok()
                            .and_then(|fp| contracts.state(iface, &fp))
                            .and_then(|s| s.revision().cloned())
                            .map(|r| exposure(r.contract(), e, &d.capabilities))
                            .into(),
                        _ => Asked::NotAsked,
                    };
                    if let Some(fp) = &row.contract {
                        revisions
                            .entry(fp.clone())
                            .or_default()
                            .push(format!("{addr}@{id}"));
                    }
                    providers.push(IfaceProvider {
                        address: addr.to_string(),
                        instance: id.to_string(),
                        token: row.token,
                        contract: row.contract,
                        minor: row.minor,
                        tokenless: row.tokenless,
                        unavailable: entry.map(|e| e.unavailable.clone()).unwrap_or_default(),
                        cardinality: entry.map(|e| e.cardinality.clone()).unwrap_or_default(),
                        exposes,
                    });
                }
                for r in descriptor
                    .into_iter()
                    .flat_map(|d| d.requires.iter())
                    .filter(|r| r.interface == want)
                {
                    consumers.push(IfaceConsumer {
                        address: addr.to_string(),
                        instance: id.to_string(),
                        role: r.role.clone(),
                        bindings: r.bindings.clone(),
                        params: r.params.clone(),
                        declared_by: r.declared_by.clone(),
                    });
                }
            }
        }
        let revisions = revisions
            .into_iter()
            .map(|(fp, providers)| IfaceRevision {
                contract: Fingerprint::parse(&fp)
                    .ok()
                    .and_then(|f| contracts.state(iface, &f))
                    .map(|s| s.answer())
                    .into(),
                fingerprint: fp,
                providers,
            })
            .collect();
        IfaceView {
            iface: want,
            complete: self.complete,
            cut_off_during: self.cut_off_during,
            providers,
            consumers,
            revisions,
            undescribed: self.undescribed(),
        }
    }

    /// The edges of the data-flow graph (R3), exactly as the runtime
    /// computes them from these descriptors and tokens.
    pub fn edges(&self) -> Vec<zenkey::presence::Edge> {
        let descriptors: Vec<Descriptor> = self.descriptors().cloned().collect();
        zenkey::presence::edges(&descriptors, &self.tokens)
    }

    /// `graph`: every service as a node, and every binding that matches a
    /// provider present now as an edge ([`Catalog::edges`]).
    pub fn graph(&self) -> BindingGraph {
        let mut nodes = Vec::new();
        let mut role_iface: BTreeMap<(String, String), String> = BTreeMap::new();
        for (addr, instances) in &self.services {
            let mut provides = BTreeSet::new();
            let mut requires = BTreeMap::new();
            for inst in instances.values() {
                provides.extend(inst.alive.keys().map(ToString::to_string));
                if let Some(d) = inst
                    .descriptor
                    .as_ref()
                    .and_then(DescriptorRead::descriptor)
                {
                    provides.extend(d.interfaces.iter().map(|e| e.iface.clone()));
                    for r in &d.requires {
                        role_iface
                            .entry((addr.to_string(), r.role.clone()))
                            .or_insert_with(|| r.interface.clone());
                        requires.entry(r.role.clone()).or_insert_with(|| GraphRole {
                            interface: r.interface.clone(),
                            bindings: r.bindings.clone(),
                        });
                    }
                }
            }
            nodes.push(GraphNode {
                address: addr.to_string(),
                instances: instances.len(),
                provides: provides.into_iter().collect(),
                requires,
            });
        }
        let mut edges: Vec<GraphEdge> = self
            .edges()
            .into_iter()
            .map(|e| GraphEdge {
                interface: role_iface
                    .get(&(e.consumer.clone(), e.role.clone()))
                    .cloned()
                    .unwrap_or_default(),
                consumer: e.consumer,
                role: e.role,
                provider: e.provider,
            })
            .collect();
        edges.sort();
        BindingGraph {
            complete: self.complete,
            cut_off_during: self.cut_off_during,
            nodes,
            edges,
            undescribed: self.undescribed(),
        }
    }

    /// Instances whose descriptor was asked for and did not read.
    fn undescribed(&self) -> Vec<InstanceRef> {
        self.services
            .iter()
            .flat_map(|(addr, instances)| {
                instances.iter().filter_map(move |(id, inst)| {
                    let read = inst.descriptor.as_ref()?;
                    read.descriptor().is_none().then(|| InstanceRef {
                        address: addr.to_string(),
                        instance: id.to_string(),
                        descriptor: read.tag().to_owned(),
                    })
                })
            })
            .collect()
    }
}

/// `namespace list`: the instance tokens of one un-namespaced read, by the
/// namespace each sits under — the chunks before its last six, which are
/// `zk2/<system>/<service>/@zk/instance/<id>`. A key whose last six chunks
/// are not an instance token is kept verbatim in `unparsed`.
pub fn namespaces(
    selector: impl Into<String>,
    keys: &[String],
    complete: bool,
) -> NamespaceListing {
    namespaces_of(selector, keys, complete, false)
}

/// [`namespaces`], from one read: its completeness, and whether its session
/// was cut off while it ran (core §8.1, 0.38).
pub fn namespaces_read(
    selector: impl Into<String>,
    read: &zenkey::presence::PresenceRead,
) -> NamespaceListing {
    namespaces_of(selector, &read.keys, read.complete, read.cut_off_during)
}

fn namespaces_of(
    selector: impl Into<String>,
    keys: &[String],
    complete: bool,
    cut_off_during: bool,
) -> NamespaceListing {
    let mut by: BTreeMap<String, (BTreeSet<String>, usize)> = BTreeMap::new();
    let mut unparsed = Vec::new();
    for key in keys {
        let chunks: Vec<&str> = key.split('/').collect();
        let parsed = chunks
            .len()
            .checked_sub(6)
            .map(|at| chunks.split_at(at))
            .and_then(
                |(ns, token)| match zenkey_model::grammar::parse(&token.join("/")) {
                    Ok(ZkKey::Instance { addr, .. }) => Some((ns.join("/"), addr)),
                    _ => None,
                },
            );
        match parsed {
            Some((ns, addr)) => {
                let (services, instances) = by.entry(ns).or_default();
                services.insert(addr.to_string());
                *instances += 1;
            }
            None => unparsed.push(key.clone()),
        }
    }
    NamespaceListing {
        selector: selector.into(),
        complete,
        cut_off_during,
        namespaces: by
            .into_iter()
            .map(|(namespace, (services, instances))| NamespaceSighting {
                namespace,
                services: services.into_iter().collect(),
                instances,
            })
            .collect(),
        unparsed,
    }
}

/// One instance's interface rows: each interface token, then each
/// descriptor entry, merged where they agree — same interface, and the
/// token's prefix is the descriptor fingerprint's. Where they disagree both
/// rows stand: which one is wrong is a judgement, not this projection's.
fn iface_rows(inst: &Instance) -> Vec<IfaceSighting> {
    let mut rows: Vec<IfaceSighting> = inst
        .alive
        .iter()
        .flat_map(|(iface, fps)| {
            fps.iter().map(move |fp| IfaceSighting {
                iface: iface.to_string(),
                token: Some(fp.to_string()),
                contract: None,
                minor: None,
                tokenless: false,
            })
        })
        .collect();
    let entries = inst
        .descriptor
        .as_ref()
        .and_then(DescriptorRead::descriptor)
        .map(|d| d.interfaces.as_slice())
        .unwrap_or_default();
    for e in entries {
        let prefix = Fingerprint::parse(&e.contract)
            .ok()
            .map(|f| f.hex().fp16().to_string());
        let merged = rows.iter_mut().find(|r| {
            r.iface == e.iface && r.contract.is_none() && r.token.is_some() && r.token == prefix
        });
        match merged {
            Some(r) => {
                r.contract = Some(e.contract.clone());
                r.minor = e.minor;
                r.tokenless = !e.token;
            }
            None => rows.push(IfaceSighting {
                iface: e.iface.clone(),
                token: None,
                contract: Some(e.contract.clone()),
                minor: e.minor,
                tokenless: !e.token,
            }),
        }
    }
    rows.sort_by(|a, b| (&a.iface, &a.token, &a.contract).cmp(&(&b.iface, &b.token, &b.contract)));
    rows
}

/// The compact exposure rule (r3.3 D8, §3.3): the contract's resources,
/// minus the optional ones gated on a capability not held, minus the listed
/// exceptions.
fn exposure(c: &Contract, entry: &InterfaceEntry, held: &[String]) -> Vec<String> {
    c.resources
        .iter()
        .filter(|r| {
            let gated_off = r.optional
                && r.gate.iter().any(|g| {
                    g.strip_prefix("capability:")
                        .is_some_and(|cap| !held.iter().any(|h| h == cap))
                });
            let name = zenkey::implementation::resource_name(r);
            !gated_off && !entry.unavailable.iter().any(|u| u.resource == name)
        })
        .map(zenkey::implementation::resource_name)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    use serde_json::json;

    /// #882: a read that ran to its session's interests timeout says which
    /// bound ended it, and a report that keeps only `complete` names both.
    #[test]
    fn a_read_at_the_interests_timeout_says_which_bound_ended_it() {
        let at_interests = zenkey::presence::PresenceRead {
            keys: Vec::new(),
            complete: false,
            errors: Vec::new(),
            cut_off_during: false,
            at_interests_timeout: true,
        };
        let o = Observed::from_read("zk2/*/*/@zk/**", &at_interests);
        assert!(o.at_interests_timeout);
        assert_eq!(
            o.incomplete_reason("ended at its timeout"),
            Some(zenkey::presence::AT_INTERESTS_TIMEOUT)
        );
        let own = zenkey::presence::PresenceRead {
            errors: vec!["zenoh/string: Timeout".to_owned()],
            at_interests_timeout: false,
            ..at_interests.clone()
        };
        assert_eq!(
            Observed::from_read("zk2/*/*/@zk/**", &own).incomplete_reason("ended at its timeout"),
            Some("ended at its timeout")
        );
        let cut = zenkey::presence::PresenceRead {
            cut_off_during: true,
            ..at_interests
        };
        assert_eq!(
            Observed::from_read("zk2/*/*/@zk/**", &cut).incomplete_reason("ended at its timeout"),
            Some(crate::bus::presence::CUT_OFF_DURING),
            "a cut is said as a cut"
        );
        assert_eq!(incomplete_reason(false, false, RAN_OUT), Some(RAN_OUT));
        assert!(RAN_OUT.contains("routing/interests/timeout"));
    }

    const NETIF_FP: &str = "abababababababababababababababababababababababababababababababab";

    fn descriptor(service: &str, instance: &str, value: serde_json::Value) -> Descriptor {
        let mut v = json!({
            "format": "zk2-descriptor/0.1",
            "service": service,
            "instance": instance,
            "interfaces": [],
        });
        v.as_object_mut()
            .expect("an object")
            .extend(value.as_object().expect("an object").clone());
        serde_json::from_value(v).expect("a descriptor")
    }

    fn observed(keys: &[&str]) -> Observed {
        let keys: Vec<String> = keys.iter().map(|k| (*k).to_owned()).collect();
        Observed::from_keys("zk2/*/*/@zk/**", &keys, true)
    }

    /// A token and a descriptor that agree are one row; a tokenless
    /// interface is a row with no token; a key under `@zk` that is not a
    /// token is shown, not dropped.
    #[test]
    fn tokens_and_descriptors_merge_where_they_agree() {
        let inst = "8f3a5c2e9b1d4f70";
        let mut o = observed(&[
            &format!("zk2/host-a/tc/@zk/instance/{inst}"),
            &format!(
                "zk2/host-a/tc/@zk/alive/tc.netif.v1/{inst}/{}",
                &NETIF_FP[..16]
            ),
            "zk2/host-a/tc/@zk/alive/nope/x/y",
        ]);
        let health = "cd".repeat(32);
        o.descriptors = Some(BTreeMap::from([(
            (
                "host-a/tc".parse().expect("addr"),
                inst.parse().expect("id"),
            ),
            DescriptorRead::Served(Box::new(descriptor(
                "host-a/tc",
                inst,
                json!({"interfaces": [
                    {"iface": "tc.netif.v1", "contract": format!("sha256:{NETIF_FP}"), "minor": 1},
                    {"iface": "health.v1", "contract": format!("sha256:{health}"), "minor": 0, "token": false},
                ]}),
            ))),
        )]));
        let listing = Catalog::new(&o).services();
        assert_eq!(listing.unparsed, ["zk2/host-a/tc/@zk/alive/nope/x/y"]);
        let rows = &listing.services[0].instances[0].interfaces;
        assert_eq!(
            rows,
            &[
                IfaceSighting {
                    iface: "health.v1".into(),
                    token: None,
                    contract: Some(format!("sha256:{health}")),
                    minor: Some(0),
                    tokenless: true,
                },
                IfaceSighting {
                    iface: "tc.netif.v1".into(),
                    token: Some(NETIF_FP[..16].into()),
                    contract: Some(format!("sha256:{NETIF_FP}")),
                    minor: Some(1),
                    tokenless: false,
                },
            ]
        );
    }

    /// A token whose prefix is not the descriptor's fingerprint stays a row
    /// of its own: the projection does not decide which one is right.
    #[test]
    fn a_disagreeing_token_is_not_merged() {
        let inst = "8f3a5c2e9b1d4f70";
        let mut o = observed(&[&format!(
            "zk2/host-a/tc/@zk/alive/tc.netif.v1/{inst}/0000000000000000"
        )]);
        o.descriptors = Some(BTreeMap::from([(
            (
                "host-a/tc".parse().expect("addr"),
                inst.parse().expect("id"),
            ),
            DescriptorRead::Served(Box::new(descriptor(
                "host-a/tc",
                inst,
                json!({"interfaces": [
                    {"iface": "tc.netif.v1", "contract": format!("sha256:{NETIF_FP}"), "minor": 1},
                ]}),
            ))),
        )]));
        let listing = Catalog::new(&o).services();
        let i = &listing.services[0].instances[0];
        assert!(!i.instance_token, "known by its interface token alone");
        assert_eq!(i.interfaces.len(), 2);
    }

    /// `namespace list`'s projection: the prefix before the last six chunks
    /// is the namespace (empty at the bus root), and a key whose tail is not
    /// an instance token is kept, verbatim.
    #[test]
    fn namespaces_are_the_prefix_before_the_instance_token() {
        let inst = "8f3a5c2e9b1d4f70";
        let keys: Vec<String> = [
            format!("zk2/host-a/tc/@zk/instance/{inst}"),
            format!("site/prod/zk2/host-a/tc/@zk/instance/{inst}"),
            format!("site/prod/zk2/host-a/tc/@zk/instance/{}", "0".repeat(16)),
            format!("site/prod/zk2/host-b/tc/@zk/instance/{inst}"),
            "short/key".to_owned(),
            "x/zk2/host-a/tc/@zk/instance/NOT-HEX".to_owned(),
        ]
        .into();
        let l = namespaces("**/zk2/*/*/@zk/instance/*", &keys, true);
        let got: Vec<(&str, Vec<&str>, usize)> = l
            .namespaces
            .iter()
            .map(|n| {
                (
                    n.namespace.as_str(),
                    n.services.iter().map(String::as_str).collect(),
                    n.instances,
                )
            })
            .collect();
        assert_eq!(
            got,
            [
                ("", vec!["host-a/tc"], 1),
                ("site/prod", vec!["host-a/tc", "host-b/tc"], 3),
            ]
        );
        assert_eq!(l.unparsed.len(), 2, "{:?}", l.unparsed);
    }

    /// `iface list`: a provider by token and descriptor, a tokenless one, and
    /// an interface only required — each named once, with who and where.
    #[test]
    fn ifaces_name_providers_consumers_and_revisions() {
        let (a, b) = ("8f3a5c2e9b1d4f70", "0000000000000002");
        let mut o = observed(&[
            &format!("zk2/host-a/tc/@zk/instance/{a}"),
            &format!(
                "zk2/host-a/tc/@zk/alive/tc.netif.v1/{a}/{}",
                &NETIF_FP[..16]
            ),
            &format!("zk2/ws-01/gui/@zk/instance/{b}"),
        ]);
        let health = "cd".repeat(32);
        o.descriptors = Some(BTreeMap::from([
            (
                ("host-a/tc".parse().expect("addr"), a.parse().expect("id")),
                DescriptorRead::Served(Box::new(descriptor(
                    "host-a/tc",
                    a,
                    json!({"interfaces": [
                        {"iface": "tc.netif.v1", "contract": format!("sha256:{NETIF_FP}"), "minor": 1},
                        {"iface": "health.v1", "contract": format!("sha256:{health}"), "minor": 0, "token": false},
                    ]}),
                ))),
            ),
            (
                ("ws-01/gui".parse().expect("addr"), b.parse().expect("id")),
                DescriptorRead::Served(Box::new(descriptor(
                    "ws-01/gui",
                    b,
                    json!({"requires": [
                        {"role": "netif", "interface": "tc.netif.v1", "bindings": ["*/tc"]},
                        {"role": "scenario", "interface": "tc.scenario.v1", "bindings": ["*/tc"]},
                    ]}),
                ))),
            ),
        ]));
        let c = Catalog::new(&o);
        let l = c.ifaces();
        let rows: Vec<(&str, usize, usize, usize, bool)> = l
            .interfaces
            .iter()
            .map(|i| {
                (
                    i.iface.as_str(),
                    i.providers.len(),
                    i.consumers.len(),
                    i.revisions.len(),
                    i.tokenless,
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                ("health.v1", 1, 0, 1, true),
                ("tc.netif.v1", 1, 1, 1, false),
                ("tc.scenario.v1", 0, 1, 0, false),
            ]
        );

        // One revision: its providers; another nobody names: no providers,
        // and its contract not asked (an empty set asks nothing).
        let netif: IfaceId = "tc.netif.v1".parse().expect("iface");
        let fp = Fingerprint::parse(&format!("sha256:{NETIF_FP}")).expect("fp");
        let at = c.iface_at(&netif, &fp, &ContractSet::new());
        assert_eq!(at.providers.len(), 1);
        assert_eq!(at.consumers.len(), 1);
        let other = Fingerprint::parse(&format!("sha256:{}", "e".repeat(64))).expect("fp");
        let at = c.iface_at(&netif, &other, &ContractSet::new());
        assert!(at.providers.is_empty());
        assert_eq!(at.revisions.len(), 1);
        assert!(at.revisions[0].contract.is_not_asked());
        assert_eq!(c.fingerprints_of(&netif), BTreeSet::from([fp]));

        let view = c.service(&"ws-01/gui".parse().expect("addr"));
        assert_eq!(view.instances.len(), 1);
        let none = c.service(&"ws-02/gui".parse().expect("addr"));
        assert!(none.instances.is_empty() && none.complete);
    }

    /// `schema show`: the whole revision names every artifact; one resource
    /// names its members' types and only the artifacts they live in, a
    /// protobuf set read as messages; a template alone finds its resource,
    /// and one the revision does not declare is refused with the list.
    #[test]
    fn a_schema_view_reads_the_bundle_s_artifacts() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../examples/zk2/walkthrough/camera.v1.toml");
        let (set, problems) = ContractSet::load_path(&path);
        assert!(problems.is_empty(), "{problems:?}");
        let r = set.iter().next().expect("camera.v1");

        let whole = r.schema_view(None, false).expect("whole");
        assert!(whole.resource.is_none());
        assert_eq!(whole.artifacts.len(), 1);
        assert!(whole.artifacts[0].document.is_not_asked());

        let image = r.schema_view(Some("image"), true).expect("by template");
        assert_eq!(image.resource.as_deref(), Some("@stream/image"));
        let members: Vec<(&str, &str, &str)> = image
            .members
            .iter()
            .map(|m| {
                (
                    m.member.as_str(),
                    m.type_.kind.as_str(),
                    m.type_.name.as_str(),
                )
            })
            .collect();
        assert_eq!(
            members,
            [
                ("type", "raw", "image/jpeg"),
                ("attachment", "protobuf", "camera.v1.FrameMeta")
            ]
        );
        let Asked::Asked(doc) = &image.artifacts[0].document else {
            panic!("a named resource carries its documents");
        };
        let messages: Vec<&str> = doc["files"]
            .as_array()
            .expect("files")
            .iter()
            .flat_map(|f| f["messages"].as_array().into_iter().flatten())
            .filter_map(|m| m["name"].as_str())
            .collect();
        assert!(messages.contains(&"camera.v1.FrameMeta"), "{doc}");

        let refused = r
            .schema_view(Some("nope"), false)
            .expect_err("not declared");
        assert!(refused.contains("@stream/image"), "{refused}");
    }

    /// A silent descriptor is an answer of its own, and the instance is
    /// named as undescribed wherever a tokenless provider could hide.
    #[test]
    fn a_silent_descriptor_is_named() {
        let inst = "8f3a5c2e9b1d4f70";
        let mut o = observed(&[&format!("zk2/host-a/tc/@zk/instance/{inst}")]);
        o.descriptors = Some(BTreeMap::from([(
            (
                "host-a/tc".parse().expect("addr"),
                inst.parse().expect("id"),
            ),
            DescriptorRead::Silent,
        )]));
        let c = Catalog::new(&o);
        assert_eq!(
            c.services().services[0].instances[0].descriptor,
            Asked::Asked(DescriptorAnswer::Silent)
        );
        let view = c.iface(&"tc.netif.v1".parse().expect("iface"), &ContractSet::new());
        assert_eq!(view.undescribed.len(), 1);
        assert_eq!(view.undescribed[0].descriptor, "silent");
        assert_eq!(c.graph().undescribed.len(), 1);
    }

    /// A read patched from presence (#614, FL4): an instance that appears is
    /// held once and owed a descriptor; described, its interfaces — a
    /// tokenless one too — are the catalog's; a member's handover moves one
    /// token; an instance that leaves takes its token and its descriptor.
    #[test]
    fn a_read_follows_presence_moves() {
        use crate::report::PresenceSource;
        let mut o = observed(&[]);
        o.descriptors = Some(BTreeMap::new());
        let addr: Addr = "host-b/tc".parse().expect("addr");
        let inst = InstanceId::from_u64(9);
        let netem: IfaceId = "tc.netem.v1".parse().expect("iface");
        let t = |change| PresenceTransition {
            at: std::time::SystemTime::UNIX_EPOCH,
            source: PresenceSource::Event,
            address: addr.clone(),
            change,
        };
        let appeared = t(PresenceChange::InstanceAppeared {
            instance: inst.clone(),
        });
        let up = t(PresenceChange::Status {
            from: crate::report::AddressStatus::Unobservable,
            to: crate::report::AddressStatus::Up,
        });
        assert!(o.follow(&[appeared.clone(), up.clone()]));
        assert_eq!(o.undescribed(), [(addr.clone(), inst.clone())]);
        assert!(
            !o.follow(&[appeared, up]),
            "held once; a status moves no token"
        );
        assert!(
            !Catalog::new(&o).provides(&addr, &netem),
            "not described yet"
        );

        o.with_descriptor(
            &addr,
            &inst,
            DescriptorRead::Served(Box::new(descriptor(
                "host-b/tc",
                &inst.to_string(),
                json!({"interfaces": [
                    {"iface": "tc.netem.v1", "contract": format!("sha256:{NETIF_FP}"), "minor": 0, "token": false},
                ]}),
            ))),
        );
        assert!(o.undescribed().is_empty());
        assert!(
            Catalog::new(&o).provides(&addr, &netem),
            "a tokenless interface, from its descriptor alone"
        );

        let member = MemberId {
            iface: netem.clone(),
            member: "eth0".into(),
        };
        let (e1, e2) = (InstanceId::from_u64(1), InstanceId::from_u64(2));
        assert!(o.follow(&[
            t(PresenceChange::MemberAppeared {
                member: member.clone(),
                epoch: e1.clone(),
            }),
            t(PresenceChange::MemberHandover {
                member: member.clone(),
                from: e1,
                to: e2.clone(),
            }),
        ]));
        let members: Vec<&ZkKey> = o
            .tokens
            .iter()
            .filter(|k| matches!(k, ZkKey::Member { .. }))
            .collect();
        assert_eq!(members, [&member_token(&addr, &member, &e2)]);

        assert!(o.follow(&[t(PresenceChange::InstanceGone {
            instance: inst.clone(),
        })]));
        assert!(!Catalog::new(&o).provides(&addr, &netem));
        assert!(o.descriptors.as_ref().is_some_and(BTreeMap::is_empty));
        assert!(
            !o.with_token(ZkKey::Contract {
                iface: netem,
                fingerprint: NETIF_FP.parse().expect("a sha256"),
            }),
            "a contract key is not a token"
        );
    }

    /// Observer §3.11's MAY (#982 H3): an instance that leaves takes its
    /// descriptor with it, and its token's return under the same id reads
    /// it again, owing no GET; a new instance id owes one; a read stating
    /// another run replaces what is kept, a silent one forgets it; and the
    /// bound forgets the oldest kept.
    #[test]
    fn a_descriptor_is_kept_across_its_token_s_return() {
        use crate::report::PresenceSource;
        let addr: Addr = "lab/radio-a".parse().expect("addr");
        let (inst, other) = (InstanceId::from_u64(9), InstanceId::from_u64(10));
        let t = |change| PresenceTransition {
            at: std::time::SystemTime::UNIX_EPOCH,
            source: PresenceSource::Event,
            address: addr.clone(),
            change,
        };
        let appeared = |i: &InstanceId| {
            t(PresenceChange::InstanceAppeared {
                instance: i.clone(),
            })
        };
        let gone = |i: &InstanceId| {
            t(PresenceChange::InstanceGone {
                instance: i.clone(),
            })
        };
        let served = |run: &str| {
            DescriptorRead::Served(Box::new(descriptor(
                "lab/radio-a",
                &inst.to_string(),
                json!({"run": run, "interfaces": [
                    {"iface": "tc.netem.v1", "contract": format!("sha256:{NETIF_FP}"), "minor": 0, "token": false},
                ]}),
            )))
        };
        let netem: IfaceId = "tc.netem.v1".parse().expect("iface");
        let mut o = observed(&[]);
        o.descriptors = Some(BTreeMap::new());
        let mut kept = KeptDescriptors::default();

        assert!(o.follow_keeping(&[appeared(&inst)], &mut kept).0);
        assert_eq!(o.undescribed(), [(addr.clone(), inst.clone())]);
        o.with_descriptor(&addr, &inst, served("00ab"));

        // The link closes and opens again: one transport, then another.
        let (changed, reused) = o.follow_keeping(&[gone(&inst)], &mut kept);
        assert!(changed && reused.is_empty());
        assert_eq!(kept.run_of(&addr, &inst), Some("00ab"));
        assert!(!Catalog::new(&o).provides(&addr, &netem), "gone with it");
        let (_, reused) = o.follow_keeping(&[appeared(&inst)], &mut kept);
        assert_eq!(reused, [(addr.clone(), inst.clone())]);
        assert!(o.undescribed().is_empty(), "no GET owed");
        assert!(Catalog::new(&o).provides(&addr, &netem));
        assert_eq!((kept.reused(), kept.len()), (1, 0));
        assert!(
            kept.on_trust(&addr, &inst),
            "until a put states another run"
        );

        // A gone and back in one batch is the same.
        let (_, reused) = o.follow_keeping(&[gone(&inst), appeared(&inst)], &mut kept);
        assert_eq!(reused.len(), 1);
        assert_eq!(kept.reused(), 2);

        // A new instance owes its GET.
        let (_, reused) = o.follow_keeping(&[appeared(&other)], &mut kept);
        assert!(reused.is_empty());
        assert_eq!(o.undescribed(), [(addr.clone(), other.clone())]);

        // Another run replaces what is kept; a silent read forgets it.
        kept.keep(&addr, &inst, &served("00ab"));
        kept.keep(&addr, &inst, &served("00ac"));
        assert_eq!(kept.run_of(&addr, &inst), Some("00ac"));
        kept.keep(&addr, &inst, &DescriptorRead::Silent);
        assert!(kept.is_empty(), "a silent GET proves nothing to keep");

        // A full read's descriptor is newer than what is kept, and nothing
        // it holds is a reused one.
        kept.keep(&addr, &inst, &served("00ab"));
        assert!(kept.reuse(&addr, &inst).is_some() && kept.on_trust(&addr, &inst));
        kept.keep(&addr, &inst, &served("00ab"));
        kept.forget_described(&o);
        assert!(kept.is_empty(), "the read describes the instance");
        assert!(!kept.on_trust(&addr, &inst) && kept.addresses().is_empty());

        // The bound forgets the oldest kept, counted; a keep made again is
        // the newest.
        let third = InstanceId::from_u64(11);
        let mut small = KeptDescriptors::default().max(2);
        small.keep(&addr, &inst, &served("00ab"));
        small.keep(&addr, &other, &served("00ab"));
        small.keep(&addr, &inst, &served("00ac"));
        small.keep(&addr, &third, &served("00ab"));
        assert_eq!((small.len(), small.forgotten()), (2, 1));
        assert!(small.run_of(&addr, &other).is_none(), "the oldest went");
        assert_eq!(small.run_of(&addr, &inst), Some("00ac"));
        let mut one = KeptDescriptors::default().max(0);
        one.keep(&addr, &inst, &served("00ab"));
        one.keep(&addr, &other, &served("00ab"));
        assert_eq!((one.len(), one.forgotten()), (1, 1));
        assert!(one.run_of(&addr, &inst).is_none(), "zero is one");
    }

    /// #1074: the kept descriptor is by (instance, run). A put under another
    /// run than a descriptor kept of its address states forgets it, so the
    /// token's return owes its GET; a descriptor reused stands on trust until
    /// a put states another run, and is then owed again, once; a put under
    /// its own run, or of another address, costs nothing.
    #[test]
    fn a_put_under_another_run_outruns_a_kept_descriptor() {
        use crate::report::PresenceSource;
        let addr: Addr = "lab/radio-a".parse().expect("addr");
        let elsewhere: Addr = "lab/ground".parse().expect("addr");
        let inst = InstanceId::from_u64(9);
        let t = |change| PresenceTransition {
            at: std::time::SystemTime::UNIX_EPOCH,
            source: PresenceSource::Event,
            address: addr.clone(),
            change,
        };
        let appeared = t(PresenceChange::InstanceAppeared {
            instance: inst.clone(),
        });
        let gone = t(PresenceChange::InstanceGone {
            instance: inst.clone(),
        });
        let served = |members: serde_json::Value| {
            DescriptorRead::Served(Box::new(descriptor(
                "lab/radio-a",
                &inst.to_string(),
                members,
            )))
        };
        let netem = json!([
            {"iface": "tc.netem.v1", "contract": format!("sha256:{NETIF_FP}"), "minor": 0, "token": false},
        ]);
        let at = |run: &str| served(json!({"run": run, "interfaces": netem}));
        let (r1, r2) = (Run::U16(0xab), Run::U16(0xac));
        assert_eq!((r1.hex(), r2.hex()), ("00ab".to_owned(), "00ac".to_owned()));
        let key = (addr.clone(), inst.clone());
        let mut o = observed(&[]);
        o.descriptors = Some(BTreeMap::new());
        let mut kept = KeptDescriptors::default();
        o.follow_keeping(std::slice::from_ref(&appeared), &mut kept);
        o.with_descriptor(&addr, &inst, at("00ab"));
        assert!(kept.addresses().is_empty(), "a read a GET made stands");
        assert!(o.heard_run(&addr, r2, &mut kept).is_empty());

        // While the token is gone: a put under its own run, or of another
        // address, keeps it; one under another run outruns it, and the
        // token's return owes the GET.
        o.follow_keeping(std::slice::from_ref(&gone), &mut kept);
        assert_eq!(kept.addresses(), BTreeSet::from([addr.clone()]));
        assert!(o.heard_run(&addr, r1, &mut kept).is_empty());
        assert!(o.heard_run(&elsewhere, r2, &mut kept).is_empty());
        assert_eq!(kept.run_of(&addr, &inst), Some("00ab"));
        assert!(o.heard_run(&addr, r2, &mut kept).is_empty());
        assert!(
            kept.is_empty() && kept.outrun() == 1,
            "another run outran it"
        );
        let (_, reused) = o.follow_keeping(std::slice::from_ref(&appeared), &mut kept);
        assert!(reused.is_empty());
        assert_eq!(
            o.undescribed(),
            std::slice::from_ref(&key),
            "the GET is owed"
        );

        // The run moved while the token was gone, and nothing crossed: the
        // descriptor is reused on trust, and the first put under the new
        // run owes the GET, once. Its own run keeps it on trust.
        o.with_descriptor(&addr, &inst, at("00ab"));
        let (_, reused) = o.follow_keeping(&[gone.clone(), appeared.clone()], &mut kept);
        assert_eq!(reused, std::slice::from_ref(&key));
        assert!(o.heard_run(&addr, r1, &mut kept).is_empty());
        assert!(kept.on_trust(&addr, &inst), "its own run says nothing more");
        assert_eq!(
            o.heard_run(&addr, r2, &mut kept),
            std::slice::from_ref(&key)
        );
        assert!(kept.on_trust(&addr, &inst), "until a GET serves it");
        assert!(o.heard_run(&addr, r2, &mut kept).is_empty(), "owed once");
        assert_eq!(kept.outrun(), 2);
        // The GET serves it: off trust, and no put is read against it.
        let reuse = kept.reuse_of(&addr, &inst).expect("on trust");
        assert!(kept.served(&addr, &inst, reuse));
        o.with_descriptor(&addr, &inst, at("00ac"));
        assert!(!kept.on_trust(&addr, &inst) && kept.addresses().is_empty());
        assert!(!kept.served(&addr, &inst, reuse), "served once");

        // A run of the other width is another run; a descriptor stating no
        // run states no other one.
        o.follow_keeping(std::slice::from_ref(&gone), &mut kept);
        o.follow_keeping(std::slice::from_ref(&appeared), &mut kept);
        assert_eq!(
            o.heard_run(&addr, Run::U32(0xab), &mut kept),
            std::slice::from_ref(&key)
        );
        o.with_descriptor(&addr, &inst, served(json!({"interfaces": netem})));
        o.follow_keeping(&[gone, appeared], &mut kept);
        assert!(kept.on_trust(&addr, &inst));
        assert!(o.heard_run(&addr, r2, &mut kept).is_empty());
        assert!(kept.on_trust(&addr, &inst));
    }

    /// #1079: a put's `(address, run)` is read once. The GET it owes stays
    /// asked, in flight or answered silent, and the instance on trust; a
    /// later run asks again; a token of the address gone or come, or a full
    /// read, reads every run again; two instances putting under two runs
    /// owe one GET each, however the puts alternate; an answer to one
    /// reuse never lands on the next; the runs asked are bounded.
    #[test]
    fn a_run_is_asked_once_until_a_token_of_its_address_moves() {
        use crate::report::PresenceSource;
        let addr: Addr = "lab/radio-a".parse().expect("addr");
        let elsewhere: Addr = "lab/ground".parse().expect("addr");
        let (a, b) = (InstanceId::from_u64(9), InstanceId::from_u64(10));
        let t = |address: &Addr, change| PresenceTransition {
            at: std::time::SystemTime::UNIX_EPOCH,
            source: PresenceSource::Event,
            address: address.clone(),
            change,
        };
        let appeared = |i: &InstanceId| {
            t(
                &addr,
                PresenceChange::InstanceAppeared {
                    instance: i.clone(),
                },
            )
        };
        let gone = |i: &InstanceId| {
            t(
                &addr,
                PresenceChange::InstanceGone {
                    instance: i.clone(),
                },
            )
        };
        let at = |i: &InstanceId, run: &str| {
            DescriptorRead::Served(Box::new(descriptor(
                "lab/radio-a",
                &i.to_string(),
                json!({"run": run}),
            )))
        };
        let (r1, r2, r3) = (Run::U16(0xab), Run::U16(0xac), Run::U16(0xad));
        let mut o = observed(&[]);
        o.descriptors = Some(BTreeMap::new());
        let mut kept = KeptDescriptors::default();
        // `a` described under r1, then its token goes and comes: on trust.
        o.follow_keeping(&[appeared(&a)], &mut kept);
        o.with_descriptor(&addr, &a, at(&a, "00ab"));
        o.follow_keeping(&[gone(&a), appeared(&a)], &mut kept);
        assert!(kept.on_trust(&addr, &a));

        // A silent GET: one, however many puts state the run, and the
        // instance stays on trust; a later run asks again.
        assert_eq!(
            o.heard_run(&addr, r2, &mut kept),
            [(addr.clone(), a.clone())]
        );
        for _ in 0..10 {
            assert!(o.heard_run(&addr, r2, &mut kept).is_empty());
        }
        assert!(kept.asked(&addr, r2) && kept.on_trust(&addr, &a));
        assert_eq!(o.heard_run(&addr, r3, &mut kept).len(), 1, "a later run");
        assert_eq!(kept.asked_of(&addr), [r2, r3]);
        assert!(o.heard_run(&addr, r1, &mut kept).is_empty(), "its own run");
        assert_eq!(kept.asked_of(&addr), [r2, r3, r1], "read, and owed none");

        // A status, or another address's token, moves nothing asked here;
        // a token of this address reads every run again.
        o.follow_keeping(
            &[
                t(
                    &addr,
                    PresenceChange::Status {
                        from: AddressStatus::Up,
                        to: AddressStatus::Unobservable,
                    },
                ),
                t(
                    &elsewhere,
                    PresenceChange::InstanceAppeared {
                        instance: b.clone(),
                    },
                ),
            ],
            &mut kept,
        );
        assert!(kept.asked(&addr, r2));
        let iface: IfaceId = "tc.netem.v1".parse().expect("iface");
        let fp: Fp16 = NETIF_FP[..16].parse().expect("fp16");
        o.follow_keeping(
            &[t(
                &addr,
                PresenceChange::InterfaceAppeared {
                    instance: a.clone(),
                    iface,
                    fp,
                },
            )],
            &mut kept,
        );
        assert!(kept.asked_of(&addr).is_empty());
        assert_eq!(o.heard_run(&addr, r2, &mut kept).len(), 1, "asked again");
        // A full read reads every run again, and stands on no trust.
        kept.forget_described(&o);
        assert!(kept.asked_of(&addr).is_empty() && !kept.on_trust(&addr, &a));

        // Two instances of the address, an old session under r1 and a new
        // one under r2, both reused on trust: the puts alternate, and each
        // instance is owed once, its GETs silent.
        o.follow_keeping(&[appeared(&b)], &mut kept);
        o.with_descriptor(&addr, &b, at(&b, "00ac"));
        o.follow_keeping(&[gone(&a), gone(&b), appeared(&a), appeared(&b)], &mut kept);
        assert!(kept.on_trust(&addr, &a) && kept.on_trust(&addr, &b));
        let mut owed = Vec::new();
        for _ in 0..10 {
            owed.extend(o.heard_run(&addr, r1, &mut kept));
            owed.extend(o.heard_run(&addr, r2, &mut kept));
        }
        assert_eq!(owed, [(addr.clone(), b.clone()), (addr.clone(), a.clone())]);

        // An answer to one reuse never lands on the next.
        let first = kept.reuse_of(&addr, &b).expect("on trust");
        o.follow_keeping(&[gone(&b), appeared(&b)], &mut kept);
        let second = kept.reuse_of(&addr, &b).expect("on trust again");
        assert_ne!(first, second);
        assert!(!kept.served(&addr, &b, first), "stale");
        assert!(kept.on_trust(&addr, &b));
        assert!(kept.served(&addr, &b, second));

        // The runs asked of an address are bounded, the oldest forgotten.
        for v in 0..=MAX_ASKED_RUNS as u16 {
            o.heard_run(&addr, Run::U16(0x100 + v), &mut kept);
        }
        let asked = kept.asked_of(&addr);
        assert_eq!(asked.len(), MAX_ASKED_RUNS);
        assert_eq!(asked[0], Run::U16(0x101), "the oldest went");
        // Nothing of an address kept or on trust: nothing asked of it.
        assert!(o.heard_run(&elsewhere, r1, &mut kept).is_empty());
        assert!(kept.asked_of(&elsewhere).is_empty());
    }

    /// The providers of an interface, by token or by descriptor alone
    /// (#614, FL8a): what a reader offers to ask for last-known state is
    /// every `archive.v1` provider this read showed, sorted — an address
    /// providing something else is not among them.
    #[test]
    fn providers_of_an_interface_by_token_or_descriptor() {
        let (a, b) = ("8f3a5c2e9b1d4f70", "0000000000000002");
        let mut o = observed(&[
            &format!("zk2/ground/archive/@zk/instance/{a}"),
            &format!(
                "zk2/ground/archive/@zk/alive/archive.v1/{a}/{}",
                &NETIF_FP[..16]
            ),
            &format!("zk2/host-a/tc/@zk/instance/{b}"),
            &format!(
                "zk2/host-a/tc/@zk/alive/tc.netif.v1/{b}/{}",
                &NETIF_FP[..16]
            ),
            &format!("zk2/air/archive/@zk/instance/{b}"),
        ]);
        o.descriptors = Some(BTreeMap::from([(
            ("air/archive".parse().expect("addr"), b.parse().expect("id")),
            DescriptorRead::Served(Box::new(descriptor(
                "air/archive",
                b,
                json!({"interfaces": [
                    {"iface": "archive.v1", "contract": format!("sha256:{NETIF_FP}"), "minor": 0, "token": false},
                ]}),
            ))),
        )]));
        let catalog = Catalog::new(&o);
        let archive: IfaceId = "archive.v1".parse().expect("an interface");
        assert_eq!(
            catalog.providers_of(&archive),
            [
                "air/archive".parse::<Addr>().expect("addr"),
                "ground/archive".parse().expect("addr"),
            ],
            "by descriptor alone, and by token"
        );
        assert!(
            catalog
                .providers_of(&"nav.v2".parse().expect("an interface"))
                .is_empty()
        );
    }
}
