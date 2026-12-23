#!/usr/bin/env bash
# Every zenoh crate this workspace builds comes from the one tag of the fork
# that Cargo.toml's patch table names (#1299). A crate the table misses comes
# from crates.io and links a second zenoh beside the first: `zenoh-link-tls`
# left out would bring back the race the tag is there for. Cargo says nothing
# of it, so this reads the lock.
set -euo pipefail
cd "$(dirname "$0")/.."
fork=https://git.marcpardo.eu/marcpardo/zenoh
tags=$(sed -n "s|^zenoh[a-z_-]* = { git = \"$fork\", tag = \"\\(.*\\)\" }\$|\\1|p" Cargo.toml | sort -u)
if [ "$(wc -w <<<"$tags")" != 1 ]; then
    echo "Cargo.toml's patch table names no one tag of $fork: ${tags:-none}" >&2
    exit 1
fi
crates=$(awk '
    /^\[\[package\]\]/ { name = "" }
    /^name = "zenoh/   { gsub(/"/, "", $3); name = $3 }
    /^source = / && name != "" { gsub(/"/, "", $3); print name, $3; name = "" }
' Cargo.lock)
bad=$(grep -vF " git+$fork?tag=$tags#" <<<"$crates" || true)
if [ -z "$crates" ] || [ -n "$bad" ]; then
    echo "zenoh crates in Cargo.lock from elsewhere than the fork's $tags (add each to Cargo.toml's [patch.crates-io]):" >&2
    echo "${bad:-none found in the lock}" >&2
    exit 1
fi
echo "zenoh: $(wc -l <<<"$crates") crates, all from the fork's $tags"
