//! Mistakes in the notes that can be found without understanding what they say.
//! They are only reported: what the right text is, a person or an agent has to decide.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::Path;

use serde::Serialize;

use crate::frontmatter;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Problem {
    /// The note it is in, or `INDEX.md`.
    pub id: String,
    /// Line number from 1.
    pub line: usize,
    #[serde(flatten)]
    pub fault: Fault,
}

/// Places are written as `note.md:12`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Fault {
    /// A relative link to a file that does not exist.
    BrokenLink { target: String },
    /// A second entry headed with a number such as `ADR-001` that is already taken.
    RepeatedNumber { number: String, first: String },
    /// `Superseded by ADR-009` where no entry has that number.
    UnknownNumber { number: String },
    /// Called not merged here, but listed as merged somewhere else.
    MergedSince { number: String, merged: String },
    /// A `status` that is none of [`frontmatter::Status`].
    UnknownStatus { value: String },
    /// A `last_verified` that is not a date.
    BadDate { value: String },
    StaleIndex,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::BrokenLink { target } => write!(f, "links to {target}, which does not exist"),
            Self::RepeatedNumber { number, first } => write!(f, "{number} is already used at {first}"),
            Self::UnknownNumber { number } => write!(f, "superseded by {number}, but there is no {number}"),
            Self::MergedSince { number, merged } => write!(f, "says {number} is not merged, but {merged} says it is"),
            Self::UnknownStatus { value } => {
                write!(f, "unknown status {value:?}; use draft, active, outdated, deprecated or archived")
            }
            Self::BadDate { value } => write!(f, "last_verified {value:?} is not a date such as 2026-12-31"),
            Self::StaleIndex => write!(f, "does not match the notes; run `trailnote sync`"),
        }
    }
}

/// Problems in `notes`, given as (id, text), in the order of the notes and their lines.
pub(crate) fn find(memory_dir: &Path, notes: &[(String, String)]) -> Vec<Problem> {
    let mut problems = Vec::new();
    for (id, text) in notes {
        for (i, line) in text.lines().take(frontmatter_lines(text)).enumerate() {
            let unknown = frontmatter::scalar(line, "status").filter(|v| v.parse::<frontmatter::Status>().is_err());
            let not_a_date = frontmatter::scalar(line, "last_verified").filter(|v| !frontmatter::is_date(v));
            let faults = unknown
                .map(|value| Fault::UnknownStatus { value })
                .into_iter()
                .chain(not_a_date.map(|value| Fault::BadDate { value }));
            problems.extend(faults.map(|fault| Problem { id: id.clone(), line: i + 1, fault }));
        }
    }
    let notes: Vec<_> = notes.iter().map(|(id, text)| (id.as_str(), visible_lines(text))).collect();
    let mut numbers: HashMap<&str, String> = HashMap::new();
    let mut superseded = Vec::new();
    let mut unmerged = Vec::new();
    let mut merged: HashMap<String, String> = HashMap::new();

    for (id, lines) in &notes {
        let folder = memory_dir.join(id);
        let folder = folder.parent().unwrap_or(memory_dir);
        let mut in_merged_list = false;
        for (line, text) in lines {
            let mut report = |fault| problems.push(Problem { id: id.to_string(), line: *line, fault });
            let place = || format!("{id}:{line}");

            for target in relative_links(text) {
                if !folder.join(&target).exists() {
                    report(Fault::BrokenLink { target });
                }
            }
            let lower = text.to_lowercase();
            if let Some(title) = heading(text) {
                if let Some(number) = entry_number(title).filter(|n| ends_a_number(&title[n.len()..])) {
                    match numbers.get(number) {
                        Some(first) => {
                            report(Fault::RepeatedNumber { number: number.into(), first: first.clone() });
                        }
                        None => drop(numbers.insert(number, place())),
                    }
                }
                let title = heading(&lower).unwrap_or_default();
                in_merged_list = title.starts_with("merged") || title.starts_with("đã merge");
            }
            if let Some(at) = lower.find("superseded by ") {
                // Same offset in `text`, unless lowercasing changed the length of what comes before.
                let rest = text.get(at + "superseded by ".len()..).unwrap_or_default();
                if let Some(number) = entry_number(rest.trim_start_matches('[')) {
                    superseded.push((*id, *line, number));
                }
            }
            if let Some(number) = called_unmerged(&lower) {
                unmerged.push((*id, *line, number));
            }
            for number in called_merged(&lower, in_merged_list) {
                merged.entry(number).or_insert_with(place);
            }
        }
    }

    for (id, line, number) in superseded {
        if !numbers.contains_key(number) {
            problems.push(Problem { id: id.into(), line, fault: Fault::UnknownNumber { number: number.into() } });
        }
    }
    for (id, line, number) in unmerged {
        if let Some(place) = merged.get(&number) {
            let fault = Fault::MergedSince { number, merged: place.clone() };
            problems.push(Problem { id: id.into(), line, fault });
        }
    }
    problems.sort_by(|a, b| (&a.id, a.line).cmp(&(&b.id, b.line)));
    problems
}

fn frontmatter_lines(text: &str) -> usize {
    text.lines().count() - frontmatter::parse(text).1.lines().count()
}

/// The lines a reader sees, numbered from 1: no frontmatter, code or `<!-- comments -->`,
/// where notes keep examples.
fn visible_lines(text: &str) -> Vec<(usize, String)> {
    let body = frontmatter::parse(text).1;
    let skipped = frontmatter_lines(text);
    visible_body(body).map(|(i, _, visible)| (skipped + i + 1, visible)).collect()
}

/// The visible lines of a note without its frontmatter: number from 0, as written, and what is seen of it.
pub(crate) fn visible_body(body: &str) -> impl Iterator<Item = (usize, &str, String)> {
    let mut fence: Option<&str> = None;
    let mut in_comment = false;
    body.lines().enumerate().filter_map(move |(i, line)| {
        let trimmed = line.trim_start();
        if let Some(open) = fence {
            if trimmed.starts_with(open) && trimmed.trim_end().chars().all(|c| open.starts_with(c)) {
                fence = None;
            }
            return None;
        }
        let ticks = trimmed.len() - trimmed.trim_start_matches(['`', '~']).len();
        // A line such as ```` ```code``` ```` is not the start of a block.
        if !in_comment && ticks >= 3 && !trimmed[ticks..].contains('`') {
            fence = Some(&trimmed[..ticks]);
            return None;
        }
        Some((i, line, visible_part(line, &mut in_comment)))
    })
}

fn visible_part(line: &str, in_comment: &mut bool) -> String {
    let mut out = String::new();
    let mut rest = line;
    loop {
        if *in_comment {
            let Some(end) = rest.find("-->") else { return out };
            rest = &rest[end + 3..];
            *in_comment = false;
        }
        let Some(at) = [rest.find('`'), rest.find("<!--")].into_iter().flatten().min() else {
            return out + rest;
        };
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if rest.starts_with('<') {
            *in_comment = true;
            continue;
        }
        let ticks = rest.len() - rest.trim_start_matches('`').len();
        let (open, after) = rest.split_at(ticks);
        rest = match after.find(open) {
            Some(end) => &after[end + ticks..],
            None => after,
        };
    }
}

pub(crate) fn heading(line: &str) -> Option<&str> {
    let title = line.trim_start_matches('#');
    (title.len() < line.len()).then(|| title.strip_prefix(' '))?.map(str::trim)
}

/// The number `text` starts with, such as `ADR-001`.
fn entry_number(text: &str) -> Option<&str> {
    let letters = text.bytes().take_while(u8::is_ascii_uppercase).count();
    let digits = text[letters..].strip_prefix('-')?.bytes().take_while(u8::is_ascii_digit).count();
    (letters >= 2 && digits > 0).then(|| &text[..letters + 1 + digits])
}

/// Tells the heading `ADR-001: Title` from one that is about UTF-8.
fn ends_a_number(rest: &str) -> bool {
    let rest = rest.trim_start();
    rest.is_empty() || rest.starts_with([':', '.', '-', '–', '—'])
}

/// Targets of `[text](target)` that are paths relative to the note.
fn relative_links(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (at, _) in line.match_indices("](") {
        let rest = &line[at + 2..];
        let target = if let Some(quoted) = rest.strip_prefix('<') {
            quoted.split('>').next().unwrap_or_default()
        } else {
            let mut depth = 0;
            let end = rest.find(|c: char| {
                depth += i32::from(c == '(') - i32::from(c == ')');
                depth < 0 || c.is_whitespace()
            });
            let Some(end) = end else { continue };
            &rest[..end]
        };
        let path = target.split(['#', '?']).next().unwrap_or_default();
        // A colon is in `https:`, `mailto:` and `C:`.
        if !path.is_empty() && !path.starts_with(['/', '\\']) && !path.contains(':') {
            found.push(percent_decoded(path));
        }
    }
    found
}

fn percent_decoded(path: &str) -> String {
    let mut bytes = Vec::new();
    let mut rest = path.as_bytes();
    while let Some((&first, tail)) = rest.split_first() {
        let hex = (first == b'%').then(|| tail.get(..2)).flatten().and_then(|h| std::str::from_utf8(h).ok());
        match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
            Some(byte) => {
                bytes.push(byte);
                rest = &tail[2..];
            }
            None => {
                bytes.push(first);
                rest = tail;
            }
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

const NOT_MERGED: &[&str] = &["chưa merge", "chưa được merge", "not merged", "not yet merged", "unmerged"];

/// The pull request a line calls not merged: the last `#12` before those words.
fn called_unmerged(line: &str) -> Option<String> {
    let at = NOT_MERGED.iter().filter_map(|words| line.find(words)).min()?;
    last_reference(&line[..at])
}

/// Pull requests a line calls merged: `#12 merged on 2026-12-29`, or the `#12, #13` that starts
/// a line under a heading `Merged`. "Merged" on its own is not enough: "once #12 is merged".
fn called_merged(line: &str, in_merged_list: bool) -> HashSet<String> {
    let mut found = HashSet::new();
    for (at, word) in line.match_indices("merge") {
        let rest = line[at + word.len()..].trim_start_matches('d').trim_start();
        let rest = ["ngày ", "on "].iter().find_map(|w| rest.strip_prefix(w)).unwrap_or(rest);
        let date: Vec<u8> = rest.bytes().take(5).collect();
        if date.len() == 5 && date[..4].iter().all(u8::is_ascii_digit) && date[4] == b'-' {
            found.extend(last_reference(&line[..at]));
        }
    }
    if in_merged_list {
        let words = line.split_whitespace().skip_while(|w| ["-", "*", "pr"].contains(w));
        found.extend(words.map_while(|word| {
            let word = word.trim_start_matches('[');
            reference(word)
        }));
    }
    if let Some(open) = called_unmerged(line) {
        found.remove(&open);
    }
    found
}

/// The last `#12` of the sentence that `text` ends in, leaving out asides in closed brackets.
fn last_reference(text: &str) -> Option<String> {
    let mut sentence = text.rsplit(". ").next()?.to_string();
    while let Some(close) = sentence.find(')') {
        let open = sentence[..close].rfind('(').unwrap_or(close);
        sentence.replace_range(open..=close, "");
    }
    let starts = sentence.rmatch_indices('#').map(|(at, _)| at);
    // `owner/repo#12` belongs to another repository.
    let own = |at: &usize| !sentence[..*at].ends_with(|c: char| c.is_alphanumeric());
    starts.filter(own).find_map(|at| reference(&sentence[at..]))
}

fn reference(text: &str) -> Option<String> {
    let digits = text.strip_prefix('#')?.bytes().take_while(u8::is_ascii_digit).count();
    let ends = !text[1 + digits..].starts_with(|c: char| c.is_alphanumeric());
    (digits > 0 && ends).then(|| text[..=digits].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Problems of these notes as `note.md:line message`.
    fn check(notes: &[(&str, &str)]) -> Vec<String> {
        let dir = tempfile::tempdir().unwrap();
        for (id, text) in notes {
            let path = dir.path().join(id);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let notes: Vec<_> = notes.iter().map(|(id, text)| (id.to_string(), text.to_string())).collect();
        find(dir.path(), &notes).iter().map(|p| format!("{}:{} {}", p.id, p.line, p.fault)).collect()
    }

    #[test]
    fn a_link_to_a_missing_file() {
        let found = check(&[
            ("a.md", "---\ncategory: x\n---\n# A\nsee [b](b.md) and [c](sub/c.md#part)\n"),
            ("sub/c.md", "[a](../a.md) ![p](p.png) [gone](<my notes.md>)\n"),
        ]);
        assert_eq!(found, [
            "a.md:5 links to b.md, which does not exist",
            "sub/c.md:1 links to p.png, which does not exist",
            "sub/c.md:1 links to my notes.md, which does not exist",
        ]);
    }

    #[test]
    fn links_that_are_fine_or_not_paths() {
        let text = "[a](https://x.dev/a.md) [b](mailto:a@b.c) [c](#top) [d](/abs.md) [e](C:/x.md) [f]()\n\
                    [g](my%20note.md) [h](<my note.md>) [i](f_(1).md) [j](sub \"title\") [k](n.md?x#y) [open](n.md\n";
        let files = [("n.md", text), ("my note.md", ""), ("f_(1).md", ""), ("sub/x.md", "")];
        assert_eq!(check(&files), [""; 0]);
    }

    #[test]
    fn a_number_used_twice() {
        let found = check(&[
            ("a.md", "## ISSUE-015: One\r\n\r\n## ISSUE-016: Two\r\n## ISSUE-015: Three\r\n"),
            ("b.md", "### ISSUE-016 - Again\n"),
        ]);
        assert_eq!(found, [
            "a.md:4 ISSUE-015 is already used at a.md:1",
            "b.md:1 ISSUE-016 is already used at a.md:3",
        ]);
    }

    #[test]
    fn headings_that_only_mention_a_number() {
        let text = "## UTF-8 on Windows\n## UTF-8 on Linux\n## ADR-001: x\nADR-001: x\n## About ADR-001: x\n##ADR-001: x\n";
        assert_eq!(check(&[("a.md", text)]), [""; 0]);
    }

    #[test]
    fn superseded_by_a_missing_entry() {
        let text = "## ADR-001: A\n- Status: Superseded by ADR-002\n## ADR-002: B\n- Status: superseded by [ADR-009](x)\n- Superseded by ADR-xxx\n";
        let found = check(&[("a.md", text), ("x", "")]);
        assert_eq!(found, ["a.md:4 superseded by ADR-009, but there is no ADR-009"]);
    }

    #[test]
    fn a_pull_request_merged_since() {
        let found = check(&[
            ("ISSUES.md", "- Resolved (`c06`, PR #1365, chưa merge)\n- PR #7 is not merged\n- PR #8, not yet merged\n- #9 unmerged\n"),
            ("STATUS.md", "## Đã merge (2 PR)\n#710, #1365.\n## Now\n#7 (fixes #3) merged on 2026-12-29.\n## Merged\n- [#8](https://x/8) speed\n"),
        ]);
        assert_eq!(found, [
            "ISSUES.md:1 says #1365 is not merged, but STATUS.md:2 says it is",
            "ISSUES.md:2 says #7 is not merged, but STATUS.md:4 says it is",
            "ISSUES.md:3 says #8 is not merged, but STATUS.md:6 says it is",
        ]);
    }

    #[test]
    fn a_pull_request_that_is_still_open() {
        let found = check(&[
            ("ISSUES.md", "- PR #5, chưa merge\n- PR #6 chưa merge\n"),
            // Merging main into it, plans, other repositories and other pull requests.
            ("STATUS.md", "#5: commit `a` (2026-12-30, merge `main`), waiting for the merge.\n\
                           Delete the branch once #5 is merged. After #5 comes #4, merged 2026-12-01.\n\
                           other/repo#6 merged on 2026-12-01.\n## Merged\n#4 (before #5)\n- #6 not merged after all\n"),
        ]);
        assert_eq!(found, [""; 0]);
    }

    #[test]
    fn a_status_or_date_that_is_not_known() {
        let found = check(&[
            ("a.md", "---\r\nauthor: me\r\nstatus: shipped\r\nlast_verified: 31/12/2026\r\n---\r\n# A\r\n[x](gone.md)\r\n"),
            ("b.md", "---\nstatus: Outdated\n---\n"),
        ]);
        assert_eq!(found, [
            "a.md:3 unknown status \"shipped\"; use draft, active, outdated, deprecated or archived",
            "a.md:4 last_verified \"31/12/2026\" is not a date such as 2026-12-31",
            "a.md:7 links to gone.md, which does not exist",
            "b.md:2 unknown status \"Outdated\"; use draft, active, outdated, deprecated or archived",
        ]);
    }

    #[test]
    fn a_status_and_date_that_are_fine_or_not_ours() {
        let found = check(&[
            ("a.md", "---\nstatus: \"archived\" # old\nlast_verified: 2026-12-21\n---\n"),
            ("b.md", "---\nstatus:\nlast_verified:\nbuild:\n  status: green\n---\nstatus: shipped\nlast_verified: never\n"),
            ("c.md", "status: shipped\n"),
        ]);
        assert_eq!(found, [""; 0]);
    }

    #[test]
    fn code_comments_and_frontmatter_are_skipped() {
        let text = "---\nsource: '[x](gone.md)'\n---\n## ADR-001: A\n<!-- example:\n## ADR-001: B\n[x](gone.md)\n-->\n\
                    ```md\n## ADR-001: C\n~~~\n```\n~~~~\n```\n[x](gone.md)\n~~~~\n\
                    `[x](gone.md)` ``a ` [x](gone.md)`` <!-- [x](gone.md) --> ```[x](gone.md)```\n\
                    `<!--` a lone ` and [x](real.md)\n";
        assert_eq!(check(&[("a.md", text)]), ["a.md:18 links to real.md, which does not exist"]);
    }
}
