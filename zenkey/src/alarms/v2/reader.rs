//! `alarms.v2`'s reader (#1270): which alarms of one owner, or of several,
//! fire now, each in words (`spec/profiles/alarms/v2.md` §2.4, §2.14,
//! §2.15).
//!
//! One reading is a presence read, one collection read a provider and the
//! tables the owners name ([`crate::reader`]), then the model's judges.
//! Nothing is kept between two readings but the bundles retrieved. A
//! reader that wants each change as it comes subscribes
//! ([`crate::consumer::Consumer::subscribe`]) and reads again after a loss.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, SystemTime};

use zenkey_model::alarms::v2 as model;
use zenkey_model::alarms::{self as common, Judged, Listing, Presence, SetJudged, SetVerdict};
use zenkey_model::catalog::Catalog;
use zenkey_model::contract::Contract;
use zenkey_model::freshness::{self, Horizon};
use zenkey_model::grammar::{Addr, KindToken};
use zenkey_model::heartbeat::Layout;
use zenkey_model::link::FarSide;
use zenkey_model::packed::Decimal;

use crate::error::Result;
use crate::reader::{Answered, Kept, Named, Scope, Seen};

/// An `alarms.v2` revision, as a reader reads an owner by it (§2.7, text
/// 0.2): the layout its heartbeat is read with (core §7.5), and the horizon
/// its alarms age at. The standard revision's is 900 s; a copy with another
/// horizon is read at its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    pub layout: Arc<Layout>,
    pub horizon: Horizon,
}

impl Revision {
    /// The revision `c` is.
    #[must_use]
    pub fn of(c: &Contract) -> Revision {
        Revision {
            layout: Arc::new(Layout::of(c)),
            horizon: c
                .resource(KindToken::State, model::ALARMS)
                .map_or(Horizon::Undeclared, freshness::horizon_of),
        }
    }

    /// The standard revision's, embedded.
    #[must_use]
    pub fn standard() -> &'static Revision {
        static STANDARD: LazyLock<Revision> =
            LazyLock::new(|| Revision::of(super::implementation().contract()));
        &STANDARD
    }

    /// The one of `revisions` whose alarms age soonest: no reading by it
    /// holds an alarm firing that another of them reads stale.
    pub fn soonest(revisions: impl IntoIterator<Item = Revision>) -> Option<Revision> {
        revisions
            .into_iter()
            .min_by_key(|r| r.horizon.ttl().unwrap_or(Duration::MAX))
    }
}

/// What a reader reads one owner's alarms by (§2.7, §4): the table that
/// names them, and the revision they age at.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadBy {
    /// The one table among the contracts the owner names: `None` where none
    /// in hand holds one, or two differ. Its alarms are then shown by their
    /// numbers, or by the words beside their slots.
    pub table: Option<Vec<model::Rule>>,
    /// `None` where a revision the owner names is not in hand: no horizon
    /// is, so its alarms' freshness is unobservable, never the standard's
    /// 900 s (§2.7, "A revision not in hand").
    pub revision: Option<Revision>,
}

impl ReadBy {
    /// From the revisions the owner's descriptors name, each as `held`
    /// holds it. Where they name several of `alarms.v2`, the one whose
    /// alarms age soonest.
    pub fn named<C: AsRef<Contract>>(
        named: &BTreeSet<Named>,
        held: impl Fn(&Named) -> Option<C>,
    ) -> ReadBy {
        let (own, others): (Vec<&Named>, Vec<&Named>) = named
            .iter()
            .partition(|(iface, _)| *iface == Revision::standard().layout.iface);
        let revisions: Option<Vec<Revision>> = own
            .into_iter()
            .map(|n| {
                if n.1 == Revision::standard().layout.fingerprint {
                    Some(Revision::standard().clone())
                } else {
                    held(n).map(|c| Revision::of(c.as_ref()))
                }
            })
            .collect();
        ReadBy {
            table: table_among(others.into_iter().filter_map(held).collect::<Vec<_>>()),
            revision: revisions.and_then(Revision::soonest),
        }
    }

    /// From the deployment's word, for an owner no descriptor of which
    /// reaches the reader (§2.11): the contracts it holds. `revision` is
    /// `None` where none of them is an `alarms.v2` revision; across a face
    /// the owner is then read by the standard one.
    pub fn word<C: AsRef<Contract>>(contracts: impl IntoIterator<Item = C>) -> ReadBy {
        let contracts: Vec<C> = contracts.into_iter().collect();
        ReadBy {
            revision: Revision::soonest(
                contracts
                    .iter()
                    .map(AsRef::as_ref)
                    .filter(|c| c.iface == Revision::standard().layout.iface)
                    .map(Revision::of),
            ),
            table: table_among(contracts),
        }
    }
}

/// The one table among `contracts` (§4).
fn table_among<C: AsRef<Contract>>(contracts: Vec<C>) -> Option<Vec<model::Rule>> {
    let tables: Vec<Option<Vec<model::Rule>>> = contracts
        .iter()
        .map(|c| model::table_of(c.as_ref()))
        .collect();
    model::instance_table(tables.iter().map(Option::as_deref))
        .table()
        .map(<[model::Rule]>::to_vec)
}

/// An alarm in words (§2.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InWords {
    pub alert_key: u64,
    /// The rule's index in the owner's table; `None` for an alarm whose
    /// words are beside its slot.
    pub index: Option<u8>,
    pub rule: String,
    pub labels: BTreeMap<String, String>,
    pub summary: String,
    pub category: Option<String>,
    /// The argument's reading, where the rule declares one and the record
    /// carries a code.
    pub argument: Option<Decimal>,
}

/// What a reader calls an alarm (§2.4). An alarm with no words fires as any
/// other does: it is shown by what is known of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Name {
    Words(InWords),
    /// Its words are beside its slot, and were not read or derive another
    /// alarm's key.
    Key {
        alert_key: u64,
        why: model::NotTaken,
    },
    /// Its owner's table is not in hand, or does not hold its numbers.
    Numbers(model::Unnamed),
}

impl Name {
    /// `record`'s name, by its owner's `table` or its slot's `words`.
    #[must_use]
    pub fn of(
        record: &model::Record,
        table: Option<&[model::Rule]>,
        words: Option<&std::result::Result<model::Words, model::WordsInvalid>>,
    ) -> Name {
        match record.name(table) {
            model::Naming::Named(n) => Name::Words(InWords {
                alert_key: n.alert_key,
                index: Some(n.index),
                rule: n.rule.name.clone(),
                category: n.rule.category.clone(),
                labels: n.labels.into_iter().collect(),
                summary: n.summary,
                argument: n.argument,
            }),
            model::Naming::Unnamed(why) => Name::Numbers(why),
            model::Naming::ByWords { alert_key } => {
                let read: std::result::Result<_, ()> = Ok(*record);
                match (model::words_taken(Some(&read), words), words) {
                    (Ok(_), Some(Ok(w))) => Name::Words(InWords {
                        alert_key,
                        index: None,
                        rule: w.rule.clone(),
                        labels: w.labels.clone(),
                        summary: w.summary.clone(),
                        category: w.category.clone(),
                        argument: None,
                    }),
                    (Err(why), _) => Name::Key { alert_key, why },
                    (Ok(_), _) => Name::Key {
                        alert_key,
                        why: model::NotTaken::NoWords,
                    },
                }
            }
        }
    }

    /// The alarm's alert key, `None` where its table is not in hand.
    #[must_use]
    pub fn alert_key(&self) -> Option<u64> {
        match self {
            Name::Words(w) => Some(w.alert_key),
            Name::Key { alert_key, .. } => Some(*alert_key),
            Name::Numbers(_) => None,
        }
    }
}

/// One alarm its owner's snapshot listed, firing or resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alarm {
    pub slot: u8,
    /// Its record, or why it does not read.
    pub record: std::result::Result<model::Record, model::Undecodable>,
    /// `None` for a record that does not read.
    pub name: Option<Name>,
    /// §5's first question, "is this alarm firing?", with its reason.
    pub firing: Judged,
    /// §5's last, "is it past its horizon, its owner present?".
    pub stale: Judged,
}

impl Alarm {
    /// Whether it fires. `false` covers "cannot be said" too:
    /// [`Alarm::firing`] tells them apart.
    #[must_use]
    pub fn is_firing(&self) -> bool {
        self.firing.answer == common::Answer::Yes
    }
}

/// One owner's alarms, as one reading found them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owner {
    /// Whether they are known whole (§2.15). Only where they are does no
    /// alarm firing mean that nothing fires.
    pub set: SetJudged,
    /// Every alarm its snapshot listed, by slot.
    pub alarms: Vec<Alarm>,
}

impl Owner {
    /// The alarms that fire.
    pub fn firing(&self) -> impl Iterator<Item = &Alarm> {
        self.alarms.iter().filter(|a| a.is_firing())
    }

    /// Whether one fires at `severity` or above (§5's second question): no
    /// only where the alarms are known whole.
    #[must_use]
    pub fn any_firing(&self, severity: common::Severity) -> common::AnyFiring {
        let alarms: Vec<_> = self
            .alarms
            .iter()
            .map(|a| (a.firing, a.record.as_ref().ok().and_then(|r| r.severity)))
            .collect();
        common::any_firing(
            severity,
            &[common::OwnerAlarms {
                set: self.set,
                alarms: &alarms,
            }],
            common::ScopeRead::Whole,
        )
    }
}

/// Reads the alarms of the owners it names.
///
/// ```no_run
/// # async fn f(session: &zenoh::Session) -> zenkey::Result<()> {
/// use zenkey::alarms::v2::{Name, Reader};
///
/// let reader = Reader::new(session, &["lab/modem"])?.with_clocks_synced();
/// for (owner, read) in reader.read().await? {
///     for alarm in read.firing() {
///         if let Some(Name::Words(w)) = &alarm.name {
///             println!("{owner}: {}", w.summary);
///         }
///     }
/// }
/// # Ok(()) }
/// ```
#[derive(Clone)]
pub struct Reader(Scope);

impl Reader {
    /// A reader of `providers`, each `<system>/<service>`, either part `*`
    /// for every one. Each read waits [`crate::client::DEFAULT_TIMEOUT`].
    ///
    /// # Errors
    /// A provider that is no address.
    pub fn new(session: &zenoh::Session, providers: &[&str]) -> Result<Reader> {
        Scope::new(session, providers).map(Reader)
    }

    /// Reads across a constrained face (§2.11; core §8.1, §8.5):
    /// - each read waits at least the face's reply timeout;
    /// - no token and no descriptor is asked for. The deployment's word
    ///   stands for them: the owners named exactly are there, and the
    ///   contracts given ([`Reader::with_contracts`]) name their alarms;
    /// - the clocks are trusted where the face states `clocks_agree`.
    #[must_use]
    pub fn across(mut self, far: &FarSide) -> Reader {
        self.0.across(far);
        self
    }

    /// How long each read waits, raised to the face's across one.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Reader {
        self.0.set_timeout(timeout);
        self
    }

    /// The contracts in hand: a revision an owner names that is none of
    /// them is retrieved (core §8.4).
    #[must_use]
    pub fn with_contracts(mut self, contracts: impl IntoIterator<Item = Arc<Contract>>) -> Reader {
        self.0.set_contracts(contracts);
        self
    }

    /// The deployment's catalog (core §8.6): its epoch, which a record's
    /// times count from, and what a compact descriptor is read through.
    #[must_use]
    pub fn with_catalog(mut self, catalog: &Catalog) -> Reader {
        self.0.set_catalog(catalog);
        self
    }

    /// The deployment epoch alone, where no catalog is held.
    #[must_use]
    pub fn with_deployment_epoch(mut self, epoch: i64) -> Reader {
        self.0.set_epoch(epoch);
        self
    }

    /// The deployment's word that the owners' clocks and this host's agree
    /// (`freshness.v2` §2.6). Without it, and across a face that does not
    /// state it, how old an alarm is cannot be said, so a firing one is
    /// answered unobservable, never yes.
    #[must_use]
    pub fn with_clocks_synced(mut self) -> Reader {
        self.0.set_clocks_synced();
        self
    }

    /// One reading: each owner named exactly, each a wildcard's presence
    /// read shows, and each that answered.
    ///
    /// # Errors
    /// A read that could not be made, [`crate::Error::CutOff`] among them.
    /// A read that ended early is no error: the owners it asked are not
    /// known whole ([`Owner::set`]).
    pub async fn read(&self) -> Result<BTreeMap<Addr, Owner>> {
        let owners = self.0.owners().await?;
        let answered = self
            .0
            .state(model::IFACE, owners.by.keys().cloned())
            .await?;
        let lists = |s: &Seen| common::Major::of(s.lists()) == Some(common::Major::V2);
        let wanted: BTreeSet<Named> = owners
            .by
            .values()
            .filter(|s| lists(s))
            .flat_map(Seen::named)
            .collect();
        let held = self.0.revisions(wanted).await;
        let word = ReadBy::word(self.0.contracts());
        let now = SystemTime::now();
        Ok(answered
            .into_iter()
            .map(|(addr, a)| {
                let seen = owners.seen(&addr);
                let by = match seen {
                    Seen::AcrossFace => ReadBy {
                        revision: Some(
                            word.revision
                                .clone()
                                .unwrap_or_else(|| Revision::standard().clone()),
                        ),
                        ..word.clone()
                    },
                    s if lists(s) => ReadBy::named(&s.named(), |n| held.get(n).cloned()),
                    _ => ReadBy::default(),
                };
                let owner = self.judge(seen, lists(seen), &a, &by, now);
                (addr, owner)
            })
            .collect())
    }

    fn judge(
        &self,
        seen: &Seen,
        listed: bool,
        answered: &Answered,
        by: &ReadBy,
        now: SystemTime,
    ) -> Owner {
        let presence = match seen {
            Seen::Present { .. } if listed => Presence::Present(Listing::Listed { token: true }),
            Seen::Present { unread: true, .. } => Presence::Present(Listing::Unread),
            Seen::Present { .. } => Presence::Present(Listing::NotListed),
            Seen::Absent => Presence::Absent,
            Seen::Incomplete => Presence::Incomplete,
            Seen::AcrossFace => Presence::AcrossFace { reachable: true },
        };
        let seed = model::Seed::of(answered.pages(), self.0.epoch());
        let snapshot = seed.snapshot(&seen.runs());
        let read = if answered.complete {
            model::Read::Complete(snapshot)
        } else {
            model::Read::Incomplete
        };
        let set = model::owner_set(presence, Some(read), None);
        let whole = snapshot.is_some_and(|s| s.complete);
        let previous = snapshot.is_some_and(|s| s.run == model::SnapshotRun::Other);
        let words: BTreeMap<u8, _> = (seed.words.iter())
            .flat_map(|w| w.live.iter())
            .filter_map(|e| Some((e.slot?, &e.record)))
            .collect();
        let mut alarms: Vec<Alarm> = (seed.alarms.iter())
            .flat_map(|s| s.live.iter())
            .filter_map(|e| {
                let slot = e.slot?;
                let reading = model::Reading {
                    presence,
                    freshness: Some(self.0.freshness(
                        by.revision.as_ref().map(|r| &r.horizon),
                        whole,
                        Kept::Live(e.confirmed_at),
                        now,
                    )),
                    latest: Some(model::Latest::of(&e.record)),
                    lost: false,
                    previous_instance: previous,
                    held_whole: set.verdict == SetVerdict::Established,
                    left_out: false,
                };
                Some(Alarm {
                    slot,
                    record: e.record,
                    name: (e.record.as_ref().ok())
                        .map(|r| Name::of(r, by.table.as_deref(), words.get(&slot).copied())),
                    firing: model::firing(&reading),
                    stale: model::stale_firing(&reading),
                })
            })
            .collect();
        alarms.sort_by_key(|a| a.slot);
        Owner { set, alarms }
    }
}
