//! `config.v2`'s caller and reader (#1270): the five operations and the
//! record of an owner whose contract is in hand
//! (`spec/profiles/config/v2.md` §2.3, §2.5, §2.9, §2.10).
//!
//! Each request is written, and each answer read, by the contract's own
//! layouts, so a caller holds [`Set`], [`Control`] and [`State`] and no
//! packed record.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use zenkey_model::config::v2::{self as model, Control, Interface, Set, State};
use zenkey_model::contract::Contract;
use zenkey_model::envelope::Detail;
use zenkey_model::freshness::{Horizon, Judged};
use zenkey_model::grammar::{Addr, GRAMMAR, KindToken};
use zenkey_model::link::FarSide;
use zenkey_model::packed::Layout;
use zenkey_model::template::Bindings;
use zenkey_model::wire::Stamp;

use crate::call::Refusal;
use crate::client::Answer;
use crate::consumer::{Consumer, Presence};
use crate::error::{Error, Result};
use crate::reader::{Kept, judge, trust};
use crate::state::Current;

/// A config contract, as a reader or a caller holds it (§2.2): what its
/// records are read by and its requests are written by.
#[derive(Debug, Clone)]
pub struct Revision {
    pub contract: Arc<Contract>,
    pub interface: Arc<Interface>,
    /// How old its record may be: its `freshness.ttl_s`, `config.v1`'s
    /// where it declares none (§2.3).
    pub ttl: Duration,
}

impl Revision {
    /// `contract` read as a config contract.
    ///
    /// # Errors
    /// Why it is none: "a reader MUST NOT read a record by a contract that
    /// has" a finding of the `config.v2` lint (§2.2).
    pub fn of(contract: Arc<Contract>) -> std::result::Result<Revision, String> {
        let findings = model::lint_contract(&contract);
        if !findings.is_empty() {
            let named: Vec<String> = findings
                .iter()
                .map(|f| format!("{} at {}", f.reason.token(), f.at))
                .collect();
            return Err(format!(
                "config.v2 lint finds {}: its records are unobservable (config.v2 §2.2)",
                named.join(", ")
            ));
        }
        let interface = Interface::of(&contract).map_err(|e| format!("{e} (config.v2 §2.2)"))?;
        let ttl = contract
            .resource(KindToken::State, model::CONFIG)
            .and_then(|r| r.annotations.get("freshness.ttl_s"))
            .and_then(serde_json::Value::as_u64)
            .map_or(zenkey_model::config::TTL, Duration::from_secs);
        Ok(Revision {
            contract,
            interface: Arc::new(interface),
            ttl,
        })
    }

    /// The record's horizon.
    #[must_use]
    pub fn horizon(&self) -> Horizon {
        Horizon::Within(self.ttl)
    }

    /// `zk2/<addr>/<iface>/state/config`, the record's key.
    #[must_use]
    pub fn record_key(&self, addr: &Addr) -> String {
        format!(
            "{GRAMMAR}/{addr}/{}/state/{}",
            self.contract.iface,
            model::CONFIG
        )
    }

    /// A record's bytes read under `tag` (core §7.6, §2.3), its times
    /// counted from `epoch`.
    ///
    /// # Errors
    /// The refusal, its token named.
    pub fn read(&self, tag: u8, bytes: &[u8], epoch: i64) -> std::result::Result<State, String> {
        self.interface.read_record(tag, bytes, epoch).map_err(|r| {
            format!(
                "not {}'s Record (config.v2 §2.3): {}",
                self.contract.iface,
                r.token()
            )
        })
    }

    /// What an owner's `app` refusal says (§2.5, §2.9): its detail read by
    /// the contract's `Error`. `None` for a refusal with no detail, one of
    /// core §5.2's own codes.
    #[must_use]
    pub fn error(&self, refused: &Refusal) -> Option<AppError> {
        Some(match (refused.detail.as_ref()?, refused.form) {
            (Detail::Bytes(b), Some(form)) => {
                match self.interface.derived.error().read(form.tag.get(), b, None) {
                    Ok(f) => match &f["code"] {
                        serde_json::Value::String(code) => AppError::Code(code.clone()),
                        serde_json::Value::Null => AppError::Later,
                        other => AppError::Unread(format!(
                            "an Error whose code is no name: {other} (config.v2 §4)"
                        )),
                    },
                    Err(r) => AppError::Unread(format!(
                        "not {}'s Error (config.v2 §3): {}",
                        self.contract.iface,
                        r.token()
                    )),
                }
            }
            _ => AppError::Unread(
                "a detail not in the error form's own bytes (core §5.2)".to_owned(),
            ),
        })
    }
}

/// An owner's `app` refusal, read (§2.9, §4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    /// The code's name, `device_refused` say.
    Code(String),
    /// A code a later revision names: the escape.
    Later,
    /// A detail that does not read, and why. The call is refused all the
    /// same.
    Unread(String),
}

/// An operation's answer (§2.9): the record, as it stands after the act or,
/// for a dry run, as it would.
#[derive(Debug, Clone, PartialEq)]
pub struct Answered {
    /// The record, or why the answer does not read. The owner carried the
    /// call out either way.
    pub state: std::result::Result<State, String>,
    /// The as-of mark: where the answer stands among the record's puts.
    pub mark: Option<Stamp>,
    /// The answer's payload, in bytes.
    pub size: usize,
}

/// One call's outcome: the record, a refusal ([`Revision::error`] reads an
/// `app` one), or silence.
pub type Outcome = crate::call::Outcome<Answered>;

/// One read of an owner's record.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordRead {
    /// The record, or why it does not read; `None` where the owner did not
    /// answer, which says nothing of it (core O5).
    pub state: Option<std::result::Result<State, String>>,
    /// The stamp of the put it was.
    pub stamp: Option<Stamp>,
    /// How fresh it is at the contract's horizon (§2.3).
    pub freshness: Judged,
    /// The read ran to its final reply.
    pub complete: bool,
}

/// Calls `config.v2` owners that implement one contract, and reads their
/// records.
///
/// ```no_run
/// # use std::sync::Arc;
/// # async fn f(session: &zenoh::Session, contract: Arc<zenkey::model::contract::Contract>)
/// # -> zenkey::Result<()> {
/// use zenkey::call::Outcome;
/// use zenkey::config_v2::{Client, Control, Set, Value};
///
/// let modem = "lab/modem".parse().expect("an address");
/// let client = Client::new(session, contract, &["lab/modem"])?;
/// let set = Set {
///     values: [("power_dbm".to_owned(), Value::Integer(17))].into(),
///     confirm_s: Some(60),
///     ..Set::default()
/// };
/// if let Outcome::Value(a) = client.set(&modem, "radio", &set).await?
///     && let Ok(state) = a.state
///     && let Some(pending) = state.pending
/// {
///     // Checked that the link still works: keep it, or it is undone.
///     let keep = Control { token: pending.token, confirm_s: None };
///     client.confirm(&modem, &keep).await?;
/// }
/// # Ok(()) }
/// ```
#[derive(Clone)]
pub struct Client {
    calls: crate::Client,
    revision: Revision,
    far: Option<FarSide>,
    synced: bool,
}

impl Client {
    /// A client of `providers`, each `<system>/<service>`, on `contract`,
    /// the config contract they implement.
    ///
    /// # Errors
    /// A provider that is no address, or a contract that is no config
    /// contract ([`Revision::of`]).
    pub fn new(
        session: &zenoh::Session,
        contract: Arc<Contract>,
        providers: &[&str],
    ) -> Result<Client> {
        Client::over(crate::Client::new(session, contract, providers)?)
    }

    /// Over `calls`, a role's client or one given its own settings: its
    /// timeout, deadline, metadata, catalogs and deployment epoch are what
    /// every call here is made with.
    ///
    /// # Errors
    /// A contract that is no config contract ([`Revision::of`]).
    pub fn over(calls: crate::Client) -> Result<Client> {
        let contract = calls.shared_contract();
        let revision = Revision::of(Arc::clone(&contract))
            .map_err(|why| Error::Contract(format!("{}: {why}", contract.iface)))?;
        Ok(Client {
            calls,
            revision,
            far: None,
            synced: false,
        })
    }

    /// Calls and reads across a constrained face (core §8.1): each waits at
    /// least the face's reply timeout, [`crate::Client::across`]'s way, no
    /// presence is read to say why a call was silent, since none crosses
    /// (R7), and the clocks are trusted where the face states
    /// `clocks_agree`.
    #[must_use]
    pub fn across(mut self, far: &FarSide) -> Client {
        self.calls = self.calls.across(far).with_presence(Presence::Unavailable);
        self.far = Some(far.clone());
        self
    }

    /// The deployment's word that the owners' clocks and this host's agree
    /// (`freshness.v2` §2.6): without it a record's age cannot be said, and
    /// [`RecordRead::freshness`] is unobservable.
    #[must_use]
    pub fn with_clocks_synced(mut self) -> Client {
        self.synced = true;
        self
    }

    /// The contract, as this client reads and writes by it.
    #[must_use]
    pub fn revision(&self) -> &Revision {
        &self.revision
    }

    /// The untyped client under this one.
    #[must_use]
    pub fn inner(&self) -> &crate::Client {
        &self.calls
    }

    /// `set/<group>` (§2.5): changes some parameters of a group. A reach
    /// group's change is undone at its deadline unless confirmed.
    ///
    /// # Errors
    /// A group with no `set`, or a request its layout does not hold, a value
    /// out of its parameter's range among them: nothing is sent.
    pub async fn set(&self, addr: &Addr, group: &str, request: &Set) -> Result<Outcome> {
        let (_, layout) = self.revision.interface.derived.set(group).ok_or_else(|| {
            Error::Contract(format!("group {group:?} has no set (config.v2 §2.4)"))
        })?;
        let record = write(layout, &request.to_json(), &format!("{group}'s Set<T>"))?;
        self.call(addr, &super::set(group), record).await
    }

    /// `confirm` (§2.10): keeps the pending change `request` names by its
    /// token, before its deadline undoes it.
    ///
    /// # Errors
    /// A request the layout does not hold: nothing is sent.
    pub async fn confirm(&self, addr: &Addr, request: &Control) -> Result<Outcome> {
        self.control(addr, super::CONFIRM, request).await
    }

    /// `cancel` (§2.10): undoes the pending change now.
    ///
    /// # Errors
    /// As [`Client::confirm`]'s.
    pub async fn cancel(&self, addr: &Addr, request: &Control) -> Result<Outcome> {
        self.control(addr, super::CANCEL, request).await
    }

    /// `extend` (§2.10): moves the pending change's deadline,
    /// [`Control::confirm_s`] from now.
    ///
    /// # Errors
    /// As [`Client::confirm`]'s.
    pub async fn extend(&self, addr: &Addr, request: &Control) -> Result<Outcome> {
        self.control(addr, super::EXTEND, request).await
    }

    /// `persist` (§2.13): writes the last change to the owner's persisted
    /// layer, which its next instance starts from.
    ///
    /// # Errors
    /// As [`Client::confirm`]'s.
    pub async fn persist(&self, addr: &Addr, request: &Control) -> Result<Outcome> {
        self.control(addr, super::PERSIST, request).await
    }

    /// The control operation `resource`, one of [`super::CONFIRM`],
    /// [`super::CANCEL`], [`super::EXTEND`] and [`super::PERSIST`].
    ///
    /// # Errors
    /// As [`Client::confirm`]'s.
    pub async fn control(&self, addr: &Addr, resource: &str, request: &Control) -> Result<Outcome> {
        let layout = self.revision.interface.derived.control();
        let record = write(layout, &request.to_json(), "a Control")?;
        self.call(addr, resource, record).await
    }

    async fn call(&self, addr: &Addr, resource: &str, record: Vec<u8>) -> Result<Outcome> {
        let answer = self
            .calls
            .call(addr, resource, &Bindings::new(), record)
            .await?;
        answer.try_map(|a| Ok(self.answered(&a)))
    }

    fn answered(&self, a: &Answer) -> Answered {
        let state = match (a.tag(), a.record()) {
            (Some(tag), Ok(bytes)) => {
                self.revision
                    .read(tag.get(), &bytes, self.calls.deployment_epoch())
            }
            _ => Err(
                "not core §7.5's value form: config.v2 answers every call with its record in it \
                 (config.v2 §2.9)"
                    .to_owned(),
            ),
        };
        Answered {
            state,
            mark: a.mark(),
            size: a.payload().len(),
        }
    }

    /// The owner's record now (§2.3; core §4.2, S4), waiting `timeout`, at
    /// least the face's reply timeout across one.
    ///
    /// # Errors
    /// A provider this client does not name, or a GET that could not be
    /// made.
    pub async fn record(&self, addr: &Addr, timeout: Duration) -> Result<RecordRead> {
        self.calls.names(addr)?;
        let mut reads = Consumer::for_tool(
            self.calls.session(),
            Arc::clone(&self.revision.contract),
            &[&addr.to_string()],
            &BTreeMap::new(),
        )?
        .with_deployment_epoch(self.calls.deployment_epoch())
        .with_catalogs(self.calls.catalogs().iter().cloned());
        let mut wait = timeout;
        if let Some(far) = &self.far {
            wait = far.at_least(timeout);
            reads = reads.across(far).with_presence(Presence::Unavailable);
        }
        let a = reads.get_answer(super::RECORD, None, wait).await?;
        let key = self.revision.record_key(addr);
        let (mut state, mut kept) = (None, Kept::Nothing);
        for c in a.current.iter().filter(|c| c.key() == key) {
            match c {
                Current::Value { sample, .. } => {
                    kept = Kept::Live(a.confirmations.get(&key).and_then(|c| c.at()));
                    state = Some(match a.tags.get(&key) {
                        Some(tag) => self.revision.read(
                            tag.get(),
                            &sample.payload().to_bytes(),
                            self.calls.deployment_epoch(),
                        ),
                        None => Err("not in a zk2c envelope: a record is (core §7.5)".to_owned()),
                    });
                }
                Current::Deleted { .. } => kept = Kept::Tombstone,
            }
        }
        if let Some(why) = a.undecodable.get(&key) {
            state = Some(Err(why.to_string()));
        }
        Ok(RecordRead {
            state,
            stamp: a.inband.get(&key).copied(),
            freshness: judge(
                &self.revision.horizon(),
                a.complete && !a.snapshots.is_empty(),
                kept,
                self.calls.deployment_epoch(),
                trust(self.synced, self.far.as_ref()),
                SystemTime::now(),
            ),
            complete: a.complete,
        })
    }
}

/// `fields` written by `layout`, or why nothing is sent.
fn write(layout: &Layout, fields: &serde_json::Value, what: &str) -> Result<Vec<u8>> {
    layout.write(fields, None).map(|r| r.bytes).map_err(|r| {
        Error::Contract(format!(
            "refused here, nothing sent — the request is not {what}: {} (core §7.6)",
            r.token()
        ))
    })
}
