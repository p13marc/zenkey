//! A state GET's answer read whole (core §4.2; #977's E3): what the
//! consumer's GET, its re-read and an archive's alignment share.
//!
//! - **The owner's revision maps the index** (F-497): a reader applies the
//!   omission rule over a complete snapshot with the revision of its
//!   interface that the owner's descriptor names (§3.3), never with
//!   another. A runtime reader holds one revision, its contract, so it
//!   asks the owner's descriptor stating the snapshot's run before it
//!   drops anything (`runs_revision`), and drops nothing when that names
//!   another revision. Where no descriptor answers, as across a
//!   constrained face, the revision the reader was configured with is the
//!   deployment's word (§8.6, R7). A read that failed, its timeout or a
//!   descriptor that does not read, is no such word: the reader drops
//!   nothing, and the entries still merge. A reader that holds several
//!   revisions, as a tool does, asks [`owner_revision`] which one.
//! - **Either form** (core §3.3): each descriptor is read by its form, told
//!   by its reply's `Encoding` ([`crate::presence::Served`]). A compact
//!   one's run is its envelope's, and the revision it names its entry's,
//!   read through the catalogs the reader holds and each revision it
//!   names, the reader's own or retrieved (§8.4). A reader holding no
//!   catalog that is or succeeds the one it names does not read it, which
//!   is no word either (§8.6).
//! - **A GET's selector** (`collection_read`): a reader that wants a
//!   collection whole asks its snapshot key followed by `/**`, so that the
//!   owner answers by snapshot and its absences are evidence; a member
//!   read, concrete or wildcard, is answered member by member.

pub(crate) use zenkey_model::collection::collection_read;

use std::time::Duration;

use zenkey_model::canonical::Fingerprint;
use zenkey_model::contract::Contract;
use zenkey_model::grammar::{ZkKey, parse};
use zenkey_model::wire::Run;
use zenoh::query::{ConsolidationMode, Reply};

use crate::presence::{Held, Served};

/// Whether the owner of `key` runs `contract`'s revision under `run` (core
/// §4.2, "The owner's revision maps the index"), as [`owner_revision`]
/// reads its descriptors: `true` where one names `contract`'s fingerprint,
/// and where no descriptor reaches the reader, the deployment's word;
/// `false` where one names another, and where the read failed, so that no
/// omission rule applies and the entries still merge.
pub(crate) async fn runs_revision(
    session: &zenoh::Session,
    key: &str,
    run: Run,
    contract: &Contract,
    held: &Held,
    timeout: Duration,
) -> bool {
    match owner_revision_held(session, key, run, &contract.iface, held, timeout).await {
        OwnerRevision::Named(fp) => fp == Fingerprint::of(contract).to_string(),
        OwnerRevision::Unreached => true,
        OwnerRevision::Unread => false,
    }
}

/// Whether a `reply_del` on `key` under `run` is a stray one (core §4.2,
/// 0.102): a deletion on a member of a collection that the owner's revision
/// answers by snapshot ([`zenkey_model::collection::stray_reply_del`]).
/// Whether a resource is per key is read from the owner's revision, the one
/// its descriptor stating `run` names ([`owner_revision`]): `contract`
/// itself where it names it, else that revision retrieved by its
/// fingerprint (§8.4); where no descriptor reaches the reader, `contract`,
/// the deployment's word. Never from `contract` alone where the owner names
/// another: an owner on an earlier revision can answer per key a member a
/// later revision answers by snapshot, and its real `reply_del` is no
/// stray. A read that failed, or a revision that cannot be had, judges
/// nothing, so the `reply_del` merges as a deletion. `asked` holds each
/// owner's answer under each run, so a GET asks once.
pub(crate) async fn stray_reply_del(
    session: &zenoh::Session,
    key: &str,
    run: Run,
    contract: &Contract,
    held: &Held,
    timeout: Duration,
    asked: &mut std::collections::BTreeMap<(String, String), Option<std::sync::Arc<Contract>>>,
) -> bool {
    let owner = owner_of(key).map_or_else(String::new, |(prefix, addr)| format!("{prefix}{addr}"));
    let at = (owner, run.to_string());
    let theirs = match asked.get(&at) {
        Some(c) => c.clone(),
        None => {
            let c = match owner_revision_held(session, key, run, &contract.iface, held, timeout)
                .await
            {
                OwnerRevision::Named(fp) if fp == Fingerprint::of(contract).to_string() => {
                    Some(std::sync::Arc::new(contract.clone()))
                }
                OwnerRevision::Named(fp) => retrieved(session, &contract.iface, &fp, timeout).await,
                OwnerRevision::Unreached => Some(std::sync::Arc::new(contract.clone())),
                OwnerRevision::Unread => None,
            };
            asked.insert(at, c.clone());
            c
        }
    };
    theirs.is_some_and(|c| zenkey_model::collection::stray_reply_del(&c, key))
}

/// The revision of `iface` whose fingerprint is `fp`, retrieved (§8.4);
/// `None` where it cannot be had.
pub(crate) async fn retrieved(
    session: &zenoh::Session,
    iface: &zenkey_model::grammar::IfaceId,
    fp: &str,
    timeout: Duration,
) -> Option<std::sync::Arc<Contract>> {
    let fp = Fingerprint::parse(fp).ok()?;
    match crate::retrieval::fetch_bundle(session, iface, &fp, timeout).await {
        Ok(crate::retrieval::Retrieved::Bundle(b, _)) => {
            Contract::from_bundle(&b).ok().map(std::sync::Arc::new)
        }
        _ => None,
    }
}

/// What the owner of a key's descriptors say of the revision of its
/// interface it runs under a run (core §4.2, "The owner's revision maps
/// the index"; §3.3): [`owner_revision`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnerRevision {
    /// The fingerprint its descriptor stating the run names: the
    /// descriptor of the instance whose `run` is the snapshot's (core
    /// §4.2, 0.102; F-507).
    Named(String),
    /// No descriptor reaches the reader: the GET of its instances' keys ran
    /// to its final reply and none answered, as across a constrained face.
    /// The deployment's word then decides (§8.6, R7).
    Unreached,
    /// A read that failed (review-bot on #1086): a GET that could not be
    /// asked, an error reply (zenoh's at its timeout among them), a
    /// descriptor that does not read, or descriptors none of which names
    /// the interface under the run, a lone descriptor stating no run among
    /// them (core 0.102, F-507: §3.3 asks an owner to state one). No word:
    /// the reader cannot tell the revision, and applies no omission rule.
    /// The first is logged at warning level, the rest at debug.
    Unread,
}

/// The revision of `iface` the owner of `key` runs under `run`, as its
/// descriptors say ([`OwnerRevision`]), holding no catalog: a compact
/// descriptor (core §3.3) does not read, so it is no word
/// ([`owner_revision_held`]). A key with a namespace in front, as a session
/// in no namespace hears one, asks its descriptors under that namespace.
/// What the consumer's GET and an archive's alignment map a snapshot's
/// index with, and a tool that holds several revisions picks one by
/// (#977's E4: the fleet's seed).
pub async fn owner_revision(
    session: &zenoh::Session,
    key: &str,
    run: Run,
    iface: &zenkey_model::grammar::IfaceId,
    timeout: Duration,
) -> OwnerRevision {
    owner_revision_held(session, key, run, iface, &Held::default(), timeout).await
}

/// [`owner_revision`], each descriptor read by its form (core §3.3)
/// through what `held` holds ([`crate::presence::read_held`]): the run a
/// compact one states is its envelope's, and the fingerprint it names its
/// entry's, read through the catalogs held. One that does not read, its
/// catalog not held among them, is a read that failed: no word, never a
/// guess (§8.6).
pub async fn owner_revision_held(
    session: &zenoh::Session,
    key: &str,
    run: Run,
    iface: &zenkey_model::grammar::IfaceId,
    held: &Held,
    timeout: Duration,
) -> OwnerRevision {
    match run_revision(session, key, run, iface, held, timeout).await {
        RunRevision::Read(r) => r,
        // Descriptors reach the reader and none states the run: no omission
        // rule applies over that snapshot (core §4.2, 0.102).
        RunRevision::NotStated => {
            unread(key, &format!("no descriptor names {iface} under run {run}"));
            OwnerRevision::Unread
        }
    }
}

/// [`owner_revision`], a read whose descriptors answer and none of which
/// names the interface under the run told apart from one that failed:
/// what a `desired.v2` target holds a new run's versions on until its
/// author's instance token appears (`desired.v2` §2.18, "None states the
/// run yet").
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RunRevision {
    /// [`OwnerRevision::Named`], [`OwnerRevision::Unreached`], or
    /// [`OwnerRevision::Unread`] for a read that failed.
    Read(OwnerRevision),
    /// Descriptors answered, and none names the interface under the run.
    NotStated,
}

pub(crate) async fn run_revision(
    session: &zenoh::Session,
    key: &str,
    run: Run,
    iface: &zenkey_model::grammar::IfaceId,
    held: &Held,
    timeout: Duration,
) -> RunRevision {
    let Some((prefix, addr)) = owner_of(key) else {
        return RunRevision::Read(OwnerRevision::Unreached);
    };
    let selector = format!(
        "{prefix}zk2/{}/{}/@zk/instance/*",
        addr.system, addr.service
    );
    let read = match descriptors(session, prefix, &selector, iface, held, timeout).await {
        Ok(read) => read,
        Err(why) => {
            unread(key, &why);
            return RunRevision::Read(OwnerRevision::Unread);
        }
    };
    let run = run.to_string();
    if let Some((_, fp)) = read
        .named
        .iter()
        .find(|(r, _)| r.as_deref() == Some(run.as_str()))
    {
        return RunRevision::Read(OwnerRevision::Named(fp.clone()));
    }
    match (read.named.as_slice(), read.failed) {
        (_, Some(why)) => {
            unread(key, why);
            RunRevision::Read(OwnerRevision::Unread)
        }
        ([], None) if !read.heard => RunRevision::Read(OwnerRevision::Unreached),
        _ => RunRevision::NotStated,
    }
}

/// What a GET of an owner's descriptors drew ([`descriptors`]).
#[derive(Debug, Default)]
struct Descriptors {
    /// Each descriptor naming the interface: the run it states, if any,
    /// and the fingerprint it names.
    named: Vec<(Option<String>, String)>,
    /// A descriptor answered, whatever it named.
    heard: bool,
    /// Why one reply did not read: an error reply (zenoh's at its timeout
    /// among them), or a descriptor that does not read.
    failed: Option<&'static str>,
}

/// One GET of the descriptors at `selector`, each read by its form (core
/// §3.3) through what `held` holds for what it names of `iface`. `prefix`
/// is the namespace in front of the selector, which a reply's key carries
/// too. `Err` where the GET could not be asked.
async fn descriptors(
    session: &zenoh::Session,
    prefix: &str,
    selector: &str,
    iface: &zenkey_model::grammar::IfaceId,
    held: &Held,
    timeout: Duration,
) -> Result<Descriptors, String> {
    let rx = session
        .get(selector)
        .consolidation(ConsolidationMode::None)
        .timeout(timeout)
        .with(flume::unbounded::<Reply>())
        .await
        .map_err(|e| format!("the GET of {selector} could not be asked: {e}"))?;
    let mut rx = crate::wait::Waited::new(rx, timeout);
    let iface = iface.to_string();
    let mut out = Descriptors::default();
    while let Some(reply) = rx.next().await {
        let Ok(sample) = reply.result() else {
            out.failed = Some("an error reply, as at its timeout");
            continue;
        };
        out.heard = true;
        let Some(d) = read(session, prefix, sample, held, timeout).await else {
            out.failed = Some("a descriptor that does not read");
            continue;
        };
        if let Some(e) = d.interfaces.iter().find(|e| e.iface == iface) {
            out.named.push((d.run.clone(), e.contract.clone()));
        }
    }
    if rx.cut() {
        out.failed = Some("a GET that did not end");
    }
    Ok(out)
}

/// The descriptor a reply on an instance key reads as, by its form (core
/// §3.3), through what `held` holds: a JSON one that parses, a compact one
/// decoded with the instance the reply's key names. `None` where none
/// reads: D000, a compact one refused (its catalog not held among them,
/// never guessed), or a key that is no instance key.
async fn read(
    session: &zenoh::Session,
    prefix: &str,
    sample: &zenoh::sample::Sample,
    held: &Held,
    timeout: Duration,
) -> Option<zenkey_model::descriptor::Descriptor> {
    let served = Served::of(sample);
    let Some(Ok(ZkKey::Instance { addr, instance })) =
        sample.key_expr().as_str().strip_prefix(prefix).map(parse)
    else {
        return None;
    };
    crate::presence::decode_held(session, &served, &addr, &instance, held, timeout)
        .await
        .ok()
        .map(|(d, _)| d)
}

/// What an owner's descriptors name of one of its interfaces, each under
/// the run it states (`desired.v2` §2.18, core §4.2): [`owner_revisions`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum OwnerRevisions {
    /// Each descriptor naming the interface: the run it states, where it
    /// states one, and the fingerprint it names.
    Named(Vec<(Option<String>, String)>),
    /// No descriptor reaches the reader: the deployment's word decides.
    Unreached,
    /// A read that failed, or descriptors none of which names the
    /// interface: no word.
    Unread,
}

/// What the owner `owner` (`zk2/<system>/<service>`, in the session's
/// namespace) names of `iface` in each descriptor it serves: what a
/// target reads its author's revision by before it knows a version's run
/// (`desired.v2` §2.18), as [`owner_revision`] reads one run's.
pub(crate) async fn owner_revisions(
    session: &zenoh::Session,
    owner: &zenkey_model::grammar::Addr,
    iface: &zenkey_model::grammar::IfaceId,
    held: &Held,
    timeout: Duration,
) -> OwnerRevisions {
    let selector = format!("zk2/{}/{}/@zk/instance/*", owner.system, owner.service);
    match descriptors(session, "", &selector, iface, held, timeout).await {
        Ok(read) if !read.named.is_empty() => OwnerRevisions::Named(read.named),
        Ok(read) if !read.heard && read.failed.is_none() => OwnerRevisions::Unreached,
        Ok(_) | Err(_) => OwnerRevisions::Unread,
    }
}

/// What the owner of a key's descriptors say of the deployment catalog it
/// writes under a run (core §8.6, "The epoch in force"; §3.3):
/// [`owner_catalog`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerCatalog {
    /// What its descriptor stating the run names: a catalog's id, or none,
    /// which refuses every index it writes (`unknown_catalog`).
    Named(Option<zenkey_model::catalog::CatalogId>),
    /// No descriptor reaches the reader, as across a constrained face: the
    /// deployment's word decides (§8.6, R7).
    Unreached,
    /// A read that failed, or descriptors none of which states the run: no
    /// word, and never a guess.
    Unread,
}

/// The catalog the owner of `key` writes under `run`, as its descriptors
/// say ([`OwnerCatalog`]): what a reader reads an owner heartbeat's
/// indices through (core §7.5, §8.6; #1110). A key with a namespace in
/// front asks its descriptors under that namespace, as [`owner_revision`]
/// does. Holding no catalog: a compact descriptor does not read
/// ([`owner_catalog_held`]).
pub async fn owner_catalog(
    session: &zenoh::Session,
    key: &str,
    run: Run,
    timeout: Duration,
) -> OwnerCatalog {
    owner_catalog_held(session, key, run, &Held::default(), timeout).await
}

/// [`owner_catalog`], each descriptor read by its form (core §3.3) through
/// what `held` holds: a compact one states its run in its envelope and its
/// catalog in its body, and reads only through a catalog held that is or
/// succeeds it, with each revision it names. One that does not read is a
/// read that failed: no word, never a guess (§8.6).
pub async fn owner_catalog_held(
    session: &zenoh::Session,
    key: &str,
    run: Run,
    held: &Held,
    timeout: Duration,
) -> OwnerCatalog {
    let Some((prefix, addr)) = owner_of(key) else {
        return OwnerCatalog::Unreached;
    };
    let selector = format!(
        "{prefix}zk2/{}/{}/@zk/instance/*",
        addr.system, addr.service
    );
    let Ok(rx) = session
        .get(&selector)
        .consolidation(ConsolidationMode::None)
        .timeout(timeout)
        .with(flume::unbounded::<Reply>())
        .await
    else {
        return OwnerCatalog::Unread;
    };
    let mut rx = crate::wait::Waited::new(rx, timeout);
    let run = run.to_string();
    let (mut heard, mut failed, mut named) = (false, false, None);
    while let Some(reply) = rx.next().await {
        let Ok(sample) = reply.result() else {
            failed = true;
            continue;
        };
        heard = true;
        match read(session, prefix, sample, held, timeout).await {
            Some(d) if d.run.as_deref() == Some(run.as_str()) => {
                named = Some(d.stated_catalog());
            }
            Some(_) => {}
            None => failed = true,
        }
    }
    failed |= rx.cut();
    match named {
        Some(c) => OwnerCatalog::Named(c),
        None if !heard && !failed => OwnerCatalog::Unreached,
        None => OwnerCatalog::Unread,
    }
}

/// Logs a descriptor read that failed: at warning level the first time,
/// then at debug.
fn unread(key: &str, why: &str) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static LOGGED: AtomicBool = AtomicBool::new(false);
    if LOGGED.swap(true, Ordering::Relaxed) {
        tracing::debug!(
            key,
            why,
            "the owner's revision is not known: no omission rule"
        );
    } else {
        tracing::warn!(
            key,
            why,
            "the owner's revision is not known: no omission rule applies over its snapshot (core §4.2)"
        );
    }
}

/// The owner's address of a zk2 data key, and the namespace in front of
/// it, skipped: empty for a base-relative key, else ending in `/`.
fn owner_of(key: &str) -> Option<(&str, zenkey_model::grammar::Addr)> {
    let mut rest = Some(key);
    while let Some(k) = rest {
        if k.starts_with("zk2/")
            && let Ok(ZkKey::Data { addr, .. }) = parse(k)
        {
            return Some((&key[..key.len() - k.len()], addr));
        }
        rest = k.split_once('/').map(|(_, r)| r);
    }
    None
}
