//! Shared fixtures for the bus tests: **ephemeral ports**, and the two or
//! three session shapes every suite opens.
//!
//! Every suite used to hard-code a port and a header comment claiming it was
//! "disjoint from every other test binary" — a range carved up by hand from
//! 7461 to 7551, forty-odd of them. It had already stopped being true
//! (`expect.rs` and `doctor_listen.rs` both claimed 7535-7536), and it could
//! never be true of the case that actually bites: **two `cargo test` runs at
//! once**, on one machine, in two checkouts or two shells. Then the ports
//! collide with themselves and suites fail for a reason that has nothing to
//! do with the code under test.
//!
//! `session_open.rs` already had the technique: ask the OS for a free port
//! (`TcpListener::bind("127.0.0.1:0")`), take its number, and let it go.
//! Nothing here names a port, so nothing here can collide with a port.

// Each suite includes the whole module and uses the part it needs.
#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The engine, run against a test bus (#614, FL2).
pub mod engine;

/// How long a bus test waits before calling a hang a hang (#371).
///
/// **This is a net, not an assertion.** Every use of it is wrapped around a
/// `recv()` that returns the instant its event arrives, so a generous value
/// costs a passing run nothing and costs a hanging run only the wait. What a
/// tight value costs is a *false* failure: these suites run in one
/// `cargo test --workspace` job alongside every other test binary, and under
/// that load a settle that normally takes milliseconds can take seconds.
///
/// Two of them at five seconds were the whole of #371 — read as "the seed
/// task outlived its monitor" and "presence did not meet", neither of which
/// was true. A timeout that is *the property under test* still has to be
/// tight; none of these are.
pub const SETTLE: Duration = Duration::from_secs(20);

/// The endpoint a test listener binds: loopback, the port chosen by the OS
/// at bind time. Read back what it got with [`bound`].
pub const ANY_PORT: &str = "tcp/127.0.0.1:0";

/// Where a listener opened on [`ANY_PORT`] actually listens.
///
/// The listener binds port 0 itself and this reads back what zenoh bound, so
/// no port is ever learned from one socket and then handed to another (#527).
/// The old helper did exactly that — bind, read the number, drop, let zenoh
/// bind next — and in that window any socket on the box could be given the
/// port, a concurrent run's *outgoing* connection included: one run in
/// eighteen of six concurrent live suites failed with EADDRINUSE.
pub async fn bound(session: &zenoh::Session) -> String {
    session
        .info()
        .locators()
        .await
        .into_iter()
        .map(|l| l.to_string())
        .find(|l| l.starts_with("tcp/127.0.0.1:"))
        .expect("a loopback tcp listener")
}

/// Two in-process peers on a fresh port: one listening, one connected to it.
/// No scouting, no external router — the fixture nearly every suite opens.
pub async fn peer_pair() -> (zenoh::Session, zenoh::Session) {
    let listen = zenkey_fleet::bus::session::open(&[], &[ANY_PORT.to_string()], false)
        .await
        .expect("listener session");
    let endpoint = bound(&listen).await;
    let connect = zenkey_fleet::bus::session::open(std::slice::from_ref(&endpoint), &[], false)
        .await
        .expect("connector session");
    (listen, connect)
}

/// The same pair, with the listener **stamping what it publishes** — a fleet
/// with `timestamping.enabled`, which the seed, stamper and `@adv` cache
/// fixtures need (an AdvancedPublisher's sequencing is timestamp-based).
pub async fn timestamping_pair() -> (zenoh::Session, zenoh::Session) {
    let mut cfg = zenoh::Config::default();
    cfg.insert_json5("scouting/multicast/enabled", "false").ok();
    cfg.insert_json5("timestamping/enabled", "true").ok();
    cfg.insert_json5("listen/endpoints", &format!("[\"{ANY_PORT}\"]"))
        .ok();
    let listen = zenoh::open(cfg).await.expect("timestamping session");
    let endpoint = bound(&listen).await;
    let connect = zenkey_fleet::bus::session::open(std::slice::from_ref(&endpoint), &[], false)
        .await
        .expect("connector session");
    (listen, connect)
}

/// A config file enabling the admin space, for the `open_with_config`
/// passthrough the topology fixtures dogfood (#122).
///
/// Uniquely named for the same reason the ports are ephemeral: two runs at
/// once must not write — or delete — each other's fixture.
pub fn admin_config() -> std::path::PathBuf {
    static NTH: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "zenwatch-admin-{}-{}.json5",
        std::process::id(),
        NTH.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&path, r#"{ adminspace: { enabled: true } }"#).expect("write admin config");
    path
}

/// A TCP relay to `upstream` that a test cuts and heals, as the fleet's
/// `watch_reopen.rs` has one. A test cuts every session that dials it at
/// once, where a router closes its transports one by one, and orders who
/// is back first after a restart, where each session reconnects on a
/// timer of its own (#1028).
pub struct Relay {
    pub endpoint: String,
    cut: Arc<AtomicBool>,
    conns: Arc<Mutex<Vec<tokio::task::AbortHandle>>>,
}

impl Relay {
    pub async fn to(upstream: &str) -> Relay {
        let target = upstream.trim_start_matches("tcp/").to_owned();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a relay's listener");
        let endpoint = format!("tcp/{}", listener.local_addr().expect("its address"));
        let cut = Arc::new(AtomicBool::new(false));
        let conns: Arc<Mutex<Vec<tokio::task::AbortHandle>>> = Arc::default();
        let (c, cs, here) = (Arc::clone(&cut), Arc::clone(&conns), endpoint.clone());
        tokio::spawn(async move {
            loop {
                let mut down = match listener.accept().await {
                    Ok((down, _)) => down,
                    // Said, since a relay that accepts nothing more fails
                    // its test far from here, at a wait for a session.
                    Err(e) => {
                        eprintln!("the relay at {here} accepts nothing more: {e}");
                        break;
                    }
                };
                if c.load(Ordering::SeqCst) {
                    continue;
                }
                let Ok(mut up) = tokio::net::TcpStream::connect(&target).await else {
                    continue;
                };
                // The flag is read again under the list's lock, which
                // `cut` takes once the flag is set: a cut made during the
                // connect finds this connection's handle, or is found here.
                let mut conns = cs.lock().expect("not poisoned");
                if !c.load(Ordering::SeqCst) {
                    let h = tokio::spawn(async move {
                        let _ = tokio::io::copy_bidirectional(&mut down, &mut up).await;
                    });
                    conns.push(h.abort_handle());
                }
            }
        });
        Relay {
            endpoint,
            cut,
            conns,
        }
    }

    /// Closes every connection it carries, one still being set up
    /// included, and refuses new ones.
    pub fn cut(&self) {
        self.cut.store(true, Ordering::SeqCst);
        for c in self.conns.lock().expect("not poisoned").drain(..) {
            c.abort();
        }
    }

    /// Carries connections again.
    pub fn heal(&self) {
        self.cut.store(false, Ordering::SeqCst);
    }
}

/// The zk2 suites' shape (#614, FL2), as the fleet's own
/// (`zenkey-fleet/tests/util/zk2.rs`): routers are routers, and owners and
/// the daemon are client sessions of them.
pub mod zk2 {
    use std::path::Path;
    use std::time::Duration;

    use zenkey::{Implementation, Service, ServiceBuilder};
    use zenkey_model::contract::{Contract, load_path};

    /// The scenarios' reply timeout (`spec/scenarios/README.md`: 1 s).
    pub const T: Duration = Duration::from_secs(1);

    fn base_config() -> zenoh::Config {
        let mut c = zenoh::Config::default();
        c.insert_json5("scouting/multicast/enabled", "false")
            .expect("config");
        c.insert_json5("scouting/gossip/enabled", "false")
            .expect("config");
        c
    }

    /// A router listening on an ephemeral port, and the endpoint it listens
    /// on.
    pub async fn router() -> (zenoh::Session, String) {
        let mut c = base_config();
        c.insert_json5("mode", "\"router\"").expect("config");
        c.insert_json5("listen/endpoints", &format!("[\"{}\"]", super::ANY_PORT))
            .expect("config");
        let r = zenoh::open(c).await.expect("router");
        let ep = super::bound(&r).await;
        (r, ep)
    }

    /// A client of the router at `endpoint`, in `namespace` if given.
    pub async fn client_ns(endpoint: &str, namespace: Option<&str>) -> zenoh::Session {
        let mut c = base_config();
        c.insert_json5("mode", "\"client\"").expect("config");
        c.insert_json5("connect/endpoints", &format!("[\"{endpoint}\"]"))
            .expect("config");
        if let Some(ns) = namespace {
            c.insert_json5("namespace", &format!("\"{ns}\""))
                .expect("config");
        }
        zenoh::open(c).await.expect("client")
    }

    pub async fn client(endpoint: &str) -> zenoh::Session {
        client_ns(endpoint, None).await
    }

    /// The daemon's sessions for a deployment at `namespace` on the router
    /// at `endpoint`: one in the namespace, one in none, and a watch session
    /// of each kind for the live readers' liveliness subscribers (#830),
    /// each in no namespace on the wire keys (#875), as
    /// `zenwatch::bus::BusSettings::sessions` opens them.
    pub async fn daemon_bus(endpoint: &str, namespace: &str) -> zenwatch::bus::Sessions {
        let ns = (!namespace.is_empty()).then_some(namespace);
        let watch_for = async |namespace: &str| {
            zenkey_fleet::WatchSession::new(&client(endpoint).await, namespace)
                .expect("a watch session")
        };
        zenwatch::bus::Sessions {
            bus: zenkey_fleet::DoctorBus {
                session: client_ns(endpoint, ns).await,
                raw: client(endpoint).await,
                namespace: namespace.to_string(),
                watch: Some(watch_for(namespace).await),
            },
            raw_watch: Some(watch_for("").await),
        }
    }

    /// A contract from the runtime's scenario set (`zenkey/tests/contracts/`).
    pub fn scenario(name: &str) -> Contract {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../zenkey/tests/contracts/{name}.toml"));
        let l = load_path(&path);
        l.contract
            .unwrap_or_else(|| panic!("{name} does not load:\n{}", l.report))
    }

    /// A contract from `examples/zk2/`, by its path without `.toml`.
    pub fn example(path: &str) -> Contract {
        let full =
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../examples/zk2/{path}.toml"));
        let l = load_path(&full);
        l.contract
            .unwrap_or_else(|| panic!("{path} does not load:\n{}", l.report))
    }

    pub fn config(address: &str) -> zenkey::ServiceConfig {
        zenkey::ServiceConfig::new(address.parse().expect("an address"))
    }

    /// Brings up `cfg` implementing every contract, every resource it can
    /// expose exposed.
    pub async fn bring_up(
        session: &zenoh::Session,
        cfg: zenkey::ServiceConfig,
        cs: &[Contract],
    ) -> Service {
        let mut b = ServiceBuilder::new(session, cfg);
        for c in cs {
            let id = c.iface.clone();
            b.implement(Implementation::new(c.clone()))
                .expect("implement");
            for r in &c.resources {
                let _ = b.expose(&id, &zenkey::implementation::resource_name(r));
            }
        }
        b.start().await.expect("start")
    }

    /// Polls `f` until it holds, failing after [`super::SETTLE`].
    pub async fn eventually<F, Fut>(what: &str, mut f: F)
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = bool>,
    {
        let deadline = tokio::time::Instant::now() + super::SETTLE;
        while !f().await {
            assert!(tokio::time::Instant::now() < deadline, "never: {what}");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// Until a liveliness read of `selector` on `session` holds exactly `n`
    /// tokens, complete.
    pub async fn tokens(session: &zenoh::Session, selector: &str, n: usize) {
        eventually(&format!("{n} token(s) on {selector}"), || async {
            zenkey_fleet::liveliness_read(session, selector, T)
                .await
                .is_ok_and(|r| r.complete && r.keys.len() == n)
        })
        .await;
    }
}
