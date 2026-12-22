//! Reading presence (spec §8.1): liveliness GETs, parsed tokens, and
//! descriptors.
//!
//! Every liveliness GET here runs on an **unbounded** handler. zenoh's
//! default 256-slot handler hangs a liveliness GET on a session that also
//! holds a liveliness subscriber, at every size measured from 996 tokens
//! (zenoh#2678, spike S2), and the spec forbids it. The flume channel's
//! sender is dropped when the query finalizes, which is how a GET here knows
//! it has ended.
//!
//! **How it ended** is told by its error replies, which are counted and
//! reported, never dropped (#660). zenoh 1.10.1 ends a liveliness GET that
//! reaches its timeout with an error reply, `zenoh/string` `Timeout`, and
//! one that the routers finished with no reply at all; any error reply
//! leaves the read possibly incomplete (§8.1).
//!
//! **Two reads are not made** (core §8.1, 0.37), and each is refused with
//! a typed error before anything is asked:
//! - **beside a liveliness subscriber** (#830): on zenoh 1.10.1, and on
//!   zenoh's main branch at 766b455, a liveliness GET from a session that
//!   holds a liveliness subscriber, history or not, can complete without
//!   tokens that are live. The session's router drops its answer for every
//!   token already declared to the session for the subscriber, and the
//!   session's own answer races it (Appendix B;
//!   `docs/zk2/upstream/liveliness-get-misses-beside-liveliness-subscriber.md`).
//!   So every liveliness subscriber the runtime and the fleet declare goes
//!   through [`declare_subscriber`], which marks its session as a **watch
//!   session** for the rest of its life (the router keeps those
//!   declarations after the subscriber is undeclared), and [`liveliness_read`]
//!   refuses a marked session: [`Error::ReadBesideSubscriber`]. A reader
//!   holds its subscribers on a session of its own, and reads on another;
//! - **through a session cut off** from every other zenoh node: zenoh
//!   answers it at once, complete and empty, though nothing was asked of
//!   anyone, so every owner would read absent. [`Error::CutOff`].
//!
//! **A read cut off while it runs** (core §8.1, 0.38, F-185) was made, and
//! is possibly incomplete. Asked while a transport was held, and in flight
//! when the session's last one closed, it comes back at the cut with the
//! final reply alone, which the check before it could not see. So the
//! session is checked again when the read ends, and a read that finds
//! nothing there is [`PresenceRead::cut_off_during`]: `complete` false, its
//! tokens seen, its absences establishing nothing.
//!
//! **What "cut off" reads** ([`cut_off`]): a session with no link to
//! another zenoh node. zenoh 1.10.1 closes a transport in this order: its
//! links, then the routing face, which answers every read in flight, then
//! the transport's entry, which `Session::info().transports()` lists until
//! the end. A check of `transports()` made the moment a read is answered at
//! the cut still finds the closing transport; `Session::info().links()` no
//! longer does.
//!
//! [`settle`] is the one liveliness GET a watch session makes, and its
//! answer is discarded: a barrier, so a reader knows its router has read the
//! subscribers it declared before it reads presence on its other session.
//! It asks [`barrier_key`], a key no token holds, so it carries nothing
//! (#851, core §8.1, 0.41): its final reply follows the subscribers'
//! registration whatever it matches, and their history too, which is why a
//! watch session's subscribers are declared without history when their
//! reader seeds by a read. In a namespace a subscriber without history
//! never hears an earlier token withdrawn (#872), so the runtime's
//! owner-side watches, on a session the application hands in, keep history
//! there ([`subscriber_needs_history`]); the tools' watch sessions run in
//! no namespace instead, on the wire keys, and ask their barrier key there
//! ([`settle_at`], [`Barrier::at`]; `zenkey_fleet::WatchSession`, #875,
//! core §8.1, 0.42). [`Barrier`] is the barrier a reader keeps: made once,
//! lost when the watch session's transport moves, made again, its round
//! trip on a task of its own that every waiter shares (#882), since the
//! one after a move waits for the population (0.44, F-239). No round
//! trip is asked through a session cut off, and none that was cut off
//! while it ran stands (0.42, F-228); and none at once at an open: zenoh
//! 1.10.1 tells an open before the session's router face declares the
//! subscribers' interests again, so the round trip after an open is asked
//! [`OPEN_MARGIN`] after it (0.56, #914).
//!
//! **A GET that runs to the session's interests timeout** (#851, core §8.1,
//! 0.41) is possibly incomplete. zenoh 1.10.1's client and peer runtimes end
//! a liveliness GET their routers have not finished at
//! `routing/interests/timeout` ([`interests_timeout`], 10 s by default) with
//! the final reply alone and no error reply, as if the routers had finished
//! it: measured, a read with a 110 s timeout came back at 10 s holding 6,121
//! of 10,000 tokens. So a read whose time reaches it is not complete
//! ([`PresenceRead::at_interests_timeout`]), and a barrier that ends there is
//! not established.
//!
//! **A descriptor is read by its form** (core §3.3, #980 C5b), told by its
//! reply's `Encoding` alone ([`Served`], [`descriptor::Form::of`]): the
//! JSON form as ever, and the compact form under `zenoh/bytes`, decoded
//! through the deployment catalogs and the revisions a reader holds
//! ([`Held`]), each revision it names and the reader lacks retrieved first
//! where the reader retrieves (§8.4). A reader holding no catalog that is
//! or succeeds the one it names reads none of it ([`Found::Unread`],
//! `unknown_catalog`): never a guess (§8.6), so a provider's presence read
//! leaves its address undescribed, the read not complete.
//!
//! **Every liveliness GET of the runtime, the fleet and the tools goes
//! through this module** (`scripts/check-liveliness-seam.sh`), and each is
//! counted per session ([`liveliness_gets`]): what a scenario observes when
//! it asks which session a reader made its reads on
//! (`spec/scenarios/presence.md` §9, 0.38).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use zenkey_model::canonical::Fingerprint;
use zenkey_model::catalog::Catalog;
use zenkey_model::contract::Contract;
use zenkey_model::descriptor::{self, Descriptor, Form, compact};
use zenkey_model::grammar::{Addr, IfaceId, InstanceId, ZkKey, instance_key, parse};
use zenoh::query::{ConsolidationMode, Reply};

use crate::error::{Error, Result, zenoh};

/// A presence read, and whether it is complete (§8.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresenceRead {
    /// The token keys, sorted.
    pub keys: Vec<String>,
    /// `false` when the GET ended at its timeout, or with any other error
    /// reply, or with its session cut off ([`PresenceRead::cut_off_during`]):
    /// it may have missed tokens, and a tool reports the result as possibly
    /// incomplete (§8.1), never as absence (O5).
    pub complete: bool,
    /// The GET's error replies, in arrival order, each
    /// `<encoding>: <payload>`: `zenoh/string: Timeout` for one that ended
    /// at its timeout. Only what zenoh replied: a read cut off while it ran
    /// has none, and says so in [`PresenceRead::cut_off_during`].
    pub errors: Vec<String>,
    /// The session held no link to another zenoh node when the read ended
    /// (core §8.1, 0.38, F-185): its last transport closed while the read
    /// ran, and zenoh answered it at the cut, with the final reply alone.
    /// The read was made, so it is possibly incomplete (`complete` is
    /// false), never a read not made: the keys it returned were seen, and
    /// what it shows absent establishes nothing.
    pub cut_off_during: bool,
    /// The read ran until the session's interests timeout
    /// ([`interests_timeout`]; #851, core §8.1, 0.41), where zenoh 1.10.1
    /// ends a GET with the final reply alone and no error reply, whether its
    /// routers finished it or not: possibly incomplete (`complete` is false).
    pub at_interests_timeout: bool,
}

impl PresenceRead {
    /// Why the read is possibly incomplete, in a phrase a tool can put
    /// after "the presence read …"; `None` when it is complete.
    #[must_use]
    pub fn incomplete_reason(&self) -> Option<&'static str> {
        if self.complete {
            None
        } else if self.cut_off_during {
            Some(CUT_OFF_DURING)
        } else if self.errors.is_empty() && self.at_interests_timeout {
            Some(AT_INTERESTS_TIMEOUT)
        } else if self.errors.iter().any(|e| e.ends_with(": Timeout")) {
            Some("ended at its timeout")
        } else {
            Some("ended with an error reply")
        }
    }
}

/// [`PresenceRead::incomplete_reason`] for a read cut off while it ran.
pub const CUT_OFF_DURING: &str =
    "was cut off while it ran: zenoh answered it as the session's last link closed (core §8.1)";

/// [`PresenceRead::incomplete_reason`] for a read that ran to the session's
/// interests timeout (#851, core §8.1, 0.41).
pub const AT_INTERESTS_TIMEOUT: &str = "ran to the session's interests timeout \
     (routing/interests/timeout), where zenoh ends it with no error reply (core §8.1)";

/// What a reader says of a read made while its watch session's barrier
/// does not stand (#851, core §8.1, 0.41), after "the read …".
pub const BARRIER_NOT_ESTABLISHED: &str = "was made while the watch session's barrier was not \
     established: a token withdrawn after it may not be heard (core §8.1)";

/// zenoh's own `routing/interests/timeout` when a session's config states
/// none: 10 s (zenoh 1.10.1's `DEFAULT_CONFIG.json5`).
pub const DEFAULT_INTERESTS_TIMEOUT: Duration = Duration::from_secs(10);

/// How long `session`'s runtime waits for its routers to finish a
/// liveliness GET before it ends the GET itself, with no error reply
/// (#851, core §8.1, 0.41): `routing/interests/timeout`, read from the
/// session's config, else [`DEFAULT_INTERESTS_TIMEOUT`].
#[must_use]
pub fn interests_timeout(session: &zenoh::Session) -> Duration {
    session
        .config()
        .get_typed::<Option<u64>>("routing/interests/timeout")
        .ok()
        .flatten()
        .map_or(DEFAULT_INTERESTS_TIMEOUT, Duration::from_millis)
}

/// The keys of every liveliness token matching `selector`, sorted.
pub async fn liveliness_keys(
    session: &zenoh::Session,
    selector: &str,
    timeout: Duration,
) -> Result<Vec<String>> {
    Ok(liveliness_read(session, selector, timeout).await?.keys)
}

/// [`liveliness_keys`], saying whether the GET completed before `timeout`,
/// with its error replies. A GET that runs to its timeout, gets any error
/// reply, or ends with its session cut off ([`PresenceRead::cut_off_during`],
/// core §8.1, 0.38) is read as possibly incomplete (§8.1).
///
/// Refused before anything is asked (core §8.1, 0.37; see the module doc):
/// on a session that has ever held a liveliness subscriber ([`watching`]),
/// [`Error::ReadBesideSubscriber`]; through a session cut off from every
/// other zenoh node ([`cut_off`]), [`Error::CutOff`].
pub async fn liveliness_read(
    session: &zenoh::Session,
    selector: &str,
    timeout: Duration,
) -> Result<PresenceRead> {
    if watching(session) {
        return Err(Error::ReadBesideSubscriber {
            selector: selector.to_owned(),
            zid: session.zid().to_string(),
        });
    }
    if cut_off(session).await {
        return Err(Error::CutOff {
            selector: selector.to_owned(),
        });
    }
    get(session, selector, timeout, Kind::Read).await
}

/// Which of the module's two GETs one is, for [`liveliness_gets`].
#[derive(Clone, Copy)]
enum Kind {
    Read,
    Settle,
}

/// The GET itself, on the unbounded handler: [`liveliness_read`]'s, and the
/// barrier's ([`settle`]). Counted once it is asked ([`liveliness_gets`]);
/// the session is checked again when it ends (core §8.1, 0.38).
async fn get(
    session: &zenoh::Session,
    selector: &str,
    timeout: Duration,
    kind: Kind,
) -> Result<PresenceRead> {
    {
        let mut counts = get_counts();
        let c = counts.entry(session.zid()).or_default();
        match kind {
            Kind::Read => c.reads += 1,
            Kind::Settle => c.settles += 1,
        }
    }
    let ends_at = interests_timeout(session);
    let started = std::time::Instant::now();
    let rx = session
        .liveliness()
        .get(selector)
        .timeout(timeout)
        .with(flume::unbounded::<Reply>())
        .await
        .map_err(zenoh)?;
    let mut rx = crate::wait::Waited::new(rx, timeout);
    let mut keys = Vec::new();
    let mut errors = Vec::new();
    while let Some(reply) = rx.next().await {
        match reply.result() {
            Ok(sample) => keys.push(sample.key_expr().as_str().to_owned()),
            Err(e) => errors.push(format!(
                "{}: {}",
                e.encoding(),
                String::from_utf8_lossy(&e.payload().to_bytes())
            )),
        }
    }
    if rx.cut() {
        errors.push("the GET did not end at its timeout (#1280)".to_owned());
    }
    keys.sort();
    keys.dedup();
    // The flume sender drops when the query finalizes, at the routers' final
    // reply or at the timeout; zenoh sends an error reply at the timeout. A
    // session whose last link closed while the read ran had it finalized at
    // the cut, with the final reply alone (core §8.1, 0.38, F-185). One that
    // ran to the session's interests timeout was ended by the session's own
    // runtime, with no error reply, whatever its routers had sent (#851,
    // core §8.1, 0.41).
    let at_interests_timeout = started.elapsed() >= ends_at;
    let cut_off_during = cut_off(session).await;
    let complete = errors.is_empty() && !cut_off_during && !at_interests_timeout;
    Ok(PresenceRead {
        keys,
        complete,
        errors,
        cut_off_during,
        at_interests_timeout,
    })
}

/// The liveliness GETs this module made through one session (#849): what
/// `spec/scenarios/presence.md` §9 observes of a reader (0.38, F-189).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LivelinessGets {
    /// Reads asked through [`liveliness_read`] and the functions over it;
    /// one refused before anything was asked is not counted.
    pub reads: u64,
    /// Barriers asked through [`settle`].
    pub settles: u64,
}

fn get_counts() -> std::sync::MutexGuard<'static, HashMap<zenoh::session::ZenohId, LivelinessGets>>
{
    static COUNTS: OnceLock<Mutex<HashMap<zenoh::session::ZenohId, LivelinessGets>>> =
        OnceLock::new();
    COUNTS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// How many liveliness GETs this process has made through `session`, each
/// counted when it was asked. Every liveliness GET of the runtime, the
/// fleet and the tools goes through this module
/// (`scripts/check-liveliness-seam.sh`), so a watch session's count is the
/// evidence that it made its round trip and no read (core §8.1, 0.37;
/// `spec/scenarios/presence.md` §9). A count is kept for the life of the
/// process, as a watch session's mark is.
#[must_use]
pub fn liveliness_gets(session: &zenoh::Session) -> LivelinessGets {
    get_counts()
        .get(&session.zid())
        .copied()
        .unwrap_or_default()
}

// ─── watch sessions (#830) ──────────────────────────────────────────────────

/// The zids of the sessions of this process that have declared a liveliness
/// subscriber through [`declare_subscriber`]. A mark is never removed: the
/// router keeps what it declared to a session for a subscriber after the
/// subscriber is undeclared (zenoh 1.10.1's `unregister_interest` leaves
/// the face's `local_tokens` as they are), so the hazard lasts as long as
/// the session. A zid names one session, so one process's sessions never
/// share a mark.
///
/// A panic elsewhere while the lock is held leaves the set as it was (an
/// insert or a lookup), so a poisoned lock is read through, never fatal.
fn watch_sessions() -> std::sync::MutexGuard<'static, HashSet<zenoh::session::ZenohId>> {
    static MARKED: OnceLock<Mutex<HashSet<zenoh::session::ZenohId>>> = OnceLock::new();
    MARKED
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Declares a liveliness subscriber on `session`, **marking it a watch
/// session** for the rest of its life (#830, core §8.1, 0.37): every
/// liveliness read on it is refused from now on
/// ([`Error::ReadBesideSubscriber`]). The builder is zenoh's own, so a
/// caller sets history, a callback or a handler as before.
///
/// The mark is made here, before the builder is awaited, so a declaration
/// that fails or is never awaited marks the session too: conservative,
/// since a read there is then refused and goes on a session of its own.
///
/// The one way the runtime and `zenkey-fleet` declare a liveliness
/// subscriber: a declaration made around it would leave its session
/// unmarked, and a read beside it unguarded.
pub fn declare_subscriber<'a, 'b, K>(
    session: &'a zenoh::Session,
    key_expr: K,
) -> zenoh::liveliness::LivelinessSubscriberBuilder<'a, 'b, zenoh::handlers::DefaultHandler>
where
    K: TryInto<zenoh::key_expr::KeyExpr<'b>>,
    <K as TryInto<zenoh::key_expr::KeyExpr<'b>>>::Error: Into<zenoh::Error>,
{
    watch_sessions().insert(session.zid());
    session.liveliness().declare_subscriber(key_expr)
}

/// Whether `session` is a watch session: it has declared a liveliness
/// subscriber through [`declare_subscriber`], and makes no liveliness read
/// (#830).
#[must_use]
pub fn watching(session: &zenoh::Session) -> bool {
    watch_sessions().contains(&session.zid())
}

/// Whether `session` reaches no other zenoh node (core §8.1, 0.37): it holds
/// no transport — a client that has lost its router, a peer or a router
/// alone. zenoh answers a read through it at once, complete and empty,
/// though nothing was asked of anyone (measured, #800 AD), so such a read
/// is not complete, whatever its replies say.
///
/// Read from the session's **links** (`Session::info().links()`), not its
/// transports: zenoh 1.10.1 drops a closing transport's links first, then
/// answers the reads in flight, and removes the transport from
/// `transports()` last (the module doc). A read answered at the cut finds
/// no link here; it could still find the transport (0.38, F-185).
pub async fn cut_off(session: &zenoh::Session) -> bool {
    session.info().links().await.next().is_none()
}

/// Whether a liveliness subscriber on `session` must have history to hear
/// a token withdrawn that was declared before it (#851, core §8.1, 0.41):
/// when the session is in a namespace. zenoh 1.10.1's router tells a
/// subscriber without history such a withdrawal by key, and a namespaced
/// session does not strip its namespace from that key
/// (`routing/namespace.rs`, `ENamespace`: an `UndeclareToken` passes
/// through as it came), so it matches none of the session's subscribers
/// and is never heard (measured, `tests/presence.rs` §10 step 7). A
/// session in no namespace hears it, a namespaced key included.
///
/// The runtime's owner-side watches, on a session the application hands
/// in (desired.v1's target), take history exactly when this says so:
/// without, the round trip is one round trip at any population but for
/// the first after each reopen of the session's transport (core §8.1,
/// 0.44, F-239; 0.45, F-241); with, it waits for
/// the history, a handful of tokens of one author. The tools'
/// watch sessions run in no namespace instead (`zenkey_fleet::WatchSession`,
/// #875, core §8.1, 0.42), where this reads false and no history is
/// needed: they subscribe to the wire keys, the namespace in front, and
/// hear the withdrawal there.
#[must_use]
pub fn subscriber_needs_history(session: &zenoh::Session) -> bool {
    session
        .config()
        .get_typed::<Option<String>>("namespace")
        .ok()
        .flatten()
        .is_some_and(|ns| !ns.is_empty())
}

/// The key a barrier asks for a watch session whose subscribers read
/// `scope` (#851, core §8.1, 0.41): the scope's chunks before its first
/// `@zk` chunk, then `@zk/settle`; `zk2/@zk/settle` for a scope with no
/// `@zk` chunk (a foreign one).
///
/// - **No token holds it.** Every zk2 token's `@zk` chunk is followed by
///   its kind and at least one chunk more (§1.1: `instance/<id>`,
///   `alive/<iface>/<id>/<fp16>`, `member/<iface>/<member>/<epoch>`); here
///   one chunk follows it, whatever comes before, a namespace included.
/// - **The reader may ask it.** Every presence grant `acl gen` writes is a
///   subtree `zk2/<address>/@zk/**` (§11.1), so one that lets the reader
///   subscribe to `<prefix>/@zk/…` includes `<prefix>/@zk/settle`. A
///   foreign scope's grants are the deployment's own; a barrier they
///   refuse is still ordered, since zenoh 1.10.1 answers a refused
///   interest with its final reply at ingress, after every earlier message
///   of the session (measured, `tests/presence.rs`).
#[must_use]
pub fn barrier_key(scope: &str) -> String {
    let chunks: Vec<&str> = scope.split('/').collect();
    match chunks
        .iter()
        .position(|c| *c == zenkey_model::grammar::CONTROL)
    {
        Some(at) => {
            let mut key: Vec<&str> = chunks[..=at].to_vec();
            key.push(BARRIER_CHUNK);
            key.join("/")
        }
        None => FOREIGN_BARRIER.to_owned(),
    }
}

/// The chunk a barrier key ends with ([`barrier_key`]).
pub const BARRIER_CHUNK: &str = "settle";

/// A foreign scope's barrier key ([`barrier_key`]).
pub const FOREIGN_BARRIER: &str = "zk2/@zk/settle";

/// A barrier for a watch session (#830; #851, core §8.1, 0.41): one
/// liveliness GET of [`barrier_key`]`(scope)` whose answer is discarded,
/// made after the session declared its liveliness subscribers. zenoh orders
/// one link's messages, and its router handles a session's interests in
/// turn, so the final reply comes after the router registered every
/// subscriber the session declared before it, and sent their history: a
/// token withdrawn from then on is told to the subscribers. A reader that
/// seeds presence on **another** session settles the watch session first,
/// since nothing orders two sessions' messages at their router.
///
/// The GET matches no token, so it carries none: beside a subscriber
/// without history it is one round trip at any population (measured, 6 ms
/// beside 10,000 tokens in a debug build), and beside one with history it
/// waits for the history (23 s there). After the session's transport moves
/// it waits for the population either way: the transport that opens again
/// tells every subscriber each token it matches first (core §8.1, 0.44,
/// F-239; [`Barrier`]).
///
/// On a session that holds no subscriber it orders the session's token
/// declarations the same way (`redundancy.v1`'s claim, F-204).
///
/// Returns whether the routers' final reply came: `false` when the GET ran
/// to its timeout, ran to the session's interests timeout
/// ([`interests_timeout`]: zenoh's runtime ended it, and nothing says the
/// routers did), when the session is cut off, or when it was cut off while
/// the GET ran (zenoh's reply at the cut follows no declaration). The
/// barrier is then not established.
pub async fn settle(session: &zenoh::Session, scope: &str, timeout: Duration) -> Result<bool> {
    settle_at(session, &barrier_key(scope), timeout).await
}

/// [`settle`], asking `key` itself: a watch session in no namespace that
/// watches a deployment's wire keys asks its barrier key on the wire,
/// `<namespace>/` + [`barrier_key`]`(scope)` (#875, core §8.1, 0.42).
/// The checks are [`settle`]'s: no round trip through a session cut off,
/// and none stands that was cut off while it ran (0.42, F-228).
pub async fn settle_at(session: &zenoh::Session, key: &str, timeout: Duration) -> Result<bool> {
    if cut_off(session).await {
        return Ok(false);
    }
    Ok(get(session, key, timeout, Kind::Settle).await?.complete)
}

/// A watch session's barrier, kept (#851, core §8.1, 0.41): [`settle`]'s
/// round trip made once and remembered, until the session's transport
/// moves. A transport that closes or opens re-declares the session's
/// subscribers at a router that has to read them again, and nothing orders
/// them before a read on another session, so the barrier is lost and the
/// next [`Barrier::establish`] makes it again. A reader asks for it before
/// each seed and reads a seed made without it as possibly incomplete
/// ([`BARRIER_NOT_ESTABLISHED`]), never as one that stands.
///
/// **A lost barrier is a reason to read again** ([`Barrier::moved_since`]).
/// While the transport is down nothing is heard: a token withdrawn then is
/// told to no subscriber, ever. When it opens again, zenoh 1.10.1's client
/// declares each of its subscribers' interests again in `CurrentFuture`
/// mode, whatever mode it was declared in (`hat/client/interests.rs`,
/// `repropagate_interests`), so a subscriber without history is told every
/// token its selector matches, one declared while the link was down
/// included, unordered with any read on another session (core §8.1, 0.44,
/// F-239). So a reader that follows presence reads again when its watch
/// session's transport moves, as it reads again after a withdrawal.
///
/// **The round trip after a move waits for the population** (0.44,
/// F-239). The router answers the interests declared again first, every
/// matching token of them, and the round trip's final reply follows: 4 s
/// beside 10,000 tokens in a release build, 24 s in a debug one, where the
/// one at the session's start carries nothing (measured,
/// `zenkey-fleet/tests/watch_reopen.rs`). So the round trip runs **on a
/// task of its own**, one per transport state, shared by every waiter
/// (#882): a waiter that stops waiting ([`Barrier::establish_within`]) or
/// is dropped at its await leaves it running, and the next waiter takes up
/// the same one rather than asking another. Its GET waits as long as the
/// session's runtime does ([`interests_timeout`]), which ends it there; a
/// round trip that ended so does not stand (0.44, F-240). A liveliness GET
/// its caller stops waiting for is still answered in full: zenoh 1.10.1's
/// session sends its router nothing when one is dropped or cancelled
/// (`docs/zk2/upstream/liveliness-get-dropped-is-answered-in-full.md`),
/// which is why none is asked again while one is in flight.
///
/// **Not at once at an open** (core §8.1, 0.56; #914). zenoh 1.10.1 tells
/// the session's transport events listener that a transport opened before
/// the session's router face on it declares the subscribers' interests
/// again (`net/runtime/mod.rs`, `new_unicast`, then `hat/client/mod.rs`),
/// so a round trip asked at once at the open can find no face, and stand
/// at once, complete and empty, before the reopen tells a token. So a round
/// trip asked within [`OPEN_MARGIN`] of the session's latest transport
/// event, when that event is an open, waits out the rest of the margin on
/// its task, shared like the round trip itself, before it asks; a move
/// during the margin ends it unasked, and it does not stand: the next
/// waiter asks the new state's. A close needs no margin: no round trip through a
/// session cut off is asked (0.42, F-228).
///
/// Cloning shares it; the round trip in flight is ended with the last
/// clone.
#[derive(Clone)]
pub struct Barrier {
    inner: std::sync::Arc<BarrierInner>,
}

/// How long after an open of a watch session's transport its [`Barrier`]
/// asks the round trip (core §8.1, 0.56: "A reader SHOULD ask the round
/// trip after an open a margin after its event (the reference: 100 ms)";
/// #914). zenoh 1.10.1 tells the open to the session's transport events
/// listener before its router face declares the subscribers' interests
/// again, and a round trip asked in between can stand with nothing told.
/// Measured by the reference on zenoh 1.10.1
/// (`tests/presence.rs`, `a_round_trip_asked_at_the_open_event_can_precede_the_reopen`):
/// a round trip asked at the open event stood before the reopen's telling
/// at 6 of 60 reopens, in 0.24 ms where one that reached the router took
/// 41–45 ms; one asked 100 ms after the event followed the telling at 60
/// of 60.
pub const OPEN_MARGIN: Duration = Duration::from_millis(100);

struct BarrierInner {
    session: zenoh::Session,
    /// The key its round trip asks: [`barrier_key`] of the scope, on the
    /// wire when the session watches a deployment's wire keys (#875).
    key: String,
    /// How long [`Barrier::establish`] waits for a round trip.
    timeout: Duration,
    /// Bumped by every transport event of the session.
    moved: std::sync::Arc<std::sync::atomic::AtomicU64>,
    /// The latest open of the session's transport: the `moved` count it
    /// brought and its instant (core §8.1, 0.56; #914). Its lock is held
    /// across the event's bump of `moved` and this store, so a round trip
    /// that reads the count an open brought finds that open here.
    opened: std::sync::Arc<Mutex<Option<(u64, std::time::Instant)>>>,
    /// One more than the `moved` count of the latest round trip that stood;
    /// 0 for none. Raised by `fetch_max` alone, so it never goes back: a
    /// round trip that stood at an older count can never undo a newer one's.
    stood: std::sync::Arc<std::sync::atomic::AtomicU64>,
    /// The round trip in flight, or the last one (#882).
    trip: Mutex<Option<Trip>>,
    /// Woken at every transport event of the session.
    moves: std::sync::Arc<tokio::sync::Notify>,
    _events: zenoh::session::TransportEventsListener<()>,
}

/// One round trip of a [`Barrier`], on a task of its own (#882).
struct Trip {
    /// The `moved` count it was asked at: it can establish the barrier only
    /// while the count is still this.
    asked_at: u64,
    /// `None` while it runs; whether it stood once it ended. A sender
    /// dropped with nothing sent is a task aborted or ended in a panic.
    ended: tokio::sync::watch::Receiver<Option<bool>>,
    task: tokio::task::AbortHandle,
}

impl Trip {
    /// No answer yet, and its task not ended: a task that ended with
    /// nothing sent was aborted or panicked, and is never waited on.
    fn running(&self) -> bool {
        self.ended.borrow().is_none() && !self.task.is_finished()
    }
}

impl Drop for BarrierInner {
    fn drop(&mut self) {
        if let Some(trip) = self
            .trip
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
        {
            trip.task.abort();
        }
    }
}

impl std::fmt::Debug for Barrier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Barrier")
            .field("key", &self.inner.key)
            .field("established", &self.established())
            .finish_non_exhaustive()
    }
}

impl Barrier {
    /// A barrier for `session`'s subscribers to `scope`, a waiter waiting
    /// `timeout` for a round trip ([`Barrier::establish`]): it listens to
    /// the session's transport events, and makes no round trip yet. Its
    /// round trip asks [`barrier_key`]`(scope)`.
    pub async fn new(session: &zenoh::Session, scope: &str, timeout: Duration) -> Result<Barrier> {
        Barrier::at(session, &barrier_key(scope), timeout).await
    }

    /// [`Barrier::new`], its round trip asking `key` itself: a key no token
    /// holds, as [`barrier_key`] spells one. A watch session in no
    /// namespace that watches a deployment's wire keys asks
    /// `<namespace>/` + [`barrier_key`]`(scope)` (#875, core §8.1, 0.42).
    pub async fn at(session: &zenoh::Session, key: &str, timeout: Duration) -> Result<Barrier> {
        use std::sync::atomic::{AtomicU64, Ordering};
        let moved = std::sync::Arc::new(AtomicU64::new(0));
        let opened = std::sync::Arc::new(Mutex::new(None));
        let moves = std::sync::Arc::new(tokio::sync::Notify::new());
        let (m, o, n) = (
            std::sync::Arc::clone(&moved),
            std::sync::Arc::clone(&opened),
            std::sync::Arc::clone(&moves),
        );
        let events = session
            .info()
            .transport_events_listener()
            .callback(move |ev| {
                // The open's instant, stored under the lock its bump of
                // `moved` is made under (#914).
                let mut open = o.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let count = m.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
                if ev.kind() == zenoh::sample::SampleKind::Put {
                    *open = Some((count, std::time::Instant::now()));
                }
                drop(open);
                n.notify_waiters();
            })
            .await
            .map_err(zenoh)?;
        Ok(Barrier {
            inner: std::sync::Arc::new(BarrierInner {
                session: session.clone(),
                key: key.to_owned(),
                timeout,
                moved,
                opened,
                stood: std::sync::Arc::new(AtomicU64::new(0)),
                trip: Mutex::new(None),
                moves,
                _events: events,
            }),
        })
    }

    /// Whether the barrier stands: a round trip came back, and the
    /// session's transport has not moved since it was asked.
    ///
    /// Read from two counts that only grow: the latest round trip that
    /// stood, as its `moved` count plus one, and `moved` itself. A move
    /// between a round trip's own check of `moved` and its store leaves
    /// the store one behind, and it reads false, as it must; and a round
    /// trip of an older count, ending late, cannot lower a newer one's
    /// (`fetch_max`).
    #[must_use]
    pub fn established(&self) -> bool {
        use std::sync::atomic::Ordering;
        self.inner.stood.load(Ordering::SeqCst)
            == self.inner.moved.load(Ordering::SeqCst).wrapping_add(1)
    }

    /// [`Barrier::establish_within`] the barrier's own wait, the `timeout`
    /// it was made with.
    pub async fn establish(&self) -> bool {
        self.establish_within(self.inner.timeout).await
    }

    /// The barrier, made now unless it stands: the round trip in flight for
    /// the session's transport as it is, else a new one (#882), waited for
    /// at most `wait`. Returns whether the barrier stands. Cancel-safe: the
    /// round trip runs on, and the next call takes it up.
    ///
    /// The round trip after a move waits for the population (core §8.1,
    /// 0.44, F-239), so a reader that waits for it before a read waits as
    /// long as it would for the read itself: a read of the population costs
    /// about what the telling costs, every matching token sent once.
    ///
    /// **Across a move** a waiter takes up the round trip of the transport
    /// as it is: one asked before the move can no longer stand, so the
    /// waiter stops waiting for it at the move, and waits on for the new
    /// state's within what is left of `wait`, asking it if no other waiter
    /// has. A round trip that ended without standing at the transport as it
    /// still is (it ran to its timeout or to the interests timeout, or its
    /// session was cut off) returns `false` at once, never asked again
    /// within the same call: the caller decides when to ask again.
    ///
    /// **Within [`OPEN_MARGIN`] of an open** the round trip waits out the
    /// rest of the margin before it asks (core §8.1, 0.56; #914), and the
    /// margin counts against `wait`: a waiter whose wait ends first returns
    /// `false`, and the round trip runs on for the next to take up.
    pub async fn establish_within(&self, wait: Duration) -> bool {
        let deadline = tokio::time::Instant::now() + wait;
        loop {
            if self.established() {
                return true;
            }
            let (asked_at, mut ended) = self.trip();
            // Its end, a move that leaves it unable to stand, or a task
            // that ended with nothing sent (`wait_for`'s error).
            let over = tokio::time::timeout_at(deadline, async {
                tokio::select! {
                    _ = ended.wait_for(Option::is_some) => {}
                    () = self.moved_since(asked_at) => {}
                }
            })
            .await;
            if over.is_err() || self.established() || self.moves() == asked_at {
                return self.established();
            }
        }
    }

    /// Whether a round trip is in flight (#882): asked, or waiting out
    /// [`OPEN_MARGIN`] before it asks (#914), with no answer yet and its
    /// task not ended.
    #[must_use]
    pub fn in_flight(&self) -> bool {
        self.inner
            .trip
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .is_some_and(Trip::running)
    }

    /// The round trip to wait for, and the `moved` count it was asked at:
    /// the one in flight, when it was asked at the session's transport as
    /// it is now; else a new one, on a task of its own, the old one ended.
    /// A task that has ended, with or without sending, is never taken up:
    /// one that ended in a panic would otherwise be waited on for good.
    ///
    /// A new one asked within [`OPEN_MARGIN`] of an open that is the
    /// session's latest transport event waits out the rest of it first, on
    /// its task (#914); one whose transport moves meanwhile ends unasked.
    fn trip(&self) -> (u64, tokio::sync::watch::Receiver<Option<bool>>) {
        use std::sync::atomic::Ordering;
        let mut slot = self
            .inner
            .trip
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let now = self.inner.moved.load(Ordering::SeqCst);
        if let Some(trip) = slot.as_ref()
            && trip.asked_at == now
            && trip.running()
        {
            return (now, trip.ended.clone());
        }
        if let Some(old) = slot.take() {
            old.task.abort();
        }
        let (tx, ended) = tokio::sync::watch::channel(None);
        let (session, key) = (self.inner.session.clone(), self.inner.key.clone());
        let (moved, stood) = (
            std::sync::Arc::clone(&self.inner.moved),
            std::sync::Arc::clone(&self.inner.stood),
        );
        // As long as the session's runtime waits for its routers: zenoh ends
        // the GET there anyway, and a waiter waits as long as it chooses.
        let bound = interests_timeout(&session).max(self.inner.timeout);
        // The open that brought the count, if the latest event is one: read
        // after the count, under the lock the event bumps it under, so an
        // open counted is an open found (#914).
        let ask_at = self
            .inner
            .opened
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .and_then(|(count, at)| (count == now).then_some(at + OPEN_MARGIN));
        let task = tokio::spawn(async move {
            // Not at once at the open (core §8.1, 0.56): its router face may
            // not have declared the subscribers' interests again yet, and a
            // round trip asked in between can stand with nothing told.
            if let Some(at) = ask_at {
                let rest = at.saturating_duration_since(std::time::Instant::now());
                if !rest.is_zero() {
                    tokio::time::sleep(rest).await;
                }
            }
            // A move since `now` was read — during the margin, or between
            // that read and the open's, which then found no open at `now`
            // and no margin — leaves a trip that could not stand: the next
            // waiter asks the new state's, with its margin, and no GET the
            // router answers in full is asked for nothing (review-bot on PR
            // #932).
            if moved.load(Ordering::SeqCst) != now {
                let _ = tx.send(Some(false));
                return;
            }
            let came = settle_at(&session, &key, bound).await.unwrap_or(false);
            // Checked, then stored, in two steps: a move between them leaves
            // `stood` at this count while `moved` is past it, which
            // `established` reads as not standing; `fetch_max` keeps an
            // older round trip from lowering a newer one's.
            let came = came && moved.load(Ordering::SeqCst) == now;
            if came {
                stood.fetch_max(now.wrapping_add(1), Ordering::SeqCst);
            }
            let _ = tx.send(Some(came));
        });
        *slot = Some(Trip {
            asked_at: now,
            ended: ended.clone(),
            task: task.abort_handle(),
        });
        (now, ended)
    }

    /// How many transport events the session has had since this barrier
    /// was created: a reader keeps the count it last read, and waits on
    /// [`Barrier::moved_since`] for the next.
    #[must_use]
    pub fn moves(&self) -> u64 {
        self.inner.moved.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Resolves once the session has had a transport event, a close or an
    /// open, since [`Barrier::moves`] read `seen`: at once when it has. The
    /// barrier is lost then, if it stood. Cancel-safe.
    pub async fn moved_since(&self, seen: u64) {
        loop {
            let moved = self.inner.moves.notified();
            tokio::pin!(moved);
            moved.as_mut().enable();
            if self.moves() != seen {
                return;
            }
            moved.await;
        }
    }

    /// The key its round trip asks.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.inner.key
    }
}

/// The zk2 tokens matching `selector`, parsed (§1.1). Keys that are not
/// zk2 keys are left out: the bus is shared (§1.7).
pub async fn tokens(
    session: &zenoh::Session,
    selector: &str,
    timeout: Duration,
) -> Result<Vec<ZkKey>> {
    Ok(liveliness_keys(session, selector, timeout)
        .await?
        .iter()
        .filter_map(|k| parse(k).ok())
        .collect())
}

/// What a descriptor GET found.
#[derive(Debug, Clone)]
pub enum Found {
    /// A descriptor that passes the syntax checks (the contracts are not
    /// at hand, so exposure is not checked: §3.3), with the reply's bytes.
    /// A compact one (§3.3, "The compact form") is its decoding, checked so
    /// too.
    Descriptor(Box<Descriptor>, Vec<u8>),
    /// A reply that fails the descriptor check, with its findings: a JSON
    /// one, or a compact one refused for its bytes (§3.3, "Reading"), its
    /// refusal's token first.
    Invalid(String),
    /// A compact descriptor not read for what the reader does not hold
    /// (§3.3, "Never a guess"): the catalog it names, none held nor one
    /// whose lineage holds it (`unknown_catalog`), an index past the
    /// catalog read through (`unknown_index`), or a revision it lists
    /// (`unknown_revision`); why, its refusal's token first. Never read
    /// through another catalog or revision: what it says is unknown, not a
    /// verdict on the owner (§8.6).
    Unread(String),
    /// No reply. Silence is not a verdict: the instance may be gone, or the
    /// reply may not have crossed.
    Nothing,
}

/// What a reader holds to read a compact descriptor (core §3.3,
/// "Reading"): the deployment catalogs it was given (§8.6) and the
/// revisions in hand, the standard contracts this crate embeds among them
/// ([`crate::standard`]): an owner on a first hop holds no bundle, and its
/// deployment provisions them to each reader (§8.4), so one a compact
/// descriptor names is never retrieved. A compact descriptor's head and
/// catalog name every revision the rest needs, so a reader
/// [`Held::retrieving`] retrieves one it lacks by its fingerprint (§8.4)
/// before it reads the rest. Without a catalog a compact descriptor is
/// [`Found::Unread`] (`unknown_catalog`), never guessed. [`Held::default`]
/// holds no catalog: what [`descriptor()`] reads with. The JSON form needs
/// none of it.
#[derive(Debug, Clone, Default)]
pub struct Held {
    catalogs: Arc<Vec<Catalog>>,
    revisions: Vec<Arc<Contract>>,
    retrieve: bool,
}

impl Held {
    /// The catalogs and the revisions a reader holds, retrieving nothing.
    #[must_use]
    pub fn new(catalogs: Arc<Vec<Catalog>>, revisions: Vec<Arc<Contract>>) -> Held {
        Held {
            catalogs,
            revisions,
            retrieve: false,
        }
    }

    /// A revision a compact descriptor names and this does not hold is
    /// retrieved from its holders (§8.4), each GET bounded by the read's
    /// timeout; one that cannot be had leaves the descriptor unread
    /// (`unknown_revision`).
    #[must_use]
    pub fn retrieving(mut self) -> Held {
        self.retrieve = true;
        self
    }

    /// The deployment catalogs held.
    #[must_use]
    pub fn catalogs(&self) -> &[Catalog] {
        &self.catalogs
    }

    /// The revisions held, as given: the standard contracts a compact
    /// descriptor names are read beside them ([`crate::standard`]).
    #[must_use]
    pub fn revisions(&self) -> &[Arc<Contract>] {
        &self.revisions
    }

    /// The revisions held, and the standard contracts a compact `served`
    /// names through the catalogs held that they lack (§8.4); with the
    /// pairs it names that neither holds, which a reader that retrieves
    /// asks for.
    fn with_standard(&self, served: &Served) -> (Vec<Arc<Contract>>, Vec<(IfaceId, Fingerprint)>) {
        let mut revisions = self.revisions.clone();
        let mut lacked = Vec::new();
        if served.form != Form::Compact {
            return (revisions, lacked);
        }
        let held: Vec<(&IfaceId, Fingerprint)> = self
            .revisions
            .iter()
            .map(|c| (&c.iface, Fingerprint::of(c)))
            .collect();
        for (iface, fp) in served.names(&self.catalogs) {
            if held.iter().any(|(i, f)| **i == iface && *f == fp) {
                continue;
            }
            match crate::standard::contract(&iface, &fp) {
                Some(c) => revisions.push(c),
                None => lacked.push((iface, fp)),
            }
        }
        (revisions, lacked)
    }
}

/// A descriptor's reply as it came (core §3.3, "What carries it"): its
/// form, told by its `Encoding` alone ([`Form::of`]), and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Served {
    pub form: Form,
    pub bytes: Vec<u8>,
}

impl Served {
    /// The reply `sample` carries.
    #[must_use]
    pub fn of(sample: &zenoh::sample::Sample) -> Served {
        Served {
            form: Form::of(&sample.encoding().to_string()),
            bytes: sample.payload().to_bytes().into_owned(),
        }
    }

    /// The revisions a compact descriptor's head names through `catalogs`
    /// (§3.3, "Reading", steps 1 and 2), each entry's once: what a reader
    /// that lacks one retrieves (§8.4) before it reads the rest. None for
    /// the JSON form, and none where the head or the catalog refuses:
    /// [`Served::read`] then says why.
    #[must_use]
    pub fn names(&self, catalogs: &[Catalog]) -> Vec<(IfaceId, Fingerprint)> {
        if self.form != Form::Compact {
            return Vec::new();
        }
        let Ok(pairs) = compact::Head::parse(&self.bytes).and_then(|h| h.pairs(catalogs)) else {
            return Vec::new();
        };
        let mut named: Vec<(IfaceId, Fingerprint)> = Vec::new();
        for e in pairs {
            let pair = (e.iface.clone(), e.contract.clone());
            if !named.contains(&pair) {
                named.push(pair);
            }
        }
        named
    }

    /// Reads it (§3.3): the JSON form checked with no contract, the compact
    /// form decoded with the key it came on, through `catalogs` and
    /// `revisions` ([`compact::decode`]), then checked so too
    /// ([`descriptor::check_descriptor`]). A compact one refused for what
    /// the reader lacks is [`Found::Unread`]; refused for its bytes, or
    /// failing a check, [`Found::Invalid`].
    #[must_use]
    pub fn read(
        self,
        addr: &Addr,
        instance: &InstanceId,
        catalogs: &[Catalog],
        revisions: &[&Contract],
    ) -> Found {
        match self.decode(addr, instance, catalogs, revisions) {
            Ok((d, report)) if !report.has_errors() => Found::Descriptor(Box::new(d), self.bytes),
            Ok((_, report)) => Found::Invalid(findings(&report)),
            Err(not) => not,
        }
    }

    /// The descriptor it reads as, with the checks' report (no contract):
    /// a JSON one that parses (D000 aside, whatever else it draws), a
    /// compact one decoded. `Err` is [`Served::read`]'s answer where none
    /// reads: D000, or a compact one refused.
    ///
    /// # Errors
    /// [`Found::Invalid`] or [`Found::Unread`].
    pub fn decode(
        &self,
        addr: &Addr,
        instance: &InstanceId,
        catalogs: &[Catalog],
        revisions: &[&Contract],
    ) -> std::result::Result<(Descriptor, zenkey_model::diag::Report), Found> {
        match self.form {
            Form::Json => {
                let text = std::str::from_utf8(&self.bytes)
                    .map_err(|_| Found::Invalid("not UTF-8".to_owned()))?;
                match descriptor::check(text, &[]) {
                    (Some(d), report) => Ok((d, report)),
                    (None, report) => Err(Found::Invalid(findings(&report))),
                }
            }
            Form::Compact => compact::decode(&self.bytes, addr, instance, catalogs, revisions)
                .map(|c| {
                    let report = descriptor::check_descriptor(&c.descriptor, &[]);
                    (c.descriptor, report)
                })
                .map_err(|r| refused(r, &self.bytes, catalogs)),
        }
    }
}

/// A report's errors, each `<code> <message>`, joined.
fn findings(report: &zenkey_model::diag::Report) -> String {
    report
        .errors()
        .map(|e| format!("{} {}", e.code, e.message))
        .collect::<Vec<_>>()
        .join("; ")
}

/// A compact descriptor's refusal (§3.3, "Reading"), as a [`Found`]: the
/// reader's lack is [`Found::Unread`], anything else in the bytes
/// [`Found::Invalid`]; each names its token first.
fn refused(r: compact::Refusal, bytes: &[u8], catalogs: &[Catalog]) -> Found {
    use compact::Refusal as R;
    match r {
        R::UnknownCatalog => {
            let named =
                compact::Head::parse(bytes).map_or_else(|_| "?".to_owned(), |h| h.catalog.hex());
            Found::Unread(if catalogs.is_empty() {
                format!(
                    "unknown_catalog: the compact descriptor names catalog {named}, and no \
                     catalog is held (core §8.6)"
                )
            } else {
                format!(
                    "unknown_catalog: the compact descriptor names catalog {named}, which no \
                     catalog held is or succeeds (core §8.6)"
                )
            })
        }
        R::UnknownIndex | R::UnknownRevision => {
            Found::Unread(format!("{}: {r} (core §3.3)", r.token()))
        }
        _ => Found::Invalid(format!(
            "{}: the compact descriptor is refused, {r} (core §3.3)",
            r.token()
        )),
    }
}

/// GETs the descriptor of one instance (§3.3), holding nothing: a compact
/// one is [`Found::Unread`] (`unknown_catalog`), or [`Found::Invalid`]
/// where its head is refused. [`descriptor_held`] reads one through what
/// a reader holds.
pub async fn descriptor(
    session: &zenoh::Session,
    addr: &Addr,
    instance: &InstanceId,
    timeout: Duration,
) -> Result<Found> {
    descriptor_held(session, addr, instance, &Held::default(), timeout).await
}

/// The first reply of one instance's descriptor GET (§3.3), as it came;
/// `None` when none came.
pub async fn descriptor_reply(
    session: &zenoh::Session,
    addr: &Addr,
    instance: &InstanceId,
    timeout: Duration,
) -> Result<Option<Served>> {
    let key = instance_key(addr, instance)?;
    let rx = session
        .get(key.into_keyexpr())
        .consolidation(ConsolidationMode::None)
        .timeout(timeout)
        .with(flume::unbounded::<Reply>())
        .await
        .map_err(zenoh)?;
    let mut rx = crate::wait::Waited::new(rx, timeout);
    while let Some(reply) = rx.next().await {
        let Ok(sample) = reply.result() else { continue };
        return Ok(Some(Served::of(sample)));
    }
    Ok(None)
}

/// GETs the descriptor of one instance (§3.3) and reads it by its form
/// through what `held` holds ([`read_held`]).
pub async fn descriptor_held(
    session: &zenoh::Session,
    addr: &Addr,
    instance: &InstanceId,
    held: &Held,
    timeout: Duration,
) -> Result<Found> {
    Ok(
        match descriptor_reply(session, addr, instance, timeout).await? {
            Some(served) => read_held(session, served, addr, instance, held, timeout).await,
            None => Found::Nothing,
        },
    )
}

/// Reads a descriptor reply that came on `addr`'s instance key (§3.3)
/// through what `held` holds: a compact one's revisions named and not held
/// retrieved first where it retrieves ([`crate::retrieval::revisions`]),
/// each GET waiting at most `timeout`.
pub async fn read_held(
    session: &zenoh::Session,
    served: Served,
    addr: &Addr,
    instance: &InstanceId,
    held: &Held,
    timeout: Duration,
) -> Found {
    let revisions = held_for(session, &served, held, timeout).await;
    let revisions: Vec<&Contract> = revisions.iter().map(|c| &**c).collect();
    served.read(addr, instance, &held.catalogs, &revisions)
}

/// [`Served::decode`] through what `held` holds, as [`read_held`] reads.
pub(crate) async fn decode_held(
    session: &zenoh::Session,
    served: &Served,
    addr: &Addr,
    instance: &InstanceId,
    held: &Held,
    timeout: Duration,
) -> std::result::Result<(Descriptor, zenkey_model::diag::Report), Found> {
    let revisions = held_for(session, served, held, timeout).await;
    let revisions: Vec<&Contract> = revisions.iter().map(|c| &**c).collect();
    served.decode(addr, instance, &held.catalogs, &revisions)
}

/// The revisions `held` holds, the standard ones a compact `served` names,
/// and those it names that neither holds, retrieved where it retrieves.
async fn held_for(
    session: &zenoh::Session,
    served: &Served,
    held: &Held,
    timeout: Duration,
) -> Vec<Arc<Contract>> {
    let (mut revisions, lacked) = held.with_standard(served);
    if held.retrieve && !lacked.is_empty() {
        revisions
            .extend(crate::retrieval::revisions(session, &lacked, &held.revisions, timeout).await);
    }
    revisions
}

/// A descriptor put heard on an instance key (core §3.3: an owner puts
/// each it serves), read by its form through what `held` holds, here and
/// now: no revision is retrieved, since a subscriber's callback cannot
/// wait, so a compact one naming a revision `held` lacks, and no standard
/// one ([`crate::standard`]), is
/// [`Found::Unread`] and its reader asks [`descriptor_held`] instead.
/// `None` for a delete or a key that is no instance key.
#[must_use]
pub fn heard(sample: &zenoh::sample::Sample, held: &Held) -> Option<(Addr, InstanceId, Found)> {
    if sample.kind() != zenoh::sample::SampleKind::Put {
        return None;
    }
    let Ok(ZkKey::Instance { addr, instance }) = parse(sample.key_expr().as_str()) else {
        return None;
    };
    let served = Served::of(sample);
    let (revisions, _) = held.with_standard(&served);
    let revisions: Vec<&Contract> = revisions.iter().map(|c| &**c).collect();
    let found = served.read(&addr, &instance, &held.catalogs, &revisions);
    Some((addr, instance, found))
}

impl Found {
    /// The `meta.zid` its descriptor states (core §3.3), read as zenoh
    /// writes a zid: `None` for no descriptor read, or one that states none,
    /// as a compact one written without its zid does.
    #[must_use]
    pub fn zid(&self) -> Option<u128> {
        match self {
            Self::Descriptor(d, _) => d
                .meta
                .get("zid")
                .and_then(serde_json::Value::as_str)
                .and_then(zenkey_model::timing::zid_value),
            _ => None,
        }
    }

    /// Its descriptor as the JSON form states it (core §3.3), a compact
    /// one's decoding as its JSON twin's members: what a reader of a
    /// descriptor's members by name reads
    /// ([`zenkey_model::redundancy::read_descriptor`]). `None` for no
    /// descriptor read.
    #[must_use]
    pub(crate) fn json(&self) -> Option<serde_json::Value> {
        match self {
            Self::Descriptor(d, _) => serde_json::to_value(&**d).ok(),
            _ => None,
        }
    }

    /// The descriptor, or an error naming why there is none.
    pub fn into_descriptor(self) -> Result<Descriptor> {
        match self {
            Self::Descriptor(d, _) => Ok(*d),
            Self::Invalid(why) | Self::Unread(why) => Err(Error::Descriptor(why)),
            Self::Nothing => Err(Error::Zenoh("no descriptor reply".to_owned())),
        }
    }
}

/// How many descriptor GETs [`serving`] keeps in flight at once.
const DESCRIBE_CONCURRENCY: usize = 64;

/// Who among the services `providers` select serves `iface` now, as core
/// §8.1 finds a provider (#1015):
/// - by its interface token, `zk2/<sys>/<svc>/@zk/alive/<iface>/**`;
/// - or, for an interface in its tokenless set (U22), by an instance token
///   whose descriptor lists the interface `"token": false` (§3.3). The
///   descriptor's mark is the owner's tokenless set as its deployment
///   configured it, so the reader consults no set of its own.
///
/// An exact address holding the token needs no more reads. Any other
/// selection's instance tokens are read too, and the descriptor of each
/// instance of an address holding no token is asked, at most
/// [`DESCRIBE_CONCURRENCY`] at once.
///
/// Each read waits `timeout`, and no read waits past `deadline` when one
/// is given: a reading the deadline cuts short asks nothing more and
/// returns what its reads found, not complete. So a provider an earlier
/// read found is never lost to the deadline ([`crate::consumer::Consumer::wait_for_provider`]).
///
/// It returns what each read established (observer §3.6). A liveliness
/// read possibly incomplete ([`PresenceRead::complete`]), or a descriptor
/// not read ([`crate::client::Present::undescribed`]), leaves the result
/// not complete: a provider missing from it may be there.
/// - **A read through a session cut off is not made:** the first is the
///   error [`Error::CutOff`], and a later one ends the reading, not
///   complete, the tokens already seen kept.
/// - **A descriptor not read** leaves its address in `undescribed`, the
///   result not complete, and why in `errors`: a GET that failed (an
///   error, never a panic: [`descriptor()`] returns every failure, and a
///   task that panicked is read the same), one with no reply (a session
///   cut off by then answers it at once, with nothing, as it answers a
///   liveliness read), one whose reply fails its checks, a compact one
///   (§3.3) read through no catalog `held` holds (`unknown_catalog`) or
///   with a revision it names that cannot be had, never guessed (§8.6),
///   or one the deadline left unasked.
///
/// Each descriptor is read by its form ([`read_held`]): a compact one
/// through the catalogs and the revisions `held` holds, each it lacks
/// retrieved where `held` retrieves.
pub(crate) async fn serving(
    session: &zenoh::Session,
    providers: &[crate::consumer::Provider],
    iface: &IfaceId,
    held: &Held,
    timeout: Duration,
    deadline: Option<tokio::time::Instant>,
) -> Result<crate::client::Present> {
    // The time a read may wait now: `None` once the deadline has come.
    let budget = || match deadline {
        None => Some(timeout),
        Some(d) => Some(timeout.min(d.saturating_duration_since(tokio::time::Instant::now())))
            .filter(|t| !t.is_zero()),
    };
    let mut made = false;
    let mut complete = true;
    let mut errors = Vec::new();
    let mut tokened: BTreeSet<Addr> = BTreeSet::new();
    let mut instances: BTreeSet<(Addr, InstanceId)> = BTreeSet::new();
    'reads: for p in providers {
        let (sys, svc) = p.chunks();
        let alive = format!("zk2/{sys}/{svc}/@zk/alive/{iface}/**");
        let instance = format!("zk2/{sys}/{svc}/@zk/instance/*");
        for selector in [alive, instance] {
            let Some(wait) = budget() else {
                complete = false;
                break 'reads;
            };
            let Some(read) = made_read(session, &selector, wait, &mut made).await? else {
                complete = false;
                break 'reads;
            };
            complete &= read.complete;
            errors.extend(read.errors);
            let mut held = false;
            for key in &read.keys {
                match parse(key) {
                    Ok(ZkKey::Alive { addr, .. }) => {
                        tokened.insert(addr);
                        held = true;
                    }
                    Ok(ZkKey::Instance { addr, instance }) => {
                        instances.insert((addr, instance));
                    }
                    _ => {}
                }
            }
            if held && p.is_exact() {
                break;
            }
        }
    }
    let mut tokenless = BTreeSet::new();
    let mut undescribed = BTreeSet::new();
    let mut not_read = |addr: Addr, instance: &InstanceId, why: String| {
        errors.push(format!("the descriptor of {addr} ({instance}): {why}"));
        undescribed.insert(addr);
    };
    let wanted: Vec<_> = instances
        .into_iter()
        .filter(|(addr, _)| !tokened.contains(addr))
        .collect();
    let mut pending = wanted.into_iter();
    let mut asked: HashMap<tokio::task::Id, (Addr, InstanceId)> = HashMap::new();
    let mut tasks = tokio::task::JoinSet::new();
    loop {
        while tasks.len() < DESCRIBE_CONCURRENCY {
            let Some((addr, instance)) = pending.next() else {
                break;
            };
            let Some(wait) = budget() else {
                not_read(addr, &instance, "not asked: the deadline came".to_owned());
                continue;
            };
            let (session, held) = (session.clone(), held.clone());
            let (a, i) = (addr.clone(), instance.clone());
            let task =
                tasks.spawn(async move { descriptor_held(&session, &a, &i, &held, wait).await });
            asked.insert(task.id(), (addr, instance));
        }
        let Some(joined) = tasks.join_next_with_id().await else {
            break;
        };
        let (id, found) = match joined {
            Ok((id, found)) => (id, found),
            Err(e) => (e.id(), Err(Error::Zenoh(format!("its task failed: {e}")))),
        };
        let Some((addr, instance)) = asked.remove(&id) else {
            continue;
        };
        match found {
            Ok(Found::Descriptor(d, _)) => {
                if lists_tokenless(&d, iface) {
                    tokenless.insert(addr);
                }
            }
            Ok(Found::Invalid(why)) => not_read(addr, &instance, format!("invalid: {why}")),
            Ok(Found::Unread(why)) => not_read(addr, &instance, format!("not read: {why}")),
            Ok(Found::Nothing) => not_read(addr, &instance, "no reply".to_owned()),
            Err(e) => not_read(addr, &instance, e.to_string()),
        }
    }
    // An address that another of its instances shows serving is not unknown.
    undescribed.retain(|a| !tokenless.contains(a));
    complete &= undescribed.is_empty();
    tokened.extend(tokenless);
    Ok(crate::client::Present {
        providers: tokened.into_iter().collect(),
        complete,
        errors,
        undescribed: undescribed.into_iter().collect(),
    })
}

/// [`liveliness_read`] for [`serving`]: `None` for a read not made because
/// the session was cut off after an earlier read was made.
async fn made_read(
    session: &zenoh::Session,
    selector: &str,
    timeout: Duration,
    made: &mut bool,
) -> Result<Option<PresenceRead>> {
    match liveliness_read(session, selector, timeout).await {
        Ok(read) => {
            *made = true;
            Ok(Some(read))
        }
        Err(Error::CutOff { .. }) if *made => Ok(None),
        Err(e) => Err(e),
    }
}

/// Whether `d` lists `iface` as served with no interface token (§3.3,
/// §8.1). A standby is never tokenless (D012).
fn lists_tokenless(d: &Descriptor, iface: &IfaceId) -> bool {
    d.interfaces
        .iter()
        .any(|e| !e.token && !e.standby && e.iface.parse::<IfaceId>().is_ok_and(|i| i == *iface))
}

/// An edge of the data-flow graph (R3): a consumer's role, bound to a
/// provider.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
    /// The consumer's `<system>/<service>`.
    pub consumer: String,
    pub role: String,
    /// The provider's `<system>/<service>`.
    pub provider: String,
}

/// The graph, read from descriptors and interface tokens only, never
/// inferred from traffic (R3). A provider of an interface is a service with
/// its interface token, or whose descriptor lists it (the tokenless set,
/// §8.1). Each role's bindings, exact or wildcard, select among them.
#[must_use]
pub fn edges(descriptors: &[Descriptor], alive: &[ZkKey]) -> Vec<Edge> {
    let mut providers: Vec<(String, Addr)> = alive
        .iter()
        .filter_map(|k| match k {
            ZkKey::Alive { addr, iface, .. } => Some((iface.to_string(), addr.clone())),
            _ => None,
        })
        .collect();
    for d in descriptors {
        if let Ok(addr) = d.service.parse::<Addr>() {
            providers.extend(d.interfaces.iter().map(|e| (e.iface.clone(), addr.clone())));
        }
    }
    let mut out = Vec::new();
    for d in descriptors {
        for r in &d.requires {
            for b in &r.bindings {
                let Ok(pattern) = crate::consumer::Provider::parse(b) else {
                    continue;
                };
                for (iface, addr) in &providers {
                    if *iface == r.interface && pattern.matches(addr) {
                        out.push(Edge {
                            consumer: d.service.clone(),
                            role: r.role.clone(),
                            provider: addr.to_string(),
                        });
                    }
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The barrier key (#851): the scope's chunks to its first `@zk`, then
    /// `settle`; a foreign scope's is fixed. None is a token key, under any
    /// namespace.
    #[test]
    fn a_barrier_key_is_the_scopes_control_subtree_and_no_token() {
        for (scope, key) in [
            ("zk2/*/*/@zk/instance/*", "zk2/*/*/@zk/settle"),
            ("zk2/*/*/@zk/alive/**", "zk2/*/*/@zk/settle"),
            ("zk2/h1/tc/@zk/**", "zk2/h1/tc/@zk/settle"),
            (
                "zk2/h1/tc/@zk/instance/000000000000000a",
                "zk2/h1/tc/@zk/settle",
            ),
            ("site-a/zk2/*/*/@zk/member/**", "site-a/zk2/*/*/@zk/settle"),
            ("group/**", FOREIGN_BARRIER),
            ("robot/*/alive", FOREIGN_BARRIER),
        ] {
            assert_eq!(barrier_key(scope), key, "{scope}");
            let ke = zenoh::key_expr::KeyExpr::try_from(key).expect("a key expression");
            assert_eq!(ke.as_str(), key, "canonical");
            for token in [
                "zk2/h1/tc/@zk/instance/000000000000000a",
                "zk2/h1/tc/@zk/alive/nav.v2/000000000000000a/3fa9c2d41b7e9a01",
                "zk2/h1/tc/@zk/member/nav.v2/settle/0001",
                "site-a/zk2/h1/tc/@zk/instance/settle",
            ] {
                let t = zenoh::key_expr::KeyExpr::try_from(token).unwrap();
                assert!(!ke.intersects(&t), "{key} matches the token {token}");
            }
        }
    }
}
