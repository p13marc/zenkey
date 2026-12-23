#!/usr/bin/env bash
# The suite on crates.io's zenoh (`just stock-test`, CI's nightly run).
#
# This workspace builds on a fork of zenoh, through the patch table that ends
# Cargo.toml (#1299). The four libraries go to crates.io, and a patch table
# does not go with them: their users build on the zenoh their own workspace
# names, crates.io's unless it says otherwise. So the suite has to hold there
# too, and this is what says so.
#
# The workspace is never edited. A copy of it under target/stock loses the
# table and runs under `ZENKEY_STOCK_ZENOH`, which turns round what a test
# says of the fork alone. Arguments go to nextest: a test's name, not `-E`.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
work=$root/target/stock
ws=$work/ws

# What git tracks or would track, so neither target/ nor an ignored file
# rides along. A fresh copy each run, so a file deleted here is gone there.
rm -rf -- "$ws"
mkdir -p "$ws"
git -C "$root" ls-files -z --cached --others --exclude-standard \
    | tar -C "$root" --null --ignore-failed-read -T - -cf - | tar -C "$ws" -xf -
cd "$ws"

# The table runs from its comment to the end of the manifest.
sed -i '/^# The zenoh this workspace builds, tests and ships/,$d' Cargo.toml
if grep -q 'patch.crates-io' Cargo.toml; then
    echo "a patch table is left in Cargo.toml: update this script" >&2
    exit 1
fi
# The lock loses the fork's crates, and cargo would put the newest 1.x there.
# The release the fork is cut from is the one to test, so what this workspace
# names is held to it, and zenoh's crates name each other exactly.
version=$(sed -n '/^name = "zenoh"$/{n;s/version = "\(.*\)"/\1/p}' Cargo.lock)
sed -i -E "s/^(zenoh[a-z-]* = (\{ version = )?)\"[^\"]*\"/\1\"=$version\"/" Cargo.toml
cargo metadata --format-version 1 >/dev/null
if grep -q 'marcpardo/zenoh' Cargo.lock; then
    echo "Cargo.lock still holds the fork" >&2
    exit 1
fi
others=$(sed -n '/^name = "zenoh/{N;s/name = "\(.*\)"\nversion = "\(.*\)"/\1 \2/p}' Cargo.lock \
    | grep -v " $version\$" || true)
if [ -n "$others" ]; then
    printf 'not at %s, the release the fork is cut from:\n%s\n' "$version" "$others" >&2
    exit 1
fi
echo "zenoh $version, from crates.io"

# 1.10.2 races a TLS link's read against its write, and one thread for both
# is the way round it (docs/zk2/upstream/tls-link-reader-and-writer-race.md).
# For the tests that open such a link alone (`util/pki.rs`): on one thread a
# reader that blocks holds the writers of its process, and a test that keeps
# a router beside its clients is one process.
export CARGO_TARGET_DIR=$work/target ZENKEY_STOCK_ZENOH=1
tls='(binary(=acl_revoked) & (test(=a_certificate_name_is_matched_between_two_routers)
    + test(=a_revoked_routers_link_is_up_and_carries_nothing)))
    + (binary(=link_face) & test(=s11_a_subject_naming_both_kinds))'
run() { cargo nextest run --workspace --locked --profile ci --no-tests pass "$@"; }
status=0
run -E "not ($tls)" "$@" || status=$?
ZENOH_RUNTIME='(tx: (worker_threads: 1), rx: (handover: tx))' run -E "$tls" "$@" || status=$?
exit "$status"
