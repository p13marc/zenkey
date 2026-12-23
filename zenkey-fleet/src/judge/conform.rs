//! zk2's `check conform` (#703): one service against the contract revision
//! it claims, one verdict per case, decided from values.
//!
//! **Session-free.** [`judge`] reads a [`ConformObservation`] that
//! [`crate::bus::conform`] gathered. Each case asks whether the service
//! breaks one rule, so its finding is the yes (`docs/zk2/tooling-guide.md`
//! §1); see [`CaseId`] for the cases and the sections they read.
//!
//! **Silence is never a pass, and rarely a violation.** A resource nothing
//! was heard from in the window is unobservable, not unserved: a stream
//! with nothing to say, a state member not yet written, an event the
//! contract calls rare. The one silence that is a violation is an
//! operation's while its service holds its tokens: every call that reaches
//! an owner's queryable MUST get a value or an envelope (O3) — and even
//! then the finding names the access control that returns empty too (O5).
//!
//! **What a case judged is what arrived.** A subscription keeps at most
//! [`crate::bus::conform::SAMPLE_CAP`] samples per resource; the evidence
//! says how many it judged of how many delivered.
//!
//! **A population is bounded from below until a reading is complete**
//! (core §2.7, 0.24; #735). The `budget` case counts a templated state's
//! live members against its bound in this instance, from the owner's GET;
//! `budget-window` a templated stream's or event's, over the window; and
//! `rate` an event's occurrences per member — all through
//! `zenkey_model::budget`. More than the bound, from any reading, is the
//! finding. Within it is clean only after a complete reading: a GET that
//! ran to its final reply, or a window of a whole liveness span that lost
//! no delivery while the owner held its instance token throughout
//! ([`crate::bus::conform::WindowPresence`]); otherwise unobservable.
//!
//! **"Lost no delivery" is established, never assumed** (core §2.7, 0.25;
//! #740): this run's reader lost nothing (no lag, nothing past the arrival
//! cap), its receive path never stalled — its session's transports held
//! and its ticker never stopped beyond the bound, over the window and the
//! watch after it (0.27, #753) — and the resource is `reliable` with
//! `block`, which no router queue drops — by
//! `zenkey_model::budget::lossless`, from the contract in hand. A best-effort or `drop` resource's window is never lossless, and
//! its case says which QoS. The run's subscriptions detect no misses, so
//! that input is always "not used". The owner must stay present a lease
//! (and the reply timeout) past the window's end, and a window counts its
//! span from its declaration plus the reply timeout. The `rate` case's
//! clean pole reads all three.

use std::collections::{BTreeMap, BTreeSet};
use std::time::SystemTime;

use zenkey_model::authoring::Kind;
use zenkey_model::budget::{self, Bound, Occurrences, Reading, Window};
use zenkey_model::contract::{Body, Fanout, Resource};
use zenkey_model::freshness::{
    self as fresh, ClockMeasure, ClockTrust, Horizon, Judged, Observation, Reason, Reply, StampAge,
    Verdict,
};
use zenkey_model::schema::TypeId;

use crate::bus::conform::{
    Arrival, ConfigProbe, ConformObservation, FanoutSeen, Heard, OpObserved, ProbeExpect,
    ProbeOutcome,
};
use crate::judge::common::s1_premise;
use crate::judge::doctor::AdminSpace;
use crate::model::catalog::{ContractState, Revision, zid_value};
use crate::model::lens::conformance;
use crate::report::{
    CaseId, ConfigActAnswer, ConfigPremise, ConformCase, ConformReport, Conformance,
    HealthAnswerToken, HealthVerdict, OperationAnswer, OperationReport, PayloadRendering,
    PresenceAttribution, Stamp, StateReport, StateValue, WatchEvent,
};

/// Every case `obs` supports, in [`CaseId::ALL`] order per resource.
pub fn judge(obs: &ConformObservation) -> ConformReport {
    let mut report = ConformReport {
        address: obs.address.to_string(),
        iface: obs.iface.to_string(),
        fingerprint: None,
        namespace: obs.namespace.clone(),
        window_s: obs.spec.window.as_secs_f64(),
        asked: Vec::new(),
        cases: Vec::new(),
        unobservable: None,
    };
    if let Ok(o) = &obs.presence {
        report.asked.push(o.selector.clone());
    }
    let whole = |mut report: ConformReport, why: String| {
        report.cases.push(ConformCase::unobservable(
            CaseId::ContractServed,
            obs.iface.to_string(),
            why.clone(),
        ));
        report.cases.extend(health_cases(obs));
        report.cases.extend(config_cases(obs));
        report.cases.extend(alarm_cases(obs));
        report.cases.extend(telemetry_cases(obs));
        report.cases.extend(desired_cases(obs));
        report.cases.extend(redundancy_cases(obs));
        report.unobservable = Some(why);
        report
    };
    // The service, present and describing itself.
    match &obs.presence {
        Err(e) => return whole(report, format!("the presence read could not be made: {e}")),
        Ok(o) if o.tokens.is_empty() => {
            let why = if o.complete {
                format!(
                    "no token of {} visible to this reader (`{}`): the service is not running \
                     here, or access control refuses this reader its presence (0.8) — nothing \
                     to judge",
                    obs.address, o.selector
                )
            } else {
                format!(
                    "the read of `{}` {} with no token: possibly incomplete",
                    o.selector,
                    o.incomplete_reason("ended at its timeout")
                        .unwrap_or_default()
                )
            };
            return whole(report, why);
        }
        Ok(_) => {}
    }
    let fp = match obs.claimed() {
        Ok(fp) => fp,
        Err(why) => {
            return whole(
                report,
                format!(
                    "{why}: the suite tests a revision the service claims, and it claims none \
                     to test"
                ),
            );
        }
    };
    report.fingerprint = Some(fp.to_string());
    if let Some(p) = &obs.asked_fp
        && !fp.hex().to_string().starts_with(p.as_str())
    {
        return whole(
            report,
            format!(
                "{} claims {} at {fp}, not the revision asked ({p}): the suite tests the \
                 revision a service claims",
                obs.address, obs.iface
            ),
        );
    }
    report.cases.push(contract_served(obs, &fp.to_string()));
    let Some(rev) = &obs.revision else {
        report.unobservable = Some(format!(
            "{} {fp} is in hand neither from its holders nor from --contracts: there is nothing \
             to judge the resources against",
            obs.iface
        ));
        report.cases.extend(health_cases(obs));
        report.cases.extend(config_cases(obs));
        report.cases.extend(alarm_cases(obs));
        report.cases.extend(telemetry_cases(obs));
        report.cases.extend(desired_cases(obs));
        report.cases.extend(redundancy_cases(obs));
        return report;
    };
    let owners: BTreeSet<String> = match &obs.presence {
        Ok(o) => o
            .descriptors
            .iter()
            .flatten()
            .filter_map(|(_, r)| r.descriptor())
            .filter_map(|d| d.meta.get("zid").and_then(|z| z.as_str()))
            .map(zid_value)
            .collect(),
        Err(_) => BTreeSet::new(),
    };
    let mut exposed = obs.exposed();
    exposed.sort_by_key(|r| zenkey::implementation::resource_name(r));
    let present = matches!(&obs.presence, Ok(o) if !o.tokens.is_empty());
    let clocks = clock_offsets(obs);
    for r in exposed {
        let name = zenkey::implementation::resource_name(r);
        if r.kind == Kind::Operation {
            match obs.calls.get(&name) {
                None | Some(OpObserved::NotCalled) => {
                    let why = "not idempotent: each call is a write, which this suite makes \
                               only under --i-know";
                    report
                        .cases
                        .push(ConformCase::not_asked(CaseId::Operation, &name, why));
                    if forbids_fanout(r) {
                        report.cases.push(ConformCase::not_asked(
                            CaseId::FanoutRefused,
                            &name,
                            why,
                        ));
                    }
                }
                Some(OpObserved::Called { call, fanout }) => {
                    if let Ok(c) = call {
                        report.asked.extend(c.selectors.iter().cloned());
                    }
                    report
                        .cases
                        .push(operation(obs, rev, &name, call.as_deref(), present));
                    if let Some(f) = fanout {
                        if let Ok(seen) = f {
                            report.asked.push(seen.selector.clone());
                        }
                        report.cases.push(fanout_refused(
                            &name,
                            f.as_ref(),
                            present,
                            obs.spec.calls_granted,
                        ));
                    }
                }
            }
            report.cases.extend(budget_case(obs, r, &name, None, None));
            continue;
        }
        let heard = obs.heard.get(&name);
        let get = obs.gets.get(&name);
        if let Some(Ok(h)) = heard {
            report.asked.extend(h.selectors.iter().cloned());
        }
        if let Some(Ok(g)) = get {
            report.asked.extend(g.selectors.iter().cloned());
        }
        report
            .cases
            .push(resource_served(obs, r, &name, heard, get));
        report.cases.push(payload_type(rev, r, &name, heard, get));
        report.cases.push(qos(&name, heard));
        if r.kind == Kind::State {
            let table = crate::model::inband::on_the_table(rev.contract(), r);
            report.cases.push(state_stamp(
                &name,
                &owners,
                obs.admin.as_ref(),
                heard,
                get,
                table,
            ));
            report.cases.push(state_get(&name, get, table));
        }
        report
            .cases
            .push(freshness(obs, r, &name, heard, get, &clocks));
        report.cases.extend(budget_case(obs, r, &name, heard, get));
        report.cases.extend(rate_case(obs, r, &name, heard));
    }
    report.cases.extend(health_cases(obs));
    report.cases.extend(config_cases(obs));
    report.cases.extend(alarm_cases(obs));
    report.cases.extend(telemetry_cases(obs));
    report.cases.extend(timing_cases(obs));
    report.cases.extend(desired_cases(obs));
    report.cases.extend(redundancy_cases(obs));
    if let Some(r) = &obs.redundancy {
        report
            .asked
            .extend(r.probes.iter().flatten().map(|p| p.selector.clone()));
    }
    if let Some(t) = &obs.telemetry {
        report.asked.extend(t.asked.iter().cloned());
    }
    if let Some(t) = &obs.timing {
        report.asked.extend(t.asked.iter().cloned());
    }
    let mut seen = BTreeSet::new();
    report.asked.retain(|s| seen.insert(s.clone()));
    report
}

/// The value each instance exposing `name` states for its bound, or none:
/// one entry per descriptor that exposes it (§2.7, §3.3).
fn stated(obs: &ConformObservation, name: &str) -> Vec<Option<u64>> {
    let (Ok(o), Some(rev)) = (&obs.presence, &obs.revision) else {
        return Vec::new();
    };
    let want = obs.iface.to_string();
    o.descriptors
        .iter()
        .flatten()
        .filter_map(|(_, read)| read.descriptor())
        .filter(|d| {
            d.exposed(rev.contract()).is_some_and(|rs| {
                rs.iter()
                    .any(|r| zenkey::implementation::resource_name(r) == name)
            })
        })
        .map(|d| {
            d.interfaces
                .iter()
                .find(|e| e.iface == want)
                .and_then(|e| e.cardinality.get(name).copied())
        })
        .collect()
}

/// "its bound of 8 (the descriptor's)": the bound, and whose it is.
fn bound_words(r: &Resource, b: Bound) -> String {
    match (b, r.cardinality) {
        (Bound::Of(n), Some(c)) if n < c => {
            format!("its bound of {n} (its descriptor's; the contract's is {c})")
        }
        (Bound::Of(n), _) => format!("its bound of {n} (the contract's)"),
        (other, _) => format!("its bound, {other}"),
    }
}

/// A period as a reader says it.
fn period_words(d: std::time::Duration) -> String {
    match d.as_secs() {
        60 => "a minute".to_owned(),
        3600 => "an hour".to_owned(),
        s if s % 86_400 == 0 => format!("{} d", s / 86_400),
        s if s % 3600 == 0 => format!("{} h", s / 3600),
        s => format!("{s} s"),
    }
}

/// An event's member is its key without its occurrence chunk (§2.6, §2.7); any
/// other key is its own member.
fn member_of(kind: Kind, key: &str) -> &str {
    match (kind, key.rsplit_once('/')) {
        (Kind::Event, Some((member, _occurrence))) => member,
        _ => key,
    }
}

/// Whether `key` is a member of `r` (§2.2: match, then rank): a key a more
/// specific template of the same kind token wins is that template's, never
/// `r`'s, though `r`'s selector reaches it. Without a contract, every key
/// is taken as `r`'s.
fn resolves_to(
    contract: Option<&zenkey_model::contract::Contract>,
    r: &Resource,
    key: &str,
) -> bool {
    let Some(contract) = contract else {
        return true;
    };
    let Ok(zenkey_model::grammar::ZkKey::Data { kind, resource, .. }) =
        zenkey_model::grammar::parse(key)
    else {
        return false;
    };
    let candidates: Vec<&Resource> = contract
        .resources
        .iter()
        .filter(|x| x.token == kind)
        .collect();
    let refs: Vec<&str> = crate::model::lens::template_chunks(kind, &resource)
        .iter()
        .map(String::as_str)
        .collect();
    zenkey_model::template::resolve(candidates.iter().map(|x| &x.template), &refs).is_some_and(
        |(i, _)| candidates[i].token == r.token && candidates[i].template == r.template,
    )
}

/// Each member of `r` a window heard, with the instants of its puts on this
/// host's receive clock, which every member shares (§2.7).
fn members_heard(
    contract: Option<&zenkey_model::contract::Contract>,
    r: &Resource,
    h: &Heard,
) -> BTreeMap<String, Vec<std::time::Duration>> {
    let mut out: BTreeMap<String, Vec<std::time::Duration>> = BTreeMap::new();
    for (key, arrivals) in h
        .arrivals
        .iter()
        .filter(|(k, _)| resolves_to(contract, r, k))
    {
        out.entry(member_of(r.kind, key).to_owned())
            .or_default()
            .extend(arrivals.iter().map(|a| a.at));
    }
    out
}

/// One member's occurrences as instants (§2.7, "Spans"): between their
/// stamps when every one carries a stamp of one clock, else on this host's
/// receive clock, where transit can shorten a span.
fn occurrence_instants(arrivals: &[&Arrival]) -> Vec<std::time::Duration> {
    let stamped: Option<Vec<(String, SystemTime)>> = arrivals
        .iter()
        .map(|a| {
            let s = a.stamp.as_ref()?;
            Some((zid_value(&s.clock), stamp_time(s)?))
        })
        .collect();
    if let Some(stamped) = stamped
        && let Some((clock, _)) = stamped.first()
        && stamped.iter().all(|(c, _)| c == clock)
        && let Some(origin) = stamped.iter().map(|(_, t)| *t).min()
    {
        return stamped
            .iter()
            .map(|(_, t)| t.duration_since(origin).unwrap_or_default())
            .collect();
    }
    arrivals.iter().map(|a| a.at).collect()
}

/// "Lost no delivery" for a window over `r` (core §2.7, 0.25): what this
/// run's reader lost, whether its receive path stalled (0.27), the misses
/// its subscription detected (none: it detects none), and the resource's
/// declared QoS, by `zenkey_model::budget::lossless`.
fn window_loss(obs: &ConformObservation, r: &Resource, h: &Heard) -> (budget::LossReason, u64) {
    let lost = h.lagged + h.arrivals_capped;
    let reason = budget::delivery_of(r, lost, reader_stall(obs), h.misses_detected)
        .map_or(budget::LossReason::ReaderLost, |d| budget::lossless(&d));
    (reason, lost)
}

/// What this run's reader saw of its own receive path over the window and
/// the watch after it (core §2.7, 0.27), against the deployment's bound. A
/// reader that was not watched, or whose watch could not be made, is taken
/// as stalled: its window is never lossless, and [`stall_words`] says why.
fn reader_stall(obs: &ConformObservation) -> budget::ReaderStall {
    let bound = obs.spec.stall_bound();
    match &obs.reader_stall {
        Some(Ok(seen)) => budget::ReaderStall {
            gap: seen.gap,
            bound,
            transport_closed: seen.transports_closed > 0,
        },
        _ => budget::ReaderStall {
            gap: std::time::Duration::MAX,
            bound,
            transport_closed: false,
        },
    }
}

/// Why this run's reader is taken as stalled (core §2.7, 0.27), as it says
/// it: its own transport closed, its process stopped beyond the bound, or
/// its receive path was not watched.
fn stall_words(obs: &ConformObservation) -> String {
    let bound = obs.spec.stall_bound().as_secs_f64();
    match &obs.reader_stall {
        Some(Ok(s)) if s.transports_closed > 0 => format!(
            "this run's session saw {} of its own transport(s) close over the window and the \
             {:.1}s watch after it: a router that gives up on a reader drops what it held for \
             it, and the reader sees the owner's token withdrawn only if it had received it",
            s.transports_closed,
            obs.spec.presence_tail().as_secs_f64()
        ),
        Some(Ok(s)) => format!(
            "this run's process stalled {:.2}s, longer than the {bound:.2}s a router waits on a \
             reader before it closes the transport (wait_before_close, or the lease less one \
             keep-alive: --wait-before-close and --lease)",
            s.gap.as_secs_f64()
        ),
        Some(Err(e)) => format!("this run could not watch its own receive path: {e}"),
        None => "this run did not watch its own receive path".to_owned(),
    }
}

/// Why a window is not shown lossless, as a reader says it (core §2.7,
/// 0.25, 0.27): the reader's own loss or stall, a detected miss, or the QoS
/// named.
fn loss_words(
    obs: &ConformObservation,
    r: &Resource,
    reason: budget::LossReason,
    lost: u64,
    h: &Heard,
) -> String {
    let declared = matches!(&r.body, Body::Data(d)
        if d.history.as_ref().is_some_and(|x| x.miss_detection_ms.is_some()));
    let unused = if declared && h.misses_detected.is_none() {
        "; it declares miss detection, which this run's subscription does not use, and which \
         could show a loss, never none"
    } else {
        ""
    };
    match reason {
        budget::LossReason::ReaderLost => {
            format!("this run lost {lost} delivery(ies)")
        }
        budget::LossReason::ReaderStalled => stall_words(obs),
        budget::LossReason::MissesDetected => format!(
            "the subscription detected {} missed sample(s)",
            h.misses_detected.unwrap_or(0)
        ),
        budget::LossReason::BestEffort => format!(
            "best-effort: a dropped sample leaves no trace, so no window of it is lossless{unused}"
        ),
        budget::LossReason::CongestionDrop => format!(
            "reliable with congestion drop: a full queue drops a sample and leaves no trace, so \
             no window of it is lossless{unused}"
        ),
        budget::LossReason::ReliableBlock => "lossless".to_owned(),
    }
}

/// Why the owner was not present throughout a window and the watch after
/// it (core §2.7, 0.25; observer §5.2), as a reader says it.
fn absence_words(obs: &ConformObservation) -> String {
    let tail = obs.spec.presence_tail();
    match &obs.window_presence {
        Some(Ok(p)) if !p.complete => format!(
            "the read of its instance tokens {}",
            crate::model::catalog::incomplete_reason(
                false,
                p.cut_off_during,
                "ended at its timeout"
            )
            .unwrap_or_default()
        ),
        Some(Ok(p)) if p.held.is_empty() => {
            "no instance token of it was visible when the window opened".to_owned()
        }
        Some(Ok(p)) if !p.gone.is_empty() => format!(
            "{} of its instance token(s) went while the window listened or within {:.1}s after",
            p.gone.len(),
            p.tail.as_secs_f64()
        ),
        Some(Ok(p)) => format!(
            "its instance tokens were watched {:.1}s past the window's end, short of the longer \
             of the lease and wait_before_close, and the reply timeout ({:.1}s): a path that \
             failed in the window's last lease would not have shown yet",
            p.tail.as_secs_f64(),
            tail.as_secs_f64()
        ),
        Some(Err(e)) => format!("its presence could not be watched: {e}"),
        None => "its presence was not watched".to_owned(),
    }
}

/// Whether the owner was present throughout the window and the watch after
/// it (core §2.7, 0.25; observer §5.2).
fn present_throughout(obs: &ConformObservation) -> bool {
    match &obs.window_presence {
        Some(Ok(p)) => p.throughout(obs.spec.presence_tail()),
        _ => false,
    }
}

/// §2.7: a templated resource's live members against its bound in this
/// instance — `budget`, from the owner's GET, for a state; `budget-window`,
/// from the window, for a stream or an event. `None` for a resource
/// without parameters, which has no bound to keep. An operation's row is a
/// `budget` not asked.
///
/// A window is complete (0.25) when it counted one liveness span past its
/// declaration and the reply timeout, lost no delivery by
/// [`window_loss`], and the owner stayed present until a lease after it.
fn budget_case(
    obs: &ConformObservation,
    r: &Resource,
    name: &str,
    heard: Option<&Result<Heard, String>>,
    get: Option<&Result<StateReport, String>>,
) -> Option<ConformCase> {
    if !r.template.has_params() {
        return None;
    }
    let c = match r.kind {
        Kind::Stream | Kind::Event => CaseId::BudgetWindow,
        Kind::State | Kind::Operation => CaseId::Budget,
    };
    if r.kind == Kind::Operation {
        return Some(ConformCase::not_asked(
            c,
            name,
            "an operation's members are the values its callers name, and no reading of the \
             owner counts them (§2.7)",
        ));
    }
    let contract = obs.revision.as_deref().map(Revision::contract);
    let b = budget::bound_of(r, stated(obs, name));
    let of = bound_words(r, b);
    let retention = budget::retention_of(r);
    let span = budget::liveness(r.kind, retention);
    let live = match span {
        Some(p) if r.kind == Kind::Event => format!(
            "with an occurrence within its retention of {}",
            period_words(p)
        ),
        _ => "heard within one hour".to_owned(),
    };
    let present = present_throughout(obs);
    let mut lost_words = String::new();
    let mut w = obs.spec.window.as_secs_f64();
    let mut counted = w;
    let (reading, capped) = match r.kind {
        Kind::State => match get {
            Some(Ok(g)) => (
                Reading::Get {
                    members: rows(g).filter(|(k, _)| resolves_to(contract, r, k)).count() as u64,
                    complete: obs.gets_complete.get(name).copied().unwrap_or(false),
                },
                String::new(),
            ),
            Some(Err(e)) => {
                return Some(ConformCase::unobservable(
                    c,
                    name,
                    format!("the GET failed: {e}"),
                ));
            }
            None => return Some(ConformCase::unobservable(c, name, "the GET was not made")),
        },
        _ => match heard {
            Some(Ok(h)) => {
                let (loss, lost) = window_loss(obs, r, h);
                lost_words = loss_words(obs, r, loss, lost, h);
                w = h.listened.as_secs_f64();
                let listened = obs.spec.counted(h.listened);
                counted = listened.as_secs_f64();
                (
                    Reading::Window(Window {
                        heard: members_heard(contract, r, h),
                        listened,
                        lossless: loss.is_lossless(),
                        present,
                    }),
                    if h.arrivals_capped > 0 {
                        format!(
                            " ({} put(s) past the {} this run keeps not counted)",
                            h.arrivals_capped,
                            crate::bus::conform::ARRIVAL_CAP
                        )
                    } else {
                        String::new()
                    },
                )
            }
            Some(Err(e)) => {
                return Some(ConformCase::unobservable(
                    c,
                    name,
                    format!("the subscription failed: {e}"),
                ));
            }
            None => return Some(ConformCase::unobservable(c, name, "not subscribed")),
        },
    };
    let j = budget::population(r.kind, b, retention, &reading);
    let n = j.counted;
    let timeout = obs.spec.timeout.as_secs_f64();
    let need = span.map_or(u64::MAX, |p| {
        (p + obs.spec.timeout).as_secs_f64().ceil() as u64
    });
    Some(match (j.verdict, j.reason) {
        (budget::Verdict::NotAsked, budget::Reason::NoCeiling) => ConformCase::not_asked(
            c,
            name,
            "its bound is the no-ceiling 4294967295: no bound, never a population to budget \
             with (§2.2)",
        ),
        (budget::Verdict::NotAsked, why) => ConformCase::not_asked(c, name, why.as_str()),
        (budget::Verdict::Exceeds, _) => ConformCase::failed(
            c,
            name,
            match &reading {
                Reading::Get { complete, .. } => format!(
                    "{n} member(s) answered with a value by the owner's GET{}, above {of}: an \
                     owner MUST NOT hold more live members than its bound (§2.7)",
                    if *complete {
                        ""
                    } else {
                        ", which did not run to its final reply: a lower bound already above it"
                    }
                ),
                Reading::Window(_) => format!(
                    "{n} member(s) {live} in the {w:.1}s window, above {of}: an owner MUST NOT \
                     hold more live members than its bound, and a lower bound already exceeds \
                     it (§2.7){capped}"
                ),
            },
        ),
        (budget::Verdict::Within, _) => ConformCase::passed(
            c,
            name,
            match &reading {
                Reading::Get { .. } => format!(
                    "{n} member(s) answered with a value by the owner's GET, which ran to its \
                     final reply: within {of} (§2.7)"
                ),
                Reading::Window(_) => format!(
                    "{n} member(s) {live} over a {w:.1}s window, {counted:.1}s of it counted, \
                     at least one liveness span; reliable with block and nothing lost by this \
                     run, which never stalled; the owner present throughout and a lease after: \
                     within {of} (§2.7)"
                ),
            },
        ),
        (budget::Verdict::Unobservable, budget::Reason::Empty) => ConformCase::unobservable(
            c,
            name,
            match &reading {
                Reading::Get { .. } => "the owner's GET answered no member with a value: an \
                                        empty reply set is never a verdict (O5)"
                    .to_owned(),
                Reading::Window(_) => {
                    format!("no member heard in the {w:.1}s window: nothing to count (O5)")
                }
            },
        ),
        (budget::Verdict::Unobservable, budget::Reason::Incomplete) => ConformCase::unobservable(
            c,
            name,
            format!(
                "{n} member(s) answered with a value, within {of}, by a GET that did not run to \
                 its final reply: a member it did not answer may be live (§2.7)"
            ),
        ),
        (budget::Verdict::Unobservable, budget::Reason::WindowTooShort) => {
            ConformCase::unobservable(
                c,
                name,
                format!(
                    "{n} member(s) {live} in the {w:.1}s window, within {of}: a window shows a \
                     population within its bound only after one liveness span, counted from its \
                     declaration plus the {timeout:.1}s reply timeout, so a window of at least \
                     {need} s (`--for {need}`), or --skip budget-window (§2.7){capped}"
                ),
            )
        }
        (budget::Verdict::Unobservable, budget::Reason::Lossy) => ConformCase::unobservable(
            c,
            name,
            format!(
                "{n} member(s) {live} in the {w:.1}s window, within {of}, and the window is not \
                 shown to have lost no delivery: {lost_words} — a member it did not hear may be \
                 live (§2.7){capped}"
            ),
        ),
        (budget::Verdict::Unobservable, budget::Reason::OwnerAbsent) => ConformCase::unobservable(
            c,
            name,
            format!(
                "{n} member(s) {live} in the {w:.1}s window, within {of}, and the owner was not \
                 present throughout and a lease after: {} — a member published while it was \
                 away, or lost to a path that failed, may be live (§2.7)",
                absence_words(obs)
            ),
        ),
        (budget::Verdict::Unobservable, why) => ConformCase::unobservable(c, name, why.as_str()),
    })
}

/// §2.7: an event's occurrences per member, against its declared `rate`.
/// `None` for a resource that is not an event. Kept is clean (0.25) only
/// over a window that counted a whole period, lost no delivery by
/// [`window_loss`], with the owner present until a lease after it.
fn rate_case(
    obs: &ConformObservation,
    r: &Resource,
    name: &str,
    heard: Option<&Result<Heard, String>>,
) -> Option<ConformCase> {
    const C: CaseId = CaseId::Rate;
    if r.kind != Kind::Event {
        return None;
    }
    let contract = obs.revision.as_deref().map(Revision::contract);
    let Some(rate) = budget::rate_of(r) else {
        return Some(ConformCase::not_asked(
            C,
            name,
            "it declares no rate (§2.6)",
        ));
    };
    let h = match heard {
        Some(Ok(h)) => h,
        Some(Err(e)) => {
            return Some(ConformCase::unobservable(
                C,
                name,
                format!("the subscription failed: {e}"),
            ));
        }
        None => return Some(ConformCase::unobservable(C, name, "not subscribed")),
    };
    let mut by_member: BTreeMap<&str, Vec<&Arrival>> = BTreeMap::new();
    for (key, arrivals) in h
        .arrivals
        .iter()
        .filter(|(k, _)| resolves_to(contract, r, k))
    {
        by_member
            .entry(member_of(Kind::Event, key))
            .or_default()
            .extend(arrivals.iter());
    }
    let members: BTreeMap<String, Vec<std::time::Duration>> = by_member
        .iter()
        .map(|(m, a)| ((*m).to_owned(), occurrence_instants(a)))
        .collect();
    let (loss, lost) = window_loss(obs, r, h);
    let listened = obs.spec.counted(h.listened);
    let o = Occurrences {
        listened,
        lossless: loss.is_lossless(),
        present: present_throughout(obs),
        members,
    };
    let (n, period) = rate.limit();
    let period = period_words(period);
    let w = h.listened.as_secs_f64();
    let counted = listened.as_secs_f64();
    let timeout = obs.spec.timeout.as_secs_f64();
    let j = budget::rate(Some(rate), &o);
    Some(match j.reason {
        budget::Reason::RateExceeded => {
            let (member, _) = o
                .members
                .iter()
                .find(|(m, ts)| {
                    let one = Occurrences {
                        members: BTreeMap::from([((*m).clone(), (*ts).clone())]),
                        ..o.clone()
                    };
                    budget::rate(Some(rate), &one).verdict == budget::Verdict::Exceeds
                })
                .expect("an exceeding member");
            ConformCase::failed(
                C,
                name,
                format!(
                    "{} occurrences of {member} within {period}, where its rate {rate} allows \
                     {n}: an owner MUST NOT publish more (§2.7)",
                    j.counted
                ),
            )
        }
        budget::Reason::RateKept => ConformCase::passed(
            C,
            name,
            format!(
                "{} member(s) over a {w:.1}s window, {counted:.1}s of it counted, none with more \
                 than {n} occurrence(s) within {period}; reliable with block and nothing lost by \
                 this run, which never stalled; the owner present throughout and a lease after \
                 ({rate}, §2.7)",
                o.members.len()
            ),
        ),
        budget::Reason::Lossy => ConformCase::unobservable(
            C,
            name,
            format!(
                "the window is not shown to have lost no delivery: {} — an occurrence it did \
                 not hear could exceed {rate} (§2.7)",
                loss_words(obs, r, loss, lost, h)
            ),
        ),
        budget::Reason::WindowTooShort => ConformCase::unobservable(
            C,
            name,
            format!(
                "the {w:.1}s window counts {counted:.1}s from its declaration plus the \
                 {timeout:.1}s reply timeout, short of {period}, {rate}'s period: no excess \
                 heard, and listening at least that long (--for) is what could show the rate \
                 kept (§2.7)"
            ),
        ),
        budget::Reason::OwnerAbsent => ConformCase::unobservable(
            C,
            name,
            format!(
                "the owner was not present throughout the window and a lease after: {} — an \
                 occurrence lost to a path that failed could exceed {rate} (§2.7)",
                absence_words(obs)
            ),
        ),
        budget::Reason::Empty => ConformCase::unobservable(
            C,
            name,
            format!("no occurrence heard in the {w:.1}s window: nothing to count (O5)"),
        ),
        other => ConformCase::unobservable(C, name, other.as_str()),
    })
}

/// `health.v1` (#721, PF) and `health.v2` (#986's Q2), the service read by
/// the major its descriptor lists, `health.v2` where it lists both (v2
/// §2.12): §5's "is this service healthy?" (`health`) and
/// "does its status agree with its checks?" (`health-aggregation`), from
/// the reading taken over the suite's window, its subject the service.
/// Unhealthy or stale, and a break of §2.2 seen in both readings, are the
/// findings: `health.v1`'s own, about the service. A reply's stamp is aged
/// on the operator's word, or against a clock measured on a live put of the
/// same clock — the suite's subscriptions' puts included, since the owner
/// stamps every one with its session's clock. Not asked of a service whose
/// descriptor lists neither major (§2.7). Under `health.v2` a break of §2.2
/// is also the finding from one reading that is one instant (v2 §2.2).
fn health_cases(obs: &ConformObservation) -> [ConformCase; 2] {
    const S: &str = "service";
    fn unseen(c: CaseId, why: String) -> ConformCase {
        ConformCase::unobservable(c, S, why)
    }
    fn not(c: CaseId, why: String) -> ConformCase {
        ConformCase::not_asked(c, S, why)
    }
    let both = |f: fn(CaseId, String) -> ConformCase, why: String| {
        [
            f(CaseId::Health, why.clone()),
            f(CaseId::HealthAggregation, why),
        ]
    };
    let Some(h) = &obs.health else {
        return match &obs.presence {
            Err(e) => both(unseen, format!("the presence read could not be made: {e}")),
            Ok(o) => match crate::model::health::presence_in(o, &obs.address) {
                zenkey_model::health::Presence::Absent => both(
                    not,
                    format!(
                        "no instance token of {} visible to this reader: absent, which is \
                         presence's word, not a level (health.v1 §2.1)",
                        obs.address
                    ),
                ),
                zenkey_model::health::Presence::Present(
                    zenkey_model::health::Listing::NotListed,
                ) => both(
                    not,
                    "its descriptor lists neither health.v1 nor health.v2, so health is not \
                     asked of it (health.v1 §2.7)"
                        .to_owned(),
                ),
                _ => both(
                    unseen,
                    "its presence or its descriptor could not be read: whether it implements \
                     health.v1 or health.v2 cannot be told, and its interface token says nothing \
                     (health.v1 §2.7)"
                        .to_owned(),
                ),
            },
        };
    };
    let mut h = h.clone();
    if let Some(Ok(w)) = &mut h.window {
        for (clock, m) in clock_offsets(obs) {
            w.clocks
                .entry(clock)
                .and_modify(|all| *all = all.merge(m))
                .or_insert(m);
        }
    }
    let report = crate::judge::health::judge(&h);
    let address = obs.address.to_string();
    let Some(row) = report.services.iter().find(|r| r.address == address) else {
        return both(unseen, "the health reading read no row of it".to_owned());
    };
    let hint = |reason: &str| {
        if reason == "clock_untrusted" {
            "; a reply is aged only against a clock trusted to the HLC delta, measured on a live \
             put of the same clock or on the operator's word (--clocks-synced, freshness.v1 §2.6)"
        } else {
            ""
        }
    };
    let level = row
        .level
        .map(|l| format!(", at {}", l.as_str()))
        .unwrap_or_default();
    let health = match row.verdict {
        HealthVerdict::Healthy => ConformCase::passed(
            CaseId::Health,
            S,
            format!("healthy ({}{level}): {}", row.reason, row.says),
        ),
        HealthVerdict::Unhealthy | HealthVerdict::Stale => ConformCase::failed(
            CaseId::Health,
            S,
            format!(
                "{} ({}{level}): {} — {}'s finding about the service (§5); stale is never a \
                 level, and never down",
                row.verdict.as_str(),
                row.reason,
                row.says,
                row.profile.unwrap_or("health.v1"),
            ),
        ),
        HealthVerdict::Unobservable => ConformCase::unobservable(
            CaseId::Health,
            S,
            format!("{} ({}){}", row.says, row.reason, hint(&row.reason)),
        ),
        HealthVerdict::NotAsked => {
            ConformCase::not_asked(CaseId::Health, S, format!("{} ({})", row.says, row.reason))
        }
    };
    let a = &row.agrees;
    let aggregation = match a.answer {
        HealthAnswerToken::Yes => ConformCase::passed(CaseId::HealthAggregation, S, a.says.clone()),
        HealthAnswerToken::No => ConformCase::failed(
            CaseId::HealthAggregation,
            S,
            format!("{} ({} §2.2)", a.says, row.profile.unwrap_or("health.v1")),
        ),
        HealthAnswerToken::Unobservable => ConformCase::unobservable(
            CaseId::HealthAggregation,
            S,
            format!("{} ({}){}", a.says, a.reason, hint(&a.reason)),
        ),
        HealthAnswerToken::NotAsked => ConformCase::not_asked(
            CaseId::HealthAggregation,
            S,
            format!("{} ({})", a.says, a.reason),
        ),
    };
    [health, aggregation]
}

/// `telemetry.v1`'s cases (#819, TC), per metric resource of the interface
/// the service exposes (§2.1): its declaration read from the contract
/// (§2.2), its samples heard in the window by the profile's reader (§2.6),
/// and its pairs' continuity over the window, presence watched throughout
/// (§2.9, §2.10). Every answer is `zenkey_model::telemetry`'s, through the
/// fleet's book.
fn telemetry_cases(obs: &ConformObservation) -> Vec<ConformCase> {
    use crate::judge::telemetry::declaration_says;
    use crate::model::telemetry::{MetricType, invalid_words};
    use zenkey_model::telemetry::Declaration;
    let Some(rev) = &obs.revision else {
        return Vec::new();
    };
    let contract = rev.contract();
    let mut exposed = obs.exposed();
    exposed.sort_by_key(|r| zenkey::implementation::resource_name(r));
    let mut out = Vec::new();
    for r in exposed {
        if let Some(f) = crate::model::telemetry::FrameMetric::of(contract, r) {
            out.extend(frame_cases(
                obs,
                &zenkey::implementation::resource_name(r),
                &f,
            ));
            continue;
        }
        let Some(ty) = MetricType::of(contract, r) else {
            continue;
        };
        let name = zenkey::implementation::resource_name(r);
        let declared = match &ty.declaration {
            Declaration::Invalid(why) => {
                out.push(ConformCase::failed(
                    CaseId::TelemetryDeclaration,
                    &name,
                    format!(
                        "its declaration is invalid: {} — no reader reads its members' kind, \
                         conformance or continuity (telemetry.v1 §2.2)",
                        invalid_words(why)
                    ),
                ));
                let why = "its declaration is invalid, so its samples' conformance and its \
                           continuity are unobservable (declaration_invalid)";
                out.push(ConformCase::unobservable(
                    CaseId::TelemetrySample,
                    &name,
                    why,
                ));
                out.push(ConformCase::unobservable(
                    CaseId::TelemetryContinuity,
                    &name,
                    why,
                ));
                continue;
            }
            Declaration::Declared(d) => {
                out.push(ConformCase::passed(
                    CaseId::TelemetryDeclaration,
                    &name,
                    declaration_says(&ty.declaration),
                ));
                d.clone()
            }
            Declaration::Ignored | Declaration::NotThisProfiles => continue,
        };
        let t = match &obs.telemetry {
            None => {
                let why = "the telemetry reader did not run: the presence read could not be made";
                out.push(ConformCase::unobservable(
                    CaseId::TelemetrySample,
                    &name,
                    why,
                ));
                out.push(ConformCase::unobservable(
                    CaseId::TelemetryContinuity,
                    &name,
                    why,
                ));
                continue;
            }
            Some(t) => t,
        };
        if let Some(why) = &t.unobservable {
            out.push(ConformCase::unobservable(
                CaseId::TelemetrySample,
                &name,
                why,
            ));
            out.push(ConformCase::unobservable(
                CaseId::TelemetryContinuity,
                &name,
                why,
            ));
            continue;
        }
        let members: Vec<(&String, &crate::model::telemetry::MemberBook)> = t
            .book
            .members()
            .filter(|(_, m)| {
                m.metric.resource == name
                    && m.metric.address == obs.address
                    && m.metric.iface == obs.iface
            })
            .collect();
        out.push(telemetry_sample_case(&name, &members, t.listened));
        out.push(telemetry_continuity_case(
            &name,
            declared.kind,
            &members,
            t.book.reads_presence(),
        ));
    }
    out
}

/// `telemetry.v2`'s cases of one frame resource (#983 T2): its
/// `telemetry.series` read from the contract (v2 §2.16), every series'
/// samples heard in the window (§2.18: an included value conforms, and a
/// frame its layout refuses is unobservable), and each counter series'
/// pairs, their epoch the run (§2.19, §2.20). Each member is a series, so
/// a case names the key and the field.
fn frame_cases(
    obs: &ConformObservation,
    name: &str,
    f: &crate::model::telemetry::FrameMetric,
) -> Vec<ConformCase> {
    use crate::judge::telemetry::frame_declaration_says;
    use crate::model::telemetry::series_problem_words;
    let both = |why: &str| {
        [
            ConformCase::unobservable(CaseId::TelemetrySample, name, why),
            ConformCase::unobservable(CaseId::TelemetryContinuity, name, why),
        ]
    };
    let Some(series) = f.declared() else {
        let mut out = vec![ConformCase::failed(
            CaseId::TelemetryDeclaration,
            name,
            format!(
                "its telemetry.series is invalid: {} — no reader reads its fields as series \
                 (telemetry.v2 §2.16)",
                f.problems().map(series_problem_words).unwrap_or_default()
            ),
        )];
        out.extend(both(
            "its telemetry.series is invalid, so no field of it is read: its series' samples \
             and continuity are unobservable (declaration_invalid)",
        ));
        return out;
    };
    let mut out = vec![ConformCase::passed(
        CaseId::TelemetryDeclaration,
        name,
        frame_declaration_says(f),
    )];
    let t = match &obs.telemetry {
        None => {
            out.extend(both(
                "the telemetry reader did not run: the presence read could not be made",
            ));
            return out;
        }
        Some(t) => t,
    };
    if let Some(why) = &t.unobservable {
        out.extend(both(why));
        return out;
    }
    let held: Vec<(String, &crate::model::telemetry::MemberBook)> = t
        .book
        .members()
        .filter(|(_, m)| {
            m.metric.resource == name
                && m.metric.address == obs.address
                && m.metric.iface == obs.iface
        })
        .map(|(k, m)| {
            let label = match &m.field {
                Some(s) => format!("{k} field {}", s.field),
                None => k.clone(),
            };
            (label, m)
        })
        .collect();
    let members: Vec<(&String, &crate::model::telemetry::MemberBook)> =
        held.iter().map(|(k, m)| (k, *m)).collect();
    out.push(telemetry_sample_case(name, &members, t.listened));
    if !series
        .iter()
        .any(|s| s.kind == zenkey_model::telemetry::MetricKind::Counter)
    {
        out.push(ConformCase::not_asked(
            CaseId::TelemetryContinuity,
            name,
            "no counter series: only a counter field's pairs have a continuity (telemetry.v2 \
             §2.20)",
        ));
        return out;
    }
    let counters: Vec<(&String, &crate::model::telemetry::MemberBook)> = members
        .iter()
        .filter(|(_, m)| {
            m.field
                .as_ref()
                .is_some_and(|s| s.kind == zenkey_model::telemetry::MetricKind::Counter)
        })
        .copied()
        .collect();
    out.push(telemetry_continuity_case(
        name,
        Some(zenkey_model::telemetry::MetricKind::Counter),
        &counters,
        t.book.reads_presence(),
    ));
    out
}

/// `timing.v1`'s cases (#908, MC), per timed stream of the interface the
/// service exposes, with a declared period (`timing-period`) or deadline
/// (`timing-deadline`): §5's question of each member the profile's tool
/// reader held over the window, read over the resource by its finding
/// (F-264). Every answer is `zenkey_model::timing`'s, through the fleet's
/// book and judge; the owner present throughout and nothing lost (this
/// run's queue and its own receive path) are the window's premises there.
/// A resource whose declaration is invalid is asked both, and answers
/// both unobservable (`invalid`).
fn timing_cases(obs: &ConformObservation) -> Vec<ConformCase> {
    use crate::report::TimingAnswerToken as T;
    use zenkey_model::timing::Question;
    let Some(rev) = &obs.revision else {
        return Vec::new();
    };
    let exposed: BTreeSet<String> = obs
        .exposed()
        .into_iter()
        .map(zenkey::implementation::resource_name)
        .collect();
    let report = obs.timing.as_ref().map(crate::judge::timing::judge);
    let mut resources = crate::model::timing::timed_resources(&obs.address, rev);
    resources.retain(|r| exposed.contains(&r.resource));
    resources.sort_by(|a, b| a.resource.cmp(&b.resource));
    let mut out = Vec::new();
    for r in resources {
        let declared = r.declaration.declared().copied();
        let cases = [
            (
                CaseId::TimingPeriod,
                Question::Period,
                declared.is_none_or(|d| d.period.is_some()),
            ),
            (
                CaseId::TimingDeadline,
                Question::Deadline,
                declared.is_none_or(|d| d.deadline.is_some()),
            ),
        ];
        for (case, q, declares) in cases {
            if !declares {
                continue;
            }
            let name = &r.resource;
            let (Some(t), Some(rep)) = (&obs.timing, &report) else {
                out.push(ConformCase::unobservable(
                    case,
                    name,
                    "the timing reader did not run: the presence read could not be made",
                ));
                continue;
            };
            if let Some(why) = &t.unobservable {
                out.push(ConformCase::unobservable(case, name, why));
                continue;
            }
            let Some(row) = rep
                .resources
                .iter()
                .find(|x| x.resource == *name && x.iface == obs.iface.to_string())
            else {
                out.push(ConformCase::unobservable(
                    case,
                    name,
                    "the timing reader held no revision declaring it",
                ));
                continue;
            };
            let roll = match q {
                Question::Period => &row.questions.period,
                _ => &row.questions.deadline,
            };
            let first = format!(
                "{}: {}",
                roll.first.as_deref().unwrap_or("?"),
                roll.reason
                    .as_deref()
                    .map_or("", crate::judge::timing::reason_says)
            );
            let counted = roll
                .members
                .iter()
                .map(|(a, n)| format!("{n} {a}"))
                .collect::<Vec<_>>()
                .join(", ");
            out.push(match (roll.finding, roll.answer) {
                (true, _) => ConformCase::failed(
                    case,
                    name,
                    format!(
                        "{first} over {:.1}s, the owner present throughout and nothing lost \
                         ({counted} of {} member(s))",
                        rep.window_s, row.members
                    ),
                ),
                (false, T::Yes | T::No) => ConformCase::passed(
                    case,
                    name,
                    format!(
                        "every one of its {} member(s) held over {:.1}s answered {} ({})",
                        row.members,
                        rep.window_s,
                        roll.answer.as_str(),
                        roll.reason.as_deref().unwrap_or("")
                    ),
                ),
                (false, T::NotAsked | T::NotThisProfiles) => ConformCase::unobservable(
                    case,
                    name,
                    format!(
                        "no member of it was held over the {:.1}s window, so none was asked{}",
                        rep.window_s,
                        if counted.is_empty() {
                            String::new()
                        } else {
                            format!(" ({counted})")
                        }
                    ),
                ),
                (false, T::Unobservable) => {
                    ConformCase::unobservable(case, name, format!("{first} ({counted})"))
                }
            });
        }
    }
    out
}

/// §2.6 over every sample of one metric resource the window heard. A
/// sample that could not be read (undecodable) leaves "does every sample
/// conform?" unanswered: unobservable, never a pass (§5, 0.5; zk2py round
/// 48's F-157). One that does not conform is still the violation.
fn telemetry_sample_case(
    name: &str,
    members: &[(&String, &crate::model::telemetry::MemberBook)],
    listened: std::time::Duration,
) -> ConformCase {
    const C: CaseId = CaseId::TelemetrySample;
    let received: u64 = members.iter().map(|(_, m)| m.samples).sum();
    let does_not: u64 = members.iter().map(|(_, m)| m.does_not).sum();
    let conforms: u64 = members.iter().map(|(_, m)| m.conforming).sum();
    if let Some((key, m)) = members.iter().find(|(_, m)| m.does_not > 0) {
        let reasons: Vec<String> = m
            .last_does_not
            .iter()
            .flatten()
            .map(|p| crate::model::telemetry::problem_words(*p))
            .collect();
        return ConformCase::failed(
            C,
            name,
            format!(
                "{does_not} of {received} sample(s) do not conform; the latest of {key}: {}",
                reasons.join("; ")
            ),
        );
    }
    if received == 0 {
        return ConformCase::unobservable(
            C,
            name,
            format!(
                "no sample of it arrived in the {:.1}s window: silence is never a verdict",
                listened.as_secs_f64()
            ),
        );
    }
    let unread: u64 = members.iter().map(|(_, m)| m.unobservable).sum();
    if unread > 0 {
        let (key, why) = members
            .iter()
            .find_map(|(k, m)| m.unobservable_why.map(|w| (*k, w.as_str())))
            .map_or((String::new(), "unobservable"), |(k, w)| (k.clone(), w));
        return ConformCase::unobservable(
            C,
            name,
            if conforms == 0 {
                format!("none of its {received} sample(s) could be read ({why})")
            } else {
                format!(
                    "{unread} of its {received} sample(s) could not be read, the first of {key} \
                     ({why}), so whether every sample conforms could not be told (telemetry.v1 \
                     §5); {conforms} conform"
                )
            },
        );
    }
    ConformCase::passed(
        C,
        name,
        format!(
            "{conforms} sample(s) of {} member(s), every one conforming",
            members.len()
        ),
    )
}

/// §2.10 over every pair of one metric resource the window heard, and §5
/// over each member (0.4, zk2py round 47's F-152): it passes only when
/// every counter or histogram member heard formed a pair whose epoch was
/// established, and none decreased. A member that formed no pair, or only
/// pairs whose epoch was assumed, could not tell, and neither can the case.
fn telemetry_continuity_case(
    name: &str,
    declared: Option<zenkey_model::telemetry::MetricKind>,
    members: &[(&String, &crate::model::telemetry::MemberBook)],
    presence: bool,
) -> ConformCase {
    const C: CaseId = CaseId::TelemetryContinuity;
    if let Some(k) = declared.filter(|k| !k.is_cumulative()) {
        return ConformCase::not_asked(
            C,
            name,
            format!("a {k} has no continuity: only a counter or a histogram has an epoch"),
        );
    }
    let mut t = crate::model::telemetry::PairTally::default();
    for (_, m) in members {
        let x = m.tally;
        t.same_epoch += x.same_epoch;
        t.reset += x.reset;
        t.decreased += x.decreased;
        t.unobservable += x.unobservable;
        t.wrap_or_decrease += x.wrap_or_decrease;
        t.not_asked += x.not_asked;
        t.in_band += x.in_band;
        t.by_presence += x.by_presence;
        t.assumed += x.assumed;
    }
    let first_decrease = members.iter().find_map(|(k, m)| {
        m.pairs
            .iter()
            .find(|p| p.pair.continuity == zenkey_model::telemetry::Continuity::Decreased)
            .map(|p| (k, p))
    });
    if t.decreased > 0 {
        let first = first_decrease.map_or(String::new(), |(k, p)| {
            let via = match p.pair.basis {
                Some(zenkey_model::telemetry::Basis::Established(v)) => v.as_str(),
                _ => "",
            };
            format!(
                "; the latest kept, {k}: {} → {}, the epoch established {}{}",
                crate::judge::telemetry::measure_json(&p.earlier),
                crate::judge::telemetry::measure_json(&p.later),
                via.replace('_', "-"),
                if via == "presence" {
                    " (a sample in transit across a re-mint reads so too: telemetry.v1 §2.9)"
                } else {
                    ""
                }
            )
        });
        return ConformCase::failed(
            C,
            name,
            format!(
                "{} pair(s) decreased within an established epoch{first}",
                t.decreased
            ),
        );
    }
    use crate::report::Judgement;
    let answers: Vec<(&String, Judgement)> = members
        .iter()
        .map(|(k, m)| (*k, crate::judge::telemetry::member_decreased(m, presence)))
        .filter(|(_, j)| !j.is_not_asked())
        .collect();
    if answers.is_empty() {
        return if t.total() == 0 {
            ConformCase::unobservable(
                C,
                name,
                "no pair: fewer than two conforming samples of one member arrived in the window",
            )
        } else {
            ConformCase::not_asked(
                C,
                name,
                "no pair of two counters or histograms (its Points' kinds)",
            )
        };
    }
    let unanswered: Vec<&(&String, Judgement)> = answers
        .iter()
        .filter(|(_, j)| j.is_unobservable())
        .collect();
    if let Some((key, Judgement::Unobservable { reason })) = unanswered.first() {
        return ConformCase::unobservable(
            C,
            name,
            format!(
                "{} of its {} counter or histogram member(s) could not tell whether they went \
                 backwards within one epoch, so a decrease could not have been found \
                 (telemetry.v1 §5); {key}: {reason}",
                unanswered.len(),
                answers.len()
            ),
        );
    }
    ConformCase::passed(
        C,
        name,
        format!(
            "{} pair(s), none decreased within an established epoch: {} in-band, {} by presence, \
             {} assumed; {} reset",
            t.asked(),
            t.in_band,
            t.by_presence,
            t.assumed,
            t.reset
        ),
    )
}

/// The same two cases of a service whose descriptor lists `alarms.v2`
/// (#984's S3), read as that text says (§2.1), from one collection read of
/// its `alarms.v2/state/**` through the fleet's book, its subject
/// `state/alarms/{slot}`:
/// - `alarm-key`: "do this slot's words derive its record's key?" (§2.4,
///   §5) for each slot by words, no a finding (`mismatch`), and "does this
///   owner hold each identity on one slot?" (§2.2, §5), no a finding; a slot
///   named by its owner's table derives its key by that table (§4), and an
///   unnamed one is not compared;
/// - `alarm-document`: each slot's record reads (§2.4, §3: core §7.6's
///   reading, then `key_with_rule` and `key_missing`), and so do the words
///   of a slot by words.
///
/// A pass needs the owner's alarms established, by one complete snapshot
/// (§2.15); a complete snapshot with no entry is the owner's word that it
/// holds none, and leaves nothing to check: not asked.
fn alarm_cases_v2(
    obs: &ConformObservation,
    read: &std::result::Result<
        (
            crate::model::alarms::SlotRead,
            crate::model::alarms::V2Words,
        ),
        String,
    >,
) -> [ConformCase; 2] {
    use crate::model::alarms::{AlarmBook, AlarmScope, BookSpec};
    use crate::report::{AlarmAnswerToken, AlarmLatest, AlarmNamedBy};
    use zenkey_model::alarms::{Answer, SetVerdict};
    const S: &str = "state/alarms/{slot}";
    let both = |f: fn(CaseId, &str, String) -> ConformCase, why: String| {
        [
            f(CaseId::AlarmKey, S, why.clone()),
            f(CaseId::AlarmDocument, S, why),
        ]
    };
    let unseen: fn(CaseId, &str, String) -> ConformCase =
        |c, s, w| ConformCase::unobservable(c, s, w);
    let not: fn(CaseId, &str, String) -> ConformCase = |c, s, w| ConformCase::not_asked(c, s, w);
    let (o, (read, words)) = match (&obs.presence, read) {
        (Err(e), _) => return both(unseen, format!("the presence read could not be made: {e}")),
        (_, Err(e)) => {
            return both(
                unseen,
                format!("the collection read of its alarms.v2 records could not be made: {e}"),
            );
        }
        (Ok(o), Ok(r)) => (o, r),
    };
    let (now, wall) = (std::time::Instant::now(), std::time::SystemTime::now());
    let mut book = AlarmBook::new(
        AlarmScope::of(&obs.address),
        BookSpec::new(obs.spec.timeout),
    );
    book.presence_read(o, now);
    book.v2_words(words.clone());
    book.seed_v2(read.clone(), now, wall);
    let set = book.owner_set(&obs.address, now);
    if set.verdict != SetVerdict::Established {
        return both(
            unseen,
            format!(
                "its alarms are not established: {} ({}; alarms.v2 §2.15)",
                set.reason.says(),
                set.reason.as_str()
            ),
        );
    }
    let rows: Vec<_> = book
        .v2_rows(now, wall)
        .into_iter()
        .filter(|r| r.slot.is_some() && r.latest.is_some())
        .collect();
    if rows.is_empty() {
        return both(
            not,
            "its complete snapshot holds no record: its word that it holds none, and nothing to \
             check (alarms.v2 §2.15)"
                .to_owned(),
        );
    }
    let first = |v: &[String]| {
        let shown: Vec<&str> = v.iter().take(3).map(String::as_str).collect();
        if v.len() > 3 {
            format!("{} and {} more", shown.join("; "), v.len() - 3)
        } else {
            shown.join("; ")
        }
    };
    let slot = |r: &crate::report::AlarmRow| r.slot.map_or_else(String::new, |s| s.to_string());
    let (mut mismatched, mut sanitized, mut broken) = (Vec::new(), Vec::new(), Vec::new());
    let (mut derived, mut records) = (0usize, 0usize);
    for r in &rows {
        match (r.rederives.answer, r.rederives.reason.as_str()) {
            (AlarmAnswerToken::No, _) => mismatched.push(format!("slot {}", slot(r))),
            (AlarmAnswerToken::Yes, "sanitized") => sanitized.push(format!("slot {}", slot(r))),
            (AlarmAnswerToken::Yes, _) => derived += 1,
            (_, "unreadable") => broken.push(format!(
                "slot {}: its words do not read as alarms.v2.Words",
                slot(r)
            )),
            _ if r
                .words
                .as_ref()
                .is_some_and(|w| w.by == AlarmNamedBy::Table) =>
            {
                derived += 1
            }
            _ => {}
        }
        match r.latest.as_ref().map(|l| (l.latest, l.invalid.clone())) {
            Some((AlarmLatest::Undecodable, why)) => {
                broken.push(format!("slot {}: {}", slot(r), why.unwrap_or_default()));
            }
            Some((AlarmLatest::Firing | AlarmLatest::Resolved, _)) => records += 1,
            _ => {}
        }
    }
    let one = book.one_slot_each(&obs.address);
    let key = if !mismatched.is_empty() {
        ConformCase::failed(
            CaseId::AlarmKey,
            S,
            format!(
                "{} slot(s) whose words do not derive their record's key: {} — another alarm's \
                 words, a finding while it lasts (alarms.v2 §2.4)",
                mismatched.len(),
                first(&mismatched)
            ),
        )
    } else if one == Answer::No {
        ConformCase::failed(
            CaseId::AlarmKey,
            S,
            "two slots of its present run name one alert key: a break of alarms.v2 §2.2",
        )
    } else if derived + sanitized.len() == 0 {
        ConformCase::unobservable(
            CaseId::AlarmKey,
            S,
            "no slot's identity could be read: each record is unnamed by the table this reader \
             holds, or its words were not read (alarms.v2 §2.4)",
        )
    } else {
        ConformCase::passed(
            CaseId::AlarmKey,
            S,
            if sanitized.is_empty() {
                format!(
                    "{derived} slot(s), each its record's identity, by its owner's table or its \
                     words, and no identity on two slots (alarms.v2 §2.2, §2.4)"
                )
            } else {
                format!(
                    "{derived} slot(s) by the strict recipe or the table, and {} whose words \
                     derive its key only through the sanitizing step: {}",
                    sanitized.len(),
                    first(&sanitized)
                )
            },
        )
    };
    let document = if !broken.is_empty() {
        ConformCase::failed(
            CaseId::AlarmDocument,
            S,
            format!(
                "{} record(s) or words not an owner's: {} (alarms.v2 §2.4, §3)",
                broken.len(),
                first(&broken)
            ),
        )
    } else {
        ConformCase::passed(
            CaseId::AlarmDocument,
            S,
            format!(
                "{records} record(s), each a packed Alarm that reads, its key as its rule says \
                 (alarms.v2 §2.4, §3)"
            ),
        )
    };
    [key, document]
}

/// The `alarms.v1` cases (#800, AC): `alarm-key` (§2.2, §2.3) and
/// `alarm-document` (§2.4), from one S4 GET of the service's alarms, read
/// when its descriptor lists `alarms.v1` (§2.13); its subject the resource.
/// A violation from any GET is one; a pass needs a GET that ran to its
/// final reply and answered at least one alarm — an empty one is no verdict
/// (core O5).
fn alarm_cases(obs: &ConformObservation) -> [ConformCase; 2] {
    use crate::model::alarms::{AlarmBook, AlarmScope, BookSpec};
    use zenkey_model::alarms::{Answer, Gravity, Presence, Reason};
    const S: &str = "state/alarms/{alert_key}";
    if let Some(read) = &obs.alarms_v2 {
        return alarm_cases_v2(obs, read);
    }
    let both = |f: fn(CaseId, &str, String) -> ConformCase, why: String| {
        [
            f(CaseId::AlarmKey, S, why.clone()),
            f(CaseId::AlarmDocument, S, why),
        ]
    };
    let unseen: fn(CaseId, &str, String) -> ConformCase =
        |c, s, w| ConformCase::unobservable(c, s, w);
    let not: fn(CaseId, &str, String) -> ConformCase = |c, s, w| ConformCase::not_asked(c, s, w);
    let o = match &obs.presence {
        Err(e) => return both(unseen, format!("the presence read could not be made: {e}")),
        Ok(o) => o,
    };
    let mut book = AlarmBook::new(
        AlarmScope::of(&obs.address),
        BookSpec::new(obs.spec.timeout),
    );
    let (now, wall) = (std::time::Instant::now(), std::time::SystemTime::now());
    book.presence_read(o, now);
    let read = match &obs.alarms {
        Some(Ok(r)) => r,
        Some(Err(e)) => {
            return both(
                unseen,
                format!("the GET of its alarms could not be made: {e}"),
            );
        }
        None => {
            return match book.presence_of(&obs.address) {
                Presence::Absent => both(
                    not,
                    format!(
                        "no instance token of {} visible to this reader: absent (alarms.v1 \
                         §2.14)",
                        obs.address
                    ),
                ),
                Presence::Present(zenkey_model::alarms::Listing::NotListed) => both(
                    not,
                    "its descriptor does not list alarms.v1, so its alarms are not asked \
                     (alarms.v1 §2.13)"
                        .to_owned(),
                ),
                _ => both(
                    unseen,
                    "its presence or its descriptor could not be read: whether it implements \
                     alarms.v1 cannot be told, and its interface token says nothing (alarms.v1 \
                     §2.13)"
                        .to_owned(),
                ),
            };
        }
    };
    book.seed(read.clone(), now, wall);
    let keys: Vec<&str> = book.keys().collect();
    let first = |v: &[String]| {
        let shown: Vec<&str> = v.iter().take(3).map(String::as_str).collect();
        if v.len() > 3 {
            format!("{} and {} more", shown.join("; "), v.len() - 3)
        } else {
            shown.join("; ")
        }
    };
    let empty = |c: CaseId| {
        ConformCase::unobservable(
            c,
            S,
            if read.complete {
                "its GET drew no alarm: an empty reply set is no verdict (core O5)".to_owned()
            } else {
                "its GET ended at its timeout or with an error reply, and drew no alarm".to_owned()
            },
        )
    };
    // alarm-key
    let mut mismatched = Vec::new();
    let mut sanitized = Vec::new();
    let mut strict = 0usize;
    // alarm-document
    let mut broken = Vec::new();
    let mut warned = Vec::new();
    let mut documents = 0usize;
    for k in &keys {
        let Some(r) = book.reading(k, now, wall) else {
            continue;
        };
        let alert = k.rsplit('/').next().unwrap_or(k);
        let j = r.rederives();
        match (j.answer, j.reason) {
            (Answer::No, _) => {
                let derived = book
                    .seen(k)
                    .and_then(|s| s.document)
                    .map(|d| d.alert_key())
                    .unwrap_or_default();
                mismatched.push(format!("{alert} (its document derives {derived})"));
            }
            (Answer::Yes, Reason::Sanitized) => sanitized.push(alert.to_owned()),
            (Answer::Yes, _) => strict += 1,
            _ => {}
        }
        match book.seen(k) {
            Some(seen) if seen.invalid.is_some() => {
                broken.push(format!("{alert}: {}", seen.invalid.unwrap_or_default()))
            }
            Some(seen) if seen.document.is_some() => {
                documents += 1;
                let doc = seen.document.expect("guarded");
                for p in doc.check() {
                    match p.gravity() {
                        Gravity::Error => broken.push(format!("{alert}: {p}")),
                        Gravity::Warning => warned.push(format!("{alert}: {p}")),
                    }
                }
            }
            _ => {}
        }
    }
    let key = if !mismatched.is_empty() {
        ConformCase::failed(
            CaseId::AlarmKey,
            S,
            format!(
                "{} key(s) not their document's: {} — a phantom of another derivation, of a \
                 renamed rule, or a host-scoped label hashed (alarms.v1 §2.2, §2.9)",
                mismatched.len(),
                first(&mismatched)
            ),
        )
    } else if !read.complete {
        ConformCase::unobservable(
            CaseId::AlarmKey,
            S,
            "its GET ended at its timeout or with an error reply: an alarm it did not bring back \
             may not re-derive",
        )
    } else if strict + sanitized.len() == 0 {
        empty(CaseId::AlarmKey)
    } else {
        ConformCase::passed(
            CaseId::AlarmKey,
            S,
            if sanitized.is_empty() {
                format!("{strict} key(s), each its document's by the strict recipe (§2.2)")
            } else {
                format!(
                    "{strict} key(s) by the strict recipe, and {} only through the sanitizing \
                     step, which breaks §2.3's SHOULD to put framed input: {}",
                    sanitized.len(),
                    first(&sanitized)
                )
            },
        )
    };
    let document = if !broken.is_empty() {
        ConformCase::failed(
            CaseId::AlarmDocument,
            S,
            format!(
                "{} document(s) not an owner's: {} (alarms.v1 §2.4)",
                broken.len(),
                first(&broken)
            ),
        )
    } else if !read.complete {
        ConformCase::unobservable(
            CaseId::AlarmDocument,
            S,
            "its GET ended at its timeout or with an error reply: a document it did not bring \
             back may break §2.4",
        )
    } else if documents == 0 {
        empty(CaseId::AlarmDocument)
    } else {
        ConformCase::passed(
            CaseId::AlarmDocument,
            S,
            if warned.is_empty() {
                format!("{documents} document(s), each strict JSON of the schema (§2.4)")
            } else {
                format!(
                    "{documents} document(s), each strict JSON of the schema; SHOULDs broken: {}",
                    first(&warned)
                )
            },
        )
    };
    [key, document]
}

// ─── redundancy (#841, RC; #987's N3) ───────────────────────────────────────

/// `redundancy-declaration` (§2.2, §2.14) and `redundancy-standby` (§2.4),
/// of either major: the declaration read as a reader of both majors reads
/// it (`redundancy.v2` §2.2), and the standby by the rules both share
/// (`redundancy.v2` §2.4 restates v1's word for word).
///
/// Left out, each with why: an operation runs on the incumbent alone
/// (§2.4: no standby holds a queryable, which `redundancy-standby` probes,
/// and the incumbent's calls are the suite's own `operation` cases); a
/// standby writes nothing of the interface (§2.4), which no reader can
/// tell from the incumbent's writes by key, and its stamp id is checked by
/// `state-stamp` against every instance's `meta.zid`; claim before read,
/// the takeover's order and the heal (§2.5, §2.6, §2.9) are a candidate's
/// own sequence, which one run's reads cannot order (`[Sc: §1–§7]` tests
/// them); a standby's publishers, which no reader can see.
fn redundancy_cases(obs: &ConformObservation) -> Vec<ConformCase> {
    vec![redundancy_declaration(obs), redundancy_standby(obs)]
}

fn redundancy_declaration(obs: &ConformObservation) -> ConformCase {
    use zenkey_model::redundancy::{Declaration, Invalid, Major, either_declaration_of};
    const C: CaseId = CaseId::RedundancyDeclaration;
    let subject = obs.iface.to_string();
    let Some(rev) = &obs.revision else {
        return ConformCase::unobservable(
            C,
            subject,
            "its claimed revision is not in hand: its declaration cannot be read",
        );
    };
    let Ok(o) = &obs.presence else {
        return ConformCase::unobservable(C, subject, "the presence read could not be made");
    };
    let want = obs.iface.to_string();
    let tokenless: Vec<String> = o
        .descriptors
        .iter()
        .flatten()
        .filter_map(|((a, i), r)| r.descriptor().map(|d| (a, i, d)))
        .filter(|(_, _, d)| d.interfaces.iter().any(|e| e.iface == want && !e.token))
        .map(|(a, i, _)| format!("{a}@{i}"))
        .collect();
    let d = either_declaration_of(rev.contract(), !tokenless.is_empty());
    let major = Major::of(&rev.contract().uses).unwrap_or(Major::V1);
    match d {
        Declaration::NotGoverned => ConformCase::not_asked(
            C,
            subject,
            "its revision lists neither redundancy.v1 nor redundancy.v2 in uses and carries no \
             redundancy.election: not this profile's (§2.2)",
        ),
        Declaration::Governed(e) => ConformCase::passed(
            C,
            subject,
            format!(
                "governed by {major}, election {e}, every resource resolving to it; no \
                 descriptor puts the interface in a tokenless set"
            ),
        ),
        Declaration::Invalid(why) => {
            let contract: Vec<&str> = why
                .iter()
                .filter(|w| **w != Invalid::Tokenless)
                .map(|w| w.as_str())
                .collect();
            let mut said = Vec::new();
            if !contract.is_empty() {
                said.push(format!(
                    "the contract's {major} declaration is invalid ({}): a runtime refuses to \
                     start an instance of it, and this one runs ({major} §2.2)",
                    contract.join(", ")
                ));
            }
            if why.contains(&Invalid::Tokenless) {
                said.push(format!(
                    "the deployment's tokenless set names a governed interface (tokenless, \
                     governed_tokenless), in the descriptor of {}: its incumbent is the holder \
                     of its token, and a runtime refuses to start it (§2.14)",
                    tokenless.join(", ")
                ));
            }
            ConformCase::failed(C, subject, said.join("; "))
        }
    }
}

fn redundancy_standby(obs: &ConformObservation) -> ConformCase {
    use zenkey_model::redundancy::{self as rm, Election, Governance, Listing};
    const C: CaseId = CaseId::RedundancyStandby;
    let subject = "service";
    let Some(rev) = &obs.revision else {
        return ConformCase::unobservable(
            C,
            subject,
            "its claimed revision is not in hand: whether a major of redundancy governs it \
             cannot be read",
        );
    };
    let election = match rm::either_declaration_of(rev.contract(), false) {
        rm::Declaration::Governed(e) => e,
        rm::Declaration::NotGoverned => {
            return ConformCase::not_asked(
                C,
                subject,
                "no major of redundancy governs its revision: no instance of it stands by (§2.1)",
            );
        }
        rm::Declaration::Invalid(_) => {
            return ConformCase::not_asked(
                C,
                subject,
                "its declaration is invalid, so it has no election to stand by in \
                 (redundancy-declaration)",
            );
        }
    };
    let Ok(first) = &obs.presence else {
        return ConformCase::unobservable(C, subject, "the presence read could not be made");
    };
    let Some(probed) = &obs.redundancy else {
        return ConformCase::not_asked(
            C,
            subject,
            "no descriptor in the presence read marks the interface standby: no instance \
             stands by",
        );
    };
    let second = match &probed.second {
        Ok(o) => o,
        Err(e) => {
            return ConformCase::unobservable(
                C,
                subject,
                format!("the presence read after the probes could not be made: {e}"),
            );
        }
    };
    let reading = crate::model::redundancy::reading(
        Some(first),
        Some(second),
        &obs.address,
        &obs.iface,
        Governance::Governed(election),
        false,
    );
    let reads = [Some(first), Some(second)];
    let members = |o: &crate::model::catalog::Observed, id: &zenkey_model::grammar::InstanceId| {
        o.tokens.iter().any(|t| {
            matches!(t, zenkey_model::grammar::ZkKey::Member { addr, iface, epoch, .. }
                if *addr == obs.address && *iface == obs.iface && epoch == id)
        })
    };
    let mut violations = Vec::new();
    let mut unseen = Vec::new();
    let mut standing = Vec::new();
    for s in reading
        .second
        .instances
        .iter()
        .filter(|s| s.descriptor == Listing::Listed { standby: true })
    {
        let at = format!("{}@{}", obs.address, s.id);
        let twin = rm::twin(&reading, &s.id);
        let marked_in_both = reading
            .first
            .get(&s.id)
            .is_some_and(|f| f.descriptor == Listing::Listed { standby: true });
        if twin.answer == rm::Answer::Yes && twin.reason == rm::Reason::MarkedHolding {
            violations.push(format!(
                "{at} holds the interface's token while its descriptor marks it standby, in \
                 both reads (marked_holding)"
            ));
            continue;
        }
        if marked_in_both && !s.token && members(first, &s.id) && members(second, &s.id) {
            violations.push(format!(
                "{at} holds member tokens of the interface while its descriptor marks it \
                 standby, in both reads"
            ));
            continue;
        }
        if !(twin.answer == rm::Answer::No && twin.reason == rm::Reason::Standby && marked_in_both)
        {
            unseen.push(format!(
                "{at}: \"is this instance a standby, or a twin?\" answers {}, {}{}",
                twin.answer.as_str(),
                twin.reason.as_str(),
                if marked_in_both {
                    ""
                } else {
                    ", not marked in the first read"
                }
            ));
            continue;
        }
        let Some(zid) = crate::model::redundancy::zid_of(&reads, &obs.address, &s.id) else {
            unseen.push(format!(
                "{at} states no meta.zid: its replies cannot be told apart"
            ));
            continue;
        };
        let zid = zid_value(&zid);
        let answered: Vec<&str> = probed
            .probes
            .iter()
            .flatten()
            .filter(|p| p.repliers.iter().any(|r| zid_value(r) == zid))
            .map(|p| p.resource.as_str())
            .collect();
        if !answered.is_empty() {
            violations.push(format!(
                "{at}, marked standby with no token in both reads, answered the probe of {} from \
                 its session (zid {zid}): a standby exposes none of the interface's resources",
                answered.join(", ")
            ));
            continue;
        }
        standing.push((at, zid));
    }
    if !violations.is_empty() {
        return ConformCase::failed(C, subject, violations.join("; "));
    }
    let ops: Vec<&crate::bus::conform::ExposureProbe> = probed
        .probes
        .iter()
        .flatten()
        .filter(|p| p.operation && p.incomplete.is_none())
        .collect();
    let mut why: Vec<String> = unseen;
    why.extend(
        probed
            .probes
            .iter()
            .filter_map(|p| p.as_ref().err().cloned()),
    );
    why.extend(probed.probes.iter().flatten().filter_map(|p| {
        p.incomplete
            .as_ref()
            .map(|w| format!("{}: {w}", p.selector))
    }));
    if standing.is_empty() && why.is_empty() {
        return ConformCase::not_asked(
            C,
            subject,
            "no instance is marked standby in the second read",
        );
    }
    if ops.is_empty() {
        let mut said = vec![
            "no operation that forbids fan-out was probed: a state queryable holding nothing \
             answers nothing, so no reply is no proof of none"
                .to_owned(),
        ];
        said.extend(
            probed
                .not_probed
                .iter()
                .map(|(n, w)| format!("{n} not probed: {w}")),
        );
        said.extend(why);
        return ConformCase::unobservable(C, subject, said.join("; "));
    }
    if !why.is_empty() {
        return ConformCase::unobservable(C, subject, why.join("; "));
    }
    let heard: BTreeSet<&str> = ops
        .iter()
        .flat_map(|p| p.repliers.iter().map(String::as_str))
        .collect();
    ConformCase::passed(
        C,
        subject,
        format!(
            "{} standby(s) ({}), marked with no token in both reads, answered none of {} probe(s) \
             over the interface's wildcards ({}), every operation queryable answering such a call \
             before any handler runs; {} session(s) answered them{}",
            standing.len(),
            standing
                .iter()
                .map(|(a, z)| format!("{a}, zid {z}"))
                .collect::<Vec<_>>()
                .join("; "),
            probed.probes.iter().flatten().count(),
            ops.iter()
                .map(|p| p.resource.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            heard.len(),
            if election == Election::External {
                "; under external the lock elects, and a standby shows the same way (§2.11)"
            } else {
                ""
            }
        ),
    )
}

/// The `desired.v1` cases (#840, DD), in [`CaseId::ALL`] order:
/// `desired-report` and `desired-binding` of the service as a target, from
/// the reading `zenctl desired` makes of it; `desired-author` of each
/// desired resource its claimed revision declares, from the contract and
/// the window's subscription.
fn desired_cases(obs: &ConformObservation) -> Vec<ConformCase> {
    let mut out = desired_target_cases(obs);
    out.extend(desired_author_cases(obs));
    out
}

/// `desired-report` and `desired-binding` (§2.3, §2.10).
fn desired_target_cases(obs: &ConformObservation) -> Vec<ConformCase> {
    use zenkey_model::desired::Listing;
    const SVC: &str = "service";
    let both = |f: fn(CaseId, &str, String) -> ConformCase, why: String| {
        vec![
            f(CaseId::DesiredReport, SVC, why.clone()),
            f(CaseId::DesiredBinding, SVC, why),
        ]
    };
    let unseen: fn(CaseId, &str, String) -> ConformCase =
        |c, s, w| ConformCase::unobservable(c, s, w);
    let not: fn(CaseId, &str, String) -> ConformCase = |c, s, w| ConformCase::not_asked(c, s, w);
    let Some(rev) = &obs.revision else {
        return both(
            unseen,
            "its claimed revision is not in hand: which roles it declares cannot be told".into(),
        );
    };
    let declared: BTreeSet<&str> = rev.contract().requires.keys().map(String::as_str).collect();
    let reports_here = !crate::model::desired::report_resources(rev.contract()).is_empty();
    let Some(read) = &obs.desired else {
        return if declared.is_empty() && !reports_here {
            both(
                not,
                "its contract declares no requirement and no desired.v1.Report resource: it is \
                 no desired.v1 target (§2.1)"
                    .into(),
            )
        } else {
            both(unseen, "it was not read as a desired.v1 target".into())
        };
    };
    if let Some(why) = &read.cut_off {
        return both(unseen, format!("no reading was made: {why}"));
    }
    let Some(t) = read.targets.iter().find(|t| t.addr == obs.address) else {
        return both(unseen, "the reading found no such target".into());
    };
    if let Err(why) = &t.descriptor {
        return both(unseen, format!("its descriptor was not read: {why}"));
    }
    // The roles this revision declares, on a desired resource.
    let roles: Vec<&crate::model::desired::RoleRead> = t
        .roles
        .iter()
        .filter(|r| declared.contains(r.resolution.role.as_str()))
        .filter(|r| r.resolution.listing != Some(Listing::NotListed))
        .collect();
    if roles.is_empty() && !reports_here {
        return both(
            not,
            "its contract declares no role on a desired resource and no desired.v1.Report \
             resource (§2.1)"
                .into(),
        );
    }
    let mut out = Vec::new();
    // desired-report: every report of this revision's resources, and one per
    // role.
    let prefix = format!(
        "zk2/{}/{}/{}/",
        obs.address.system, obs.address.service, obs.iface
    );
    out.push(match &t.reports {
        None if roles.iter().all(|r| r.resolution.slice.is_empty()) && !reports_here => {
            ConformCase::not_asked(
                CaseId::DesiredReport,
                SVC,
                "no role of it has a slice, and its revision holds no report resource",
            )
        }
        None => ConformCase::unobservable(
            CaseId::DesiredReport,
            SVC,
            "its report resources were not read",
        ),
        Some(Err(why)) => ConformCase::unobservable(
            CaseId::DesiredReport,
            SVC,
            format!("its report resources could not be read: {why}"),
        ),
        Some(Ok(g)) => {
            let mut broken = Vec::new();
            let mut read_ok = 0usize;
            for r in g.replies.iter().filter(|r| r.key.starts_with(&prefix)) {
                match &r.read {
                    Err(u) => broken.push(format!("{}: unreadable ({}): {u}", r.key, u.as_str())),
                    Ok(d) => {
                        let f = d.check();
                        if f.is_empty() {
                            read_ok += 1;
                        } else {
                            broken.push(format!(
                                "{}: malformed ({})",
                                r.key,
                                f.iter().map(|f| f.as_str()).collect::<Vec<_>>().join(", ")
                            ));
                        }
                    }
                }
            }
            // A role is covered by a report of this interface's own
            // resources, as the broken-report scan reads them: one under
            // another interface of the service is that interface's to judge.
            let own: Vec<&crate::model::desired::ReportReply> = g
                .replies
                .iter()
                .filter(|r| r.key.starts_with(&prefix))
                .collect();
            let mut covered_by = Vec::new();
            let mut owed_none = Vec::new();
            for r in &roles {
                let res = &r.resolution;
                // A desired.v2 role (#986's J4): its report is the member
                // of the resource whose `desired.report` names it (v2
                // §2.10), read as the packed record, never one whose key
                // is its slice. An unbound role's is the baseline's record
                // there, `000000`, which its target puts before its tokens
                // (§2.10, §2.12).
                if r.major == crate::model::desired::Major::V2 {
                    use crate::model::desired::PackedFound;
                    let Some(w) = res.report_at.as_ref().filter(|_| res.listed()) else {
                        owed_none.push(res.role.clone());
                        continue;
                    };
                    let unbound = !res.bound();
                    match crate::model::desired::packed_report_of(&w.at, &g.packed) {
                        // `One` is a reply that reads and `Unreadable` one
                        // that does not; each is judged by its own reading,
                        // so neither drops out of the verdict (review-bot
                        // on #1166).
                        PackedFound::One(p) | PackedFound::Unreadable(p) => match &p.read {
                            Ok(x)
                                if unbound
                                    && x.findings.is_empty()
                                    && x.report.as_ref()
                                        != Some(&zenkey_model::desired::v2::Report::baseline()) =>
                            {
                                broken.push(format!(
                                    "role {}: unbound, and its report on {} is not the \
                                     baseline's record (desired.v2 §2.12)",
                                    res.role, p.key
                                ));
                            }
                            Ok(x) if x.findings.is_empty() => {
                                read_ok += 1;
                                covered_by.push(format!("{} by {}", res.role, p.key));
                            }
                            Ok(x) => broken.push(format!(
                                "{}: malformed ({})",
                                p.key,
                                x.findings
                                    .iter()
                                    .map(|f| f.as_str())
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            )),
                            Err(e) => broken.push(format!("{}: unreadable ({e})", p.key)),
                        },
                        PackedFound::Two => broken.push(format!(
                            "role {}: two or more resources name it by `desired.report` \
                             (two_reports, desired.v2 §2.10)",
                            res.role
                        )),
                        PackedFound::None(why) => broken.push(match (w.key(), why.is_empty()) {
                            (Some(k), _) => format!(
                                "role {}: no report on its key {k} (desired.v2 §2.10)",
                                res.role
                            ),
                            (None, true) => format!(
                                "role {}: no resource names it by `desired.report` (desired.v2 \
                                 §2.10)",
                                res.role
                            ),
                            (None, false) => format!(
                                "role {}: its report resource is invalidly declared ({}) \
                                 (desired.v2 §2.10)",
                                res.role,
                                why.iter()
                                    .map(|r| r.as_str())
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ),
                        }),
                    }
                    continue;
                }
                let by = if res.slice.is_empty() {
                    own.iter().find(|x| {
                        !res.bound()
                            && x.read.as_ref().is_ok_and(|d| {
                                d.key.is_none()
                                    && d.source == zenkey_model::desired::Source::Baseline
                            })
                    })
                } else {
                    own.iter().find(|x| {
                        x.read
                            .as_ref()
                            .is_ok_and(|d| d.key.as_ref().is_some_and(|k| res.slice.contains(k)))
                    })
                };
                let owed = (res.slice.len() + usize::from(!res.bound())) > 0;
                match by {
                    Some(x) => covered_by.push(format!("{} by {}", res.role, x.key)),
                    None if !owed => owed_none.push(res.role.clone()),
                    None => {}
                }
                if by.is_none() && owed {
                    broken.push(if res.slice.is_empty() {
                        format!(
                            "role {}: unbound, and no keyless baseline report of it (§2.12)",
                            res.role
                        )
                    } else {
                        format!(
                            "role {}: no report whose key is its slice {}",
                            res.role, res.slice[0]
                        )
                    });
                }
            }
            if !broken.is_empty() {
                ConformCase::failed(
                    CaseId::DesiredReport,
                    SVC,
                    format!(
                        "{} (desired.v1 §2.10)",
                        broken
                            .iter()
                            .take(3)
                            .cloned()
                            .collect::<Vec<_>>()
                            .join("; ")
                    ),
                )
            } else if !g.complete {
                ConformCase::unobservable(
                    CaseId::DesiredReport,
                    SVC,
                    "a GET of its reports ended at its timeout or with an error reply: a report \
                     it did not bring back may not read",
                )
            } else if read_ok + roles.len() == 0 {
                ConformCase::unobservable(
                    CaseId::DesiredReport,
                    SVC,
                    "its GET drew no report: an empty reply set is no verdict (core O5)",
                )
            } else if read_ok == 0 {
                ConformCase::passed(
                    CaseId::DesiredReport,
                    SVC,
                    format!(
                        "no report of its own resources was read, and none is owed: role(s) {} \
                         have no slice to report, which desired-binding judges (§2.10)",
                        owed_none.join(", ")
                    ),
                )
            } else {
                let mut covered = if covered_by.is_empty() {
                    "none, as it declares no role on a desired resource".to_owned()
                } else {
                    covered_by.join(", ")
                };
                if !owed_none.is_empty() {
                    covered.push_str(&format!(
                        "; with no slice, so no report owed: {}",
                        owed_none.join(", ")
                    ));
                }
                ConformCase::passed(
                    CaseId::DesiredReport,
                    SVC,
                    format!(
                        "{read_ok} report(s) of its own resources, each strict and consistent; \
                         its role(s) covered: {covered} (§2.10)"
                    ),
                )
            }
        }
    });
    // desired-binding: one subject per role.
    for r in &roles {
        let res = &r.resolution;
        let subject = format!("requires.{}", res.role);
        out.push(if !res.declaration_invalid.is_empty() {
            ConformCase::failed(
                CaseId::DesiredBinding,
                subject,
                format!(
                    "its author's declaration of {} is invalid ({}): a target refuses to bind it \
                     (§2.2)",
                    res.resource.as_deref().unwrap_or("the resource"),
                    res.declaration_invalid
                        .iter()
                        .map(|i| i.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            )
        } else if !res.binding_problems.is_empty() {
            ConformCase::failed(
                CaseId::DesiredBinding,
                subject,
                format!(
                    "its binding is invalid: {} (desired.v1 §2.3)",
                    res.binding_problems
                        .iter()
                        .map(|p| p.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            )
        } else if let Some(by) = &res.requirement_unread {
            // The tool's sight, never the target's problem (text 0.8,
            // F-225): what the requirement names is not known, so neither
            // its binding nor whether an unbound role may be unbound is.
            ConformCase::unobservable(
                CaseId::DesiredBinding,
                subject,
                format!(
                    "its requirement is unread: no revision of {by}, which its descriptor names \
                     as declaring the role, is in hand, so what it names is not known, never \
                     every resource (desired.v1 §2.17, text 0.8)"
                ),
            )
        } else if !res.bound() {
            ConformCase::passed(
                CaseId::DesiredBinding,
                subject,
                "listed unbound, an optional role: the kill switch (§2.12)",
            )
        } else if let Some(slice) = res.slice.first() {
            ConformCase::passed(
                CaseId::DesiredBinding,
                subject,
                format!(
                    "bound to {}, each target parameter its own self: its slice {slice}{}",
                    res.author
                        .as_ref()
                        .map_or_else(|| "its author".to_owned(), ToString::to_string),
                    if res.slice_from == Some(crate::model::desired::SliceFrom::Requirement) {
                        " — the author's contract not in hand, so its declaration was not read \
                         and which self each parameter takes not checked"
                    } else {
                        ""
                    }
                ),
            )
        } else {
            ConformCase::unobservable(
                CaseId::DesiredBinding,
                subject,
                "no contract in hand says which resource the role binds",
            )
        });
    }
    if roles.is_empty() {
        out.push(ConformCase::not_asked(
            CaseId::DesiredBinding,
            SVC,
            "its contract declares no role on a desired resource",
        ));
    }
    out
}

/// `desired-author` (§2.2, §2.11): each desired resource of the claimed
/// revision.
fn desired_author_cases(obs: &ConformObservation) -> Vec<ConformCase> {
    use zenkey_model::desired::{Content, Declaration, v2};
    let Some(rev) = &obs.revision else {
        return vec![ConformCase::unobservable(
            CaseId::DesiredAuthor,
            obs.iface.to_string(),
            "its claimed revision is not in hand",
        )];
    };
    let mut out = Vec::new();
    // The major the revision lists (desired.v2 §2.18): under desired.v2 a
    // horizon under freshness.v1 is invalid too (`horizon_v1`, v2 §2.2).
    let is_v2 = v2::uses_v2(rev.contract());
    let profile = if is_v2 {
        v2::PROFILE
    } else {
        zenkey_model::desired::PROFILE
    };
    for r in &rev.contract().resources {
        let decl = if is_v2 {
            v2::declaration_of(rev.contract(), r)
        } else {
            zenkey_model::desired::declaration_of(r)
        };
        let name = zenkey::implementation::resource_name(r);
        match decl {
            Declaration::NotThisProfiles => continue,
            Declaration::Invalid(why) => out.push(ConformCase::failed(
                CaseId::DesiredAuthor,
                name,
                format!(
                    "its declaration is invalid ({}): a target refuses to bind it, and no reader \
                     reads its documents ({profile} §2.2)",
                    why.iter()
                        .map(|i| i.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            )),
            Declaration::Declared(targets) => {
                let horizon = matches!(
                    zenkey_model::freshness::horizon_of(r),
                    zenkey_model::freshness::Horizon::Within(_)
                );
                let mut again = BTreeSet::new();
                let mut puts = 0usize;
                if let Some(Ok(h)) = obs.heard.get(&name) {
                    let mut last: BTreeMap<&str, Content> = BTreeMap::new();
                    for s in &h.samples {
                        let WatchEvent::Put { payload, .. } = &s.event else {
                            last.remove(s.key.as_str());
                            continue;
                        };
                        let crate::report::Rendered::Value { value, .. } = &payload.rendered else {
                            continue;
                        };
                        puts += 1;
                        let c = Content::of_json(value);
                        if last.insert(s.key.as_str(), c) == Some(c) && !horizon {
                            again.insert(s.key.clone());
                        }
                    }
                }
                let params: Vec<String> = targets
                    .iter()
                    .map(|t| format!("{} ({})", t.param, t.binds.as_str()))
                    .collect();
                out.push(ConformCase::passed(
                    CaseId::DesiredAuthor,
                    name,
                    format!(
                        "declared, its target parameters {}; {puts} document put(s) heard in the \
                         window{}",
                        params.join(", "),
                        if again.is_empty() {
                            String::new()
                        } else {
                            format!(
                                ", {} key(s) put again unchanged with no horizon, which breaks \
                                 §2.11's SHOULD to put only on a change: {}",
                                again.len(),
                                again.into_iter().take(3).collect::<Vec<_>>().join(", ")
                            )
                        }
                    ),
                ));
            }
        }
    }
    if out.is_empty() {
        out.push(ConformCase::not_asked(
            CaseId::DesiredAuthor,
            obs.iface.to_string(),
            "its contract declares no desired resource: it authors no desired.v1 document",
        ));
    }
    out
}

/// The `config.v1` cases (#768, CC), in [`CaseId::ALL`] order.
const CONFIG_CASES: [CaseId; 5] = [
    CaseId::ConfigProjection,
    CaseId::ConfigFresh,
    CaseId::ConfigView,
    CaseId::ConfigRefusal,
    CaseId::ConfigDryRun,
];

/// `config.v1` (#768, CC): the status its view's projection in both of the
/// window's readings, both documents fresh at its end, the view
/// well-formed, each refusal the text makes checkable without changing
/// anything, and a dry run. Not asked of a service whose descriptor does
/// not list `config.v1` (§2.1): one row per case, subject `service`.
fn config_cases(obs: &ConformObservation) -> Vec<ConformCase> {
    const S: &str = "service";
    let every = |f: fn(CaseId, &'static str, String) -> ConformCase, why: String| {
        CONFIG_CASES.map(|c| f(c, S, why.clone())).to_vec()
    };
    fn not(c: CaseId, s: &'static str, why: String) -> ConformCase {
        ConformCase::not_asked(c, s, why)
    }
    fn unseen(c: CaseId, s: &'static str, why: String) -> ConformCase {
        ConformCase::unobservable(c, s, why)
    }
    let Some(c) = &obs.config else {
        return match &obs.presence {
            Err(e) => every(unseen, format!("the presence read could not be made: {e}")),
            Ok(o) => match crate::model::config::premise_in(o, &obs.address) {
                ConfigPremise::Absent => every(
                    not,
                    format!(
                        "no instance token of {} visible to this reader: absent, which is \
                         presence's word",
                        obs.address
                    ),
                ),
                ConfigPremise::NotListed
                    if crate::model::config::listing_v2(o, &obs.address)
                        == ConfigPremise::Listed =>
                {
                    every(
                        not,
                        format!(
                            "its descriptor lists config.v2, and {} is not its config interface: \
                             the config cases are asked of that one (config.v2 §2.1)",
                            obs.iface
                        ),
                    )
                }
                ConfigPremise::NotListed => every(
                    not,
                    "its descriptor lists neither config.v1 nor config.v2, so neither is asked \
                     of it (config.v1 §2.1, config.v2 §2.1)"
                        .to_owned(),
                ),
                _ => every(
                    unseen,
                    "its presence or its descriptor could not be read: whether it implements \
                     config.v1 cannot be told (config.v1 §2.1)"
                        .to_owned(),
                ),
            },
        };
    };
    let present = matches!(&obs.presence, Ok(o) if !o.tokens.is_empty());
    let granted = obs.spec.calls_granted;
    match &c.v2 {
        None => {}
        Some(Err(u)) => return every(unseen, u.why.clone()),
        Some(Ok(target)) => return config_v2_cases(obs, c, target, present, granted),
    }
    let reading = crate::judge::config::reading(&c.reading);
    let docs_of = |g: &std::result::Result<crate::bus::config::ConfigGet, String>| {
        g.as_ref()
            .ok()
            .map(|g| g.services.get(&obs.address).cloned().unwrap_or_default())
    };
    let first = docs_of(&c.first);
    let last = docs_of(&c.reading.get);
    let mut out = vec![config_projection_case(
        first.as_ref().and_then(crate::model::config::projection_of),
        last.as_ref().and_then(crate::model::config::projection_of),
    )];
    if let Some(v) = &reading.view {
        out.push(config_fresh_case("state/view", v.fresh));
    }
    out.push(config_fresh_case("state/status", reading.status.fresh));
    let view = reading.view.as_ref().and_then(|v| v.value()).or_else(|| {
        first
            .as_ref()
            .and_then(|d| d.view.as_ref())
            .and_then(|r| r.value.as_ref())
            .and_then(|v| v.as_ref().ok())
    });
    out.push(config_view_case(
        obs,
        view,
        reading.status.value(),
        last.as_ref()
            .and_then(|d| d.view.as_ref())
            .and_then(|r| r.stamp.as_ref()),
    ));
    for p in &c.probes {
        out.push(match p.case {
            CaseId::ConfigDryRun => config_dry_run_case(p, present, granted),
            _ => config_refusal_case(p, present, granted),
        });
    }
    out
}

/// `config.v2` (#985 G3): the projection not asked, one record replacing
/// the view and the status (v2 §2.3); the record fresh at the window's
/// end, by the owner's heartbeat or the GET's reply against a trusted
/// clock; the record read by its contract, each of v2 §2.3's checks
/// passing, as the view it reads as; then the probes, as `config.v1`'s.
fn config_v2_cases(
    obs: &ConformObservation,
    c: &crate::bus::conform::ConfigConform,
    target: &crate::model::config::V2Target,
    present: bool,
    granted: bool,
) -> Vec<ConformCase> {
    const S: &str = "state/config";
    let reading = crate::judge::config::reading(&c.reading);
    let mut out = vec![ConformCase::not_asked(
        CaseId::ConfigProjection,
        "service",
        "config.v2 has one record, which replaces the view and the status: no projection to \
         judge (config.v2 §2.3)",
    )];
    if let Some(v) = &reading.view {
        out.push(match v.fresh.verdict {
            Verdict::Stale => ConformCase::failed(
                CaseId::ConfigFresh,
                S,
                format!(
                    "{}: an owner confirms its record by its heartbeat, at least every half \
                     its {} s horizon (config.v2 §2.3, freshness.v2 §2.4)",
                    v.fresh.reason.says(),
                    target.revision.ttl.as_secs()
                ),
            ),
            Verdict::NotAsked => ConformCase::failed(
                CaseId::ConfigFresh,
                S,
                "deleted while its owner runs: an owner MUST NOT delete it (config.v2 §2.3)",
            ),
            _ => config_fresh_case(S, v.fresh),
        });
    }
    let record = c
        .reading
        .get
        .as_ref()
        .ok()
        .and_then(|g| g.services.get(&obs.address))
        .and_then(|d| d.record.as_ref())
        .and_then(|r| r.value.clone());
    out.push(match record {
        None => ConformCase::unobservable(CaseId::ConfigView, S, "no record was read"),
        Some(Err(why)) => ConformCase::failed(
            CaseId::ConfigView,
            S,
            format!("the record does not read by its contract: {why}"),
        ),
        Some(Ok(g)) => {
            let mut broken = Vec::new();
            if g.state.would_be {
                broken.push(
                    "the record its owner holds has would_be set, which only a dry run's reply \
                     sets (config.v2 §2.9)"
                        .to_owned(),
                );
            }
            for grp in target
                .revision
                .interface
                .groups
                .iter()
                .filter(|grp| grp.settable())
            {
                if g.state
                    .groups
                    .get(&grp.name)
                    .and_then(|h| h.writable)
                    .is_none()
                {
                    broken.push(format!(
                        "group {} carries no writable bit: an owner MUST state it in each \
                         settable group (config.v2 §2.16)",
                        grp.name
                    ));
                }
            }
            if broken.is_empty() {
                ConformCase::passed(
                    CaseId::ConfigView,
                    S,
                    format!(
                        "read by {} {}'s layout, every check of config.v2 §2.3 passing: {} \
                         group(s), revision {}, {} B",
                        target.iface,
                        &target.fingerprint.hex().to_string()[..8],
                        g.state.groups.len(),
                        g.state.revision,
                        g.size
                    ),
                )
            } else {
                ConformCase::failed(CaseId::ConfigView, S, broken.join("; "))
            }
        }
    });
    for p in &c.probes {
        out.push(match p.case {
            CaseId::ConfigDryRun => config_dry_run_case(p, present, granted),
            _ => config_refusal_case(p, present, granted),
        });
    }
    out
}

/// `config-projection` (§2.19): the status is the view's projection in the
/// last reading; a mismatch in both readings is the finding, and in the
/// last alone unobservable, since one reading can pair a view and a status
/// a put apart (§2.3).
fn config_projection_case(first: Option<bool>, last: Option<bool>) -> ConformCase {
    const C: CaseId = CaseId::ConfigProjection;
    const S: &str = "service";
    match (first, last) {
        (_, Some(true)) => ConformCase::passed(
            C,
            S,
            "the status is the view's projection, read together at the window's end",
        ),
        (Some(false), Some(false)) => ConformCase::failed(
            C,
            S,
            "in both readings, as the window opened and at its end, the status is not the \
             view's projection: an owner keeps the status equal to it (config.v1 §2.19)",
        ),
        (_, Some(false)) => ConformCase::unobservable(
            C,
            S,
            "the status is not the view's projection at the window's end only: one reading can \
             pair a view and a status a put apart (config.v1 §2.3)",
        ),
        (_, None) => ConformCase::unobservable(
            C,
            S,
            "the view and the status were not both read and decoded at the window's end",
        ),
    }
}

/// `config-fresh` (§2.3): each document confirmed within its 60 s horizon
/// at the window's end, by the window's subscription or the GET's reply
/// against a trusted clock; stale, or deleted, is the finding.
fn config_fresh_case(subject: &str, f: Judged) -> ConformCase {
    const C: CaseId = CaseId::ConfigFresh;
    match f.verdict {
        Verdict::Fresh => ConformCase::passed(C, subject, f.reason.says()),
        Verdict::Stale => ConformCase::failed(
            C,
            subject,
            format!(
                "{}: an owner confirms its view and its status at least every 30 s, by a change \
                 or a re-put (config.v1 §2.3, freshness.v1 §2.4)",
                f.reason.says()
            ),
        ),
        Verdict::NotAsked => ConformCase::failed(
            C,
            subject,
            "deleted while its owner runs: an owner MUST NOT delete it (config.v1 §2.3)",
        ),
        Verdict::Unobservable => ConformCase::unobservable(
            C,
            subject,
            format!(
                "{} ({}){}",
                f.reason.says(),
                f.reason.as_str(),
                if f.reason == Reason::ClockUntrusted {
                    "; a reply is aged only against a clock trusted to the HLC delta, measured \
                     on a live put during the window (--for 31 hears a re-put) or on the \
                     operator's word (--clocks-synced, freshness.v1 §2.6)"
                } else {
                    ""
                }
            ),
        ),
    }
}

/// `config-view` (§2.2, §2.3, §2.15): what a cold reader can check of a view
/// without changing anything.
fn config_view_case(
    obs: &ConformObservation,
    view: Option<&zenkey_model::config::ConfigView>,
    status: Option<&zenkey_model::config::ConfigStatus>,
    stamp: Option<&crate::bus::health::Stamped>,
) -> ConformCase {
    const C: CaseId = CaseId::ConfigView;
    const S: &str = "state/view";
    let Some(v) = view else {
        return ConformCase::unobservable(C, S, "no view was read and decoded");
    };
    let mut broken: Vec<String> = Vec::new();
    if v.service != obs.address.to_string() {
        broken.push(format!(
            "it names service {:?}, not {} (§2.3)",
            v.service, obs.address
        ));
    }
    if let Ok(o) = &obs.presence {
        let instances: BTreeSet<String> = o
            .instances()
            .into_iter()
            .filter(|(a, _)| a == &obs.address)
            .map(|(_, i)| i.to_string())
            .collect();
        if !instances.is_empty() && !instances.contains(&v.instance) {
            broken.push(format!(
                "its instance {} is none of the instances presence shows ({}) (§2.3, core §1.5)",
                v.instance,
                instances.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
    }
    let bound = stated(obs, zenkey::config_v1::SET)
        .into_iter()
        .flatten()
        .max()
        .map_or(zenkey_model::config::MAX_GROUPS, |b| {
            usize::try_from(b)
                .unwrap_or(usize::MAX)
                .min(zenkey_model::config::MAX_GROUPS)
        });
    if v.groups.len() > bound {
        broken.push(format!(
            "{} groups, more than set/{{group}}'s bound of {bound} (§2.2)",
            v.groups.len()
        ));
    }
    let mut names = BTreeSet::new();
    for g in &v.groups {
        if g.name.is_empty() || !names.insert(g.name.as_str()) {
            broken.push(format!(
                "group name {:?} is empty or repeated (§2.2)",
                g.name
            ));
        }
        let mut params = BTreeSet::new();
        for p in &g.parameters {
            let at = format!("{}.{}", g.name, p.name);
            if p.name.is_empty() || !params.insert(p.name.as_str()) {
                broken.push(format!("parameter {at:?} is empty or repeated (§2.2)"));
            }
            if let zenkey_model::config::Kind::Integer {
                min: Some(lo),
                max: Some(hi),
                ..
            } = &p.kind
                && lo > hi
            {
                broken.push(format!("{at}: min {lo} above max {hi} (§2.2)"));
            }
            if p.sensitive && (p.value.is_some() || p.startup.is_some()) {
                broken.push(format!(
                    "{at} is sensitive, and the view carries its value or startup value \
                     (§2.15)"
                ));
            }
            if p.startup.is_some() && p.startup == p.value {
                broken.push(format!(
                    "{at} shows a startup value equal to its running value: startup is present \
                     only when they differ (§2.3)"
                ));
            }
            if p.sensitive
                && status
                    .and_then(|s| s.values.get(&g.name))
                    .is_some_and(|vals| vals.contains_key(&p.name))
            {
                broken.push(format!(
                    "{at} is sensitive, and the status carries its value (§2.15)"
                ));
            }
        }
    }
    if let (Some(p), Some(stamp)) = (&v.pending, stamp) {
        match zenkey_model::config::Time::parse(&p.deadline) {
            None => broken.push(format!(
                "its pending change's deadline {:?} is no RFC 3339 instant (§2.8)",
                p.deadline
            )),
            Some(deadline) => {
                let put = stamp
                    .time
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
                    .unwrap_or(0);
                let grace = crate::judge::doctor::OVERDUE_GRACE.as_millis();
                if put - deadline.millis() > i64::try_from(grace).unwrap_or(i64::MAX) {
                    broken.push(format!(
                        "put by its own clock more than {}s after its pending change's deadline \
                         {}, it still lists change {} pending (§2.11)",
                        crate::judge::doctor::OVERDUE_GRACE.as_secs(),
                        p.deadline,
                        p.token
                    ));
                }
            }
        }
    }
    if broken.is_empty() {
        ConformCase::passed(
            C,
            S,
            format!(
                "{} group(s), {} parameter(s), well-formed: its own address and instance, \
                 names unique, bounds ordered, no sensitive value carried",
                v.groups.len(),
                v.groups.iter().map(|g| g.parameters.len()).sum::<usize>()
            ),
        )
    } else {
        ConformCase::failed(C, S, broken.join("; "))
    }
}

/// A silence on a probe: a present owner owes an answer (O3), unless access
/// control refused the call, which no tool can observe (O5).
fn config_silent(c: CaseId, subject: &str, present: bool, granted: bool) -> ConformCase {
    if present && !granted {
        ConformCase::unobservable(
            c,
            subject,
            format!("the service holds its tokens, and the probe drew silence: {UNGRANTED}"),
        )
    } else if present {
        ConformCase::failed(
            c,
            subject,
            "the service holds its tokens, and the probe drew neither a value nor an envelope: \
             every call that reaches an owner's queryable MUST get one or the other (O3)",
        )
    } else {
        ConformCase::unobservable(
            c,
            subject,
            "silence, and no token of the service visible to attribute it",
        )
    }
}

/// `config-refusal`: one probe, refused as the text names it.
fn config_refusal_case(p: &ConfigProbe, present: bool, granted: bool) -> ConformCase {
    const C: CaseId = CaseId::ConfigRefusal;
    let s = p.subject.as_str();
    let (codes, rule) = match &p.expect {
        ProbeExpect::Refused { codes, rule } => (*codes, *rule),
        _ => (&[][..], ""),
    };
    let report = match &p.outcome {
        ProbeOutcome::NotMade(why) => return ConformCase::not_asked(C, s, why.clone()),
        ProbeOutcome::Fanout(seen) => {
            return fanout_refused_as(C, s, seen.as_ref(), present, granted);
        }
        ProbeOutcome::Call(Err(e)) => {
            return ConformCase::unobservable(C, s, format!("the probe could not be made: {e}"));
        }
        ProbeOutcome::Call(Ok(r)) => r,
    };
    let expected = codes
        .iter()
        .map(|(code, cause)| match cause {
            Some(c) => format!("{code}, cause {c}"),
            None => (*code).to_owned(),
        })
        .collect::<Vec<_>>()
        .join(" or ");
    match &report.answer {
        ConfigActAnswer::Refused { refusal } => {
            let said = match &refusal.cause {
                Some(c) => format!("{}, cause {c}", refusal.code),
                None => refusal.code.clone(),
            };
            if codes.iter().any(|(code, cause)| {
                *code == refusal.code && cause.map(str::to_owned) == refusal.cause
            }) {
                ConformCase::passed(C, s, format!("refused {said}: {rule}"))
            } else if refusal.code == "busy" {
                ConformCase::unobservable(
                    C,
                    s,
                    "refused busy: an act was in flight, which every row after it waits on \
                     (config.v1 §2.5, row 1, §2.7); probe again",
                )
            } else {
                ConformCase::failed(C, s, format!("refused {said}, not {expected}: {rule}"))
            }
        }
        ConfigActAnswer::Applied { .. }
        | ConfigActAnswer::Pending { .. }
        | ConfigActAnswer::View { .. }
        | ConfigActAnswer::Status { .. }
        | ConfigActAnswer::Record { .. } => ConformCase::failed(
            C,
            s,
            format!(
                "answered with a value where {expected} is owed: {rule} (the probe was a dry run \
                 against a revision no owner holds, so it changed nothing)"
            ),
        ),
        ConfigActAnswer::Undecodable { reason, .. } => ConformCase::failed(
            C,
            s,
            format!(
                "a value reply that is not the reply type ({reason}), where {expected} is owed"
            ),
        ),
        ConfigActAnswer::Silent { .. } => config_silent(C, s, present, granted),
    }
}

/// A dry run's would-be view judged against the view read first (§2.9);
/// `would_be`, a `config.v2` record's bit, set (v2 §2.9).
#[allow(clippy::too_many_arguments)]
fn dry_run_read(
    case: CaseId,
    s: &str,
    view: &zenkey_model::config::ConfigView,
    got: &zenkey_model::config::ConfigView,
    group: &str,
    parameter: &str,
    value: &zenkey_model::config::Value,
    would_be: Option<bool>,
) -> ConformCase {
    let mut broken = Vec::new();
    if got.revision != view.revision {
        broken.push(format!(
            "the revision moved, {} to {}",
            view.revision, got.revision
        ));
    }
    if got.pending != view.pending {
        broken.push("the pending change differs".to_owned());
    }
    if got.last_change != view.last_change {
        broken.push("the last change differs".to_owned());
    }
    if would_be == Some(false) {
        broken.push(
            "its record's would_be is clear: a dry run's reply sets it (config.v2 §2.9)".to_owned(),
        );
    }
    let shown = got
        .groups
        .iter()
        .find(|g| g.name == group)
        .and_then(|g| g.parameters.iter().find(|q| q.name == parameter));
    match shown {
        Some(q)
            if q.value.as_ref() == Some(value)
                && q.source == Some(zenkey_model::config::Source::Runtime) => {}
        Some(q) => broken.push(format!(
            "{group}.{parameter} reads {} at source {}, not {value} at runtime",
            q.value
                .as_ref()
                .map_or("no value".to_owned(), ToString::to_string),
            q.source.map_or("none", |s| s.as_str())
        )),
        None => broken.push(format!("the would-be view lacks {group}.{parameter}")),
    }
    if broken.is_empty() {
        ConformCase::passed(
            case,
            s,
            format!(
                "applied: {group}.{parameter} at runtime, revision {} and the changes as \
                         they were",
                view.revision
            ),
        )
    } else {
        ConformCase::failed(
            case,
            s,
            format!(
                "a dry run's view is the view with its values applied, touching nothing \
                         else (config.v1 §2.9): {}",
                broken.join("; ")
            ),
        )
    }
}

/// `config-dry-run` (§2.9): a dry run of a hot, writable group's running
/// value answers `applied`, the would-be view: that parameter at `source:
/// runtime`, the revision, the pending change and the last change as they
/// were.
fn config_dry_run_case(p: &ConfigProbe, present: bool, granted: bool) -> ConformCase {
    const C: CaseId = CaseId::ConfigDryRun;
    let s = p.subject.as_str();
    let report = match &p.outcome {
        ProbeOutcome::NotMade(why) => return ConformCase::not_asked(C, s, why.clone()),
        ProbeOutcome::Call(Err(e)) => {
            return ConformCase::unobservable(C, s, format!("the dry run could not be made: {e}"));
        }
        ProbeOutcome::Call(Ok(r)) => r,
        ProbeOutcome::Fanout(_) => {
            return ConformCase::not_asked(C, s, "not a dry run");
        }
    };
    let ProbeExpect::DryRun {
        view,
        group,
        parameter,
        value,
    } = &p.expect
    else {
        return ConformCase::not_asked(C, s, "not a dry run");
    };
    match &report.answer {
        ConfigActAnswer::Applied { view: got } => {
            dry_run_read(C, s, view, got, group, parameter, value, None)
        }
        ConfigActAnswer::Record {
            view: got, record, ..
        } => dry_run_read(
            C,
            s,
            view,
            got,
            group,
            parameter,
            value,
            Some(record.would_be),
        ),
        ConfigActAnswer::Pending { .. } => ConformCase::failed(
            C,
            s,
            "a dry run of a hot group answered pending: a dry run answers applied, the would-be \
             view (config.v1 §2.9)",
        ),
        ConfigActAnswer::Refused { refusal } if refusal.code == "busy" => {
            ConformCase::unobservable(
                C,
                s,
                "refused busy: an act was in flight, or a change came pending since the view was \
                 read (config.v1 §2.5, rows 1 and 5); probe again",
            )
        }
        ConfigActAnswer::Refused { refusal } => ConformCase::failed(
            C,
            s,
            format!(
                "refused {}: a dry run of the running values passes every row a set is checked \
                 by, 1 to 11 (config.v1 §2.9)",
                refusal.code
            ),
        ),
        ConfigActAnswer::View { .. } | ConfigActAnswer::Status { .. } => ConformCase::failed(
            C,
            s,
            "answered a control operation's reply: a set answers applied or pending (config.v1 \
             §3)",
        ),
        ConfigActAnswer::Undecodable { reason, .. } => ConformCase::failed(
            C,
            s,
            format!("a value reply that is not a SetReply: {reason}"),
        ),
        ConfigActAnswer::Silent { .. } => config_silent(C, s, present, granted),
    }
}

/// A stamp's time, as [`crate::bus::consume::stamp`] writes it (RFC 3339).
fn stamp_time(s: &Stamp) -> Option<SystemTime> {
    zenoh::time::NTP64::parse_rfc3339(&s.time)
        .ok()
        .map(|t| t.to_system_time())
}

/// The window's measurements of every stamping clock, across every
/// resource's subscription, as one reading's (`freshness.v1` §2.6,
/// ground 2, 0.2).
fn clock_offsets(obs: &ConformObservation) -> BTreeMap<String, ClockMeasure> {
    let mut out: BTreeMap<String, ClockMeasure> = BTreeMap::new();
    for h in obs.heard.values().flatten() {
        for (clock, m) in &h.clocks {
            out.entry(zid_value(clock))
                .and_modify(|all| *all = all.merge(*m))
                .or_insert(*m);
        }
    }
    out
}

/// `freshness.v1` (#720): every member of a stream or state resource that
/// declares a horizon, from the window's deliveries (§2.5) and the GET's
/// replies (§2.6), its observations combined (§2.7), all judged at the
/// window's end; the resource's verdict is §5's second question. A reply's
/// stamp is aged only against a clock trusted to the delta: on the
/// operator's word (`clocks_synced`), or measured on a live put of the
/// same clock in this window.
fn freshness(
    obs: &ConformObservation,
    r: &Resource,
    name: &str,
    heard: Option<&Result<Heard, String>>,
    get: Option<&Result<StateReport, String>>,
    clocks: &BTreeMap<String, ClockMeasure>,
) -> ConformCase {
    const C: CaseId = CaseId::Freshness;
    let h = fresh::horizon_of(r);
    match &h {
        Horizon::Undeclared => {
            return ConformCase::not_asked(
                C,
                name,
                "it declares no freshness.ttl_s, so its freshness is not asked (freshness.v1 \
                 §2.3)",
            );
        }
        Horizon::Ignored => {
            return ConformCase::not_asked(
                C,
                name,
                "an event's freshness.ttl_s is ignored: an occurrence is never confirmed again \
                 (freshness.v1 §2.2)",
            );
        }
        Horizon::Invalid(v) => {
            return ConformCase::unobservable(
                C,
                name,
                format!(
                    "its freshness.ttl_s, {v}, is not a horizon: a whole number of seconds from \
                     0 to 2^53-1 (freshness.v1 §2.1)"
                ),
            );
        }
        Horizon::Never | Horizon::Within(_) => {}
    }
    let delta = fresh::DEFAULT_DELTA;
    let trust = |clock: &str| {
        if obs.spec.clocks_synced {
            return ClockTrust::Trusted { delta };
        }
        clocks
            .get(&zid_value(clock))
            .map_or(ClockTrust::Untrusted, |m| m.trust(delta))
    };
    let mut members: BTreeMap<String, Vec<Observation>> = BTreeMap::new();
    let sub = match heard {
        Some(Ok(h)) => Some(h),
        _ => None,
    };
    if let Some(h) = sub {
        for (k, o) in &h.members {
            members.entry(k.clone()).or_default().push(*o);
        }
    }
    if let (Some(Ok(g)), Some(at)) = (get, obs.read_at) {
        for row in &g.rows {
            // A snapshot's entry is aged from its confirmation, a per-key
            // reply from its stamp (`freshness.v2` §2.6; #977's E3).
            let stamp = row.last_confirmation.as_ref().or(row.timestamp.as_ref());
            let reply = match &row.value {
                StateValue::Deleted => Reply::Delete,
                StateValue::Value { .. } => Reply::Put {
                    stamp_age: stamp.and_then(stamp_time).map(|t| StampAge::between(t, at)),
                },
            };
            let clock = stamp.map_or(ClockTrust::Untrusted, |s| trust(&s.clock));
            members
                .entry(row.key.clone())
                .or_default()
                .push(Observation::Got {
                    reply: Some(reply),
                    clock,
                });
        }
        // Delivered in the window, and absent from the GET's answer.
        for (k, os) in &mut members {
            if !g.rows.iter().any(|row| &row.key == k) {
                os.push(Observation::Got {
                    reply: None,
                    clock: ClockTrust::Untrusted,
                });
            }
        }
    }
    // Answered by the GET, and never delivered while the window listened.
    if let Some(h) = sub {
        for (k, os) in &mut members {
            if !h.members.contains_key(k) {
                os.push(Observation::Subscribed {
                    last: None,
                    listened: h.listened,
                    complete: true,
                });
            }
        }
    }
    let judged: Vec<(String, Judged)> = members
        .iter()
        .map(|(k, os)| (k.clone(), fresh::judge_all(&h, os)))
        .collect();
    let with = |v: Verdict| -> Vec<&(String, Judged)> {
        judged.iter().filter(|(_, j)| j.verdict == v).collect()
    };
    let horizon = match &h {
        Horizon::Within(t) => format!("its horizon of {} s", t.as_secs()),
        _ => "ttl_s = 0".to_owned(),
    };
    let first = |of: &[&(String, Judged)]| -> String {
        let (k, j) = of[0];
        let more = if of.len() > 1 {
            format!(", and {} more", of.len() - 1)
        } else {
            String::new()
        };
        format!("{k}: {}{more}", j.reason.says())
    };
    let stale = with(Verdict::Stale);
    if !stale.is_empty() {
        return ConformCase::failed(
            C,
            name,
            format!(
                "{} of {} member(s) stale against {horizon}, as this run observed them: {} \
                 (freshness.v1 §2.5–§2.7) — a finding about the value, never the owner's \
                 presence",
                stale.len(),
                judged.len(),
                first(&stale)
            ),
        );
    }
    let unseen = with(Verdict::Unobservable);
    if !unseen.is_empty() {
        let hint = if unseen
            .iter()
            .any(|(_, j)| j.reason == Reason::ClockUntrusted)
        {
            "; a reply is aged only against a clock trusted to the HLC delta, measured on a live \
             put of the same clock or on the operator's word (--clocks-synced, freshness.v1 \
             §2.6)"
        } else {
            ""
        };
        return ConformCase::unobservable(
            C,
            name,
            format!(
                "{} of {} member(s) could not be aged against {horizon}: {}{hint}",
                unseen.len(),
                judged.len(),
                first(&unseen)
            ),
        );
    }
    let fresh_ones = with(Verdict::Fresh);
    if fresh_ones.is_empty() {
        return ConformCase::unobservable(
            C,
            name,
            if judged.is_empty() {
                "no member was delivered in the window or answered by the GET: nothing to age \
                 (freshness.v1 §5)"
                    .to_owned()
            } else {
                format!(
                    "every member read ({}) is deleted: no value to age",
                    judged.len()
                )
            },
        );
    }
    ConformCase::passed(
        C,
        name,
        format!(
            "{} member(s) fresh against {horizon}{}",
            fresh_ones.len(),
            match &h {
                Horizon::Never => ", never stale".to_owned(),
                _ => format!(
                    ", the last confirmation within it, by this run's receive clock or a reply's \
                     stamp against a clock trusted to {} ms",
                    delta.as_millis()
                ),
            }
        ),
    )
}

fn forbids_fanout(r: &Resource) -> bool {
    matches!(&r.body, Body::Operation(op) if op.fanout != Fanout::Allowed)
        && r.template.has_params()
}

/// §8.2, §8.4: the claimed bundle, as its holders served it. An owner
/// off a first hop holds it (§8.2 step 3), so none served is its
/// violation. One on a first hop holds none, and its deployment holds it
/// on this side of the hop, in a holder there or given to each reader
/// (§8.4), so none served is no case of the owner's: not asked
/// (`ConformSpec::first_hop`, the face policy's word, observer §3.11).
fn contract_served(obs: &ConformObservation, fp: &str) -> ConformCase {
    let subject = format!("{} {fp}", obs.iface);
    let rest = if obs.revision.is_some() {
        " — the suite judges the rest against the revision this reader holds (--contracts, or \
         a standard one compiled in)"
    } else {
        ""
    };
    let hop = obs.spec.first_hop;
    match &obs.served {
        None => ConformCase::unobservable(CaseId::ContractServed, subject, "not retrieved"),
        Some(Err(e)) => ConformCase::unobservable(
            CaseId::ContractServed,
            subject,
            format!("the retrieval could not be put on the bus: {e}"),
        ),
        Some(Ok(ContractState::Held(_))) if hop => ConformCase::passed(
            CaseId::ContractServed,
            subject,
            "on a first hop, the owner holds no bundle (§8.2, §8.4): a holder on this side of \
             its hop served the one the descriptor names, and it verified",
        ),
        Some(Ok(ContractState::Held(_))) => ConformCase::passed(
            CaseId::ContractServed,
            subject,
            "a holder served the bundle the descriptor names, and it verified",
        ),
        Some(Ok(ContractState::Unavailable { refused })) => {
            let replies = if refused.is_empty() {
                "no reply".to_owned()
            } else {
                format!("refused: {}", refused.join(", "))
            };
            if hop {
                ConformCase::not_asked(
                    CaseId::ContractServed,
                    subject,
                    format!(
                        "on a first hop (the face policy lists it on a device face), an owner \
                         holds no bundle (§8.2, §8.4), and no holder on this side of its hop \
                         served one that verified ({replies}): the deployment holds it here or \
                         gives it to each reader (§8.4), never the owner's violation{rest}"
                    ),
                )
            } else {
                ConformCase::failed(
                    CaseId::ContractServed,
                    subject,
                    format!(
                        "no holder served a bundle that verified ({replies}): an owner off a \
                         first hop holds the bundle of every interface it implements (§8.2), \
                         one on a first hop none, which --face-policy tells (observer §3.11), \
                         and a consumer never decodes with an unverified one{rest}"
                    ),
                )
            }
        }
        Some(Ok(ContractState::Unreadable { reason })) => ConformCase::failed(
            CaseId::ContractServed,
            subject,
            format!("a bundle verified, and its contract does not read: {reason}"),
        ),
    }
}

/// The values a resource's subscription delivered.
fn puts(h: &Heard) -> impl Iterator<Item = (&str, &PayloadRendering, &Conformance)> {
    h.samples.iter().filter_map(|s| match &s.event {
        WatchEvent::Put {
            payload,
            conformance,
            ..
        } => Some((s.key.as_str(), &**payload, conformance)),
        WatchEvent::Delete => None,
    })
}

/// The values a state GET answered.
fn rows(g: &StateReport) -> impl Iterator<Item = (&str, &PayloadRendering)> {
    g.rows.iter().filter_map(|r| match &r.value {
        StateValue::Value { payload } => Some((r.key.as_str(), &**payload)),
        StateValue::Deleted => None,
    })
}

/// "judged N of M delivered", when the cap kept fewer than arrived.
fn capped(h: &Heard) -> String {
    if h.received as usize > h.samples.len() {
        format!(
            " (judged the first {} of {} delivered)",
            h.samples.len(),
            h.received
        )
    } else {
        String::new()
    }
}

/// §8.2: an exposed stream, state or event resource is served when the
/// window heard it or a state GET answered for it.
fn resource_served(
    obs: &ConformObservation,
    r: &Resource,
    name: &str,
    heard: Option<&Result<Heard, String>>,
    get: Option<&Result<StateReport, String>>,
) -> ConformCase {
    const C: CaseId = CaseId::ResourceServed;
    let w = obs.spec.window.as_secs_f64();
    let h = match heard {
        Some(Ok(h)) => h,
        Some(Err(e)) => {
            return ConformCase::unobservable(C, name, format!("the subscription failed: {e}"));
        }
        None => return ConformCase::unobservable(C, name, "not subscribed"),
    };
    let replies = match get {
        Some(Ok(g)) => g.rows.len(),
        _ => 0,
    };
    if h.received > 0 || replies > 0 {
        let mut what = Vec::new();
        if h.received > 0 {
            what.push(format!("{} sample(s) in the {w}s window", h.received));
        }
        if replies > 0 {
            what.push(format!("{replies} state repl(ies)"));
        }
        return ConformCase::passed(C, name, what.join(", "));
    }
    let rare = match (&r.kind, &r.body) {
        (Kind::Event, Body::Data(d)) => d
            .rate
            .map(|rate| format!(" (an event, its declared rate {rate})"))
            .unwrap_or_default(),
        _ => String::new(),
    };
    ConformCase::unobservable(
        C,
        name,
        format!(
            "nothing heard in the {w}s window{}{rare}: a resource with nothing to say is not \
             unserved, and silence is not a verdict — listen longer with --for",
            if r.kind == Kind::State {
                ", and the state GET drew no reply"
            } else {
                ""
            }
        ),
    )
}

/// §7.2, §7.3: every value, from the window and the GET, against its type.
fn payload_type(
    rev: &Revision,
    r: &Resource,
    name: &str,
    heard: Option<&Result<Heard, String>>,
    get: Option<&Result<StateReport, String>>,
) -> ConformCase {
    const C: CaseId = CaseId::PayloadType;
    if let Body::Data(d) = &r.body
        && let TypeId::Raw { media_type, .. } = &d.type_
    {
        return ConformCase::not_asked(
            C,
            name,
            format!("a raw type ({media_type}) declares no structure to check bytes against"),
        );
    }
    let mut judged: Vec<(String, Conformance)> = Vec::new();
    let mut note = String::new();
    if let Some(Ok(h)) = heard {
        judged.extend(puts(h).map(|(k, _, c)| (k.to_owned(), c.clone())));
        note = capped(h);
    }
    if let Some(Ok(g)) = get {
        judged.extend(rows(g).map(|(k, p)| (k.to_owned(), conformance(rev, p))));
    }
    let checked: Vec<&(String, Conformance)> = judged
        .iter()
        .filter(|(_, c)| !matches!(c, Conformance::NotChecked { .. }))
        .collect();
    if checked.is_empty() {
        let why = judged
            .iter()
            .find_map(|(_, c)| match c {
                Conformance::NotChecked { reason } => Some(reason.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "no value arrived to check".to_owned());
        return ConformCase::unobservable(C, name, why);
    }
    let bad: Vec<String> = checked
        .iter()
        .filter_map(|(k, c)| match c {
            Conformance::Invalid { violations } => Some(format!("{k}: {}", violations.join("; "))),
            Conformance::Undecodable { declared, reason } => {
                Some(format!("{k}: does not decode as {declared}: {reason}"))
            }
            _ => None,
        })
        .collect();
    if let Some(first) = bad.first() {
        return ConformCase::failed(
            C,
            name,
            format!(
                "{} of {} value(s) do not conform to the declared type{note}; the first, {first}",
                bad.len(),
                checked.len()
            ),
        );
    }
    ConformCase::passed(
        C,
        name,
        format!(
            "{} value(s) decode as the declared type and satisfy it{note}",
            checked.len()
        ),
    )
}

/// §2.4: every sample the window heard, against the declared QoS.
fn qos(name: &str, heard: Option<&Result<Heard, String>>) -> ConformCase {
    const C: CaseId = CaseId::Qos;
    let h = match heard {
        Some(Ok(h)) => h,
        Some(Err(e)) => {
            return ConformCase::unobservable(C, name, format!("the subscription failed: {e}"));
        }
        None => return ConformCase::unobservable(C, name, "not subscribed"),
    };
    if h.samples.is_empty() {
        return ConformCase::unobservable(
            C,
            name,
            "no sample arrived: a state GET's replies ride the caller's QoS, so only a sample \
             shows the owner's",
        );
    }
    let off: Vec<&crate::report::WatchSample> = h
        .samples
        .iter()
        .filter(|s| s.qos_mismatch.is_some())
        .collect();
    if let Some(first) = off.first() {
        let m = first.qos_mismatch.as_ref().expect("filtered");
        return ConformCase::failed(
            C,
            name,
            format!(
                "{} of {} sample(s) rode off the declared QoS{}; the first, {}: {} — an owner \
                 MUST publish with its contract's QoS",
                off.len(),
                h.samples.len(),
                capped(h),
                first.key,
                m.summary()
            ),
        );
    }
    ConformCase::passed(
        C,
        name,
        format!(
            "{} sample(s), every one on the declared priority, congestion control and \
             express{}",
            h.samples.len(),
            capped(h)
        ),
    )
}

/// S1: every mutation and reply carries the owner's in-band stamp (core
/// §4.3), which is the owner's since only the owner writes its payload
/// (observer §4.4). On a resource §4.3's table lists (`table`), each also
/// carries a Zenoh timestamp the owner set, its clock the descriptor's
/// `meta.zid`: there a missing or foreign one is the finding. Off the
/// table a Zenoh timestamp is a router's, the reader's or none, and is not
/// judged.
fn state_stamp(
    name: &str,
    owners: &BTreeSet<String>,
    admin: Option<&Result<AdminSpace, String>>,
    heard: Option<&Result<Heard, String>>,
    get: Option<&Result<StateReport, String>>,
    table: bool,
) -> ConformCase {
    const C: CaseId = CaseId::StateStamp;
    type Seen = (String, Option<crate::report::InbandStamp>, Option<String>);
    let mut stamps: Vec<Seen> = Vec::new();
    if let Some(Ok(h)) = heard {
        stamps.extend(h.samples.iter().map(|s| {
            (
                s.key.clone(),
                s.inband.clone(),
                s.timestamp.as_ref().map(|t| t.clock.clone()),
            )
        }));
    }
    if let Some(Ok(g)) = get {
        stamps.extend(g.rows.iter().map(|r| {
            (
                r.key.clone(),
                r.inband.clone(),
                r.timestamp.as_ref().map(|t| t.clock.clone()),
            )
        }));
    }
    if stamps.is_empty() {
        return ConformCase::unobservable(C, name, "no mutation and no reply arrived to attribute");
    }
    let bare: Vec<&String> = stamps
        .iter()
        .filter(|(_, i, _)| i.is_none())
        .map(|(k, _, _)| k)
        .collect();
    let mut why = Vec::new();
    if let Some(k) = bare.first() {
        why.push(format!(
            "{} with no in-band stamp (e.g. {k}): every state mutation MUST carry its \
             envelope's run and seq (§4.3)",
            bare.len()
        ));
    }
    if !table {
        if why.is_empty() {
            return ConformCase::passed(
                C,
                name,
                format!(
                    "{} mutation(s) and repl(ies), every one stamped in band by its owner \
                     ({}); off core §4.3's table, a Zenoh timestamp is a router's or none, \
                     and is not judged",
                    stamps.len(),
                    runs(stamps.iter().filter_map(|(_, i, _)| i.as_ref()))
                ),
            );
        }
        return ConformCase::failed(
            C,
            name,
            format!(
                "of {} mutation(s) and repl(ies), {}",
                stamps.len(),
                why.join("; ")
            ),
        );
    }
    // Core §4.3's table: the owner's Zenoh timestamp beside the in-band
    // stamp, told by its clock (observer §4.4). A missing one is the
    // finding whoever's clock the others are on.
    let unstamped: Vec<&String> = stamps
        .iter()
        .filter(|(_, _, c)| c.is_none())
        .map(|(k, _, _)| k)
        .collect();
    if owners.is_empty() && why.is_empty() && unstamped.is_empty() {
        return ConformCase::unobservable(
            C,
            name,
            "on core §4.3's table, and no descriptor states its session's zid (`meta.zid`): \
             whose clock is the owner's cannot be told — unattributable, never foreign",
        );
    }
    let foreign: Vec<(String, String)> = stamps
        .iter()
        .filter(|_| !owners.is_empty())
        .filter_map(|(k, _, c)| {
            let c = c.as_ref()?;
            (!owners.contains(&zid_value(c))).then(|| (k.clone(), c.clone()))
        })
        .collect();
    if let Some(k) = unstamped.first() {
        why.push(format!(
            "{} with no Zenoh timestamp (e.g. {k}): on core §4.3's table every mutation MUST \
             also carry one the owner set",
            unstamped.len()
        ));
    }
    if let Some((k, c)) = foreign.first() {
        why.push(format!(
            "{} stamped by clock {c} (e.g. {k}), not the owner's session",
            foreign.len()
        ));
    }
    if !why.is_empty() {
        let session = if owners.is_empty() {
            "no descriptor names the owner's session".to_owned()
        } else {
            format!(
                "the owner's session is {}",
                owners.iter().cloned().collect::<Vec<_>>().join(", ")
            )
        };
        return ConformCase::failed(
            C,
            name,
            format!(
                "of {} mutation(s) and repl(ies), {}; {session}",
                stamps.len(),
                why.join("; "),
            ),
        );
    }
    // §4.2 "A tool's S1 check" (0.17): the owner's own Zenoh timestamp
    // passes only against the routers this run verified.
    if let Err(why) = s1_premise(admin, owners) {
        return ConformCase::unobservable(C, name, why);
    }
    ConformCase::passed(
        C,
        name,
        format!(
            "{} mutation(s) and repl(ies), every one stamped in band by its owner ({}) and, on \
             core §4.3's table, by the owner's own session, compared by value, against {} \
             verified router(s)",
            stamps.len(),
            runs(stamps.iter().filter_map(|(_, i, _)| i.as_ref())),
            admin
                .and_then(|a| a.as_ref().ok())
                .map_or(0, |a| a.routers.len())
        ),
    )
}

/// The runs in-band stamps were written under, in words: `run 0003`, or
/// `runs 0003, 0004`.
fn runs<'a>(stamps: impl Iterator<Item = &'a crate::report::InbandStamp>) -> String {
    let runs: BTreeSet<&str> = stamps.map(|s| s.run.as_str()).collect();
    let list = runs.iter().copied().collect::<Vec<_>>().join(", ");
    if runs.len() == 1 {
        format!("run {list}")
    } else {
        format!("runs {list}")
    }
}

/// S2: the owner answers a GET over the resource, each reply carrying its
/// mutation's in-band stamp, and on core §4.3's table (`table`) its Zenoh
/// timestamp too.
fn state_get(name: &str, get: Option<&Result<StateReport, String>>, table: bool) -> ConformCase {
    const C: CaseId = CaseId::StateGet;
    let g = match get {
        Some(Ok(g)) => g,
        Some(Err(e)) => return ConformCase::unobservable(C, name, format!("the GET failed: {e}")),
        None => return ConformCase::unobservable(C, name, "not asked for"),
    };
    if g.rows.is_empty() {
        return ConformCase::unobservable(
            C,
            name,
            format!(
                "the GET (`{}`) drew no reply within {}s: a member the owner has not written is \
                 absent from its answer, which no reader can tell from a reply that has not \
                 crossed (§8.2) — silence is not a verdict",
                g.selectors.join("`, `"),
                g.timeout_s
            ),
        );
    }
    let bare: Vec<&str> = g
        .rows
        .iter()
        .filter(|r| r.inband.is_none())
        .map(|r| r.key.as_str())
        .collect();
    if let Some(first) = bare.first() {
        return ConformCase::failed(
            C,
            name,
            format!(
                "{} of {} repl(ies) carry no in-band stamp (e.g. {first}): a GET reply MUST \
                 carry the in-band stamp of the mutation it represents",
                bare.len(),
                g.rows.len()
            ),
        );
    }
    if table {
        let untimed: Vec<&str> = g
            .rows
            .iter()
            .filter(|r| r.timestamp.is_none())
            .map(|r| r.key.as_str())
            .collect();
        if let Some(first) = untimed.first() {
            return ConformCase::failed(
                C,
                name,
                format!(
                    "{} of {} repl(ies) carry no Zenoh timestamp (e.g. {first}): on core \
                     §4.3's table, a GET reply MUST carry its mutation's",
                    untimed.len(),
                    g.rows.len()
                ),
            );
        }
        return ConformCase::passed(
            C,
            name,
            format!(
                "{} repl(ies), each with its mutation's in-band stamp and, on core §4.3's \
                 table, its Zenoh timestamp",
                g.rows.len()
            ),
        );
    }
    ConformCase::passed(
        C,
        name,
        format!(
            "{} repl(ies), each with its mutation's in-band stamp",
            g.rows.len()
        ),
    )
}

/// Why a present owner's silence is not the O3 finding without the
/// operator's word (§5.1, 0.17).
const UNGRANTED: &str = "an access-control refusal is silent too (O5), and no tool can observe \
                         its grants (§11.3); this is the O3 finding only when the operator says \
                         the grants let this tool call (§5.1)";

/// O1–O7: what one call drew.
fn operation(
    obs: &ConformObservation,
    rev: &Revision,
    name: &str,
    call: Result<&OperationReport, &String>,
    present: bool,
) -> ConformCase {
    const C: CaseId = CaseId::Operation;
    let report = match call {
        Ok(r) => r,
        Err(e) => {
            return ConformCase::unobservable(C, name, format!("the call could not be made: {e}"));
        }
    };
    let t = report.timeout_s;
    let response = |reply: &PayloadRendering| -> Option<String> {
        match conformance(rev, reply) {
            Conformance::Invalid { violations } => Some(format!(
                "a value reply does not satisfy the response type: {}",
                violations.join("; ")
            )),
            Conformance::Undecodable { declared, reason } => Some(format!(
                "a value reply does not decode as {declared}: {reason}"
            )),
            _ => None,
        }
    };
    let silent = |present_now: bool| {
        if present_now && !obs.spec.calls_granted {
            ConformCase::unobservable(
                C,
                name,
                format!(
                    "{} holds its tokens, and the call drew silence within {t}s: {UNGRANTED}",
                    obs.address
                ),
            )
        } else if present_now {
            ConformCase::failed(
                C,
                name,
                format!(
                    "{} holds its tokens, and the call drew neither a value nor an envelope \
                     within {t}s: every call that reaches an owner's queryable MUST get one or \
                     the other, never silence (O3) — unless access control refused it, which \
                     returns empty too (O5)",
                    obs.address
                ),
            )
        } else {
            ConformCase::unobservable(
                C,
                name,
                format!(
                    "silence within {t}s, and presence cannot attribute it: no token of {} \
                     visible to this reader",
                    obs.address
                ),
            )
        }
    };
    match &report.answer {
        OperationAnswer::Value { reply, .. } => match response(reply) {
            Some(why) => ConformCase::failed(C, name, why),
            None => ConformCase::passed(
                C,
                name,
                format!("answered with a value on its own key, {}", reply.key),
            ),
        },
        OperationAnswer::Refused { envelope } => ConformCase::passed(
            C,
            name,
            format!(
                "answered with an envelope ({}{}): a refusal is an answer (O3)",
                envelope.code,
                envelope
                    .cause
                    .as_deref()
                    .map(|c| format!(", {c}"))
                    .unwrap_or_default()
            ),
        ),
        OperationAnswer::Silent { silence } => silent(matches!(
            silence.presence,
            PresenceAttribution::Present | PresenceAttribution::InstanceOnly
        )),
        OperationAnswer::Replies { replies } => {
            if let Some(p) = replies
                .repliers
                .iter()
                .find(|r| r.possibly_partial == Some(true))
            {
                return ConformCase::failed(
                    C,
                    name,
                    format!(
                        "the replier on {} ended with {} summar(ies), not exactly one: possibly \
                         partial (O6)",
                        p.key,
                        p.summaries.len()
                    ),
                );
            }
            if let Some(why) = replies
                .repliers
                .iter()
                .flat_map(|r| r.replies.iter())
                .find_map(response)
            {
                return ConformCase::failed(C, name, why);
            }
            if replies.repliers.is_empty() && replies.refusals.is_empty() {
                return silent(present);
            }
            ConformCase::passed(
                C,
                name,
                format!(
                    "{} replier(s) and {} envelope(s){}",
                    replies.repliers.len(),
                    replies.refusals.len(),
                    if replies.summary_declared {
                        ", each replier ending with its one summary"
                    } else {
                        ""
                    }
                ),
            )
        }
    }
}

/// O2: a call over the template's wildcard, refused `fanout_forbidden`.
fn fanout_refused(
    name: &str,
    seen: Result<&FanoutSeen, &String>,
    present: bool,
    granted: bool,
) -> ConformCase {
    fanout_refused_as(CaseId::FanoutRefused, name, seen, present, granted)
}

/// O2, as case `c` asks it: `fanout-refused`, or `config-refusal`'s
/// wildcard probe (#768, CC).
fn fanout_refused_as(
    c: CaseId,
    name: &str,
    seen: Result<&FanoutSeen, &String>,
    present: bool,
    granted: bool,
) -> ConformCase {
    let seen = match seen {
        Ok(s) => s,
        Err(e) => {
            return ConformCase::unobservable(c, name, format!("the call could not be made: {e}"));
        }
    };
    if seen.values > 0 {
        return ConformCase::failed(
            c,
            name,
            format!(
                "a call over `{}` ran: {} value repl(ies) to a fan-out the operation forbids — \
                 an owner MUST refuse it fanout_forbidden, whatever the access control allows",
                seen.selector, seen.values
            ),
        );
    }
    let other: Vec<&String> = seen
        .codes
        .iter()
        .filter(|c| *c != "fanout_forbidden")
        .collect();
    if let Some(code) = other.first() {
        return ConformCase::failed(
            c,
            name,
            format!(
                "a call over `{}` was refused {code}, not fanout_forbidden: an owner refuses a \
                 call whose key is not concrete before anything else (§5.1, the order of \
                 refusals)",
                seen.selector
            ),
        );
    }
    if !seen.codes.is_empty() {
        return ConformCase::passed(
            c,
            name,
            format!(
                "a call over `{}` was refused fanout_forbidden, {} time(s)",
                seen.selector,
                seen.codes.len()
            ),
        );
    }
    if present && !granted {
        ConformCase::unobservable(
            c,
            name,
            format!(
                "a call over `{}` drew no refusal while the service holds its tokens: {UNGRANTED}",
                seen.selector
            ),
        )
    } else if present {
        ConformCase::failed(
            c,
            name,
            format!(
                "a call over `{}` drew no refusal: the service holds its tokens, and a call \
                 that reaches its queryable MUST be answered (O3) — unless access control \
                 refused it, which returns empty too (O5){}",
                seen.selector,
                if seen.transport.is_empty() {
                    String::new()
                } else {
                    format!("; the transport said: {}", seen.transport.join("; "))
                }
            ),
        )
    } else {
        ConformCase::unobservable(c, name, "no refusal, and no token visible to attribute it")
    }
}

#[cfg(test)]
mod tests {
    //! Each case's three poles from values: a conforming service, one with
    //! a wrong type, a QoS mismatch and a silent operation, and what could
    //! not be observed.

    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::time::Duration;

    use super::*;
    use crate::bus::conform::{ConformSpec, WindowPresence};
    use crate::bus::stall::StallSeen;
    use crate::model::catalog::{DescriptorRead, Observed};
    use crate::model::render::{Member, render_with};
    use crate::report::{
        CallMode, InbandStamp, Judgement, QosAxes, QosMismatch, ReplierView, RepliesView,
        SelectionPresence, SilenceView, Stamp, StateReading, StateRow, WatchSample,
        judgement_exit_code,
    };
    use serde_json::json;
    use zenkey_model::canonical::Fingerprint;
    use zenkey_model::contract::Contract;

    const INST: &str = "3fa9c2d41b7e0012";
    const OWNER: &str = "00ab12";

    /// `m.v1`: a stream and a state of JSON types, an idempotent
    /// operation, a templated one that forbids fan-out, a many-reply one
    /// with a summary.
    fn contract() -> Contract {
        let dir = std::env::temp_dir().join(format!("zenkey-fleet-conform-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        std::fs::write(
            dir.join("s.json"),
            r#"{"$defs": {
                "Bw": {"type": "object", "properties": {"rx": {"type": "integer"}}, "required": ["rx"]},
                "Status": {"type": "object", "properties": {"up": {"type": "boolean"}}, "required": ["up"]},
                "Req": {"type": "object"},
                "Resp": {"type": "object", "properties": {"ok": {"type": "boolean"}}, "required": ["ok"]}
            }}"#,
        )
        .expect("write");
        let l = zenkey_model::contract::load_str(
            "[interface]\nname = \"m\"\nmajor = 1\nuses = [\"freshness.v1\"]\n\
             [schemas]\njsonschema = [\"s.json\"]\n\
             [resources.\"bandwidth/{dev}\"]\nkind = \"stream\"\ntype = \"json:Bw\"\n\
             params = { dev = \"string\" }\ncardinality = 8\n\
             [resources.\"status/{dev}\"]\nkind = \"state\"\ntype = \"json:Status\"\n\
             params = { dev = \"string\" }\ncardinality = 8\n\
             annotations = { \"freshness.ttl_s\" = 60 }\n\
             [resources.diag]\nkind = \"operation\"\nrequest = \"json:Req\"\nresponse = \"json:Resp\"\n\
             idempotent = true\n\
             [resources.\"set/{dev}\"]\nkind = \"operation\"\nrequest = \"json:Req\"\n\
             response = \"json:Resp\"\nparams = { dev = \"string\" }\ncardinality = 8\n\
             [resources.list]\nkind = \"operation\"\nrequest = \"json:Req\"\nresponse = \"json:Resp\"\n\
             idempotent = true\nreplies = \"many\"\nsummary = \"json:Resp\"\n",
            &dir,
            None,
        );
        l.contract.unwrap_or_else(|| panic!("{}", l.report))
    }

    /// Built once: the schema file is written once, and every test reads
    /// the one revision (they run concurrently).
    fn revision() -> Arc<Revision> {
        static REV: std::sync::OnceLock<Arc<Revision>> = std::sync::OnceLock::new();
        Arc::clone(REV.get_or_init(|| {
            Arc::new(Revision::from_contract(
                contract(),
                crate::report::ContractSource::Bus,
            ))
        }))
    }

    fn fp() -> Fingerprint {
        revision().fingerprint().clone()
    }

    fn presence(zid: Option<&str>) -> Observed {
        let keys = vec![
            format!("zk2/lab/m/@zk/instance/{INST}"),
            format!("zk2/lab/m/@zk/alive/m.v1/{INST}/{}", fp().hex().fp16()),
        ];
        let mut o = Observed::from_keys("zk2/lab/m/@zk/**", &keys, true);
        let mut d = json!({
            "format": "zk2-descriptor/0.1",
            "service": "lab/m",
            "instance": INST,
            "interfaces": [{"iface": "m.v1", "contract": fp().to_string(), "minor": 0}],
        });
        if let Some(z) = zid {
            d["meta"] = json!({"zid": z});
        }
        o.descriptors = Some(BTreeMap::from([(
            ("lab/m".parse().unwrap(), INST.parse().unwrap()),
            DescriptorRead::Served(Box::new(serde_json::from_value(d).unwrap())),
        )]));
        o
    }

    fn stamp(clock: &str) -> Option<Stamp> {
        Some(Stamp {
            time: "2026-10-09T10:00:00.000000000Z".into(),
            clock: clock.into(),
        })
    }

    /// An in-band stamp of the fixtures' run.
    fn inband(seq: u32) -> InbandStamp {
        InbandStamp {
            run: "0003".into(),
            seq,
        }
    }

    fn sample(key: &str, conformance: Conformance, qos: bool, clock: Option<&str>) -> WatchSample {
        let rev = revision();
        WatchSample {
            occurred: None,
            late: false,
            provider: "lab/m".into(),
            key: key.into(),
            values: BTreeMap::new(),
            inband: Some(inband(7)),
            timestamp: clock.and_then(stamp),
            qos_mismatch: qos.then(|| QosMismatch {
                declared: QosAxes {
                    priority: "data".into(),
                    congestion: "drop".into(),
                    express: false,
                },
                observed: QosAxes {
                    priority: "real_time".into(),
                    congestion: "drop".into(),
                    express: false,
                },
                differs: vec!["priority".into()],
            }),
            event: WatchEvent::Put {
                payload: Box::new(render_with(
                    &rev,
                    key,
                    Member::Type,
                    Some("application/json"),
                    b"{}",
                )),
                conformance,
                attachment: None,
            },
        }
    }

    /// How long the fixtures' window listened.
    const WINDOW: Duration = Duration::from_secs(2);

    /// The window's end on the wall clock: 2 s after the fixtures' stamp.
    fn read_at() -> SystemTime {
        stamp_time(&stamp("x").unwrap()).unwrap() + WINDOW
    }

    /// Each sample's member delivered 1 s before the window's end, and each
    /// stamp's clock measured 10 ms off this host's.
    fn heard(samples: Vec<WatchSample>) -> Result<Heard, String> {
        let members = samples
            .iter()
            .map(|s| {
                let o = Observation::Subscribed {
                    last: Some(fresh::Last::Put(Duration::from_secs(1))),
                    listened: WINDOW,
                    complete: true,
                };
                (s.key.clone(), o)
            })
            .collect();
        let clocks = samples
            .iter()
            .filter_map(|s| s.timestamp.as_ref())
            .map(|t| {
                (
                    t.clock.clone(),
                    ClockMeasure::new(StampAge::behind(Duration::from_millis(10))),
                )
            })
            .collect();
        let mut arrivals: BTreeMap<String, Vec<Arrival>> = BTreeMap::new();
        for s in &samples {
            arrivals.entry(s.key.clone()).or_default().push(Arrival {
                at: Duration::from_secs(1),
                stamp: s.timestamp.clone(),
            });
        }
        Ok(Heard {
            received: samples.len() as u64,
            samples,
            selectors: vec!["zk2/lab/m/m.v1/stream/bandwidth/*".into()],
            members,
            clocks,
            listened: WINDOW,
            arrivals,
            ..Heard::default()
        })
    }

    const STATUS: &str = "zk2/lab/m/m.v1/state/status/eth0";

    fn get(value: &[u8], clock: Option<&str>) -> Result<StateReport, String> {
        let rev = revision();
        Ok(StateReport {
            snapshots: Vec::new(),
            reading: StateReading::Current,
            address: "lab/m".into(),
            iface: "m.v1".into(),
            fingerprint: fp().to_string(),
            resource: "state/status/{dev}".into(),
            values: BTreeMap::new(),
            selectors: vec!["zk2/lab/m/m.v1/state/status/*".into()],
            archive: None,
            timeout_s: 1.0,
            rows: vec![StateRow {
                key: STATUS.into(),
                value: StateValue::Value {
                    payload: Box::new(render_with(
                        &rev,
                        STATUS,
                        Member::Type,
                        Some("application/json"),
                        value,
                    )),
                },
                bytes: Some(zenoh::bytes::ZBytes::from(value.to_vec())),
                inband: Some(inband(9)),
                timestamp: clock.and_then(stamp),
                last_confirmation: None,
                confirmed: None,
                identity: None,
            }],
        })
    }

    fn report(op: &str, answer: OperationAnswer) -> OperationReport {
        OperationReport {
            address: "lab/m".into(),
            iface: "m.v1".into(),
            fingerprint: fp().to_string(),
            operation: op.into(),
            values: BTreeMap::new(),
            selectors: vec![format!("zk2/lab/m/m.v1/{op}")],
            mode: CallMode::Concrete,
            timeout_s: 1.0,
            request_epoch_assumed: None,
            answer,
        }
    }

    /// A value reply in the value form (core §5.1), `body` its record.
    fn value(op: &str, body: &[u8]) -> OperationReport {
        use zenkey_model::wire::{Envelope, Run, Seq, Stamp, Tag};
        let rev = revision();
        let key = format!("zk2/lab/m/m.v1/{op}");
        let stamp = Stamp {
            run: Run::U16(1),
            seq: Seq::new(0).expect("a seq"),
        };
        let form = Envelope::value(Tag::NONE, stamp, body).write();
        report(
            op,
            OperationAnswer::Value {
                reply: render_with(&rev, &key, Member::Response, Some("zenoh/bytes"), &form),
                mark: Some(stamp.into()),
            },
        )
    }

    fn called(r: OperationReport) -> OpObserved {
        OpObserved::Called {
            call: Ok(Box::new(r)),
            fanout: None,
        }
    }

    fn summary_replies(summaries: usize) -> OperationReport {
        let rev = revision();
        let key = "zk2/lab/m/m.v1/@op/list";
        let form = {
            use zenkey_model::wire::{Envelope, Run, Seq, Stamp, Tag};
            let stamp = Stamp {
                run: Run::U16(1),
                seq: Seq::new(0).expect("a seq"),
            };
            Envelope::value(Tag::NONE, stamp, br#"{"ok":true}"#).write()
        };
        let r = |m| render_with(&rev, key, m, Some("zenoh/bytes"), &form);
        report(
            "@op/list",
            OperationAnswer::Replies {
                replies: RepliesView {
                    summary_declared: true,
                    repliers: vec![ReplierView {
                        address: "lab/m".into(),
                        key: key.into(),
                        values: BTreeMap::new(),
                        replies: vec![r(Member::Response)],
                        summaries: (0..summaries).map(|_| r(Member::Summary)).collect(),
                        marks: vec![],
                        possibly_partial: Some(summaries != 1),
                    }],
                    refusals: vec![],
                    transport: vec![],
                    discarded: 0,
                    presence: SelectionPresence {
                        selector: "zk2/lab/m/@zk/alive/m.v1/**".into(),
                        complete: true,
                        unheard: vec![],
                        error: None,
                    },
                },
            },
        )
    }

    /// A conforming service: every case asked passes.
    fn conforming() -> ConformObservation {
        let rev = revision();
        let mut o = ConformObservation {
            namespace: "acme".into(),
            address: "lab/m".parse().unwrap(),
            iface: "m.v1".parse().unwrap(),
            spec: ConformSpec {
                timeout: Duration::from_secs(1),
                window: Duration::from_secs(2),
                call_all: false,
                seed: 42,
                trust_admin: false,
                calls_granted: true,
                clocks_synced: false,
                routers: zenkey_model::budget::Routers::default(),
                skip: crate::bus::conform::Skipped::default(),
                first_hop: false,
            },
            asked_fp: None,
            presence: Ok(presence(Some(OWNER))),
            served: Some(Ok(ContractState::Held(Arc::clone(&rev)))),
            revision: Some(rev),
            heard: BTreeMap::new(),
            gets: BTreeMap::new(),
            gets_complete: BTreeMap::from([("state/status/{dev}".to_owned(), true)]),
            // Watched the longer of a lease and wait_before_close, and the
            // reply timeout, past the window (0.25; observer §5.2).
            window_presence: Some(Ok(WindowPresence {
                held: [format!("zk2/lab/m/@zk/instance/{INST}")].into(),
                complete: true,
                cut_off_during: false,
                gone: BTreeSet::new(),
                tail: Duration::from_secs(11),
            })),
            // This run's ticker never stopped and its transport held (0.27).
            reader_stall: Some(Ok(StallSeen {
                gap: Duration::from_millis(60),
                transports_closed: 0,
                watched: Duration::from_secs(13),
            })),
            calls: BTreeMap::new(),
            admin: Some(Ok(AdminSpace {
                routers: vec![crate::report::RouterInfo {
                    zid: "r1".into(),
                    version: None,
                    locators: vec![],
                    raw: json!({}),
                }],
                router_zids: ["r1".to_owned()].into(),
                ..Default::default()
            })),
            read_at: Some(read_at()),
            health: None,
            config: None,
            alarms: None,
            alarms_v2: None,
            telemetry: None,
            timing: None,
            desired: None,
            redundancy: None,
        };
        o.heard.insert(
            "stream/bandwidth/{dev}".into(),
            heard(vec![sample(
                "zk2/lab/m/m.v1/stream/bandwidth/eth0",
                Conformance::Valid,
                false,
                None,
            )]),
        );
        o.heard.insert(
            "state/status/{dev}".into(),
            heard(vec![sample(
                STATUS,
                Conformance::Valid,
                false,
                Some("AB12"),
            )]),
        );
        o.gets.insert(
            "state/status/{dev}".into(),
            get(br#"{"up":true}"#, Some("ab12")),
        );
        o.calls.insert(
            "@op/diag".into(),
            called(value("@op/diag", br#"{"ok":true}"#)),
        );
        o.calls
            .insert("@op/list".into(), called(summary_replies(1)));
        o.calls
            .insert("@op/set/{dev}".into(), OpObserved::NotCalled);
        o
    }

    fn case<'r>(r: &'r ConformReport, id: CaseId, subject: &str) -> &'r ConformCase {
        r.cases
            .iter()
            .find(|c| c.case == id && c.subject == subject)
            .unwrap_or_else(|| panic!("{id} {subject}: {r:#?}"))
    }

    #[track_caller]
    fn failed(r: &ConformReport, id: CaseId, subject: &str) -> String {
        let c = case(r, id, subject);
        assert_eq!(c.verdict, Judgement::Established, "{c:#?}");
        c.detail.clone().expect("a finding says what broke")
    }

    #[test]
    fn a_conforming_service_passes_every_case_asked() {
        let mut r = judge(&conforming());
        // A best-effort stream's window is never lossless (§2.7, 0.25): its
        // `budget-window` is the one case left unobservable, whatever the
        // window's length, and skipping it is what leaves the run clean,
        // the state's `budget` still asked.
        let bw = case(&r, CaseId::BudgetWindow, "stream/bandwidth/{dev}");
        assert!(
            matches!(&bw.verdict, Judgement::Unobservable { reason }
                if reason.contains("best-effort: a dropped sample leaves no trace")),
            "{bw:#?}"
        );
        assert!(matches!(
            &r.judgement(),
            Judgement::Unobservable { reason }
                if reason.contains("1 case(s)") && reason.contains("budget-window stream/bandwidth/{dev}")
        ));
        r.skip(&[CaseId::BudgetWindow]);
        assert_eq!(judgement_exit_code(&r.judgement()), 0, "{r:#?}");
        assert!(matches!(
            case(&r, CaseId::Budget, "state/status/{dev}").verdict,
            Judgement::NotEstablished { .. }
        ));
        let r = judge(&conforming());
        assert_eq!(r.fingerprint, Some(fp().to_string()));
        for (id, subject) in [
            (CaseId::ContractServed, format!("m.v1 {}", fp())),
            (CaseId::ResourceServed, "stream/bandwidth/{dev}".to_owned()),
            (CaseId::PayloadType, "state/status/{dev}".to_owned()),
            (CaseId::Qos, "stream/bandwidth/{dev}".to_owned()),
            (CaseId::StateStamp, "state/status/{dev}".to_owned()),
            (CaseId::StateGet, "state/status/{dev}".to_owned()),
            (CaseId::Operation, "@op/diag".to_owned()),
            (CaseId::Operation, "@op/list".to_owned()),
            (CaseId::Freshness, "state/status/{dev}".to_owned()),
            (CaseId::Budget, "state/status/{dev}".to_owned()),
        ] {
            assert!(
                matches!(
                    case(&r, id, &subject).verdict,
                    Judgement::NotEstablished { .. }
                ),
                "{id} {subject}: {:#?}",
                case(&r, id, &subject)
            );
        }
        // Not idempotent, and no --i-know: not asked, with why; so is its
        // fan-out probe; a resource with no horizon is not asked its
        // freshness; and an operation's members are its callers' values.
        for (id, subject) in [
            (CaseId::Operation, "@op/set/{dev}"),
            (CaseId::FanoutRefused, "@op/set/{dev}"),
            (CaseId::Freshness, "stream/bandwidth/{dev}"),
            (CaseId::Budget, "@op/set/{dev}"),
        ] {
            let c = case(&r, id, subject);
            assert_eq!(c.verdict, Judgement::NotAsked, "{c:#?}");
            assert!(c.detail.is_some(), "not asked says why: {c:#?}");
        }
        assert!(
            r.asked.contains(&"zk2/lab/m/@zk/**".to_owned()),
            "{:?}",
            r.asked
        );
        // Untemplated resources have no bound; no event, no rate.
        assert!(
            !r.cases.iter().any(|c| c.case == CaseId::Budget
                && ["@op/diag", "@op/list"].contains(&c.subject.as_str()))
        );
        assert!(!r.cases.iter().any(|c| c.case == CaseId::Rate));
        // §4.2 (0.17): without a verified router, the owner's own stamp
        // proves nothing, and the run is no pass.
        let mut o = conforming();
        o.admin = Some(Err("refused".into()));
        let r = judge(&o);
        assert!(matches!(
            &case(&r, CaseId::StateStamp, "state/status/{dev}").verdict,
            Judgement::Unobservable { reason } if reason.contains("could not be read")
        ));
        assert_eq!(judgement_exit_code(&r.judgement()), 2);
    }

    /// A wrong type, a QoS mismatch, a silent operation while present: three
    /// findings, exit 1 — and a stamp of another clock, S1's.
    #[test]
    fn a_wrong_type_a_qos_mismatch_and_a_silent_operation_are_findings() {
        let mut o = conforming();
        o.heard.insert(
            "stream/bandwidth/{dev}".into(),
            heard(vec![
                sample(
                    "zk2/lab/m/m.v1/stream/bandwidth/eth0",
                    Conformance::Invalid {
                        violations: vec!["/rx: not an integer".into()],
                    },
                    false,
                    None,
                ),
                sample(
                    "zk2/lab/m/m.v1/stream/bandwidth/eth1",
                    Conformance::Valid,
                    true,
                    None,
                ),
            ]),
        );
        o.calls.insert(
            "@op/diag".into(),
            called(report(
                "@op/diag",
                OperationAnswer::Silent {
                    silence: SilenceView {
                        attempts: 1,
                        transport: Some("zenoh/string: Timeout".into()),
                        presence: PresenceAttribution::Present,
                    },
                },
            )),
        );
        o.gets.insert(
            "state/status/{dev}".into(),
            get(br#"{"up":true}"#, Some("ffff")),
        );
        let r = judge(&o);
        assert_eq!(judgement_exit_code(&r.judgement()), 1);
        let t = failed(&r, CaseId::PayloadType, "stream/bandwidth/{dev}");
        assert!(
            t.contains("1 of 2 value(s) do not conform") && t.contains("/rx"),
            "{t}"
        );
        let q = failed(&r, CaseId::Qos, "stream/bandwidth/{dev}");
        assert!(
            q.contains("1 of 2 sample(s) rode off the declared QoS"),
            "{q}"
        );
        assert!(
            q.contains("priority declared data, observed real_time"),
            "{q}"
        );
        let s = failed(&r, CaseId::Operation, "@op/diag");
        assert!(
            s.contains("never silence (O3)") && s.contains("(O5)"),
            "{s}"
        );
        let st = failed(&r, CaseId::StateStamp, "state/status/{dev}");
        assert!(st.contains("stamped by clock ffff"), "{st}");
        assert_eq!(r.failures().count(), 4);
        // §5.1 (0.17): without the operator's word on the grants, the
        // silence is unobservable, never the finding.
        o.spec.calls_granted = false;
        let r = judge(&o);
        assert!(matches!(
            &case(&r, CaseId::Operation, "@op/diag").verdict,
            Judgement::Unobservable { reason } if reason.contains("§11.3")
        ));
        assert_eq!(r.failures().count(), 3);
    }

    /// O6 and O2: a replier without exactly one summary, a fan-out that ran
    /// or was refused for another reason — each a finding; refused
    /// `fanout_forbidden`, a pass.
    #[test]
    fn a_partial_replier_and_a_fanout_not_refused_are_findings() {
        let mut o = conforming();
        o.calls
            .insert("@op/list".into(), called(summary_replies(0)));
        let fanout = |seen: FanoutSeen| OpObserved::Called {
            call: Ok(Box::new(value("@op/set/{dev}", br#"{"ok":true}"#))),
            fanout: Some(Ok(seen)),
        };
        let seen = |values: usize, codes: &[&str]| FanoutSeen {
            selector: "zk2/lab/m/m.v1/@op/set/*".into(),
            values,
            codes: codes.iter().map(|c| (*c).to_owned()).collect(),
            ..FanoutSeen::default()
        };
        o.calls.insert("@op/set/{dev}".into(), fanout(seen(2, &[])));
        let r = judge(&o);
        assert!(failed(&r, CaseId::Operation, "@op/list").contains("possibly partial (O6)"));
        assert!(failed(&r, CaseId::FanoutRefused, "@op/set/{dev}").contains("ran: 2 value"));
        // No refusal and no value from a present service: the O3 finding
        // only on the operator's word (§5.1, 0.17).
        o.calls.insert("@op/set/{dev}".into(), fanout(seen(0, &[])));
        let r = judge(&o);
        assert!(failed(&r, CaseId::FanoutRefused, "@op/set/{dev}").contains("drew no refusal"));
        o.spec.calls_granted = false;
        let r = judge(&o);
        assert!(matches!(
            &case(&r, CaseId::FanoutRefused, "@op/set/{dev}").verdict,
            Judgement::Unobservable { reason } if reason.contains("§11.3")
        ));
        o.spec.calls_granted = true;
        o.calls
            .insert("@op/set/{dev}".into(), fanout(seen(0, &["not_found"])));
        let r = judge(&o);
        assert!(failed(&r, CaseId::FanoutRefused, "@op/set/{dev}").contains("refused not_found"));
        o.calls.insert(
            "@op/set/{dev}".into(),
            fanout(seen(0, &["fanout_forbidden"])),
        );
        o.calls
            .insert("@op/list".into(), called(summary_replies(1)));
        let mut r = judge(&o);
        assert!(matches!(
            case(&r, CaseId::FanoutRefused, "@op/set/{dev}").verdict,
            Judgement::NotEstablished { .. }
        ));
        // The stream's population, short of an hour's window, skipped.
        r.skip(&[CaseId::BudgetWindow]);
        assert_eq!(judgement_exit_code(&r.judgement()), 0, "{r:#?}");
    }

    /// F-222 and the review on PR #867: `operation` skipped, `fanout-refused`
    /// asked. The concrete call is not made, which reaches the `operation`
    /// row alone, `--skip` then reading it `not_asked`; `fanout-refused`
    /// reads only the probe, and is judged.
    #[test]
    fn a_skipped_operation_leaves_its_fanout_judged() {
        let mut o = conforming();
        o.spec.skip = crate::bus::conform::Skipped::of(&[CaseId::Operation]);
        o.calls.insert(
            "@op/set/{dev}".into(),
            OpObserved::Called {
                call: Err("not made: the operation case is skipped".into()),
                fanout: Some(Ok(FanoutSeen {
                    selector: "zk2/lab/m/m.v1/@op/set/*".into(),
                    codes: vec!["fanout_forbidden".into()],
                    ..FanoutSeen::default()
                })),
            },
        );
        let mut r = judge(&o);
        r.skip(&[CaseId::Operation]);
        assert_eq!(
            case(&r, CaseId::Operation, "@op/set/{dev}").verdict,
            Judgement::NotAsked
        );
        assert!(
            matches!(
                &case(&r, CaseId::FanoutRefused, "@op/set/{dev}").verdict,
                Judgement::NotEstablished { reason } if reason.contains("fanout_forbidden")
            ),
            "{r:#?}"
        );
    }

    /// Core §4.3, observer §4.4: off the table, a state's mutations and
    /// replies pass S1 and S2 on their in-band stamps alone. A router's
    /// Zenoh timestamp, or none, is not judged, and no verified router is
    /// needed, since only the owner writes its payload.
    #[test]
    fn off_the_table_a_state_passes_on_its_in_band_stamp() {
        let owners = BTreeSet::from([OWNER.to_owned()]);
        let name = "state/plan/{dev}";
        for clock in [None, Some("ffff")] {
            let g = get(br#"{"up":true}"#, clock);
            let c = state_stamp(name, &owners, None, None, Some(&g), false);
            assert!(
                matches!(&c.verdict, Judgement::NotEstablished { reason }
                    if reason.contains("stamped in band by its owner (run 0003)")
                        && reason.contains("not judged")),
                "{c:#?}"
            );
            let c = state_get(name, Some(&g), false);
            assert!(
                matches!(&c.verdict, Judgement::NotEstablished { reason }
                    if reason.contains("each with its mutation's in-band stamp")),
                "{c:#?}"
            );
        }
        // No descriptor's `meta.zid` is needed either.
        let g = get(br#"{"up":true}"#, None);
        let c = state_stamp(name, &BTreeSet::new(), None, None, Some(&g), false);
        assert!(
            matches!(c.verdict, Judgement::NotEstablished { .. }),
            "{c:#?}"
        );
    }

    /// S1, S2: a reply with no in-band stamp is the finding, on the table or
    /// off it; on the table, so is one with no Zenoh timestamp, whoever's
    /// clock the descriptor names.
    #[test]
    fn a_missing_stamp_is_a_finding_and_on_the_table_a_missing_timestamp_too() {
        let owners = BTreeSet::from([OWNER.to_owned()]);
        let bare = |clock| {
            let mut g = get(br#"{"up":true}"#, clock).unwrap();
            g.rows[0].inband = None;
            Ok(g)
        };
        for table in [false, true] {
            let g = bare(Some(OWNER));
            let c = state_stamp(STATUS, &owners, None, None, Some(&g), table);
            assert_eq!(c.verdict, Judgement::Established, "{c:#?}");
            assert!(
                c.detail
                    .as_deref()
                    .is_some_and(|d| d.contains("with no in-band stamp")),
                "{c:#?}"
            );
            let c = state_get(STATUS, Some(&g), table);
            assert_eq!(c.verdict, Judgement::Established, "{c:#?}");
            assert!(
                c.detail
                    .as_deref()
                    .is_some_and(|d| d.contains("no in-band stamp")),
                "{c:#?}"
            );
        }
        let g = get(br#"{"up":true}"#, None);
        for owners in [owners, BTreeSet::new()] {
            let c = state_stamp(STATUS, &owners, None, None, Some(&g), true);
            assert_eq!(c.verdict, Judgement::Established, "{c:#?}");
            assert!(
                c.detail
                    .as_deref()
                    .is_some_and(|d| d.contains("with no Zenoh timestamp")),
                "{c:#?}"
            );
        }
        let c = state_get(STATUS, Some(&g), true);
        assert_eq!(c.verdict, Judgement::Established, "{c:#?}");
        assert!(
            c.detail
                .as_deref()
                .is_some_and(|d| d.contains("carry no Zenoh timestamp")),
            "{c:#?}"
        );
    }

    /// What could not be observed: a stream silent in the window, a state
    /// no `meta.zid` attributes, the service absent, a revision it does not
    /// claim — unobservable, exit 2, never a pass. A bundle no holder
    /// serves is a finding.
    #[test]
    fn silence_and_unattributable_stamps_are_unobservable() {
        let mut o = conforming();
        o.heard
            .insert("stream/bandwidth/{dev}".into(), heard(vec![]));
        o.presence = Ok(presence(None));
        let r = judge(&o);
        assert_eq!(judgement_exit_code(&r.judgement()), 2, "{r:#?}");
        assert!(
            case(&r, CaseId::ResourceServed, "stream/bandwidth/{dev}")
                .verdict
                .is_unobservable()
        );
        assert!(
            case(&r, CaseId::StateStamp, "state/status/{dev}")
                .verdict
                .is_unobservable()
        );

        let mut absent = conforming();
        absent.presence = Ok(Observed::from_keys("zk2/lab/m/@zk/**", &[], true));
        let r = judge(&absent);
        assert_eq!(judgement_exit_code(&r.judgement()), 2);
        assert!(
            r.unobservable
                .as_deref()
                .is_some_and(|u| u.contains("no token of lab/m visible to this reader")),
            "{r:#?}"
        );

        let mut other = conforming();
        other.asked_fp = Some("ffff".into());
        let r = judge(&other);
        assert!(
            r.unobservable
                .as_deref()
                .is_some_and(|u| u.contains("not the revision asked"))
        );

        let mut unserved = conforming();
        unserved.served = Some(Ok(ContractState::Unavailable { refused: vec![] }));
        let r = judge(&unserved);
        assert!(
            failed(&r, CaseId::ContractServed, &format!("m.v1 {}", fp()))
                .contains("no holder served a bundle that verified")
        );
    }

    /// Core §8.2 step 3 and §8.4: an owner on a first hop holds no bundle,
    /// and its deployment holds each on this side of the hop. Told so (a
    /// face policy listing it on a device face, observer §3.11), the suite
    /// asks it none: no holder serving one is not asked, never its
    /// violation, and the rest is judged against `--contracts` as before; a
    /// holder serving one passes. Told nothing, the owner is any owner,
    /// and no holder serving one is its violation.
    #[test]
    fn contract_served_asks_no_bundle_of_an_owner_on_a_first_hop() {
        let subject = format!("m.v1 {}", fp());
        let mut hop = conforming();
        hop.spec.first_hop = true;
        hop.served = Some(Ok(ContractState::Unavailable { refused: vec![] }));
        let r = judge(&hop);
        let c = case(&r, CaseId::ContractServed, &subject);
        assert_eq!(c.verdict, Judgement::NotAsked, "{c:#?}");
        let why = c.detail.as_deref().expect("why it is not asked");
        assert!(
            why.contains("on a first hop") && why.contains("never the owner's violation"),
            "{why}"
        );
        assert!(
            r.failures().all(|f| f.case != CaseId::ContractServed),
            "{r:#?}"
        );
        assert!(
            why.contains("the suite judges the rest against the revision this reader holds"),
            "{why}"
        );
        assert!(
            r.cases.iter().any(|c| c.case != CaseId::ContractServed),
            "the rest is judged: {r:#?}"
        );

        let mut held = conforming();
        held.spec.first_hop = true;
        let r = judge(&held);
        let c = case(&r, CaseId::ContractServed, &subject);
        assert!(
            matches!(&c.verdict, Judgement::NotEstablished { reason }
                if reason.contains("a holder on this side of its hop served")),
            "{c:#?}"
        );

        let mut told_nothing = conforming();
        told_nothing.served = Some(Ok(ContractState::Unavailable { refused: vec![] }));
        let finding = failed(&judge(&told_nothing), CaseId::ContractServed, &subject);
        assert!(
            finding.contains("an owner off a first hop holds the bundle")
                && finding.contains("--face-policy"),
            "{finding}"
        );
    }

    /// `freshness.v1` (#720), per resource, judged at the window's end: a
    /// member not confirmed within its horizon is the finding; a reply's
    /// stamp against a clock nobody measured is unobservable, unless the
    /// operator gives their word; no member read is unobservable; no
    /// horizon is not asked (the conforming case above).
    #[test]
    fn freshness_is_judged_per_resource_at_the_windows_end() {
        const S: &str = "state/status/{dev}";
        let status = |last: Option<fresh::Last>, listened: Duration, measured: bool| {
            let mut h = heard(vec![sample(
                STATUS,
                Conformance::Valid,
                false,
                Some("ab12"),
            )])
            .unwrap();
            h.listened = listened;
            h.members.clear();
            if let Some(l) = last {
                h.members.insert(
                    STATUS.into(),
                    Observation::Subscribed {
                        last: Some(l),
                        listened,
                        complete: true,
                    },
                );
            }
            if !measured {
                h.clocks.clear();
            }
            Ok(h)
        };
        // The reply's stamp is 70 s old at the window's end.
        let late = read_at() + Duration::from_secs(68);

        // The last delivery 70 s old, the reply as old against a measured
        // clock: stale, the finding.
        let mut o = conforming();
        o.heard.insert(
            S.into(),
            status(
                Some(fresh::Last::Put(Duration::from_secs(70))),
                Duration::from_secs(80),
                true,
            ),
        );
        o.read_at = Some(late);
        let r = judge(&o);
        let d = failed(&r, CaseId::Freshness, S);
        assert!(
            d.contains("1 of 1 member(s) stale against its horizon of 60 s") && d.contains(STATUS),
            "{d}"
        );
        assert!(d.contains("never the owner's presence"), "{d}");
        assert_eq!(judgement_exit_code(&r.judgement()), 1);

        // Nothing delivered in a 2 s window, and no live put measured the
        // owner's clock: unobservable, naming the way out.
        let mut o = conforming();
        o.heard.insert(S.into(), status(None, WINDOW, false));
        o.read_at = Some(late);
        let r = judge(&o);
        assert!(
            matches!(
                &case(&r, CaseId::Freshness, S).verdict,
                Judgement::Unobservable { reason } if reason.contains("--clocks-synced")
            ),
            "{r:#?}"
        );
        assert_eq!(judgement_exit_code(&r.judgement()), 2);
        // On the operator's word, the same reply is aged: stale.
        o.spec.clocks_synced = true;
        let r = judge(&o);
        assert!(failed(&r, CaseId::Freshness, S).contains("not confirmed within its horizon"));

        // No member delivered, none answered: nothing to age.
        let mut o = conforming();
        o.heard.insert(S.into(), status(None, WINDOW, true));
        o.gets.insert(
            S.into(),
            Ok(StateReport {
                rows: vec![],
                ..get(b"{}", None).unwrap()
            }),
        );
        let r = judge(&o);
        assert!(
            matches!(
                &case(&r, CaseId::Freshness, S).verdict,
                Judgement::Unobservable { reason } if reason.contains("no member")
            ),
            "{r:#?}"
        );
    }

    /// health.v1 (#721, PF): a service whose descriptor does not list it is
    /// not asked; one that does is asked "is it healthy?" and "does its
    /// status agree with its checks?" from the reading over the window —
    /// FAILED and a break in both readings are findings, a fresh OK passes,
    /// and a reply aged against no trusted clock is unobservable.
    #[test]
    fn the_health_cases_read_health_v1_over_the_window() {
        use crate::bus::health::{
            CheckValue, HealthGet, HealthObservation, HealthSpec, HealthTarget, Replied,
            ServiceGot, Stamped, StatusValue,
        };
        use zenkey_model::health::{Level, Read};
        let r = judge(&conforming());
        for id in [CaseId::Health, CaseId::HealthAggregation] {
            let c = case(&r, id, "service");
            assert_eq!(c.verdict, Judgement::NotAsked, "{c:#?}");
            assert!(
                c.detail
                    .as_deref()
                    .unwrap()
                    .contains("lists neither health.v1 nor health.v2"),
                "{c:#?}"
            );
        }
        let at = read_at();
        let got = |status: Level, check: Level| HealthGet {
            v2: BTreeMap::new(),
            selector: "zk2/lab/m/health.v1/state/**".into(),
            read_at: at,
            complete: true,
            services: BTreeMap::from([(
                "lab/m".parse().unwrap(),
                ServiceGot {
                    reading_v2: None,
                    status: Some(Replied {
                        value: Some(StatusValue {
                            word: None,
                            since_s: None,
                            level: Read::Level(status),
                            reason: "r".into(),
                            since_ns: 1,
                        }),
                        stamp: Some(Stamped {
                            time: at - Duration::from_secs(5),
                            clock: OWNER.into(),
                        }),
                    }),
                    checks: BTreeMap::from([(
                        "disk".to_owned(),
                        Replied {
                            value: Some(CheckValue {
                                word: None,
                                at_s: None,
                                level: Read::Level(check),
                                detail: String::new(),
                            }),
                            stamp: None,
                        },
                    )]),
                },
            )]),
        };
        let with = |first: HealthGet, second: HealthGet, synced: bool| {
            let mut o = conforming();
            let mut p = presence(Some(OWNER));
            if let Some(ds) = &mut p.descriptors {
                for read in ds.values_mut() {
                    if let DescriptorRead::Served(d) = read {
                        d.interfaces.push(
                            serde_json::from_value(json!({
                                "iface": "health.v1",
                                "contract": format!("sha256:{}", zenkey::health::FINGERPRINT),
                                "minor": 0, "token": false,
                            }))
                            .unwrap(),
                        );
                    }
                }
            }
            o.health = Some(HealthObservation {
                revisions: Default::default(),
                tables: BTreeMap::new(),
                namespace: String::new(),
                target: HealthTarget::One("lab/m".parse().unwrap()),
                spec: HealthSpec {
                    contracts: Default::default(),
                    timeout: WINDOW,
                    window: None,
                    grace: WINDOW,
                    clocks_synced: synced,
                    face: None,
                    catalogs: Default::default(),
                },
                presence: Some(Ok(p)),
                first: Ok(first),
                second: Ok(second),
                window: None,
                archived: None,
            });
            judge(&o)
        };
        let liar = || got(Level::Ok, Level::Failed);
        let r = with(liar(), liar(), true);
        assert!(failed(&r, CaseId::Health, "service").contains("inconsistent"));
        assert!(failed(&r, CaseId::HealthAggregation, "service").contains("§2.2"));
        assert_eq!(judgement_exit_code(&r.judgement()), 1);
        let ok = || got(Level::Ok, Level::Ok);
        let r = with(ok(), ok(), true);
        for id in [CaseId::Health, CaseId::HealthAggregation] {
            let c = case(&r, id, "service");
            assert!(
                matches!(c.verdict, Judgement::NotEstablished { .. }),
                "{c:#?}"
            );
        }
        // A break in one reading only: unobservable, never the finding.
        let r = with(ok(), liar(), true);
        assert!(matches!(
            &case(&r, CaseId::HealthAggregation, "service").verdict,
            Judgement::Unobservable { reason } if reason.contains("one_reading")
        ));
        // No word, and no window measured the owner's clock: unobservable.
        let r = with(ok(), ok(), false);
        assert!(matches!(
            &case(&r, CaseId::Health, "service").verdict,
            Judgement::Unobservable { reason } if reason.contains("--clocks-synced")
        ));
    }

    /// `budget` (core §2.7, 0.24; #735) per templated state resource, from
    /// the owner's GET against the bound its descriptor lowers: more members
    /// than the bound is the finding, complete or not; within it is clean
    /// only after a GET that ran to its final reply; an empty answer is
    /// unobservable (O5). A window over a stream is a lower bound: above
    /// the bound, the finding; within it, unobservable.
    #[test]
    fn the_budget_is_judged_per_templated_resource() {
        const S: &str = "state/status/{dev}";
        const BW: &str = "stream/bandwidth/{dev}";
        let lowered = |n: u64| {
            let mut p = presence(Some(OWNER));
            if let Some(d) = p.descriptors.as_mut().and_then(|m| m.values_mut().next()) {
                let DescriptorRead::Served(d) = d else {
                    unreachable!()
                };
                d.interfaces[0].cardinality.insert(S.to_owned(), n);
            }
            p
        };
        let two_members = || {
            let mut g = get(br#"{"up":true}"#, Some("ab12")).unwrap();
            let mut other = g.rows[0].clone();
            other.key = "zk2/lab/m/m.v1/state/status/eth1".into();
            g.rows.push(other);
            Ok(g)
        };
        // Two members against a descriptor's bound of 1: the finding.
        let mut o = conforming();
        o.presence = Ok(lowered(1));
        o.gets.insert(S.into(), two_members());
        let r = judge(&o);
        let msg = failed(&r, CaseId::Budget, S);
        assert!(
            msg.contains("2 member(s)") && msg.contains("its bound of 1 (its descriptor's"),
            "{msg}"
        );
        assert_eq!(judgement_exit_code(&r.judgement()), 1);
        // The same from a GET that did not run to its final reply: a lower
        // bound already above it.
        o.gets_complete.insert(S.into(), false);
        assert!(failed(&judge(&o), CaseId::Budget, S).contains("lower bound"));
        // Within the descriptor's bound of 2, complete: clean.
        let mut o = conforming();
        o.presence = Ok(lowered(2));
        o.gets.insert(S.into(), two_members());
        assert!(matches!(
            &case(&judge(&o), CaseId::Budget, S).verdict,
            Judgement::NotEstablished { reason } if reason.contains("within its bound of 2")
        ));
        // Within it, incomplete: unobservable.
        o.gets_complete.insert(S.into(), false);
        assert!(matches!(
            &case(&judge(&o), CaseId::Budget, S).verdict,
            Judgement::Unobservable { reason } if reason.contains("did not run to its final reply")
        ));
        // No member answered: never a verdict (O5).
        let mut o = conforming();
        if let Some(Ok(g)) = o.gets.get_mut(S) {
            g.rows.clear();
        }
        assert!(matches!(
            &case(&judge(&o), CaseId::Budget, S).verdict,
            Judgement::Unobservable { reason } if reason.contains("O5")
        ));
        // A bound above the contract's is D007's: the contract's (8) holds.
        let mut o = conforming();
        o.presence = Ok(lowered(64));
        o.gets.insert(S.into(), two_members());
        assert!(matches!(
            &case(&judge(&o), CaseId::Budget, S).verdict,
            Judgement::NotEstablished { reason } if reason.contains("its bound of 8 (the contract's)")
        ));
        // A stream heard with nine members in the window, above its 8.
        let mut o = conforming();
        let samples: Vec<WatchSample> = (0..9)
            .map(|i| {
                sample(
                    &format!("zk2/lab/m/m.v1/stream/bandwidth/eth{i}"),
                    Conformance::Valid,
                    false,
                    None,
                )
            })
            .collect();
        o.heard.insert(BW.into(), heard(samples));
        let msg = failed(&judge(&o), CaseId::BudgetWindow, BW);
        assert!(
            msg.contains("9 member(s) heard within one hour") && msg.contains("lower bound"),
            "{msg}"
        );
    }

    /// An event's contract: `budget` and `rate` (core §2.7) over a window.
    fn alarms() -> Arc<Revision> {
        let dir = std::env::temp_dir().join(format!("zenkey-fleet-budget-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let l = zenkey_model::contract::load_str(
            "[interface]\nname = \"al\"\nmajor = 1\n\
             [resources.\"alarms/{src}\"]\nkind = \"event\"\ntype = { raw = \"text/plain\" }\n\
             params = { src = \"string\" }\ncardinality = 2\nrate = \"low\"\nretention = \"1h\"\n\
             [resources.\"journal/{src}\"]\nkind = \"event\"\ntype = { raw = \"text/plain\" }\n\
             params = { src = \"string\" }\ncardinality = 4294967295\nrate = \"burst(10/h)\"\n\
             retention = \"1d\"\n\
             [resources.\"logs/{src}\"]\nkind = \"event\"\ntype = { raw = \"text/plain\" }\n\
             params = { src = \"string\" }\ncardinality = 2\nrate = \"low\"\nretention = \"1h\"\n\
             reliability = \"best_effort\"\n",
            &dir,
            None,
        );
        Arc::new(Revision::from_contract(
            l.contract.unwrap_or_else(|| panic!("{}", l.report)),
            crate::report::ContractSource::Bus,
        ))
    }

    /// One occurrence of `src` arriving at `at` seconds, stamped by
    /// `clock` at `stamped` seconds past the fixtures' stamp when given.
    fn occurrence(src: &str, n: usize, at: f64, clock: Option<(&str, f64)>) -> (String, Arrival) {
        let base = stamp_time(&stamp("x").unwrap()).unwrap();
        let stamp = clock.map(|(c, stamped)| {
            let t = base + Duration::from_secs_f64(stamped);
            let since = t.duration_since(std::time::UNIX_EPOCH).unwrap();
            Stamp {
                time: format!("{:#}", zenoh::time::NTP64::from(since)),
                clock: c.into(),
            }
        });
        (
            format!("zk2/lab/al/al.v1/events/alarms/{src}/{n:08}"),
            Arrival {
                at: Duration::from_secs_f64(at),
                stamp,
            },
        )
    }

    /// `rate` (core §2.7) per member over a window: two occurrences of one
    /// member less than a minute apart are the finding under `low`, in a
    /// window of seconds; members once each are no excess, and a window
    /// shorter than a minute cannot show the rate kept. A stamped span is
    /// measured between the stamps of one clock, not on arrival. `budget`
    /// on an event counts members within its retention; the no-ceiling
    /// cardinality is not asked. Lossless is established (0.25): a window
    /// counts from its declaration plus the reply timeout, a best-effort
    /// event's is never lossless, and the owner must stay present a lease
    /// past the window, for the rate as for the population.
    #[test]
    fn an_events_rate_and_population_are_judged_over_the_window() {
        let rev = alarms();
        let resource = |t: &str| {
            rev.contract()
                .resources
                .iter()
                .find(|r| r.template.as_str() == t)
                .unwrap()
                .clone()
        };
        let (alarms_r, journal, logs) = (
            resource("alarms/{src}"),
            resource("journal/{src}"),
            resource("logs/{src}"),
        );
        let window = |of: Vec<(String, Arrival)>, listened: f64| -> Result<Heard, String> {
            let mut h = Heard {
                listened: Duration::from_secs_f64(listened),
                ..Heard::default()
            };
            for (k, a) in of {
                h.received += 1;
                h.arrivals.entry(k).or_default().push(a);
            }
            Ok(h)
        };
        // A 1 s reply timeout, the owner watched a lease and that past it.
        let mut o = conforming();
        o.revision = Some(Arc::clone(&rev));
        o.presence = Ok(Observed::from_keys("zk2/lab/al/@zk/**", &[], true));
        let rate = |o: &ConformObservation, h: &Result<Heard, String>| {
            rate_case(o, &alarms_r, "events/alarms/{src}", Some(h)).unwrap()
        };
        // Two of `a` 10 s apart, in a 20 s window: beyond `low`.
        let twice = window(
            vec![
                occurrence("a", 1, 1.0, None),
                occurrence("a", 2, 11.0, None),
            ],
            20.0,
        );
        let c = rate(&o, &twice);
        assert_eq!(c.verdict, Judgement::Established, "{c:#?}");
        assert!(
            c.detail
                .as_deref()
                .unwrap()
                .contains("2 occurrences of zk2/lab/al/al.v1/events/alarms/a"),
            "{c:#?}"
        );
        // `a` and `b` once each: no excess, and 20 s is shorter than a minute.
        let once = window(
            vec![occurrence("a", 1, 1.0, None), occurrence("b", 2, 2.0, None)],
            20.0,
        );
        assert!(matches!(&rate(&o, &once).verdict,
            Judgement::Unobservable { reason } if reason.contains("short of a minute")));
        // 60.5 s listened is 59.5 s counted, past the 1 s reply timeout:
        // short of a minute still.
        let almost = window(vec![occurrence("a", 1, 1.0, None)], 60.5);
        assert!(matches!(&rate(&o, &almost).verdict,
            Judgement::Unobservable { reason } if reason.contains("59.5s from its declaration")));
        // Over 61 s, 60 counted, nothing lost, the owner present: kept.
        let long = window(
            vec![occurrence("a", 1, 1.0, None), occurrence("b", 2, 2.0, None)],
            61.0,
        );
        assert!(matches!(
            &rate(&o, &long).verdict,
            Judgement::NotEstablished { reason } if reason.contains("reliable with block")
        ));
        // Lost deliveries leave it unobservable.
        let mut lossy = window(vec![occurrence("a", 1, 1.0, None)], 61.0);
        lossy.as_mut().unwrap().lagged = 3;
        assert!(matches!(&rate(&o, &lossy).verdict,
            Judgement::Unobservable { reason } if reason.contains("lost 3")));
        // Arrivals 1 s apart, stamps of one clock (compared by value) 70 s
        // apart: the span is the stamps', and keeps `low`.
        let stamped = window(
            vec![
                occurrence("a", 1, 1.0, Some(("ab12", 1.0))),
                occurrence("a", 2, 2.0, Some(("AB12", 71.0))),
            ],
            61.0,
        );
        assert!(matches!(
            rate(&o, &stamped).verdict,
            Judgement::NotEstablished { .. }
        ));
        // Stamps of two clocks: the receive clock's span, 1 s, beyond it.
        let mixed = window(
            vec![
                occurrence("a", 1, 1.0, Some(("ab12", 1.0))),
                occurrence("a", 2, 2.0, Some(("cd34", 71.0))),
            ],
            61.0,
        );
        assert_eq!(rate(&o, &mixed).verdict, Judgement::Established);
        // A best-effort event: never lossless, named, however long.
        let logs_once = window(
            vec![(
                "zk2/lab/al/al.v1/events/logs/a/00000001".to_owned(),
                Arrival {
                    at: Duration::from_secs(1),
                    stamp: None,
                },
            )],
            7200.0,
        );
        let c = rate_case(&o, &logs, "events/logs/{src}", Some(&logs_once)).unwrap();
        assert!(
            matches!(&c.verdict, Judgement::Unobservable { reason }
                if reason.contains("best-effort: a dropped sample leaves no trace")),
            "{c:#?}"
        );
        let b = budget_case(&o, &logs, "events/logs/{src}", Some(&logs_once), None).unwrap();
        assert!(
            matches!(&b.verdict, Judgement::Unobservable { reason }
                if reason.contains("not shown to have lost no delivery")
                    && reason.contains("best-effort")),
            "{b:#?}"
        );
        // Budget: three members within an hour's retention, above 2.
        let three = window(
            vec![
                occurrence("a", 1, 1.0, None),
                occurrence("b", 2, 2.0, None),
                occurrence("c", 3, 3.0, None),
            ],
            20.0,
        );
        let b = budget_case(&o, &alarms_r, "events/alarms/{src}", Some(&three), None).unwrap();
        assert_eq!(b.verdict, Judgement::Established, "{b:#?}");
        assert!(
            b.detail
                .as_deref()
                .unwrap()
                .contains("within its retention of an hour"),
            "{b:#?}"
        );
        assert_eq!(b.case, CaseId::BudgetWindow);
        // Two members within the bound, over 20 s of an hour's retention:
        // a span counts past the reply timeout too.
        let b = budget_case(&o, &alarms_r, "events/alarms/{src}", Some(&once), None).unwrap();
        assert!(
            matches!(&b.verdict, Judgement::Unobservable { reason }
                if reason.contains("at least 3601 s (`--for 3601`)")),
            "{b:#?}"
        );
        // A listened hour is short of a counted one.
        let hour_only = window(vec![occurrence("a", 1, 1.0, None)], 3600.0);
        let b = budget_case(&o, &alarms_r, "events/alarms/{src}", Some(&hour_only), None).unwrap();
        assert!(
            matches!(&b.verdict, Judgement::Unobservable { reason }
                if reason.contains("`--for 3601`")),
            "{b:#?}"
        );
        // Over the whole counted hour, nothing lost, the owner present: clean.
        let hour = window(
            vec![occurrence("a", 1, 1.0, None), occurrence("b", 2, 2.0, None)],
            3601.0,
        );
        let b = budget_case(&o, &alarms_r, "events/alarms/{src}", Some(&hour), None).unwrap();
        assert!(
            matches!(&b.verdict, Judgement::NotEstablished { reason }
                if reason.contains("the owner present throughout and a lease after")),
            "{b:#?}"
        );
        // The same hour, a delivery lost: unobservable.
        let mut lossy_hour = hour.clone();
        lossy_hour.as_mut().unwrap().lagged = 1;
        let b = budget_case(
            &o,
            &alarms_r,
            "events/alarms/{src}",
            Some(&lossy_hour),
            None,
        )
        .unwrap();
        assert!(
            matches!(&b.verdict, Judgement::Unobservable { reason } if reason.contains("lost 1")),
            "{b:#?}"
        );
        // The owner's tokens watched only 2 s past the window, short of the
        // longer of the lease and wait_before_close, and the reply timeout:
        // a failure in the last lease could still be on its way, for the
        // population and for the rate.
        let mut short_tail = o.clone();
        if let Some(Ok(p)) = &mut short_tail.window_presence {
            p.tail = Duration::from_secs(2);
        }
        let b = budget_case(
            &short_tail,
            &alarms_r,
            "events/alarms/{src}",
            Some(&hour),
            None,
        )
        .unwrap();
        assert!(
            matches!(&b.verdict, Judgement::Unobservable { reason }
                if reason.contains(
                    "short of the longer of the lease and wait_before_close, and the reply \
                     timeout (11.0s)")),
            "{b:#?}"
        );
        assert!(matches!(&rate(&short_tail, &long).verdict,
            Judgement::Unobservable { reason } if reason.contains("not present throughout")));
        // The owner's token went mid-window: unobservable, and said so.
        if let Some(Ok(p)) = &mut o.window_presence {
            p.gone = p.held.clone();
        }
        let b = budget_case(&o, &alarms_r, "events/alarms/{src}", Some(&hour), None).unwrap();
        assert!(
            matches!(&b.verdict, Judgement::Unobservable { reason }
                if reason.contains("not present throughout")
                    && reason.contains("went while the window listened")),
            "{b:#?}"
        );
        assert!(matches!(&rate(&o, &long).verdict,
            Judgement::Unobservable { reason } if reason.contains("went while the window listened")));
        // The no-ceiling cardinality: not asked.
        let b = budget_case(&o, &journal, "events/journal/{src}", Some(&three), None).unwrap();
        assert_eq!(b.verdict, Judgement::NotAsked, "{b:#?}");
        assert!(b.detail.as_deref().unwrap().contains("no-ceiling"));
    }

    /// A stalled reader's window reads unobservable (core §2.7, 0.27; #753):
    /// over a whole counted hour, nothing lagged or capped and the owner
    /// present a lease after, a window is still not lossless when this
    /// run's own transport closed, or its ticker stopped longer than the
    /// bound — `wait_before_close`, or the lease less one keep-alive — or
    /// its receive path was not watched; for the population and for the
    /// rate alike. A gap of exactly the bound is no stall.
    #[test]
    fn a_stalled_readers_window_reads_unobservable() {
        let rev = alarms();
        let alarms_r = rev
            .contract()
            .resources
            .iter()
            .find(|r| r.template.as_str() == "alarms/{src}")
            .unwrap()
            .clone();
        let hour: Result<Heard, String> = {
            let mut h = Heard {
                listened: Duration::from_secs(3601),
                ..Heard::default()
            };
            for (k, a) in [occurrence("a", 1, 1.0, None), occurrence("b", 2, 2.0, None)] {
                h.received += 1;
                h.arrivals.entry(k).or_default().push(a);
            }
            Ok(h)
        };
        let mut o = conforming();
        o.revision = Some(Arc::clone(&rev));
        o.presence = Ok(Observed::from_keys("zk2/lab/al/@zk/**", &[], true));
        let verdicts = |o: &ConformObservation| {
            let b = budget_case(o, &alarms_r, "events/alarms/{src}", Some(&hour), None).unwrap();
            let r = rate_case(o, &alarms_r, "events/alarms/{src}", Some(&hour)).unwrap();
            (b.verdict, r.verdict)
        };
        let seen = |gap_ms: u64, closed: u64| {
            Some(Ok(StallSeen {
                gap: Duration::from_millis(gap_ms),
                transports_closed: closed,
                watched: Duration::from_secs(3613),
            }))
        };
        let unobservable = |v: &Judgement, want: &str| {
            assert!(
                matches!(v, Judgement::Unobservable { reason }
                    if reason.contains("not shown to have lost no delivery") && reason.contains(want)),
                "{want}: {v:#?}"
            );
        };
        // The control: clean, for both.
        let (b, r) = verdicts(&o);
        assert!(
            matches!(&b, Judgement::NotEstablished { reason } if reason.contains("which never stalled")),
            "{b:#?}"
        );
        assert!(
            matches!(&r, Judgement::NotEstablished { reason } if reason.contains("which never stalled")),
            "{r:#?}"
        );
        // Its own transport closed: what the router held for it is gone.
        o.reader_stall = seen(60, 1);
        let (b, r) = verdicts(&o);
        unobservable(&b, "saw 1 of its own transport(s) close");
        unobservable(&r, "saw 1 of its own transport(s) close");
        // Its process stopped 7 s, beyond wait_before_close's 5 s.
        o.reader_stall = seen(7000, 0);
        let (b, r) = verdicts(&o);
        unobservable(&b, "stalled 7.00s, longer than the 5.00s");
        unobservable(&r, "stalled 7.00s, longer than the 5.00s");
        // Exactly the bound: no stall.
        o.reader_stall = seen(5000, 0);
        let (b, r) = verdicts(&o);
        assert!(matches!(b, Judgement::NotEstablished { .. }), "{b:#?}");
        assert!(matches!(r, Judgement::NotEstablished { .. }), "{r:#?}");
        // A 1 s lease bounds a stall at 750 ms, past its last keep-alive:
        // an 800 ms gap is beyond it. Its owner is watched 6 s past the
        // window: wait_before_close's 5 s, longer than the lease, and the
        // 1 s reply timeout (observer §5.2).
        let mut short = o.clone();
        short.spec.routers.lease = Duration::from_secs(1);
        assert_eq!(short.spec.presence_tail(), Duration::from_secs(6));
        if let Some(Ok(p)) = &mut short.window_presence {
            p.tail = Duration::from_secs(6);
        }
        short.reader_stall = seen(800, 0);
        let (b, _) = verdicts(&short);
        unobservable(&b, "longer than the 0.75s");
        short.reader_stall = seen(700, 0);
        assert!(matches!(
            verdicts(&short).0,
            Judgement::NotEstablished { .. }
        ));
        // The keep-alive interval is the routers' own (#1011): with a 10 s
        // `wait_before_close`, a 10 s lease kept by two keep-alives bounds
        // a stall at 5 s, the lease less one 5 s interval, where four
        // would bound it at 7.5 s. A 6 s gap is beyond the first alone.
        let mut two = o.clone();
        two.spec.routers.wait_before_close = Duration::from_secs(10);
        two.reader_stall = seen(6000, 0);
        assert!(matches!(verdicts(&two).0, Judgement::NotEstablished { .. }));
        two.spec.routers.keep_alive = 2;
        let (b, r) = verdicts(&two);
        unobservable(&b, "stalled 6.00s, longer than the 5.00s");
        unobservable(&r, "stalled 6.00s, longer than the 5.00s");
        // Not watched, or a watch that could not be made: never lossless.
        o.reader_stall = None;
        unobservable(&verdicts(&o).0, "did not watch its own receive path");
        o.reader_stall = Some(Err("no listener".into()));
        unobservable(
            &verdicts(&o).1,
            "could not watch its own receive path: no listener",
        );
    }

    /// A key a more specific template wins is that template's member, never
    /// the wider one's, though its selector reaches it (§2.2): `items/total`
    /// is the literal resource's, so `items/{item}` counts one member, not
    /// two, against its bound of 1.
    #[test]
    fn a_member_is_counted_for_the_template_it_resolves_to() {
        let dir = std::env::temp_dir().join(format!("zenkey-fleet-resolve-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let l = zenkey_model::contract::load_str(
            "[interface]\nname = \"inv\"\nmajor = 1\n\
             [resources.\"items/{item}\"]\nkind = \"state\"\ntype = { raw = \"text/plain\" }\n\
             params = { item = \"string\" }\ncardinality = 1\n\
             [resources.\"items/total\"]\nkind = \"state\"\ntype = { raw = \"text/plain\" }\n",
            &dir,
            None,
        );
        let c = l.contract.unwrap_or_else(|| panic!("{}", l.report));
        let items = c
            .resources
            .iter()
            .find(|r| r.template.as_str() == "items/{item}")
            .unwrap();
        let total = c
            .resources
            .iter()
            .find(|r| r.template.as_str() == "items/total")
            .unwrap();
        let a = "zk2/lab/inv/inv.v1/state/items/a";
        let t = "zk2/lab/inv/inv.v1/state/items/total";
        assert!(resolves_to(Some(&c), items, a));
        assert!(!resolves_to(Some(&c), items, t), "the literal wins");
        assert!(resolves_to(Some(&c), total, t));
        assert!(!resolves_to(
            Some(&c),
            items,
            "zk2/lab/inv/inv.v1/stream/items/a"
        ));
        assert!(resolves_to(None, items, t), "no contract, no filter");
        let h = Heard {
            arrivals: [a, t]
                .into_iter()
                .map(|k| {
                    (
                        k.to_owned(),
                        vec![Arrival {
                            at: Duration::from_secs(1),
                            stamp: None,
                        }],
                    )
                })
                .collect(),
            ..Heard::default()
        };
        assert_eq!(members_heard(Some(&c), items, &h).len(), 1);
    }

    /// config.v1 (#768, CC): a service whose descriptor does not list it is
    /// not asked any `config-*` case, one row each; one that does is asked
    /// the projection over both readings, each document's freshness, the
    /// view's form, each probe's refusal and the dry run — each pole from
    /// values.
    #[test]
    fn the_config_cases_read_config_v1_over_the_window() {
        use crate::bus::config::{ConfigGet, ConfigObservation, ConfigSpec, ServiceDocs};
        use crate::bus::conform::{ConfigConform, ConfigProbe, ProbeExpect, ProbeOutcome};
        use crate::bus::health::{Replied, Stamped};
        use crate::report::{ConfigActReport, ConfigRefusal, PresenceAttribution};
        use zenkey_model::config::{ConfigStatus, ConfigView};

        let r = judge(&conforming());
        for id in CONFIG_CASES {
            let c = case(&r, id, "service");
            assert_eq!(c.verdict, Judgement::NotAsked, "{c:#?}");
            assert!(
                c.detail
                    .as_deref()
                    .unwrap()
                    .contains("lists neither config.v1 nor config.v2")
            );
        }

        let at = read_at();
        let view = |sensitive_value: bool| -> ConfigView {
            let mut pin = json!({"name": "pin", "kind": "text", "description": "p",
                                 "sensitive": true, "source": "file"});
            if sensitive_value {
                pin["value"] = json!("0000");
            }
            serde_json::from_value(json!({
                "service": "lab/m", "instance": INST, "revision": 3, "confirm_floor_s": 10,
                "groups": [
                    {"name": "duty", "class": "hot", "description": "d", "writable": true,
                     "parameters": [{"name": "fraction_ppm", "kind": "integer",
                                     "description": "p", "value": 10000, "source": "file"}]},
                    {"name": "sim", "class": "hot", "description": "d", "writable": true,
                     "parameters": [pin]},
                    {"name": "queue", "class": "hot", "description": "d", "writable": false,
                     "parameters": []}
                ]
            }))
            .unwrap()
        };
        let docs = |v: &ConfigView, status: ConfigStatus, age_s: u64| ServiceDocs {
            view: Some(Replied {
                value: Some(Ok(v.clone())),
                stamp: Some(Stamped {
                    time: at - Duration::from_secs(age_s),
                    clock: OWNER.into(),
                }),
            }),
            status: Some(Replied {
                value: Some(Ok(status)),
                stamp: Some(Stamped {
                    time: at - Duration::from_secs(age_s),
                    clock: OWNER.into(),
                }),
            }),
            record: None,
        };
        let get = |d: ServiceDocs| ConfigGet {
            selector: "zk2/lab/m/config.v1/state/**".into(),
            read_at: at,
            complete: true,
            services: BTreeMap::from([("lab/m".parse().unwrap(), d)]),
        };
        let act = |op: &str, answer: ConfigActAnswer| {
            ProbeOutcome::Call(Ok(Box::new(ConfigActReport {
                namespace: String::new(),
                service: "lab/m".into(),
                profile: crate::report::ConfigProfile::V1,
                operation: op.into(),
                key: format!("zk2/lab/m/config.v1/@op/{op}"),
                request: json!({}),
                request_bytes: None,
                actor: None,
                request_id: None,
                checked: None,
                across_face: false,
                timeout_s: 1.0,
                answer,
            })))
        };
        let refused = |code: &str, cause: Option<&str>| ConfigActAnswer::Refused {
            refusal: ConfigRefusal {
                code: code.into(),
                message: Some("m".into()),
                cause: cause.map(str::to_owned),
                error: None,
                detail_undecodable: None,
                mark: None,
            },
        };
        let refusal = |subject: &str, codes, outcome| ConfigProbe {
            case: CaseId::ConfigRefusal,
            subject: subject.into(),
            expect: ProbeExpect::Refused {
                codes,
                rule: "the rule",
            },
            outcome,
        };
        const NOT_FOUND: &[(&str, Option<&str>)] = &[("not_found", None)];
        const UNAVAILABLE: &[(&str, Option<&str>)] = &[("unavailable", Some("config"))];
        let with = |first: ServiceDocs, last: ServiceDocs, probes: Vec<ConfigProbe>| {
            let mut o = conforming();
            let mut p = presence(Some(OWNER));
            if let Some(ds) = &mut p.descriptors {
                for read in ds.values_mut() {
                    if let DescriptorRead::Served(d) = read {
                        d.interfaces.push(
                            serde_json::from_value(json!({
                                "iface": "config.v1",
                                "contract": format!("sha256:{}", zenkey::config_v1::FINGERPRINT),
                                "minor": 0,
                            }))
                            .unwrap(),
                        );
                    }
                }
            }
            o.presence = Ok(p.clone());
            o.config = Some(ConfigConform {
                first: Ok(get(first)),
                reading: ConfigObservation {
                    namespace: String::new(),
                    address: "lab/m".parse().unwrap(),
                    spec: ConfigSpec {
                        window: Some(WINDOW),
                        clocks_synced: true,
                        ..ConfigSpec::new(WINDOW)
                    },
                    presence: Some(Ok(p)),
                    get: Ok(get(last)),
                    window: None,
                    replay: None,
                    v2: None,
                },
                probes,
                v2: None,
            });
            judge(&o)
        };
        let v = view(false);
        let mut dry_view = v.clone();
        dry_view.groups[0].parameters[0].source = Some(zenkey_model::config::Source::Runtime);
        let probes = vec![
            refusal(
                "@op/set/zk2-conform-none",
                NOT_FOUND,
                act("set/zk2-conform-none", refused("not_found", None)),
            ),
            refusal(
                "@op/set/queue",
                UNAVAILABLE,
                act("set/queue", refused("invalid_request", None)),
            ),
            refusal(
                "@op/confirm",
                NOT_FOUND,
                act(
                    "confirm",
                    ConfigActAnswer::Silent {
                        silence: SilenceView {
                            attempts: 1,
                            transport: None,
                            presence: PresenceAttribution::Present,
                        },
                    },
                ),
            ),
            refusal(
                "@op/cancel",
                NOT_FOUND,
                act("cancel", refused("busy", None)),
            ),
            refusal(
                "@op/persist",
                NOT_FOUND,
                ProbeOutcome::NotMade("a last change exists".into()),
            ),
            ConfigProbe {
                case: CaseId::ConfigRefusal,
                subject: "@op/set/*".into(),
                expect: ProbeExpect::Fanout,
                outcome: ProbeOutcome::Fanout(Ok(FanoutSeen {
                    selector: "zk2/lab/m/config.v1/@op/set/*".into(),
                    codes: vec!["fanout_forbidden".into()],
                    ..FanoutSeen::default()
                })),
            },
            ConfigProbe {
                case: CaseId::ConfigDryRun,
                subject: "@op/set/duty".into(),
                expect: ProbeExpect::DryRun {
                    view: Box::new(v.clone()),
                    group: "duty".into(),
                    parameter: "fraction_ppm".into(),
                    value: zenkey_model::config::Value::Integer(10000),
                },
                outcome: act(
                    "set/duty",
                    ConfigActAnswer::Applied {
                        view: Box::new(dry_view),
                    },
                ),
            },
        ];
        let ok = || docs(&v, ConfigStatus::of(&v), 5);
        let r = with(ok(), ok(), probes.clone());
        assert!(
            case(&r, CaseId::ConfigProjection, "service")
                .verdict
                .conclusive()
                == Some(false)
        );
        for s in ["state/view", "state/status"] {
            let c = case(&r, CaseId::ConfigFresh, s);
            assert_eq!(c.verdict.conclusive(), Some(false), "{c:#?}");
        }
        let c = case(&r, CaseId::ConfigView, "state/view");
        assert_eq!(c.verdict.conclusive(), Some(false), "{c:#?}");
        let passed =
            |s: &str| case(&r, CaseId::ConfigRefusal, s).verdict.conclusive() == Some(false);
        assert!(passed("@op/set/zk2-conform-none") && passed("@op/set/*"));
        let wrong = case(&r, CaseId::ConfigRefusal, "@op/set/queue");
        assert_eq!(wrong.verdict, Judgement::Established);
        assert!(
            wrong
                .detail
                .as_deref()
                .unwrap()
                .contains("not unavailable, cause config")
        );
        assert_eq!(
            case(&r, CaseId::ConfigRefusal, "@op/confirm").verdict,
            Judgement::Established,
            "granted, present, and silent: O3"
        );
        assert!(
            case(&r, CaseId::ConfigRefusal, "@op/cancel")
                .verdict
                .is_unobservable()
        );
        assert!(
            case(&r, CaseId::ConfigRefusal, "@op/persist")
                .verdict
                .is_not_asked()
        );
        let dry = case(&r, CaseId::ConfigDryRun, "@op/set/duty");
        assert_eq!(dry.verdict.conclusive(), Some(false), "{dry:#?}");

        // Stale documents, a status off its view in both readings, a view
        // carrying a sensitive value, a dry run that moved the revision.
        let leaky = view(true);
        let mut off = ConfigStatus::of(&leaky);
        off.revision = 9;
        let mut moved = v.clone();
        moved.revision = 4;
        let mut probes = probes;
        probes.last_mut().unwrap().outcome = act(
            "set/duty",
            ConfigActAnswer::Applied {
                view: Box::new(moved),
            },
        );
        let bad = || docs(&leaky, off.clone(), 120);
        let r = with(bad(), bad(), probes);
        assert_eq!(
            case(&r, CaseId::ConfigProjection, "service").verdict,
            Judgement::Established
        );
        let stale = case(&r, CaseId::ConfigFresh, "state/view");
        assert_eq!(stale.verdict, Judgement::Established, "{stale:#?}");
        assert!(stale.detail.as_deref().unwrap().contains("every 30 s"));
        let form = case(&r, CaseId::ConfigView, "state/view");
        assert_eq!(form.verdict, Judgement::Established);
        assert!(
            form.detail
                .as_deref()
                .unwrap()
                .contains("sim.pin is sensitive")
        );
        let dry = case(&r, CaseId::ConfigDryRun, "@op/set/duty");
        assert_eq!(dry.verdict, Judgement::Established);
        assert!(dry.detail.as_deref().unwrap().contains("revision moved"));
        // One reading off only: unobservable, never the finding.
        let r = with(ok(), bad(), vec![]);
        assert!(
            case(&r, CaseId::ConfigProjection, "service")
                .verdict
                .is_unobservable()
        );
    }

    /// `alarm-key` and `alarm-document` (#800, AC): read only when the
    /// descriptor lists alarms.v1; a phantom key and a document breaking
    /// §2.4 are violations; a sanitized key passes with the SHOULD named;
    /// an empty GET is no verdict.
    #[test]
    fn the_alarm_cases_judge_each_key_and_document() {
        use crate::model::alarms::{AlarmSample, SeedRead};
        use crate::report::AlarmVia;
        let r = judge(&conforming());
        assert_eq!(
            case(&r, CaseId::AlarmKey, "state/alarms/{alert_key}").verdict,
            Judgement::NotAsked,
            "not listed: not asked"
        );
        let mut o = conforming();
        let mut p = presence(Some(OWNER));
        if let Some(ds) = &mut p.descriptors {
            for read in ds.values_mut() {
                if let DescriptorRead::Served(d) = read {
                    let mut v = serde_json::to_value(&**d).unwrap();
                    v["interfaces"].as_array_mut().unwrap().push(json!({
                        "iface": "alarms.v1",
                        "contract": format!("sha256:{}", zenkey::alarms::FINGERPRINT),
                        "minor": 0, "token": false}));
                    **d = serde_json::from_value(v).unwrap();
                }
            }
        }
        o.presence = Ok(p);
        let reply = |key: &str, doc: serde_json::Value| AlarmSample {
            key: format!("zk2/lab/m/alarms.v1/state/alarms/{key}"),
            delete: false,
            payload: serde_json::to_vec(&doc).unwrap(),
            stamp: None,
            at: std::time::Instant::now(),
            wall: std::time::SystemTime::now(),
            via: AlarmVia::Get,
            snapshot_run: None,
        };
        let a = json!({"timestamp": 5, "rule": "link_down", "severity": "warning",
            "state": "firing", "summary": "s", "labels": {"peer": "r2", "port": "eth0"}});
        let mut bad = a.clone();
        bad["observed_at_ms"] = json!(1);
        let read = |replies| {
            Some(Ok(SeedRead {
                asked_at: std::time::Instant::now(),
                complete: true,
                replies,
                discarded: 0,
                envelopes: Default::default(),
            }))
        };
        o.alarms = read(vec![
            reply("0000000000000001", a.clone()),
            reply("a659f813308ad1da", bad),
        ]);
        let r = judge(&o);
        let k = failed(&r, CaseId::AlarmKey, "state/alarms/{alert_key}");
        assert!(k.contains("0000000000000001"), "{k}");
        let d = failed(&r, CaseId::AlarmDocument, "state/alarms/{alert_key}");
        assert!(d.contains("observed_at_ms is before timestamp"), "{d}");
        let unframed = json!({"timestamp": 5, "rule": "link\ndown", "severity": "warning",
            "state": "firing", "summary": "s", "labels": {"port": "22"}});
        o.alarms = read(vec![
            reply("16991d91fb818ca6", unframed),
            reply("a659f813308ad1da", a),
        ]);
        let r = judge(&o);
        let c = case(&r, CaseId::AlarmKey, "state/alarms/{alert_key}");
        assert!(
            matches!(&c.verdict, Judgement::NotEstablished { reason }
                if reason.contains("16991d91fb818ca6") && reason.contains("SHOULD")),
            "{c:#?}"
        );
        o.alarms = read(vec![]);
        let r = judge(&o);
        assert!(
            case(&r, CaseId::AlarmDocument, "state/alarms/{alert_key}")
                .verdict
                .is_unobservable(),
            "an empty GET is no verdict"
        );
    }

    /// `telemetry.v1`'s cases (#819, TC), through the fleet's book over
    /// `meter.v1`: a bare counter that decreased within an epoch presence
    /// established is the continuity case's violation, a gauge's string the
    /// sample case's, a gauge has no continuity, and a resource nothing was
    /// heard of answers nothing.
    #[test]
    fn telemetry_cases_read_the_profiles_reader() {
        use crate::bus::telemetry::{TelemetryObservation, TelemetrySpec};
        use crate::model::telemetry::{
            MetricResource, MetricSample, SampleVia, TelemetryBook, TelemetryScope,
        };
        use std::time::Instant;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../zenkey/tests/contracts/meter.v1.toml");
        let (set, _) = crate::model::catalog::ContractSet::load_path(&path);
        let rev = Arc::clone(set.iter().next().expect("meter.v1"));
        let addr: zenkey_model::grammar::Addr = "lab/meter".parse().unwrap();
        let mut o = conforming();
        o.address = addr.clone();
        o.iface = "meter.v1".parse().unwrap();
        o.served = Some(Ok(ContractState::Held(Arc::clone(&rev))));
        o.revision = Some(Arc::clone(&rev));
        let instance = format!("zk2/lab/meter/@zk/instance/{INST}");
        let mut p = Observed::from_keys(
            "zk2/lab/meter/@zk/**",
            std::slice::from_ref(&instance),
            true,
        );
        p.descriptors = Some(BTreeMap::from([(
            (addr.clone(), INST.parse().unwrap()),
            DescriptorRead::Served(Box::new(
                serde_json::from_value(json!({
                    "format": "zk2-descriptor/0.1",
                    "service": "lab/meter",
                    "instance": INST,
                    "interfaces": [{"iface": "meter.v1",
                                    "contract": rev.fingerprint().to_string(), "minor": 0}],
                }))
                .unwrap(),
            )),
        )]));
        o.presence = Ok(p);
        let resources: Vec<Arc<MetricResource>> = (0..rev.contract().resources.len())
            .filter_map(|i| MetricResource::of(&addr, &rev, i))
            .map(Arc::new)
            .collect();
        let t0 = Instant::now();
        let mut book = TelemetryBook::new(Some(crate::bus::presence::Scope::service(&addr)), t0);
        book.seed(
            &Observed::from_keys("s", &[instance], true),
            std::iter::empty::<(&str, bool)>(),
        );
        let of = |r: &str| {
            Arc::clone(
                resources
                    .iter()
                    .find(|m| m.resource == r)
                    .expect("a resource"),
            )
        };
        let put = |key: &str, payload: &str, ms: u64| MetricSample {
            key: format!("zk2/lab/meter/meter.v1/{key}"),
            delete: false,
            payload: payload.as_bytes().to_vec(),
            attachment: None,
            stamp: None,
            at: t0 + Duration::from_millis(ms),
            via: SampleVia::Subscription,
            frame: None,
        };
        book.sample(&of("stream/drops"), put("stream/drops", "10", 0));
        book.sample(&of("stream/drops"), put("stream/drops", "7", 300));
        // F-157 (zk2py round 48): one sample that does not decode.
        book.sample(&of("stream/drops"), put("stream/drops", "1e400", 450));
        book.sample(&of("stream/level"), put("stream/level", "-70.5", 0));
        book.sample(&of("stream/level"), put("stream/level", "\"x\"", 300));
        book.sample(&of("stream/level"), put("stream/level", "-70.0", 600));
        // F-152 (zk2py round 47): one sample of a counter forms no pair.
        book.sample(&of("stream/bytes"), put("stream/bytes", "1", 0));
        o.telemetry = Some(TelemetryObservation {
            namespace: "acme".into(),
            spec: TelemetrySpec::new(Duration::from_secs(1), Duration::from_secs(2)),
            scope: TelemetryScope::of(&addr),
            resources,
            seed: None,
            book,
            asked: vec![],
            listened: Duration::from_secs(2),
            unresolved: 0,
            skipped: vec![],
            reach: None,
            unobservable: None,
            opening: None,
        });
        let cases = telemetry_cases(&o);
        let verdict = |case: CaseId, subject: &str| {
            cases
                .iter()
                .find(|c| c.case == case && c.subject == subject)
                .unwrap_or_else(|| panic!("{case} {subject}: {cases:#?}"))
                .clone()
        };
        let code = |c: &ConformCase| judgement_exit_code(&c.verdict);
        assert_eq!(cases.len(), 18, "three cases for each of meter.v1's six");
        for r in ["stream/frames", "stream/drops", "state/total"] {
            assert_eq!(code(&verdict(CaseId::TelemetryDeclaration, r)), 0, "{r}");
        }
        let decreased = verdict(CaseId::TelemetryContinuity, "stream/drops");
        assert_eq!(code(&decreased), 1, "{decreased:?}");
        assert!(decreased.detail.as_deref().unwrap().contains("re-mint"));
        // Beside two conforming samples, the one that does not decode leaves
        // "does every sample conform?" unanswered, never a pass.
        let unread = verdict(CaseId::TelemetrySample, "stream/drops");
        assert!(
            matches!(&unread.verdict, Judgement::Unobservable { reason }
                if reason.starts_with("1 of its 3 sample(s) could not be read")
                    && reason.contains("(undecodable)")),
            "{unread:?}"
        );
        let wrong = verdict(CaseId::TelemetrySample, "stream/level");
        assert!(
            wrong.detail.as_deref().unwrap().contains("wrong_type"),
            "{wrong:?}"
        );
        assert!(
            verdict(CaseId::TelemetryContinuity, "stream/level")
                .verdict
                .is_not_asked()
        );
        assert!(
            verdict(CaseId::TelemetrySample, "stream/frames")
                .verdict
                .is_unobservable()
        );
        assert!(
            verdict(CaseId::TelemetryContinuity, "stream/frames")
                .verdict
                .is_unobservable()
        );
        // Zero pairs never pass: `bytes`, heard once, could not tell.
        let once = verdict(CaseId::TelemetryContinuity, "stream/bytes");
        assert!(
            matches!(&once.verdict, Judgement::Unobservable { reason }
                if reason.contains("1 of its 1 counter") && reason.contains("no pair formed")),
            "{once:?}"
        );
    }

    /// `telemetry-*` over `telemetry.v2`'s frames (#983 T2), through the
    /// fleet's book over `meterframe.v1`: each frame resource's declaration
    /// is its `telemetry.series`; its series' samples are its included
    /// values; a 64-bit counter's decrease within one run is the
    /// violation, a 24-bit counter's pairs within its window pass, and a
    /// counter series heard once could not tell.
    #[test]
    fn telemetry_cases_read_a_frames_series() {
        use crate::bus::telemetry::{TelemetryObservation, TelemetrySpec};
        use crate::model::telemetry::{
            MetricResource, MetricSample, SampleVia, TelemetryBook, TelemetryScope,
        };
        use std::time::Instant;
        use zenkey_model::wire::{Run, Seq, Stamp};
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../spec/profiles/telemetry/conformance/contracts/meterframe.v1.toml");
        let (set, problems) = crate::model::catalog::ContractSet::load_path(&path);
        assert!(problems.is_empty(), "{problems:?}");
        let rev = Arc::clone(set.iter().next().expect("meterframe.v1"));
        let addr: zenkey_model::grammar::Addr = "lab/meterframe".parse().unwrap();
        let mut o = conforming();
        o.address = addr.clone();
        o.iface = "meterframe.v1".parse().unwrap();
        o.served = Some(Ok(ContractState::Held(Arc::clone(&rev))));
        o.revision = Some(Arc::clone(&rev));
        let instance = format!("zk2/lab/meterframe/@zk/instance/{INST}");
        let mut p = Observed::from_keys("zk2/lab/meterframe/@zk/**", &[instance], true);
        p.descriptors = Some(BTreeMap::from([(
            (addr.clone(), INST.parse().unwrap()),
            DescriptorRead::Served(Box::new(
                serde_json::from_value(json!({
                    "format": "zk2-descriptor/0.1",
                    "service": "lab/meterframe",
                    "instance": INST,
                    "interfaces": [{"iface": "meterframe.v1",
                                    "contract": rev.fingerprint().to_string(), "minor": 0}],
                }))
                .unwrap(),
            )),
        )]));
        o.presence = Ok(p);
        let resources: Vec<Arc<MetricResource>> = (0..rev.contract().resources.len())
            .filter_map(|i| MetricResource::of(&addr, &rev, i))
            .map(Arc::new)
            .collect();
        assert_eq!(
            resources.len(),
            4,
            "a bare counter and three frame resources"
        );
        let t0 = Instant::now();
        let mut book = TelemetryBook::new(None, t0);
        let mut put = |template: &str, seq: u32, value: serde_json::Value| {
            let m = resources
                .iter()
                .find(|m| m.resource == format!("stream/{template}"))
                .expect("a frame resource");
            let l = &m.frame.as_ref().expect("its series").layout;
            let body = zenkey_model::frame::Frame::from_json(&value, l, None)
                .and_then(|f| f.write(l))
                .expect("a frame")
                .bytes;
            book.frame(
                m,
                MetricSample {
                    key: format!("zk2/lab/meterframe/meterframe.v1/stream/{template}"),
                    delete: false,
                    payload: body,
                    attachment: None,
                    stamp: None,
                    at: t0 + Duration::from_millis(u64::from(seq) * 100),
                    via: SampleVia::Subscription,
                    frame: Some(l.tag()),
                },
                Some(Ok(Stamp {
                    run: Run::U16(1),
                    seq: Seq::new(seq).unwrap(),
                })),
            );
        };
        let time = |s: u64| json!({"s": s, "ms": 0});
        put(
            "frames/totals",
            0,
            json!({"time": time(10), "records": [{"full": true, "values": {
                "frames_total": 100, "temperature": "21.5"}}]}),
        );
        put(
            "frames/totals",
            1,
            json!({"time": time(11), "records": [{"full": true, "values": {
                "frames_total": 80, "temperature": "21.5"}}]}),
        );
        put(
            "frames/bytes",
            0,
            json!({"time": time(20), "records": [
                {"full": true, "values": {"rx": 100}},
                {"full": true, "at": "scheduled", "values": {"rx": 400}},
                {"full": true, "at": "scheduled", "values": {"rx": 700}}]}),
        );
        put(
            "frames/link",
            0,
            json!({"time": time(30), "records": [{"full": true, "values": {
                "dropped": 3, "queue_depth": "out_of_range"}}]}),
        );
        o.telemetry = Some(TelemetryObservation {
            namespace: "acme".into(),
            spec: TelemetrySpec::new(Duration::from_secs(1), Duration::from_secs(2)),
            scope: TelemetryScope::of(&addr),
            resources,
            seed: None,
            book,
            asked: vec![],
            listened: Duration::from_secs(2),
            unresolved: 0,
            skipped: vec![],
            reach: None,
            unobservable: None,
            opening: None,
        });
        let cases = telemetry_cases(&o);
        let verdict = |case: CaseId, subject: &str| {
            cases
                .iter()
                .find(|c| c.case == case && c.subject == subject)
                .unwrap_or_else(|| panic!("{case} {subject}: {cases:#?}"))
                .clone()
        };
        let code = |c: &ConformCase| judgement_exit_code(&c.verdict);
        assert_eq!(
            cases.len(),
            12,
            "three cases for each of meterframe.v1's four"
        );
        for r in [
            "stream/frames/link",
            "stream/frames/totals",
            "stream/frames/bytes",
        ] {
            let d = verdict(CaseId::TelemetryDeclaration, r);
            assert_eq!(code(&d), 0, "{d:?}");
        }
        let decreased = verdict(CaseId::TelemetryContinuity, "stream/frames/totals");
        assert_eq!(code(&decreased), 1, "{decreased:?}");
        assert!(
            decreased.detail.as_deref().unwrap().contains("100 → 80"),
            "{decreased:?}"
        );
        let bytes = verdict(CaseId::TelemetryContinuity, "stream/frames/bytes");
        assert_eq!(code(&bytes), 0, "{bytes:?}");
        assert_eq!(
            code(&verdict(CaseId::TelemetrySample, "stream/frames/bytes")),
            0
        );
        let once = verdict(CaseId::TelemetryContinuity, "stream/frames/link");
        assert!(
            matches!(&once.verdict, Judgement::Unobservable { reason }
                if reason.contains("field dropped") && reason.contains("no pair formed")),
            "{once:?}"
        );
        assert_eq!(
            code(&verdict(CaseId::TelemetrySample, "stream/frames/link")),
            0,
            "an out_of_range reading is no sample, and no finding"
        );
    }

    /// `timing-*` (#908, MC), over `pace.v1`'s `cmd` as the profile's tool
    /// reader holds it: a second's pause with the owner present
    /// throughout, nothing lost, is the deadline's violation and the
    /// period's; `axis/{axis}`, nothing held of it, answers neither.
    #[test]
    fn timing_cases_read_the_profiles_tool_reader() {
        use crate::bus::timing::{TimingObservation, TimingSpec};
        use crate::model::timing::{TimedSample, TimingBook, TimingScope, timed_resources};
        use std::time::{Instant, SystemTime};
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../zenkey/tests/contracts/pace.v1.toml");
        let (set, _) = crate::model::catalog::ContractSet::load_path(&path);
        let rev = Arc::clone(set.iter().next().expect("pace.v1"));
        let addr: zenkey_model::grammar::Addr = "lab/pace".parse().unwrap();
        let mut o = conforming();
        o.address = addr.clone();
        o.iface = "pace.v1".parse().unwrap();
        o.served = Some(Ok(ContractState::Held(Arc::clone(&rev))));
        o.revision = Some(Arc::clone(&rev));
        let instance = format!("zk2/lab/pace/@zk/instance/{INST}");
        let alive = format!("zk2/lab/pace/@zk/alive/pace.v1/{INST}/0123456789abcdef");
        let mut p = Observed::from_keys(
            "zk2/lab/pace/@zk/**",
            &[instance.clone(), alive.clone()],
            true,
        );
        p.descriptors = Some(BTreeMap::from([(
            (addr.clone(), INST.parse().unwrap()),
            DescriptorRead::Served(Box::new(
                serde_json::from_value(json!({
                    "format": "zk2-descriptor/0.1",
                    "service": "lab/pace",
                    "instance": INST,
                    "interfaces": [{"iface": "pace.v1",
                                    "contract": rev.fingerprint().to_string(), "minor": 0}],
                }))
                .unwrap(),
            )),
        )]));
        o.presence = Ok(p.clone());
        let t0 = Instant::now();
        let mut book = TimingBook::new(timed_resources(&addr, &rev), None, false, t0);
        book.seed(&p, true, t0, &BTreeSet::new());
        book.start(t0);
        let ms = Duration::from_millis;
        for n in 1..50u64 {
            if !(20..30).contains(&n) {
                book.sample(&TimedSample {
                    key: "zk2/lab/pace/pace.v1/stream/cmd".into(),
                    delete: false,
                    stamp: None,
                    arrival: t0 + ms(n * 100),
                    wall: SystemTime::now(),
                });
            }
            book.tick(t0 + ms(n * 100 + 50));
        }
        book.finish(t0 + ms(5000));
        o.timing = Some(TimingObservation {
            namespace: "acme".into(),
            spec: TimingSpec::new(Duration::from_secs(1), Duration::from_secs(5)),
            scope: TimingScope::of(&addr),
            book,
            asked: vec![],
            opening: None,
            discarded: 0,
            skipped: vec![],
            reach: None,
            unobservable: None,
        });
        let cases = timing_cases(&o);
        let verdict = |case: CaseId, subject: &str| {
            cases
                .iter()
                .find(|c| c.case == case && c.subject == subject)
                .unwrap_or_else(|| panic!("{case} {subject}: {cases:#?}"))
                .clone()
        };
        let code = |c: &ConformCase| judgement_exit_code(&c.verdict);
        assert_eq!(
            cases.len(),
            4,
            "two cases for each of pace.v1's two: {cases:#?}"
        );
        let missed = verdict(CaseId::TimingDeadline, "stream/cmd");
        assert_eq!(code(&missed), 1, "{missed:?}");
        assert!(
            missed
                .detail
                .as_deref()
                .is_some_and(|d| d.contains("owner was present")),
            "{missed:?}"
        );
        let slow = verdict(CaseId::TimingPeriod, "stream/cmd");
        assert_eq!(code(&slow), 1, "{slow:?}");
        for case in [CaseId::TimingPeriod, CaseId::TimingDeadline] {
            let axis = verdict(case, "stream/axis/{axis}");
            assert_eq!(
                code(&axis),
                2,
                "nothing held of it answers nothing: {axis:?}"
            );
        }
    }

    fn scenario(name: &str) -> Contract {
        let l = zenkey_model::contract::load_path(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../zenkey/tests/contracts")
                .join(name),
        );
        l.contract.unwrap_or_else(|| panic!("{}", l.report))
    }

    /// The desired.v1 cases (#840, DD): a conforming target's report and
    /// binding pass; a malformed report, a role with no report and a
    /// binding §2.3 refuses are each the violation; the author's side
    /// passes on its declaration and names an unchanged re-put.
    #[test]
    fn desired_cases_judge_the_target_and_the_author() {
        use crate::model::desired::{
            DesiredRead, ReportReply, ReportsGet, RoleRead, RoleResolution, SliceFrom, TargetRead,
        };
        use zenkey_model::desired::{BindingProblem, Listing, Seen};
        const D: &str = "zk2/lab/author/tasking.v1/state/tasks/lab/worker";
        const RP: &str = "zk2/lab/worker/worker.v1/state/desired/task";
        let target = |report: &str, problems: Vec<BindingProblem>| {
            let mut res = RoleResolution::bare("task", Some(Listing::Listed { bound: true }));
            res.author = Some("lab/author".parse().unwrap());
            if problems.is_empty() {
                res.slice = vec![D.into()];
                res.slice_from = Some(SliceFrom::AuthorContract);
            }
            res.binding_problems = problems;
            DesiredRead {
                began: std::time::Instant::now(),
                at: std::time::SystemTime::now(),
                cut_off: None,
                presence: None,
                targets: vec![TargetRead {
                    addr: "lab/worker".parse().unwrap(),
                    seen: Seen::Present,
                    seen_why: None,
                    word: None,
                    descriptor: Ok(None),
                    roles: vec![RoleRead {
                        major: crate::model::desired::Major::V1,
                        resolution: res,
                        author_seen: None,
                        current: None,
                        archived: None,
                    }],
                    reports: Some(Ok(ReportsGet {
                        selectors: vec![RP.into()],
                        complete: true,
                        replies: vec![ReportReply {
                            key: RP.into(),
                            read: zenkey_model::desired::decode(report.as_bytes()),
                            stamp: None,
                            horizon: zenkey_model::freshness::Horizon::Undeclared,
                        }],
                        packed: vec![],
                        at: std::time::SystemTime::now(),
                    })),
                }],
                asked: vec![],
            }
        };
        let mut o = conforming();
        o.address = "lab/worker".parse().unwrap();
        o.iface = "worker.v1".parse().unwrap();
        o.revision = Some(Arc::new(Revision::from_contract(
            scenario("worker.v1.toml"),
            crate::report::ContractSource::Bus,
        )));
        let ok = format!(r#"{{"key": "{D}", "source": "baseline"}}"#);
        o.desired = Some(target(&ok, vec![]));
        let cases = desired_cases(&o);
        let verdict = |cases: &[ConformCase], c: CaseId| {
            cases
                .iter()
                .find(|x| x.case == c)
                .unwrap_or_else(|| panic!("{c}: {cases:#?}"))
                .clone()
        };
        let r = verdict(&cases, CaseId::DesiredReport);
        assert!(
            matches!(&r.verdict, Judgement::NotEstablished { reason }
                if reason.contains("covered: task by zk2/lab/worker/worker.v1/state/desired/task")),
            "the pass names the role and its report: {r:?}"
        );
        let b = verdict(&cases, CaseId::DesiredBinding);
        assert_eq!(b.subject, "requires.task");
        assert!(
            matches!(b.verdict, Judgement::NotEstablished { .. }),
            "{b:?}"
        );
        assert_eq!(
            verdict(&cases, CaseId::DesiredAuthor).verdict,
            Judgement::NotAsked,
            "worker.v1 authors no desired resource"
        );
        let malformed = format!(r#"{{"key": "{D}", "source": "desired"}}"#);
        o.desired = Some(target(&malformed, vec![]));
        let r = verdict(&desired_cases(&o), CaseId::DesiredReport);
        assert_eq!(r.verdict, Judgement::Established);
        assert!(r.detail.unwrap().contains("malformed (source)"));
        o.desired = Some(target(r#"{"source": "baseline"}"#, vec![]));
        let r = verdict(&desired_cases(&o), CaseId::DesiredReport);
        assert!(
            r.detail.unwrap().contains("role task: no report"),
            "a role with no report"
        );
        // A report of the slice under another interface of the service is
        // that interface's: it covers no role of this one (review of #856).
        let mut elsewhere = target(&ok, vec![]);
        if let Some(Ok(g)) = &mut elsewhere.targets[0].reports {
            g.replies[0].key = "zk2/lab/worker/other.v1/state/desired/task".into();
        }
        o.desired = Some(elsewhere);
        let r = verdict(&desired_cases(&o), CaseId::DesiredReport);
        assert_eq!(r.verdict, Judgement::Established, "{r:?}");
        assert!(
            r.detail
                .as_deref()
                .unwrap_or_default()
                .contains("role task: no report"),
            "{r:?}"
        );
        // A role with no slice owes no report, and the pass names it.
        let mut owed = target(&ok, vec![BindingProblem::NotOneAuthor]);
        if let Some(Ok(g)) = &mut owed.targets[0].reports {
            g.replies.clear();
        }
        o.desired = Some(owed);
        let r = verdict(&desired_cases(&o), CaseId::DesiredReport);
        assert!(
            matches!(&r.verdict, Judgement::NotEstablished { reason }
                if reason.contains("none is owed: role(s) task")),
            "{r:?}"
        );
        o.desired = Some(target(&ok, vec![BindingProblem::NotOneAuthor]));
        let b = verdict(&desired_cases(&o), CaseId::DesiredBinding);
        assert_eq!(b.verdict, Judgement::Established);
        assert!(b.detail.unwrap().contains("not_one_author"));
        // The author's side.
        let mut a = conforming();
        a.iface = "tasking.v1".parse().unwrap();
        a.revision = Some(Arc::new(Revision::from_contract(
            scenario("tasking.v1.toml"),
            crate::report::ContractSource::Bus,
        )));
        let c = verdict(&desired_cases(&a), CaseId::DesiredAuthor);
        assert_eq!(c.subject, "state/tasks/{system}/{service}");
        assert!(
            matches!(&c.verdict, Judgement::NotEstablished { reason } if reason.contains("system (self.system)")),
            "{c:?}"
        );
        let invalid = zenkey_model::contract::load_str(
            "[interface]\nname = \"t\"\nmajor = 1\nminor = 0\nuses = [\"desired.v1\"]\n\
             [resources.\"tasks/{system}/{extra}\"]\nkind = \"state\"\n\
             type = { raw = \"application/octet-stream\" }\ncardinality = 4\n\
             params = { system = \"string\", extra = \"string\" }\n\
             annotations = { \"desired.target_param\" = \"system\" }\n",
            std::path::Path::new("."),
            None,
        );
        a.revision = Some(Arc::new(Revision::from_contract(
            invalid
                .contract
                .unwrap_or_else(|| panic!("{}", invalid.report)),
            crate::report::ContractSource::Bus,
        )));
        let c = verdict(&desired_cases(&a), CaseId::DesiredAuthor);
        assert_eq!(c.verdict, Judgement::Established);
        assert!(c.detail.unwrap().contains("param_not_target"));
    }

    // ── redundancy.v1 (#841, RC) ────────────────────────────────────────

    const A: &str = "000000000000000a";
    const B: &str = "000000000000000b";

    /// `ledger.v1` as `zenkey`'s scenarios hold it, governed (`claim`), or
    /// with its `uses` and election taken out.
    fn ledger(governed: bool) -> Arc<Revision> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../zenkey/tests/contracts/ledger.v1.toml");
        let mut text = std::fs::read_to_string(&path).unwrap();
        if !governed {
            text = text.replace("uses  = [\"redundancy.v1\"]\n", "").replace(
                "[defaults]\nannotations = { \"redundancy.election\" = \"claim\" }\n",
                "",
            );
        }
        let l = zenkey_model::contract::load_str(&text, path.parent().unwrap(), None);
        Arc::new(Revision::from_contract(
            l.contract.unwrap_or_else(|| panic!("{}", l.report)),
            crate::report::ContractSource::Bus,
        ))
    }

    /// `lab/ledger`'s A and B: (holds its interface token, marked standby,
    /// tokenless) each.
    fn ledger_presence(rev: &Revision, a: (bool, bool, bool), b: (bool, bool, bool)) -> Observed {
        let fp = rev.fingerprint().clone();
        let mut keys = Vec::new();
        let mut descriptors = BTreeMap::new();
        for (id, (holds, standby, tokenless)) in [(A, a), (B, b)] {
            keys.push(format!("zk2/lab/ledger/@zk/instance/{id}"));
            if holds {
                keys.push(format!(
                    "zk2/lab/ledger/@zk/alive/ledger.v1/{id}/{}",
                    fp.hex().fp16()
                ));
            }
            let d = json!({
                "format": "zk2-descriptor/0.1", "service": "lab/ledger", "instance": id,
                "interfaces": [{"iface": "ledger.v1", "contract": fp.to_string(), "minor": 0,
                                "standby": standby, "token": !tokenless}],
                "meta": {"zid": format!("{id}0")},
            });
            descriptors.insert(
                ("lab/ledger".parse().unwrap(), id.parse().unwrap()),
                DescriptorRead::Served(Box::new(serde_json::from_value(d).unwrap())),
            );
        }
        let mut o = Observed::from_keys("zk2/lab/ledger/@zk/**", &keys, true);
        o.descriptors = Some(descriptors);
        o
    }

    fn probe(
        resource: &str,
        operation: bool,
        repliers: &[&str],
    ) -> crate::bus::conform::ExposureProbe {
        crate::bus::conform::ExposureProbe {
            resource: resource.into(),
            operation,
            selector: format!("zk2/lab/ledger/ledger.v1/{resource}"),
            repliers: repliers.iter().map(|r| (*r).to_owned()).collect(),
            unattributed: 0,
            incomplete: None,
        }
    }

    /// The incumbent A and the standby B, both reads alike, A answering the
    /// probes of `ledger.v1`'s state and its one operation.
    fn ledger_obs(
        rev: Arc<Revision>,
        a: (bool, bool, bool),
        b: (bool, bool, bool),
        probes: Vec<crate::bus::conform::ExposureProbe>,
    ) -> ConformObservation {
        let mut o = conforming();
        o.address = "lab/ledger".parse().unwrap();
        o.iface = "ledger.v1".parse().unwrap();
        o.presence = Ok(ledger_presence(&rev, a, b));
        o.served = Some(Ok(ContractState::Held(Arc::clone(&rev))));
        o.revision = Some(Arc::clone(&rev));
        o.heard.clear();
        o.gets.clear();
        o.calls.clear();
        o.redundancy = Some(crate::bus::conform::StandbyConform {
            probes: probes.into_iter().map(Ok).collect(),
            not_probed: vec![],
            second: Ok(ledger_presence(&rev, a, b)),
        });
        o
    }

    const SERVING: (bool, bool, bool) = (true, false, false);
    const STANDBY: (bool, bool, bool) = (false, true, false);

    #[test]
    fn a_standby_answering_a_probe_or_holding_its_token_is_the_violation() {
        let rev = ledger(true);
        let a0 = format!("{A}0");
        let b0 = format!("{B}0");
        let probes = |b_answers: bool| {
            let mut op = vec![a0.as_str()];
            if b_answers {
                op.push(b0.as_str());
            }
            vec![
                probe("state/balance", false, &[a0.as_str()]),
                probe("@op/append", true, &op),
            ]
        };
        // §2.4: marked, no token in both reads, silent to every probe.
        let r = judge(&ledger_obs(
            Arc::clone(&rev),
            SERVING,
            STANDBY,
            probes(false),
        ));
        let c = case(&r, CaseId::RedundancyStandby, "service");
        let Judgement::NotEstablished { reason } = &c.verdict else {
            panic!("{c:#?}");
        };
        assert!(reason.contains("1 standby(s)"), "{reason}");
        assert!(reason.contains("@op/append"), "{reason}");
        // Its session answered the operation's probe: it holds a queryable.
        let r = judge(&ledger_obs(
            Arc::clone(&rev),
            SERVING,
            STANDBY,
            probes(true),
        ));
        let c = case(&r, CaseId::RedundancyStandby, "service");
        assert_eq!(c.verdict, Judgement::Established, "{c:#?}");
        assert!(
            c.detail
                .as_deref()
                .unwrap()
                .contains("answered the probe of @op/append")
        );
        // It holds the interface's token while marked, in both reads.
        let r = judge(&ledger_obs(
            Arc::clone(&rev),
            (false, false, false),
            (true, true, false),
            probes(false),
        ));
        let c = case(&r, CaseId::RedundancyStandby, "service");
        assert_eq!(c.verdict, Judgement::Established, "{c:#?}");
        assert!(c.detail.as_deref().unwrap().contains("marked_holding"));
        // Only a state resource probed: a state queryable holding nothing
        // answers nothing, so silence is no proof.
        let r = judge(&ledger_obs(
            Arc::clone(&rev),
            SERVING,
            STANDBY,
            vec![probe("state/balance", false, &[a0.as_str()])],
        ));
        let c = case(&r, CaseId::RedundancyStandby, "service");
        assert!(
            matches!(&c.verdict, Judgement::Unobservable { reason } if reason.contains("no proof")),
            "{c:#?}"
        );
        // Marked in the second read only: a step-down's or a start's shape.
        let mut o = ledger_obs(Arc::clone(&rev), SERVING, STANDBY, probes(false));
        o.presence = Ok(ledger_presence(&rev, SERVING, (false, false, false)));
        let c = case(&judge(&o), CaseId::RedundancyStandby, "service").clone();
        assert!(
            matches!(c.verdict, Judgement::Unobservable { .. }),
            "{c:#?}"
        );
        // No instance marked: not asked.
        let mut o = ledger_obs(Arc::clone(&rev), SERVING, STANDBY, probes(false));
        o.redundancy = None;
        let c = case(&judge(&o), CaseId::RedundancyStandby, "service").clone();
        assert_eq!(c.verdict, Judgement::NotAsked, "{c:#?}");
        // Not governed: not asked either.
        let plain = ledger(false);
        let c = case(
            &judge(&ledger_obs(plain, SERVING, STANDBY, probes(true))),
            CaseId::RedundancyStandby,
            "service",
        )
        .clone();
        assert_eq!(c.verdict, Judgement::NotAsked, "{c:#?}");
    }

    /// `ledger-run.v1` (`redundancy.v2`), as `zenkey`'s scenarios hold it,
    /// its text changed by `edit`.
    fn ledger_run(edit: impl Fn(String) -> String) -> Arc<Revision> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../zenkey/tests/contracts/ledger-run.v1.toml");
        let text = edit(std::fs::read_to_string(&path).unwrap());
        let l = zenkey_model::contract::load_str(&text, path.parent().unwrap(), None);
        Arc::new(Revision::from_contract(
            l.contract.unwrap_or_else(|| panic!("{}", l.report)),
            crate::report::ContractSource::Bus,
        ))
    }

    /// `redundancy.v2` §2.2, §2.4 (#987's N3): a revision of that major is
    /// read by its own declaration, `explicit_stream` among its reasons,
    /// and its standby by the rules both majors share.
    #[test]
    fn a_redundancy_v2_revision_is_read_by_its_own_major() {
        let rev = ledger_run(|t| t);
        let r = judge(&ledger_obs(
            Arc::clone(&rev),
            SERVING,
            STANDBY,
            vec![probe("@op/append", true, &[&format!("{A}0")])],
        ));
        let c = case(&r, CaseId::RedundancyDeclaration, "ledger.v1");
        assert!(
            matches!(&c.verdict, Judgement::NotEstablished { reason }
                if reason.contains("governed by redundancy.v2, election claim")),
            "{c:#?}"
        );
        let c = case(&r, CaseId::RedundancyStandby, "service");
        assert!(
            matches!(&c.verdict, Judgement::NotEstablished { reason } if reason.contains("1 standby(s)")),
            "{c:#?}"
        );
        // An explicit stream in a governed contract of this major: invalid.
        let explicit = ledger_run(|t| {
            t.replace(
                "[resources.entries]\nkind = \"stream\"\n",
                "[resources.entries]\nkind = \"stream\"\nexplicit = true\n",
            )
        });
        let r = judge(&ledger_obs(explicit, SERVING, STANDBY, vec![]));
        let c = case(&r, CaseId::RedundancyDeclaration, "ledger.v1");
        assert_eq!(c.verdict, Judgement::Established, "{c:#?}");
        let detail = c.detail.as_deref().unwrap();
        assert!(
            detail.contains("(explicit_stream)") && detail.contains("redundancy.v2 §2.2"),
            "{detail}"
        );
        assert_eq!(
            case(&r, CaseId::RedundancyStandby, "service").verdict,
            Judgement::NotAsked
        );
    }

    #[test]
    fn a_running_instance_of_an_invalid_or_tokenless_declaration_is_the_violation() {
        let rev = ledger(true);
        let c = case(
            &judge(&ledger_obs(Arc::clone(&rev), SERVING, STANDBY, vec![])),
            CaseId::RedundancyDeclaration,
            "ledger.v1",
        )
        .clone();
        assert!(
            matches!(&c.verdict, Judgement::NotEstablished { reason } if reason.contains("election claim")),
            "{c:#?}"
        );
        // §2.14: a governed interface in a tokenless set.
        let c = case(
            &judge(&ledger_obs(
                Arc::clone(&rev),
                SERVING,
                (false, true, true),
                vec![],
            )),
            CaseId::RedundancyDeclaration,
            "ledger.v1",
        )
        .clone();
        assert_eq!(c.verdict, Judgement::Established, "{c:#?}");
        assert!(c.detail.as_deref().unwrap().contains("governed_tokenless"));
        // §2.2: an election that is not a value of the vocabulary.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../zenkey/tests/contracts/ledger.v1.toml");
        let text = std::fs::read_to_string(&path).unwrap().replace(
            "\"redundancy.election\" = \"claim\"",
            "\"redundancy.election\" = \"vote\"",
        );
        let l = zenkey_model::contract::load_str(&text, path.parent().unwrap(), None);
        let vote = Arc::new(Revision::from_contract(
            l.contract.unwrap_or_else(|| panic!("{}", l.report)),
            crate::report::ContractSource::Bus,
        ));
        let r = judge(&ledger_obs(vote, SERVING, STANDBY, vec![]));
        let c = case(&r, CaseId::RedundancyDeclaration, "ledger.v1");
        assert_eq!(c.verdict, Judgement::Established, "{c:#?}");
        assert!(c.detail.as_deref().unwrap().contains("(value)"));
        assert_eq!(
            case(&r, CaseId::RedundancyStandby, "service").verdict,
            Judgement::NotAsked
        );
        // Not this profile's.
        let c = case(
            &judge(&ledger_obs(ledger(false), SERVING, STANDBY, vec![])),
            CaseId::RedundancyDeclaration,
            "ledger.v1",
        )
        .clone();
        assert_eq!(c.verdict, Judgement::NotAsked, "{c:#?}");
    }
}
