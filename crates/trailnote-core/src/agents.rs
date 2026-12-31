//! The section trailnote keeps in the project's AGENTS.md, between two markers.
//! Text outside the markers belongs to the user and is never changed.

use anyhow::{Result, bail};

pub const START: &str = "<!-- trailnote:start -->";
pub const END: &str = "<!-- trailnote:end -->";
/// Markers written while the project was called Engram; the section is moved to the new ones.
const OLD_MARKERS: (&str, &str) = ("<!-- engram:start -->", "<!-- engram:end -->");

const BODY: &str = "\
## Project memory

This project keeps long-term notes as Markdown files in `.memory/`.

- Before a task, read `.memory/INDEX.md`. It lists every note, grouped by category.
- Open only the notes that relate to the task. Do not load the whole folder. Of a long note, read only the sections you need: `read_note` takes a `heading`. Read all of it only when the task needs all of it.
- If the `trailnote` MCP server is connected, use its tools (`list_notes`, `search_notes`, `read_note`, `create_note`, `edit_note`). Otherwise run `trailnote search <words>` or search `.memory/` directly.
- Within the work the user approved, keep every note true without asking, whichever file it is in: progress, bugs and their causes, verified knowledge, corrections, and documentation that has to match what was built or decided. Write only what you have verified.
- Ask first only when the change itself is something the user has not approved: a new or different requirement, business rule, architecture, decision or working rule. What the user asked for or agreed to is approved, so write it down. A wish, a doubt or an idea still being weighed ('X may be nicer') is not: leave the notes as they are and ask. Put all open questions into one message.
- Also ask before deleting knowledge that is not kept anywhere else.
- Change only the passage that needs it, starting from the file as it is now. Another agent may have edited it since you read it.
- Never edit `INDEX.md`. Trailnote generates it. After you add, rename, retitle or delete a note without the MCP tools, run `trailnote sync`.
";

pub fn block() -> String {
    format!("{START}\n{BODY}{END}")
}

/// Returns AGENTS.md with the trailnote section added or refreshed.
pub fn upsert(existing: Option<&str>) -> Result<String> {
    let block = block();
    let Some(text) = existing.filter(|t| !t.trim().is_empty()) else {
        return Ok(format!("{block}\n"));
    };
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let block = block.replace('\n', eol);
    for (start_marker, end_marker) in [(START, END), OLD_MARKERS] {
        if let Some(start) = text.find(start_marker) {
            let Some(len) = text[start..].find(end_marker) else {
                bail!("AGENTS.md has `{start_marker}` but no `{end_marker}`; fix it by hand, then retry");
            };
            let end = start + len + end_marker.len();
            return Ok(format!("{}{block}{}", &text[..start], &text[end..]));
        }
    }
    Ok(format!("{}{eol}{eol}{block}{eol}", text.trim_end()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_when_missing() {
        assert_eq!(upsert(None).unwrap(), format!("{}\n", block()));
    }

    #[test]
    fn appends_after_user_text() {
        let out = upsert(Some("# Rules\nBe nice.\n")).unwrap();
        assert_eq!(out, format!("# Rules\nBe nice.\n\n{}\n", block()));
    }

    #[test]
    fn replaces_only_between_markers() {
        let old = format!("top\n{START}\nold text\n{END}\nbottom\n");
        assert_eq!(upsert(Some(&old)).unwrap(), format!("top\n{}\nbottom\n", block()));
        let again = upsert(Some(&upsert(Some(&old)).unwrap())).unwrap();
        assert_eq!(again.matches(START).count(), 1);
    }

    #[test]
    fn moves_a_section_written_by_engram() {
        let (start, end) = OLD_MARKERS;
        let old = format!("top\n{start}\nold text\n{end}\nbottom\n");
        let out = upsert(Some(&old)).unwrap();
        assert_eq!(out, format!("top\n{}\nbottom\n", block()));
        assert!(!out.contains(start));
    }

    #[test]
    fn refuses_a_broken_block() {
        assert!(upsert(Some(&format!("{START}\nno end"))).is_err());
    }

    #[test]
    fn agents_are_told_to_read_one_section() {
        let read = BODY.lines().find(|l| l.starts_with("- Open only the notes")).unwrap();
        assert!(read.contains("`heading`"));
    }

    #[test]
    fn approval_depends_on_the_change_and_not_on_the_file() {
        let ask = BODY.lines().find(|l| l.starts_with("- Ask first only")).unwrap();
        for kind in ["requirement", "business rule", "architecture", "decision", "working rule"] {
            assert!(ask.contains(kind), "{kind}");
        }
        // Without this, Haiku wrote "SQLite may be nicer" down as a decision.
        assert!(ask.contains("still being weighed"));
        // Only the generated index is off limits by name.
        for note in ["STATUS", "KNOWN_ISSUES", "REQUIREMENTS", "ARCHITECTURE", "DECISIONS", "RULES"] {
            assert!(!BODY.contains(&format!("{note}.md")), "{note}");
        }
    }
}
