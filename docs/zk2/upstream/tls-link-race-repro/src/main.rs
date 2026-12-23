//! Two peers put at each other over one link, and this counts what the
//! link delivers and how often it is down. `tls-race <tls|tcp|quic> <s>`.
//! With `RUST_LOG=zenoh_transport=debug`, each drop says why.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// An authority, and one certificate of it for both ends, with its key.
fn certificates() -> [String; 3] {
    let ca_key = rcgen::KeyPair::generate().unwrap();
    let mut ca = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
    ca.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    let root = ca.self_signed(&ca_key).unwrap().pem();
    let issuer = rcgen::Issuer::new(ca, ca_key);
    let key = rcgen::KeyPair::generate().unwrap();
    let leaf = rcgen::CertificateParams::new(vec!["127.0.0.1".to_owned()]).unwrap();
    let cert = leaf.signed_by(&key, &issuer).unwrap().pem();
    [root, cert, key.serialize_pem()]
}

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() {
    zenoh::init_log_from_env_or("error");
    let mut args = std::env::args().skip(1);
    let scheme = args.next().unwrap_or_else(|| "tls".to_owned());
    let secs: u64 = args.next().map_or(20, |s| s.parse().unwrap());
    let [root, cert, key] = certificates();
    let config = |listen: &str, connect: &str| {
        zenoh::Config::from_json5(&format!(
            "{{ mode: \"peer\", \
             scouting: {{ multicast: {{ enabled: false }}, gossip: {{ enabled: false }} }}, \
             listen: {{ endpoints: [{listen}] }}, connect: {{ endpoints: [{connect}] }}, \
             transport: {{ link: {{ tls: {{ enable_mtls: true, \
             root_ca_certificate: {root:?}, \
             listen_certificate: {cert:?}, listen_private_key: {private:?}, \
             connect_certificate: {cert:?}, connect_private_key: {private:?} }} }} }} }}",
            root = file("ca.pem", &root),
            cert = file("cert.pem", &cert),
            private = file("key.pem", &key),
        ))
        .unwrap()
    };
    let a = zenoh::open(config(&format!("\"{scheme}/127.0.0.1:0\""), ""))
        .await
        .unwrap();
    let at = a
        .info()
        .locators()
        .await
        .into_iter()
        .next()
        .unwrap()
        .to_string();
    let b = zenoh::open(config("", &format!("{at:?}"))).await.unwrap();

    // Each side counts what the other put, and nothing of its own.
    let got = Arc::new(AtomicU64::new(0));
    let mut subs = Vec::new();
    for (s, from) in [(&a, "from/b"), (&b, "from/a")] {
        let got = Arc::clone(&got);
        let count = move |_| drop(got.fetch_add(1, Ordering::Relaxed));
        subs.push(s.declare_subscriber(from).callback(count).await.unwrap());
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    let until = Instant::now() + Duration::from_secs(secs);
    let mut puts = Vec::new();
    for (s, key) in [(a.clone(), "from/a"), (b.clone(), "from/b")] {
        puts.push(tokio::spawn(async move {
            let p = s.declare_publisher(key).await.unwrap();
            let mut n = 0u64;
            while Instant::now() < until {
                p.put(vec![7u8; 64]).await.unwrap();
                n += 1;
                if n.is_multiple_of(20) {
                    tokio::time::sleep(Duration::from_micros(200)).await;
                }
            }
            n
        }));
    }
    let (mut looks, mut down) = (0, 0);
    while Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(100)).await;
        looks += 1;
        down += u32::from(a.info().peers_zid().await.count() == 0);
    }
    let mut put = 0;
    for p in puts {
        put += p.await.unwrap();
    }
    let got = got.load(Ordering::Relaxed);
    println!("{scheme}: put {put}, delivered {got}; link down at {down} of {looks} looks");
}

fn file(name: &str, text: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("tls-race-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path
}
