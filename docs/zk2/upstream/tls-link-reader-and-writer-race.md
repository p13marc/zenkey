# Draft upstream report: a TLS link's reader and writer race on one rustls connection, which drops the link or crashes the process

**Status: not filed.** Drafted on 2026-12-22 for zenkey #1299, from zenoh
1.10.2's source, a core dump of zenkey's own test suite and the zenoh-only
reproduction beside this file ([`tls-link-race-repro/`](tls-link-race-repro/)).
It is kept, as the other drafts here are, as a record of behaviour zk2
designs around. zenkey's TLS suites run zenoh's reader and writer on one
thread for it (`zenkey-fleet/tests/util/pki.rs`).

---

**Title:** zenoh-link-tls: concurrent `read` and `write` on one
`UnsafeCell<TlsStream>` are a data race: "handshake not complete", then a
segmentation fault

**Version:**
- zenoh and zenoh-link-tls 1.10.2 (crates.io), rustls 0.23.48, tokio-rustls
  0.26.
- Any session or router with a `tls/` link that carries traffic both ways.
  TCP and QUIC links are not concerned.

**What happens.** `LinkUnicastTls` holds its stream in an `UnsafeCell`
(`src/unicast.rs:66`) and hands out `&mut TlsStream` to a reader under
`read_mtx` and to a writer under `write_mtx`. Neither lock excludes the
other. The comment above it argues that one task reads and one task writes,
which is so, but both take `&mut` to the same rustls `ConnectionCommon`, on
two threads (`rx-*` and `tx-0`).

rustls replaces the connection's state while it takes in a record:
`process_new_packets` puts `Err(Error::HandshakeNotComplete)` in its place
and the real state back at the end (`rustls/src/conn.rs:919`). A writer that
looks in between reads that error in `check_error` (`conn.rs:368`), which it
clones and returns:
- **Read whole, it is "handshake not complete".** The TX task fails, and the
  transport closes a link that nothing is wrong with. The opener connects
  again.
- **Read half written, its discriminant is any byte.** `Error::clone` jumps
  through a table past its end. The process gets SIGSEGV.

**Measured** with the reproduction, a release build, on Linux x86-64: two
peers in one process put 64 B at each other, about 16,000 a second each.

| Link | Runs | Outcome |
|---|---|---|
| `tls`, zenoh's defaults | 12 | SIGSEGV in all 12. In the three logged, after 1.4 s, 2.8 s and 7.4 s, with 52, 129 and 211 drops for "handshake not complete" before it |
| `tls`, reader and writer on one thread | 1, 15 s | 469,200 of 469,200 puts delivered, no drop |
| `tcp` | 1, 15 s | 469,220 of 469,220, no drop |
| `quic` | 1, 15 s | 470,720 of 470,720, no drop |

It does not need load. zenkey's test of three routers over mTLS puts a few
samples in 2.5 s, and failed in 8 runs of 71. The one run whose link log was
kept lost its link so, 1 s after it opened, while both ends declared at each
other. On one thread it passed 40 of 40.

**The core dump** (a debug build): thread `tx-0`, in `LinkUnicastTls::
write_all`, tokio-rustls' `poll_write`, rustls' `Writer::write` and
`ConnectionCommon::check_error`, then a jump to an address in no mapping. The
jump table's index had been read from the bytes of a string.

**Expected.** One lock for the connection, held for each poll of either
half: what `tokio::io::split` does. The reader must not hold it while it
waits for bytes.

**Workaround.** One thread for both tasks. Each poll of the stream is
synchronous, so neither can run inside the other:

```sh
ZENOH_RUNTIME='(tx: (worker_threads: 1), rx: (handover: tx))' zenohd …
```

Every process with a TLS link needs it, clients included. The cost is that
all of a process's links are read and written by one thread.
