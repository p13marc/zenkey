#!/usr/bin/env bash
# The zk2 spec's version and inventory, stated once (#922).
#
# The core's version and the list of profiles were written out in four
# places, and nothing checked them: by 0.56 the README called the core
# 0.27 and named three of eleven profiles, and spec/README.md called it
# 0.40 and named eight. Now each has one source, and this gate keeps it so:
#
#   * the version is `core.md`'s header (`**Version M.N**`), and it is the
#     newest entry of spec/CHANGELOG.md (`## M.N — …`), which records every
#     amendment. A version is two parts, compared part by part, so a
#     1.00 would follow 0.99;
#   * README.md and spec/README.md state no core version: they link the
#     header. "States a core version" is an `M.N` (two parts, an optional
#     `v`: never a crate's `0.20.0` or `0.11.x`, and never a section
#     number, `§1.4`, whose `§` comes right before it) within 30 characters
#     holding no digit after the word `core` or `spec` (`core 0.27`,
#     `[core.md](spec/core.md), 0.27`, `spec 0.56`), or within 6
#     characters holding no letter or digit after `version`
#     (`version 0.40`, `Version **0.56**`). Line breaks count as
#     characters, so a version wrapped onto the next line is still found;
#   * the observer text keeps the same rule (#925): `observer.md`'s header
#     (`| **Text version** | M.N …`) is the newest entry of
#     spec/observer-CHANGELOG.md (`## M.N — …`), and README.md and
#     spec/README.md state no observer version: an `M.N` within 30
#     characters holding no digit after the word `observer`
#     (`observer 0.1`, `[observer.md](spec/observer.md) text 0.1`);
#   * profiles are listed once, in spec/profiles/README.md's index: every
#     `spec/profiles/<name>/v<N>.md` has one row whose first cell is
#     [`<name>.v<N>`](<name>/v<N>.md), and every row names a text that
#     exists. The index holds two tables since #938, the profiles in use
#     and "Experimental: no adopter yet", and the rows of both count.
#     Who uses each, and the status that follows, are
#     zenkey-model/tests/profiles.rs's to check, since they read the
#     contracts;
#   * the front pages name the release that is current (#1333): it is
#     Cargo.toml's `[workspace.package] version`. README.md says "latest
#     release", and each `M.N.P` beside the word "latest" (after it with no
#     digit between, or right before it) is that version. Each
#     `zenkey = "M.N"` line, any crate of the family's, in README.md and in
#     the two crate READMEs crates.io shows, is its `M.N`. The authoring
#     format's draft in README.md and spec/README.md is the one
#     examples/zk2/README.md's heading states.
#
# Same shape as v1's check-rfc-status.sh, which keeps v1's RFC headers on
# the `v1` branch (#925 took both off main).
set -euo pipefail
cd "$(dirname "$0")/.."

core=spec/core.md
chlog=spec/CHANGELOG.md
observer=spec/observer.md
ochlog=spec/observer-CHANGELOG.md
index=spec/profiles/README.md
manifest=Cargo.toml
format=examples/zk2/README.md
fail=0

# Every input must exist: a renamed or missing file would otherwise read as
# "nothing stated" and pass (review-bot on PR #943).
for f in "$core" "$chlog" "$observer" "$ochlog" "$index" "$manifest" "$format" \
    README.md spec/README.md zenkey/README.md zenkey-build/README.md; do
    if [ ! -f "$f" ]; then
        echo "spec-status: $f is missing; the check reads it." >&2
        exit 2
    fi
done

# --- 1. core.md's header names the newest amendment ------------------------
# The header: everything above the first `## ` heading.
header_version=$(awk '/^## / { exit } { print }' "$core" \
    | grep -oE '^\*\*Version [0-9]+\.[0-9]+\*\*' | head -1 | grep -oE '[0-9]+\.[0-9]+' || true)
newest=$(grep -oE '^## [0-9]+\.[0-9]+ ' "$chlog" | grep -oE '[0-9]+\.[0-9]+' \
    | sort -t. -k1,1n -k2,2n | tail -1 || true)
if [ -z "$newest" ]; then
    echo "spec-status: $chlog has no '## M.N — …' entry." >&2
    fail=1
elif [ -z "$header_version" ]; then
    echo "spec-status: $core's header states no '**Version M.N**' line above its first section." >&2
    fail=1
elif [ "$header_version" != "$newest" ]; then
    echo "spec-status: $core's header says version $header_version; $chlog's newest entry is $newest." >&2
    echo "  An amendment moves both: its entry in the changelog, and the header's version." >&2
    fail=1
fi

# --- 1b. observer.md's header names its newest version (#925) ---------------
# The header: everything above the first `## ` heading, as for the core; its
# version is the `| **Text version** | 0.N` row of its table, as a profile's.
obs_version=$(awk '/^## / { exit } { print }' "$observer" \
    | grep -oE '^\| \*\*Text version\*\* \| [0-9]+\.[0-9]+' | head -1 | grep -oE '[0-9]+\.[0-9]+' || true)
obs_newest=$(grep -oE '^## [0-9]+\.[0-9]+ ' "$ochlog" | grep -oE '[0-9]+\.[0-9]+' \
    | sort -t. -k1,1n -k2,2n | tail -1 || true)
if [ -z "$obs_newest" ]; then
    echo "spec-status: $ochlog has no '## M.N — …' entry." >&2
    fail=1
elif [ -z "$obs_version" ]; then
    echo "spec-status: $observer's header states no '| **Text version** | M.N' row above its first section." >&2
    fail=1
elif [ "$obs_version" != "$obs_newest" ]; then
    echo "spec-status: $observer's header says text version $obs_version; $ochlog's newest entry is $obs_newest." >&2
    echo "  A change moves both: its entry in the changelog, and the header's version." >&2
    fail=1
fi

# --- 2. the front doors state no core version ------------------------------
# grep -z reads each file as one record, so `[^0-9]` spans line breaks; -b
# gives each match's byte offset, turned into a line number below.
# The character right before the number is never `§`, so a section number
# (`core §1.4`) is no version.
two_part='v?[0-9]+\.[0-9]+([^.0-9x]|\.[^0-9x])'
pattern="(\<([Cc]ore|[Ss]pec)([^0-9]{0,29}[^0-9§])?|\<[Vv]ersion([^0-9A-Za-z]{0,5}[^0-9A-Za-z§])?)${two_part}"
obs_pattern="\<[Oo]bserver([^0-9]{0,29}[^0-9§])?${two_part}"
# Where each observer hit ends, `<doc>:<byte>`: a core hit ending at the same
# number is the observer's version, which 2b reports, and only that one is
# set aside, never a core hit that merely passes the word (review-bot on PR
# #947). A match's end is its byte offset plus its length in bytes.
obs_ends=" "
for doc in README.md spec/README.md; do
    while IFS= read -r hit; do
        [ -z "$hit" ] && continue
        offset=${hit%%:*}
        text=${hit#*:}
        obs_ends+="$doc:$(( offset + $(printf '%s' "$text" | LC_ALL=C wc -c) )) "
    done < <(grep -zobE "$obs_pattern" "$doc" | tr '\0\n' '\n ' || true)
done
stated=0
for doc in README.md spec/README.md; do
    # grep's own status, apart from tr's: 1 is no match, above 1 an error
    # (an unreadable file or a bad pattern), never a silent pass.
    rc=0
    hits=$(grep -zobE "$pattern" "$doc" | tr '\0\n' '\n '; exit "${PIPESTATUS[0]}") || rc=$?
    if [ "$rc" -gt 1 ]; then
        echo "spec-status: grep could not read $doc (exit $rc)." >&2
        exit 2
    fi
    [ -z "$hits" ] && continue
    while IFS= read -r hit; do
        [ -z "$hit" ] && continue
        offset=${hit%%:*}
        text=${hit#*:}
        # `spec/observer.md) text 0.1` names the observer's version, which
        # 2b reports: set aside only when an observer hit ends at this
        # number too.
        end=$(( offset + $(printf '%s' "$text" | LC_ALL=C wc -c) ))
        case "$obs_ends" in *" $doc:$end "*) continue ;; esac
        line=$(( $(head -c "$offset" "$doc" | wc -l) + 1 ))
        echo "spec-status: $doc:$line states a core version: '$text'" >&2
        stated=1
    done <<< "$hits"
done
if [ "$stated" -ne 0 ]; then
    echo "  The version lives in $core's header alone: link the header and state no number." >&2
    fail=1
fi

# --- 2b. the front doors state no observer version (#925) ------------------
obs_stated=0
for doc in README.md spec/README.md; do
    rc=0
    hits=$(grep -zobE "$obs_pattern" "$doc" | tr '\0\n' '\n '; exit "${PIPESTATUS[0]}") || rc=$?
    if [ "$rc" -gt 1 ]; then
        echo "spec-status: grep could not read $doc (exit $rc)." >&2
        exit 2
    fi
    [ -z "$hits" ] && continue
    while IFS= read -r hit; do
        [ -z "$hit" ] && continue
        offset=${hit%%:*}
        text=${hit#*:}
        line=$(( $(head -c "$offset" "$doc" | wc -l) + 1 ))
        echo "spec-status: $doc:$line states an observer version: '$text'" >&2
        obs_stated=1
    done <<< "$hits"
done
if [ "$obs_stated" -ne 0 ]; then
    echo "  The version lives in $observer's header alone: link the header and state no number." >&2
    fail=1
fi

# --- 3. the profiles index lists every profile text, and only those ---------
# The index: the rows of every table under `## Index`, down to the next
# `## ` heading, a `### ` subsection's included. Each table's header row
# (the row just above a separator) and its separator are skipped.
rows=$(awk '
    function flush() { if (held != "") print held; held = "" }
    /^## / { flush(); inside = ($0 == "## Index"); next }
    !inside { next }
    /^\|/ {
        if ($0 ~ /^\|[-:| ]+\|[[:space:]]*$/) { held = ""; next }
        flush(); held = $0; next
    }
    { flush() }
    END { flush() }
' "$index")
if [ -z "$rows" ]; then
    echo "spec-status: $index has no table under '## Index'." >&2
    fail=1
fi
# A first cell: [`<name>.v<N>`](<link>).
cell='^\[`([a-z0-9_]+)\.v([0-9]+)`\]\(([^)]*)\)$'
listed=""
while IFS= read -r row; do
    [ -z "$row" ] && continue
    first=$(printf '%s\n' "$row" | awk -F'|' '{ print $2 }' | sed 's/^ *//; s/ *$//')
    if ! [[ "$first" =~ $cell ]]; then
        echo "spec-status: $index's index has a row whose first cell is not [\`<name>.v<N>\`](<name>/v<N>.md): '$first'" >&2
        fail=1
        continue
    fi
    name=${BASH_REMATCH[1]}
    major=${BASH_REMATCH[2]}
    link=${BASH_REMATCH[3]}
    if [ "$link" != "$name/v$major.md" ]; then
        echo "spec-status: $index lists $name.v$major with the link '$link'; its text is $name/v$major.md." >&2
        fail=1
    fi
    if [ ! -f "spec/profiles/$name/v$major.md" ]; then
        echo "spec-status: $index lists $name.v$major, and spec/profiles/$name/v$major.md does not exist." >&2
        fail=1
    fi
    case " $listed " in
        *" $name/v$major.md "*)
            echo "spec-status: $index lists $name.v$major twice; a profile has one row." >&2
            fail=1
            ;;
    esac
    listed="$listed $name/v$major.md"
done <<< "$rows"

for text in spec/profiles/*/v[0-9]*.md; do
    [ -f "$text" ] || continue
    rel=${text#spec/profiles/}
    case " $listed " in
        *" $rel "*) ;;
        *)
            echo "spec-status: $text exists, and $index's index has no row for it." >&2
            fail=1
            ;;
    esac
done

# --- 4. the front pages name the current release (#1333) --------------------
# Prints `<line> <match>` for each match of $1 in the file $2, a match that
# spans a line break on one line.
matches() {
    local rc=0 hits
    hits=$(grep -zobE "$1" "$2" | tr '\0\n' '\n '; exit "${PIPESTATUS[0]}") || rc=$?
    if [ "$rc" -gt 1 ]; then
        echo "spec-status: grep could not read $2 (exit $rc)." >&2
        exit 2
    fi
    while IFS= read -r hit; do
        [ -z "$hit" ] && continue
        echo "$(( $(head -c "${hit%%:*}" "$2" | wc -l) + 1 )) ${hit#*:}"
    done <<< "$hits"
}
release=$(awk '/^\[/ { inside = ($0 == "[workspace.package]") } inside' "$manifest" \
    | grep -oE '^version = "[0-9]+\.[0-9]+\.[0-9]+"' | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' || true)
draft=$(grep -oE '^## The authoring format \(draft [0-9]+' "$format" | grep -oE '[0-9]+$' || true)
if [ -z "$release" ] || [ -z "$draft" ]; then
    echo "spec-status: $manifest states no '[workspace.package] version' of three parts ('$release')," >&2
    echo "  or $format no heading '## The authoring format (draft N' ('$draft')." >&2
    exit 2
fi
three='[0-9]+\.[0-9]+\.[0-9]+'
latest=$(matches "\<latest\>[^0-9]{0,40}$three|$three[^0-9A-Za-z]{0,3}(is )?(the )?latest\>" README.md)
if ! grep -q 'latest release' <<< "$latest"; then
    echo "spec-status: README.md names no latest release ('The latest release is $release')." >&2
    fail=1
fi
while read -r line text; do
    [ -z "$line" ] && continue
    if [ "$(grep -oE "$three" <<< "$text")" != "$release" ]; then
        echo "spec-status: README.md:$line gives another release as the latest: '$text'; $manifest is at $release." >&2
        fail=1
    fi
done <<< "$latest"
for doc in README.md zenkey/README.md zenkey-build/README.md; do
    hits=$(matches '\<zenkey(-[a-z]+)? = (\{ *version = )?"[0-9]+(\.[0-9]+)+"?' "$doc")
    while read -r line text; do
        [ -z "$line" ] && continue
        asked=$(grep -oE '[0-9]+(\.[0-9]+)+' <<< "$text")
        if [ "$asked" != "${release%.*}" ] && [ "$asked" != "$release" ]; then
            echo "spec-status: $doc:$line asks for $text; the current release is ${release%.*}." >&2
            fail=1
        fi
    done <<< "$hits"
done
for doc in README.md spec/README.md; do
    hits=$(matches 'authoring[[:space:]]format,?[[:space:]]\(?draft[[:space:]][0-9]+' "$doc")
    while read -r line text; do
        [ -z "$line" ] && continue
        if [ "$(grep -oE '[0-9]+$' <<< "$text")" != "$draft" ]; then
            echo "spec-status: $doc:$line states '$text'; $format's heading says draft $draft." >&2
            fail=1
        fi
    done <<< "$hits"
done

if [ "$fail" -ne 0 ]; then
    exit 1
fi
count=$(printf '%s\n' "$listed" | wc -w)
echo "spec-status: core.md's header names the newest amendment, $newest, and observer.md's its newest text, $obs_newest; README.md and spec/README.md state neither version; the profiles index lists all $count profile texts; the front pages name the release $release and the authoring format's draft $draft."
