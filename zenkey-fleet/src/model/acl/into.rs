//! `zenctl acl gen --into` (#1276): a plan written into a router's own
//! JSON5 configuration, everything else in the file kept.
//!
//! What the plan owns whole (`access_control`, `downsampling`, and
//! `gateway` and `region_name` where it has them) goes between two marks,
//! [`BEGIN`] and [`END`], and a later run replaces what is between them. The
//! transport is the router's (`link.v2` §2.16), and its `transport` holds
//! its authentication and its TLS too, so each key the plan states is set
//! where the file has it, and the rest is left (§2.18: "merges the two, key
//! by key").

use std::collections::BTreeSet;

use zenkey_model::link::{TIMESTAMPING_OFF, TransportKey};

use super::super::json5_edit::{self as edit, Object, append_lines, set, top};
use super::{BEGIN, END, block_json5};
use crate::report::AclPlan;

/// `text`, a router's JSON5 configuration, with `plan` written into it.
/// Applied to its own result it changes nothing.
pub fn into_json5(text: &str, plan: &AclPlan) -> Result<String, String> {
    // A file whose every line ends in CRLF is read and written with LF and
    // given back with its own. One with both keeps each line's, and what is
    // written into it ends in LF.
    let crlf = text.contains("\r\n") && !text.replace("\r\n", "").contains('\n');
    let mut out = if crlf {
        text.replace("\r\n", "\n")
    } else {
        text.to_owned()
    };
    out = block(&out, plan)?;
    if let Some(t) = &plan.transport {
        for k in TransportKey::ALL {
            out = set(&out, &path(k.path()), &t.value(k))?;
        }
        out = stamps_off(&out)?;
    }
    Ok(if crlf { out.replace('\n', "\r\n") } else { out })
}

fn path(p: &str) -> Vec<&str> {
    p.split('/').collect()
}

/// Timestamping off, whichever mode the router runs in (`link.v2` §2.18).
/// zenoh reads one value for every mode, or one for each: one `true` becomes
/// a value for each, and one `false` says it already.
fn stamps_off(text: &str) -> Result<String, String> {
    let enabled = ["timestamping", "enabled"];
    let o = top(text)?;
    let stated: Option<serde_json::Value> = o
        .get(enabled[0])
        .and_then(|m| json5::from_str::<serde_json::Value>(&text[m.value.clone()]).ok())
        .and_then(|v| v.get(enabled[1]).cloned());
    match stated {
        Some(serde_json::Value::Bool(false)) => Ok(text.to_owned()),
        Some(serde_json::Value::Bool(true) | serde_json::Value::Null) => {
            let mut each = serde_json::Map::new();
            for (p, v) in TIMESTAMPING_OFF {
                each.insert(path(p)[2].to_owned(), v.into());
            }
            set(text, &enabled, &each.into())
        }
        _ => TIMESTAMPING_OFF
            .into_iter()
            .try_fold(text.to_owned(), |t, (p, v)| set(&t, &path(p), &v.into())),
    }
}

/// The members the plan owns whole.
fn owned(plan: &AclPlan) -> Vec<&'static str> {
    let mut keys = vec!["access_control", "downsampling"];
    keys.extend(plan.gateway.as_ref().map(|_| "gateway"));
    keys.extend(plan.region_name.as_ref().map(|_| "region_name"));
    keys
}

/// `text` with the marked block: in place of the one it has, else in place
/// of the members it replaces, else after the file's last member.
fn block(text: &str, plan: &AclPlan) -> Result<String, String> {
    let (o, comments) = edit::top_and_comments(text)?;
    let margin = edit::margin(text, &o).unwrap_or_else(|| "  ".to_owned());
    let lines: String = marked(plan)
        .lines()
        .map(|l| {
            if l.is_empty() {
                "\n".to_owned()
            } else {
                format!("{margin}{l}\n")
            }
        })
        .collect();
    let out = if let Some((from, to)) = marks(text, &o, &comments)? {
        // With nothing between the marks, the member before them may be the
        // file's last, and so have no comma.
        let bare = (o.members.iter().rev())
            .find(|m| m.end <= from)
            .filter(|m| !m.comma)
            .map(|m| m.end);
        match bare {
            Some(at) => format!("{},{}{lines}{}", &text[..at], &text[at..from], &text[to..]),
            None => format!("{}{lines}{}", &text[..from], &text[to..]),
        }
    } else {
        let owned = owned(plan);
        let mut out = text.to_owned();
        let mut place = None;
        for m in o.members.iter().rev() {
            if !owned.contains(&m.key.as_str()) {
                continue;
            }
            let from = edit::line_start(text, m.start).unwrap_or(m.start);
            out.replace_range(from..past_line(text, m.end), "");
            place = Some(from);
        }
        match place {
            Some(at) => {
                // The one before may have been written on the same line.
                let nl = if at == 0 || out[..at].ends_with('\n') {
                    ""
                } else {
                    "\n"
                };
                out.insert_str(at, &format!("{nl}{lines}"));
                out
            }
            None => append_lines(text, &o, &lines),
        }
    };
    top(&out)
        .map_err(|e| format!("{e}: outside the marks `{BEGIN}` and `{END}`, and in the block"))?;
    Ok(out)
}

/// The block between its marks, as `--json5` prints it.
pub(super) fn marked(plan: &AclPlan) -> String {
    format!(
        "{BEGIN}: written by the tool. Change the policy or the enrollment, not these lines.\n{}{END}\n",
        block_json5(plan)
    )
}

/// Past a member's own line, its trailing comment with it; or past the
/// member where another follows on the line.
fn past_line(text: &str, end: usize) -> usize {
    let line = &text[end..];
    let line = &line[..line.find('\n').map_or(line.len(), |i| i + 1)];
    let rest = line.trim_start();
    if rest.is_empty() || rest.starts_with("//") {
        end + line.len()
    } else {
        end
    }
}

/// The marked lines' place: from the first mark's line to past the last
/// one's. A mark is one of the text's `//` `comments`: a block commented out
/// whole holds none.
fn marks(
    text: &str,
    o: &Object,
    comments: &BTreeSet<usize>,
) -> Result<Option<(usize, usize)>, String> {
    let mut found = [Vec::new(), Vec::new()];
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let l = line.trim();
        let comment = comments.contains(&(at + line.len() - line.trim_start().len()));
        for (which, mark) in [BEGIN, END].into_iter().enumerate() {
            if comment && (l == mark || l.strip_prefix(mark).is_some_and(|r| r.starts_with(':'))) {
                found[which].push((at, at + line.len()));
            }
        }
        at += line.len();
    }
    let (from, to) = match (&found[0][..], &found[1][..]) {
        ([], []) => return Ok(None),
        ([b], [e]) if b.0 < e.0 => (b.0, e.1),
        (b, e) => {
            return Err(format!(
                "it has {} mark(s) `{BEGIN}` and {} `{END}`: one of each, in that order, holds the \
                 block",
                b.len(),
                e.len()
            ));
        }
    };
    let inside = o.open < from && to <= o.close;
    if !inside
        || o.members
            .iter()
            .any(|m| m.start < from && from < m.end || m.start < to && to < m.end)
    {
        return Err(format!(
            "its marks `{BEGIN}` and `{END}` do not stand among the file's top-level members"
        ));
    }
    Ok(Some((from, to)))
}
