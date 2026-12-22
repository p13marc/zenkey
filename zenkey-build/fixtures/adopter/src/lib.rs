//! zenkey-build's second test crate (#1271): the generated modules of the
//! contracts zenoh-modem ships.

// The vendored schemas' descriptions link to zenoh-modem's own crates.
#![allow(rustdoc::broken_intra_doc_links)]

/// The generated code.
pub mod zk2 {
    include!(concat!(env!("OUT_DIR"), "/zk2.rs"));
}
