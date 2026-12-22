//! Reading zk2 data through a contract, as a tool (spec §3.2, §4): the
//! runtime's `Consumer::for_tool` for current state (S4) and for a
//! subscription (R1, R6), and its `archive::last_known` for last-known
//! state (S5).
//!
//! **Current and last-known are different questions** (S6). [`get_state`]
//! asks the owner, with target `All` and consolidation `None` (the
//! runtime's S4 GET, a collection read where it asks every member; #977's
//! E3), and silence is no rows — never "no value". A complete snapshot of
//! no entry is the owner's word, no rows with its snapshot listed
//! ([`StateReport::snapshots`]).
//! [`last_known`] asks one archive, explicitly, and its report says
//! `last_known` in its first field: a tool never presents it as current.
//!
//! **A watch counts R6's discards apart.** A sample put on a wildcard key
//! is dropped by rule and counted by the runtime's subscription; a sample on
//! a concrete key that resolves to no member of the resource through a
//! bound provider is counted as unresolved (#671); samples this tool could
//! not keep up with are counted separately as lagged (the tooling guide's
//! O6). None is folded into another. A sample the runtime refused as
//! undecodable is a row of its own, its refusal named (observer §7.3).
//!
//! **Each sample is judged against its contract** (#612, FJ8b): its payload
//! against the declared type (`conformance`, spec §7.2–§7.3), and the QoS it
//! rode against the resource's (§2.4) — a mismatch carries both sides.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use zenkey_model::contract::Resource;
use zenkey_model::grammar::{Addr, data_key};
use zenkey_model::template::Bindings;
use zenoh::Session;
use zenoh::sample::{Sample, SampleKind};

use crate::model::catalog::Revision;
use crate::model::deployment::{Catalogs, Dating, Epoch};
use crate::model::lens::{Resolved, declared_qos, observed_qos, qos_mismatch, sample_conformance};
use crate::model::render::{Member, render_frame, render_record, render_with, render_with_in};
use crate::model::target::Target;
use crate::report::{
    Conformance, InbandStamp, Stamp, StateReading, StateReport, StateRow, StateValue, WatchEvent,
    WatchSample,
};
use crate::{Error, Result};

/// One state read's aim: the owner, the resource, the values given.
pub struct StateRead<'a> {
    pub revision: &'a Revision,
    /// The owner: one address.
    pub owner: &'a Addr,
    pub resource: &'a Resource,
    /// The template values given, unslugged; a parameter left out is a
    /// wildcard.
    pub values: &'a Bindings,
    pub timeout: Duration,
}

impl<'a> StateRead<'a> {
    /// The read of the one member a resolved key names (#614, FL8a): its
    /// owner, the revision the lens resolved it through, its resource and
    /// every template value the key carries — so a frontend that selected a
    /// wire key asks S4's GET of exactly that key, or the archive of it, and
    /// nothing wider. Whether the resource is state is the caller's to
    /// check: a GET on another kind is not S4's.
    pub fn from_resolved(resolved: &'a Resolved, timeout: Duration) -> StateRead<'a> {
        StateRead {
            revision: &resolved.revision,
            owner: &resolved.address,
            resource: resolved.resource(),
            values: &resolved.values,
            timeout,
        }
    }
}

/// A timestamp and whose clock issued it (§4.1).
pub fn stamp(t: &zenoh::time::Timestamp) -> Stamp {
    Stamp {
        time: format!("{:#}", t.get_time()),
        clock: t.get_id().to_string(),
    }
}

fn runtime(op: &'static str, target: &str, e: zenkey::Error) -> Error {
    match e {
        zenkey::Error::Contract(_) | zenkey::Error::NoResource { .. } | zenkey::Error::Key(_) => {
            Error::unaskable(target, e.to_string())
        }
        other => Error::bus(op, target, other),
    }
}

/// The values a tool's consumer binds (R2): one per parameter. A rest
/// parameter's several chunks name one member, which only a fully bound
/// read can address.
fn r2_params(values: &Bindings) -> Result<BTreeMap<String, String>> {
    values
        .iter()
        .map(|(k, vs)| match vs.as_slice() {
            [v] => Ok((k.clone(), v.clone())),
            _ => Err(Error::unaskable(
                format!("--param {k}"),
                "several chunks name one member: give every other parameter too",
            )),
        })
        .collect()
}

/// Whether every template parameter of `r` is given: one member.
fn all_bound(r: &Resource, values: &Bindings) -> bool {
    r.template.params().all(|(n, _)| values.contains_key(n))
}

/// The owner's current state (S4): a GET on its keys for the resource,
/// target `All`, consolidation `None`, through the runtime's consumer, its
/// collection read where every member is asked (core §4.2; #977's E3).
/// No reply within the timeout is no rows: silence, never "no value" (S6).
/// A complete snapshot of no entry is no rows too, and its snapshot says
/// the owner answered.
/// A value row keeps the owner's reply bytes beside its rendering
/// ([`StateRow::bytes`], #765).
pub async fn get_state(session: &Session, read: StateRead<'_>) -> Result<StateReport> {
    get_state_in(session, read, Epoch::Assumed).await
}

/// [`get_state`], a packed record's `time` fields read under `epoch`, the
/// epoch in force for the owner (core §8.6): an [`Epoch`], or a
/// [`Dating`] whose catalog each date then names (O8).
pub async fn get_state_in(
    session: &Session,
    read: StateRead<'_>,
    epoch: impl Into<Dating>,
) -> Result<StateReport> {
    get_state_answer_in(session, read, epoch)
        .await
        .map(|(r, _)| r)
}

/// [`get_state`], with whether every GET ran to its final reply: the one
/// complete reading of a state population (§2.7, 0.24; #735). A GET that
/// ended at its timeout, or with any error reply, may miss a member.
pub async fn get_state_answer(
    session: &Session,
    read: StateRead<'_>,
) -> Result<(StateReport, bool)> {
    get_state_answer_in(session, read, Epoch::Assumed).await
}

/// [`get_state_answer`], under `epoch` ([`get_state_in`]).
pub async fn get_state_answer_in(
    session: &Session,
    read: StateRead<'_>,
    epoch: impl Into<Dating>,
) -> Result<(StateReport, bool)> {
    let epoch: Dating = epoch.into();
    let StateRead {
        revision,
        owner,
        resource: r,
        values,
        timeout,
    } = read;
    let name = zenkey::implementation::resource_name(r);
    let address = owner.to_string();
    let one = all_bound(r, values);
    let params = if one {
        BTreeMap::new()
    } else {
        r2_params(values)?
    };
    let consumer = zenkey::consumer::Consumer::for_tool(
        session,
        revision.shared_contract(),
        &[&address],
        &params,
    )
    .map_err(|e| runtime("get", &address, e))?;
    let selectors = if one {
        vec![member_key(owner, revision, r, values)?]
    } else {
        consumer
            .get_selectors(&name, None)
            .map_err(|e| runtime("get", &address, e))?
            .iter()
            .map(|k| k.as_str().to_owned())
            .collect()
    };
    let got = consumer
        .get_answer(&name, one.then_some(values), timeout)
        .await
        .map_err(|e| runtime("get", &address, e))?;
    let complete = got.complete;
    let inband = got.inband;
    let tags = got.tags;
    let snapshots = got
        .snapshots
        .iter()
        .map(crate::report::CollectionSnapshot::from)
        .collect();
    let inband_of = |key: &str| inband.get(key).copied().map(InbandStamp::from);
    // freshness.v2 §2.6 (text 0.7): a snapshot's live entry carries its
    // member's confirmation, 1 at the snapshot's time, 2 at its last
    // confirmation, both on the owner's clock from the deployment epoch.
    // A catalog the reader does not hold, or epochs that disagree, date
    // nothing: never under 0 (core §8.6), as the alarms and health readers
    // leave an entry undated (#1087, #1192). Nothing stated at all reads
    // under 0, assumed, which a rendering says.
    let confirmations = got.confirmations;
    let at_epoch = match epoch.epoch {
        Epoch::Assumed => Some(zenkey_model::catalog::EPOCH_WITHOUT_CATALOG),
        other => other.given(),
    };
    let confirmation_of = |key: &str| {
        let c = confirmations.get(key)?;
        let ms = u64::try_from(c.at()?.unix_ms(at_epoch?)?).ok()?;
        Some(stamp(&zenoh::time::Timestamp::new(
            zenoh::time::NTP64::from(Duration::from_millis(ms)),
            crate::bus::query::owner_clock(key),
        )))
    };
    let mut rows: Vec<StateRow> = got
        .current
        .into_iter()
        .map(|c| match c {
            zenkey::state::Current::Value { key, sample } => StateRow {
                inband: inband_of(&key),
                // A snapshot's entry carries no Zenoh timestamp: the one the
                // runtime gave it is its confirmation's (freshness.v2 §2.6).
                timestamp: if confirmations.contains_key(&key) {
                    None
                } else {
                    sample.timestamp().map(stamp)
                },
                last_confirmation: confirmation_of(&key),
                value: StateValue::Value {
                    payload: Box::new(payload(
                        revision,
                        &key,
                        &sample,
                        Member::Type,
                        inband.get(&key).copied().zip(tags.get(&key).copied()),
                        epoch,
                    )),
                },
                // The owner's reply as it arrived (#765): a refcount bump;
                // a zk2c envelope's record, which the runtime stripped.
                bytes: Some(sample.payload().clone()),
                key,
                confirmed: None,
                identity: None,
            },
            zenkey::state::Current::Deleted { key, timestamp } => StateRow {
                inband: inband_of(&key),
                key,
                value: StateValue::Deleted,
                bytes: None,
                timestamp: timestamp.as_ref().map(stamp),
                last_confirmation: None,
                confirmed: None,
                identity: None,
            },
        })
        .collect();
    rows.sort_by(|a, b| a.key.cmp(&b.key));
    let report = StateReport {
        snapshots,
        reading: StateReading::Current,
        address,
        iface: revision.iface().to_string(),
        fingerprint: revision.fingerprint().to_string(),
        resource: name,
        values: values.clone(),
        selectors,
        archive: None,
        timeout_s: timeout.as_secs_f64(),
        rows,
    };
    Ok((report, complete))
}

/// One member's key, every parameter given: `zk2/<owner>/<iface>/<token>/…`.
fn member_key(
    owner: &Addr,
    revision: &Revision,
    r: &Resource,
    values: &Bindings,
) -> Result<String> {
    let chunks = r
        .template
        .build(values)
        .map_err(|e| Error::unaskable(r.template.as_str(), e))?;
    let refs: Vec<&str> = chunks.iter().map(String::as_str).collect();
    data_key(owner, revision.iface(), r.token, &refs)
        .map(|k| k.as_str().to_owned())
        .map_err(|e| Error::unaskable_from(r.template.as_str(), e))
}

/// Last-known state from the archive at `archive` (S5), through the
/// runtime's explicit reads: one key's, when every parameter is given; and
/// every member a pattern selects otherwise, a parameter left out a
/// wildcard (`archive::last_known_all`, #671), one row per origin the
/// archive holds. The report says `last_known` before it says anything else
/// (S6).
pub async fn last_known(
    session: &Session,
    read: StateRead<'_>,
    archive: &Addr,
) -> Result<StateReport> {
    last_known_in(session, read, archive, Epoch::Assumed).await
}

/// [`last_known`], a packed record's `time` fields read under `epoch`, the
/// epoch in force for the owner the archive recorded (core §8.6): an
/// [`Epoch`], or a [`Dating`] whose catalog each date then names (O8).
pub async fn last_known_in(
    session: &Session,
    read: StateRead<'_>,
    archive: &Addr,
    epoch: impl Into<Dating>,
) -> Result<StateReport> {
    last_known_through(session, read, archive, epoch, &Catalogs::default()).await
}

/// [`last_known_in`], a compact attachment's identity read through
/// `catalogs` (core §4.4; #980 C3): the catalog the archive's descriptor
/// names, among those given, and the revision read. Through none, a
/// compact attachment's row states `confirmed` and no identity, never a
/// guess.
pub async fn last_known_through(
    session: &Session,
    read: StateRead<'_>,
    archive: &Addr,
    epoch: impl Into<Dating>,
    catalogs: &Catalogs,
) -> Result<StateReport> {
    let epoch: Dating = epoch.into();
    let StateRead {
        revision,
        owner,
        resource: r,
        values,
        timeout,
    } = read;
    let name = zenkey::implementation::resource_name(r);
    let held = zenkey::presence::Held::new(
        std::sync::Arc::new(catalogs.held().to_vec()),
        vec![revision.shared_contract()],
    );
    if !all_bound(r, values) {
        return last_known_pattern(
            session, revision, owner, r, values, archive, timeout, epoch, &held,
        )
        .await;
    }
    let origin = member_key(owner, revision, r, values)?;
    let selector = zenkey::archive::archive_key(archive, &origin);
    let got = zenkey::archive::last_known_through(session, archive, &origin, &held, timeout)
        .await
        .map_err(|e| runtime("get", &selector, e))?;
    let rows = got
        .map(|lk| last_known_row(revision, lk, epoch))
        .into_iter()
        .collect();
    Ok(StateReport {
        snapshots: Vec::new(),
        reading: StateReading::LastKnown,
        address: owner.to_string(),
        iface: revision.iface().to_string(),
        fingerprint: revision.fingerprint().to_string(),
        resource: name,
        values: values.clone(),
        selectors: vec![selector],
        archive: Some(archive.to_string()),
        timeout_s: timeout.as_secs_f64(),
        rows,
    })
}

/// [`last_known`] over a pattern (#671): the owner's selectors for the
/// resource, a parameter not given a wildcard, each read from the archive
/// with `archive::last_known_all`.
#[allow(clippy::too_many_arguments)]
async fn last_known_pattern(
    session: &Session,
    revision: &Revision,
    owner: &Addr,
    r: &Resource,
    values: &Bindings,
    archive: &Addr,
    timeout: Duration,
    epoch: Dating,
    held: &zenkey::presence::Held,
) -> Result<StateReport> {
    let name = zenkey::implementation::resource_name(r);
    let address = owner.to_string();
    let consumer = zenkey::consumer::Consumer::for_tool(
        session,
        revision.shared_contract(),
        &[&address],
        &r2_params(values)?,
    )
    .map_err(|e| runtime("get", &address, e))?;
    let patterns: Vec<String> = consumer
        .selectors(&name)
        .map_err(|e| runtime("get", &address, e))?
        .iter()
        .map(|k| k.as_str().to_owned())
        .collect();
    let mut rows = Vec::new();
    let mut selectors = Vec::new();
    for pattern in &patterns {
        let selector = zenkey::archive::archive_key(archive, pattern);
        let got = zenkey::archive::last_known_all_through(session, archive, pattern, held, timeout)
            .await
            .map_err(|e| runtime("get", &selector, e))?;
        selectors.push(selector);
        rows.extend(
            got.into_iter()
                .map(|lk| last_known_row(revision, lk, epoch)),
        );
    }
    rows.sort_by(|a, b| a.key.cmp(&b.key));
    Ok(StateReport {
        snapshots: Vec::new(),
        reading: StateReading::LastKnown,
        address,
        iface: revision.iface().to_string(),
        fingerprint: revision.fingerprint().to_string(),
        resource: name,
        values: values.clone(),
        selectors,
        archive: Some(archive.to_string()),
        timeout_s: timeout.as_secs_f64(),
        rows,
    })
}

/// One archive record as a state row: last-known, with whether alignment
/// confirmed it, its type identity (§4.4), and the bytes it recorded
/// (#765).
fn last_known_row(revision: &Revision, lk: zenkey::archive::LastKnown, epoch: Dating) -> StateRow {
    let (value, bytes) = match lk.value {
        Some(bytes) => {
            let encoding = lk.encoding.as_ref().map(ToString::to_string);
            let value = StateValue::Value {
                payload: Box::new(render_with_in(
                    revision,
                    &lk.origin,
                    Member::Type,
                    encoding
                        .as_deref()
                        .and_then(crate::model::inband::delivered_encoding),
                    &bytes,
                    epoch,
                )),
            };
            (value, Some(zenoh::bytes::ZBytes::from(bytes)))
        }
        None => (StateValue::Deleted, None),
    };
    StateRow {
        key: lk.origin.clone(),
        value,
        bytes,
        inband: lk.inband.map(InbandStamp::from),
        timestamp: lk.timestamp.as_ref().map(stamp),
        last_confirmation: None,
        confirmed: Some(lk.confirmed),
        identity: Some(lk.identity),
    }
}

/// A sample the runtime read, its payload rendered through `member`'s
/// type: a zk2c envelope's record is never stripped twice
/// ([`crate::model::inband::delivered_encoding`]), and with the run, seq
/// and CH tag the runtime read from it, a packed record is decoded by its
/// tag (core §7.6, [`render_record`]).
fn payload(
    revision: &Revision,
    key: &str,
    sample: &Sample,
    member: Member,
    envelope: Option<(zenkey_model::wire::Stamp, zenkey_model::wire::Tag)>,
    epoch: impl Into<Dating>,
) -> crate::report::PayloadRendering {
    if let (Member::Type, Some((stamp, tag))) = (member, envelope) {
        return render_record(
            revision,
            key,
            &sample.payload().to_bytes(),
            stamp,
            tag,
            epoch,
        );
    }
    let encoding = sample.encoding().to_string();
    render_with_in(
        revision,
        key,
        member,
        crate::model::inband::delivered_encoding(&encoding),
        &sample.payload().to_bytes(),
        epoch,
    )
}

/// A frame the runtime's reader of its key read (core §7.7,
/// `zenkey::consumer::Delivery::frame`), rendered as its reading: each
/// record's seq, time and field states (observer §7.6).
fn frame_payload(
    revision: &Revision,
    r: &Resource,
    key: &str,
    values: &Bindings,
    frame: &zenkey::consumer::FrameRead,
    size: usize,
    epoch: Dating,
) -> crate::report::PayloadRendering {
    let ty = zenkey_model::decode::type_of(
        revision.bundle(),
        r.token.as_str(),
        r.template.as_str(),
        "type",
    );
    let declared =
        crate::model::frame::declared(&ty.map(zenkey_model::decode::declared).unwrap_or_default());
    let resource = crate::report::ResolvedResource {
        iface: revision.iface().to_string(),
        fingerprint: revision.fingerprint().to_string(),
        resource: zenkey::implementation::resource_name(r),
        member: Member::Type.as_str().to_owned(),
        values: values.clone(),
    };
    crate::model::frame::applied_rendering(
        key,
        Some(resource),
        declared,
        &frame.layout,
        &frame.applied,
        size,
        epoch,
    )
    .0
}

/// How many delivered samples a [`Watch`] holds for its reader before it
/// counts the rest as lagged.
pub const WATCH_BUFFER: usize = 4096;

/// What each heartbeat confirmed of a watched collection, as it comes.
pub type Confirmations = tokio::sync::mpsc::Receiver<crate::report::WatchConfirmation>;

/// A subscription through a tool's consumer, delivering rendered samples.
/// Dropping it undeclares it.
pub struct Watch {
    sub: zenkey::consumer::Subscription,
    rx: tokio::sync::mpsc::Receiver<WatchSample>,
    /// What each heartbeat confirmed (#978's F2), apart from the samples.
    confirmations: Option<Confirmations>,
    lagged: Arc<AtomicU64>,
    selectors: Vec<String>,
}

/// Subscribes to `r` across `target` (R1: at once, without presence), the
/// values given bound as R2 bindings and every other parameter a wildcard.
/// Each delivered sample is rendered through `revision` (R4: any revision
/// of the major reads the interface), and so is each one the runtime
/// refused as undecodable (core §7.5, §7.6): a row of its own, its
/// refusal named, never dropped silently (observer §7.3).
pub async fn watch(
    session: &Session,
    revision: &Revision,
    target: &Target,
    r: &Resource,
    values: &Bindings,
) -> Result<Watch> {
    watch_in(session, revision, target, r, values, Epoch::Assumed).await
}

/// [`watch`], a packed record's `time` fields read under `epoch`, the epoch
/// in force for the target (core §8.6).
pub async fn watch_in(
    session: &Session,
    revision: &Revision,
    target: &Target,
    r: &Resource,
    values: &Bindings,
    epoch: impl Into<Dating>,
) -> Result<Watch> {
    watch_across(
        session,
        revision,
        target,
        r,
        values,
        epoch,
        WatchReads::default(),
        &crate::model::deployment::Catalogs::default(),
    )
    .await
}

/// A tool's consumer as its subscriptions read an owner (#1146): through
/// `catalogs`, the ones the tool was given (core §8.6), each read the
/// subscription makes waiting `timeout`, the tool's (§8.1: a re-read of a
/// diverged collection, and the read of an owner's descriptor for the
/// catalog it names); and, `across` a constrained face, where no
/// descriptor crosses (§8.5), presence unavailable, so the last catalog
/// given is the deployment's word and no descriptor is read
/// (`freshness.v2` §2.5). It is handed every arrival, never core §4.3's
/// consumer rule: a tool shows what arrived, and its merge orders it
/// (observer §4.1).
pub(crate) fn tool_consumer(
    consumer: zenkey::consumer::Consumer,
    timeout: Option<Duration>,
    across: bool,
    catalogs: &crate::model::deployment::Catalogs,
) -> zenkey::consumer::Consumer {
    let consumer = consumer
        .with_every_arrival()
        .with_catalogs(catalogs.held().iter().cloned());
    // `None`: each read keeps the runtime's own default, never one taken
    // from the other's constant (review-bot on #1169).
    let consumer = match timeout {
        Some(t) => consumer
            .with_reread_timeout(t)
            .with_owner_catalog_timeout(t),
        None => consumer,
    };
    if across {
        consumer.with_presence(zenkey::consumer::Presence::Unavailable)
    } else {
        consumer
    }
}

/// How [`watch_across`]'s subscription reads its target's owner (#990 V8,
/// #1146).
#[derive(Debug, Clone, Copy)]
pub struct WatchReads<'a> {
    /// The face the target sits across: the consumer's reads floored at
    /// its reply timeout, and where it says `arq = false` each subscriber
    /// with a horizon declared again after two horizons of silence
    /// (`zenkey::consumer::Consumer::across`, core §8.5). `None`: no face.
    pub far: Option<&'a zenkey_model::link::FarSide>,
    /// The operator's word that the owner sits across a constrained face,
    /// where presence and descriptors do not cross (a tool's
    /// `--across-face`; core §8.5): an owner heartbeat's groups are read
    /// at once through the last catalog given, the deployment's word, and
    /// no descriptor is read (core §8.6; `freshness.v2` §2.5).
    pub across_face: bool,
    /// How long each read the subscription makes waits (core §8.1: the
    /// caller's, a tool's `--timeout`): a re-read of a diverged
    /// collection, and the read of an owner's descriptor for the catalog
    /// it names. At least the face's reply timeout across one. `None`:
    /// each keeps the runtime's own default
    /// ([`zenkey::consumer::REREAD_TIMEOUT`],
    /// [`zenkey::consumer::OWNER_CATALOG_TIMEOUT`]).
    pub timeout: Option<Duration>,
    /// The operator's word that this host's clock reads no time to trust
    /// (a tool's `--clock-unknown`): across a face whose policy states
    /// `clocks_agree = true`, no delivery is then read as late, and each
    /// one that carries a time is counted
    /// (`zenkey::consumer::Consumer::set_clock_unknown`; `freshness.v1`
    /// §2.5 and `freshness.v2` §2.5). Without such a face it changes
    /// nothing.
    pub clock_unknown: bool,
}

impl Default for WatchReads<'_> {
    /// No face, the runtime's own timeouts, and a clock it trusts.
    fn default() -> Self {
        Self {
            far: None,
            across_face: false,
            timeout: None,
            clock_unknown: false,
        }
    }
}

/// [`watch_in`] as `reads` says: across the face the target sits across,
/// the owner's descriptors read or not, and every read the subscription
/// makes waiting `reads.timeout` (#990 V8, #1146).
///
/// A watched collection's confirmations come from its provider's heartbeat
/// and from its owner heartbeats alike (`freshness.v2` §2.5, "Both forms";
/// #1110): each group read for the interface is one
/// [`crate::report::WatchConfirmation`], its key the class key and its
/// `group` the group's index. A group is read through `catalogs`, the ones
/// the tool was given (core §8.6): with none, no group is read, and a
/// collection its owner confirms by owner heartbeats alone goes
/// unconfirmed.
#[allow(clippy::too_many_arguments)]
pub async fn watch_across(
    session: &Session,
    revision: &Revision,
    target: &Target,
    r: &Resource,
    values: &Bindings,
    epoch: impl Into<Dating>,
    reads: WatchReads<'_>,
    catalogs: &crate::model::deployment::Catalogs,
) -> Result<Watch> {
    // The epoch in force and its catalog, which a date names (O8).
    let epoch: Dating = epoch.into();
    let name = zenkey::implementation::resource_name(r);
    let address = target.address.as_str();
    let params = r2_params(values)?;
    let (tx, rx) = tokio::sync::mpsc::channel(WATCH_BUFFER);
    let lagged = Arc::new(AtomicU64::new(0));
    // The QoS the resource declares (§2.4), once: every sample is judged
    // against it as it arrives.
    let declared = declared_qos(r);
    let on_refused = {
        let (rev, lag, tx, declared) = (
            revision.clone(),
            Arc::clone(&lagged),
            tx.clone(),
            declared.clone(),
        );
        move |refused: zenkey::consumer::Refused| {
            let sample = refused_sample(&rev, declared.as_ref(), refused, epoch);
            if tx.try_send(sample).is_err() {
                lag.fetch_add(1, Ordering::Relaxed);
            }
        }
    };
    let consumer = zenkey::consumer::Consumer::for_tool(
        session,
        revision.shared_contract(),
        &[address],
        &params,
    )
    .map_err(|e| runtime("subscribe", address, e))?
    .with_refused(on_refused);
    let consumer = tool_consumer(consumer, reads.timeout, reads.across_face, catalogs);
    let consumer = match reads.far {
        Some(f) => consumer.across(f),
        None => consumer,
    };
    consumer.set_clock_unknown(reads.clock_unknown);
    let selectors = consumer
        .selectors(&name)
        .map_err(|e| runtime("subscribe", address, e))?
        .iter()
        .map(|k| k.as_str().to_owned())
        .collect();
    let (rev, lag, res) = (revision.clone(), Arc::clone(&lagged), r.clone());
    let (ctx, confirmations) = tokio::sync::mpsc::channel(WATCH_BUFFER);
    let covered = revision.iface().clone();
    let on_confirm = move |h: zenkey::consumer::HeartbeatRead| {
        use zenkey::consumer::HeartbeatSection;
        let (confirmed, diverged, absent, late) = match h.section {
            HeartbeatSection::Confirmed(keys) => (keys, false, false, false),
            HeartbeatSection::Diverged => (Vec::new(), true, false, false),
            HeartbeatSection::Absent => (Vec::new(), false, true, false),
            HeartbeatSection::Late => (Vec::new(), false, false, true),
        };
        let (system, service) = (h.provider.system.as_str(), h.provider.service.as_str());
        let _ = ctx.try_send(crate::report::WatchConfirmation {
            // An owner heartbeat's group rode its class's key (core §7.5).
            key: match h.group {
                Some(g) => zenkey_model::heartbeat::owner_key(system, service, g.class),
                None => zenkey_model::heartbeat::key(system, service, &covered),
            },
            group: h.group.map(|g| g.index),
            provider: h.provider.to_string(),
            heartbeat: InbandStamp::from(h.heartbeat),
            confirmed,
            lost: h.lost,
            diverged,
            absent,
            late,
        });
    };
    let sub = consumer
        .subscribe_heartbeats(
            &name,
            move |d: zenkey::consumer::Delivery| {
                let key = d.sample.key_expr().as_str().to_owned();
                let rendered = (d.sample.kind() == SampleKind::Put).then(|| match &d.frame {
                    Some(f) => frame_payload(
                        &rev,
                        &res,
                        &key,
                        &d.values,
                        f,
                        d.sample.payload().len(),
                        epoch,
                    ),
                    None => payload(
                        &rev,
                        &key,
                        &d.sample,
                        Member::Type,
                        d.inband.zip(d.tag),
                        epoch,
                    ),
                });
                let occurred = d
                    .occurred
                    .zip(d.inband)
                    .map(|(t, s)| crate::model::occurrence::words(t, s, epoch.epoch.given()));
                let late = d.late;
                let mut sample = watch_sample(
                    &rev,
                    declared.as_ref(),
                    &d.provider,
                    d.values,
                    &d.sample,
                    d.inband,
                    rendered.map(|p| (p, None)),
                );
                sample.occurred = occurred;
                // Across a face whose clocks agree, a value that arrived
                // late is shown as late, never as current (freshness.v1
                // §5).
                sample.late = late;
                if tx.try_send(sample).is_err() {
                    lag.fetch_add(1, Ordering::Relaxed);
                }
            },
            on_confirm,
        )
        .await
        .map_err(|e| runtime("subscribe", address, e))?;
    Ok(Watch {
        sub,
        rx,
        confirmations: Some(confirmations),
        lagged,
        selectors,
    })
}

/// One sample as a watch's row: a put's `rendered` payload judged against
/// its type (an undecodable one's refusal given, which stands whatever the
/// rendering read), its attachment, its stamps, and the QoS it rode
/// against `declared`; `None` for a delete.
fn watch_sample(
    rev: &Revision,
    declared: Option<&crate::report::QosAxes>,
    provider: &Addr,
    values: Bindings,
    sample: &Sample,
    inband: Option<zenkey_model::wire::Stamp>,
    rendered: Option<(crate::report::PayloadRendering, Option<String>)>,
) -> WatchSample {
    let key = sample.key_expr().as_str().to_owned();
    let event = match rendered {
        None => WatchEvent::Delete,
        Some((rendered, refused)) => {
            let attachment = sample.attachment().map(|a| a.to_bytes());
            let conformance = sample_conformance(
                rev,
                &rendered,
                &sample.payload().to_bytes(),
                attachment.as_deref(),
            );
            let conformance = match refused {
                Some(reason) if !matches!(conformance, Conformance::Undecodable { .. }) => {
                    Conformance::Undecodable {
                        declared: declared_name(&rendered.rendered),
                        reason,
                    }
                }
                _ => conformance,
            };
            WatchEvent::Put {
                conformance,
                payload: Box::new(rendered),
                attachment: attachment
                    .map(|a| Box::new(render_with(rev, &key, Member::Attachment, None, &a))),
            }
        }
    };
    let observed = observed_qos(
        sample.priority(),
        sample.congestion_control(),
        sample.express(),
    );
    WatchSample {
        provider: provider.to_string(),
        inband: inband.map(InbandStamp::from),
        occurred: None,
        timestamp: sample.timestamp().map(stamp),
        qos_mismatch: declared.and_then(|declared| qos_mismatch(declared, &observed)),
        late: false,
        key,
        values,
        event,
    }
}

/// A sample the runtime refused as undecodable (core §7.5, §7.6), as a
/// watch's row: its payload rendered through `rev` as the type it does not
/// decode as (a refused envelope's reason, a packed record's layout's), and
/// the runtime's refusal named where that rendering read it otherwise.
fn refused_sample(
    rev: &Revision,
    declared: Option<&crate::report::QosAxes>,
    refused: zenkey::consumer::Refused,
    epoch: Dating,
) -> WatchSample {
    use zenkey::inband::Read;
    let sample = refused.read.sample();
    let key = sample.key_expr().as_str().to_owned();
    let rendered = match &refused.read {
        // An envelope's record, its layout's refusal read under CH's tag.
        Read::Enveloped { sample, stamp, tag } => {
            render_record(rev, &key, &sample.payload().to_bytes(), *stamp, *tag, epoch)
        }
        // A refused envelope, or a packed record in none: read as it
        // arrived, under its own Encoding.
        Read::Refused { sample, .. } | Read::Plain(sample) => render_with(
            rev,
            &key,
            Member::Type,
            Some(&sample.encoding().to_string()),
            &sample.payload().to_bytes(),
        ),
        // A frame its layout refused, or on a resource with no `frame`
        // table (core §7.7): its body read as a frame, the refusal named.
        Read::Framed { sample, stamp, tag } => {
            render_frame(rev, &key, &sample.payload().to_bytes(), *stamp, *tag, epoch)
        }
        // A heartbeat where a record was read (core §7.5's form 6; #978's
        // F2): its body, never decoded as the resource's type.
        Read::Heartbeat { sample, .. } => crate::report::PayloadRendering {
            key: key.clone(),
            size: sample.payload().len(),
            resource: None,
            rendered: crate::report::Rendered::Undecodable {
                declared: crate::model::inband::heartbeat_declared(&key),
                reason: crate::model::inband::HEARTBEAT_AS_RECORD.to_owned(),
            },
        },
        // A snapshot's page heard on a subscription (#977's E2): no
        // owner's answer, its entries a GET's reader's alone.
        Read::Snapshot { sample, .. } => crate::report::PayloadRendering {
            key: key.clone(),
            size: sample.payload().len(),
            resource: None,
            rendered: crate::report::Rendered::Undecodable {
                declared: "zk2c snapshot".to_owned(),
                reason: zenkey::inband::SNAPSHOT_AS_RECORD.to_owned(),
            },
        },
    };
    watch_sample(
        rev,
        declared,
        &refused.provider,
        refused.values,
        sample,
        refused.read.stamp(),
        Some((rendered, Some(refused.why.reason()))),
    )
}

/// The type a rendering names, for a refusal it did not read itself.
fn declared_name(r: &crate::report::Rendered) -> String {
    use crate::report::Rendered;
    match r {
        Rendered::Value { declared, .. } | Rendered::Undecodable { declared, .. } => {
            declared.clone()
        }
        Rendered::Opaque { media_type } => media_type.clone(),
        Rendered::Structural { .. } => crate::model::inband::ENVELOPE.to_owned(),
    }
}

impl Watch {
    /// The next delivered sample; `None` once the subscription is gone.
    pub async fn next(&mut self) -> Option<WatchSample> {
        self.rx.recv().await
    }

    /// What each heartbeat confirmed of the collection watched (#978's
    /// F2), taken once, so a reader awaits it beside [`Watch::next`]: each
    /// `recv` is the next confirmation, `None` once the subscription is
    /// gone. A resource that is no collection has none.
    pub fn take_confirmations(&mut self) -> Option<Confirmations> {
        self.confirmations.take()
    }

    /// Samples put on a wildcard key and discarded by rule (R6).
    pub fn discarded(&self) -> u64 {
        self.sub.discarded()
    }

    /// Samples on a concrete key that did not resolve: not a zk2 data key,
    /// another interface or an unbound provider, or no template position
    /// of the resource (#671). A mismatch between the bus and the contract,
    /// not R6's rule, and counted apart from it (O6).
    pub fn unresolved(&self) -> u64 {
        self.sub.unresolved()
    }

    /// Samples and heartbeats that arrived late across a face whose policy
    /// states `clocks_agree = true`, and confirmed nothing (`freshness.v1`
    /// §2.5; `Subscription::deliveries_late`). Zero across any other face.
    pub fn late(&self) -> u64 {
        self.sub.deliveries_late()
    }

    /// Samples and heartbeats that carried a time while this reader could
    /// not trust its own clock, each read as arrived
    /// (`Subscription::deliveries_read_untrusted`).
    pub fn read_untrusted(&self) -> u64 {
        self.sub.deliveries_read_untrusted()
    }

    /// Samples dropped because the reader fell [`WATCH_BUFFER`] behind.
    pub fn lagged(&self) -> u64 {
        self.lagged.load(Ordering::Relaxed)
    }

    /// The key expressions subscribed, base-relative.
    pub fn selectors(&self) -> &[String] {
        &self.selectors
    }

    /// The runtime's subscription under it: each member's last delivery on
    /// this host's monotonic clock, and each stamping clock's offset at
    /// receipt (`freshness.v1` §2.5, §2.6). It records every delivery in
    /// zenoh's callback, so a reader that fell behind ([`Watch::lagged`])
    /// does not make its record incomplete.
    pub fn subscription(&self) -> &zenkey::consumer::Subscription {
        &self.sub
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A resolved key's read is its own member's (#614, FL8a): the owner
    /// the key names, the revision the lens resolved it through, its
    /// resource, and every template value — so S4's GET is put on that one
    /// key ([`all_bound`]), never on the resource's pattern.
    #[test]
    fn a_resolved_keys_read_names_its_one_member() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/zk2/tcgui");
        let (set, _) = crate::model::catalog::ContractSet::load_path(&dir);
        let lens = crate::model::lens::Lens::new("", None, &set).offline(&set);
        let key = "zk2/host-a/tc/tc.netif.v1/state/interfaces/default/eth0";
        let resolved = lens.resolve(key).resolved.expect("resolves offline");
        let read = StateRead::from_resolved(&resolved, Duration::from_secs(2));
        assert_eq!(read.owner.to_string(), "host-a/tc");
        assert_eq!(read.revision.iface().to_string(), "tc.netif.v1");
        assert_eq!(
            zenkey::implementation::resource_name(read.resource),
            "state/interfaces/{ns}/{iface}"
        );
        assert_eq!(read.values.get("iface"), Some(&vec!["eth0".to_owned()]));
        assert!(all_bound(read.resource, read.values), "one member");
        assert_eq!(
            member_key(read.owner, read.revision, read.resource, read.values).expect("a key"),
            key
        );
        assert_eq!(read.timeout, Duration::from_secs(2));
    }
}
