<!-- trailnote:start -->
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
<!-- trailnote:end -->
