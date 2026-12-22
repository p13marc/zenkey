//! State (spec §4): an owner's mutations under its in-band stamps, its GET
//! answers with tombstones, the clock guard, and the consumer's owner-only
//! GET.
//!
//! | Rule | Here |
//! |---|---|
//! | S1 every put and delete carries its in-band stamp (§7.5's envelope), and on §4.3's table a Zenoh timestamp the owner set | [`StateWriter`], [`Minter`] |
//! | S2 a GET answered per collection (#977's E3): a collection read with its snapshot, a member read with each member's, a concrete key at no member with a snapshot of no entry, a per-key resource with a reply per key (the bytes put, a `reply_del`'s attachment the delete's envelope, the mutation's Zenoh timestamp where it had one); asof the [`Minter`]'s low-water mark, pages at `ServiceConfig::snapshot_page_bytes`, a live entry's confirmation from its bit | the state server (`Store::answer`) |
//! | S3 the tombstone window, 60 s unless configured | [`DEFAULT_WINDOW`], `ServiceConfig::tombstone_window_s` |
//! | S4 a consumer's GET: the owner's keys, target `All`, consolidation `None`, a collection read where it asks every member; a snapshot's page read as its entries' per-key replies, merged per key, and the omission rule over a complete snapshot (#977's E3); a `reply_del` on a member of a collection, which its owner answers by snapshot, counted undecodable, `form`, never merged (#977's E4) | [`crate::consumer::Consumer::get`], [`StateAnswer::snapshots`], [`StateAnswer::omitted`] |
//! | S6 current is the owner's answer; silence is no verdict | [`StateGet`] |
//! | S7 a run never reused, a seq never wrapped within it; §4.3's table's timestamps, ahead: the guard holds a state write that carries a Zenoh timestamp | [`Minter`], [`crate::run`], the clock guard (`ServiceConfig::clock_reference`) |
//! | a re-put is a mutation (0.21); `freshness.v1` §2.4, §2.10 | [`StateWriter`]'s refresher |
//! | `freshness.v2` §2.4: a collection's members vouched for by a heartbeat; a snapshot's live entry carries confirmation 1 while its bit is set, else 2 with its last confirmation | [`Store`]'s books, [`crate::heartbeat`] |
//!
//! Last-known state (S5) is an archive's: [`crate::archive`].
//!
//! **Under `freshness.v2`** (#978's F3): a state member of a contract that
//! uses it is confirmed by its owner's heartbeats ([`crate::heartbeat`]),
//! never re-put: its writer runs no refresher, [`StateWriter::set_vouched`]
//! is its bit, and its puts carry no Zenoh timestamp (core §4.3's table
//! drops row 1 for it). The [`Store`] keeps each covered interface's
//! collections as a heartbeat reads them: each collection's digest,
//! toggled at each mutation, and each live member's bit; and each member's
//! last confirmation, the later of its last mutation and the last
//! heartbeat that vouched for it, which its snapshot's entry carries as
//! its confirmation 2 while its bit is clear (S2, core §7.5; #977's E3). On a session without timestamping the clock
//! guard holds none of its writes, since they carry no Zenoh timestamp
//! (§4.3, "Ahead"; #978's F6). On a session that stamps every write, a
//! `redundancy.v1` candidate's (§8.2), it holds them all, and a held write
//! clears its member's bit until a write of it goes through (`freshness.v2`
//! §2.10, F-461).
//!
//! **The refresher** (`freshness.v1` §2.4, #720). A state resource whose
//! contract declares `freshness.ttl_s` above 0 is confirmed at least every
//! ttl/2: a [`StateWriter`] on one of its members re-puts the member's
//! current value, unchanged, whenever that long passes without a put. The
//! re-put is a mutation like any other (core 0.21): a new seq and a fresh
//! Zenoh timestamp from the [`Minter`], recorded for the GET answers (S2),
//! then published. It is on
//! by default, since the contract asks it of every owner, and
//! [`StateWriter::set_refresh`] turns it off for an owner that can no longer
//! vouch for its value (§2.4). It stops when the writer drops, when the
//! service closes or drops, after a delete until the next put, and while
//! the clock guard holds writes (§2.10).

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use serde::Serialize;
use zenkey_model::freshness::{ClockTrust, Horizon, Observation, Reply, StampAge};
use zenkey_model::seed::Mark;
use zenkey_model::wire;
use zenoh::Wait;
use zenoh::bytes::{Encoding, ZBytes};
use zenoh::key_expr::OwnedKeyExpr;
use zenoh::query::Query;
use zenoh::sample::Sample;
use zenoh::time::{NTP64, Timestamp};

use crate::error::{Error, Result};
use crate::writer::Writer;

/// How early the refresher re-puts: at this share of the ttl/2 bound, so
/// that a timer's lateness never takes an interval past it (`freshness.v1`
/// §2.4).
pub const REFRESH_LEAD: f64 = 0.95;

/// How often a re-put the clock guard holds is tried again, or every
/// period when that is shorter (`freshness.v1` §2.10).
const HELD_RETRY: Duration = Duration::from_secs(1);

/// The longest single sleep of the refresher: a far horizon (a year, in
/// ZenSight's catalog) is waited out in steps.
const STEP: Duration = Duration::from_secs(3600);

/// The tombstone window when the deployment configures none (S3).
pub const DEFAULT_WINDOW: Duration = Duration::from_secs(60);

/// zenoh's default HLC maximum delta (§4.1): a router re-stamps a put dated
/// further ahead, so an owner must not stamp beyond it (§4.3, "Ahead").
pub const HLC_DELTA: Duration = Duration::from_millis(500);

/// What a write was stamped with (core §4.3): its in-band stamp, the run
/// and seq its envelope carries, and the Zenoh timestamp the owner set on
/// it, only on a resource §4.3's table lists (`None` elsewhere: the owner
/// sets none, §8.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamped {
    pub stamp: wire::Stamp,
    pub time: Option<Timestamp>,
}

impl Stamped {
    /// A put's payload under this stamp: §7.5's mutation, `record` after
    /// it, CH's tag 0.
    #[must_use]
    pub fn seal(&self, record: &[u8]) -> Vec<u8> {
        self.seal_tagged(wire::Tag::NONE, record)
    }

    /// [`Stamped::seal`] with `tag` in CH: a packed record's type's (core
    /// §7.6), 0 for every other.
    #[must_use]
    pub fn seal_tagged(&self, tag: wire::Tag, record: &[u8]) -> Vec<u8> {
        wire::Envelope {
            form: wire::Form::Mutation,
            tag,
            stamp: self.stamp,
            record,
        }
        .write()
    }

    /// A delete's attachment under this stamp: §7.5's delete form.
    #[must_use]
    pub fn delete_attachment(&self) -> Vec<u8> {
        wire::DeleteStamp { stamp: self.stamp }.write()
    }
}

/// How many stream keys a run numbers before the owner takes a new one
/// (core §4.3's MAY): each key's seq is kept for the whole run, so the map
/// is bounded by a run change rather than by forgetting a key.
pub const STREAM_KEYS: usize = 65_536;

/// One seq past the greatest: the state and event seq takes a new run
/// before it would reach this (core §4.3, "No wrap").
const SEQ_END: u32 = wire::Seq::MAX.get() + 1;

/// How often [`Minter::as_of`] looks again, a millisecond apart, while the
/// run's first seq is in flight.
const AS_OF_TRIES: usize = 20;

/// The run an owner writes under now, and its counts (core §4.3).
#[derive(Default)]
struct Runs {
    /// `None` until the first write, or [`Minter::run`]'s first ask.
    run: Option<wire::Run>,
    /// The next state or event seq of the run, from 0.
    seq: u32,
    /// The next seq of each stream key in the run, from 0, wrapping.
    streams: HashMap<OwnedKeyExpr, u32>,
    /// Every run this instance wrote under, so a random draw never repeats
    /// one (§4.3).
    used: Vec<wire::Run>,
    /// The seqs of the run minted for a state mutation the [`Store`] has
    /// not yet recorded (core §4.2, "Its asof"; #977's E3): a snapshot's
    /// asof stays below the lowest of them. Events are never recorded, so
    /// none is held here.
    pending: std::collections::BTreeSet<u32>,
}

/// Mints an owner's stamps (core §4.3). One per service.
///
/// - **The in-band stamp**: the run, from the service's [`crate::run::RunStore`]
///   or drawn at random, and the seq, one per run for every state mutation
///   and event occurrence and one per stream key. Before the state and
///   event seq would pass 16,777,215, or past [`STREAM_KEYS`] stream keys,
///   it takes a new run and puts the descriptor stating it, under its own
///   lock, before it hands out seq 0 of the new run.
/// - **The table's Zenoh timestamps**: the greater of
///   `Session::new_timestamp()` and the last issued plus one tick, the
///   session's zid as the id, on the resources §4.3's table lists. On a
///   session without timestamping, as an owner's runs (§8.2), that is the
///   wall clock with the zid.
/// - **The clock guard** ("Ahead", #978's F6): while it holds, a state
///   write that carries a Zenoh timestamp is refused, [`Error::ClockAhead`]:
///   one on §4.3's table (`timed`), or any on a session that stamps. Every
///   other state write goes on, a `freshness.v2` member's among them on a
///   session without timestamping, since a router has no time of the
///   owner's to re-stamp on it.
///
/// **Session posture** (core §8.2): a session with timestamping enabled
/// stamps every put and delete it is not given a timestamp for, so on one
/// every write is given the minter's, and its GET answers carry it (S2).
pub struct Minter {
    session: zenoh::Session,
    last: Mutex<Option<Timestamp>>,
    offset_ms: AtomicI64,
    ahead: AtomicBool,
    /// The application's word that this owner's clock reads no instant it
    /// trusts ([`Minter::set_clock_unknown`]).
    clock_unknown: AtomicBool,
    /// The heartbeats, owner heartbeats and frames written with the
    /// unknown time ([`Minter::unknown_times_written`]).
    unknown_times: AtomicU64,
    /// The guard's hold, for what reports it (`health.v1` §2.5): the offset
    /// last measured while it holds, `None` while it does not. Receivers
    /// are woken on a change of hold only; the offset is kept current.
    held: tokio::sync::watch::Sender<Option<Duration>>,
    /// Whether the session's timestamping is enabled (§8.2's posture).
    session_hlc: bool,
    /// The run and its seqs. Held while a run changes, the descriptor's
    /// put included, so nothing is written under a new run before it.
    /// Lock order: this, then the descriptor's ([`crate::service`]).
    runs: Mutex<Runs>,
    store: Mutex<Option<Arc<dyn crate::run::RunStore>>>,
    /// The descriptor, once the service started: put again at each run
    /// change within the instance (§3.3).
    served: Mutex<Option<std::sync::Weak<dyn RunListener>>>,
    /// The interfaces whose contracts use `freshness.v2`, by id: their
    /// states with a horizon leave §4.3's table (row 1), their heartbeats
    /// confirming them instead.
    covered: Mutex<std::collections::BTreeSet<String>>,
    /// The interfaces whose contracts use `desired.v2`, by id: their
    /// desired resources leave §4.3's table (core 0.112), a document's
    /// version its in-band stamp (`desired.v2` §2.4).
    versioned: Mutex<std::collections::BTreeSet<String>>,
}

/// What hears a run change within an instance: the descriptor, which states
/// the run and is put again before anything is written under the new one
/// (core §3.3). Called under the minter's lock.
pub(crate) trait RunListener: Send + Sync {
    fn run_changed(&self, run: wire::Run);
}

/// Whether `session` runs with timestamping enabled, as zenoh reads its
/// configuration: `timestamping/enabled` for the session's mode, a
/// router's on by default and a peer's and a client's off (core §4.1).
pub(crate) fn timestamping(session: &zenoh::Session) -> bool {
    let config = session.config();
    let mode = config
        .get("mode")
        .ok()
        .and_then(|v| serde_json::from_str::<Option<String>>(&v).ok())
        .flatten()
        .unwrap_or_else(|| "peer".to_owned());
    let value = config
        .get("timestamping/enabled")
        .ok()
        .and_then(|v| serde_json::from_str::<serde_json::Value>(&v).ok())
        .unwrap_or(serde_json::Value::Null);
    let stated = match &value {
        serde_json::Value::Bool(b) => Some(*b),
        serde_json::Value::Object(m) => m.get(&mode).and_then(serde_json::Value::as_bool),
        _ => None,
    };
    stated.unwrap_or(mode == "router")
}

impl Minter {
    pub(crate) fn new(session: &zenoh::Session) -> Self {
        Self {
            session: session.clone(),
            last: Mutex::new(None),
            offset_ms: AtomicI64::new(0),
            ahead: AtomicBool::new(false),
            clock_unknown: AtomicBool::new(false),
            unknown_times: AtomicU64::new(0),
            held: tokio::sync::watch::Sender::new(None),
            session_hlc: timestamping(session),
            runs: Mutex::new(Runs::default()),
            store: Mutex::new(None),
            served: Mutex::new(None),
            covered: Mutex::new(std::collections::BTreeSet::new()),
            versioned: Mutex::new(std::collections::BTreeSet::new()),
        }
    }

    /// `iface`'s contract uses `desired.v2` (#986's J3): its desired
    /// resources carry no Zenoh timestamp on their puts and deletes (core
    /// §4.3's table, as 0.112 narrowed it; `desired.v2` §2.4).
    pub(crate) fn version_in_band(&self, iface: &zenkey_model::grammar::IfaceId) {
        self.versioned
            .lock()
            .expect("not poisoned")
            .insert(iface.to_string());
    }

    /// Whether `key`'s interface's contract uses `desired.v2`.
    pub(crate) fn versions_in_band(&self, key: &str) -> bool {
        key.split('/')
            .nth(3)
            .is_some_and(|i| self.versioned.lock().expect("not poisoned").contains(i))
    }

    /// `iface`'s contract uses `freshness.v2` (#978's F3): its states with
    /// a horizon carry no Zenoh timestamp on their puts (core §4.3's
    /// table, row 1).
    pub(crate) fn cover(&self, iface: &zenkey_model::grammar::IfaceId) {
        self.covered
            .lock()
            .expect("not poisoned")
            .insert(iface.to_string());
    }

    /// Whether `key`'s interface's contract uses `freshness.v2`.
    pub(crate) fn covers(&self, key: &str) -> bool {
        key.split('/')
            .nth(3)
            .is_some_and(|i| self.covered.lock().expect("not poisoned").contains(i))
    }

    /// Whether the session's timestamping is enabled (core §8.2): then every
    /// write is given a Zenoh timestamp, the minter's.
    #[must_use]
    pub fn session_timestamping(&self) -> bool {
        self.session_hlc
    }

    /// Keeps `store` as the counter its 16-bit runs come from. Refused once
    /// a run is taken: the store must come before the first write.
    pub(crate) fn set_store(&self, store: Arc<dyn crate::run::RunStore>) -> Result<()> {
        if self.runs.lock().expect("not poisoned").run.is_some() {
            return Err(Error::Contract(
                "the run store comes before the first write: a run is taken already (core §4.3)"
                    .to_owned(),
            ));
        }
        *self.store.lock().expect("not poisoned") = Some(store);
        Ok(())
    }

    /// Whether a run store is configured.
    pub(crate) fn has_store(&self) -> bool {
        self.store.lock().expect("not poisoned").is_some()
    }

    /// Hears every run change from now on, the descriptor's put.
    pub(crate) fn listen(&self, l: std::sync::Weak<dyn RunListener>) {
        *self.served.lock().expect("not poisoned") = Some(l);
    }

    /// The run written under now, taken at this first ask if no write took
    /// it yet.
    pub fn run(&self) -> wire::Run {
        let mut r = self.runs.lock().expect("not poisoned");
        self.ensure(&mut r)
    }

    /// The as-of mark a reply carries now (core §5.1, "The as-of mark"):
    /// the run written under, and the last state or event seq minted under
    /// it, 0 when none was. A reply mints no seq, so two replies with no
    /// write between them carry one mark.
    pub fn mark(&self) -> wire::Stamp {
        let mut r = self.runs.lock().expect("not poisoned");
        let run = self.ensure(&mut r);
        let last = r.seq.saturating_sub(1).min(wire::Seq::MAX.get());
        wire::Stamp {
            run,
            seq: wire::Seq::new(last).expect("at most 2^24 - 1"),
        }
    }

    /// The seq a descriptor put under `run` states (core §3.3, "The run
    /// and the seq"): the last state or event seq minted under it, 0 when
    /// it minted none. A run not written under now, a new instance's
    /// before [`Minter::begin`], has minted none. It takes no run.
    pub(crate) fn last_seq(&self, run: wire::Run) -> wire::Seq {
        let r = self.runs.lock().expect("not poisoned");
        let last = match r.run {
            Some(now) if now == run => r.seq.saturating_sub(1).min(wire::Seq::MAX.get()),
            _ => 0,
        };
        wire::Seq::new(last).expect("at most 2^24 - 1")
    }

    /// A run never used by this instance: the store's next counter, else a
    /// random 32-bit draw (§4.3).
    fn draw(&self, used: &[wire::Run]) -> wire::Run {
        let store = self.store.lock().expect("not poisoned").clone();
        if let Some(s) = store {
            match s.next() {
                Ok(Some(n)) if !used.contains(&wire::Run::U16(n)) => return wire::Run::U16(n),
                Ok(Some(n)) => tracing::warn!(
                    run = n,
                    "the run store gave a run this instance used: a 32-bit run is drawn (core §4.3)"
                ),
                Ok(None) => {}
                Err(e) => tracing::warn!(
                    "the run store could not be written, so this owner draws a 32-bit run \
                     (core §4.3): {e}"
                ),
            }
        }
        loop {
            let r = wire::Run::U32(rand::random());
            if !used.contains(&r) {
                return r;
            }
        }
    }

    fn ensure(&self, r: &mut Runs) -> wire::Run {
        if let Some(run) = r.run {
            return run;
        }
        let run = self.draw(&r.used);
        r.used.push(run);
        r.run = Some(run);
        run
    }

    /// A new run within the instance (§4.3): drawn, the descriptor put
    /// stating it, then every seq from 0. Under the runs lock.
    fn switch(&self, r: &mut Runs) {
        let run = self.draw(&r.used);
        r.used.push(run);
        let listener = self
            .served
            .lock()
            .expect("not poisoned")
            .as_ref()
            .and_then(std::sync::Weak::upgrade);
        if let Some(l) = listener {
            l.run_changed(run);
        }
        r.run = Some(run);
        r.seq = 0;
        r.streams.clear();
        r.pending.clear();
        tracing::info!(run = %run, "a new run (core §4.3)");
    }

    /// A new instance's run (§1.5, §4.3), drawn but not yet written under:
    /// its descriptor states it, and [`Minter::begin`] makes it current.
    pub(crate) fn next_run(&self) -> wire::Run {
        let mut r = self.runs.lock().expect("not poisoned");
        let run = self.draw(&r.used);
        r.used.push(run);
        run
    }

    /// Writes under `run` from now on, every seq from 0: a new instance's,
    /// once its descriptor states it.
    pub(crate) fn begin(&self, run: wire::Run) {
        let mut r = self.runs.lock().expect("not poisoned");
        r.run = Some(run);
        r.seq = 0;
        r.streams.clear();
        r.pending.clear();
    }

    /// The next state or event seq, a new run taken first when it would
    /// pass 16,777,215.
    fn next_seq(&self, r: &mut Runs) -> wire::Stamp {
        self.ensure(r);
        if r.seq >= SEQ_END {
            self.switch(r);
        }
        let seq = wire::Seq::new(r.seq).expect("below 2^24");
        r.seq += 1;
        wire::Stamp {
            run: r.run.expect("ensured"),
            seq,
        }
    }

    fn timed(&self, timed: bool) -> Option<Timestamp> {
        (timed || self.session_hlc).then(|| self.time())
    }

    /// A state mutation's stamps (S1): the next seq of the run, and a Zenoh
    /// timestamp when `timed` (§4.3's table) or the session stamps. Refused,
    /// [`Error::ClockAhead`], while the clock guard holds, only when it
    /// would carry that timestamp (§4.3, "Ahead"): an untimed write goes
    /// on.
    pub fn mint_state(&self, timed: bool) -> Result<Stamped> {
        if (timed || self.session_hlc) && self.ahead.load(Ordering::Relaxed) {
            return Err(Error::ClockAhead);
        }
        let mut r = self.runs.lock().expect("not poisoned");
        let stamp = self.next_seq(&mut r);
        Ok(Stamped {
            stamp,
            time: self.timed(timed),
        })
    }

    /// [`Minter::mint_state`] for a mutation the [`Store`] records: its
    /// seq is pending until [`Minter::settle`], so that no snapshot's asof
    /// reaches it before the store holds it (core §4.2, "Its asof").
    pub(crate) fn mint_recorded(&self, timed: bool) -> Result<Stamped> {
        if (timed || self.session_hlc) && self.ahead.load(Ordering::Relaxed) {
            return Err(Error::ClockAhead);
        }
        let mut r = self.runs.lock().expect("not poisoned");
        let stamp = self.next_seq(&mut r);
        r.pending.insert(stamp.seq.get());
        Ok(Stamped {
            stamp,
            time: self.timed(timed),
        })
    }

    /// `stamp`, minted by [`Minter::mint_recorded`] or
    /// [`Minter::mint_seq`], is recorded, or will never be: a snapshot's
    /// asof may pass it.
    pub(crate) fn settle(&self, stamp: wire::Stamp) {
        let mut r = self.runs.lock().expect("not poisoned");
        if r.run == Some(stamp.run) {
            r.pending.remove(&stamp.seq.get());
        }
    }

    /// A snapshot's run and asof now (core §4.2, "Its asof"; #977's E3): a
    /// seq of the run at or below which every state mutation minted is
    /// recorded. It is just below the lowest seq minted for a state
    /// mutation and not yet recorded; with none in flight, the last seq
    /// minted. A run that minted none takes one, as an occurrence does.
    /// The run's first seq in flight leaves no seq below it, so this waits
    /// for it a little, then answers 0.
    pub(crate) fn as_of(&self) -> wire::Stamp {
        for _ in 0..AS_OF_TRIES {
            {
                let mut r = self.runs.lock().expect("not poisoned");
                let run = self.ensure(&mut r);
                let asof = match r.pending.first() {
                    Some(0) => None,
                    Some(&low) => Some(low - 1),
                    None if r.seq == 0 => Some(self.next_seq(&mut r).seq.get()),
                    None => Some(r.seq.min(SEQ_END) - 1),
                };
                if let Some(a) = asof {
                    return wire::Stamp {
                        run: r.run.unwrap_or(run),
                        seq: wire::Seq::new(a).expect("below 2^24"),
                    };
                }
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let mut r = self.runs.lock().expect("not poisoned");
        let run = self.ensure(&mut r);
        wire::Stamp {
            run,
            seq: wire::Seq::new(0).expect("0"),
        }
    }

    /// An event occurrence's stamps: the next seq of the run, shared with
    /// state's (§4.3). Never held by the clock guard, which stops timed state.
    pub fn mint_event(&self, timed: bool) -> Stamped {
        let mut r = self.runs.lock().expect("not poisoned");
        let stamp = self.next_seq(&mut r);
        Stamped {
            stamp,
            time: self.timed(timed),
        }
    }

    /// A stream sample's stamps: the next seq of `key` in the run, from 0
    /// at its first sample and wrapping modulo 2^24, never restarted within
    /// the run (§4.3), whoever declares its publisher again. A key past
    /// [`STREAM_KEYS`] in the run takes a new run first.
    pub fn mint_stream(&self, key: &OwnedKeyExpr, timed: bool) -> Stamped {
        self.mint_stream_n(key, 1, timed)
    }

    /// A frame's stamps (core §4.3, §7.7): `n` seqs of `key` in the run, the
    /// first its record 0's, so the key's next sample takes the seq after
    /// its last record's. Otherwise as [`Minter::mint_stream`].
    pub fn mint_stream_n(&self, key: &OwnedKeyExpr, n: u32, timed: bool) -> Stamped {
        let mut r = self.runs.lock().expect("not poisoned");
        self.ensure(&mut r);
        if !r.streams.contains_key(key) && r.streams.len() >= STREAM_KEYS {
            self.switch(&mut r);
        }
        let run = r.run.expect("ensured");
        let next = r.streams.entry(key.clone()).or_insert(0);
        let seq = wire::Seq::new(*next).expect("kept below 2^24");
        *next = (*next + n % SEQ_END) % SEQ_END;
        Stamped {
            stamp: wire::Stamp { run, seq },
            time: self.timed(timed),
        }
    }

    /// Gives back `stamp`, a seq of `key` minted for a put that was never
    /// sent, so the next put on the key takes it again and its readers see
    /// no gap in its seqs (core §4.3, `freshness.v2` §2.5): no sample ever
    /// carried it, so nothing restarts. Only while `stamp`'s run is the
    /// current one and nothing was minted on `key` since; otherwise nothing
    /// changes, and the gap stands. Returns whether it was given back.
    pub(crate) fn unmint_stream(&self, key: &OwnedKeyExpr, stamp: wire::Stamp) -> bool {
        self.unmint_stream_n(key, stamp, 1)
    }

    /// [`Minter::unmint_stream`] of a frame's `n` seqs from `stamp` on.
    pub(crate) fn unmint_stream_n(&self, key: &OwnedKeyExpr, stamp: wire::Stamp, n: u32) -> bool {
        let mut r = self.runs.lock().expect("not poisoned");
        if r.run != Some(stamp.run) {
            return false;
        }
        match r.streams.get_mut(key) {
            Some(next) if *next == (stamp.seq.get() + n % SEQ_END) % SEQ_END => {
                *next = stamp.seq.get();
                true
            }
            _ => false,
        }
    }

    /// Sets the next state and event seq: for tests of the run change
    /// before a wrap (spec scenarios state.md §7 step 3); a deployment
    /// never sets it. Values above 2^24 are taken as 2^24, which takes a
    /// new run at the next write.
    pub fn simulate_seq(&self, next: u32) {
        let mut r = self.runs.lock().expect("not poisoned");
        self.ensure(&mut r);
        r.seq = next.min(SEQ_END);
    }

    /// Chooses the instance's first run: for tests of a run another
    /// instance states (`redundancy.v2` §2.10, scenarios §14 step 3); a
    /// deployment never chooses one. Before any write and before the start,
    /// so that the first descriptor states it. Refused once a run is taken.
    #[doc(hidden)]
    pub fn simulate_run(&self, run: wire::Run) -> Result<()> {
        let mut r = self.runs.lock().expect("not poisoned");
        if r.run.is_some() {
            return Err(Error::Contract(
                "the first run is chosen before the first write: a run is taken already".to_owned(),
            ));
        }
        r.used.push(run);
        r.run = Some(run);
        Ok(())
    }

    /// The next state and event seq of the run, with no Zenoh timestamp
    /// and never held by the clock guard: for a profile whose model mints
    /// its own stamps, its writes then putting them as minted
    /// ([`StateWriter::put_sealed`], [`crate::writer::EventWriter`]'s), each
    /// deciding its timestamp and its guard there (`config.v2`, #985 G2).
    ///
    /// The seq is pending, as [`Minter::mint_recorded`]'s, until its write
    /// settles it ([`StateWriter::put_sealed`], or the event writer's).
    pub(crate) fn mint_seq(&self) -> wire::Stamp {
        let mut r = self.runs.lock().expect("not poisoned");
        let stamp = self.next_seq(&mut r);
        r.pending.insert(stamp.seq.get());
        stamp
    }

    /// Takes a new run within the instance now (core §4.3's MAY) and
    /// returns it: the descriptor put stating it once the service runs,
    /// under the runs lock, so nothing is written under it before; then
    /// every seq from 0. `config.v2`'s owner takes one before its token
    /// counter passes 65,535 (§2.6), and [`crate::Service::new_run`] is an
    /// owner's own.
    pub(crate) fn new_run(&self) -> wire::Run {
        let mut r = self.runs.lock().expect("not poisoned");
        self.ensure(&mut r);
        self.switch(&mut r);
        r.run.expect("switched")
    }

    /// The session's clock now, offset as [`Minter::simulate_offset`] says.
    pub(crate) fn now(&self) -> Timestamp {
        let t = self.session.new_timestamp();
        let off = self.offset_ms.load(Ordering::Relaxed);
        if off == 0 {
            return t;
        }
        let d = t.get_time().to_duration();
        let shifted = if off >= 0 {
            d + Duration::from_millis(off.unsigned_abs())
        } else {
            d.saturating_sub(Duration::from_millis(off.unsigned_abs()))
        };
        Timestamp::new(NTP64::from(shifted), *t.get_id())
    }

    /// The next Zenoh timestamp of §4.3's table: the greater of the clock
    /// now and the last issued plus one tick. Never held by the guard.
    /// Never a collection's time (a heartbeat's, a snapshot's, a last
    /// confirmation's), which is the clock's reading, [`Minter::now`]: a
    /// minted one would stay ahead of true time for as long as a step
    /// back of the clock (core §4.3, "A collection's times", #1279).
    pub(crate) fn time(&self) -> Timestamp {
        let mut t = self.now();
        let mut last = self.last.lock().expect("not poisoned");
        if let Some(l) = *last
            && t.get_time() <= l.get_time()
        {
            t = Timestamp::new(*l.get_time() + 1, *t.get_id());
        }
        *last = Some(t);
        t
    }

    /// The next Zenoh timestamp of §4.3's table, or [`Error::ClockAhead`]
    /// while the clock guard has found this owner ahead of its router
    /// (§4.3). A state write takes its stamps from [`Minter::mint_state`].
    pub fn mint(&self) -> Result<Timestamp> {
        if self.ahead.load(Ordering::Relaxed) {
            return Err(Error::ClockAhead);
        }
        Ok(self.time())
    }

    /// Catch-up (§4.3): the last Zenoh timestamp this owner issued for its
    /// keys, read from its own persistent record or an archive on its own
    /// side, before its first write. Nothing of §4.3's table is then
    /// stamped at or below it.
    pub fn catch_up(&self, last: Timestamp) {
        let mut l = self.last.lock().expect("not poisoned");
        if l.is_none_or(|cur| cur.get_time() < last.get_time()) {
            *l = Some(last);
        }
    }

    /// The last stamp issued, for the owner's persistent record.
    #[must_use]
    pub fn last(&self) -> Option<Timestamp> {
        *self.last.lock().expect("not poisoned")
    }

    /// Whether the clock guard found this owner ahead (§4.3).
    #[must_use]
    pub fn is_ahead(&self) -> bool {
        self.ahead.load(Ordering::Relaxed)
    }

    /// Says whether this owner's clock is unknown: a clock its application
    /// does not trust to read the time, one never set since power-up among
    /// them. While it is:
    ///
    /// - **Deadlines.** The owner refuses no call `expired` (core §5.1, O8,
    ///   "A clock it cannot trust"): a call that states a deadline runs,
    ///   and is counted apart (`Service::calls_run_untrusted`).
    /// - **Heartbeats and frames.** Its heartbeats and owner heartbeats
    ///   carry the unknown time (`freshness.v2` §2.4, "A clock it does not
    ///   trust"), but the ahead time while the clock guard holds (§2.10),
    ///   and its frames' record 0 the unknown time (core §7.7, "Times").
    ///   A reader across a face whose clocks agree then reads none of them
    ///   late: each confirms at its arrival, a held one too. Each is
    ///   counted ([`Minter::unknown_times_written`]).
    ///
    /// It changes nothing else: an event's time is the caller's to leave
    /// unknown (`EventWriter::put_untimed`), stamps are minted as before,
    /// and a snapshot's times are read from the clock as before (core
    /// §4.3, "A collection's times").
    pub fn set_clock_unknown(&self, unknown: bool) {
        self.clock_unknown.store(unknown, Ordering::Relaxed);
    }

    /// Whether the application said this owner's clock is unknown
    /// ([`Minter::set_clock_unknown`]).
    #[must_use]
    pub fn clock_unknown(&self) -> bool {
        self.clock_unknown.load(Ordering::Relaxed)
    }

    /// The heartbeats, owner heartbeats and frames this owner has put with
    /// the unknown time since it started (`freshness.v2` §2.4, core §7.5,
    /// §7.7): while its application said its clock is unknown
    /// ([`Minter::set_clock_unknown`]), or while its clock read an instant
    /// the deployment epoch does not code; a frame also while the clock
    /// guard held, since a frame's time has no ahead code. A reader across
    /// a face whose clocks agree reads none of them late.
    #[must_use]
    pub fn unknown_times_written(&self) -> u64 {
        self.unknown_times.load(Ordering::Relaxed)
    }

    /// One more put with the unknown time
    /// ([`Minter::unknown_times_written`]).
    pub(crate) fn count_unknown_time(&self) {
        self.unknown_times.fetch_add(1, Ordering::Relaxed);
    }

    /// The clock a call's deadline is judged by (core §5.1, O8): unknown
    /// by the application's word, ahead while the clock guard holds (§4.3),
    /// else the session's clock now, offset as [`Minter::simulate_offset`]
    /// says, in milliseconds since the Unix epoch.
    pub(crate) fn clock_trust(&self) -> zenkey_model::deadline::Clock {
        use zenkey_model::deadline::Clock;
        if self.clock_unknown() {
            Clock::Unknown
        } else if self.is_ahead() {
            Clock::Ahead
        } else {
            let ms = self.now().get_time().to_duration().as_millis();
            Clock::At(i128::try_from(ms).unwrap_or(i128::MAX))
        }
    }

    /// The guard's hold as a watch: `Some(offset)` while it holds this
    /// owner's timed state writes, with the offset it last measured, `None`
    /// while it does not. It wakes on a change of hold only (`health.v1`
    /// §2.5).
    pub(crate) fn held(&self) -> tokio::sync::watch::Receiver<Option<Duration>> {
        self.held.subscribe()
    }

    /// The guard measured this owner `offset` ahead of its router: beyond
    /// [`HLC_DELTA`] its timed state writes stop (§4.3). Returns whether
    /// this detection is the first of a hold.
    fn measure(&self, offset: Duration) -> bool {
        let ahead = offset > HLC_DELTA;
        let first = if ahead {
            !self.ahead.swap(true, Ordering::Relaxed)
        } else {
            self.ahead.store(false, Ordering::Relaxed);
            false
        };
        let now = ahead.then_some(offset);
        self.held.send_if_modified(|h| {
            let changed = h.is_some() != now.is_some();
            *h = now;
            changed
        });
        first
    }

    /// Shifts this owner's clock by `ms` (negative: behind). For tests and
    /// simulation of the clock rules (spec scenarios state.md §7); a
    /// deployment never sets it.
    pub fn simulate_offset(&self, ms: i64) {
        self.offset_ms.store(ms, Ordering::Relaxed);
    }
}

/// Watches a router-stamped reference key (§4.3, "Ahead"): the owner's own
/// puts are never echoed back, so drift is measured against samples a router
/// stamped. Beyond [`HLC_DELTA`] the owner stops the state writes that
/// carry a Zenoh timestamp.
pub(crate) struct ClockGuard {
    _sub: zenoh::pubsub::Subscriber<()>,
}

impl ClockGuard {
    pub(crate) async fn start(
        session: &zenoh::Session,
        key: &str,
        minter: Arc<Minter>,
    ) -> Result<Self> {
        let own = session.zid().to_string();
        let sub = session
            .declare_subscriber(key)
            .callback(move |s: Sample| {
                let Some(router) = s.timestamp() else { return };
                if router.get_id().to_string() == own {
                    return;
                }
                let mine = minter.now().get_time().to_duration();
                let theirs = router.get_time().to_duration();
                let offset = mine.saturating_sub(theirs);
                let was = minter.is_ahead();
                if minter.measure(offset) {
                    tracing::warn!(
                        ahead_ms = offset.as_millis() as u64,
                        "this owner's clock is ahead of its router beyond the HLC delta: \
                         its timed state writes stop (spec §4.3)"
                    );
                } else if was && !minter.is_ahead() {
                    tracing::info!(
                        ahead_ms = offset.as_millis() as u64,
                        "this owner's clock is back within the HLC delta of its router: \
                         its timed state writes resume (spec §4.3)"
                    );
                }
            })
            .await
            .map_err(crate::error::zenoh)?;
        Ok(Self { _sub: sub })
    }
}

#[derive(Debug, Clone)]
struct Entry {
    /// The bytes put, envelope included, and their `Encoding`.
    value: Option<(Vec<u8>, Encoding)>,
    /// The value's attachment (§2.3), answered with it (S2).
    attachment: Option<Vec<u8>>,
    /// The mutation's stamps: a `reply_del`'s attachment is its in-band
    /// stamp, and every reply carries its Zenoh timestamp where it had one
    /// (S2).
    stamped: Stamped,
    at: Instant,
    /// A `freshness.v2` member's last confirmation (v2 §2.4): the more
    /// recent of its last mutation and the last heartbeat that vouched for
    /// it, which a snapshot's entry carries as its conf (core §7.5). `None`
    /// for any other. Beside the clock's reading, the instant it was made:
    /// more recent is by when the owner made it, whatever the clock read
    /// (core §4.3, "A collection's times", #1279), so a clock stepped back
    /// confirms behind the last confirmation. No reply carries it as a
    /// Zenoh timestamp: a per-key reply carries the mutation's, minted
    /// (S2). Read from the clock, it would order a reply after a step back
    /// before one from earlier.
    confirmed: Option<(Timestamp, Instant)>,
}

/// One covered interface's collections, as its heartbeats read them
/// (`freshness.v2` §2.4, core §7.5).
struct Book {
    layout: Arc<zenkey_model::heartbeat::Layout>,
    collections: Vec<Collection>,
}

/// One collection: its digest over its live members, each with its bit.
#[derive(Default)]
struct Collection {
    digest: zenkey_model::heartbeat::Digest,
    /// Base-relative key → (its stamp, whether it is vouched for).
    live: BTreeMap<String, (wire::Stamp, bool)>,
}

/// What a heartbeat vouched for: each member's key and the stamp it held,
/// so a confirmation never lands on a value put after it was read.
pub(crate) type Vouched = Vec<(String, wire::Stamp)>;

/// How many times [`Store::answer`] takes a snapshot's asof before it
/// answers with an entry above it (core §4.2, "Its asof", allows one).
const AS_OF_TAKES: usize = 4;

/// How many distinct selectors a [`Store`] counts the GETs of; a GET on a
/// selector past them is counted apart, as reaching no key.
const ASKED_SELECTORS: usize = 1024;

/// The page size an owner cuts its snapshots under when its deployment
/// sets none (core §4.2, "Pages"): §3.3's descriptor size, within
/// zenoh-pico's 4 KB fragment (§12).
pub const DEFAULT_PAGE_BYTES: usize = 1024;

/// One collection an owner's state queryable answers (core §4.2,
/// "Answering a state GET"; #977's E3): a `state` or `@state` resource of
/// an interface it exposes, with its members, as `ensure_state_server`
/// reads it from the contract.
pub(crate) struct Answered {
    /// `zk2/<system>/<service>/<iface>/<kind token>`: the queryable's root,
    /// which its template's chunks follow.
    pub(crate) root: String,
    pub(crate) template: zenkey_model::template::Template,
    /// Its members' keys as a pattern: each parameter `*`, a rest `**`.
    pub(crate) pattern: OwnedKeyExpr,
    /// Its snapshot key: the root, then the template's chunks before its
    /// first parameter. `None` for a template whose first chunk is a
    /// parameter, whose members are answered one by one.
    pub(crate) snapshot_key: Option<String>,
    /// Its index among the interface's resources of its kind token, in the
    /// canonical order (core §7.5).
    pub(crate) coll: u32,
    /// CH's tag: its type's (core §7.6), as its writers seal.
    pub(crate) tag: wire::Tag,
    /// A per-key resource (core §4.2): a state §4.3's table lists, answered
    /// with a reply per key, its Zenoh timestamp kept.
    pub(crate) per_key: bool,
    /// A collection with a horizon (`freshness.v2`): each live entry
    /// carries its confirmation.
    pub(crate) horizon: bool,
    /// The deployment epoch its times count from, in seconds (§7.6).
    pub(crate) epoch: i64,
    /// A desired resource of a revision that uses `desired.v2`: each GET
    /// of one of its members' keys is kept for
    /// [`crate::desired::Author::reads`] ([`Store::reads_of`]). No other
    /// resource's GETs are.
    pub(crate) reads: bool,
}

impl Answered {
    /// Whether `key` is one of its members' keys.
    fn holds(&self, key: &str) -> bool {
        key.strip_prefix(self.root.as_str())
            .and_then(|r| r.strip_prefix('/'))
            .is_some_and(|rest| {
                let chunks: Vec<&str> = rest.split('/').collect();
                self.template.matches(&chunks).is_some()
            })
    }
}

/// A time as a snapshot carries it (core §4.3, "Minting"): the instant of
/// `t`, to the millisecond, from the deployment epoch `epoch`; unknown
/// where it cannot be counted so.
fn snapshot_time(t: &Timestamp, epoch: i64) -> zenkey_model::collection::Time {
    let ms = t
        .get_time()
        .to_system_time()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| i128::try_from(d.as_millis()).unwrap_or(i128::MAX));
    zenkey_model::collection::Time::from_unix_ms(ms, epoch)
        .unwrap_or(zenkey_model::collection::Time::Unknown)
}

/// How many GETs of a concrete key a [`Store`] keeps for
/// [`Store::reads_of`].
const ASKED_READS: usize = 1024;

/// One state GET of one concrete key of a `desired.v2` desired resource,
/// as its author answered it (core §4.2, "A conditional read"; #986's J3):
/// what `desired.v2`'s scenarios observe of a target's read
/// ([`crate::desired::Author::reads`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asked {
    /// The held stamp the GET carried (core §7.5): `None` for a GET with
    /// no payload, and for one whose payload §7.5 refuses.
    pub held: Option<wire::Stamp>,
    /// Whether the owner answered with that stamp alone: the member's last
    /// mutation carries it. `false`: answered whole, by snapshot.
    pub unchanged: bool,
}

/// What a state GET of one concrete key asked, read once
/// ([`Store::held_answer`]).
struct Conditional {
    /// The held stamp that alone answers it (core §4.2), where one does.
    held: Option<wire::HeldStamp>,
    /// The GET as its author keeps it, for a `desired.v2` desired
    /// resource's member alone.
    asked: Option<Asked>,
}

/// The owner's state, as its queryables answer it (S2, S3).
pub struct Store {
    map: Mutex<HashMap<OwnedKeyExpr, Entry>>,
    window: Duration,
    /// The GETs answered, by their selector, at most [`ASKED_SELECTORS`]
    /// of them: what [`Store::asked_reaching`] counts (`desired.v1`'s
    /// scenarios §8, text 0.4).
    asked: Mutex<HashMap<OwnedKeyExpr, u64>>,
    /// The latest GETs answered of one concrete key of a `desired.v2`
    /// desired resource ([`Answered::reads`]), at most [`ASKED_READS`] of
    /// them, oldest first: what [`Store::reads_of`] lists (`desired.v2`'s
    /// scenarios, "What a section observes of a read"). A GET of any other
    /// resource is not kept. Taken with no other lock of the store's held.
    reads: Mutex<std::collections::VecDeque<(OwnedKeyExpr, Asked)>>,
    /// Each interface whose contract uses `freshness.v2`, by id: its
    /// collections as its heartbeats read them. Lock order: `map`, then
    /// this.
    books: Mutex<BTreeMap<String, Book>>,
    /// Each collection its state queryables answer (core §4.2), by the
    /// queryable's root.
    collections: Mutex<BTreeMap<String, Vec<Arc<Answered>>>>,
    /// The page size its snapshots are cut under (core §4.2, "Pages").
    page_bytes: usize,
}

impl Store {
    pub(crate) fn new(window: Duration, page_bytes: usize) -> Self {
        Self {
            map: Mutex::new(HashMap::new()),
            window,
            asked: Mutex::new(HashMap::new()),
            reads: Mutex::new(std::collections::VecDeque::new()),
            books: Mutex::new(BTreeMap::new()),
            collections: Mutex::new(BTreeMap::new()),
            page_bytes,
        }
    }

    /// Answers `collections` from now on, each on its queryable's root
    /// (core §4.2; #977's E3).
    pub(crate) fn answer_collections(&self, collections: Vec<Answered>) {
        let mut held = self.collections.lock().expect("not poisoned");
        for c in collections {
            held.entry(c.root.clone()).or_default().push(Arc::new(c));
        }
    }

    /// Keeps `layout`'s interface's collections from now on: its contract
    /// uses `freshness.v2` (v2 §2.4). Before any of its members is put.
    pub(crate) fn cover(&self, layout: Arc<zenkey_model::heartbeat::Layout>) {
        let n = layout.collections.len();
        self.books.lock().expect("not poisoned").insert(
            layout.iface.to_string(),
            Book {
                layout,
                collections: (0..n).map(|_| Collection::default()).collect(),
            },
        );
    }

    /// Whether `key` is a member of a collection a heartbeat covers.
    pub(crate) fn covers(&self, key: &str) -> bool {
        let books = self.books.lock().expect("not poisoned");
        Self::collection_in(&books, key).is_some()
    }

    fn collection_in<'b>(books: &'b BTreeMap<String, Book>, key: &str) -> Option<(&'b str, usize)> {
        let iface = key.split('/').nth(3)?;
        let (id, b) = books.get_key_value(iface)?;
        Some((id.as_str(), b.layout.collection_of(key)?))
    }

    /// A member's digest, in or out, and its bit: `old` the stamp of its
    /// live value before (`None` when it held none), `new` the live
    /// value's now (`None` after a delete).
    fn toggle(&self, key: &str, old: Option<wire::Stamp>, new: Option<(wire::Stamp, bool)>) {
        let mut books = self.books.lock().expect("not poisoned");
        let Some((iface, i)) = Self::collection_in(&books, key).map(|(a, i)| (a.to_owned(), i))
        else {
            return;
        };
        let c = &mut books.get_mut(&iface).expect("found").collections[i];
        if let Some(o) = old {
            c.digest.toggle(key, o);
        }
        match new {
            Some((stamp, vouched)) => {
                c.digest.toggle(key, stamp);
                c.live.insert(key.to_owned(), (stamp, vouched));
            }
            None => {
                c.live.remove(key);
            }
        }
    }

    /// Sets a covered member's bit (`freshness.v2` §2.4): it vouches for
    /// its value, or no longer does.
    pub(crate) fn vouch(&self, key: &str, on: bool) {
        let mut books = self.books.lock().expect("not poisoned");
        let Some((iface, i)) = Self::collection_in(&books, key).map(|(a, i)| (a.to_owned(), i))
        else {
            return;
        };
        if let Some(m) = books.get_mut(&iface).expect("found").collections[i]
            .live
            .get_mut(key)
        {
            m.1 = on;
        }
    }

    /// `iface`'s heartbeat body now (core §7.5): a section for each
    /// collection `exposed` marks, its digest and its members' bits in key
    /// order. Returns it with what it vouched for, or `None` for an
    /// interface it does not cover.
    pub(crate) fn heartbeat(
        &self,
        iface: &str,
        exposed: &[bool],
        time: zenkey_model::heartbeat::Time,
    ) -> Option<(zenkey_model::heartbeat::Heartbeat, Vouched)> {
        use zenkey_model::heartbeat::{Heartbeat, Members, Section};
        let books = self.books.lock().expect("not poisoned");
        let b = books.get(iface)?;
        let mut vouched = Vec::new();
        let sections = b
            .layout
            .collections
            .iter()
            .zip(&b.collections)
            .enumerate()
            .map(|(i, (layout, c))| {
                if !exposed.get(i).copied().unwrap_or(false) {
                    return None;
                }
                let bits: Vec<bool> = c.live.values().map(|(_, v)| *v).collect();
                for ((k, (stamp, _)), on) in c.live.iter().zip(&bits) {
                    if *on {
                        vouched.push((k.clone(), *stamp));
                    }
                }
                let members = if layout.is_templated() {
                    Members::templated(
                        bits.len() as u64,
                        bits.iter()
                            .enumerate()
                            .filter(|(_, on)| **on)
                            .map(|(r, _)| r as u64),
                    )
                } else {
                    Members::One {
                        vouched: bits.first().copied().unwrap_or(false),
                    }
                };
                Some(Section {
                    digest: c.digest,
                    members,
                })
            })
            .collect();
        Some((Heartbeat { time, sections }, vouched))
    }

    /// A heartbeat put at `at`, its time read at the instant `read`,
    /// vouched for `vouched`: each member still holding the stamp it was
    /// vouched for at is confirmed then, and its snapshot entries carry
    /// `at` as their conf (`freshness.v2` §2.4, core §7.5), unless a put
    /// confirmed it after `read`.
    /// `at` replaces a confirmation that reads later: the owner's clock
    /// stepped back (core §4.3, "A collection's times", #1279).
    pub(crate) fn confirm(&self, vouched: &Vouched, at: Timestamp, read: Instant) {
        let mut map = self.map.lock().expect("not poisoned");
        for (key, stamp) in vouched {
            let Ok(k) = OwnedKeyExpr::try_from(key.as_str()) else {
                continue;
            };
            if let Some(e) = map.get_mut(&k)
                && e.value.is_some()
                && e.stamped.stamp == *stamp
                && e.confirmed.is_none_or(|(_, made)| made <= read)
            {
                e.confirmed = Some((at, read));
            }
        }
    }

    /// How many GETs this store answered whose selector reaches `key`,
    /// whether or not it held a value for it: a lower bound once more than
    /// [`ASKED_SELECTORS`] selectors were asked.
    pub(crate) fn asked_reaching(&self, key: &zenoh::key_expr::keyexpr) -> u64 {
        self.asked
            .lock()
            .expect("not poisoned")
            .iter()
            .filter(|(s, _)| s.intersects(key))
            .map(|(_, n)| n)
            .sum()
    }

    /// The GETs of the one concrete key `key` this store answered, oldest
    /// first: the held stamp each carried and whether it was answered with
    /// that stamp alone. Kept for a `desired.v2` desired resource's keys
    /// alone, the latest [`ASKED_READS`] over every such key; empty for
    /// any other key.
    pub(crate) fn reads_of(&self, key: &zenoh::key_expr::keyexpr) -> Vec<Asked> {
        self.reads
            .lock()
            .expect("not poisoned")
            .iter()
            .filter(|(k, _)| &**k == key)
            .map(|(_, a)| *a)
            .collect()
    }

    /// How many GETs the store keeps, over every key.
    #[cfg(test)]
    pub(crate) fn reads_kept(&self) -> usize {
        self.reads.lock().expect("not poisoned").len()
    }

    /// Keeps one GET of `key`, a `desired.v2` desired resource's member's
    /// ([`Conditional::asked`]). The caller holds no other lock of the
    /// store's.
    fn note_read(&self, key: &zenoh::key_expr::keyexpr, asked: Asked) {
        let mut reads = self.reads.lock().expect("not poisoned");
        if reads.len() == ASKED_READS {
            reads.pop_front();
        }
        reads.push_back((key.to_owned(), asked));
    }

    /// Records a put. A covered member's (`freshness.v2`) is vouched for
    /// or not as `vouched` says, and confirmed at `confirmed`, the
    /// mutation's time (v2 §2.4).
    #[allow(clippy::too_many_arguments)]
    fn put(
        &self,
        key: &OwnedKeyExpr,
        bytes: Vec<u8>,
        encoding: Encoding,
        attachment: Option<Vec<u8>>,
        stamped: Stamped,
        vouched: bool,
        confirmed: Option<Timestamp>,
    ) {
        let now = Instant::now();
        let mut map = self.map.lock().expect("not poisoned");
        let old = map.insert(
            key.clone(),
            Entry {
                value: Some((bytes, encoding)),
                attachment,
                stamped,
                at: now,
                confirmed: confirmed.map(|t| (t, now)),
            },
        );
        let old = old.and_then(|e| e.value.is_some().then_some(e.stamped.stamp));
        self.toggle(key.as_str(), old, Some((stamped.stamp, vouched)));
    }

    /// A delete recorded `age` ago: its tombstone is answered for what is
    /// left of the window (S3), as a delete made then would be. No last
    /// confirmation is minted at a delete: a tombstone has none, so nothing
    /// would carry it (core §4.3's "Minting", 0.102; F-506).
    fn delete_aged(&self, key: &OwnedKeyExpr, stamped: Stamped, age: Duration) {
        let now = Instant::now();
        let mut map = self.map.lock().expect("not poisoned");
        let old = map.insert(
            key.clone(),
            Entry {
                value: None,
                attachment: None,
                stamped,
                at: now.checked_sub(age).unwrap_or(now),
                confirmed: None,
            },
        );
        let old = old.and_then(|e| e.value.is_some().then_some(e.stamped.stamp));
        self.toggle(key.as_str(), old, None);
    }

    /// Forgets the one key `key`, its value or its tombstone: a member its
    /// instance holds no longer, with nothing put or deleted (`alarms.v2`
    /// §2.9, a resolved record at a re-mint).
    pub(crate) fn forget(&self, key: &str) {
        let mut map = self.map.lock().expect("not poisoned");
        let Some(k) = map.keys().find(|k| k.as_str() == key).cloned() else {
            return;
        };
        let old = map
            .remove(&k)
            .and_then(|e| e.value.is_some().then_some(e.stamped.stamp));
        self.toggle(key, old, None);
    }

    /// Forgets every key under `prefix`, values and tombstones: a governed
    /// interface's state once its instance steps down (`redundancy.v1`
    /// §2.9), so that a later takeover answers only what it puts again
    /// (§2.6).
    pub(crate) fn forget_prefix(&self, prefix: &str) {
        let mut map = self.map.lock().expect("not poisoned");
        let gone: Vec<(String, Option<wire::Stamp>)> = map
            .iter()
            .filter(|(k, _)| k.as_str().starts_with(prefix))
            .map(|(k, e)| {
                (
                    k.as_str().to_owned(),
                    e.value.is_some().then_some(e.stamped.stamp),
                )
            })
            .collect();
        map.retain(|k, _| !k.as_str().starts_with(prefix));
        for (k, old) in gone {
            self.toggle(&k, old, None);
        }
    }

    /// Answers a query on the state queryable over `root`
    /// (`zk2/<system>/<service>/<iface>/<kind token>`), per collection (core
    /// §4.2, "Answering a state GET"; #977's E3). Tombstones older than the
    /// window are forgotten first (S3).
    ///
    /// - **A per-key resource**: each member the selector reaches, live
    ///   with the bytes it put, its envelope included, or deleted within the
    ///   window with a `reply_del` whose attachment is the deletion's
    ///   envelope, each with the mutation's Zenoh timestamp where it carried
    ///   one (S2, S3).
    /// - **A collection read**, a selector that includes the snapshot key
    ///   followed by `/**`: the collection's snapshot on its snapshot key,
    ///   cut into pages of the store's page size (§7.5).
    /// - **A member read**: each member reached, a snapshot of it alone on
    ///   its own key; a concrete key at no member, a snapshot of no entry
    ///   there.
    ///
    /// - **A conditional read** (core 0.110): a member read of one concrete
    ///   key whose payload carries a held stamp, where the member's last
    ///   mutation carries exactly that stamp, is answered with the held
    ///   stamp alone, one reply on the member's key
    ///   ([`Store::held_answer`]). Every other GET is answered as one with
    ///   no payload.
    ///
    /// A snapshot is under `minter`'s run and asof ([`Minter::as_of`]), at
    /// a time minted as it is built. Each live entry of a collection with a
    /// horizon carries its confirmation: 1 while its bit is set, else 2 with
    /// its last confirmation (`freshness.v2` §2.4). A key under `root` that
    /// is no exposed collection's member is not answered: S2 answers a GET
    /// per collection, and its old per-key reply went with #977's E4.
    pub(crate) fn answer(&self, q: &Query, minter: &Minter, root: &str) {
        {
            let mut asked = self.asked.lock().expect("not poisoned");
            let selector: &zenoh::key_expr::keyexpr = q.key_expr();
            if let Some(n) = asked.get_mut(selector) {
                *n += 1;
            } else if asked.len() < ASKED_SELECTORS {
                asked.insert(selector.to_owned(), 1);
            }
        }
        let collections = self
            .collections
            .lock()
            .expect("not poisoned")
            .get(root)
            .cloned()
            .unwrap_or_default();
        let qk: &zenoh::key_expr::keyexpr = q.key_expr();
        let reached: Vec<&Answered> = collections
            .iter()
            .map(AsRef::as_ref)
            .filter(|c| qk.intersects(&c.pattern))
            .collect();
        let under_root = |k: &OwnedKeyExpr| {
            k.as_str()
                .strip_prefix(root)
                .is_some_and(|r| r.starts_with('/'))
        };
        // The run and asof first, then the store read: every mutation at or
        // below asof is in the map by then, or a later one of its member.
        // A mutation recorded between the two shows above asof, and the
        // GET's snapshots are then of no one instant (`health.v2` §2.2,
        // "One instant"): the mark is taken again while one shows, a few
        // times, since a writer may always be faster.
        let by_snapshot = reached.iter().any(|c| !c.per_key);
        let window = self.window;
        let take = || {
            let mut takes = 0;
            loop {
                let mark = by_snapshot.then(|| minter.as_of());
                let mut map = self.map.lock().expect("not poisoned");
                takes += 1;
                let above = mark.is_some_and(|m| {
                    map.iter().any(|(k, e)| {
                        let s = e.stamped.stamp;
                        under_root(k) && s.run == m.run && s.seq.get() > m.seq.get()
                    })
                });
                if !above || takes >= AS_OF_TAKES {
                    map.retain(|_, e| e.value.is_some() || e.at.elapsed() <= window);
                    break (mark, map);
                }
            }
        };
        let (mut mark, mut map) = take();
        // A conditional read (core 0.110 §4.2): the held stamp alone, where
        // the member's last mutation carries exactly the stamp the GET
        // names. Every other GET is answered whole, below.
        let Conditional { held, asked } = Self::held_answer(q, &collections, &map);
        let unchanged = |held: wire::HeldStamp| {
            let _ = q
                .reply(qk.to_owned(), held.write())
                .encoding(Encoding::ZENOH_BYTES)
                .wait();
        };
        if let Some(asked) = asked {
            // A `desired.v2` desired resource's GET is kept for its author
            // (`Author::reads`), before its answer goes, and under no other
            // lock of the store's: the decision is made, and a whole
            // answer takes its mark and reads the map again, so its
            // snapshots are still of one instant.
            drop(map);
            self.note_read(qk, asked);
            if let Some(held) = held {
                return unchanged(held);
            }
            (mark, map) = take();
        } else if let Some(held) = held {
            return unchanged(held);
        }
        // Per key: a per-key resource's members alone (#977's E4).
        for (key, e) in map.iter() {
            if !under_root(key) || !qk.intersects(key) {
                continue;
            }
            let of = collections.iter().find(|c| c.holds(key.as_str()));
            if !of.is_some_and(|c| c.per_key) {
                continue;
            }
            let _ = match &e.value {
                Some((bytes, enc)) => q
                    .reply(key.clone(), bytes.clone())
                    .encoding(enc.clone())
                    .attachment(e.attachment.clone())
                    .timestamp(e.stamped.time)
                    .wait(),
                None => q
                    .reply_del(key.clone())
                    .attachment(e.stamped.delete_attachment())
                    .timestamp(e.stamped.time)
                    .wait(),
            };
        }
        let Some(mark) = mark else { return };
        let books = self.books.lock().expect("not poisoned");
        for c in reached.iter().filter(|c| !c.per_key) {
            let members: Vec<(&OwnedKeyExpr, &Entry)> =
                map.iter().filter(|(k, _)| c.holds(k.as_str())).collect();
            let snapshot = |key: &str, members: &[(&OwnedKeyExpr, &Entry)]| {
                self.snapshot(c, &books, minter, mark, key, members)
            };
            let collection_read = c.snapshot_key.as_deref().filter(|sk| {
                zenoh::key_expr::KeyExpr::try_from(format!("{sk}/**"))
                    .is_ok_and(|whole| qk.includes(&whole))
            });
            if let Some(sk) = collection_read {
                self.reply_pages(q, sk, &snapshot(sk, &members));
                continue;
            }
            let mut at_asked = false;
            for m in members.iter().filter(|(k, _)| qk.intersects(k)) {
                at_asked |= m.0.as_str() == qk.as_str();
                self.reply_pages(q, m.0.as_str(), &snapshot(m.0.as_str(), &[*m]));
            }
            // A concrete member read at no member: the owner's word that it
            // had no value as of asof.
            if !at_asked && !qk.is_wild() && c.holds(qk.as_str()) {
                self.reply_pages(q, qk.as_str(), &snapshot(qk.as_str(), &[]));
            }
        }
    }

    /// The held stamp that alone answers `q`, a conditional read (core
    /// 0.110 §4.2, "A conditional read"; #986's J1), or `None` where the
    /// owner answers whole: [`zenkey_model::collection::answers_held`] over
    /// the query's payload and `Encoding`, and the stamp a snapshot would
    /// list for the member at the query's one concrete key, its last put's
    /// or its delete's within the window (`map` holds no older tombstone
    /// by now).
    ///
    /// The SHOULD is followed wherever it applies. Whole, as the MUST NOT
    /// says: a wildcard selector (a collection read among them), a key of a
    /// per-key resource, a key no exposed collection holds (not answered
    /// at all), no member held, another stamp, and a payload §7.5 refuses,
    /// another `Encoding` among them. A live member whose bytes are no
    /// envelope is listed by no snapshot, so it answers no held stamp.
    ///
    /// The payload is parsed once, here: [`Conditional::asked`] is what a
    /// GET of a `desired.v2` desired resource's member carried and how it
    /// was answered, for its author ([`Store::reads_of`]), and `None` for
    /// a GET of any other resource, which is not kept.
    fn held_answer(
        q: &Query,
        collections: &[Arc<Answered>],
        map: &HashMap<OwnedKeyExpr, Entry>,
    ) -> Conditional {
        use zenkey_model::collection::{StateRead, answers_carried};
        let none = Conditional {
            held: None,
            asked: None,
        };
        let qk: &zenoh::key_expr::keyexpr = q.key_expr();
        if qk.is_wild() {
            return none;
        }
        let Some(of) = collections.iter().find(|c| c.holds(qk.as_str())) else {
            return none;
        };
        let payload = q.payload().map(|p| p.to_bytes());
        if payload.is_none() && !of.reads {
            return none;
        }
        let read = if of.per_key {
            StateRead::PerKey
        } else {
            StateRead::Member
        };
        let encoding = q
            .encoding()
            .map_or_else(|| wire::ENCODING.to_owned(), ToString::to_string);
        let carried = wire::read_get(&encoding, payload.as_deref()).ok().flatten();
        let last = map
            .get(qk)
            .filter(|e| match &e.value {
                Some((bytes, _)) => wire::Envelope::parse(bytes).is_ok(),
                None => true,
            })
            .map(|e| e.stamped.stamp);
        let held = answers_carried(read, carried, last);
        Conditional {
            held,
            asked: of.reads.then_some(Asked {
                held: carried.map(|h| h.stamp),
                unchanged: held.is_some(),
            }),
        }
    }

    /// The snapshot of `c` on `key`, the snapshot key or a member's, of
    /// `members` (core §4.2, "What a snapshot lists"; §7.5): each id the
    /// member's key below `key`, each entry under its own run where it is
    /// not `mark`'s.
    fn snapshot(
        &self,
        c: &Answered,
        books: &BTreeMap<String, Book>,
        minter: &Minter,
        mark: wire::Stamp,
        key: &str,
        members: &[(&OwnedKeyExpr, &Entry)],
    ) -> zenkey_model::collection::Snapshot {
        use zenkey_model::collection::{Confirmation, Entry as Live, Snapshot, Tombstone};
        let id_of = |k: &str| {
            k.strip_prefix(key)
                .map(|r| r.strip_prefix('/').unwrap_or(r).to_owned())
                .unwrap_or_default()
        };
        let own = |run: wire::Run| (run != mark.run).then_some(run);
        let mut live = Vec::new();
        let mut tombs = Vec::new();
        for (k, e) in members {
            let stamp = e.stamped.stamp;
            match &e.value {
                Some((bytes, _)) => {
                    let Ok(env) = wire::Envelope::parse(bytes) else {
                        continue;
                    };
                    let confirmation = if c.horizon {
                        let vouched = Self::collection_in(books, k.as_str())
                            .and_then(|(iface, i)| {
                                books.get(iface)?.collections[i].live.get(k.as_str())
                            })
                            .is_some_and(|(_, on)| *on);
                        if vouched {
                            Confirmation::AtTime
                        } else {
                            Confirmation::At(
                                e.confirmed
                                    .as_ref()
                                    .map_or(zenkey_model::collection::Time::Unknown, |(t, _)| {
                                        snapshot_time(t, c.epoch)
                                    }),
                            )
                        }
                    } else {
                        Confirmation::None
                    };
                    live.push(Live {
                        id: id_of(k.as_str()),
                        run: own(stamp.run),
                        seq: stamp.seq,
                        confirmation,
                        record: env.record.to_vec(),
                    });
                }
                None => tombs.push(Tombstone {
                    id: id_of(k.as_str()),
                    run: own(stamp.run),
                    seq: stamp.seq,
                }),
            }
        }
        live.sort_by(|a, b| a.id.as_bytes().cmp(b.id.as_bytes()));
        tombs.sort_by(|a, b| a.id.as_bytes().cmp(b.id.as_bytes()));
        Snapshot {
            tag: c.tag,
            run: mark.run,
            asof: mark.seq,
            time: snapshot_time(&minter.now(), c.epoch),
            coll: c.coll,
            live,
            tombs,
        }
    }

    /// Replies `snapshot`'s pages on `key`, cut under the page size (core
    /// §7.5, "Pages"), each a GET reply of Encoding `zenoh/bytes` with no
    /// Zenoh timestamp. One the writer refuses is logged, never sent.
    fn reply_pages(&self, q: &Query, key: &str, snapshot: &zenkey_model::collection::Snapshot) {
        let pages = match snapshot.paginate(self.page_bytes) {
            Ok(p) => p,
            Err(r) => {
                tracing::warn!(
                    key,
                    refusal = r.token(),
                    "a snapshot its writer refuses is not sent (core §7.5)"
                );
                return;
            }
        };
        for p in pages {
            match p.write() {
                Ok(bytes) => {
                    let _ = q
                        .reply(key.to_owned(), bytes)
                        .encoding(Encoding::ZENOH_BYTES)
                        .wait();
                }
                Err(r) => {
                    tracing::warn!(
                        key,
                        refusal = r.token(),
                        "a page its writer refuses is not sent (core §7.5)"
                    );
                    return;
                }
            }
        }
    }
}

/// What a member's writer last put, for its refresher.
struct Held {
    /// The record and attachment of the last put, kept only when the
    /// resource has a horizon above 0; `None` after a delete. A re-put
    /// seals the record under a new stamp (§4.2, "A re-put is a mutation").
    value: Option<(Vec<u8>, Option<Vec<u8>>)>,
    /// When the last put went out (a change or a re-put), or when a re-put
    /// the clock guard held was last tried.
    at: tokio::time::Instant,
}

/// One member's writer state, shared with its refresher. Puts take `held`
/// for their whole mint-record-publish, so a re-put never overtakes a
/// change with an older value.
struct Member {
    held: tokio::sync::Mutex<Held>,
    /// [`StateWriter::set_refresh`].
    refresh: AtomicBool,
    /// A put, a delete, or the refresh switched: the refresher looks again.
    wake: tokio::sync::Notify,
}

/// A governed interface's state member forgets its value when its instance
/// steps down (`redundancy.v1` §2.9): nothing is re-put, and a later
/// takeover starts from what the application puts (§2.6).
impl crate::gate::Slot for Member {
    fn expose(&self) -> crate::call::BoxFuture<'_, Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn unexpose(&self) -> crate::call::BoxFuture<'_, Result<()>> {
        Box::pin(async move {
            self.held.lock().await.value = None;
            Ok(())
        })
    }
}

/// Everything the refresher of one member needs.
struct Refresher {
    member: Arc<Member>,
    writer: Arc<Writer>,
    store: Arc<Store>,
    minter: Arc<Minter>,
    key: OwnedKeyExpr,
    period: Duration,
    closed: tokio::sync::watch::Receiver<bool>,
}

impl Refresher {
    /// Re-puts the member whenever `period` passes without a put
    /// (`freshness.v1` §2.4), until the service closes.
    async fn run(mut self) {
        loop {
            if *self.closed.borrow() {
                return;
            }
            let due = {
                let h = self.member.held.lock().await;
                (self.member.refresh.load(Ordering::Relaxed) && h.value.is_some()).then_some(h.at)
            };
            let period = self.period;
            let sleep = async move {
                let Some(at) = due else {
                    return std::future::pending::<()>().await;
                };
                loop {
                    let elapsed = at.elapsed();
                    if elapsed >= period {
                        return;
                    }
                    tokio::time::sleep((period - elapsed).min(STEP)).await;
                }
            };
            tokio::select! {
                () = sleep => {}
                () = self.member.wake.notified() => continue,
                changed = self.closed.changed() => {
                    if changed.is_err() {
                        return;
                    }
                    continue;
                }
            }
            self.once().await;
        }
    }

    /// One re-put, if it is still due, and only while its governed
    /// interface serves (`redundancy.v1` §2.4).
    async fn once(&self) {
        let Ok(admitted) = self.writer.serving().await else {
            return;
        };
        let mut h = self.member.held.lock().await;
        if *self.closed.borrow()
            || !self.member.refresh.load(Ordering::Relaxed)
            || h.at.elapsed() < self.period
        {
            return;
        }
        let Some((record, attachment)) = h.value.clone() else {
            return;
        };
        match self.minter.mint_recorded(self.writer.is_stamped()) {
            Ok(stamped) => {
                let bytes = stamped.seal_tagged(self.writer.tag(), &record);
                self.store.put(
                    &self.key,
                    bytes.clone(),
                    self.writer.encoding().clone(),
                    attachment.clone(),
                    stamped,
                    true,
                    None,
                );
                self.minter.settle(stamped.stamp);
                h.at = tokio::time::Instant::now();
                if let Err(e) = self
                    .writer
                    .put_stamped(&admitted, bytes.into(), attachment.map(Into::into), stamped)
                    .await
                {
                    tracing::warn!(key = %self.key, "freshness.v1: a re-put failed: {e}");
                }
            }
            Err(_) => {
                // §4.3, freshness.v1 §2.10: the clock guard holds a re-put,
                // which carries a Zenoh timestamp, so the member goes stale
                // by design. Try again shortly.
                let retry = HELD_RETRY.min(self.period);
                let now = tokio::time::Instant::now();
                h.at = now.checked_sub(self.period - retry).unwrap_or(now);
            }
        }
    }
}

/// A writer on one state member: every put and delete stamped by the owner
/// (S1), recorded for the owner's GET answers (S2), then published.
///
/// On a resource whose contract declares `freshness.ttl_s` above 0, it
/// re-puts the member's value unchanged whenever ttl/2 passes without a
/// put (the module doc's refresher). Dropping it stops that. Under
/// `freshness.v2` it re-puts nothing: its owner's heartbeat vouches for
/// the member while [`StateWriter::set_vouched`] leaves its bit set.
///
/// Made by its service, it keeps the resource's budget (core §2.7, #741):
/// a put of a key without a value while the live members are at the bound
/// is refused, [`Error::Budget`], nothing stored or published; a put to a
/// live key adds no member, and a delete frees one.
///
/// On a metric resource it holds its puts to `telemetry.v1` as
/// [`Writer`] does ([`crate::telemetry`]), [`Error::Telemetry`] before
/// anything is minted, stored or published. A re-put is the value last
/// put, unchanged, its epoch the one it was put in; a delete forgets no
/// last value (the module doc's).
pub struct StateWriter {
    writer: Arc<Writer>,
    key: OwnedKeyExpr,
    store: Arc<Store>,
    minter: Arc<Minter>,
    member: Arc<Member>,
    /// The refresher's period: [`REFRESH_LEAD`] of ttl/2.
    period: Option<Duration>,
    /// [`REFRESH_LEAD`] of ttl/2 whoever confirms the member: the
    /// refresher, or under `freshness.v2` its owner's heartbeat.
    confirm: Option<Duration>,
    refresher: Option<tokio::task::JoinHandle<()>>,
    /// Whether it keeps its last value: a horizon above 0, so a re-put
    /// ([`StateWriter::reput`]) can put it again.
    keep: bool,
    /// Whether a heartbeat vouches for the member (`freshness.v2` §2.4):
    /// its contract uses the profile, and the resource is a collection.
    covered: bool,
}

impl Drop for StateWriter {
    fn drop(&mut self) {
        if let Some(t) = self.refresher.take() {
            t.abort();
        }
    }
}

impl StateWriter {
    pub(crate) fn new(
        writer: Writer,
        store: Arc<Store>,
        minter: Arc<Minter>,
        horizon: &Horizon,
        closed: tokio::sync::watch::Receiver<bool>,
    ) -> Self {
        let key = writer.key_expr().clone().into_owned();
        let key = OwnedKeyExpr::from(key);
        let writer = Arc::new(writer);
        let member = Arc::new(Member {
            held: tokio::sync::Mutex::new(Held {
                value: None,
                at: tokio::time::Instant::now(),
            }),
            refresh: AtomicBool::new(true),
            wake: tokio::sync::Notify::new(),
        });
        if let Some(g) = writer.gate() {
            g.hold(Arc::downgrade(&member) as std::sync::Weak<dyn crate::gate::Slot>);
        }
        // freshness.v2 §2.4: a member a heartbeat covers is never re-put.
        let covered = store.covers(key.as_str());
        let keep = horizon.refresh_bound().is_some();
        let confirm = horizon
            .refresh_bound()
            .map(|b| b.mul_f64(REFRESH_LEAD))
            .filter(|p| !p.is_zero());
        let period = confirm.filter(|_| !covered);
        let refresher = period.and_then(|period| {
            let Ok(rt) = tokio::runtime::Handle::try_current() else {
                tracing::warn!(
                    key = %key,
                    "freshness.v1: no tokio runtime here, so this member is not re-put"
                );
                return None;
            };
            Some(
                rt.spawn(
                    Refresher {
                        member: Arc::clone(&member),
                        writer: Arc::clone(&writer),
                        store: Arc::clone(&store),
                        minter: Arc::clone(&minter),
                        key: key.clone(),
                        period,
                        closed,
                    }
                    .run(),
                ),
            )
        });
        Self {
            writer,
            key,
            store,
            minter,
            member,
            period,
            confirm,
            refresher,
            keep,
            covered,
        }
    }

    /// A write's stamps (S1), from [`Minter::mint_state`]. Where the clock
    /// guard holds the write of a covered member, its bit is cleared until
    /// a write of it goes through (`freshness.v2` §2.10, F-461): only a
    /// session that stamps every write, a `redundancy.v1` candidate's (core
    /// §8.2), has such a write held, and the heartbeat that goes on must
    /// not vouch for the value the owner asked to replace or delete. The
    /// next put that goes through sets the bit as
    /// [`StateWriter::set_vouched`] left it, and so does that call itself.
    fn mint(&self) -> Result<Stamped> {
        let minted = self.minter.mint_recorded(self.writer.is_stamped());
        if self.covered && matches!(minted, Err(Error::ClockAhead)) {
            self.store.vouch(self.key.as_str(), false);
        }
        minted
    }

    /// A covered member's last confirmation from a mutation stamped so
    /// (`freshness.v2` §2.4): the mutation's own Zenoh timestamp where it
    /// set one, else the owner's clock now, as it reads it, not minted
    /// (core §4.3, "A collection's times", #1279). `None` for a member no
    /// heartbeat covers. Its snapshot entries carry it, never a reply's
    /// Zenoh timestamp, which is the mutation's (S2).
    fn confirmed_at(&self, stamped: &Stamped) -> Option<Timestamp> {
        self.covered
            .then(|| stamped.time.unwrap_or_else(|| self.minter.now()))
    }

    /// The member's key expression.
    #[must_use]
    pub fn key_expr(&self) -> &OwnedKeyExpr {
        &self.key
    }

    /// The underlying writer (QoS, `Encoding`, the zenoh publisher).
    #[must_use]
    pub fn writer(&self) -> &Writer {
        &self.writer
    }

    /// How often the member is re-put without a change (`freshness.v1`
    /// §2.4): [`REFRESH_LEAD`] of ttl/2, or `None` when the resource
    /// declares no horizon above 0.
    #[must_use]
    pub fn refresh_period(&self) -> Option<Duration> {
        self.period.filter(|_| self.refresher.is_some())
    }

    /// The longest a member goes unconfirmed while it is vouched for
    /// (`freshness.v1` and `freshness.v2` §2.4): [`REFRESH_LEAD`] of ttl/2.
    /// Under `freshness.v1` it is the refresher's period. Under
    /// `freshness.v2` the member's heartbeat beats at most that far apart,
    /// at its interface's shortest horizon. `None` for a member with no
    /// horizon above 0, or one under `freshness.v1` with no runtime to
    /// re-put it.
    #[must_use]
    pub fn confirm_period(&self) -> Option<Duration> {
        if self.covered {
            self.confirm
        } else {
            self.refresh_period()
        }
    }

    /// Whether the member is re-put now: it has a horizon above 0, and
    /// [`StateWriter::set_refresh`] has not turned it off.
    #[must_use]
    pub fn is_refreshing(&self) -> bool {
        self.refresh_period().is_some() && self.member.refresh.load(Ordering::Relaxed)
    }

    /// Turns the re-puts off, or back on (`freshness.v1` §2.4, "only a value
    /// it holds current"). An owner that can no longer vouch for the value,
    /// because the source it reports went away, turns them off and lets the
    /// member go stale, rather than confirming a value it does not know to
    /// be current. Turned back on, a member whose interval has run out is
    /// re-put at once. Under `freshness.v2` it is the member's bit:
    /// [`StateWriter::set_vouched`].
    pub fn set_refresh(&self, on: bool) {
        self.set_vouched(on);
    }

    /// Vouches for the member's value, or stops (`freshness.v1` and
    /// `freshness.v2` §2.4, "only a value it holds current"). Under
    /// `freshness.v2` it is the member's bit in its owner's heartbeat: set,
    /// each heartbeat confirms the value; clear, none does, and the member
    /// goes stale from its last confirmation. Under `freshness.v1` it
    /// turns the re-puts on and off ([`StateWriter::set_refresh`]): one
    /// switch, which the refresher reads alone, the store's bit being kept
    /// only for a member a heartbeat covers. On by default, and kept
    /// across puts. A write of a covered member that the clock guard holds
    /// clears its bit, not this switch, until a write of it goes through
    /// (`freshness.v2` §2.10).
    pub fn set_vouched(&self, on: bool) {
        self.member.refresh.store(on, Ordering::Relaxed);
        self.store.vouch(self.key.as_str(), on);
        self.member.wake.notify_one();
    }

    /// The switch [`StateWriter::set_vouched`] set: under `freshness.v2`,
    /// whether the member's bit is set in its owner's heartbeats; under
    /// `freshness.v1`, whether its re-puts are on (the refresher reads this
    /// switch alone, [`StateWriter::is_refreshing`]). On a resource with no
    /// horizon above 0 it vouches for nothing either way.
    #[must_use]
    pub fn is_vouched(&self) -> bool {
        self.member.refresh.load(Ordering::Relaxed)
    }

    /// Whether a heartbeat confirms the member (`freshness.v2` §2.4): its
    /// contract uses the profile, and its resource is a collection.
    #[must_use]
    pub fn is_covered(&self) -> bool {
        self.covered
    }

    /// Puts a value (already in the contract's type), its record sealed in
    /// §7.5's envelope under the owner's stamps (S1). Returns them.
    pub async fn put(&self, payload: impl Into<ZBytes>) -> Result<Stamped> {
        self.put_with(payload, None::<ZBytes>).await
    }

    /// [`StateWriter::put`] with an attachment, encoded per the contract's
    /// `attachment` type and `attachment_encoding` (§2.3, §7.2; #698). The
    /// owner's GET answers carry it with the value (S2).
    pub async fn put_with(
        &self,
        payload: impl Into<ZBytes>,
        attachment: Option<impl Into<ZBytes>>,
    ) -> Result<Stamped> {
        // redundancy.v1 §2.4: a standby writes nothing of the interface.
        let admitted = self.writer.serving().await?;
        let mut held = self.member.held.lock().await;
        // telemetry.v1 (#819): a metric sample is checked before anything
        // is minted, stored or published, its epoch written in.
        let (payload, attachment, pending) = self
            .writer
            .meter(payload.into(), attachment.map(Into::into))
            .await?;
        // Core §7.6 (#979): a packed record its layout refuses is refused
        // before anything is minted, stored or published.
        self.writer.admit_record(&payload.to_bytes())?;
        let stamped = self.mint()?;
        // §2.7 (#741): a new live member at the bound is refused, nothing
        // stored or published. After the mint, so a stopped clock never
        // leaves a member counted live without a value. Its seq is never
        // recorded, so it holds no snapshot's asof back.
        if let Err(e) = self.writer.admit() {
            self.minter.settle(stamped.stamp);
            return Err(e);
        }
        let record = payload.to_bytes().into_owned();
        let bytes = stamped.seal_tagged(self.writer.tag(), &record);
        let kept = attachment.as_ref().map(|a| a.to_bytes().into_owned());
        if self.keep {
            held.value = Some((record, kept.clone()));
        }
        held.at = tokio::time::Instant::now();
        self.store.put(
            &self.key,
            bytes.clone(),
            self.writer.encoding().clone(),
            kept,
            stamped,
            self.is_vouched(),
            self.confirmed_at(&stamped),
        );
        self.minter.settle(stamped.stamp);
        let sent = self
            .writer
            .put_stamped(&admitted, bytes.into(), attachment, stamped)
            .await;
        drop(held);
        self.member.wake.notify_one();
        sent?;
        if let Some(p) = pending {
            p.commit();
        }
        Ok(stamped)
    }

    /// Puts `payload`, a put's payload already sealed in §7.5's envelope
    /// under `stamp` by a profile's model, which minted the seq through
    /// [`Minter`] (`config.v2`, #985 G2: the owner writes what its model's
    /// output says, byte for byte). Otherwise as [`StateWriter::put`]: the
    /// record checked by its layout, the budget, the store, and a Zenoh
    /// timestamp only where the writer stamps, which the clock guard holds.
    pub(crate) async fn put_sealed(&self, stamp: wire::Stamp, payload: Vec<u8>) -> Result<Stamped> {
        // Its seq was pending since the model minted it (Minter::mint_seq):
        // recorded or refused, it is settled here.
        let put = self.put_sealed_at(stamp, payload).await;
        self.minter.settle(stamp);
        put
    }

    async fn put_sealed_at(&self, stamp: wire::Stamp, payload: Vec<u8>) -> Result<Stamped> {
        let admitted = self.writer.serving().await?;
        let mut held = self.member.held.lock().await;
        let record = wire::Envelope::parse(&payload)
            .map_err(|r| Error::Payload(format!("not a put's envelope: {}", r.reason())))?
            .record
            .to_vec();
        self.writer.admit_record(&record)?;
        let timed = self.writer.is_stamped();
        if timed && self.minter.is_ahead() {
            if self.covered {
                self.store.vouch(self.key.as_str(), false);
            }
            return Err(Error::ClockAhead);
        }
        let stamped = Stamped {
            stamp,
            time: timed.then(|| self.minter.time()),
        };
        self.writer.admit()?;
        if self.keep {
            held.value = Some((record, None));
        }
        held.at = tokio::time::Instant::now();
        self.store.put(
            &self.key,
            payload.clone(),
            self.writer.encoding().clone(),
            None,
            stamped,
            self.is_vouched(),
            self.confirmed_at(&stamped),
        );
        let sent = self
            .writer
            .put_stamped(&admitted, payload.into(), None, stamped)
            .await;
        drop(held);
        self.member.wake.notify_one();
        sent?;
        Ok(stamped)
    }

    /// The resource's `telemetry.v1` declaration, when it is a metric
    /// resource whose puts this writer checks ([`crate::telemetry`]).
    #[must_use]
    pub fn telemetry(&self) -> Option<&zenkey_model::telemetry::Declared> {
        self.writer.telemetry()
    }

    /// The tag CH carries on its records: its packed type's (core §7.6),
    /// else 0.
    #[must_use]
    pub fn tag(&self) -> wire::Tag {
        self.writer.tag()
    }

    /// The deployment epoch its packed records' `time` fields count from,
    /// in seconds (core §7.6, §8.6).
    #[must_use]
    pub fn deployment_epoch(&self) -> i64 {
        self.writer.deployment_epoch()
    }

    /// Re-puts the member's current value now, unchanged, under a fresh
    /// stamp: a confirmation out of turn (`alarms.v1` §2.9's re-mint). It
    /// takes the value under the member's lock, so it never puts an older
    /// value over a newer one. `None`, nothing put, when the writer keeps no
    /// value: after a delete, or on a resource with no horizon above 0.
    pub(crate) async fn reput(&self) -> Result<Option<Stamped>> {
        let admitted = self.writer.serving().await?;
        let mut held = self.member.held.lock().await;
        let Some((record, attachment)) = held.value.clone() else {
            return Ok(None);
        };
        let stamped = self.mint()?;
        let bytes = stamped.seal_tagged(self.writer.tag(), &record);
        self.store.put(
            &self.key,
            bytes.clone(),
            self.writer.encoding().clone(),
            attachment.clone(),
            stamped,
            self.is_vouched(),
            self.confirmed_at(&stamped),
        );
        self.minter.settle(stamped.stamp);
        held.at = tokio::time::Instant::now();
        let sent = self
            .writer
            .put_stamped(&admitted, bytes.into(), attachment.map(Into::into), stamped)
            .await;
        drop(held);
        self.member.wake.notify_one();
        sent?;
        Ok(Some(stamped))
    }

    /// Puts a value of a JSON Schema type, encoded as the contract says.
    pub async fn put_value<T: Serialize>(&self, value: &T) -> Result<Stamped> {
        let bytes = self.writer.encode(value)?;
        self.put(bytes).await
    }

    /// Deletes the member, its attachment §7.5's delete envelope under the
    /// owner's stamps (S1); GETs within the window answer it with
    /// `reply_del` carrying them (S2, S3).
    pub async fn delete(&self) -> Result<Stamped> {
        self.delete_aged(Duration::ZERO).await
    }

    /// [`StateWriter::delete`] of a delete first made `age` ago, made again
    /// by a new instance (`desired.v1` §2.11): fresh stamps, and its
    /// tombstone answered for what is left of the window (S3), not a window
    /// more.
    pub(crate) async fn delete_aged(&self, age: Duration) -> Result<Stamped> {
        let admitted = self.writer.serving().await?;
        let mut held = self.member.held.lock().await;
        let stamped = self.mint()?;
        // A deleted member is not re-put (`freshness.v1` §2.4).
        held.value = None;
        held.at = tokio::time::Instant::now();
        self.store.delete_aged(&self.key, stamped, age);
        self.minter.settle(stamped.stamp);
        // §2.7: a deleted key is not live, so it frees a member.
        self.writer.release();
        let sent = self.writer.delete_stamped(&admitted, stamped).await;
        drop(held);
        self.member.wake.notify_one();
        sent?;
        Ok(stamped)
    }
}

/// One key of an owner's answer: current state (S6).
#[derive(Debug, Clone)]
pub enum Current {
    /// The key's value, as the owner holds it now.
    Value { key: String, sample: Box<Sample> },
    /// Deleted within the window, with the deletion's stamp.
    Deleted {
        key: String,
        timestamp: Option<Timestamp>,
    },
}

impl Current {
    #[must_use]
    pub fn key(&self) -> &str {
        match self {
            Self::Value { key, .. } | Self::Deleted { key, .. } => key,
        }
    }

    #[must_use]
    pub fn timestamp(&self) -> Option<Timestamp> {
        match self {
            Self::Value { sample, .. } => sample.timestamp().copied(),
            Self::Deleted { timestamp, .. } => *timestamp,
        }
    }

    /// The id of the clock that stamped it: on a resource core §4.3's table
    /// lists, the owner's session's zid when S1 holds; elsewhere a
    /// router's, the reader's own, or none. What a reader's clock trust is
    /// against (`freshness.v1` §2.6).
    #[must_use]
    pub fn clock(&self) -> Option<String> {
        self.timestamp().map(|t| t.get_id().to_string())
    }

    /// This reply as a `freshness.v1` observation (§2.6): its stamp aged
    /// against this host's clock now, under the reader's `clock` trust
    /// against [`Current::clock`]. Judge it with
    /// [`zenkey_model::freshness::judge`].
    #[must_use]
    pub fn freshness(&self, clock: ClockTrust) -> Observation {
        self.freshness_at(SystemTime::now(), clock)
    }

    /// [`Current::freshness`] at the instant `now`.
    #[must_use]
    pub fn freshness_at(&self, now: SystemTime, clock: ClockTrust) -> Observation {
        let reply = match self {
            Self::Value { sample, .. } => Reply::Put {
                stamp_age: sample
                    .timestamp()
                    .map(|t| StampAge::between(t.get_time().to_system_time(), now)),
            },
            Self::Deleted { .. } => Reply::Delete,
        };
        Observation::Got {
            reply: Some(reply),
            clock,
        }
    }
}

/// What a state GET to the owner found (S4, S6).
#[derive(Debug, Clone)]
pub enum StateGet {
    /// The owner answered: current state, key by key. Empty where its
    /// complete snapshot listed no member (core §4.2): its word that the
    /// collection had none.
    Answered(Vec<Current>),
    /// No reply within the timeout. Not a verdict about the key (O5): the
    /// owner may be gone, or the reply may not have crossed. A consumer may
    /// now read an archive, whose answer is last-known (S6).
    Silent,
}

/// A state GET's answer with how it ended (§2.7, 0.24; #735): what
/// [`crate::consumer::Consumer::get_answer`] returns, for a reader that must
/// tell a complete reading from one that may miss a member.
#[derive(Debug, Clone, Default)]
pub struct StateAnswer {
    /// Every key answered, its value or its deletion. Empty is silence. A
    /// value that carried a zk2c envelope (core §7.5) holds its record as
    /// its payload.
    pub current: Vec<Current>,
    /// Whether every GET ran to its final reply with no error reply: a GET
    /// that reached its timeout ends with one (Appendix B), and so may miss
    /// a member. A refused GET is complete and empty (§8.1, 0.8). And
    /// whether every snapshot it heard is complete
    /// ([`StateAnswer::snapshots`]): one held incomplete may miss a member
    /// too.
    pub complete: bool,
    /// The in-band stamp of each key answered under a zk2c envelope, a
    /// value's or a deletion's: what orders it ([`StateAnswer::mark`]).
    pub inband: BTreeMap<String, zenkey_model::wire::Stamp>,
    /// The CH tag of each value answered under a zk2c envelope: a packed
    /// record's type's (core §7.6), which the consumer admitted it by.
    pub tags: BTreeMap<String, zenkey_model::wire::Tag>,
    /// Each key answered with an envelope refused, or a packed record its
    /// layout refused (core §7.5, §7.6): undecodable, with the refusal,
    /// and left out of [`StateAnswer::current`]. A snapshot's page whose
    /// body is refused is undecodable on the page's key, and a stray
    /// `reply_del`, on a member of a collection its owner answers by
    /// snapshot, as its form, `form`
    /// ([`zenkey_model::collection::STRAY_REPLY_DEL`]; #977's E4).
    pub undecodable: BTreeMap<String, crate::inband::Undecodable>,
    /// Each snapshot of the resource's collection the GET's pages made
    /// (core §7.5; #977's E2), in the order of its first page: the key it
    /// was heard on, its run, its asof, the pages held and whether it is
    /// complete. Its entries are in [`StateAnswer::current`], each on its
    /// member's key. Empty when no page answered.
    pub snapshots: Vec<zenkey_model::collection::Heard>,
    /// Each key answered by a snapshot's live entry, with its
    /// confirmation (`freshness.v2` §2.6, text 0.7): what a GET reader ages
    /// it from. A key answered per key has none.
    pub confirmations: BTreeMap<String, Confirmed>,
    /// The keys each complete snapshot's omission rule dropped (core
    /// §4.2; #977's E3), by the snapshot's place in
    /// [`StateAnswer::snapshots`]: members it held, from this GET's other
    /// replies, that the snapshot lists neither live nor as a tombstone.
    pub omitted: Vec<Vec<String>>,
}

/// A conditional read's answer (core 0.110 §4.2, "A conditional read";
/// #986's J1): what [`crate::consumer::Consumer::get_conditional`] returns.
/// Not a [`StateGet`]: an owner that answers unchanged sends no value, so
/// `answer.current` is empty for the key, which is neither silence nor the
/// owner's word that the member has no value.
#[derive(Debug, Clone, Default)]
pub struct ConditionalAnswer {
    /// Everything the GETs' replies merged to, as
    /// [`crate::consumer::Consumer::get_answer`] returns it: each snapshot
    /// in answer, read as any member read's. A held stamp that answers no
    /// GET of this read is in its `undecodable`, refused as `held`. Its
    /// `omitted` also names a member the caller held, by the stamp its GET
    /// carried, that a complete snapshot of this read dropped.
    pub answer: StateAnswer,
    /// Each key whose owner answered the held stamp its GET carried: when
    /// it answered, the member's last mutation was the one the caller
    /// named. The caller keeps what it holds, unless `answer.current` holds
    /// a value for the key, which stands, or [`Self::read_again`] names it.
    pub unchanged: std::collections::BTreeSet<String>,
    /// Among [`Self::unchanged`], each key the answer found nothing held
    /// for: another instance's complete snapshot of no entry had dropped
    /// the mutation the caller named, before the answer came. The GET gave
    /// no value: the caller holds nothing for the key, and reads it again
    /// with no held stamp.
    pub read_again: std::collections::BTreeSet<String>,
}

/// A snapshot's live entry's confirmation, as a GET reader reads it
/// (`freshness.v2` §2.6; core §7.5): its code, and the snapshot's time,
/// which confirmation 1 is at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Confirmed {
    pub confirmation: zenkey_model::collection::Confirmation,
    /// The snapshot's time: when the owner built it, on its clock.
    pub time: zenkey_model::collection::Time,
}

impl Confirmed {
    /// When the owner last vouched for the member: the snapshot's time for
    /// confirmation 1, the entry's conf for 2. `None` for 0, and for a time
    /// that is unknown: no stamp (`freshness.v2` §2.6).
    #[must_use]
    pub fn at(&self) -> Option<zenkey_model::collection::Time> {
        use zenkey_model::collection::{Confirmation, Time};
        let t = match self.confirmation {
            Confirmation::None => return None,
            Confirmation::AtTime => self.time,
            Confirmation::At(t) => t,
        };
        (t != Time::Unknown).then_some(t)
    }

    /// How long before the snapshot was built the owner last vouched, both
    /// times on its clock: zero for confirmation 1. `None` where
    /// [`Confirmed::at`] is.
    #[must_use]
    pub fn before_snapshot(&self) -> Option<Duration> {
        let at = self.at()?.unix_ms(0)?;
        let built = self.time.unix_ms(0)?;
        u64::try_from(built.saturating_sub(at))
            .ok()
            .map(Duration::from_millis)
    }
}

impl StateAnswer {
    /// What orders `current` among its key's values: its in-band stamp,
    /// else its Zenoh timestamp ([`ValueOrder::accept_mark`]).
    #[must_use]
    pub fn mark(&self, current: &Current) -> Option<Mark> {
        Self::mark_in(&self.inband, current)
    }

    /// [`StateAnswer::mark`], over the in-band stamps `inband`.
    pub(crate) fn mark_in(
        inband: &BTreeMap<String, zenkey_model::wire::Stamp>,
        current: &Current,
    ) -> Option<Mark> {
        Mark::of(
            inband.get(current.key()).copied(),
            current.timestamp().as_ref().map(crate::inband::stamp_of),
        )
    }
}

/// Silence is no reply at all (O5). A complete snapshot is the owner's word
/// for its collection, empty or not (core §4.2, #977's E3): one of no entry
/// answers that the collection, or the member read, had no value, so it is
/// [`StateGet::Answered`] with no key.
impl From<StateAnswer> for StateGet {
    fn from(a: StateAnswer) -> Self {
        let said = a
            .snapshots
            .iter()
            .any(zenkey_model::collection::Heard::complete);
        if a.current.is_empty() && !said {
            StateGet::Silent
        } else {
            StateGet::Answered(a.current)
        }
    }
}

/// Orders one owner's values (core §4.3, the consumer rule), per key, by
/// their in-band stamp: by seq within one run, accepting a value under a
/// run other than the one the key's held value carries, and ordering by
/// seq within that run from then on. A consumer hands it every value from
/// its first on, a late joiner's seed replies included (§4.2), so an old
/// run's value that arrives after the new run's is accepted too, and the
/// key steps back: §4.3's residual risk.
///
/// A value with no envelope, one that broke S1, is ordered by its Zenoh
/// timestamp: by time within one timestamp id, a value under another id
/// accepted as under another run, and so is one beside a value held under
/// an in-band stamp (`zenkey_model::seed::consumer_accepts`). Either way
/// the mark is the value's own ([`crate::consumer::Delivery::mark`],
/// [`StateAnswer::mark`]): an enveloped value's Zenoh timestamp is its
/// time where a profile reads one, never its order.
#[derive(Debug, Default)]
pub struct ValueOrder {
    last: BTreeMap<String, Mark>,
}

impl ValueOrder {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether a value of `key` marked `mark` is accepted over what was
    /// applied: a later seq within the held value's run (a later time
    /// within its timestamp id, for a value with no envelope), or a value
    /// under another run, another id or the other wire. Records it if so.
    pub fn accept_mark(&mut self, key: &str, mark: Mark) -> bool {
        let newer = zenkey_model::seed::consumer_accepts(self.last.get(key).copied(), mark);
        if newer {
            self.last.insert(key.to_owned(), mark);
        }
        newer
    }

    /// Forgets `key` where `mark` is still the last it accepted: the key's
    /// next value is then accepted, whatever its mark. It holds one mark a
    /// key for as long as it lives otherwise, a deleted key's too, so a
    /// caller whose keys come and go forgets each deletion once no older
    /// value of its run can still arrive.
    pub fn forget(&mut self, key: &str, mark: Mark) -> bool {
        let held = self.last.get(key) == Some(&mark);
        if held {
            self.last.remove(key);
        }
        held
    }
}
