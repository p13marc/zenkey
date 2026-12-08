//! Coverage: what this window has asked the bus to keep telling it (#175).
//!
//! Every function here takes the monitor rather than a session, because a watch
//! is a declaration against the *pump*, not a query against the bus. That the
//! monitor lives in the app's observation half and the timeout in its
//! deployment half is the honest statement that a watch is coverage over a
//! deployment.

use std::sync::Arc;

use iced::Task;
use zenkey_fleet::{Monitor, MonitorSpec, WatchId};

use crate::message::{BusMsg, DeploymentMsg, Message, SubjectMsg};
use crate::services::ServiceError;

/// Start the pump: zk2's monitor on the session in no namespace (#614,
/// FL6b), so a wire selector reaches any key on the bus.
///
/// No data-plane selectors: watches are lazy and opt-in (issue #85). No
/// liveliness either since #614 (FL6a): presence is zk2's instance and
/// interface tokens, read by its own monitor on the session in the
/// namespace ([`start_presence`]).
pub fn start_monitor(session: zenoh::Session, max_keys: usize) -> Task<Message> {
    Task::perform(
        async move {
            Monitor::start(
                &session,
                MonitorSpec {
                    selectors: vec![],
                    max_keys,
                    ..Default::default()
                },
            )
            .await
            .map(Arc::new)
            .map_err(ServiceError::of)
        },
        |r| Message::Bus(BusMsg::MonitorStarted(r)),
    )
}

/// End the pump with its teardown **acknowledged** — every watch undeclared
/// and waited for, rather than left to a dropped handle.
///
/// Reopening the session builds a new monitor over the same keys, and the old
/// one's subscribers were undeclaring in the background while the new one's
/// were declaring. [`Monitor::shutdown`] consumes the monitor and zengui holds
/// it through an `Arc` (every watch service takes one), so this can only make
/// the acknowledged teardown when this handle is the last — which it normally
/// is, the other clones living inside watch tasks that have already finished.
/// When it is not, dropping the clone falls back to `Drop`'s abort, which is
/// exactly what happened before and no worse.
pub fn shutdown(monitor: Arc<Monitor>) -> Task<Message> {
    Task::future(async move {
        match Arc::try_unwrap(monitor) {
            Ok(monitor) => {
                if let Err(e) = monitor.shutdown().await {
                    tracing::warn!("monitor shutdown: {e}");
                }
            }
            Err(shared) => {
                tracing::debug!("monitor still shared on teardown; falling back to drop");
                drop(shared);
            }
        }
    })
    .discard()
}

/// Start the presence monitor on a watch session of its own for
/// `namespace`, in no namespace on its wire keys (#614, FL6a; #830, #875):
/// zk2's three token selectors and nothing else
/// (`MonitorSpec::with_presence`), its own broadcast, and no stats ticks
/// worth the name — zenwatch's shape. The session in the namespace makes
/// the presence link's reads and holds no liveliness subscriber (core
/// §8.1, 0.37); the watch session goes with the monitor. Lands on
/// `PresenceStarted` with the namespace it was started in, so one the
/// window has since left is dropped.
pub fn start_presence(
    transport: crate::services::link::Transport,
    namespace: String,
) -> Task<Message> {
    Task::perform(
        async move {
            let spec = MonitorSpec {
                // Presence moves arrive as events; a stats tick on a monitor
                // that watches no samples would be noise.
                stats_tick: std::time::Duration::from_secs(3600),
                ..MonitorSpec::default()
            }
            .with_presence(&zenkey_fleet::PresenceScope::all());
            let r = match crate::services::link::watch_session(&namespace, &transport).await {
                Ok(watch) => Monitor::start_watch(&watch, spec)
                    .await
                    .map(Arc::new)
                    .map_err(ServiceError::of),
                Err(e) => Err(e),
            };
            (namespace, r)
        },
        |(namespace, r)| Message::Bus(BusMsg::PresenceStarted(namespace, r)),
    )
}

/// Watch one subtree, seeding it first (issue #92).
///
/// The seed is what makes an observation honest on arrival: current state comes
/// before live traffic, through the same merge discipline as everything else,
/// so an empty pane means "nothing is there" rather than "nothing has happened
/// since you looked". It reads with the contracts in hand, `store` (those
/// given offline and those retrieved by fingerprint), so a complete
/// snapshot's omission rule drops a key its owner deleted beyond its window
/// (core §4.2; #977's E4).
pub fn subtree(
    monitor: Arc<Monitor>,
    path: String,
    selector: String,
    policy: zenkey_fleet::SeedPolicy,
    store: zenkey_fleet::BundleStore,
) -> Task<Message> {
    Task::perform(
        async move {
            monitor
                .watch_seeded_with(&selector, policy, &store)
                .await
                .map_err(ServiceError::of)
        },
        move |r| Message::Subject(SubjectMsg::WatchStarted(path.clone(), r)),
    )
}

/// Release one subtree's watch.
pub fn release(monitor: Arc<Monitor>, path: String, id: WatchId) -> Task<Message> {
    Task::perform(
        async move { monitor.unwatch(id).await.map_err(ServiceError::of) },
        move |r| Message::Subject(SubjectMsg::WatchReleased(path.clone(), r)),
    )
}

/// Watch the whole active scope preset.
///
/// A failure per selector is warned and skipped rather than aborting the rest:
/// a scope is several selectors, and one that will not declare does not make
/// the others untrue.
pub fn scope(
    monitor: Arc<Monitor>,
    selectors: Vec<String>,
    policy: zenkey_fleet::SeedPolicy,
    store: zenkey_fleet::BundleStore,
) -> Task<Message> {
    Task::perform(
        async move {
            let mut ids = Vec::new();
            for sel in &selectors {
                // A selector that names `@op` (a custom scope can) is
                // watched, and never seeded (#614, FL6b): both seed legs
                // GET it, and a GET on an operation's key is a call.
                let policy = if crate::scope::names_operation(sel) {
                    zenkey_fleet::SeedPolicy {
                        history: false,
                        state: false,
                        ..policy
                    }
                } else {
                    policy
                };
                match monitor.watch_seeded_with(sel, policy, &store).await {
                    Ok(id) => ids.push(id),
                    Err(e) => tracing::warn!("scope watch {sel}: {e}"),
                }
            }
            ids
        },
        |r| Message::Deployment(DeploymentMsg::ScopeWatchesStarted(r)),
    )
}

/// Watch the scope across a constrained face (#990 V7; core §8.5,
/// observer §7.5): each of `selectors`, the face scope's or narrowed to
/// it, unseeded, declared again after two horizons of silence where the
/// face's medium repairs no lost frame, and repaired beside that and each later two, a
/// selector with no horizon beside the others, as zenctl's
/// `FaceScope::watch` does.
pub fn scope_across(
    monitor: Arc<Monitor>,
    scope: Arc<zenkey_fleet::FaceScope>,
    selectors: Vec<String>,
) -> Task<Message> {
    Task::perform(
        async move {
            let redeclares = scope
                .far()
                .is_some_and(zenkey_model::link::FarSide::redeclares);
            let mut ids = Vec::new();
            for sel in &selectors {
                let watched = if redeclares {
                    monitor.watch_across(sel, scope.horizon(sel)).await
                } else {
                    monitor.watch(sel).await
                };
                match watched {
                    Ok(id) => ids.push(id),
                    Err(e) => tracing::warn!("scope watch {sel}: {e}"),
                }
            }
            ids
        },
        |r| Message::Deployment(DeploymentMsg::ScopeWatchesStarted(r)),
    )
}

/// Release every scope watch.
pub fn release_scope(monitor: Arc<Monitor>, ids: Vec<WatchId>) -> Task<Message> {
    Task::perform(
        async move {
            for id in ids {
                if let Err(e) = monitor.unwatch(id).await {
                    tracing::warn!("scope unwatch: {e}");
                }
            }
            Ok(())
        },
        |r| Message::Deployment(DeploymentMsg::ScopeWatchesReleased(r)),
    )
}
