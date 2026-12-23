//! `alarms.v1` (#800, AC), the reads: which alarms fire under a selector
//! (`spec/profiles/alarms/v1.md`), read as §2.14 and §2.15's reader reads
//! them, through a session in the deployment's namespace.
//!
//! What is read, in order (core §4.2's late joiner):
//! 1. when the reader listens: a liveliness subscription to the instance
//!    tokens of the owners in scope (a gap in an owner's presence breaks
//!    its window, §2.15), on a **watch session** of its own and settled
//!    there (#830, core §8.1, 0.37: no presence read is made beside a
//!    liveliness subscriber, and the settle orders the subscription before
//!    the reads on the other session). The watch session is in no
//!    namespace, on the wire keys, and its subscriber has no history
//!    ([`crate::WatchSession`], #875): a token declared before it and
//!    withdrawn later is heard, which a namespaced subscriber without
//!    history never hears (#872), and the round trip is one round trip at
//!    any population but for the first after each reopen of the session's
//!    transport (0.44, F-239; 0.45, F-241).
//!    Its barrier is kept and asked again before each
//!    refresh's presence read; a read made while it does not stand is
//!    possibly incomplete (#851, 0.41), so the scope is not read whole and
//!    nothing reads "no alarm fires". A move of its transport is a loss
//!    (core §8.1, 0.42, F-229): the subscriber may not have heard an owner
//!    leave or come while it was down. Then a subscription to the scope's
//!    alarm keys, then a watch of this reader's own receive path
//!    ([`crate::bus::stall`], core §2.7, 0.27). Both subscriptions call
//!    back into one bounded queue, and what it refuses is counted: a
//!    [`AlarmLoss`] that makes every key unobservable, never ok;
//! 2. presence and every instance's descriptor (core §8.1, §3.3): an
//!    owner implements `alarms.v1` when its descriptor lists it, token or
//!    not (§2.13). Across a constrained face neither crosses, and the
//!    deployment's word stands for them (§2.11);
//! 3. S4's GET of the scope's alarms (`bus::query::state_get`: target
//!    `All`, consolidation `None`), every reply merged with the live
//!    deliveries by the owner's in-band stamp (core §4.2, §4.3: by seq
//!    within a run, the later arrival across two), in the [`AlarmBook`];
//! 4. when asked, every archive's last-known documents of the scope
//!    (core §4.4, an explicit read, never current, S6): what they hold is
//!    shown, and the owners their keys name are in scope (§2.15, F-131).
//!
//! Nothing is judged here, and every payload is read by
//! `zenkey_model::alarms::decode` inside the book. [`AlarmFeed`] is the
//! live reader the watchdog's `alert-firing` and a notifier hold: its
//! deliveries are folded as they come ([`AlarmFeed::next`]), and its
//! refresh — presence, the GET, the archives — is an owned
//! [`AlarmRefresh`], run beside a drain and folded after it, so a drain
//! never waits on a read. [`observe`] is the one-shot reading `zenctl
//! alarms` makes: the feed, listened to for a window when asked, then the
//! longer of a lease and `wait_before_close`, and the reply timeout, more
//! while its owners are watched (core §2.7, 0.25; observer §5.2). The
//! window opens once the feed is open, its subscriptions declared and its
//! first refresh read after them (zk2py round 47's F-154, #819 TE), so the
//! router holds them, and a put from then on is heard.
//!
//! **Both majors** (#984's S3, `alarms.v2` §2.17): the scope names owners,
//! so beside `alarms.v1`'s reads each refresh makes `alarms.v2`'s: a
//! subscription to the owners' records and words
//! ([`AlarmScope::v2_selector`]) and to their heartbeat covering
//! `alarms.v2`, one collection read of `…/alarms.v2/state/**`
//! ([`AlarmScope::v2_get_selector`]: the records' snapshot and the words',
//! read whole by the model's `Seed` in the book), and each `alarms.v2`
//! owner's table, read from the revisions its present descriptors name,
//! held offline ([`AlarmSpec::contracts`]) or retrieved by fingerprint
//! (core §8.4), never another revision's (§4); an owner with no
//! descriptor in hand is named by the revisions held, the deployment's
//! word. Each owner is then read by the major its descriptors list, in the
//! book.
//!
//! **Heartbeats** (`freshness.v2`, alarms.v1 text 0.11; #978's F4): a
//! subscription to each owner's heartbeat covering `alarms.v1` folds into
//! the book's view of its alarms, and a heartbeat in step with the view
//! confirms each alarm it vouches for. Every complete GET re-reads the view
//! of each owner it answers. A live reader, the watchdog's or a notifier's,
//! refreshes on its tick, so a view out of step is mended at the next one;
//! [`observe`]'s window has no tick, and refreshes once a view is due a
//! re-read, after two heartbeats out of step.

use std::collections::BTreeSet;
use std::str::FromStr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime};

use zenkey_model::grammar::{IfaceId, ZkKey};
use zenoh::Session;
use zenoh::sample::{Sample, SampleKind};

use crate::bus::presence::Scope;
use crate::bus::stall::{StallSeen, StallWatch};
use crate::model::alarms::{
    AlarmBook, AlarmSample, AlarmScope, ArchivedAlarm, BookSpec, SeedRead, SlotRead, SlotSample,
    V2Revision, V2Words,
};
use crate::model::catalog::{Catalog, Observed};
use crate::report::{AlarmLoss, AlarmTransition, AlarmVia};

/// `archive.v1`'s interface id: its providers are the archives asked.
const ARCHIVE: &str = "archive.v1";

/// The queue the subscriptions call back into: the monitor's default
/// broadcast capacity, for the same reason (bound it to what a reader can
/// drain, and count what it refuses).
pub const QUEUE: usize = 1024;

/// What a reading asks.
#[derive(Debug, Clone)]
pub struct AlarmSpec {
    /// Each read's timeout: presence, a descriptor, the GET, an archive.
    pub timeout: Duration,
    /// [`observe`]'s window: how long its subscription listens before the
    /// watch after it, the longer of the lease and `wait_before_close`,
    /// and the reply timeout ([`BookSpec::tail`], observer §5.2), counted
    /// from the moment the feed is open. `None`: no subscription, the GET
    /// alone.
    pub window: Option<Duration>,
    /// The operator's word that this host's clock and the owners' agree
    /// within the HLC delta (`freshness.v1` §2.6, ground 1).
    pub clocks_synced: bool,
    /// The routers' lease, keep-alives and `wait_before_close`: the longest
    /// this reader may stall and keep a window lossless (core §2.7, 0.27;
    /// [`zenkey_model::budget::Routers::stall_bound`]), and how long the
    /// owners are watched past a window, the longer of the lease and
    /// `wait_before_close` (observer §5.2). The deployment's word: a face
    /// policy's `[transport]`, its binding's defaults, or zenoh 1.10.1's
    /// (#1011).
    pub routers: zenkey_model::budget::Routers,
    /// Across a constrained face (§2.11): whether the face lets this
    /// reader GET the alarms. `None`: no face.
    pub face: Option<bool>,
    /// Read every archive's last-known documents of the scope (S6).
    pub archives: bool,
    /// The deployment catalogs given (`--catalog`, core §8.6): a GET's
    /// entry is dated under the epoch of the catalog its owner's descriptor
    /// names, read through these (`bus::query::EntryEpochs`; #1087). With
    /// none, an owner naming a catalog leaves its confirmations undated.
    pub catalogs: crate::model::deployment::Catalogs,
    /// The contracts held offline (`--contracts`): an `alarms.v2` owner's
    /// table is read from the revisions its descriptors name, these first,
    /// one not held retrieved by fingerprint; with no descriptor of it in
    /// hand, from these, the deployment's word (`alarms.v2` §4).
    pub contracts: crate::model::catalog::ContractSet,
    /// Across a face, the deployment's word for the owner's major; `None`:
    /// the major the selector spells (`alarms.v2` §2.11).
    pub face_major: Option<zenkey_model::alarms::Major>,
    /// The face's word on the clocks (`link.v2` §2.22,
    /// `FarSide::refuses_late`): across a face whose policy states
    /// `clocks_agree = true`, a heartbeat or a put whose time is late, and
    /// a put with no time, confirm nothing of the alarms (`freshness.v2`
    /// §2.5). Read against this host's clock at each one's arrival.
    pub clocks_agree: bool,
    /// The operator's word that this host's clock reads no time to trust:
    /// with [`AlarmSpec::clocks_agree`], nothing is then refused as late
    /// (`freshness.v2` §2.5, "A reader whose clock is unknown"). A put with
    /// no time still confirms nothing: it has none to read.
    pub clock_unknown: bool,
}

impl AlarmSpec {
    /// No window, no word, zenoh 1.10.1's routers, no face, archives read.
    pub fn new(timeout: Duration) -> AlarmSpec {
        AlarmSpec {
            timeout,
            window: None,
            clocks_synced: false,
            routers: zenkey_model::budget::Routers::default(),
            face: None,
            archives: true,
            catalogs: crate::model::deployment::Catalogs::default(),
            contracts: crate::model::catalog::ContractSet::new(),
            face_major: None,
            clocks_agree: false,
            clock_unknown: false,
        }
    }

    /// The book's half of it.
    pub fn book(&self) -> BookSpec {
        BookSpec {
            timeout: self.timeout,
            routers: self.routers,
            clocks_synced: self.clocks_synced,
            face: self.face,
            face_major: self.face_major,
            clocks_agree: self.clocks_agree,
        }
    }

    /// The longest this reader may stall (core §2.7, 0.27), by the
    /// routers' own keep-alives.
    pub fn stall_bound(&self) -> Duration {
        self.routers.stall_bound()
    }
}

/// What a subscription called back with.
enum Delivery {
    Sample(AlarmSample, crate::model::inband::Envelope),
    /// An `alarms.v2` record's or words' delivery (#984's S3).
    Slot(SlotSample),
    Instance {
        key: ZkKey,
        held: bool,
        at: Instant,
    },
    /// A heartbeat covering alarms.v1 (core §7.5's form 6; #978's F2), or
    /// an owner heartbeat on its class's key (#1110): the key says which.
    Heartbeat {
        key: String,
        stamp: zenkey_model::wire::Stamp,
        tag: zenkey_model::wire::Tag,
        body: Vec<u8>,
        at: Instant,
    },
}

/// The bounded queue's sending half: a refusal is counted, never waited
/// on (a callback must not block zenoh's receive path).
#[derive(Clone)]
struct Queue {
    tx: tokio::sync::mpsc::Sender<Delivery>,
    refused: Arc<AtomicU64>,
}

impl Queue {
    fn send(&self, d: Delivery) {
        if let Err(tokio::sync::mpsc::error::TrySendError::Full(_)) = self.tx.try_send(d) {
            self.refused.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// What the reads of the last refresh found, as a report says it.
#[derive(Debug, Clone, Default)]
pub struct ReadLog {
    /// The presence read: its selector, whether complete, and how many
    /// services in scope it found holding an instance token, and listing
    /// `alarms.v1`; or why it could not be made. `None` across a face.
    pub presence: Option<Result<PresenceSeen, String>>,
    /// The GET: whether it ran to its final reply, or why it could not be
    /// made.
    pub seed: Option<Result<bool, String>>,
    /// The archives asked, or why they could not all be read: the leg's
    /// own presence read, or each archive that failed (what the others
    /// answered is kept).
    pub archives: Option<Result<Vec<String>, String>>,
    /// Replies and deliveries on a non-concrete key, discarded (R6).
    pub discarded: u64,
}

/// One presence read, summed up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresenceSeen {
    pub selector: String,
    pub complete: bool,
    /// The read's session was cut off while it ran (core §8.1, 0.38).
    pub cut_off_during: bool,
    pub services: usize,
    pub listing: usize,
    /// The read was made while the watch session's barrier did not stand
    /// (#851, core §8.1, 0.41): `complete` is false.
    pub unsettled: bool,
}

impl PresenceSeen {
    /// Why the read is possibly incomplete, after "the presence read …";
    /// `None` when it is complete.
    pub fn incomplete_reason(&self) -> Option<&'static str> {
        if !self.complete && self.unsettled && !self.cut_off_during {
            return Some(zenkey::presence::BARRIER_NOT_ESTABLISHED);
        }
        crate::model::catalog::incomplete_reason(
            self.complete,
            self.cut_off_during,
            crate::model::catalog::RAN_OUT,
        )
    }
}

/// A refresh's reads, owned: presence, S4's GET, the archives. Run it
/// beside a drain ([`AlarmRefresh::run`]), and fold what it read
/// ([`AlarmFeed::fold`]).
#[derive(Debug, Clone)]
pub struct AlarmRefresh {
    session: Session,
    scope: AlarmScope,
    spec: AlarmSpec,
    /// What a descriptor is read through, a compact one included (core
    /// §3.3): the feed's, so a revision is retrieved once.
    describing: crate::bus::presence::Describing,
    /// The watch session's barrier, when the feed listens (#851).
    barrier: Option<zenkey::presence::Barrier>,
}

/// What a refresh read, as values.
#[derive(Debug, Clone)]
pub struct Refreshed {
    /// When it started, before any of its reads was asked.
    pub started: Instant,
    /// The presence read, and when it was taken. `None` across a face.
    pub presence: Option<(Instant, Result<Observed, String>)>,
    /// The presence read was made while the watch session's barrier did
    /// not stand (#851, core §8.1, 0.41), so it is not complete.
    pub unsettled: bool,
    pub seed: Result<SeedRead, String>,
    /// `alarms.v2`'s collection read (#984's S3), or why it could not be
    /// made.
    pub seed_v2: Result<SlotRead, String>,
    /// The `alarms.v2` owners' tables and epochs, as this refresh read
    /// them.
    pub words_v2: V2Words,
    pub archived: Option<Result<ArchivesRead, String>>,
}

/// What the archives answered: each archive asked, every last-known
/// document they hold of the scope, and each archive that could not be
/// read, with why. One archive failing keeps what the others answered.
#[derive(Debug, Clone, Default)]
pub struct ArchivesRead {
    pub asked: Vec<String>,
    pub found: Vec<ArchivedAlarm>,
    pub failed: Vec<String>,
}

impl AlarmRefresh {
    /// Presence, then the GET, then the archives — none of them through a
    /// session cut off from every router and peer
    /// ([`crate::bus::presence::cut_off`], core §8.1, 0.37).
    pub async fn run(self) -> Refreshed {
        let started = Instant::now();
        let t = self.spec.timeout;
        let cut = crate::bus::presence::cut_off(&self.session).await;
        // The watch session's barrier, before the presence read (#851, core
        // §8.1, 0.41): made again when it does not stand, and a read made
        // without it is not complete.
        let unsettled = match (&self.barrier, &cut, self.spec.face) {
            (Some(b), None, None) => !b.establish().await,
            _ => false,
        };
        let presence = match self.spec.face {
            Some(_) => None,
            None => Some((
                Instant::now(),
                match &cut {
                    Some(why) => Err(why.clone()),
                    None => crate::bus::presence::observe_through(
                        &self.session,
                        &self.scope.presence_scope(),
                        t,
                        &self.describing,
                    )
                    .await
                    .map(|mut o| {
                        o.complete &= !unsettled;
                        o
                    })
                    .map_err(|e| crate::one_line(&e)),
                },
            )),
        };
        // An owner's entries are dated under the catalog its descriptor
        // names, read through the catalogs given, 0 where it names none;
        // with no descriptor in hand, the catalogs' own (the deployment's
        // word), else 0. Undated where it names one none given is or
        // succeeds (#1087).
        let epochs = crate::bus::query::EntryEpochs::of_presence(
            &self.spec.catalogs,
            presence.as_ref().and_then(|(_, p)| p.as_ref().ok()),
        );
        let observed = presence.as_ref().and_then(|(_, p)| p.as_ref().ok());
        let words_v2 = words_v2(&self.session, &self.spec, observed, &epochs).await;
        let v2_selector = self.scope.v2_get_selector();
        let (seed, seed_v2) = match &cut {
            Some(why) => (Err(why.clone()), Err(why.clone())),
            None => tokio::join!(
                get(&self.session, self.scope.alarms_selector(), t, &epochs),
                get_v2(&self.session, &v2_selector, t),
            ),
        };
        let archived = if self.spec.archives && self.spec.face.is_none() {
            Some(match &cut {
                Some(why) => Err(why.clone()),
                None => archived(&self.session, &self.scope, t, &self.describing).await,
            })
        } else {
            None
        };
        Refreshed {
            started,
            presence,
            unsettled,
            seed,
            seed_v2,
            words_v2,
            archived,
        }
    }
}

/// One collection read of the `alarms.v2` owners' state (`alarms.v2` §2.12,
/// §2.15; core S4): target `All`, consolidation `None`, every reply kept as
/// it came, so the book reads each owner's pages by the model's `Seed`.
pub async fn get_v2(
    session: &Session,
    selector: &str,
    timeout: Duration,
) -> Result<SlotRead, String> {
    let asked_at = Instant::now();
    let replies =
        crate::bus::query::state_get(session, selector, &crate::bus::query::GetOpts::new(timeout))
            .await
            .map_err(|e| format!("GET {selector}: {}", crate::one_line(&e)))?;
    let mut out = SlotRead {
        asked_at,
        complete: true,
        replies: Vec::new(),
    };
    while let Ok(reply) = replies.recv_async().await {
        let Ok(sample) = reply.result() else {
            out.complete = false;
            continue;
        };
        out.replies.push((
            sample.key_expr().as_str().to_owned(),
            sample.payload().to_bytes().into_owned(),
        ));
    }
    Ok(out)
}

/// The `alarms.v2` owners' tables and epochs (`alarms.v2` §4, core §8.6):
/// for each owner whose present descriptors list `alarms.v2`, the one table
/// among the revisions they name (the standard contract writes none, so its
/// revision is not retrieved), held offline or retrieved by fingerprint,
/// never another revision's; its epoch, the one its records' `at` is read
/// under. The revisions held offline are the deployment's word for an
/// owner with no descriptor in hand, as across a face.
///
/// **And its `alarms.v2` revision** (§2.7, text 0.2, F-613): the one its
/// descriptors name for `alarms.v2`, its alarms' horizon and its
/// heartbeat's layout. The standard revision is this reader's own, and is
/// not retrieved; another is held offline or retrieved by fingerprint.
/// Where they name several, the one whose alarms age soonest. Where one
/// they name is neither held nor retrieved, `None`: no horizon is in hand,
/// so the owner's alarms' freshness is unobservable, never the standard's
/// 900 s (§2.7, "A revision not in hand"). The deployment's word is the
/// `alarms.v2` revision held offline, the one whose alarms age soonest
/// where several are.
pub(crate) async fn words_v2(
    session: &Session,
    spec: &AlarmSpec,
    presence: Option<&Observed>,
    epochs: &crate::bus::query::EntryEpochs,
) -> V2Words {
    use zenkey_model::alarms::v2 as m2;
    let held: Vec<Option<Vec<m2::Rule>>> = spec
        .contracts
        .iter()
        .map(|r| m2::table_of(r.contract()))
        .collect();
    let probe = |a: &zenkey_model::grammar::Addr| format!("zk2/{a}/alarms.v2/state/alarms/0");
    let standard = V2Revision::standard();
    let mut out = V2Words {
        word: m2::instance_table(held.iter().map(Option::as_deref))
            .table()
            .map(<[m2::Rule]>::to_vec),
        default_epoch: crate::bus::query::EntryEpochs::of_catalogs(&spec.catalogs)
            .of("zk2/_/_/alarms.v2/state/alarms/0"),
        word_revision: V2Revision::soonest(
            spec.contracts
                .iter()
                .filter(|r| *r.iface() == standard.layout.iface)
                .map(|r| V2Revision::of(r.contract())),
        ),
        ..V2Words::default()
    };
    let Some(o) = presence else {
        return out;
    };
    let catalog = Catalog::new(o);
    let mut named: std::collections::BTreeMap<
        zenkey_model::grammar::Addr,
        BTreeSet<(IfaceId, zenkey_model::canonical::Fingerprint)>,
    > = Default::default();
    // Each owner's `alarms.v2` revisions, as its descriptors name them.
    let mut own: std::collections::BTreeMap<
        zenkey_model::grammar::Addr,
        BTreeSet<(IfaceId, zenkey_model::canonical::Fingerprint)>,
    > = Default::default();
    for ((a, _), read) in o.descriptors.iter().flatten() {
        let Some(d) = read.descriptor() else {
            continue;
        };
        let major = zenkey_model::alarms::Major::of(d.interfaces.iter().map(|e| e.iface.as_str()));
        if major != Some(zenkey_model::alarms::Major::V2) {
            continue;
        }
        let revisions = named.entry(a.clone()).or_default();
        for e in &d.interfaces {
            let (Ok(i), Ok(f)) = (
                IfaceId::from_str(&e.iface),
                zenkey_model::canonical::Fingerprint::parse(&e.contract),
            ) else {
                continue;
            };
            if e.iface == m2::IFACE {
                own.entry(a.clone()).or_default().insert((i, f));
                continue;
            }
            revisions.insert((i, f));
        }
    }
    let store = crate::bus::contracts::BundleStore::new(spec.timeout);
    store.seed(&spec.contracts);
    let wanted: Vec<_> = named
        .values()
        .chain(own.values())
        .flatten()
        .filter(|(_, f)| *f != standard.layout.fingerprint)
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let got = store.fetch_all(session, &wanted).await;
    let in_hand: std::collections::BTreeMap<_, _> = wanted
        .into_iter()
        .zip(got)
        .filter_map(|(w, g)| Some((w, g.ok()?.revision()?.clone())))
        .collect();
    let tables: std::collections::BTreeMap<_, Option<Vec<m2::Rule>>> = in_hand
        .iter()
        .map(|(w, r)| (w.clone(), m2::table_of(r.contract())))
        .collect();
    for (a, fingerprints) in own {
        let each: Option<Vec<V2Revision>> = fingerprints
            .iter()
            .map(|w| {
                if w.1 == standard.layout.fingerprint {
                    Some(standard.clone())
                } else {
                    in_hand.get(w).map(|r| V2Revision::of(r.contract()))
                }
            })
            .collect();
        out.revisions.insert(a, each.and_then(V2Revision::soonest));
    }
    for (a, revisions) in named {
        let of: Vec<Option<&[m2::Rule]>> = revisions
            .iter()
            .filter_map(|w| tables.get(w))
            .map(Option::as_deref)
            .collect();
        out.tables.insert(
            a.clone(),
            m2::instance_table(of).table().map(<[m2::Rule]>::to_vec),
        );
    }
    for a in catalog.addresses() {
        out.epochs.insert(a.clone(), epochs.of(&probe(a)));
    }
    out
}

/// S4's GET of `selector` (core §4.2): target `All`, consolidation
/// `None`, through the crate's one state GET, a snapshot's page read as its
/// entries, each entry's confirmation dated under its owner's epoch
/// (`epochs`), every reply merged per key by its stamp, never the last to
/// arrive (`bus::query::merged`), so the book folds one reply a key. A
/// reply on a wildcard key is discarded (R6); an error reply, a timeout's
/// included, makes it incomplete.
pub async fn get(
    session: &Session,
    selector: &str,
    timeout: Duration,
    epochs: &crate::bus::query::EntryEpochs,
) -> Result<SeedRead, String> {
    let asked_at = Instant::now();
    let replies =
        crate::bus::query::state_get(session, selector, &crate::bus::query::GetOpts::new(timeout))
            .await
            .map_err(|e| format!("GET {selector}: {}", crate::one_line(&e)))?;
    let mut out = SeedRead {
        asked_at,
        complete: true,
        replies: Vec::new(),
        discarded: 0,
        envelopes: Default::default(),
    };
    let mut samples = Vec::new();
    while let Ok(reply) = replies.recv_async().await {
        let Ok(sample) = reply.result() else {
            out.complete = false;
            continue;
        };
        if sample.key_expr().as_str().contains('*') {
            out.discarded += 1;
            continue;
        }
        // A snapshot's page is its entries (core §4.2; #977's E3).
        samples.push(sample.clone());
    }
    // One reply a key, the newer by its stamp (S4): the envelopes are
    // filed by key, and each entry keeps its snapshot's run, which
    // attributes it (§2.14 step 5, text 0.14). A stray `reply_del`, on an
    // alarm its owner's revision under the deletion's run answers by
    // snapshot, is no owner's answer: a reply undecodable, `form`, never a
    // deletion (core §4.2, 0.102). An owner on revision 1.0 answers per
    // key, so its `reply_del` is a deletion.
    let alarms = zenkey::alarms::implementation().shared_contract();
    let held = [&*alarms];
    let mut revisions =
        crate::bus::query::OwnerRevisions::new(session, timeout, &held, None, epochs.catalogs());
    let (entries, strays) =
        crate::bus::query::merged_without_strays(samples, &mut revisions, |s| {
            crate::bus::query::reply_entries_aged(s, epochs)
        })
        .await;
    for sample in strays {
        let (mut reply, _) = sample_of(&sample, AlarmVia::Get);
        reply.delete = false;
        out.envelopes.insert(
            reply.key.clone(),
            Err(zenkey_model::collection::STRAY_REPLY_DEL),
        );
        out.replies.push(reply);
    }
    for entry in entries {
        let (mut reply, envelope) = sample_of(&entry.sample, AlarmVia::Get);
        reply.snapshot_run = entry.snapshot_run;
        if let Some(e) = envelope {
            out.envelopes.insert(reply.key.clone(), e);
        }
        out.replies.push(reply);
    }
    Ok(out)
}

/// A received sample, its zk2c envelope read first (core §7.5): the
/// record is the document alarms.v1 reads, strictly (observer §7.3's
/// profile reader), the run and seq what orders it, the Zenoh stamp its
/// time. A refused envelope's payload is its bytes as they came, which the
/// book never decodes.
/// An `alarms.v2` delivery as the book folds it: its envelope read, its
/// record stripped of it, with CH's tag (#984's S3).
fn slot_sample_of(sample: Sample) -> SlotSample {
    let read = crate::model::inband::read(sample);
    let envelope = crate::model::inband::envelope_of(&read);
    let tag = read.tag();
    let s = read.sample();
    SlotSample {
        stamp: s.timestamp().copied(),
        key: s.key_expr().as_str().to_owned(),
        delete: s.kind() == SampleKind::Delete,
        payload: s.payload().to_bytes().into_owned(),
        tag,
        envelope,
        at: Instant::now(),
    }
}

fn sample_of(sample: &Sample, via: AlarmVia) -> (AlarmSample, crate::model::inband::Envelope) {
    let read = crate::model::inband::read(sample.clone());
    let envelope = crate::model::inband::envelope_of(&read);
    let sample = read.sample();
    (
        AlarmSample {
            key: sample.key_expr().as_str().to_owned(),
            delete: sample.kind() == SampleKind::Delete,
            payload: sample.payload().to_bytes().into_owned(),
            stamp: sample.timestamp().copied(),
            at: Instant::now(),
            wall: SystemTime::now(),
            via,
            snapshot_run: None,
        },
        envelope,
    )
}

/// Every archive presence shows (by token or by descriptor), each asked
/// for its last-known documents of the scope's alarms (core §4.4, S5).
async fn archived(
    session: &Session,
    scope: &AlarmScope,
    timeout: Duration,
    describing: &crate::bus::presence::Describing,
) -> Result<ArchivesRead, String> {
    let all = crate::bus::presence::observe_through(session, &Scope::all(), timeout, describing)
        .await
        .map_err(|e| crate::one_line(&e))?;
    let archive = IfaceId::from_str(ARCHIVE).expect("archive.v1 is an interface id");
    let mut out = ArchivesRead::default();
    for a in Catalog::new(&all).providers_of(&archive) {
        out.asked.push(a.to_string());
        for selector in [
            scope.alarms_selector().to_owned(),
            scope.v2_alarms_selector(),
        ] {
            match zenkey::archive::last_known_all(session, &a, &selector, timeout).await {
                Ok(got) => out.found.extend(got.into_iter().map(|lk| ArchivedAlarm {
                    archive: a.clone(),
                    key: lk.origin,
                    value: lk.value,
                    stamp: lk.timestamp,
                    confirmed: lk.confirmed,
                    tag: lk.tag,
                })),
                Err(e) => out.failed.push(format!("archive {a}: {e}")),
            }
        }
    }
    Ok(out)
}

/// One reader of a scope's alarms, live: see the module doc.
pub struct AlarmFeed {
    book: AlarmBook,
    session: Session,
    /// The watch session the instance tokens' subscription is held on, when
    /// the feed listens (#830, #875).
    watch: Option<crate::WatchSession>,
    /// Its barrier, once the subscription is declared (#851).
    barrier: Option<zenkey::presence::Barrier>,
    /// The watch session's transport events the feed has folded as a loss
    /// ([`zenkey::presence::Barrier::moves`]; 0.42, F-229).
    moves_seen: u64,
    spec: AlarmSpec,
    /// What a descriptor is read through: `spec`'s catalogs, and a store
    /// seeded with its contracts (core §3.3).
    describing: crate::bus::presence::Describing,
    rx: Option<tokio::sync::mpsc::Receiver<Delivery>>,
    refused: Arc<AtomicU64>,
    _tokens: Option<zenoh::pubsub::Subscriber<()>>,
    _data: Option<zenoh::pubsub::Subscriber<()>>,
    _heartbeats: Option<zenoh::pubsub::Subscriber<()>>,
    /// The owners' owner heartbeat key of alarms.v1's collection's class
    /// (`freshness.v2` §2.5, "Both forms"; #1110).
    _owner_heartbeats: Option<zenoh::pubsub::Subscriber<()>>,
    /// `alarms.v2`'s records and words, and their heartbeat (#984's S3).
    _data_v2: Option<zenoh::pubsub::Subscriber<()>>,
    _heartbeats_v2: Option<zenoh::pubsub::Subscriber<()>>,
    discarded: Arc<AtomicU64>,
    stall: Option<Result<StallWatch, String>>,
    stall_seen: StallSeen,
    restart_stall: bool,
    log: ReadLog,
}

impl std::fmt::Debug for AlarmFeed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AlarmFeed")
            .field("scope", self.book.scope())
            .finish_non_exhaustive()
    }
}

impl AlarmFeed {
    /// Opens a reader over `scope`: when `listen`, its subscriptions and
    /// its receive path's watch first, then one refresh, folded. Returns
    /// the feed and the transitions the refresh made: each alarm found,
    /// raised or resolved as a late reader reads it (§2.6).
    ///
    /// Its reads go through `session`, which holds no liveliness
    /// subscriber; a listening feed holds its instance tokens' subscription
    /// on `watch`, a watch session of its own (#830, core §8.1, 0.37; #875).
    /// Listening without one, or with one on `session` itself, is refused,
    /// nothing declared: [`crate::Error::NotAsked`].
    pub async fn open(
        session: &Session,
        watch: Option<&crate::WatchSession>,
        scope: AlarmScope,
        spec: AlarmSpec,
        listen: bool,
    ) -> crate::Result<(AlarmFeed, Vec<AlarmTransition>)> {
        let watch = match (listen, watch) {
            (false, _) => None,
            (true, Some(w)) if w.zid() != session.zid() => Some(w.clone()),
            (true, _) => {
                return Err(crate::Error::not_asked_for(
                    "alarms' instance tokens",
                    crate::error::NotAsked::BesideSubscriber {
                        zid: session.zid().to_string(),
                    },
                ));
            }
        };
        let mut feed = AlarmFeed {
            book: AlarmBook::new(scope, spec.book())
                .with_catalogs(spec.catalogs.held().iter().cloned()),
            session: session.clone(),
            watch,
            barrier: None,
            moves_seen: 0,
            describing: crate::bus::presence::Describing::retrieving(
                &spec.catalogs,
                &spec.contracts,
                spec.timeout,
            ),
            spec,
            rx: None,
            refused: Arc::default(),
            _tokens: None,
            _data: None,
            _heartbeats: None,
            _owner_heartbeats: None,
            _data_v2: None,
            _heartbeats_v2: None,
            discarded: Arc::default(),
            stall: None,
            stall_seen: StallSeen::default(),
            restart_stall: false,
            log: ReadLog::default(),
        };
        if let Some(watch) = feed.watch.clone() {
            feed.listen(&watch).await?;
        }
        let refreshed = feed.refresh_plan().run().await;
        let out = feed.fold(refreshed);
        Ok((feed, out))
    }

    /// The subscriptions, in core §4.2's order, the instance tokens' on
    /// `watch` (#830, #875), and the watch of this reader's receive path.
    async fn listen(&mut self, watch: &crate::WatchSession) -> crate::Result<()> {
        let (tx, rx) = tokio::sync::mpsc::channel(QUEUE);
        let queue = Queue {
            tx,
            refused: Arc::clone(&self.refused),
        };
        let scope = self.book.scope().clone();
        let q = queue.clone();
        // On the wire, without history (#875): each key arrives
        // base-relative. A put of a token already held is no move (the
        // book's): an owner whose session reconnects declares it again.
        let tokens = watch
            .subscribe(
                "alarms' instance tokens",
                &scope.instance_selector(),
                move |h| {
                    if let Ok(key @ ZkKey::Instance { .. }) = zenkey_model::grammar::parse(&h.key) {
                        q.send(Delivery::Instance {
                            key,
                            held: h.held,
                            at: Instant::now(),
                        });
                    }
                },
            )
            .await?;
        // Its routers have read the subscription before any presence read
        // on the other session is answered (#830); kept, and asked again
        // before each refresh's presence read (#851).
        let barrier = watch
            .barrier(&scope.instance_selector(), self.spec.timeout)
            .await?;
        if !barrier.establish().await {
            tracing::warn!(
                selector = %scope.instance_selector(),
                "alarms' instance tokens did not settle: a presence read is possibly \
                 incomplete until their barrier stands"
            );
        }
        self.moves_seen = barrier.moves();
        self.barrier = Some(barrier);
        let q = queue.clone();
        let oq = queue.clone();
        let vq = queue.clone();
        let vhq = queue.clone();
        let hq = queue;
        let discarded = Arc::clone(&self.discarded);
        let discarded_v2 = Arc::clone(&self.discarded);
        let data = crate::bus::teardown::declared(
            "alarms",
            scope.alarms_selector(),
            self.session
                .declare_subscriber(scope.alarms_selector().to_owned())
                .callback(move |s: Sample| {
                    if s.key_expr().as_str().contains('*') {
                        discarded.fetch_add(1, Ordering::Relaxed);
                        return;
                    }
                    let (s, envelope) = sample_of(&s, AlarmVia::Subscription);
                    q.send(Delivery::Sample(s, envelope));
                }),
        )
        .await?;
        // Each owner's heartbeats covering alarms.v1 (#978's F2): folded
        // into the book's view of its alarms, in the queue's one order.
        let heartbeats = crate::bus::teardown::declared(
            "alarms' heartbeats",
            scope.heartbeat_selector(),
            self.session
                .declare_subscriber(scope.heartbeat_selector())
                .callback(move |s: Sample| {
                    let at = Instant::now();
                    // Core §7.5: another form on the key is no heartbeat,
                    // refused before its tag or its body is read.
                    if let Ok((sample, stamp, tag)) =
                        zenkey::inband::admit_heartbeat(crate::model::inband::read(s))
                    {
                        hq.send(Delivery::Heartbeat {
                            key: sample.key_expr().as_str().to_owned(),
                            stamp,
                            tag,
                            body: sample.payload().to_bytes().into_owned(),
                            at,
                        });
                    }
                }),
        )
        .await?;
        // An owner may confirm its alarms by owner heartbeats in place of
        // that heartbeat, and a reader cannot tell which before it hears
        // one (`freshness.v2` §2.5, "Both forms"): the class's key too, in
        // the same queue.
        let owner_heartbeats = crate::bus::teardown::declared(
            "alarms' owner heartbeats",
            scope.owner_heartbeat_selector(),
            self.session
                .declare_subscriber(scope.owner_heartbeat_selector())
                .callback(move |s: Sample| {
                    let at = Instant::now();
                    // Core §7.5: another form on the key is no heartbeat,
                    // refused before its tag or its body is read.
                    if let Ok((sample, stamp, tag)) =
                        zenkey::inband::admit_heartbeat(crate::model::inband::read(s))
                    {
                        oq.send(Delivery::Heartbeat {
                            key: sample.key_expr().as_str().to_owned(),
                            stamp,
                            tag,
                            body: sample.payload().to_bytes().into_owned(),
                            at,
                        });
                    }
                }),
        )
        .await?;
        // alarms.v2's records and words (#984's S3), each with its tag, and
        // its heartbeat, in the queue's one order.
        let data_v2 = crate::bus::teardown::declared(
            "alarms.v2",
            scope.v2_selector(),
            self.session
                .declare_subscriber(scope.v2_selector())
                .callback(move |s: Sample| {
                    if s.key_expr().as_str().contains('*') {
                        discarded_v2.fetch_add(1, Ordering::Relaxed);
                        return;
                    }
                    vq.send(Delivery::Slot(slot_sample_of(s)));
                }),
        )
        .await?;
        let heartbeats_v2 = crate::bus::teardown::declared(
            "alarms.v2's heartbeats",
            scope.heartbeat_v2_selector(),
            self.session
                .declare_subscriber(scope.heartbeat_v2_selector())
                .callback(move |s: Sample| {
                    let at = Instant::now();
                    if let Ok((sample, stamp, tag)) =
                        zenkey::inband::admit_heartbeat(crate::model::inband::read(s))
                    {
                        vhq.send(Delivery::Heartbeat {
                            key: sample.key_expr().as_str().to_owned(),
                            stamp,
                            tag,
                            body: sample.payload().to_bytes().into_owned(),
                            at,
                        });
                    }
                }),
        )
        .await?;
        self._data_v2 = Some(data_v2);
        self._heartbeats_v2 = Some(heartbeats_v2);
        self.book.subscribed(Instant::now());
        self.stall = Some(StallWatch::start(&self.session).await);
        self._tokens = Some(tokens);
        self._data = Some(data);
        self._heartbeats = Some(heartbeats);
        self._owner_heartbeats = Some(owner_heartbeats);
        self.rx = Some(rx);
        Ok(())
    }

    /// The book: every judgement reads it.
    pub fn book(&self) -> &AlarmBook {
        &self.book
    }

    /// What the last refresh's reads found.
    pub fn log(&self) -> &ReadLog {
        &self.log
    }

    /// The spec it reads with.
    pub fn spec(&self) -> &AlarmSpec {
        &self.spec
    }

    /// The selectors put to the bus, base-relative: what was read, and no
    /// wider (tooling guide O5).
    pub fn asked(&self) -> Vec<String> {
        let scope = self.book.scope();
        let mut out = Vec::new();
        if self.spec.face.is_none() {
            out.push(scope.presence_scope().selector());
        }
        out.push(scope.alarms_selector().to_owned());
        out.push(scope.v2_get_selector());
        if self.rx.is_some() {
            out.push(scope.v2_selector());
            out.push(scope.instance_selector());
        }
        let mut seen = BTreeSet::new();
        out.retain(|s| seen.insert(s.clone()));
        out
    }

    /// A refresh's reads, owned, to run beside a drain.
    pub fn refresh_plan(&self) -> AlarmRefresh {
        AlarmRefresh {
            session: self.session.clone(),
            scope: self.book.scope().clone(),
            spec: self.spec.clone(),
            describing: self.describing.clone(),
            barrier: self.barrier.clone(),
        }
    }

    /// One refresh, run and folded: when nothing drains beside it.
    pub async fn refresh(&mut self) -> Vec<AlarmTransition> {
        self.restart_watch().await;
        let r = self.refresh_plan().run().await;
        self.fold(r)
    }

    /// What a refresh read, folded: a receive path that could not be
    /// watched, presence, the archives, then the GET's replies and its end;
    /// then the receive path's watch and every key's verdict. Returns every
    /// transition it made.
    pub fn fold(&mut self, r: Refreshed) -> Vec<AlarmTransition> {
        let (now, wall) = (Instant::now(), SystemTime::now());
        let mut out = Vec::new();
        // A receive path that could not be watched may have lost anything
        // before this refresh: a loss when it started, which its presence
        // read and its GET, both asked after it, heal as any loss is healed
        // (the GET for the keys it answers, and every window restarting from
        // it; core §2.7, 0.27). Folded at the refresh's start, before its
        // reads: at the fold it would follow the GET, and heal never.
        if matches!(self.stall, Some(Err(_))) {
            out.extend(self.book.lose(
                AlarmLoss {
                    dropped: 0,
                    stalled: true,
                },
                r.started,
                wall,
            ));
        }
        match r.presence {
            None => self.log.presence = None,
            Some((at, Ok(o))) => {
                out.extend(self.book.presence_read(&o, at));
                let scope = self.book.scope();
                let catalog = Catalog::new(&o);
                let present: Vec<_> = catalog
                    .addresses()
                    .filter(|a| scope.selects_owner(a) && catalog.has_instance(a))
                    .collect();
                let listing = present
                    .iter()
                    .filter(|a| {
                        matches!(
                            self.book.presence_of(a),
                            zenkey_model::alarms::Presence::Present(
                                zenkey_model::alarms::Listing::Listed { .. }
                            )
                        )
                    })
                    .count();
                self.log.presence = Some(Ok(PresenceSeen {
                    selector: o.selector.clone(),
                    complete: o.complete,
                    cut_off_during: o.cut_off_during,
                    services: present.len(),
                    listing,
                    unsettled: r.unsettled,
                }));
            }
            Some((_, Err(e))) => self.log.presence = Some(Err(e)),
        }
        match r.archived {
            None => {}
            Some(Ok(read)) => {
                self.book.archived(read.found);
                // An archive not read could know an absent owner (F-131):
                // the run is no verdict over it, never "nothing fires".
                self.log.archives = Some(if read.failed.is_empty() {
                    Ok(read.asked)
                } else {
                    Err(read.failed.join("; "))
                });
            }
            Some(Err(e)) => self.log.archives = Some(Err(e)),
        }
        self.book.v2_words(r.words_v2);
        match r.seed {
            Ok(read) => {
                self.log.seed = Some(Ok(read.complete));
                self.log.discarded += read.discarded;
                out.extend(self.book.seed(read, now, wall));
            }
            Err(e) => self.log.seed = Some(Err(e)),
        }
        match r.seed_v2 {
            Ok(read) => {
                if let Some(Ok(c)) = &mut self.log.seed {
                    *c &= read.complete;
                }
                out.extend(self.book.seed_v2(read, now, wall));
            }
            Err(e) => {
                if !matches!(self.log.seed, Some(Err(_))) {
                    self.log.seed = Some(Err(e));
                }
            }
        }
        out.extend(self.take_refused(now, wall));
        out.extend(self.check_stall(now, wall));
        out.extend(self.book.sweep(now, wall));
        out
    }

    /// The next delivery, folded: a loss first, when the queue refused
    /// some since, then the delivery. `None` once the subscriptions are
    /// gone, or when the feed does not listen.
    pub async fn next(&mut self) -> Option<Vec<AlarmTransition>> {
        self.restart_watch().await;
        let (barrier, seen) = (self.barrier.clone(), self.moves_seen);
        let rx = self.rx.as_mut()?;
        let d = tokio::select! {
            biased;
            d = rx.recv() => Some(d?),
            () = watch_moved(barrier.as_ref(), seen) => None,
        };
        let (now, wall) = (Instant::now(), SystemTime::now());
        let Some(d) = d else {
            // The watch session's transport moved (core §8.1, 0.42, F-229):
            // its subscriber, which has no history, may not have heard an
            // owner leave or come while it was down, so what presence moved
            // is not known whole. A loss, healed as any loss is, by the
            // next refresh's reads after the barrier made again.
            self.moves_seen = barrier.as_ref().map_or(seen, |b| b.moves());
            let mut out = self.take_refused(now, wall);
            out.extend(self.book.lose(
                AlarmLoss {
                    dropped: 0,
                    stalled: true,
                },
                now,
                wall,
            ));
            return Some(out);
        };
        let mut out = self.take_refused(now, wall);
        let clock = self.clock(wall);
        match d {
            Delivery::Sample(s, envelope) => {
                out.extend(self.book.sample_across(s, envelope, clock));
            }
            Delivery::Slot(s) => out.extend(self.book.sample_v2_across(s, wall, clock)),
            Delivery::Instance { key, held, at } => {
                if let ZkKey::Instance { addr, instance } = key {
                    self.book.instance(&addr, &instance, held, at);
                }
            }
            Delivery::Heartbeat {
                key,
                stamp,
                tag,
                body,
                at,
            } => {
                // Core §7.5: the layout is the key's to say, never the
                // bytes'.
                if zenkey_model::heartbeat::owner_class(&key).is_some() {
                    self.book
                        .owner_heartbeat_across(&key, stamp, tag, &body, at, clock);
                } else {
                    self.book
                        .heartbeat_across(&key, stamp, tag, &body, at, clock);
                }
            }
        }
        out.extend(self.check_stall(now, wall));
        Some(out)
    }

    /// Every key's verdict at this instant: what moved with no sample.
    pub fn sweep(&mut self) -> Vec<AlarmTransition> {
        let (now, wall) = (Instant::now(), SystemTime::now());
        let mut out = self.take_refused(now, wall);
        out.extend(self.check_stall(now, wall));
        out.extend(self.book.sweep(now, wall));
        out
    }

    /// This host's clock at `wall`, as a heartbeat's or a put's time is
    /// read against it across a face that gave its word
    /// ([`AlarmSpec::clocks_agree`]): unknown on the operator's word
    /// ([`AlarmSpec::clock_unknown`]), and for an instant before the Unix
    /// epoch.
    fn clock(&self, wall: SystemTime) -> zenkey_model::deadline::Clock {
        use zenkey_model::deadline::Clock;
        if self.spec.clock_unknown {
            return Clock::Unknown;
        }
        wall.duration_since(SystemTime::UNIX_EPOCH)
            .ok()
            .and_then(|d| i128::try_from(d.as_millis()).ok())
            .map_or(Clock::Unknown, Clock::At)
    }

    /// The deliveries the queue refused since last asked, as one loss:
    /// taken wherever the book is judged, so a refusal after the last
    /// delivery is still lost, never missed.
    fn take_refused(&mut self, now: Instant, wall: SystemTime) -> Vec<AlarmTransition> {
        let refused = self.refused.swap(0, Ordering::Relaxed);
        if refused == 0 {
            return Vec::new();
        }
        self.book.lose(
            AlarmLoss {
                dropped: refused,
                stalled: false,
            },
            now,
            wall,
        )
    }

    /// A watch restarted after it saw a stall, so that the next one is seen
    /// too.
    async fn restart_watch(&mut self) {
        if self.restart_stall {
            // Cleared only once the new watch stands: a drain that drops
            // this future mid-start retries it on its next call.
            let watch = StallWatch::start(&self.session).await;
            self.stall = Some(watch);
            self.stall_seen = StallSeen::default();
            self.restart_stall = false;
        }
    }

    /// The receive path, read: a stall past the bound, or a transport of
    /// this session closed, is a loss (core §2.7, 0.27). A path that could
    /// not be watched is a loss at every refresh ([`AlarmFeed::fold`]).
    fn check_stall(&mut self, now: Instant, wall: SystemTime) -> Vec<AlarmTransition> {
        let stalled = match &self.stall {
            None | Some(Err(_)) => false,
            Some(Ok(w)) => {
                let seen = w.read();
                let bound = self.spec.stall_bound();
                let fresh = (seen.gap > bound && self.stall_seen.gap <= bound)
                    || seen.transports_closed > self.stall_seen.transports_closed;
                self.stall_seen = seen;
                if fresh {
                    self.restart_stall = true;
                }
                fresh
            }
        };
        if stalled {
            self.book.lose(
                AlarmLoss {
                    dropped: 0,
                    stalled: true,
                },
                now,
                wall,
            )
        } else {
            Vec::new()
        }
    }

    /// Deliveries discarded on a non-concrete key (R6), so far.
    pub fn discarded(&self) -> u64 {
        self.discarded.load(Ordering::Relaxed) + self.log.discarded
    }
}

/// One reading of a scope's alarms, as values: the book, what its reads
/// found, and when it was judged.
#[derive(Debug, Clone)]
pub struct AlarmObservation {
    /// The namespace the session is in; empty for the bus root.
    pub namespace: String,
    pub spec: AlarmSpec,
    /// The selector asked.
    pub selector: String,
    /// The book, as the reading left it; an `Err` when the reader could not
    /// be opened.
    pub book: Result<AlarmBook, String>,
    pub log: ReadLog,
    pub asked: Vec<String>,
    /// How long the subscription listened, when one did.
    pub listened: Option<Duration>,
    pub at: Instant,
    pub wall: SystemTime,
}

/// Resolves once the watch session has had a transport event since the
/// feed last folded `seen`; never without a barrier.
async fn watch_moved(barrier: Option<&zenkey::presence::Barrier>, seen: u64) {
    match barrier {
        Some(b) => b.moved_since(seen).await,
        None => std::future::pending().await,
    }
}

/// One reading: [`observe`], then [`crate::judge::alarms::judge`], at
/// `at_least`.
pub async fn run_alarms(
    session: &Session,
    watch: Option<&crate::WatchSession>,
    namespace: &str,
    scope: AlarmScope,
    spec: AlarmSpec,
    at_least: zenkey_model::alarms::Severity,
    listening: impl FnOnce() + Send,
) -> crate::report::AlarmsReport {
    let obs = observe(session, watch, namespace, scope, spec, listening).await;
    crate::judge::alarms::judge(&obs, at_least)
}

/// The one-shot reading of the module doc: the feed opened (listening when
/// `spec.window` is set, its owners' instance tokens on `watch`, #830),
/// drained over the window and the watch after it ([`BookSpec::tail`]),
/// its owners watched throughout. With a window, `listening` runs once the feed
/// is open, and the window counts from then; with none, or a feed that
/// could not be opened, it never runs.
pub async fn observe(
    session: &Session,
    watch: Option<&crate::WatchSession>,
    namespace: &str,
    scope: AlarmScope,
    spec: AlarmSpec,
    listening: impl FnOnce() + Send,
) -> AlarmObservation {
    let selector = scope.selector().to_owned();
    let windowed = spec.window.is_some();
    let opened = AlarmFeed::open(session, watch, scope, spec.clone(), windowed).await;
    let mut feed = match opened {
        Ok((feed, _)) => feed,
        Err(e) => {
            return AlarmObservation {
                namespace: namespace.to_owned(),
                spec,
                selector,
                book: Err(crate::one_line(&e)),
                log: ReadLog::default(),
                asked: Vec::new(),
                listened: None,
                at: Instant::now(),
                wall: SystemTime::now(),
            };
        }
    };
    let mut listened = None;
    if let Some(w) = spec.window {
        listening();
        let end = Instant::now() + w + spec.book().tail();
        let deadline = tokio::time::Instant::from_std(end);
        let mut reread_at = None;
        loop {
            tokio::select! {
                () = tokio::time::sleep_until(deadline) => break,
                d = feed.next() => if d.is_none() { break },
            }
            // `freshness.v2` §2.5 (#978's F4): two heartbeats in a row out
            // of step with a view are a re-read, the refresh's GET, whose
            // answer replaces the view. A live reader refreshes on its own
            // tick, so only this one-shot window asks it here.
            let beats = feed.book().heartbeats_read();
            if feed.book().reread_due() && reread_at != Some(beats) {
                reread_at = Some(beats);
                feed.refresh().await;
            }
        }
        listened = feed.book().declared().map(|d| d.elapsed());
        feed.sweep();
    }
    AlarmObservation {
        namespace: namespace.to_owned(),
        spec,
        selector,
        asked: feed.asked(),
        log: feed.log().clone(),
        book: Ok(feed.book().clone()),
        listened,
        at: Instant::now(),
        wall: SystemTime::now(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A session cut off from every router and peer makes no read (#800,
    /// AD): its presence read and its GET would be answered at once,
    /// complete and empty, so the refresh records why each was not made —
    /// no owner reads absent, and nothing heals a loss.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_session_cut_off_makes_no_read() {
        let mut c = zenoh::Config::default();
        c.insert_json5("mode", "\"peer\"").unwrap();
        c.insert_json5("scouting/multicast/enabled", "false")
            .unwrap();
        c.insert_json5("scouting/gossip/enabled", "false").unwrap();
        c.insert_json5("listen/endpoints", "[]").unwrap();
        let alone = zenoh::open(c).await.expect("a peer of nobody");
        assert!(crate::bus::presence::cut_off(&alone).await.is_some());
        let (feed, out) = AlarmFeed::open(
            &alone,
            None,
            AlarmScope::all(),
            AlarmSpec::new(Duration::from_millis(200)),
            false,
        )
        .await
        .expect("the reader opens");
        assert!(out.is_empty());
        let log = feed.log();
        assert!(
            matches!(&log.presence, Some(Err(why)) if why.contains("no router and no peer")),
            "{:?}",
            log.presence
        );
        assert!(matches!(&log.seed, Some(Err(_))), "{:?}", log.seed);
        assert_eq!(feed.book().seed_complete(), None, "no GET was folded");
        alone.close().await.unwrap();
    }
}
