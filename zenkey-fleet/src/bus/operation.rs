//! Calling a zk2 operation (spec §5.1) through the runtime: its `Client` at
//! one address, its `Fleet` over a selection.
//!
//! The runtime holds the discipline — `BestMatching` and `None` for a
//! concrete call (O1), `All` and `None` for a fan-out (O2), a retry only of
//! an idempotent operation and only after silence (O4), every reply
//! attributed by its key (O3, O6). This module plans nothing (that is
//! [`crate::model::target`], before anything is sent) and judges nothing:
//! it turns what came back into an [`OperationReport`], rendering every
//! payload through the revision in hand ([`crate::model::render`]).
//!
//! **The forms** (#985's C4b to C4d): the runtime reads each reply by its
//! `Encoding`, a value form's record and an error form's fields under
//! `zenoh/bytes` alone (core §5.1, §5.2). A value under any other
//! `Encoding` is malformed, an answer rendered undecodable, and an error
//! the transport's. The report carries a form's as-of mark beside its
//! value or error (observer §7.3, "A call's forms first"), and a transport
//! error with its `Encoding` and bytes.
//!
//! **Silence is attributed through presence** (O5). For one address the
//! runtime reads it ([`zenkey::Client::attribute`]); for a fan-out or a
//! many-reply call it reads the selection's interface tokens too —
//! [`zenkey::Fleet::presence`] and [`zenkey::Client::presence`] (#671), whose
//! `complete` says whether every read behind it finished — and this module
//! lists who holds a token and sent no value: each refused or was silent,
//! which no caller can tell apart, because a `reply_err` carries no key
//! (§5.1, "Attribution").

use std::collections::BTreeSet;
use std::time::Duration;

use zenkey_model::contract::{Replies as RepliesKind, Resource};
use zenoh::Session;

use crate::model::catalog::Revision;
use crate::model::deployment::Epoch;
use crate::model::render::{Member, render_detail, render_with_in};
use crate::model::target::{CallPlan, request_epoch_assumed};
use crate::report::{
    CallMode, EnvelopeView, OperationAnswer, OperationReport, PayloadRendering,
    PresenceAttribution, ReplierView, RepliesView, SelectionPresence, SilenceView,
};
use crate::{Error, Result};

/// One call, planned and encoded.
pub struct OperationCall<'a> {
    pub revision: &'a Revision,
    pub plan: &'a CallPlan,
    /// The request, encoded as the operation's `request` type
    /// ([`crate::model::target::encode_request_in`], under `epoch`).
    pub request: Vec<u8>,
    /// The deployment epoch the request's packed `time` fields were written
    /// under, and every reply's are read under (core §7.6, §8.6): a
    /// `--catalog`'s, else [`Epoch::Assumed`], which the report says.
    pub epoch: Epoch,
    /// How long to wait for replies.
    pub timeout: Duration,
    /// Retries after silence: honoured for an idempotent operation alone
    /// (O4), and never for a fan-out.
    pub retries: u32,
    /// The caller's own deadline (core §5.1, O8): the call is void this
    /// long after it is made, and an owner that receives it later refuses
    /// it `expired`. `None` states none, beyond what the operation's
    /// `expires_ms` has every call state. It travels in the attachment's
    /// JSON form, counted from the Unix epoch: this client is given no
    /// catalog.
    pub expiry: Option<Duration>,
}

/// A runtime error, in the crate's terms: a contract the call breaks is
/// the caller's input; anything else is the bus.
fn runtime(op: &'static str, target: &str, e: zenkey::Error) -> Error {
    match e {
        zenkey::Error::Contract(_) | zenkey::Error::NoResource { .. } | zenkey::Error::Key(_) => {
            Error::unaskable(target, e.to_string())
        }
        other => Error::bus(op, target, other),
    }
}

/// Makes the call: through a `Client` when the plan names one concrete key,
/// through a `Fleet` when it fans out. Nothing here refuses a fan-out: the
/// plan already did (O2), and the runtime refuses it again.
pub async fn call(session: &Session, c: OperationCall<'_>) -> Result<OperationReport> {
    let OperationCall {
        revision,
        plan,
        request,
        epoch,
        timeout,
        retries,
        expiry,
    } = c;
    let contract = revision.shared_contract();
    let address = plan.target.address.as_str();
    let name = plan.name.as_str();
    let (mode, selectors, answer) = match &plan.target.concrete {
        Some(addr) if !plan.is_fanout() => {
            let client = zenkey::Client::new(session, contract, &[address])
                .map_err(|e| runtime("call", address, e))?
                .with_timeout(timeout)
                .with_retries(retries);
            let client = match expiry {
                Some(e) => client.with_expiry(e),
                None => client,
            };
            let key = client
                .key(addr, name, &plan.values)
                .map_err(|e| runtime("call", address, e))?
                .as_str()
                .to_owned();
            let answer = if plan.operation.replies == RepliesKind::Many {
                let replies = client
                    .call_many(addr, name, &plan.values, request)
                    .await
                    .map_err(|e| runtime("call", &key, e))?;
                let presence =
                    selection_presence(address, revision, &replies, client.presence(timeout).await);
                OperationAnswer::Replies {
                    replies: replies_view(revision, &plan.resource, replies, presence, epoch),
                }
            } else {
                let outcome = client
                    .call(addr, name, &plan.values, request)
                    .await
                    .map_err(|e| runtime("call", &key, e))?;
                one_reply(revision, &plan.resource, outcome, epoch)
            };
            (CallMode::Concrete, vec![key], answer)
        }
        _ => {
            let fleet = zenkey::Fleet::new(session, contract, &[address])
                .map_err(|e| runtime("call", address, e))?
                .with_timeout(timeout);
            let fleet = match expiry {
                Some(e) => fleet.with_expiry(e),
                None => fleet,
            };
            let selectors = fleet
                .selectors(name, &plan.values)
                .map_err(|e| runtime("call", address, e))?
                .iter()
                .map(|k| k.as_str().to_owned())
                .collect();
            let replies = fleet
                .call(name, &plan.values, request)
                .await
                .map_err(|e| runtime("call", address, e))?;
            let presence =
                selection_presence(address, revision, &replies, fleet.presence(timeout).await);
            (
                CallMode::Fanout,
                selectors,
                OperationAnswer::Replies {
                    replies: replies_view(revision, &plan.resource, replies, presence, epoch),
                },
            )
        }
    };
    Ok(OperationReport {
        address: address.to_owned(),
        iface: revision.iface().to_string(),
        fingerprint: revision.fingerprint().to_string(),
        operation: name.to_owned(),
        values: plan.values.clone(),
        selectors,
        mode,
        timeout_s: timeout.as_secs_f64(),
        request_epoch_assumed: request_epoch_assumed(revision, plan, epoch),
        answer,
    })
}

/// A one-reply call's outcome (O5): three cases, kept apart.
fn one_reply(
    revision: &Revision,
    r: &Resource,
    outcome: zenkey::Outcome,
    epoch: Epoch,
) -> OperationAnswer {
    match outcome {
        zenkey::call::Outcome::Value(a) => OperationAnswer::Value {
            reply: reply(revision, &a, Member::Response, epoch),
            mark: a.mark().map(Into::into),
        },
        zenkey::call::Outcome::Refused(refusal) => OperationAnswer::Refused {
            envelope: envelope_view(revision, r, &refusal, epoch),
        },
        zenkey::call::Outcome::NoAnswer(s) => OperationAnswer::Silent {
            silence: SilenceView {
                attempts: s.attempts,
                transport: s.transport.as_ref().map(ToString::to_string),
                presence: attribution(s.presence),
            },
        },
    }
}

/// The runtime's attribution, as the report spells it.
pub fn attribution(a: zenkey::call::Attribution) -> PresenceAttribution {
    use zenkey::call::Attribution as A;
    match a {
        A::Present => PresenceAttribution::Present,
        A::InstanceOnly => PresenceAttribution::InstanceOnly,
        A::Absent => PresenceAttribution::NoTokenVisible,
        A::Unknown => PresenceAttribution::Unknown,
        A::Unobservable => PresenceAttribution::Unobservable,
    }
}

/// One reply, rendered through the contract's `member` type: a value
/// form's record, on the operation's own `encoding` (observer §7.3), a
/// packed one's `time` fields under `epoch`.
fn reply(
    revision: &Revision,
    a: &zenkey::client::Answer,
    member: Member,
    epoch: Epoch,
) -> PayloadRendering {
    let encoding = a.sample.encoding().to_string();
    render_with_in(
        revision,
        a.key(),
        member,
        Some(&encoding),
        &a.payload().to_bytes(),
        epoch,
    )
}

/// An owner's error in its error form: its fields, its detail rendered
/// through the operation's `error` type by CH's tag, and the form's as-of
/// mark.
fn envelope_view(
    revision: &Revision,
    r: &Resource,
    refusal: &zenkey::call::Refusal,
    epoch: Epoch,
) -> EnvelopeView {
    let tag = refusal.form.map(|m| m.tag);
    EnvelopeView {
        code: refusal.code.clone(),
        message: refusal.message.clone(),
        cause: refusal.cause.clone(),
        detail: refusal
            .detail
            .as_ref()
            .map(|d| render_detail(revision, r, d, tag, epoch)),
        mark: refusal.mark().map(Into::into),
    }
}

/// Every reply of a many-reply call or a fan-out, rendered and attributed
/// (O3, O6).
fn replies_view(
    revision: &Revision,
    r: &Resource,
    replies: zenkey::client::Replies,
    presence: SelectionPresence,
    epoch: Epoch,
) -> RepliesView {
    let declared = replies.summary_declared;
    RepliesView {
        summary_declared: declared,
        repliers: replies
            .repliers
            .iter()
            .map(|p| ReplierView {
                address: p.addr.to_string(),
                key: p.key.clone(),
                values: p.params.clone(),
                replies: p
                    .values
                    .iter()
                    .map(|a| reply(revision, a, Member::Response, epoch))
                    .collect(),
                summaries: p
                    .summaries
                    .iter()
                    .map(|a| reply(revision, a, Member::Summary, epoch))
                    .collect(),
                marks: marks(p),
                possibly_partial: declared.then(|| p.summary().is_none()),
            })
            .collect(),
        refusals: replies
            .refusals
            .iter()
            .map(|e| envelope_view(revision, r, e, epoch))
            .collect(),
        transport: replies.transport.iter().map(ToString::to_string).collect(),
        discarded: replies.discarded,
        presence,
    }
}

/// Each value's as-of mark, then each summary's, in their order (core
/// §5.1): none at all when no reply came in the value form.
fn marks(p: &zenkey::client::Replier) -> Vec<Option<crate::report::InbandStamp>> {
    let marks: Vec<_> = p
        .values
        .iter()
        .chain(&p.summaries)
        .map(|a| a.mark().map(Into::into))
        .collect();
    if marks.iter().all(Option::is_none) {
        Vec::new()
    } else {
        marks
    }
}

/// Who in the selection serves the interface and sent no value (§5.1,
/// "Attribution"), from the runtime's own presence read of the selection
/// (#671): its providers, a tokenless one's by instance token and
/// descriptor (#1015), and whether every read behind them completed. A
/// read that fails is said, never read as nobody.
fn selection_presence(
    address: &str,
    revision: &Revision,
    replies: &zenkey::client::Replies,
    present: zenkey::Result<zenkey::client::Present>,
) -> SelectionPresence {
    let (system, service) = address.split_once('/').unwrap_or((address, "*"));
    let selector = format!("zk2/{system}/{service}/@zk/alive/{}/**", revision.iface());
    let heard: BTreeSet<String> = replies
        .repliers
        .iter()
        .map(|p| p.addr.to_string())
        .collect();
    match present {
        Ok(p) => {
            let holders: BTreeSet<String> = p.providers.iter().map(ToString::to_string).collect();
            SelectionPresence {
                selector,
                complete: p.complete,
                unheard: holders.difference(&heard).cloned().collect(),
                error: None,
            }
        }
        Err(e) => SelectionPresence {
            selector,
            complete: false,
            unheard: Vec::new(),
            error: Some(e.to_string()),
        },
    }
}
