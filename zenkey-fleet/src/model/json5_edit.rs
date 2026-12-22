//! A JSON5 object's members by their places in its text, so that a tool can
//! change one member of a file a person wrote and keep every other byte of
//! it, comments and layout included (#1276).
//!
//! It reads a file a JSON5 parser has read already: it finds where things
//! are, and leaves what is valid to the parser. What it does not follow it
//! refuses, and changes nothing.

use std::collections::BTreeSet;
use std::ops::Range;

/// One member of an object, by its places in the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Member {
    pub key: String,
    /// Where its key starts.
    pub start: usize,
    pub value: Range<usize>,
    /// Past its comma, or past its value where it has none.
    pub end: usize,
    pub comma: bool,
}

/// An object: its braces' places and its members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Object {
    pub open: usize,
    pub close: usize,
    pub members: Vec<Member>,
}

impl Object {
    pub(crate) fn get(&self, key: &str) -> Option<&Member> {
        self.members.iter().find(|m| m.key == key)
    }
}

struct Scan<'a> {
    text: &'a str,
    at: usize,
    /// Where each `//` comment passed starts.
    comments: BTreeSet<usize>,
}

impl<'a> Scan<'a> {
    fn new(text: &'a str, at: usize) -> Self {
        Self {
            text,
            at,
            comments: BTreeSet::new(),
        }
    }

    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn stop(&self, what: &str) -> String {
        let line = self.text[..self.at].matches('\n').count() + 1;
        format!("line {line}: {what}")
    }

    /// Past blanks and comments.
    fn blank(&mut self) -> Result<(), String> {
        loop {
            let rest = self.rest();
            if rest.starts_with("//") {
                let end = rest.find('\n').unwrap_or(rest.len());
                self.comments.insert(self.at);
                self.at += end;
            } else if rest.starts_with("/*") {
                let end = rest
                    .find("*/")
                    .ok_or_else(|| self.stop("a comment does not end"))?;
                self.at += end + 2;
            } else {
                match self.peek() {
                    Some(c) if c.is_whitespace() || c == '\u{feff}' => self.at += c.len_utf8(),
                    _ => return Ok(()),
                }
            }
        }
    }

    /// Past a quoted string, whose quote is next.
    fn string(&mut self) -> Result<Range<usize>, String> {
        let from = self.at;
        let quote = self.peek().expect("a quote is next");
        let mut escaped = false;
        for (i, c) in self.rest().char_indices().skip(1) {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                c if c == quote => {
                    self.at += i + 1;
                    return Ok(from..self.at);
                }
                _ => {}
            }
        }
        Err(self.stop("a string does not end"))
    }

    /// Past an unquoted key, a number or a literal.
    fn word(&mut self) -> Result<Range<usize>, String> {
        let from = self.at;
        let end = |c: char| c.is_whitespace() || ",:{}[]\"'/\u{feff}".contains(c);
        self.at += self.rest().find(end).unwrap_or(self.rest().len());
        if self.at == from {
            return Err(self.stop("a key or a value was expected"));
        }
        Ok(from..self.at)
    }

    /// Past one value.
    fn value(&mut self) -> Result<Range<usize>, String> {
        let from = self.at;
        match self.peek() {
            Some('{') => {
                self.object()?;
            }
            Some('[') => {
                self.at += 1;
                loop {
                    self.blank()?;
                    match self.peek() {
                        Some(']') => break self.at += 1,
                        Some(',') => self.at += 1,
                        _ => {
                            self.value()?;
                        }
                    }
                }
            }
            Some('"' | '\'') => {
                self.string()?;
            }
            _ => {
                self.word()?;
            }
        }
        Ok(from..self.at)
    }

    /// Past an object, whose brace is next.
    fn object(&mut self) -> Result<Object, String> {
        let open = self.at;
        if self.peek() != Some('{') {
            return Err(self.stop("an object was expected"));
        }
        self.at += 1;
        let mut members = Vec::new();
        loop {
            self.blank()?;
            if self.peek() == Some('}') {
                let close = self.at;
                self.at += 1;
                return Ok(Object {
                    open,
                    close,
                    members,
                });
            }
            let start = self.at;
            let key = match self.peek() {
                Some('"' | '\'') => {
                    let r = self.string()?;
                    json5::from_str(&self.text[r]).map_err(|e| self.stop(&e.to_string()))?
                }
                _ => {
                    let r = self.word()?;
                    self.text[r].to_owned()
                }
            };
            self.blank()?;
            if self.peek() != Some(':') {
                return Err(self.stop(&format!("`{key}` has no `:`")));
            }
            self.at += 1;
            self.blank()?;
            let value = self.value()?;
            // A comment may stand between a value and its comma.
            let past = self.at;
            self.blank()?;
            let comma = self.peek() == Some(',');
            if comma {
                self.at += 1;
            } else {
                if self.peek() != Some('}') {
                    return Err(self.stop(&format!("`{key}` has no `,` after it")));
                }
                self.at = past;
            }
            members.push(Member {
                key,
                start,
                value,
                end: self.at,
                comma,
            });
        }
    }
}

/// The text's one top-level object. A key named twice is refused: which one
/// a reader takes is the reader's.
pub(crate) fn top(text: &str) -> Result<Object, String> {
    Ok(top_and_comments(text)?.0)
}

/// [`top`], and where each `//` comment of the text starts: none is inside a
/// string or a `/* */` comment.
pub(crate) fn top_and_comments(text: &str) -> Result<(Object, BTreeSet<usize>), String> {
    let mut s = Scan::new(text, 0);
    s.blank()?;
    let o = s.object()?;
    s.blank()?;
    if s.at != text.len() {
        return Err(s.stop("something follows the object"));
    }
    once(&o, "")?;
    Ok((o, s.comments))
}

fn once(o: &Object, at: &str) -> Result<(), String> {
    for (i, m) in o.members.iter().enumerate() {
        if o.members[..i].iter().any(|x| x.key == m.key) {
            return Err(format!("the file states `{at}{}` twice", m.key));
        }
    }
    Ok(())
}

/// The object at `at`, a value's start.
fn object_at(text: &str, at: usize) -> Result<Object, String> {
    Scan::new(text, at).object()
}

/// The start of the line `at` is on, where only blanks precede it there.
pub(crate) fn line_start(text: &str, at: usize) -> Option<usize> {
    let from = text[..at].rfind('\n').map_or(0, |i| i + 1);
    text[from..at]
        .chars()
        .all(char::is_whitespace)
        .then_some(from)
}

/// The margin its members stand at, where the object is written one member
/// a line; `None` for one written on one line.
pub(crate) fn margin(text: &str, o: &Object) -> Option<String> {
    if !text[o.open..o.close].contains('\n') {
        return None;
    }
    let of = |at: usize| line_start(text, at).map(|from| text[from..at].to_owned());
    o.members
        .iter()
        .find_map(|m| of(m.start))
        .or_else(|| of(o.close).map(|m| format!("{m}  ")))
        .or(Some("  ".to_owned()))
}

/// `text` with `block`, whole lines, put after the last member of the
/// object `o`, before its brace, and a comma after that member.
pub(crate) fn append_lines(text: &str, o: &Object, block: &str) -> String {
    // Before the brace's own line, or before the brace.
    let to = line_start(text, o.close).unwrap_or(o.close);
    let (value_end, comma) = o
        .members
        .last()
        .map_or((o.open + 1, true), |m| (m.value.end, m.comma));
    let mut out = String::with_capacity(text.len() + block.len() + 2);
    out.push_str(&text[..value_end]);
    if !comma {
        out.push(',');
    }
    out.push_str(&text[value_end..to]);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(block);
    out.push_str(&text[to..]);
    out
}

/// `text` with the value at `path` of its top-level object set to `value`,
/// one JSON scalar, every other byte kept: replaced where it is stated,
/// left alone where it reads as `value` already, and added at the end of
/// the deepest object of the path the file holds. Refused where a key of
/// the path holds something other than an object.
pub(crate) fn set(text: &str, path: &[&str], value: &serde_json::Value) -> Result<String, String> {
    let mut o = top(text)?;
    for (i, key) in path.iter().enumerate() {
        let last = i + 1 == path.len();
        let Some(m) = o.get(key).cloned() else {
            return Ok(add(text, &o, &path[i..], value));
        };
        let was = &text[m.value.clone()];
        if last {
            if json5::from_str::<serde_json::Value>(was).is_ok_and(|v| v == *value) {
                return Ok(text.to_owned());
            }
            return Ok(format!(
                "{}{value}{}",
                &text[..m.value.start],
                &text[m.value.end..]
            ));
        }
        if !was.starts_with('{') {
            return Err(format!(
                "`{}` is {was}, and the plan states `{}` under it",
                path[..=i].join("."),
                path.join(".")
            ));
        }
        o = object_at(text, m.value.start)?;
        once(&o, &format!("{}.", path[..=i].join(".")))?;
    }
    Ok(text.to_owned())
}

/// `text` with the member `path[0]` added to `o`, holding `value` under the
/// rest of the path.
fn add(text: &str, o: &Object, path: &[&str], value: &serde_json::Value) -> String {
    let Some(margin) = margin(text, o) else {
        // One line: `{ a: 1 }` becomes `{ a: 1, b: { c: 2 } }`.
        let inner = path[1..]
            .iter()
            .rev()
            .fold(value.to_string(), |v, k| format!("{{ {k}: {v} }}"));
        let (at, before) = match o.members.last() {
            None => (o.open + 1, " "),
            Some(m) if m.comma => (m.end, " "),
            Some(m) => (m.end, ", "),
        };
        let after = if o.members.is_empty() { " " } else { "" };
        return format!(
            "{}{before}{}: {inner}{after}{}",
            &text[..at],
            path[0],
            &text[at..]
        );
    };
    let mut block = String::new();
    let mut m = margin.clone();
    for key in &path[..path.len() - 1] {
        block.push_str(&format!("{m}{key}: {{\n"));
        m.push_str("  ");
    }
    block.push_str(&format!("{m}{}: {value},\n", path[path.len() - 1]));
    for _ in 1..path.len() {
        m.truncate(m.len() - 2);
        block.push_str(&format!("{m}}},\n"));
    }
    append_lines(text, o, &block)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn value(text: &str) -> serde_json::Value {
        json5::from_str(text).unwrap_or_else(|e| panic!("{e}\n{text}"))
    }

    #[test]
    fn a_member_is_found_past_every_comment_and_string() {
        let text = "// a { brace\n{ /* }, */ 'a': \"}\\\"{\", b: [1, { c: ']' }, /* , */ 2,], // }\n\
                    \"c d\": -1.5e3 /* no comma */ }\n";
        let o = top(text).unwrap();
        let keys: Vec<_> = o.members.iter().map(|m| m.key.as_str()).collect();
        assert_eq!(keys, ["a", "b", "c d"]);
        assert_eq!(
            &text[o.members[1].value.clone()],
            "[1, { c: ']' }, /* , */ 2,]"
        );
        assert_eq!(&text[o.members[2].value.clone()], "-1.5e3");
        assert_eq!((o.members[1].comma, o.members[2].comma), (true, false));
    }

    #[test]
    fn what_is_not_one_object_is_refused_by_its_line() {
        for (text, why) in [
            ("[1]", "line 1: an object was expected"),
            ("{ a: 1 } { }", "line 1: something follows the object"),
            ("{\n  a 1 }", "line 2: `a` has no `:`"),
            ("{\n  a: 1\n  b: 2 }", "line 3: `a` has no `,` after it"),
            ("{ a: 'x }", "line 1: a string does not end"),
            ("{ a: 1, /* b }", "line 1: a comment does not end"),
            ("{ a: 1, 'a': 2 }", "the file states `a` twice"),
        ] {
            assert_eq!(top(text).unwrap_err(), why, "{text}");
        }
    }

    /// Everything but the value set is as it was, and a second run changes
    /// nothing.
    #[test]
    fn a_value_is_set_in_place_or_added_where_its_object_is() {
        let text = "{\n  // the router\n  transport: {\n    auth: { usrpwd: { user: \"r\" } }, // mine\n    \
                    link: { tx: { lease: 10000, /* ms */ batch_size: 65535 } }\n  },\n  mode: \"router\"\n}\n";
        let mut t = text.to_owned();
        for (path, v) in [
            (vec!["transport", "link", "tx", "lease"], json!(240_000)),
            (vec!["transport", "link", "tx", "keep_alive"], json!(4)),
            (vec!["transport", "unicast", "open_timeout"], json!(10_000)),
            (
                vec!["transport", "unicast", "accept_timeout"],
                json!(10_000),
            ),
            (vec!["routing", "interests", "timeout"], json!(5000)),
        ] {
            t = set(&t, &path, &v).unwrap();
            assert_eq!(set(&t, &path, &v).unwrap(), t, "twice is once");
        }
        assert_eq!(
            t,
            "{\n  // the router\n  transport: {\n    auth: { usrpwd: { user: \"r\" } }, // mine\n    \
             link: { tx: { lease: 240000, /* ms */ batch_size: 65535, keep_alive: 4 } },\n    \
             unicast: {\n      open_timeout: 10000,\n      accept_timeout: 10000,\n    },\n  },\n  \
             mode: \"router\",\n  routing: {\n    interests: {\n      timeout: 5000,\n    },\n  },\n}\n"
        );
        assert_eq!(value(&t)["transport"]["auth"]["usrpwd"]["user"], "r");
    }

    #[test]
    fn a_value_equal_as_json5_is_left_as_it_is_written() {
        let text = "{ transport: { link: { tx: { lease: 0x2710, sequence_number_resolution: '16bit' } } } }";
        let tx = |k| vec!["transport", "link", "tx", k];
        assert_eq!(set(text, &tx("lease"), &json!(10_000)).unwrap(), text);
        assert_eq!(
            set(text, &tx("sequence_number_resolution"), &json!("16bit")).unwrap(),
            text
        );
        assert_eq!(
            set(text, &["transport", "link", "tx", "lease", "x"], &json!(1)).unwrap_err(),
            "`transport.link.tx.lease` is 0x2710, and the plan states `transport.link.tx.lease.x` under it"
        );
        assert_eq!(
            set("{}", &["a", "b"], &json!(1)).unwrap(),
            "{ a: { b: 1 } }"
        );
    }
}
