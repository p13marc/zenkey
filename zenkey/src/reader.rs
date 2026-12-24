//! What the profiles' readers share (#1270): the services a reader names,
//! what it holds of the deployment, and its three reads.
//!
//! A profile's reader ([`crate::alarms::v2::Reader`],
//! [`crate::health::v2::Reader`]) reads owners it is not compiled against:
//! each one's words are a table of whichever contract its descriptor names
//! (core §3.3). So it reads, in order:
//! 1. each owner's instance tokens and descriptors (core §8.1), but not
//!    across a face, where neither crosses and the deployment's word stands
//!    for them (core §8.5, R7);
//! 2. the owners' state, one collection read a provider ([`collect`]);
//! 3. the revisions the descriptors name that it does not hold, by
//!    fingerprint (core §8.4), each once: a bundle never changes.
//!
//! A compact descriptor is read through the revisions it names (core §3.3,
//! "Reading"), so step 1 retrieves those it lacks as step 3 does, and
//! keeps them alike (#1322).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use zenkey_model::canonical::Fingerprint;
use zenkey_model::catalog::Catalog;
use zenkey_model::contract::Contract;
use zenkey_model::descriptor::Descriptor;
use zenkey_model::freshness::{
    ClockTrust, Entry, Horizon, Judged, Observation, Reason, StampAge, Verdict,
};
use zenkey_model::grammar::{Addr, IfaceId, InstanceId, ZkKey, parse};
use zenkey_model::link::FarSide;
use zenkey_model::wire::Run;
use zenoh::query::{ConsolidationMode, QueryTarget, Reply};
use zenoh::sample::Sample;

use crate::consumer::Provider;
use crate::error::{Result, zenoh};
use crate::presence::Found;

/// A revision, as a descriptor names one.
pub type Named = (IfaceId, Fingerprint);

/// How many descriptors, or bundles, are asked for at once.
const CONCURRENCY: usize = 64;

/// One collection read as it came (core §4.2, S4).
#[derive(Debug, Clone)]
pub struct Collected {
    /// When it was asked, on this host's monotonic clock.
    pub asked_at: Instant,
    /// It ran to its final reply with no error reply: a GET that reached its
    /// timeout ends with one (core Appendix B). What an incomplete read does
    /// not show may be there.
    pub complete: bool,
    /// Every reply, in the order they arrived: a snapshot's page is one.
    pub samples: Vec<Sample>,
}

impl Collected {
    /// Each reply's key and payload, as a profile's `Seed` or `Reading`
    /// takes them. A `reply_del` has no page and is left out.
    #[must_use]
    pub fn pages(&self) -> Vec<(String, Vec<u8>)> {
        self.samples
            .iter()
            .filter(|s| s.kind() == zenoh::sample::SampleKind::Put)
            .map(|s| {
                (
                    s.key_expr().as_str().to_owned(),
                    s.payload().to_bytes().into_owned(),
                )
            })
            .collect()
    }
}

/// One collection read of `selector` (core §4.2, S4): target `All` and
/// consolidation `None`, so every page of every owner's snapshot arrives,
/// each kept as it came. A caller across a face gives a `timeout` of at
/// least the face's ([`FarSide::at_least`]).
///
/// # Errors
/// A GET zenoh refused to make.
pub async fn collect(
    session: &zenoh::Session,
    selector: &str,
    timeout: Duration,
) -> Result<Collected> {
    let asked_at = Instant::now();
    let replies = session
        .get(selector)
        .target(QueryTarget::All)
        .consolidation(ConsolidationMode::None)
        .timeout(timeout)
        .with(flume::unbounded::<Reply>())
        .await
        .map_err(zenoh)?;
    let mut replies = crate::wait::Waited::new(replies, timeout);
    let (mut complete, mut samples) = (true, Vec::new());
    while let Some(reply) = replies.next().await {
        match reply.into_result() {
            Ok(sample) => samples.push(sample),
            Err(_) => complete = false,
        }
    }
    Ok(Collected {
        asked_at,
        complete: complete && !replies.cut(),
        samples,
    })
}

/// One owner's presence, as one read showed it.
#[derive(Debug, Clone)]
pub(crate) enum Seen {
    /// Its instance tokens were seen: the descriptors read, and whether one
    /// was not.
    Present {
        descriptors: Vec<Descriptor>,
        unread: bool,
    },
    /// A complete read held no token of it.
    Absent,
    /// No token of it in a read possibly incomplete.
    Incomplete,
    /// Across a face: not asked.
    AcrossFace,
}

impl Seen {
    /// The descriptors read of it.
    pub(crate) fn descriptors(&self) -> &[Descriptor] {
        match self {
            Seen::Present { descriptors, .. } => descriptors,
            _ => &[],
        }
    }

    /// The interfaces its descriptors list.
    pub(crate) fn lists(&self) -> impl Iterator<Item = &str> {
        self.descriptors()
            .iter()
            .flat_map(|d| d.interfaces.iter().map(|e| e.iface.as_str()))
    }

    /// The runs its descriptors state (core §3.3), empty where none does.
    pub(crate) fn runs(&self) -> Vec<Run> {
        self.descriptors()
            .iter()
            .filter_map(Descriptor::stated_run)
            .collect()
    }

    /// Every revision its descriptors name, each once.
    pub(crate) fn named(&self) -> BTreeSet<Named> {
        self.descriptors()
            .iter()
            .flat_map(|d| d.interfaces.iter())
            .filter_map(|e| Some((e.iface.parse().ok()?, Fingerprint::parse(&e.contract).ok()?)))
            .collect()
    }
}

/// What a snapshot held of one member (core §7.5).
#[derive(Debug, Clone, Copy)]
pub(crate) enum Kept {
    /// A live entry, and when its owner last vouched for it.
    Live(Option<zenkey_model::collection::Time>),
    Tombstone,
    /// Neither, or no snapshot was read.
    Nothing,
}

/// Whether an owner's clock and this host's are trusted to agree
/// (`freshness.v2` §2.6, ground 1): on the deployment's word, given to the
/// reader or stated by the face.
pub(crate) fn trust(synced: bool, far: Option<&FarSide>) -> ClockTrust {
    if synced || far.is_some_and(|f| f.clocks_agree) {
        ClockTrust::Trusted {
            delta: crate::state::HLC_DELTA,
        }
    } else {
        ClockTrust::Untrusted
    }
}

/// `freshness.v2` §2.6 over what one snapshot, `complete` or not, held of a
/// member, its owner's times counted from `epoch`.
pub(crate) fn judge(
    horizon: &Horizon,
    complete: bool,
    kept: Kept,
    epoch: i64,
    trust: ClockTrust,
    now: SystemTime,
) -> Judged {
    let entry = match kept {
        Kept::Live(at) => Entry::Live {
            stamp_age: at
                .and_then(|t| u64::try_from(t.unix_ms(epoch)?).ok())
                .map(|ms| {
                    StampAge::between(SystemTime::UNIX_EPOCH + Duration::from_millis(ms), now)
                }),
        },
        Kept::Tombstone => Entry::Tombstone,
        Kept::Nothing => Entry::Omitted,
    };
    zenkey_model::freshness::judge_all(horizon, &[Observation::of_entry(complete, entry, trust)])
}

/// What one owner answered a collection read with.
pub(crate) struct Answered {
    /// The read that asked it ran to its final reply.
    pub(crate) complete: bool,
    pub(crate) pages: Vec<(String, Vec<u8>)>,
}

impl Answered {
    /// Its pages, as a model's reading takes them.
    pub(crate) fn pages(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.pages.iter().map(|(k, p)| (k.as_str(), p.as_slice()))
    }
}

/// The services one presence read showed.
pub(crate) struct Owners {
    pub(crate) by: BTreeMap<Addr, Seen>,
    /// What the read says of a service it did not show.
    pub(crate) unseen: Seen,
}

impl Owners {
    pub(crate) fn seen(&self, addr: &Addr) -> &Seen {
        self.by.get(addr).unwrap_or(&self.unseen)
    }
}

/// The services a reader names and what it holds of the deployment.
#[derive(Clone)]
pub(crate) struct Scope {
    pub(crate) session: zenoh::Session,
    providers: Vec<Provider>,
    timeout: Duration,
    far: Option<FarSide>,
    synced: bool,
    epoch: i64,
    catalogs: Arc<Vec<Catalog>>,
    contracts: Vec<Arc<Contract>>,
    /// The revisions retrieved, kept: a fingerprint names one bundle.
    retrieved: Arc<Mutex<BTreeMap<Named, Arc<Contract>>>>,
}

impl Scope {
    pub(crate) fn new(session: &zenoh::Session, providers: &[&str]) -> Result<Self> {
        Ok(Self {
            session: session.clone(),
            providers: providers
                .iter()
                .map(|p| Provider::parse(p))
                .collect::<Result<_>>()?,
            timeout: crate::client::DEFAULT_TIMEOUT,
            far: None,
            synced: false,
            epoch: zenkey_model::catalog::EPOCH_WITHOUT_CATALOG,
            catalogs: Arc::default(),
            contracts: Vec::new(),
            retrieved: Arc::default(),
        })
    }

    pub(crate) fn across(&mut self, far: &FarSide) {
        self.far = Some(far.clone());
    }

    pub(crate) fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
    }

    pub(crate) fn set_clocks_synced(&mut self) {
        self.synced = true;
    }

    pub(crate) fn set_epoch(&mut self, epoch: i64) {
        self.epoch = epoch;
    }

    pub(crate) fn set_catalog(&mut self, catalog: &Catalog) {
        self.epoch = catalog.epoch();
        self.catalogs = Arc::new(vec![catalog.clone()]);
    }

    pub(crate) fn set_contracts(&mut self, contracts: impl IntoIterator<Item = Arc<Contract>>) {
        self.contracts = contracts.into_iter().collect();
    }

    pub(crate) fn epoch(&self) -> i64 {
        self.epoch
    }

    pub(crate) fn contracts(&self) -> &[Arc<Contract>] {
        &self.contracts
    }

    pub(crate) fn is_across(&self) -> bool {
        self.far.is_some()
    }

    /// How long each read waits: at least the face's reply timeout across
    /// one (core §8.1).
    fn wait(&self) -> Duration {
        self.far
            .as_ref()
            .map_or(self.timeout, |f| f.at_least(self.timeout))
    }

    fn trust(&self) -> ClockTrust {
        trust(self.synced, self.far.as_ref())
    }

    /// How fresh a member is at `horizon`, from what one snapshot held of it
    /// (`freshness.v2` §2.6). With no horizon in hand it is unobservable,
    /// `not_a_horizon` (`freshness.v1` §2.1).
    pub(crate) fn freshness(
        &self,
        horizon: Option<&Horizon>,
        complete: bool,
        kept: Kept,
        now: SystemTime,
    ) -> Judged {
        horizon.map_or(
            Judged {
                verdict: Verdict::Unobservable,
                reason: Reason::NotAHorizon,
            },
            |h| judge(h, complete, kept, self.epoch, self.trust(), now),
        )
    }

    /// Who among the services named is there (core §8.1), each with the
    /// descriptors read. Every service named exactly is in it; one a
    /// wildcard selects is where its token was seen. Across a face nothing
    /// is asked, and the services named exactly alone are in it.
    ///
    /// A compact descriptor is read through the revisions it names (core
    /// §3.3, "Reading"). Those of every reply are had together
    /// ([`Scope::revisions`]) before any is read, so a revision several
    /// instances name is retrieved once, and is kept for the reads after
    /// (#1322). Each reply is read with the revisions it names, no other,
    /// and in a task of its own, as it is asked for: a reply's bytes are
    /// another program's, and a reply whose task panicked is not read.
    pub(crate) async fn owners(&self) -> Result<Owners> {
        let exact = self.providers.iter().filter_map(Provider::address);
        if self.is_across() {
            return Ok(Owners {
                by: exact.map(|a| (a, Seen::AcrossFace)).collect(),
                unseen: Seen::AcrossFace,
            });
        }
        let (mut complete, mut instances) = (true, BTreeSet::new());
        for p in &self.providers {
            let (sys, svc) = p.chunks();
            let read = crate::presence::liveliness_read(
                &self.session,
                &format!("zk2/{sys}/{svc}/@zk/instance/*"),
                self.wait(),
            )
            .await?;
            complete &= read.complete;
            instances.extend(read.keys.iter().filter_map(|k| match parse(k) {
                Ok(ZkKey::Instance { addr, instance }) => Some((addr, instance)),
                _ => None,
            }));
        }
        let unseen = if complete {
            Seen::Absent
        } else {
            Seen::Incomplete
        };
        let mut out: BTreeMap<Addr, Seen> = exact.map(|a| (a, unseen.clone())).collect();
        let (session, wait) = (self.session.clone(), self.wait());
        let catalogs = Arc::clone(&self.catalogs);
        let replies = each(instances, move |(addr, instance): (Addr, InstanceId)| {
            let (session, catalogs) = (session.clone(), Arc::clone(&catalogs));
            async move {
                let reply = crate::presence::descriptor_reply(&session, &addr, &instance, wait);
                let served = reply.await.ok()??;
                let names = served.names(&catalogs);
                Some((served, names))
            }
        })
        .await;
        let named: BTreeSet<Named> = replies
            .iter()
            .filter_map(|(_, reply)| reply.as_ref()?.as_ref())
            .flat_map(|(_, names)| names.iter().cloned())
            .collect();
        // The JSON form names none: there is nothing to have.
        let revisions = if named.is_empty() {
            BTreeMap::new()
        } else {
            self.revisions(named).await
        };
        let (catalogs, revisions) = (Arc::clone(&self.catalogs), Arc::new(revisions));
        let read = each(replies, move |((addr, instance), reply)| {
            let (catalogs, revisions) = (Arc::clone(&catalogs), Arc::clone(&revisions));
            async move {
                let (served, names) = reply.flatten()?;
                let held: Vec<&Contract> = names
                    .iter()
                    .filter_map(|n| revisions.get(n))
                    .map(|c| &**c)
                    .collect();
                Some(served.read(&addr, &instance, &catalogs, &held))
            }
        })
        .await;
        for (((addr, _), _), found) in read {
            let seen = out.entry(addr).or_insert(Seen::Absent);
            if !matches!(seen, Seen::Present { .. }) {
                *seen = Seen::Present {
                    descriptors: Vec::new(),
                    unread: false,
                };
            }
            let Seen::Present {
                descriptors,
                unread,
            } = seen
            else {
                continue;
            };
            match found.flatten() {
                Some(Found::Descriptor(d, _)) => descriptors.push(*d),
                _ => *unread = true,
            }
        }
        Ok(Owners { by: out, unseen })
    }

    /// One collection read of each provider's `<iface>/state/**`, all at
    /// once: the pages by the owner that answered them, and by each owner
    /// of `named` that answered none, each with whether the read that asks
    /// it ran to its final reply. Two bindings that name one owner are two
    /// reads of it, and the first that drew a page is taken: the pages of
    /// two reads are never one snapshot.
    pub(crate) async fn state(
        &self,
        iface: &str,
        named: impl IntoIterator<Item = Addr>,
    ) -> Result<BTreeMap<Addr, Answered>> {
        let (session, wait, owned) = (self.session.clone(), self.wait(), iface.to_owned());
        let read = each(self.providers.clone(), move |p: Provider| {
            let (sys, svc) = p.chunks();
            let selector = format!("zk2/{sys}/{svc}/{owned}/state/**");
            let session = session.clone();
            async move { collect(&session, &selector, wait).await }
        })
        .await;
        let mut reads = Vec::new();
        for (p, c) in read {
            let Some(c) = c.transpose()? else {
                reads.push((p, false, BTreeMap::new()));
                continue;
            };
            let mut by: BTreeMap<Addr, Vec<(String, Vec<u8>)>> = BTreeMap::new();
            for (key, payload) in c.pages() {
                if let Some(a) = owner_of(&key, iface) {
                    by.entry(a).or_default().push((key, payload));
                }
            }
            reads.push((p, c.complete, by));
        }
        let mut out: BTreeMap<Addr, Answered> = BTreeMap::new();
        for a in named {
            let complete = (reads.iter()).any(|(p, complete, _)| *complete && p.matches(&a));
            let pages = Vec::new();
            out.insert(a, Answered { complete, pages });
        }
        for (_, complete, by) in reads {
            for (a, pages) in by {
                let had = out.get(&a).is_some_and(|h| !h.pages.is_empty());
                if !had {
                    out.insert(a, Answered { complete, pages });
                }
            }
        }
        Ok(out)
    }

    /// The revisions `wanted` this reader holds, embeds or can retrieve
    /// (core §8.4). One that cannot be had is not in it.
    pub(crate) async fn revisions(
        &self,
        wanted: impl IntoIterator<Item = Named>,
    ) -> BTreeMap<Named, Arc<Contract>> {
        let held: BTreeMap<Named, &Arc<Contract>> = self
            .contracts
            .iter()
            .map(|c| ((c.iface.clone(), Fingerprint::of(c)), c))
            .collect();
        let (mut out, mut lacked) = (BTreeMap::new(), BTreeSet::new());
        {
            let retrieved = self.retrieved.lock().expect("not poisoned");
            for n in wanted {
                let had = held
                    .get(&n)
                    .map(|c| Arc::clone(c))
                    .or_else(|| crate::standard::contract(&n.0, &n.1))
                    .or_else(|| retrieved.get(&n).cloned());
                match had {
                    Some(c) => {
                        out.insert(n, c);
                    }
                    None => {
                        lacked.insert(n);
                    }
                }
            }
        }
        let (session, wait) = (self.session.clone(), self.wait());
        let got = each(lacked, move |n: Named| {
            let session = session.clone();
            async move {
                crate::retrieval::revisions(&session, std::slice::from_ref(&n), &[], wait)
                    .await
                    .pop()
            }
        })
        .await;
        let mut retrieved = self.retrieved.lock().expect("not poisoned");
        for (n, c) in got {
            if let Some(c) = c.flatten() {
                retrieved.insert(n.clone(), Arc::clone(&c));
                out.insert(n, c);
            }
        }
        out
    }
}

/// `ask` of each of `items`, at most [`CONCURRENCY`] at once, each with its
/// answer as it comes. One whose task panicked has `None`: the reading says
/// that it was not read, never that nothing was there.
async fn each<I, F, T>(
    items: impl IntoIterator<Item = I>,
    ask: impl Fn(I) -> F,
) -> Vec<(I, Option<T>)>
where
    I: Clone,
    F: Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    let (mut items, mut tasks) = (items.into_iter(), tokio::task::JoinSet::new());
    let (mut asked, mut out) = (HashMap::new(), Vec::new());
    loop {
        while tasks.len() < CONCURRENCY {
            let Some(item) = items.next() else { break };
            asked.insert(tasks.spawn(ask(item.clone())).id(), item);
        }
        let (id, answer) = match tasks.join_next_with_id().await {
            None => return out,
            Some(Ok((id, t))) => (id, Some(t)),
            Some(Err(e)) => {
                tracing::error!("a reader's task failed: {e}");
                (e.id(), None)
            }
        };
        if let Some(item) = asked.remove(&id) {
            out.push((item, answer));
        }
    }
}

/// The owner a reply of a collection read of `iface` is under.
pub(crate) fn owner_of(key: &str, iface: &str) -> Option<Addr> {
    let mut c = key.split('/');
    let (grammar, system, service, i) = (c.next()?, c.next()?, c.next()?, c.next()?);
    (grammar == zenkey_model::grammar::GRAMMAR && i == iface)
        .then(|| Addr::new(system, service).ok())?
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is asked past the bound is asked all the same, and one whose
    /// task panicked is told apart: asked, and not read.
    #[tokio::test]
    async fn each_is_answered_and_a_task_that_panicked_is_not_read() {
        let n = CONCURRENCY + 8;
        let mut out = each(0..n, |i| async move {
            assert_ne!(i, 3, "on purpose");
            i * 2
        })
        .await;
        out.sort_unstable();
        let want: Vec<_> = (0..n).map(|i| (i, (i != 3).then_some(i * 2))).collect();
        assert_eq!(out, want);
    }
}
