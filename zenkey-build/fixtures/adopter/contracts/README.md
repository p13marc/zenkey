# zenoh-modem's contracts

What zenoh-modem ships at `2f44736dc6413e31f625f602708bc5c77a35ce14`
(2026-12-22), under its license, [`LICENSE`](LICENSE). One directory per
contract crate, each file as it stands there, but for one edit made here
by hand: `modem/modem.v4.toml` writes `health.reasons` in `[annotations]`,
and `modem/catalog.json` names the fingerprint that gives (zenkey#1248).
zenoh-modem makes the same move when it adopts zenkey 0.33
(zenoh-modem#515), and the next run of `scripts/vendor-zenoh-modem.sh`
replaces this directory.
