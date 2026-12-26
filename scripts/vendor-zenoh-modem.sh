#!/usr/bin/env bash
# Copies the contracts zenoh-modem ships into zenkey-build's `adopter`
# fixture, which generates and declares them (#1271). Run it at each zenkey
# release, from a checkout of zenoh-modem at the commit to take:
#
#   scripts/vendor-zenoh-modem.sh ../zenoh-modem
#
# It reads the checkout's HEAD, never its working tree, and replaces the
# whole of `zenkey-build/fixtures/adopter/contracts/`. A contract zenoh-modem
# adds in a new crate needs a line in the fixture's build.rs, and the
# fixture's test says so.
#
# The copy in the tree holds one edit made by hand (zenkey#1248): `modem.v4`
# writes `health.reasons` in `[annotations]`. A run from a checkout that has
# not made that move (zenoh-modem#515) brings back a file the build refuses
# with E054, and a README that no longer says what was edited.
set -euo pipefail

from=${1:?usage: scripts/vendor-zenoh-modem.sh <a zenoh-modem checkout>}
to=$(cd "$(dirname "$0")/.." && pwd)/zenkey-build/fixtures/adopter/contracts
commit=$(git -C "$from" rev-parse HEAD)
mapfile -t files < <(git -C "$from" ls-tree -r --name-only HEAD |
    grep -E '^[a-z0-9]+-contract/contract/([^/]+\.toml|catalog\.json|schemas/.+)$')
[ "${#files[@]}" -gt 0 ] || { echo "no contract crate in $from" >&2; exit 1; }

rm -rf "$to"
for f in "${files[@]}"; do
    dest="$to/${f%%-contract/*}/${f#*/contract/}"
    mkdir -p "$(dirname "$dest")"
    git -C "$from" show "HEAD:$f" >"$dest"
done
git -C "$from" show HEAD:LICENSE >"$to/LICENSE"
cat >"$to/README.md" <<EOF
# zenoh-modem's contracts

What zenoh-modem ships at \`$commit\`
($(git -C "$from" show -s --format=%cs HEAD)), under its license, [\`LICENSE\`](LICENSE). One directory per
contract crate, each file as it stands there. Not edited here:
\`scripts/vendor-zenoh-modem.sh\` replaces this directory.
EOF
echo "${#files[@]} files of $commit"
