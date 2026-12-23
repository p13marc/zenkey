//! A revoked certificate (core §11.2; `spec/scenarios/security.md` §5;
//! #1283), judged by zenoh itself: routers that link to each other over
//! mTLS, told apart by the common names of their certificates.

mod util;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use util::SETTLE;
use util::pki::{Pki, own_process};
use zenkey_fleet::report::{AclPermission, Enrollment};
use zenkey_fleet::{AclOptions, ContractSet, acl_plan_json5, plan_acl};

/// How long what must not arrive is waited for, after what must has come.
const QUIET: Duration = Duration::from_millis(700);

struct Router {
    session: zenoh::Session,
    tcp: String,
    tls: Option<String>,
}

/// A router that listens on `tcp`, and on `tls` with `cn`'s certificate when
/// given, opens a link to each of `to`, and holds `extra` in its
/// configuration.
async fn router(tls: Option<(&Pki, &str)>, to: &[&str], extra: &str) -> Router {
    let (listen, link) = match tls {
        None => (String::new(), String::new()),
        Some((pki, cn)) => (
            ", \"tls/127.0.0.1:0\"".to_owned(),
            format!("transport: {{ link: {{ tls: {} }} }},\n", pki.router(cn)),
        ),
    };
    let text = format!(
        "{{\n  mode: \"router\",\n  \
         scouting: {{ multicast: {{ enabled: false }}, gossip: {{ enabled: false }} }},\n  \
         listen: {{ endpoints: [\"{}\"{listen}] }},\n  \
         connect: {{ endpoints: {to:?} }},\n{link}{extra}}}\n",
        util::ANY_PORT,
    );
    let config = zenoh::Config::from_json5(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    let session = zenoh::open(config).await.expect("a router");
    let mut locators = session.info().locators().await.into_iter();
    Router {
        tcp: util::bound(&session).await,
        tls: locators.find_map(|l| {
            let l = l.to_string();
            l.starts_with("tls/127.0.0.1:").then_some(l)
        }),
        session,
    }
}

impl Router {
    fn tls(&self) -> &str {
        self.tls.as_deref().expect("a tls listener")
    }

    async fn client(&self) -> zenoh::Session {
        let mut c = zenoh::Config::default();
        for (k, v) in [
            ("mode", "\"client\"".to_owned()),
            ("scouting/multicast/enabled", "false".to_owned()),
            ("connect/endpoints", format!("[{:?}]", self.tcp)),
        ] {
            c.insert_json5(k, &v).unwrap();
        }
        zenoh::open(c).await.expect("a client")
    }

    /// Waits for the link to `other` to be up on this side.
    async fn holds(&self, other: &Router) {
        let start = Instant::now();
        while !(self.session.info().routers_zid().await).any(|z| z == other.session.zid()) {
            assert!(start.elapsed() < SETTLE, "no link to {}", other.tcp);
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

type Got = Arc<Mutex<Vec<String>>>;

/// Every sample of `selectors`, as its key.
async fn subscribe(s: &zenoh::Session, selectors: &[&str]) -> Got {
    let got: Got = Arc::default();
    for key in selectors {
        let g = Arc::clone(&got);
        s.declare_subscriber((*key).to_owned())
            .callback(move |smp| g.lock().unwrap().push(smp.key_expr().as_str().to_owned()))
            .background()
            .await
            .expect("a subscriber");
    }
    got
}

fn holds(got: &Got, key: &str) -> bool {
    got.lock().unwrap().iter().any(|k| k == key)
}

/// Puts each of `keys` until `until` says so.
async fn put_until(puts: &[(&zenoh::Session, String)], until: impl Fn() -> bool) {
    let start = Instant::now();
    while !until() {
        assert!(start.elapsed() < SETTLE, "still waiting");
        for (from, key) in puts {
            from.put(key, "x").await.unwrap();
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// zenoh matches a certificate's common name on a transport between two
/// routers, whichever end opened its link, as it does for a client's
/// session. N denies `demo/**` to R's name and `other/**` to one that is
/// not there: `other/**` crosses, and `demo/**` does not, either way.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_certificate_name_is_matched_between_two_routers() {
    if !own_process("a_certificate_name_is_matched_between_two_routers") {
        return;
    }
    let pki = Pki::mint(&["node-r"]);
    let block = "access_control: { enabled: true, default_permission: \"allow\",\n  \
         rules: [{ id: \"demo\", permission: \"deny\", flows: [\"ingress\", \"egress\"],\n    \
         messages: [\"put\", \"declare_subscriber\"], key_exprs: [\"demo/**\"] },\n  \
         { id: \"other\", permission: \"deny\", flows: [\"ingress\", \"egress\"],\n    \
         messages: [\"put\", \"declare_subscriber\"], key_exprs: [\"other/**\"] }],\n  \
         subjects: [{ id: \"r\", cert_common_names: [\"node-r\"] },\n  \
         { id: \"x\", cert_common_names: [\"node-x\"] }],\n  \
         policies: [{ rules: [\"demo\"], subjects: [\"r\"] },\n  \
         { rules: [\"other\"], subjects: [\"x\"] }] },\n";
    for n_opens in [false, true] {
        let (n, r);
        if n_opens {
            r = router(Some((&pki, "node-r")), &[], "").await;
            n = router(Some((&pki, "n")), &[r.tls()], block).await;
        } else {
            n = router(Some((&pki, "n")), &[], block).await;
            r = router(Some((&pki, "node-r")), &[n.tls()], "").await;
        }
        let (near, far) = (n.client().await, r.client().await);
        let at_n = subscribe(&near, &["**"]).await;
        let at_r = subscribe(&far, &["**"]).await;
        let puts: Vec<(&zenoh::Session, String)> = ["demo", "other"]
            .iter()
            .flat_map(|k| [(&far, format!("{k}/r")), (&near, format!("{k}/n"))])
            .collect();
        put_until(&puts, || holds(&at_n, "other/r") && holds(&at_r, "other/n")).await;
        tokio::time::sleep(QUIET).await;
        let at = format!("N opens: {n_opens}");
        assert!(!holds(&at_n, "demo/r"), "{at}: into N");
        assert!(!holds(&at_r, "demo/n"), "{at}: out of N");
    }
}

/// The block `acl gen` plans for a deployment that names a revoked
/// certificate and enrolls nobody, a fleet's mesh today. N links to G, whose
/// certificate is good, and to R, whose is not. What a client of G puts,
/// serves and reads crosses N, on each kind of key; nothing of R's does,
/// although its link is up.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_revoked_routers_link_is_up_and_carries_nothing() {
    if !own_process("a_revoked_routers_link_is_up_and_carries_nothing") {
        return;
    }
    let pki = Pki::mint(&["node-g", "node-r"]);
    let plan = plan_acl(
        &Enrollment {
            revoked: vec!["node-r".to_owned()],
            ..Enrollment::default()
        },
        &ContractSet::new(),
        &AclOptions {
            default_permission: AclPermission::Allow,
            ..AclOptions::default()
        },
    )
    .expect("a plan of a revoked list alone");
    let n = router(Some((&pki, "n")), &[], &acl_plan_json5(&plan)).await;
    let g = router(Some((&pki, "node-g")), &[n.tls()], "").await;
    let r = router(Some((&pki, "node-r")), &[n.tls()], "").await;
    n.holds(&g).await;
    n.holds(&r).await;

    const KINDS: [&str; 6] = [
        "zk2/h1/tc/i.v1/state",
        "zk2/h1/tc/i.v1/@state",
        "zk2/h1/tc/i.v1/@stream",
        "zk2/h1/tc/i.v1/@op",
        "zk2/h1/tc/@zk",
        "other/application",
    ];
    let every: Vec<String> = KINDS.iter().map(|k| format!("{k}/**")).collect();
    let every: Vec<&str> = every.iter().map(String::as_str).collect();
    let (at_n, at_g, at_r) = (n.client().await, g.client().await, r.client().await);
    let heard_n = subscribe(&at_n, &every).await;
    let heard_g = subscribe(&at_g, &every).await;
    let heard_r = subscribe(&at_r, &every).await;
    // Each serves a key of its own, and declares a token.
    let mut kept = Vec::new();
    for (s, who) in [(&at_n, "n"), (&at_g, "g"), (&at_r, "r")] {
        let key = format!("zk2/h1/tc/i.v1/state/served/{who}");
        let own = key.clone();
        s.declare_queryable(key)
            .callback(move |q| {
                use zenoh::Wait;
                let _ = q.reply(own.clone(), "x").wait();
            })
            .background()
            .await
            .expect("a queryable");
        kept.push(
            s.liveliness()
                .declare_token(format!("zk2/h1/tc/@zk/alive/{who}"))
                .await
                .expect("a token"),
        );
    }
    let puts: Vec<(&zenoh::Session, String)> = KINDS
        .iter()
        .flat_map(|k| {
            [(&at_r, "r"), (&at_g, "g"), (&at_n, "n")].map(|(s, who)| (s, format!("{k}/{who}")))
        })
        .collect();
    put_until(&puts, || {
        KINDS
            .iter()
            .all(|k| holds(&heard_n, &format!("{k}/g")) && holds(&heard_g, &format!("{k}/n")))
    })
    .await;
    tokio::time::sleep(QUIET).await;
    for k in KINDS {
        assert!(
            !holds(&heard_n, &format!("{k}/r")),
            "{k}: R's put reached N"
        );
        assert!(
            !holds(&heard_g, &format!("{k}/r")),
            "{k}: R's put crossed N"
        );
        assert!(!holds(&heard_r, &format!("{k}/n")), "{k}: R heard N's put");
        assert!(!holds(&heard_r, &format!("{k}/g")), "{k}: R heard G's put");
    }

    let served = |s: zenoh::Session| async move {
        let replies = s
            .get("zk2/h1/tc/i.v1/state/served/*")
            .timeout(Duration::from_secs(3))
            .await
            .unwrap();
        keys(replies).await
    };
    let alive = |s: zenoh::Session| async move {
        let replies = s
            .liveliness()
            .get("zk2/h1/tc/@zk/alive/*")
            .timeout(Duration::from_secs(3))
            .await
            .unwrap();
        keys(replies).await
    };
    for (s, sees) in [(&at_n, "gn"), (&at_g, "gn"), (&at_r, "r")] {
        assert_eq!(served(s.clone()).await, sees);
        assert_eq!(alive(s.clone()).await, sees);
    }
}

/// The last chunks of the keys that answered, sorted.
async fn keys(replies: zenoh::handlers::FifoChannelHandler<zenoh::query::Reply>) -> String {
    let mut from = Vec::new();
    while let Ok(reply) = replies.recv_async().await {
        if let Ok(sample) = reply.result() {
            let key = sample.key_expr().as_str();
            from.push(key.rsplit('/').next().unwrap().to_owned());
        }
    }
    from.sort();
    from.dedup();
    from.concat()
}

/// What the denial does not do: a denied router still takes part in its
/// region's link state, so a route may go through it, and what takes that
/// route is lost although another path exists. N reaches M through R or
/// through X, at the same cost, and zenoh breaks the tie by the routers'
/// ids: with R's and X's exchanged, the same denial loses nothing. The day
/// zenoh routes round a denial this fails, and §11.2 may say so.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_route_through_a_denied_router_is_lost() {
    for (r_id, x_id, crosses) in [("3a", "2a", false), ("2a", "3a", true)] {
        let id = |z: &str| format!("id: {z:?},\n");
        let denies = format!(
            "access_control: {{ enabled: true, default_permission: \"allow\",\n  \
             rules: [{{ id: \"no\", permission: \"deny\", flows: [\"ingress\", \"egress\"],\n    \
             messages: [\"put\", \"declare_subscriber\"], key_exprs: [\"demo/**\"] }}],\n  \
             subjects: [{{ id: \"it\", zids: [{r_id:?}] }}],\n  \
             policies: [{{ rules: [\"no\"], subjects: [\"it\"] }}] }},\n"
        );
        let n = router(None, &[], &(id("1a") + &denies)).await;
        let r = router(None, &[&n.tcp], &id(r_id)).await;
        let x = router(None, &[&n.tcp], &id(x_id)).await;
        let m = router(None, &[&r.tcp, &x.tcp], &(id("4a") + &denies)).await;
        let (near, far) = (n.client().await, m.client().await);
        let got = subscribe(&far, &["**"]).await;
        let puts = [(&near, "demo/n".to_owned()), (&near, "free/n".to_owned())];
        put_until(&puts, || {
            holds(&got, "free/n") && (!crosses || holds(&got, "demo/n"))
        })
        .await;
        if !crosses {
            for _ in 0..20 {
                near.put("demo/n", "x").await.unwrap();
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            assert!(!holds(&got, "demo/n"), "zenoh routed round R's denial");
        }
    }
}
