//! `health.v2`'s reader (#1270): whether one service, or each of several,
//! is healthy, and why, in words (`spec/profiles/health/v2.md` §2.2, §2.10,
//! §2.11).
//!
//! One reading is a presence read, one collection read a provider and the
//! word tables the services name ([`crate::reader`]), then the model's
//! judges.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, SystemTime};

use zenkey_model::catalog::Catalog;
use zenkey_model::contract::Contract;
use zenkey_model::freshness::{self, Horizon};
use zenkey_model::grammar::{Addr, KindToken};
use zenkey_model::health::v2::{
    self as model, Check, InstanceTables, Kind, Named as Shown, Reading, Status, StatusEntry,
    Tables, Word,
};
use zenkey_model::health::{self as common, Judged, Listing, Major, Presence};
use zenkey_model::link::FarSide;
use zenkey_model::packed::ReadRefusal;

use crate::error::Result;
use crate::reader::{Answered, Kept, Named, Scope, Seen};

/// One service's health, as one reading found it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Health {
    /// §5's first question, "is it healthy?", with its reason.
    pub judged: Judged,
    /// The two snapshots read, with their times and stamps. Whether the
    /// status and the checks were current together is
    /// [`Reading::is_one_instant`]'s to say.
    pub reading: Reading,
    /// The word tables of the contracts the service names.
    pub tables: InstanceTables,
}

impl Health {
    /// The status, or why its record does not read; `None` where no live
    /// entry of it was read.
    #[must_use]
    pub fn status(&self) -> Option<std::result::Result<Status, ReadRefusal>> {
        match &self.reading.status.as_ref()?.entry {
            StatusEntry::Live(e) => Some(e.record),
            StatusEntry::None | StatusEntry::Tombstone(_) => None,
        }
    }

    /// Why the service is at its level, in words: [`Shown::None`] where the
    /// status gives no reason, or was not read.
    #[must_use]
    pub fn reason(&self) -> Shown<'_> {
        let word = self
            .status()
            .and_then(std::result::Result::ok)
            .map_or(Word::NONE, |s| s.reason);
        self.word(Kind::Reason, word)
    }

    /// Each check read, by name, with its record or why it does not read;
    /// `None` where the checks were not read whole.
    #[must_use]
    pub fn checks(&self) -> Option<BTreeMap<&str, std::result::Result<Check, ReadRefusal>>> {
        let c = self.reading.checks.as_ref()?;
        (c.heard.complete && !self.reading.mixed)
            .then(|| c.live.iter().map(|e| (e.id.as_str(), e.record)).collect())
    }

    /// What `check` found, in words.
    #[must_use]
    pub fn detail(&self, check: &Check) -> Shown<'_> {
        self.word(Kind::Detail, check.detail)
    }

    fn word(&self, kind: Kind, word: Word) -> Shown<'_> {
        model::read_word(kind, word, self.tables.own(kind))
    }
}

/// The word tables of the contracts one service names (§2.10), each as
/// `held` holds it: one not in hand gives none, and its words are shown by
/// their numbers.
pub fn tables_named<C: AsRef<Contract>>(
    named: &BTreeSet<Named>,
    held: impl Fn(&Named) -> Option<C>,
) -> InstanceTables {
    let tables: Vec<Tables> = named
        .iter()
        .filter_map(held)
        .map(|c| Tables::of(c.as_ref()))
        .collect();
    Tables::of_instance(&tables)
}

/// The standard revision, embedded.
fn standard() -> &'static Contract {
    static STANDARD: LazyLock<Arc<Contract>> =
        LazyLock::new(|| super::implementation().shared_contract());
    &STANDARD
}

/// The horizon of the status `c` declares.
fn status_horizon(c: &Contract) -> Horizon {
    c.resource(KindToken::State, common::STATUS)
        .map_or(Horizon::Undeclared, freshness::horizon_of)
}

/// The horizon among `revisions` at which a status ages soonest: read at
/// it, none is called fresh that another of them calls stale.
fn soonest<C: AsRef<Contract>>(revisions: impl IntoIterator<Item = C>) -> Option<Horizon> {
    (revisions.into_iter())
        .map(|c| status_horizon(c.as_ref()))
        .min_by_key(|h| h.ttl().unwrap_or(Duration::MAX))
}

/// The horizon a service's status is judged at, "the contract's" (v1 §2.4):
/// that of the `health.v2` revision its descriptors name, as `held` holds
/// it, the soonest of several. `None` where one they name is not in hand:
/// the standard's 60 s would call a status fresh past a shorter horizon.
fn horizon_named<C: AsRef<Contract>>(
    named: &BTreeSet<Named>,
    held: impl Fn(&Named) -> Option<C>,
) -> Option<Horizon> {
    let own = named.iter().filter(|(i, _)| *i == standard().iface);
    soonest(own.map(held).collect::<Option<Vec<C>>>()?)
}

/// Reads the health of the services it names.
///
/// ```no_run
/// # async fn f(session: &zenoh::Session) -> zenkey::Result<()> {
/// use zenkey::health::v2::Reader;
///
/// let reader = Reader::new(session, &["lab/*"])?.with_clocks_synced();
/// for (service, health) in reader.read().await? {
///     println!("{service}: {:?}, {:?}", health.judged.verdict, health.reason());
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

    /// Reads across a constrained face (core §8.1, §8.5), as
    /// [`crate::alarms::v2::Reader::across`] does: each read waits at least
    /// the face's reply timeout, no token and no descriptor is asked for,
    /// and the contracts given are the deployment's word: their tables name
    /// the words, and a `health.v2` revision among them gives the horizon.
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

    /// The contracts in hand: a revision a service names that is none of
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

    /// The deployment's word that the services' clocks and this host's
    /// agree (`freshness.v2` §2.6). Without it, and across a face that does
    /// not state it, how old a status is cannot be said, so no service is
    /// answered healthy or unhealthy.
    #[must_use]
    pub fn with_clocks_synced(mut self) -> Reader {
        self.0.set_clocks_synced();
        self
    }

    /// One reading: each service named exactly, each a wildcard's presence
    /// read shows, and each that answered.
    ///
    /// # Errors
    /// A read that could not be made, [`crate::Error::CutOff`] among them.
    pub async fn read(&self) -> Result<BTreeMap<Addr, Health>> {
        let owners = self.0.owners().await?;
        let answered = self
            .0
            .state(model::IFACE, owners.by.keys().cloned())
            .await?;
        let lists = |s: &Seen| Major::of(s.lists()) == Some(Major::V2);
        let wanted: BTreeSet<Named> = (owners.by.values())
            .filter(|s| lists(s))
            .flat_map(Seen::named)
            .collect();
        let held = self.0.revisions(wanted).await;
        let now = SystemTime::now();
        Ok(answered
            .into_iter()
            .map(|(addr, a)| {
                let seen = owners.seen(&addr);
                let health = self.judge(seen, lists(seen), &a, &held, now);
                (addr, health)
            })
            .collect())
    }

    fn judge(
        &self,
        seen: &Seen,
        listed: bool,
        answered: &Answered,
        held: &BTreeMap<Named, Arc<Contract>>,
        now: SystemTime,
    ) -> Health {
        let (presence, tables, horizon) = match seen {
            Seen::Present { .. } if listed => {
                let named = seen.named();
                (
                    Presence::Present(Listing::Listed { token: true }),
                    tables_named(&named, |n| held.get(n).cloned()),
                    horizon_named(&named, |n| held.get(n).cloned()),
                )
            }
            Seen::AcrossFace => {
                let word = self.0.contracts();
                let own = soonest(word.iter().filter(|c| c.iface == standard().iface));
                let tables: Vec<Tables> = word.iter().map(|c| Tables::of(c)).collect();
                (
                    Presence::AcrossFace {
                        status_crosses: true,
                    },
                    Tables::of_instance(&tables),
                    Some(own.unwrap_or_else(|| status_horizon(standard()))),
                )
            }
            other => (
                match other {
                    Seen::Present { unread: true, .. } => Presence::Present(Listing::Unread),
                    Seen::Present { .. } => Presence::Present(Listing::NotListed),
                    Seen::Absent => Presence::Absent,
                    _ => Presence::Incomplete,
                },
                Tables::of_instance(&[]),
                None,
            ),
        };
        let reading = Reading::of(answered.pages(), self.0.epoch());
        let (whole, kept) = match &reading.status {
            None => (false, Kept::Nothing),
            Some(s) => (
                s.heard.complete && !reading.mixed,
                match &s.entry {
                    StatusEntry::Live(e) => Kept::Live(e.confirmed_at),
                    StatusEntry::Tombstone(_) => Kept::Tombstone,
                    StatusEntry::None => Kept::Nothing,
                },
            ),
        };
        Health {
            judged: common::judge_status(
                presence,
                self.0.freshness(horizon.as_ref(), whole, kept, now),
                reading.status_level(),
                reading.check_levels().as_deref(),
            ),
            reading,
            tables,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zenkey_model::canonical::Fingerprint;

    /// A `health.v2` revision whose status's horizon is `ttl_s`.
    fn revision(ttl_s: i64) -> (Named, Arc<Contract>) {
        let mut c = standard().clone();
        let r = (c.resources.iter_mut())
            .find(|r| r.token == KindToken::State && r.template.as_str() == common::STATUS)
            .expect("the status");
        r.annotations.insert(freshness::TTL_S.into(), ttl_s.into());
        ((c.iface.clone(), Fingerprint::of(&c)), Arc::new(c))
    }

    /// v1 §2.4: a status is judged at its contract's horizon. A revision
    /// not in hand gives none, never the standard's, and of several the one
    /// that ages soonest is read.
    #[test]
    fn a_status_is_judged_at_the_horizon_of_the_revision_named() {
        let (a, b) = (revision(6), revision(20));
        // Another interface's, which gives a status no horizon.
        let other = crate::alarms::v2::implementation().shared_contract();
        let tc = ((other.iface.clone(), Fingerprint::of(&other)), other);
        let read = |named: &[&(Named, Arc<Contract>)], held: &[&(Named, Arc<Contract>)]| {
            let named = named.iter().map(|(n, _)| n.clone()).collect();
            let held: BTreeMap<_, _> = held.iter().map(|(n, c)| (n.clone(), c.clone())).collect();
            horizon_named(&named, |n| held.get(n).cloned())
        };
        let within = |s| Some(Horizon::Within(Duration::from_secs(s)));
        assert_eq!(read(&[&a, &tc], &[&a, &tc]), within(6));
        assert_eq!(read(&[&a, &tc], &[&a]), within(6), "another interface's");
        assert_eq!(read(&[&a, &b], &[&b, &a]), within(6), "the soonest");
        assert_eq!(read(&[&a], &[]), None, "not in hand");
        assert_eq!(read(&[&a, &b], &[&b]), None, "one of two not in hand");
    }
}
