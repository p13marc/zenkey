//! #1194: a wide contract's generated `Server::declare` runs on a worker
//! thread of 1 MiB, half tokio's default, in a debug build.
//!
//! zenoh-modem's `modem.v3` has 124 resources, and `Server::declare` awaits
//! a future for each. In a debug build the poll function of one `async fn`
//! holds a stack slot for every future it awaits, all at once, and
//! `Box::pin(f)` builds `f` in that frame before moving it: declaring
//! `modem.v3` needed more than 1 MiB of stack, and zenoh-modem's daemon
//! overflowed a 2 MiB tokio worker declaring `modem.v4` beside its other
//! services. Its tests passed only because its cargo config gave every
//! thread 8 MiB. The generated code now makes each future in a frame of its
//! own, and the same declare fits in 1 MiB; a contract of three
//! resources needs 256 to 512 KiB, the writers' own path.

use std::sync::Arc;

use zenkey::{ServiceBuilder, ServiceConfig};
use zenkey_codegen_test::zk2::modem_v3;

/// What `declare` must fit in: half a tokio worker's default stack. The
/// margin is narrow on purpose. The fixed codegen needs more than 768 KiB
/// and at most 1 MiB here; the old one needed more than 1 MiB and passed at
/// 1.5 MiB, so a test at 1.5 MiB would hold nothing.
const STACK: usize = 1 << 20;

/// Every operation answered `unavailable`, as the trait's defaults do.
struct Unserved;

impl modem_v3::Handlers for Unserved {}

/// A session that reaches nobody: declaring needs no bus.
async fn alone() -> zenkey::zenoh::Session {
    let mut c = zenkey::zenoh::Config::default();
    c.insert_json5("mode", "\"peer\"").unwrap();
    c.insert_json5("scouting/multicast/enabled", "false")
        .unwrap();
    c.insert_json5("scouting/gossip/enabled", "false").unwrap();
    c.insert_json5("listen/endpoints", "[]").unwrap();
    zenkey::zenoh::open(c).await.unwrap()
}

#[test]
fn a_wide_contracts_server_declares_on_a_one_mib_worker() {
    let resources = modem_v3::implementation().contract().resources.len();
    assert!(
        resources >= 100,
        "modem.v3 has {resources} resources: this test needs a wide contract"
    );
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(STACK)
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let session = alone().await;
        // Spawned, so the declare runs on a worker and not on this thread.
        // A stack overflow aborts the process: the test fails, loudly.
        tokio::spawn(async move {
            let mut b =
                ServiceBuilder::new(&session, ServiceConfig::new("site-a/rf0".parse().unwrap()));
            let server = modem_v3::Server::declare(&mut b, Arc::new(Unserved))
                .await
                .unwrap();
            drop(server);
            session.close().await.unwrap();
        })
        .await
        .expect("declaring modem.v3 on a 1 MiB worker");
    });
}
