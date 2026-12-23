//! The certificates of the suites that run mTLS: `link.v1` scenarios §11, and
//! routers told apart by certificate (core §11.2).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

/// Certificates minted for the run: a CA, a router N's own (`n`), and one for
/// each other CN, each a `.pem` and a `.key` in a scratch directory. Every
/// one is good for `127.0.0.1`, so any holder may listen.
pub struct Pki {
    dir: PathBuf,
}

/// zenoh's reader and writer tasks on one thread, by its own variable.
const ONE_LINK_THREAD: (&str, &str) = (
    "ZENOH_RUNTIME",
    "(tx: (worker_threads: 1), rx: (handover: tx))",
);

/// Whether this process is one for the TLS test `name`. Where it is not, the
/// test runs here in a process of its own, and its caller returns.
///
/// `zenoh-link-tls` 1.10.2 gives a link's reader and writer the one rustls
/// connection, with a lock for each and none between them. While the reader
/// takes in a record, the writer can find the connection's state replaced,
/// and it drops the link ("handshake not complete"), or crashes
/// (`docs/zk2/upstream/tls-link-reader-and-writer-race.md`). On one thread
/// neither can run inside the other. zenoh reads that from the environment
/// once, when a process's first session opens, and `cargo test` runs a
/// binary's tests in one process, in any order: so the variable is set for a
/// process that has only this test to run.
pub fn own_process(name: &str) -> bool {
    let (key, value) = ONE_LINK_THREAD;
    if one_link_thread() {
        return true;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact", "--nocapture"])
        .env(key, value)
        .output()
        .unwrap();
    let said = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    let (stdout, stderr) = (said(&out.stdout), said(&out.stderr));
    // A name that is no test's runs none, and exits 0.
    assert!(
        out.status.success() && stdout.contains("1 passed"),
        "{name}, in a process of its own: {}\n{stdout}\n{stderr}",
        out.status
    );
    false
}

fn one_link_thread() -> bool {
    let (key, value) = ONE_LINK_THREAD;
    std::env::var(key).is_ok_and(|v| v == value)
}

impl Pki {
    /// For a test under [`own_process`].
    pub fn mint(cns: &[&str]) -> Pki {
        assert!(one_link_thread(), "a TLS test runs in its `own_process`");
        static NTH: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "zenkey-pki-{}-{}",
            std::process::id(),
            NTH.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let ca_key = rcgen::KeyPair::generate().unwrap();
        let mut ca = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
        ca.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        ca.distinguished_name
            .push(rcgen::DnType::CommonName, "lab-ca");
        std::fs::write(dir.join("ca.pem"), ca.self_signed(&ca_key).unwrap().pem()).unwrap();
        let issuer = rcgen::Issuer::new(ca, ca_key);
        let leaf = |name: &str| {
            let key = rcgen::KeyPair::generate().unwrap();
            let mut p = rcgen::CertificateParams::new(vec!["127.0.0.1".to_owned()]).unwrap();
            p.distinguished_name.push(rcgen::DnType::CommonName, name);
            let cert = p.signed_by(&key, &issuer).unwrap();
            std::fs::write(dir.join(format!("{name}.pem")), cert.pem()).unwrap();
            std::fs::write(dir.join(format!("{name}.key")), key.serialize_pem()).unwrap();
        };
        leaf("n");
        for cn in cns {
            leaf(cn);
        }
        Pki { dir }
    }

    pub fn file(&self, name: &str) -> String {
        self.dir.join(name).display().to_string()
    }
}

impl Pki {
    /// `transport/link/tls` of a router whose certificate is `cn`'s, which
    /// presents it on the links it opens and on those it accepts, and asks
    /// for the other end's.
    pub fn router(&self, cn: &str) -> String {
        let [ca, cert, key] =
            ["ca.pem", &format!("{cn}.pem"), &format!("{cn}.key")].map(|f| self.file(f));
        format!(
            "{{ root_ca_certificate: {ca:?}, enable_mtls: true, listen_certificate: {cert:?}, \
             listen_private_key: {key:?}, connect_certificate: {cert:?}, \
             connect_private_key: {key:?} }}"
        )
    }
}

impl Drop for Pki {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
