//! #1317: `check conform`'s window opens once every subscription of its
//! suite stands, so each one listens for at least the window asked.
//!
//! The suite declares one subscription per exposed stream, state and event
//! resource, one after another. With the window's end set before them, the
//! last declared would listen for the window less the time the others
//! take, which on a loaded host is all of a 2 s window: every event then
//! reads as never heard.
//!
//! This runs the suite on a bus, where a declaration costs what it costs.
//! `bus::conform`'s `window_tests` show the same on a paused clock,
//! whatever one costs.
//!
//! `Heard::listened` is read when a subscription's listening ends, and the
//! suite's subscriptions end one after another after the window does: each
//! value also holds the time the ones before it took to end. So the window
//! here is the issue's 2 s, and must stay well above what the declarations
//! and those ends take together. Under a window the declarations outlast,
//! the last declared's `listened` holds that ending time alone, which
//! grows with the host's load: a slower host would hide the shortfall.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

mod util;
use util::zk2::{T, addr, client, eventually, example, router};

use zenkey_fleet::bus::presence::{Scope, service_listing};
use zenkey_fleet::model::catalog::Revision;
use zenkey_fleet::report::{Asked, ContractSource, DescriptorAnswer};
use zenkey_fleet::{GenPattern, GenSpec, gen_plan, run_gen};
use zenkey_model::authoring::Kind;

const ADDRESS: &str = "site-a/rf0";

/// zenoh-modem's contract, the issue's: 106 data resources, 14 of them
/// collections. In a debug build on an idle host their declarations take
/// over half a second together, and their subscriptions a fifth of a
/// second to end: under half of the window below.
const CONTRACT: &str = "zenoh-modem/modem.v3";

/// Every subscription of the suite listened for the window, the last
/// declared as the first: none is short of it by the others' declarations.
/// Only `listened` is compared with the window, and no arrival is counted.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn every_subscription_of_the_suite_listens_for_the_window() {
    let (_r, ep) = router(None).await;
    let (owners, tool, raw) = (client(&ep).await, client(&ep).await, client(&ep).await);
    let revision = Arc::new(Revision::from_contract(
        example(CONTRACT),
        ContractSource::File,
    ));
    let data = revision
        .contract()
        .resources
        .iter()
        .filter(|r| r.kind != Kind::Operation)
        .count();
    assert!(
        data >= 100,
        "{CONTRACT} has {data} data resources: too few to tell the window from their declarations"
    );

    let spec = GenSpec {
        address: addr(ADDRESS),
        revisions: vec![Arc::clone(&revision)],
        members: Vec::new(),
        bindings: BTreeMap::new(),
        rate_hz: Some(2.0),
        pattern: GenPattern::Steady,
        duration: Duration::from_secs(120),
        seed: 1317,
        tool: "conform_window test".into(),
        elect: None,
        run_store: None,
        catalog: None,
        owner_heartbeat: false,
    };
    let plan = gen_plan(&spec).expect("a plan");
    let (up, came_up) = tokio::sync::oneshot::channel();
    let owner = tokio::spawn({
        let spec = spec.clone();
        async move {
            run_gen(&owners, &spec, &plan, |i| {
                let _ = up.send(i.to_owned());
            })
            .await
        }
    });
    came_up.await.expect("the mock owner came up");
    // `check conform` reads presence once: the owner's descriptor reaches
    // the tool before the suite reads it (#1028).
    eventually("the owner is listed with its descriptor", || async {
        service_listing(&tool, &Scope::all(), T)
            .await
            .is_ok_and(|l| {
                l.services
                    .iter()
                    .filter(|s| s.address == ADDRESS)
                    .flat_map(|s| s.instances.iter())
                    .any(|i| matches!(i.descriptor, Asked::Asked(DescriptorAnswer::Served { .. })))
            })
    })
    .await;

    let bus = zenkey_fleet::DoctorBus {
        session: tool.clone(),
        raw,
        namespace: String::new(),
        watch: None,
    };
    let spec = zenkey_fleet::ConformSpec {
        timeout: T,
        window: Duration::from_secs(2),
        call_all: false,
        seed: 0,
        trust_admin: false,
        calls_granted: false,
        clocks_synced: true,
        routers: zenkey_model::budget::Routers::default(),
        skip: zenkey_fleet::bus::conform::Skipped::default(),
        first_hop: false,
    };
    // The revision held offline too: the suite asks its holders once, and
    // reads with this one where none answers yet (core §8.4).
    let mut held = zenkey_fleet::ContractSet::new();
    held.insert((*revision).clone());
    let obs = zenkey_fleet::bus::conform::observe(
        &bus,
        &held,
        &zenkey_fleet::Catalogs::default(),
        addr(ADDRESS),
        revision.iface().clone(),
        None,
        spec,
    )
    .await;
    owner.abort();
    let _ = owner.await;

    assert_eq!(
        obs.heard.len(),
        data,
        "one subscription per data resource: {:?}",
        obs.heard.keys().collect::<Vec<_>>()
    );
    let mut short = Vec::new();
    for (name, heard) in &obs.heard {
        let h = heard
            .as_ref()
            .unwrap_or_else(|e| panic!("{name} was not subscribed: {e}"));
        if h.listened < spec.window {
            short.push(format!(
                "{name} listened {:.1} ms, {:.1} ms short",
                h.listened.as_secs_f64() * 1e3,
                (spec.window - h.listened).as_secs_f64() * 1e3
            ));
        }
    }
    assert!(
        short.is_empty(),
        "{} of {} subscriptions listened for less than the {} ms window:\n{}",
        short.len(),
        obs.heard.len(),
        spec.window.as_millis(),
        short.join("\n")
    );
}
