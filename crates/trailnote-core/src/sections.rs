//! Headings of a note and the text under them.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use anyhow::{Result, bail};

use crate::words::{bare_word, found, hits, normalized};
use crate::{check, frontmatter};

/// Headings named when the one asked for is not clear.
const LISTED: usize = 10;

pub(crate) struct Heading<'a> {
    /// Line in the note, from 0.
    line: usize,
    /// Number of `#`.
    level: usize,
    title: &'a str,
    /// No other heading of the note has this text.
    unique: bool,
}

pub(crate) fn headings(text: &str) -> Vec<Heading<'_>> {
    let body = frontmatter::parse(text).1;
    let skipped = text.lines().count() - body.lines().count();
    let mut headings: Vec<_> = check::visible_body(body)
        .filter(|(_, _, visible)| check::heading(visible).is_some())
        .filter_map(|(i, line, _)| {
            let level = line.len() - line.trim_start_matches('#').len();
            Some(Heading { line: skipped + i, level, title: check::heading(line)?, unique: true })
        })
        .collect();
    let mut seen = HashMap::new();
    for i in 0..headings.len() {
        if let Some(first) = seen.insert(normalized(headings[i].title), i) {
            headings[first].unique = false;
            headings[i].unique = false;
        }
    }
    headings
}

/// The heading `wanted` with everything under it. See [`crate::Workspace::read_section`].
pub(crate) fn section<'a>(id: &str, text: &'a str, wanted: &str) -> Result<&'a str> {
    let headings = headings(text);
    if headings.is_empty() {
        bail!("{id} has no headings; read the whole note");
    }
    let title = normalized(wanted.trim_start_matches('#').trim());
    let words: Vec<_> = title.split_whitespace().map(|w| bare_word(w).to_string()).collect();
    let mut found: Vec<_> = headings.iter().filter(|h| normalized(h.title) == title).collect();
    if found.is_empty() {
        found = headings.iter().filter(|h| hits(h.title, &words) == words.len()).collect();
    }
    let [start] = found[..] else {
        let mut names: Vec<String>;
        let problem = if found.is_empty() {
            let mut closest: Vec<_> = headings.iter().filter(|h| h.unique).collect();
            closest.sort_by_key(|h| (Reverse(hits(h.title, &words)), h.level));
            names = closest.iter().map(|h| h.title.to_string()).collect();
            format!("no heading of {id} matches {wanted:?}")
        } else {
            // One that shares its text with another can only be reached through the heading above it.
            names = found
                .iter()
                .filter_map(|h| if h.unique { Some(h.title.to_string()) } else { above(&headings, h.line, "") })
                .collect();
            names.dedup();
            format!("{} headings of {id} match {wanted:?}", found.len())
        };
        if names.is_empty() {
            bail!("{problem}; read the whole note");
        }
        let more = names.len().saturating_sub(LISTED);
        names.truncate(LISTED);
        if more > 0 {
            names.push(format!("({more} more)"));
        }
        bail!("{problem}. Headings to ask for:\n{}", names.join("\n"));
    };
    let end = headings.iter().find(|h| h.line > start.line && h.level <= start.level);
    let offset = |line: usize| text.split_inclusive('\n').take(line).map(str::len).sum::<usize>();
    Ok(&text[offset(start.line)..end.map_or(text.len(), |h| offset(h.line))])
}

/// The most of the words that are in one place, and for each line whether it is in such a place.
/// A place is the text under one heading and under the headings above it, up to the next heading.
/// An entry and its subsections are one place too, such as a bug with its cause and its fix, unless
/// those have subsections of their own. The whole note never is. Its id and frontmatter count everywhere.
pub(crate) fn most_together(id: &str, text: &str, headings: &[Heading], words: &[String]) -> (usize, Vec<bool>) {
    struct Part {
        level: usize,
        parent: Option<usize>,
        children: Vec<usize>,
        text: String,
    }
    let frontmatter = &text[..text.len() - frontmatter::parse(text).1.len()];
    let about = format!("{id}\n{frontmatter}\n");
    let mut parts = vec![Part { level: 0, parent: None, children: Vec::new(), text: about }];
    let mut part_of = Vec::new();
    let mut headings = headings.iter().peekable();
    let mut now = 0;
    for (i, line) in text.lines().enumerate() {
        if let Some(heading) = headings.next_if(|h| h.line == i) {
            while parts[now].level >= heading.level {
                now = parts[now].parent.unwrap_or(0);
            }
            let new = parts.len();
            parts[now].children.push(new);
            parts.push(Part { level: heading.level, parent: Some(now), children: Vec::new(), text: String::new() });
            now = new;
        }
        parts[now].text.push_str(line);
        parts[now].text.push('\n');
        part_of.push(now);
    }
    let place = |at: usize| {
        let children = &parts[at].children;
        let entry = parts[at].level > 1 && children.iter().all(|child| parts[*child].children.is_empty());
        let below = if entry { &children[..] } else { &[] };
        std::iter::successors(Some(at), |at| parts[*at].parent).chain(below.iter().copied())
    };
    let found: Vec<_> = parts.iter().map(|part| found(&part.text, words)).collect();
    let together: Vec<usize> = (0..parts.len())
        .map(|at| (0..words.len()).filter(|word| place(at).any(|at| found[at][*word])).count())
        .collect();
    let most = together.iter().copied().max().unwrap_or(0);
    let best: HashSet<usize> = (0..parts.len()).filter(|at| together[*at] == most).flat_map(place).collect();
    (most, part_of.iter().map(|at| best.contains(at)).collect())
}

/// The closest heading above a line, counted from 0, that no other heading shares its text with.
/// The title of the note does not count: its section is the whole note.
pub(crate) fn above(headings: &[Heading], line: usize, note_title: &str) -> Option<String> {
    // A line that is a heading itself is not under its neighbours.
    let mut level = headings.iter().find(|h| h.line == line).map_or(usize::MAX, |h| h.level);
    for heading in headings.iter().rev().filter(|h| h.line < line) {
        if heading.level >= level {
            continue;
        }
        level = heading.level;
        if heading.unique && heading.title != note_title {
            return Some(heading.title.to_string());
        }
    }
    None
}
