//! Headings of a note and the text under them.

use std::collections::HashMap;

use anyhow::{Result, bail};

use crate::words::{Text, bare_word, normalized};
use crate::{check, frontmatter};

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
    let mut found: Vec<_> = headings.iter().filter(|h| normalized(h.title) == title).collect();
    if found.is_empty() {
        let words: Vec<_> = title.split_whitespace().map(bare_word).collect();
        found = headings
            .iter()
            .filter(|h| {
                let heading = Text::new(h.title);
                words.iter().all(|w| heading.has(w))
            })
            .collect();
    }
    let [start] = found[..] else {
        let problem = match found.len() {
            0 => format!("no heading of {id} matches {wanted:?}"),
            n => format!("{n} headings of {id} match {wanted:?}; ask for the one above it"),
        };
        let all: Vec<_> = headings.iter().map(|h| format!("{} {}", "#".repeat(h.level), h.title)).collect();
        bail!("{problem}. Its headings:\n{}", all.join("\n"));
    };
    let end = headings.iter().find(|h| h.line > start.line && h.level <= start.level);
    let offset = |line: usize| text.split_inclusive('\n').take(line).map(str::len).sum::<usize>();
    Ok(&text[offset(start.line)..end.map_or(text.len(), |h| offset(h.line))])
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
