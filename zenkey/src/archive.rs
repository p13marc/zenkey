//! Last-known state (spec §4.4, S5): a minimal `archive.v1`, and the
//! consumer's explicit read of it.
//!
//! - **It records** owners' mutations under its own address, each with its
//!   stamp and type identity (§7.1), and keeps tombstones for its window.
//! - **Its key** is the archived key without its leading `zk2`, each chunk
//!   slugged as a rest parameter, under its own `@state` token.
//! - **It answers GETs only,** with an attachment in one of two forms
//!   (core §4.4; #980 C3): JSON, `{"iface", "contract", "type",
//!   "confirmed"}`, or under a catalog ([`Archive::start_under`]) the
//!   compact form, 3 bytes ([`zenkey_model::attachment`]). A reader reads
//!   both: [`last_known`] reads `confirmed` from either, and
//!   [`last_known_through`] a compact one's identity through the catalog
//!   the archive's descriptor names.
//! - **It refuses a put older than what it holds**, a delete included: the
//!   storage manager of zenoh 1.10.1 does not, and resurrects keys. A
//!   mutation under a zk2c envelope (core §7.5) is ordered by its run and
//!   seq ([`crate::inband`]), so an outdated one is refused only within a
//!   run: nothing orders two runs, nor a run beside a Zenoh timestamp
//!   (`zenkey_model::seed::versus`). It records the owner's bytes as they
//!   arrived, envelope and all, and answers with them; a delete's in-band
//!   stamp rides its `reply_del` as the attachment it arrived with.
//! - **Alignment:** when an owner becomes reachable, it re-reads the owner's
//!   recorded collection, by a collection read where it records one whole
//!   and a member read otherwise, so that the owner answers by snapshot
//!   (#977's E3); while the owner is absent, it re-reads an archive on the
//!   owner's side, which answers per key. It drops a key only on positive
//!   evidence: a `reply_del` of a per-key resource or from a peer, a
//!   snapshot's tombstone, or its absence from the owner's complete
//!   snapshot (core §4.2's omission rule, whose guard keeps a value heard
//!   after the read was asked, and is judged on what is held as the key
//!   drops); a key the source neither reports nor
//!   tombstones is kept, `confirmed: false`. An owner's `reply_del` on a
//!   member of a collection it answers by snapshot is no answer, and is not
//!   aligned from (#977's E4). It
//!   hears an owner become reachable on a watch session of its own
//!   ([`ArchiveConfig::watch`]), since it reads presence on its own session,
//!   which holds no liveliness subscriber (core §8.1, 0.37; #830); with
//!   none, it reads presence on a period ([`PRESENCE_POLL`]).
//!
//! `archive.v1` is a profile (#613); this is what the core requires of it,
//! and the contract below is its minimal form until the profile is written.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use zenkey_model::bundle::Bundle;
use zenkey_model::contract::{Contract, load_str};
use zenkey_model::decode::type_of;
use zenkey_model::grammar::{Addr, IfaceId, ZkKey, parse};
use zenkey_model::seed::{Mark, Versus, versus};
use zenkey_model::slug::{chunk_slug, chunk_unslug};
use zenkey_model::template::Bindings;
use zenoh::Wait;
use zenoh::bytes::Encoding;
use zenoh::key_expr::OwnedKeyExpr;
use zenoh::query::{ConsolidationMode, QueryTarget, Reply};
use zenoh::sample::{Sample, SampleKind};
use zenoh::time::Timestamp;

use crate::config::ServiceConfig;
use crate::error::{Error, Result, zenoh};
use crate::implementation::Implementation;
use crate::service::{Service, ServiceBuilder};
use crate::state::DEFAULT_WINDOW;

/// `archive.v1`'s minimal contract, until `archive.v1` is specified (#613).
/// Its population is the sum of what it records, which no contract can fix
/// in advance (§4.4), yet E013 wants a `cardinality` on a templated
/// resource: `"unbounded"`, the no-ceiling value 4294967295 (2^32−1) by its
/// name (spec §2.2, 0.57), never a bound a tool may budget against. It
/// fingerprints as the number did (0.6 to 0.56).
pub const CONTRACT: &str = r#"[interface]
name = "archive"
major = 1
minor = 0
summary = "Last-known state, recorded from owners (spec §4.4); minimal until #613"

[resources."{origin...}"]
kind = "state"
explicit = true
type = { raw = "application/octet-stream" }
params = { origin = "path" }
cardinality = "unbounded"
"#;

/// `archive.v1`'s contract.
#[must_use]
pub fn contract() -> Contract {
    let l = load_str(CONTRACT, Path::new("."), None);
    l.contract.expect("archive.v1's contract loads")
}

pub(crate) fn iface() -> IfaceId {
    "archive.v1".parse().expect("an interface id")
}

/// What an archive records: one owner's state under `selector`, typed by
/// the owner's contract.
#[derive(Debug, Clone)]
pub struct Recorded {
    pub owner: Addr,
    /// A key expression over the owner's state keys, such as
    /// `zk2/ground/fleet-mgr/mission_plan.v1/state/plans/*`.
    pub selector: String,
    pub implementation: Implementation,
}

/// An archive's configuration.
#[derive(Debug, Clone)]
pub struct ArchiveConfig {
    /// The archive's own address and deployment settings; its tombstone
    /// window is at least the owners' (S3).
    pub service: ServiceConfig,
    pub records: Vec<Recorded>,
    /// Archives on the owners' side, read while an owner is absent.
    pub peers: Vec<Addr>,
    /// An unconfirmed key may be dropped after this long; `None` keeps it.
    pub unconfirmed_horizon: Option<Duration>,
    /// A **watch session** of its own (#830, core §8.1, 0.37): where the
    /// archive holds the liveliness subscriber that tells it an owner, or
    /// an archive on an owner's side, appeared — an outage's end included,
    /// however short. The archive's own session reads their presence when
    /// it aligns, so it holds no liveliness subscriber. `None`: it reads
    /// their presence every [`PRESENCE_POLL`] instead, and aligns when one
    /// appears that the last read did not show, which misses an outage
    /// shorter than the period whose owner comes back as it was.
    pub watch: Option<zenoh::Session>,
}

#[derive(Debug, Clone)]
struct Rec {
    value: Option<(Vec<u8>, Encoding)>,
    stamp: Stamped,
    confirmed: bool,
    identity: Value,
    /// The compact attachment's index and resource, where the archive
    /// writes under a catalog that lists the value's revision (core §4.4).
    compact: Option<zenkey_model::attachment::Compact>,
    at: Instant,
    /// When it last heard this mutation, by either path, a mutation heard
    /// again included: whether it came after an alignment's GET was asked,
    /// for the omission rule's guard (core §4.2; #977's E3).
    heard: Instant,
}

/// A mutation's stamps as recorded: its Zenoh timestamp, its in-band stamp
/// when it carried an envelope (core §7.5), and at least one of them.
#[derive(Debug, Clone, Copy)]
struct Stamped {
    ts: Option<Timestamp>,
    inband: Option<zenkey_model::wire::Stamp>,
}

impl Stamped {
    /// A received mutation's stamps, `None` when it carried neither.
    fn of(s: &Sample) -> Option<Stamped> {
        let stamped = Stamped {
            ts: s.timestamp().copied(),
            inband: crate::inband::stamp(s),
        };
        (stamped.ts.is_some() || stamped.inband.is_some()).then_some(stamped)
    }

    fn mark(self) -> Mark {
        Mark::of(self.inband, self.ts.as_ref().map(crate::inband::stamp_of))
            .expect("a recorded mutation carries a stamp")
    }
}

struct Source {
    rec: Recorded,
    bundle: Bundle,
    selector: OwnedKeyExpr,
}

struct Inner {
    session: zenoh::Session,
    me: Addr,
    sources: Vec<Source>,
    peers: Vec<Addr>,
    store: Mutex<HashMap<String, Rec>>,
    window: Duration,
    horizon: Option<Duration>,
    refuse: AtomicU32,
    /// What an owner's descriptor is read through when it aligns, a
    /// compact one included (core §3.3): the catalogs it was given
    /// ([`Archive::start_through`]) and the revisions it records, each
    /// other one named retrieved.
    held: crate::presence::Held,
    /// The catalog it writes under ([`Archive::start_under`]): its
    /// replies' attachments are compact where it lists the value's
    /// revision (core §4.4).
    under: Option<zenkey_model::catalog::Catalog>,
}

/// Where an alignment read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlignedFrom {
    Owner(Addr),
    Peer(Addr),
    /// Neither answered: nothing confirmed, nothing dropped.
    Nothing,
}

/// What one alignment did, per recorded selector.
#[derive(Debug, Clone)]
pub struct Alignment {
    pub from: Vec<AlignedFrom>,
    pub confirmed: usize,
    pub dropped: usize,
    pub unconfirmed: usize,
}

/// A running archive.
pub struct Archive {
    inner: Arc<Inner>,
    service: Service,
    _subs: Vec<zenoh::pubsub::Subscriber<()>>,
    /// How it learns an owner appeared: a subscriber on its watch session,
    /// or a presence read every [`PRESENCE_POLL`], aborted with the archive.
    watch: Watch,
    _q: zenoh::query::Queryable<()>,
}

/// How an archive learns that an owner, or a peer, appeared (#830).
enum Watch {
    /// Liveliness subscribers on the archive's watch session, and the
    /// session itself, both held for the archive's life (#1101): zenoh
    /// closes a session when its last handle drops, and a subscriber holds
    /// none, so a caller that handed in its only handle would otherwise see
    /// every subscriber silent from the moment `start` returned.
    Subscribed {
        _session: zenoh::Session,
        _subscribers: Vec<zenoh::pubsub::Subscriber<()>>,
    },
    /// A presence read every [`PRESENCE_POLL`].
    Polled(tokio::task::JoinHandle<()>),
}

impl Drop for Archive {
    fn drop(&mut self) {
        if let Watch::Polled(task) = &self.watch {
            task.abort();
        }
    }
}

/// How often an archive reads the instance tokens of its owners and of the
/// archives on their side, to align when one appears (§4.4). A read, never
/// a liveliness subscriber: its session reads presence, and a session that
/// does holds none (core §8.1, 0.37; #830).
pub const PRESENCE_POLL: Duration = Duration::from_millis(500);

/// An archive key for `origin` (§4.4): `origin` without `zk2`, each chunk
/// slugged, under `<archive>`'s `@state`. Wildcard chunks stay wildcards.
#[must_use]
pub fn archive_key(archive: &Addr, origin: &str) -> String {
    let tail: Vec<String> = origin
        .split('/')
        .skip(1)
        .map(|c| {
            if c == "*" || c == "**" {
                c.to_owned()
            } else {
                chunk_slug(c)
            }
        })
        .collect();
    format!(
        "zk2/{}/{}/archive.v1/@state/{}",
        archive.system,
        archive.service,
        tail.join("/")
    )
}

fn origin_of(archive_key: &str) -> Option<String> {
    let (_, tail) = archive_key.split_once("/archive.v1/@state/")?;
    let chunks: Option<Vec<String>> = tail.split('/').map(chunk_unslug).collect();
    Some(format!("zk2/{}", chunks?.join("/")))
}

/// The origin a peer archive's reply stands for, if `selector` selects it.
/// A wildcard of the selector's archive form also matches a slugged
/// verbatim chunk (`x-_x40state` is plain), which the selector itself never
/// does (§1.3): the decoded origin is checked against the selector (§4.4).
fn peer_origin(selector: &OwnedKeyExpr, reply_key: &str) -> Option<String> {
    let origin = origin_of(reply_key)?;
    let ke = OwnedKeyExpr::try_from(origin.clone()).ok()?;
    selector.intersects(&ke).then_some(origin)
}

impl Inner {
    /// A recorded value's type identity, as the JSON form states it, and
    /// its compact attachment where the archive writes one (core §4.4): its
    /// catalog lists the revision, and the resource is among its first 128.
    fn identity(&self, origin: &str) -> Option<(Value, Option<zenkey_model::attachment::Compact>)> {
        let ZkKey::Data { kind, resource, .. } = parse(origin).ok()? else {
            return None;
        };
        let refs: Vec<&str> = resource.iter().map(String::as_str).collect();
        self.sources.iter().find_map(|s| {
            let c = s.rec.implementation.contract();
            let r = c.resources.iter().find(|r| r.token == kind && r.template.matches(&refs).is_some())?;
            let ty = type_of(&s.bundle, &kind.to_string(), r.template.as_str(), "type")?;
            let compact = self.under.as_ref().and_then(|cat| {
                let name = crate::implementation::resource_name(r);
                let bytes = zenkey_model::attachment::encode(c, &name, false, cat)?;
                zenkey_model::attachment::Compact::read(&bytes).ok()
            });
            Some((json!({"iface": c.iface.to_string(), "contract": s.rec.implementation.fingerprint().to_string(), "type": ty}), compact))
        })
    }

    /// Records a mutation if it is newer than what is held: an older put,
    /// even one arriving after a delete, is refused (§4.4). Two in-band
    /// stamps of one run compare by seq; across runs, or beside a Zenoh
    /// timestamp, nothing is older, and the mutation is recorded.
    fn record(
        &self,
        origin: &str,
        value: Option<(Vec<u8>, Encoding)>,
        stamp: Stamped,
        confirmed: bool,
    ) -> bool {
        let Some((identity, compact)) = self.identity(origin) else {
            return false;
        };
        let mut store = self.store.lock().expect("not poisoned");
        if let Some(held) = store.get_mut(origin) {
            match versus(held.stamp.mark(), stamp.mark()) {
                Versus::Older => return false,
                Versus::Same => {
                    held.confirmed |= confirmed;
                    held.heard = Instant::now();
                    return false;
                }
                Versus::Newer | Versus::Unordered => {}
            }
        }
        store.insert(
            origin.to_owned(),
            Rec {
                value,
                stamp,
                confirmed,
                identity,
                compact,
                at: Instant::now(),
                heard: Instant::now(),
            },
        );
        true
    }

    fn on_sample(&self, s: &Sample) {
        if let Some(why) = crate::inband::refusal(s) {
            tracing::warn!(key = %s.key_expr(), reason = %why.reason(), "an undecodable mutation is not recorded");
            return;
        }
        // Only a GET's reply carries a snapshot (core §7.5): one heard here
        // is no owner's answer, and no mutation.
        if crate::inband::is_snapshot(s) {
            tracing::warn!(key = %s.key_expr(), "a snapshot's page heard on a subscription is not recorded");
            return;
        }
        let Some(stamp) = Stamped::of(s) else {
            tracing::warn!(key = %s.key_expr(), "an unstamped state mutation is not recorded (S1)");
            return;
        };
        let value = match s.kind() {
            SampleKind::Put => Some((s.payload().to_bytes().into_owned(), s.encoding().clone())),
            SampleKind::Delete => None,
        };
        self.record(s.key_expr().as_str(), value, stamp, true);
    }

    fn answer(&self, q: &zenoh::query::Query) {
        let mut store = self.store.lock().expect("not poisoned");
        store.retain(|_, r| r.value.is_some() || r.at.elapsed() <= self.window);
        for (origin, r) in store.iter() {
            let Ok(ke) = OwnedKeyExpr::try_from(archive_key(&self.me, origin)) else {
                continue;
            };
            if !q.key_expr().intersects(&ke) {
                continue;
            }
            let _ = match &r.value {
                Some((bytes, enc)) => {
                    // Core §4.4: the compact form under a catalog that
                    // lists the revision, else the JSON form.
                    let att = match r.compact {
                        Some(c) => zenkey_model::attachment::Compact {
                            confirmed: r.confirmed,
                            ..c
                        }
                        .write()
                        .to_vec(),
                        None => {
                            let mut att = r.identity.clone();
                            att["confirmed"] = Value::Bool(r.confirmed);
                            serde_json::to_vec(&att).expect("JSON")
                        }
                    };
                    q.reply(ke, bytes.clone())
                        .encoding(enc.clone())
                        .timestamp(r.stamp.ts)
                        .attachment(att)
                        .wait()
                }
                // A delete's in-band stamp rides as the attachment it
                // arrived with (core §7.5).
                None => q
                    .reply_del(ke)
                    .timestamp(r.stamp.ts)
                    .attachment(
                        r.stamp
                            .inband
                            .map(|stamp| zenkey_model::wire::DeleteStamp { stamp }.write()),
                    )
                    .wait(),
            };
        }
    }

    async fn read(&self, selector: &str, timeout: Duration) -> Result<Vec<Sample>> {
        if self
            .refuse
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1))
            .is_ok()
        {
            return Ok(Vec::new());
        }
        let rx = self
            .session
            .get(selector)
            .target(QueryTarget::All)
            .consolidation(ConsolidationMode::None)
            .timeout(timeout)
            .with(flume::unbounded::<Reply>())
            .await
            .map_err(zenoh)?;
        let mut rx = crate::wait::Waited::new(rx, timeout);
        let mut out = Vec::new();
        while let Some(r) = rx.next().await {
            if let Ok(s) = r.into_result() {
                out.push(s);
            }
        }
        Ok(out)
    }

    async fn align(&self, timeout: Duration) -> Result<Alignment> {
        let mut a = Alignment {
            from: Vec::new(),
            confirmed: 0,
            dropped: 0,
            unconfirmed: 0,
        };
        for src in &self.sources {
            let owner = &src.rec.owner;
            let present = !crate::presence::liveliness_keys(
                &self.session,
                &format!("zk2/{}/{}/@zk/instance/*", owner.system, owner.service),
                timeout,
            )
            .await?
            .is_empty();
            let asked = Instant::now();
            let (from, replies) = if present {
                // §4.4: a collection it records whole by a collection read,
                // a member by a member read, so the owner answers by
                // snapshot (core §4.2; #977's E3).
                let mut got = Vec::new();
                for sel in owner_reads(src) {
                    got.extend(self.read(&sel, timeout).await?);
                }
                (AlignedFrom::Owner(owner.clone()), got)
            } else {
                let mut found = (AlignedFrom::Nothing, Vec::new());
                for peer in &self.peers {
                    let mut got = self
                        .read(&archive_key(peer, &src.rec.selector), timeout)
                        .await?;
                    got.retain(|s| peer_origin(&src.selector, s.key_expr().as_str()).is_some());
                    if !got.is_empty() {
                        found = (AlignedFrom::Peer(peer.clone()), got);
                        break;
                    }
                }
                found
            };
            let heard = match from {
                AlignedFrom::Owner(_) => snapshots_of(&replies),
                _ => Vec::new(),
            };
            let replies = entries_of(
                &self.session,
                timeout,
                replies,
                &from,
                &src.selector,
                src.rec.implementation.contract(),
                &self.held,
            )
            .await;
            let mut seen = Vec::new();
            for s in &replies {
                let key = s.key_expr().as_str();
                let (origin, confirmed) = match from {
                    AlignedFrom::Peer(_) => {
                        let Some(o) = origin_of(key) else { continue };
                        // Core §4.4: the peer's `confirmed`, in either form;
                        // a compact one's bit needs no catalog.
                        let c = s
                            .attachment()
                            .and_then(|a| {
                                zenkey_model::attachment::read(&a.to_bytes(), &o, None, &[], &[])
                                    .confirmed
                            })
                            .unwrap_or(false);
                        (o, c || s.kind() == SampleKind::Delete)
                    }
                    _ => (key.to_owned(), true),
                };
                if crate::inband::refusal(s).is_some() {
                    continue;
                }
                let Some(stamp) = Stamped::of(s) else {
                    continue;
                };
                let value = match s.kind() {
                    SampleKind::Put => {
                        Some((s.payload().to_bytes().into_owned(), s.encoding().clone()))
                    }
                    SampleKind::Delete => {
                        a.dropped += 1;
                        None
                    }
                };
                self.record(&origin, value, stamp, confirmed);
                if confirmed {
                    a.confirmed += 1;
                }
                seen.push(origin);
            }
            // The owner's complete snapshot is positive evidence (§4.4): a
            // key it omits, of its collection on its key or under it, has
            // no value, unless what is held is newer than the snapshot.
            for (h, pages) in heard.iter().filter(|(h, _)| h.complete()) {
                let contract = src.rec.implementation.contract();
                // What the snapshot omits of the keys `store` holds.
                let omitted = |store: &HashMap<String, Rec>| -> Vec<String> {
                    let held = store
                        .iter()
                        .filter(|(o, _)| {
                            OwnedKeyExpr::try_from(o.as_str())
                                .is_ok_and(|k| src.selector.intersects(&k))
                        })
                        .map(|(o, r)| zenkey_model::seed::HeldMember {
                            key: o,
                            mark: Some(r.stamp.mark()),
                            heard_after: r.heard >= asked,
                        });
                    zenkey_model::collection::omit(contract, &h.key, pages, held)
                        .into_iter()
                        .map(str::to_owned)
                        .collect()
                };
                // With nothing to drop, the owner's descriptor is not read.
                let nothing = omitted(&self.store.lock().expect("not poisoned")).is_empty();
                if nothing
                    || !crate::answer::runs_revision(
                        &self.session,
                        &h.key,
                        h.run,
                        contract,
                        &self.held,
                        timeout,
                    )
                    .await
                {
                    continue;
                }
                // Judged again as it drops (#1028): the descriptor's read
                // took time, and a mutation recorded meanwhile is newer than
                // the snapshot or was heard after the read was asked, which
                // the guard keeps (core §4.2).
                let mut store = self.store.lock().expect("not poisoned");
                for k in omitted(&store) {
                    if store.remove(&k).is_some() {
                        a.dropped += 1;
                    }
                }
            }
            // Keys the source neither reported nor tombstoned: kept,
            // unconfirmed (no positive evidence).
            let mut store = self.store.lock().expect("not poisoned");
            for (origin, r) in store.iter_mut() {
                let matches = OwnedKeyExpr::try_from(origin.clone())
                    .is_ok_and(|k| src.selector.intersects(&k));
                if matches && !seen.contains(origin) && r.value.is_some() {
                    r.confirmed = false;
                    a.unconfirmed += 1;
                }
            }
            if let Some(h) = self.horizon {
                store.retain(|_, r| r.confirmed || r.value.is_none() || r.at.elapsed() < h);
            }
            a.from.push(from);
        }
        Ok(a)
    }
}

/// The reads of an alignment from `src`'s owner (§4.4; #977's E3): the
/// collection read of each collection its selector selects whole, its
/// snapshot key followed by `/**`; the selector itself where it selects
/// none whole, a member read, concrete or wildcard.
fn owner_reads(src: &Source) -> Vec<String> {
    let c = src.rec.implementation.contract();
    let mut out: Vec<String> = c
        .resources
        .iter()
        .filter(|r| {
            matches!(
                r.token,
                zenkey_model::grammar::KindToken::State
                    | zenkey_model::grammar::KindToken::ExplicitState
            )
        })
        .filter_map(|r| crate::answer::collection_read(&src.rec.selector, &r.template))
        .collect();
    out.sort();
    out.dedup();
    if out.is_empty() {
        out.push(src.rec.selector.clone());
    }
    out
}

/// The snapshots an alignment read heard from the owner, each with the
/// pages it holds of it (core §7.5, "Complete"), in the order of its first
/// page. A page whose body is refused is none.
fn snapshots_of(
    replies: &[Sample],
) -> Vec<(
    zenkey_model::collection::Heard,
    Vec<zenkey_model::collection::Page>,
)> {
    let mut heard = Vec::new();
    let mut pages: Vec<Vec<zenkey_model::collection::Page>> = Vec::new();
    for s in replies {
        if !crate::inband::is_snapshot(s) {
            continue;
        }
        let crate::inband::Read::Snapshot {
            page: Ok(page),
            sample,
        } = crate::inband::read(s.clone())
        else {
            continue;
        };
        let key = sample.key_expr().as_str().to_owned();
        let (i, _) = zenkey_model::collection::hear(&mut heard, &key, &page);
        if i == pages.len() {
            pages.push(Vec::new());
        }
        if !pages[i].iter().any(|p| p.index == page.index) {
            pages[i].push(*page);
        }
    }
    heard.into_iter().zip(pages).collect()
}

/// An alignment read's replies as the per-key replies it records (#977's
/// E2): from the owner, a snapshot's page is its entries, each the per-key
/// reply it stands for (the bytes its mutation put, or a delete with its
/// envelope as attachment), those on keys `selector` selects; a page whose
/// body is refused is left out, undecodable. A peer archive answers per key
/// (§4.4), so a page from one is left out. From the owner, a `reply_del` on
/// a member of a collection it answers by snapshot is no owner's answer,
/// and is left out too, undecodable (core §4.2); whether the member is per
/// key is read from the owner's revision under the deletion's run, the one
/// its descriptor names, `contract` where no descriptor reaches the
/// archive (`answer::stray_reply_del`, 0.102). A per-key resource's, one
/// whose owner's revision cannot be had, and every peer's, is a deletion.
/// Every other reply as it came.
async fn entries_of(
    session: &zenoh::Session,
    timeout: Duration,
    replies: Vec<Sample>,
    from: &AlignedFrom,
    selector: &OwnedKeyExpr,
    contract: &zenkey_model::contract::Contract,
    held: &crate::presence::Held,
) -> Vec<Sample> {
    let mut out = Vec::with_capacity(replies.len());
    let mut owners = std::collections::BTreeMap::new();
    for s in replies {
        if matches!(from, AlignedFrom::Owner(_))
            && s.kind() == SampleKind::Delete
            && let Some(stamp) = crate::inband::stamp(&s)
            && crate::answer::stray_reply_del(
                session,
                s.key_expr().as_str(),
                stamp.run,
                contract,
                held,
                timeout,
                &mut owners,
            )
            .await
        {
            let why = zenkey_model::collection::STRAY_REPLY_DEL.reason();
            tracing::warn!(key = %s.key_expr(), reason = %why, "a reply_del where the owner answers by snapshot is not aligned from");
            continue;
        }
        if !crate::inband::is_snapshot(&s) {
            out.push(s);
            continue;
        }
        let read = crate::inband::read(s);
        match (from, &read) {
            (
                AlignedFrom::Owner(_),
                crate::inband::Read::Snapshot {
                    sample,
                    page: Ok(page),
                },
            ) => {
                out.extend(
                    crate::inband::replies(sample, page)
                        .into_iter()
                        .filter(|m| selector.intersects(m.key_expr())),
                );
            }
            _ => {
                let why = read.undecodable().map(|u| u.reason()).unwrap_or_default();
                tracing::warn!(key = %read.sample().key_expr(), reason = %why, "a snapshot's page is not aligned from");
            }
        }
    }
    out
}

impl Inner {
    /// Reads the instance tokens of every address in `watched` each
    /// [`PRESENCE_POLL`], and aligns whenever one appears that the last read
    /// did not show: a new owner, a re-minted one, an archive on an owner's
    /// side. The first read aligns with what is already there. A read that
    /// could not be made (a session cut off, core §8.1) leaves what that
    /// address last showed as it was.
    async fn watch_presence(self: Arc<Self>, watched: Vec<Addr>) {
        let mut shown: BTreeMap<Addr, Vec<String>> = BTreeMap::new();
        loop {
            let mut appeared = false;
            for o in &watched {
                let selector = format!("zk2/{}/{}/@zk/instance/*", o.system, o.service);
                let Ok(keys) = crate::presence::liveliness_keys(
                    &self.session,
                    &selector,
                    Duration::from_secs(1),
                )
                .await
                else {
                    continue;
                };
                let before = shown.get(o);
                appeared |= keys.iter().any(|k| before.is_none_or(|b| !b.contains(k)));
                shown.insert(o.clone(), keys);
            }
            if appeared {
                self.align_settled().await;
            }
            tokio::time::sleep(PRESENCE_POLL).await;
        }
    }

    /// Aligns, retrying a few times while keys stay unconfirmed: a token can
    /// arrive before the route to its owner's queryable does, and an empty
    /// read confirms nothing (§4.4). Bounded: an unreachable source leaves
    /// the keys unconfirmed, which is what they are.
    async fn align_settled(&self) {
        for attempt in 0..5u32 {
            match self.align(Duration::from_secs(1)).await {
                Ok(a) if a.unconfirmed == 0 => return,
                Ok(_) => {}
                Err(e) => tracing::warn!(error = %e, "alignment failed"),
            }
            tokio::time::sleep(Duration::from_millis(200 * u64::from(attempt + 1))).await;
        }
    }
}

impl Archive {
    /// Starts an archive: records its sources, answers on its keys, and
    /// aligns whenever an owner's instance token appears (and once now):
    /// heard on [`ArchiveConfig::watch`], or read every [`PRESENCE_POLL`]
    /// without one. A watch session that is `session` itself is refused
    /// ([`Error::ReadBesideSubscriber`], #830): `align` reads presence on
    /// `session`.
    pub async fn start(session: &zenoh::Session, config: ArchiveConfig) -> Result<Self> {
        Self::start_through(session, config, Vec::new()).await
    }

    /// [`Archive::start`], an owner's compact descriptor (core §3.3) read
    /// through `catalogs`, the deployment's (§8.6), when it aligns: the
    /// revision it names under a snapshot's run decides what the snapshot
    /// omits (core §4.2). Without the catalog it names, the archive drops
    /// nothing, never a guess. It writes under none of them.
    pub async fn start_through(
        session: &zenoh::Session,
        config: ArchiveConfig,
        catalogs: Vec<zenkey_model::catalog::Catalog>,
    ) -> Result<Self> {
        Self::start_with(session, config, catalogs, None).await
    }

    /// [`Archive::start_through`] under the deployment catalog `catalog`
    /// (core §8.6; #980 C3): its descriptor names it, it reads an owner's
    /// compact descriptor through it, and each reply's attachment is the
    /// compact form where it lists the value's revision (core §4.4's
    /// SHOULD), the JSON form otherwise.
    pub async fn start_under(
        session: &zenoh::Session,
        config: ArchiveConfig,
        catalog: zenkey_model::catalog::Catalog,
    ) -> Result<Self> {
        Self::start_with(session, config, vec![catalog.clone()], Some(catalog)).await
    }

    async fn start_with(
        session: &zenoh::Session,
        config: ArchiveConfig,
        catalogs: Vec<zenkey_model::catalog::Catalog>,
        under: Option<zenkey_model::catalog::Catalog>,
    ) -> Result<Self> {
        let window = config
            .service
            .tombstone_window_s
            .map_or(DEFAULT_WINDOW, Duration::from_secs);
        // The archive's own address, resolved before anything is declared
        // (a minted one included, hostid.v1 §2.7).
        let mut b = ServiceBuilder::new(session, config.service);
        if let Some(c) = &under {
            b.catalog(c.clone())?;
        }
        let me = b.address()?.clone();
        let sources = config
            .records
            .iter()
            .map(|r| {
                let bundle = Bundle::verify(r.implementation.bundle_bytes()).map_err(|e| {
                    Error::Contract(format!("an origin's bundle does not verify: {e}"))
                })?;
                let selector = OwnedKeyExpr::try_from(r.selector.clone()).map_err(zenoh)?;
                Ok(Source {
                    rec: r.clone(),
                    bundle,
                    selector,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let held = crate::presence::Held::new(
            Arc::new(catalogs),
            sources
                .iter()
                .map(|s| Arc::new(s.rec.implementation.contract().clone()))
                .collect(),
        )
        .retrieving();
        let inner = Arc::new(Inner {
            session: session.clone(),
            me,
            sources,
            peers: config.peers.clone(),
            store: Mutex::new(HashMap::new()),
            window,
            horizon: config.unconfirmed_horizon,
            refuse: AtomicU32::new(0),
            held,
            under,
        });
        let mut subs = Vec::new();
        for src in &inner.sources {
            let i = Arc::clone(&inner);
            subs.push(
                session
                    .declare_subscriber(src.selector.clone())
                    .callback(move |s| i.on_sample(&s))
                    .await
                    .map_err(zenoh)?,
            );
        }
        // §4.4: an archive holds its interface token; `start` refuses a
        // tokenless set that names it (§8.2 step 2, 0.17).
        b.implement(Implementation::new(contract()))?;
        let i = Arc::clone(&inner);
        let q = b
            .declare_queryable(
                &iface(),
                "@state/{origin...}",
                None::<&Bindings>,
                move |q| i.answer(&q),
            )
            .await?;
        let service = b.start().await?;
        // Align whenever an owner, or an archive on an owner's side, becomes
        // reachable — once now, for those already there: with the owner
        // gone, a peer's arrival is the only signal that the link healed.
        // `align` reads its owners' presence on this session, and a session
        // that reads presence holds no liveliness subscriber (core §8.1,
        // 0.37; #830): the subscriber is on the watch session, or, with
        // none, presence is read on a period.
        let watched: Vec<Addr> = inner
            .sources
            .iter()
            .map(|s| s.rec.owner.clone())
            .chain(inner.peers.iter().cloned())
            .collect();
        let watch = match &config.watch {
            Some(w) if w.zid() == session.zid() => {
                return Err(Error::ReadBesideSubscriber {
                    selector: "the archive's owners' instance tokens".to_owned(),
                    zid: session.zid().to_string(),
                });
            }
            Some(w) => {
                let mut subs = Vec::new();
                for o in &watched {
                    let i = Arc::clone(&inner);
                    let handle = tokio::runtime::Handle::current();
                    // With history (#851): an owner already present is
                    // aligned with by its history's put, the archive's first
                    // look. No presence read seeds it and no barrier waits
                    // on it, and each owner's instance tokens are a few.
                    subs.push(
                        crate::presence::declare_subscriber(
                            w,
                            format!("zk2/{}/{}/@zk/instance/*", o.system, o.service),
                        )
                        .history(true)
                        .callback(move |s: Sample| {
                            if s.kind() == SampleKind::Put {
                                let i = Arc::clone(&i);
                                handle.spawn(async move { i.align_settled().await });
                            }
                        })
                        .await
                        .map_err(zenoh)?,
                    );
                }
                Watch::Subscribed {
                    _session: w.clone(),
                    _subscribers: subs,
                }
            }
            None => Watch::Polled(tokio::spawn(Arc::clone(&inner).watch_presence(watched))),
        };
        Ok(Self {
            inner,
            service,
            _subs: subs,
            watch,
            _q: q,
        })
    }

    /// The archive's service (its address, descriptor, tokens).
    #[must_use]
    pub fn service(&self) -> &Service {
        &self.service
    }

    /// This archive's key for an origin key.
    #[must_use]
    pub fn key(&self, origin: &str) -> String {
        archive_key(&self.inner.me, origin)
    }

    /// Aligns now (§4.4), each GET waiting at most `timeout`.
    pub async fn align(&self, timeout: Duration) -> Result<Alignment> {
        self.inner.align(timeout).await
    }

    /// Whether the archive holds `origin` as confirmed, if it holds it.
    #[must_use]
    pub fn confirmed(&self, origin: &str) -> Option<bool> {
        self.inner
            .store
            .lock()
            .expect("not poisoned")
            .get(origin)
            .map(|r| r.confirmed)
    }

    /// Makes the next `n` reads of an alignment return an empty reply set,
    /// as an access-control refusal does (automatic alignment retries, so a
    /// refusal that should outlast it needs `n` above one). For tests of the positive-evidence
    /// rule (spec scenarios state.md §5.2); a deployment never calls it.
    pub fn refuse_next_reads(&self, n: u32) {
        self.inner.refuse.store(n, Ordering::Relaxed);
    }
}

/// A key's last-known state, read from an archive (S5). Never current
/// (S6): a consumer presents it as last-known.
#[derive(Debug, Clone)]
pub struct LastKnown {
    pub origin: String,
    /// The value, or `None` for a tombstone.
    pub value: Option<Vec<u8>>,
    pub encoding: Option<Encoding>,
    /// Its Zenoh timestamp: on a resource core §4.3's table lists, the
    /// owner's; elsewhere none, or a router's.
    pub timestamp: Option<Timestamp>,
    /// Its in-band stamp, the run and seq its envelope carried (core §4.3):
    /// what orders it.
    pub inband: Option<zenkey_model::wire::Stamp>,
    /// CH's tag, when it came in an envelope: a packed record is read by it
    /// (core §7.6), as [`crate::inband::Read::tag`] says.
    pub tag: Option<zenkey_model::wire::Tag>,
    /// `{"iface", "contract", "type"}`: the value's type identity (§7.1),
    /// each member null where [`LastKnown::unresolved`] says why.
    pub identity: Value,
    /// `false` while alignment has not confirmed the key, an unreadable
    /// attachment included (§4.4).
    pub confirmed: bool,
    /// Why its type identity is not known (core §4.4): a compact
    /// attachment not read through the archive's catalog, its refusal's
    /// token first (`unknown_catalog` where no catalog was held), or an
    /// attachment that is neither form. `None` where it was read.
    pub unresolved: Option<String>,
}

impl LastKnown {
    /// What orders it among its key's values: its in-band stamp, else its
    /// Zenoh timestamp ([`crate::state::ValueOrder::accept_mark`]).
    #[must_use]
    pub fn mark(&self) -> Option<Mark> {
        Mark::of(
            self.inband,
            self.timestamp.as_ref().map(crate::inband::stamp_of),
        )
    }
}

/// Reads `origin`'s last-known state from the archive at `archive`,
/// explicitly (S5). `Ok(None)` when it answered nothing.
pub async fn last_known(
    session: &zenoh::Session,
    archive: &Addr,
    origin: &str,
    timeout: Duration,
) -> Result<Option<LastKnown>> {
    last_known_through(
        session,
        archive,
        origin,
        &crate::presence::Held::default(),
        timeout,
    )
    .await
}

/// [`last_known`], a compact attachment's identity read through what
/// `held` holds (core §4.4): the catalog the archive's descriptor names,
/// asked of the archive's instances (§3.3) once one came, among the
/// catalogs held, and the revision its index names among the revisions
/// held. Holding none, its identity is unknown, never guessed
/// ([`LastKnown::unresolved`]); its `confirmed` reads either way.
pub async fn last_known_through(
    session: &zenoh::Session,
    archive: &Addr,
    origin: &str,
    held: &crate::presence::Held,
    timeout: Duration,
) -> Result<Option<LastKnown>> {
    // Consolidation `None` (core S4; #977's E3): an archive's records are
    // per key, and two replies on the origin (one archive reached twice)
    // keep the newer, the later where nothing orders them.
    let replies = session
        .get(archive_key(archive, origin))
        .target(QueryTarget::All)
        .consolidation(ConsolidationMode::None)
        .timeout(timeout)
        .with(flume::unbounded::<Reply>())
        .await
        .map_err(zenoh)?;
    let mut kept: Option<(LastKnown, Option<Mark>)> = None;
    let mut through = Through::new(held);
    let mut rx = crate::wait::Waited::new(replies, timeout);
    while let Some(r) = rx.next().await {
        let Ok(s) = r.into_result() else { continue };
        let Some((lk, mark)) = recorded(
            origin.to_owned(),
            s,
            &mut through,
            session,
            archive,
            timeout,
        )
        .await
        else {
            continue;
        };
        if kept.as_ref().is_none_or(|(_, have)| newer(*have, mark)) {
            kept = Some((lk, mark));
        }
    }
    Ok(kept.map(|(lk, _)| lk))
}

/// Whether a reply marked `mark` replaces one marked `have` for one
/// origin: a newer stamp, or the later where nothing orders them.
fn newer(have: Option<Mark>, mark: Option<Mark>) -> bool {
    match (have, mark) {
        (Some(h), Some(m)) => matches!(versus(h, m), Versus::Newer | Versus::Unordered),
        (None, Some(_)) => true,
        (_, None) => false,
    }
}

/// Reads the last-known state of every origin `pattern` selects from the
/// archive at `archive`, explicitly (S5; #671). `pattern` is an origin key
/// expression, wildcards allowed where a parameter goes (`zk2/v1/nav/
/// nav.v2/state/tracks/*`). One entry per origin the archive holds, sorted
/// by origin; empty when it answered nothing. A reply whose origin the
/// pattern does not select (a wildcard of the archive form also matches a
/// slugged verbatim chunk, §1.3) is left out.
pub async fn last_known_all(
    session: &zenoh::Session,
    archive: &Addr,
    pattern: &str,
    timeout: Duration,
) -> Result<Vec<LastKnown>> {
    last_known_all_through(
        session,
        archive,
        pattern,
        &crate::presence::Held::default(),
        timeout,
    )
    .await
}

/// [`last_known_all`], each compact attachment's identity read through
/// what `held` holds, as [`last_known_through`] reads one.
pub async fn last_known_all_through(
    session: &zenoh::Session,
    archive: &Addr,
    pattern: &str,
    held: &crate::presence::Held,
    timeout: Duration,
) -> Result<Vec<LastKnown>> {
    let selector = OwnedKeyExpr::try_from(pattern.to_owned()).map_err(zenoh)?;
    let replies = session
        .get(archive_key(archive, pattern))
        .target(QueryTarget::All)
        .consolidation(ConsolidationMode::None)
        .timeout(timeout)
        .with(flume::unbounded::<Reply>())
        .await
        .map_err(zenoh)?;
    let mut out: BTreeMap<String, (LastKnown, Option<Mark>)> = BTreeMap::new();
    let mut through = Through::new(held);
    let mut rx = crate::wait::Waited::new(replies, timeout);
    while let Some(r) = rx.next().await {
        let Ok(s) = r.into_result() else { continue };
        let Some(origin) = peer_origin(&selector, s.key_expr().as_str()) else {
            continue;
        };
        let Some((lk, mark)) =
            recorded(origin.clone(), s, &mut through, session, archive, timeout).await
        else {
            continue;
        };
        // Two archive replies for one origin (one archive reached twice):
        // keep the newer stamp, the later one where nothing orders them.
        if out.get(&origin).is_none_or(|(_, have)| newer(*have, mark)) {
            out.insert(origin, (lk, mark));
        }
    }
    Ok(out.into_values().map(|(lk, _)| lk).collect())
}

/// What an archive's reply records for `origin`, and what orders it: a
/// value under a zk2c envelope (core §7.5) as its record, by its in-band
/// stamp. `None` for a reply whose envelope was refused: undecodable,
/// never read as last-known.
async fn recorded(
    origin: String,
    s: Sample,
    through: &mut Through<'_>,
    session: &zenoh::Session,
    archive: &Addr,
    timeout: Duration,
) -> Option<(LastKnown, Option<Mark>)> {
    let read = crate::inband::read(s);
    if let Some(why) = read.undecodable() {
        tracing::warn!(key = %read.sample().key_expr(), reason = %why.reason(), "an undecodable last-known value");
        return None;
    }
    let mark = read.mark();
    let (inband, tag) = (read.stamp(), read.tag());
    let s = read.into_sample();
    let put = s.kind() == SampleKind::Put;
    // Core §4.4: the attachment in either form. A delete's carries its
    // in-band stamp (§7.5), no identity.
    let bytes = s.attachment().map(|a| a.to_bytes().into_owned());
    let (confirmed, identity, unresolved) = match (put, bytes) {
        (true, Some(b)) => {
            let named = if zenkey_model::attachment::Form::of(&b)
                == zenkey_model::attachment::Form::Compact
            {
                through.catalog(session, archive, timeout).await
            } else {
                None
            };
            let revisions: Vec<&Contract> = through.held.revisions().iter().map(|c| &**c).collect();
            let r = zenkey_model::attachment::read(
                &b,
                &origin,
                named,
                through.held.catalogs(),
                &revisions,
            );
            match r.identity {
                Ok(id) => (r.confirmed.unwrap_or(false), id, None),
                Err(why) => (r.confirmed.unwrap_or(false), Value::Null, Some(why)),
            }
        }
        _ => (false, Value::Null, None),
    };
    let identity = json!({
        "iface": identity["iface"],
        "contract": identity["contract"],
        "type": identity["type"],
    });
    let lk = LastKnown {
        origin,
        value: put.then(|| s.payload().to_bytes().into_owned()),
        encoding: put.then(|| s.encoding().clone()),
        timestamp: s.timestamp().copied(),
        inband,
        tag,
        confirmed,
        identity,
        unresolved,
    };
    Some((lk, mark))
}

/// What a last-known read resolves a compact attachment through (core
/// §4.4): what the reader holds, and the catalog the archive's descriptor
/// names, asked once, when the first compact attachment came and a catalog
/// is held.
struct Through<'h> {
    held: &'h crate::presence::Held,
    named: Option<Option<zenkey_model::catalog::CatalogId>>,
}

impl<'h> Through<'h> {
    fn new(held: &'h crate::presence::Held) -> Self {
        Through { held, named: None }
    }

    /// The catalog the archive's descriptor names: read from the first of
    /// its instances whose descriptor states one (core §3.3), through what
    /// is held; `None` with no catalog held, or none stated.
    async fn catalog(
        &mut self,
        session: &zenoh::Session,
        archive: &Addr,
        timeout: Duration,
    ) -> Option<zenkey_model::catalog::CatalogId> {
        if self.held.catalogs().is_empty() {
            return None;
        }
        if let Some(named) = self.named {
            return named;
        }
        let mut named = None;
        let keys = crate::presence::liveliness_keys(
            session,
            &format!("zk2/{}/{}/@zk/instance/*", archive.system, archive.service),
            timeout,
        )
        .await
        .unwrap_or_default();
        for k in keys {
            let Ok(ZkKey::Instance { instance, .. }) = parse(&k) else {
                continue;
            };
            if let Ok(crate::presence::Found::Descriptor(d, _)) =
                crate::presence::descriptor_held(session, archive, &instance, self.held, timeout)
                    .await
                && let Some(id) = d.stated_catalog()
            {
                named = Some(id);
                break;
            }
        }
        self.named = Some(named);
        named
    }
}

#[cfg(test)]
mod tests {
    use super::{OwnedKeyExpr, archive_key, contract, origin_of, peer_origin};

    #[test]
    fn the_archive_key_slugs_the_origin_as_a_rest_parameter() {
        let a = "vehicle-01/archive".parse().unwrap();
        let k = archive_key(
            &a,
            "zk2/ground/fleet-mgr/mission_plan.v1/state/plans/vehicle-01",
        );
        assert_eq!(
            k,
            "zk2/vehicle-01/archive/archive.v1/@state/ground/fleet-mgr/mission_plan.v1/state/plans/vehicle-01"
        );
        let x = archive_key(&a, "zk2/g/s/i.v1/@state/x");
        assert_eq!(
            x,
            "zk2/vehicle-01/archive/archive.v1/@state/g/s/i.v1/x-_x40state/x"
        );
        assert!(zenkey_model::grammar::parse(&k).is_ok());
        assert_eq!(origin_of(&x).as_deref(), Some("zk2/g/s/i.v1/@state/x"));
        assert_eq!(contract().iface.to_string(), "archive.v1");
    }

    /// `"unbounded"` moved no fingerprint (spec §2.2, 0.57; #937): the
    /// contract is the one 0.6 to 0.56 wrote with the number.
    #[test]
    fn the_archive_contract_fingerprints_as_the_number_did() {
        use zenkey_model::canonical::Fingerprint;
        let number = super::CONTRACT.replace("\"unbounded\"", "4294967295");
        assert_ne!(number, super::CONTRACT);
        let was = zenkey_model::contract::load_str(&number, std::path::Path::new("."), None)
            .contract
            .expect("the number loads");
        assert_eq!(Fingerprint::of(&contract()), Fingerprint::of(&was));
    }

    /// Spec §4.4 (0.6, G-3): a selector's archive form keeps `*` and `**`,
    /// which there also match a slugged verbatim chunk; a peer's reply
    /// counts only when the selector selects its decoded origin.
    #[test]
    fn a_peer_reply_counts_only_when_the_selector_selects_its_origin() {
        let peer = "ground/archive".parse().unwrap();
        let selector = "zk2/g/s/i.v1/*/plans/*";
        let pattern = archive_key(&peer, selector);
        assert_eq!(
            pattern,
            "zk2/ground/archive/archive.v1/@state/g/s/i.v1/*/plans/*"
        );
        let sel = OwnedKeyExpr::try_from(selector.to_owned()).unwrap();
        let plain = archive_key(&peer, "zk2/g/s/i.v1/state/plans/a");
        let verbatim = archive_key(&peer, "zk2/g/s/i.v1/@state/plans/a");
        let pat = OwnedKeyExpr::try_from(pattern).unwrap();
        for k in [&plain, &verbatim] {
            assert!(
                pat.intersects(&OwnedKeyExpr::try_from(k.clone()).unwrap()),
                "{k}"
            );
        }
        assert_eq!(
            peer_origin(&sel, &plain).as_deref(),
            Some("zk2/g/s/i.v1/state/plans/a")
        );
        assert_eq!(peer_origin(&sel, &verbatim), None);
    }
}
