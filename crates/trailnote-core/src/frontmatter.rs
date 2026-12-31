//! YAML frontmatter, read just enough to manage `category`, `tags`, `status` and `last_verified`.
//! Every other frontmatter line is kept as-is so imported files round-trip.

use std::fmt;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

/// How far a note can be trusted, most first. A note that does not say is active.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Active,
    Draft,
    /// May be wrong by now.
    Outdated,
    /// Replaced by something else.
    Deprecated,
    /// Only kept to look things up.
    Archived,
}

impl std::str::FromStr for Status {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        Ok(match s {
            "draft" => Self::Draft,
            "active" => Self::Active,
            "outdated" => Self::Outdated,
            "deprecated" => Self::Deprecated,
            "archived" => Self::Archived,
            _ => bail!("unknown status {s:?}; use draft, active, outdated, deprecated or archived"),
        })
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Outdated => "outdated",
            Self::Deprecated => "deprecated",
            Self::Archived => "archived",
        })
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Meta {
    pub category: Option<String>,
    pub tags: Vec<String>,
    other: Vec<String>,
}

/// Splits a document into its metadata and its body.
/// Text without a closed `---` block has no metadata and is all body.
pub fn parse(text: &str) -> (Meta, &str) {
    // Windows tools often save UTF-8 with a byte order mark.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let Some(rest) = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    else {
        return (Meta::default(), text);
    };
    let mut fm_len = 0;
    let mut body_start = None;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            body_start = Some(fm_len + line.len());
            break;
        }
        fm_len += line.len();
    }
    let Some(body_start) = body_start else {
        return (Meta::default(), text);
    };

    let mut meta = Meta::default();
    let mut lines = rest[..fm_len].lines().peekable();
    while let Some(line) = lines.next() {
        let list_follows = lines.peek().is_some_and(|l| l.trim_start().starts_with("- "));
        if let Some(value) = key_value(line, "category").filter(|v| !v.is_empty() || !list_follows) {
            meta.category = Some(unquote(value)).filter(|c| !c.is_empty());
        } else if let Some(value) = key_value(line, "tags") {
            if value.is_empty() {
                // Block list form: `tags:` followed by `- item` lines.
                while let Some(item) = lines
                    .peek()
                    .and_then(|l| l.trim_start().strip_prefix("- "))
                    .map(unquote)
                {
                    meta.tags.push(item);
                    lines.next();
                }
            } else {
                let value = value.trim_start_matches('[').trim_end_matches(']');
                meta.tags
                    .extend(value.split(',').map(unquote).filter(|t| !t.is_empty()));
            }
        } else {
            meta.other.push(line.to_string());
        }
    }
    (meta, &rest[body_start..])
}

impl Meta {
    /// Fails when the note has a list of categories, which is kept as it is.
    pub fn set_category(&mut self, category: &str) -> Result<()> {
        if self.other.iter().any(|line| key_value(line, "category").is_some()) {
            bail!("the note's `category` is a list; make it a single value by hand first");
        }
        self.category = Some(category.to_string());
        Ok(())
    }

    /// Active when the note has none, or one that is not known.
    pub fn status(&self) -> Status {
        self.value("status").and_then(|v| v.parse().ok()).unwrap_or_default()
    }

    pub fn last_verified(&self) -> Option<String> {
        self.value("last_verified").filter(|v| is_date(v))
    }

    /// Active is what a note without a status is, so it takes the line out.
    pub fn set_status(&mut self, status: Status) -> Result<()> {
        self.set("status", Some(status).filter(|s| *s != Status::Active).map(|s| s.to_string()))
    }

    /// An empty `date` takes the line out.
    pub fn set_last_verified(&mut self, date: &str) -> Result<()> {
        let date = date.trim();
        if !date.is_empty() && !is_date(date) {
            bail!("{date:?} is not a date such as 2026-12-31");
        }
        self.set("last_verified", Some(date.to_string()).filter(|d| !d.is_empty()))
    }

    fn value(&self, key: &str) -> Option<String> {
        self.other.iter().find_map(|line| scalar(line, key))
    }

    /// Writes a single value in the place its line has now, or takes the line out.
    fn set(&mut self, key: &str, value: Option<String>) -> Result<()> {
        let at = self.other.iter().position(|line| key_value(line, key).is_some());
        if at.and_then(|at| self.other.get(at + 1)).is_some_and(|next| next.starts_with([' ', '\t', '-'])) {
            bail!("the note's `{key}` spans several lines; make it a single value by hand first");
        }
        let line = value.map(|value| format!("{key}: {value}"));
        match at {
            Some(at) => drop(self.other.splice(at..=at, line)),
            None => self.other.extend(line),
        }
        Ok(())
    }

    pub fn add_tag(&mut self, tag: &str) {
        if !self.tags.iter().any(|t| t == tag) {
            self.tags.push(tag.to_string());
        }
    }

    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.retain(|t| t != tag);
    }

    /// Rebuilds the document: this metadata, with the line endings of `body`, then `body` untouched.
    pub fn render(&self, body: &str) -> String {
        let mut lines = self.other.clone();
        if let Some(category) = &self.category {
            lines.push(format!("category: {category}"));
        }
        if !self.tags.is_empty() {
            lines.push(format!("tags: [{}]", self.tags.join(", ")));
        }
        if lines.is_empty() {
            return body.to_string();
        }
        let eol = if body.contains("\r\n") { "\r\n" } else { "\n" };
        format!("---{eol}{}{eol}---{eol}{body}", lines.join(eol))
    }
}

/// Checks a category or tag so that writing it back keeps the frontmatter valid YAML.
pub fn check_label(label: &str) -> Result<String> {
    let label = label.trim();
    let bad_char = |c: char| c.is_control() || ",[]{}:#\"'".contains(c);
    let bad_start = label.starts_with(['-', '&', '*', '!', '|', '>', '%', '@', '`', '?']);
    if label.is_empty() || bad_start || label.chars().any(bad_char) {
        bail!("invalid category or tag {label:?}: use letters, digits, spaces and - _ / .");
    }
    Ok(label.to_string())
}

/// The value of `key: value # comment`, if the line has that key and a value.
pub(crate) fn scalar(line: &str, key: &str) -> Option<String> {
    let value = key_value(line, key)?;
    let value = if value.starts_with('#') { "" } else { value.split(" #").next().unwrap_or_default() };
    Some(unquote(value)).filter(|v| !v.is_empty())
}

/// Whether this is a day of the calendar written as `YYYY-MM-DD`.
pub(crate) fn is_date(text: &str) -> bool {
    let shape = text.len() == 10
        && text.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
    if !shape {
        return false;
    }
    let number = |range: std::ops::Range<usize>| text[range].parse::<u32>().unwrap_or(0);
    let (year, month, day) = (number(0..4), number(5..7), number(8..10));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 => 28 + u32::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    (1..=days).contains(&day)
}

fn key_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.strip_prefix(key)?.strip_prefix(':').map(str::trim)
}

fn unquote(value: &str) -> String {
    value.trim().trim_matches(['"', '\'']).trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_frontmatter_is_all_body() {
        let (meta, body) = parse("# Title\ntext");
        assert_eq!(meta, Meta::default());
        assert_eq!(body, "# Title\ntext");
    }

    #[test]
    fn unclosed_frontmatter_is_all_body() {
        let text = "---\ncategory: x\n# no closing line";
        assert_eq!(parse(text).1, text);
    }

    #[test]
    fn reads_flow_and_block_tags_and_crlf() {
        let (meta, body) = parse("---\r\ncategory: \"api\"\r\ntags: [a, 'b']\r\n---\r\nbody");
        assert_eq!(meta.category.as_deref(), Some("api"));
        assert_eq!(meta.tags, ["a", "b"]);
        assert_eq!(body, "body");

        let (meta, _) = parse("---\ntags:\n  - x\n  - y\ntitle: T\n---\n");
        assert_eq!(meta.tags, ["x", "y"]);
        assert_eq!(meta.other, ["title: T"]);
    }

    #[test]
    fn byte_order_mark_is_ignored() {
        let (meta, body) = parse("\u{feff}---\ncategory: x\n---\n# T");
        assert_eq!(meta.category.as_deref(), Some("x"));
        assert_eq!(body, "# T");
        assert_eq!(parse("\u{feff}# T").1, "# T");
    }

    #[test]
    fn render_keeps_unknown_keys_and_body() {
        let text = "---\ntitle: Keep me\nnested:\n  a: 1\n---\nbody\n";
        let (mut meta, body) = parse(text);
        meta.category = Some("notes".into());
        meta.add_tag("t1");
        meta.add_tag("t1");
        assert_eq!(
            meta.render(body),
            "---\ntitle: Keep me\nnested:\n  a: 1\ncategory: notes\ntags: [t1]\n---\nbody\n"
        );
    }

    #[test]
    fn reads_status_and_last_verified() {
        let read = |lines: &str| {
            let text = format!("---\n{lines}\n---\n# T\n");
            let meta = parse(&text).0;
            (meta.status(), meta.last_verified())
        };
        let date = Some("2026-12-21".to_string());
        assert_eq!(read("status: outdated\nlast_verified: 2026-12-21"), (Status::Outdated, date.clone()));
        assert_eq!(read("status: \"draft\" # half done\r\nlast_verified: '2026-12-21'\r"), (Status::Draft, date));
        // Values of other tools, and a key that belongs to another one.
        assert_eq!(read("status: shipped\nlast_verified: 21/12/2026"), (Status::Active, None));
        assert_eq!(read("build:\n  status: archived"), (Status::Active, None));
        assert_eq!(read("status:\nlast_verified:"), (Status::Active, None));
    }

    #[test]
    fn setting_status_and_last_verified_changes_only_their_lines() {
        let (mut meta, body) = parse("---\nstatus: draft\nauthor: me\n---\nbody\n");
        meta.set_status(Status::Outdated).unwrap();
        meta.set_last_verified("2026-12-21").unwrap();
        assert_eq!(meta.render(body), "---\nstatus: outdated\nauthor: me\nlast_verified: 2026-12-21\n---\nbody\n");
        // Active is what a note without a status is.
        meta.set_status(Status::Active).unwrap();
        meta.set_last_verified("").unwrap();
        assert_eq!(meta.render(body), "---\nauthor: me\n---\nbody\n");
    }

    #[test]
    fn a_status_that_spans_lines_is_not_broken() {
        for text in ["---\nstatus:\n  - draft\n---\n", "---\nlast_verified:\n  by: me\n---\n", "---\nstatus:\n- draft\n---\n"] {
            let (mut meta, body) = parse(text);
            let failed = [meta.set_status(Status::Draft), meta.set_last_verified("2026-12-21")];
            assert_eq!(failed.iter().filter(|r| r.is_err()).count(), 1, "{text:?}");
            let (mut meta, _) = parse(text);
            let failed = [meta.set_status(Status::Active), meta.set_last_verified("")];
            assert_eq!(failed.iter().filter(|r| r.is_err()).count(), 1, "{text:?}");
            assert_eq!(meta.render(body), text);
        }
    }

    #[test]
    fn only_real_dates_are_taken() {
        for good in ["2026-12-21", "2024-02-29", "2000-02-29"] {
            assert!(Meta::default().set_last_verified(good).is_ok(), "{good}");
        }
        for bad in ["21/12/2026", "2026-13-01", "2026-00-10", "2026-04-31", "2026-02-29", "1900-02-29", "2026-1-1", "2026-12-21T10:00", "+026-12-21", "hôm nay"] {
            assert!(Meta::default().set_last_verified(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_status_is_written_as_it_is_read() {
        for name in ["draft", "active", "outdated", "deprecated", "archived"] {
            assert_eq!(name.parse::<Status>().unwrap().to_string(), name);
        }
        let err = "shipped".parse::<Status>().unwrap_err().to_string();
        assert!(err.contains("draft, active, outdated, deprecated or archived"), "{err}");
    }

    #[test]
    fn empty_meta_renders_body_only() {
        assert_eq!(Meta::default().render("body"), "body");
    }

    #[test]
    fn labels_that_would_break_yaml_are_rejected() {
        assert_eq!(check_label("  Kiến trúc/API ").unwrap(), "Kiến trúc/API");
        for bad in ["", "a,b", "a: b", "[x]", "#x", "*alias", "-x", "a\nb"] {
            assert!(check_label(bad).is_err(), "{bad:?}");
        }
    }
}
