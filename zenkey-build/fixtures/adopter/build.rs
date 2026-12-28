//! Every contract zenoh-modem ships, generated together (#1271): `modem.v4`,
//! `node.v1` and the seven `config.v2` contracts of its backends, as
//! `scripts/vendor-zenoh-modem.sh` copied them. A change to the codegen that
//! breaks the adopter fails here, not when the adopter takes the release.
//!
//! One name hint is absent: zenoh-modem binds `modem.v4`'s JSON types to its
//! own structs, and here they are generated.

fn main() {
    let mut config = zenkey_build::Config::new();
    for backend in ["modem", "node", "mm", "netdev", "sbd", "sim", "sx1262"] {
        config = config.contracts_dir(format!("contracts/{backend}"));
    }
    config.generate().unwrap_or_else(|e| panic!("{e}"));
}
