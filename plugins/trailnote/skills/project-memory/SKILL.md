---
name: project-memory
description: Use at the start of any task in a project that has a .memory/ folder, before planning or editing code, and whenever you learn something the next session would otherwise have to rediscover (a decision and its reason, the real cause of a hard bug, a convention, where work stopped). Reads and saves the project's Trailnote notes through the trailnote MCP tools.
---

# Project memory

The project keeps long-term notes as Markdown files in `.memory/`. They are plain files in the repository, often committed and reviewed like code.

## At the start of a task

1. Call `list_notes`, or `search_notes` with the words of the task.
2. Call `read_note` only for notes that bear on the task. Do not read every note. When one section is enough, pass its `heading`: `search_notes` shows the heading each line is under. If the answer ends with `Read on with offset`, the note goes on: call `read_note` again with that `offset` when you need the rest.
3. A note with status `outdated` may be wrong: check it against the project before you rely on it. `deprecated` means something else has replaced it.
4. Read `STATUS.md` when the user asks where work stopped, or before you continue earlier work.

If the tools say there is no `.memory/` folder, tell the user once that `trailnote init` sets one up. Do not run it yourself.

## What to save

Save knowledge that is verified and that a later session would need:

- A decision and the reason for it, including options that were rejected.
- The real cause of a hard or recurring bug, and how it was fixed.
- A convention of this project that the code does not show.
- How to build, test or run something when it is not obvious.

Do not save what the code, the git history or an existing note already says, guesses, or a summary of the conversation.

## How to save

- Knowledge that no note covers goes in a new note with `create_note`. Start the content with a `# ` heading. Use a folder in the id when it helps, such as `decisions/cache`.
- To correct or extend an existing note, use `edit_note`, or edit the file in `.memory/`. Change only the passage that needs it, starting from the note as it is now: another agent may have edited it since you read it.
- Within the work the user approved, do all of this without asking, whichever file it is in: progress, bugs and their causes, verified knowledge, corrections, and documentation that has to match what was built or decided.
- Ask first only when the change itself is something the user has not approved: a new or different requirement, business rule, architecture, decision or working rule. What the user asked for or agreed to is approved. A wish, a doubt or an idea still being weighed ('X may be nicer') is not: leave the notes as they are and ask. Put all open questions into one message.
- Also ask before deleting knowledge that is not kept anywhere else.
- Never edit `INDEX.md`. Trailnote generates it. After you add, rename, retitle or delete a note file without these tools, run `trailnote sync`.
- Never write a secret into a note. Name the environment variable instead. `create_note` and `edit_note` refuse text that looks like a token, a key or a password.
