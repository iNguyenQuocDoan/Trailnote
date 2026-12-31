# Trailnote user guide

English | [Tiếng Việt](huong-dan.md)

Trailnote keeps long-term notes for AI agents (Claude Code, Codex, Cursor and others) inside each project. Notes are ordinary Markdown files in a `.memory/` folder. The agent is told to read the index first, then open only the notes the current task needs.

Everything stays on your computer. Trailnote sends no data anywhere and uses no database.

## What Trailnote adds to a project

```
shop-api/
  AGENTS.md            gets a "Project memory" section that tells agents how to use the notes
  .memory/
    INDEX.md           every note, grouped by category (written by Trailnote)
    api-conventions.md
    backend/login-flow.md
```

Trailnote touches nothing else in the project. `CLAUDE.md` is changed only when you click **Connect Claude Code**.

## Install

Download or build `trailnote-app` (see the [README](../README.md#install)). On Windows it is a single file, `trailnote-app.exe`. Double-click it to run.

## Language

The app is available in English and Vietnamese. It starts in your computer's language, or in English if that language is not available. Change it with the box at the bottom of the left column. Your notes can be in any language, and Trailnote never translates them.

## Add a project

Click **Add project…** in the left column and choose the project's root folder. If the project has no `.memory/` folder yet, Trailnote asks what it is for: code, a thesis or report, or both. Trailnote then:

1. creates the `.memory/` folder and `.memory/INDEX.md`;
2. copies the notes for your answer into `.memory/`, if the project had no such folder yet;
3. adds the section for agents to `AGENTS.md`, creating the file if needed;
4. remembers the project, so it is listed the next time you open the app.

Adding a project again loses nothing. Trailnote only refreshes the index and the `AGENTS.md` section, and does not copy the template again.

To add notes for another purpose later, for example when you start writing the thesis about a code project, open the project and click **Add starter notes…**. Only missing notes are added. The ones you have stay as they are.

## Templates for new projects

If all your projects need the same notes (code conventions, architecture, decisions, known issues), put them in a template. There are two: **Template for code** and **Template for theses**, in the left column. A template opens like a project, and you edit its notes like any others.

The first time you open it, the template for code holds 9 files:

| Note | Written by | Content |
|---|---|---|
| `REQUIREMENTS.md` | Business analyst | Goal, scope, user stories and acceptance criteria, business rules |
| `ARCHITECTURE.md` | Architect | Components, data flow, module boundaries, deployment |
| `DECISIONS.md` | Architect | Architecture decision records (ADRs): context, options, reasons |
| `TESTING.md` | QA, developers | Test commands, what to test, test cases |
| `EDGE_CASES.md` | QA, developers | Checklist of edge cases, and the cases picked for this project |
| `CONVENTIONS.md` | The team | Rules of this project: naming, dependencies, Git |
| `KNOWN_ISSUES.md` | Developers | Past bugs: verified cause, fix, how to stop them coming back |
| `STATUS.md` | Agents, developers | Work in progress, next and done |
| `RULES.md` | You | Your working rules for every project |

The template for theses holds 5:

| Note | Content |
|---|---|
| `THESIS.md` | Topic, research questions, method, outline, deadlines |
| `SOURCES.md` | Sources and what each one supports, where your own results come from, claims without a source |
| `WRITING.md` | Required format, citation style, terms, what the school allows with AI |
| `FEEDBACK.md` | Comments from the advisor and reviewers, and how each was handled; defense questions |
| `STATUS.md` | Work in progress, next and done |

A project for both gets the notes of both templates. `STATUS.md` is in both, so it takes the one for code.

The outlines for each entry (ADR, user story, issue) are inside `<!-- -->`, so an agent does not take them for real data. Delete the notes you do not need.

`RULES.md` is not copied into projects. The template for code holds the only copy, so you edit it in one place. Click **Connect RULES.md to Claude Code** in the template to make every Claude Code session read it. The file exists only on your computer, so rules the whole team must follow belong in `CONVENTIONS.md`.

A template is copied only into **new** projects, meaning those without a `.memory/` folder, or when you click **Add starter notes…**. Editing it does not change projects you added earlier.

## Import existing notes

Click **Import files** to choose one or more `.md` files, or **Import folder** to take every `.md` file in a folder and its subfolders. You can set a category and tags for the whole batch first.

Trailnote never overwrites a note. After the import, the app shows the results in three groups:

- **Imported**: the file was copied into `.memory/`.
- **Skipped, same content**: a note with identical text already exists (the category and tags at the top of the file are ignored). Nothing changed.
- **Skipped, name taken**: a note with this name exists and its text is different. The existing note was kept. To keep both, click **Import these files under new names**. The new file gets a name such as `login-flow-2.md`.

When it imports a folder, Trailnote skips hidden folders (`.git`, `.memory` and so on), `node_modules` and `target`.

## Read and edit notes

Click a note in the middle column to open it. Edit the text, then click **Save** or press `Ctrl+S` (`Cmd+S` on a Mac). If you close the window or open another note before saving, the app asks first.

![A note open in the app](images/note.png)

If the file changes elsewhere while you are editing (an agent writes to it, or you edit it in another program), Trailnote does not save over it. The app says "The file was changed elsewhere" and offers to open the version on disk. That discards what you typed, so copy it first if you need it.

Click **New note** to create one. Use `/` in the name to put it in a subfolder, for example `decisions/choose-database`.

## Categories and tags

A note has one category and any number of tags. Edit them in the two fields above the text, with commas between tags, then click **Update details**. Save any unsaved changes to the note first.

The left column lists categories and tags with the number of notes in each. Click one to filter.

They are written at the top of the file, in a form many other Markdown tools read too:

```markdown
---
category: decisions
tags: [db]
---
# Choose Postgres over MongoDB
```

Category and tag names cannot contain `, [ ] { } : # " '`.

## Mark a note that may be wrong

Next to the tags are two more fields. Change them and click **Update details**.

- **Status**: Draft, Active, Outdated (may be wrong by now), Deprecated (something else has replaced it) or Archived (only kept to look things up). A note without a status is active.
- **Last checked**: the day someone last compared the note with the facts.

The status is shown in the list of notes and in `INDEX.md`, so an agent knows before it opens the note. Archived notes come last in their category there. Trailnote never changes a status by itself. In the file they are written as:

```markdown
---
status: outdated
last_verified: 2026-12-21
---
```

## Search

Type in **Search notes**. The results are the notes that contain every word you typed, ignoring case, best match first. You can leave out Vietnamese marks: `bo nho` finds `bộ nhớ`. The line that matches the most words is shown under each result. Search works together with the category filter in the left column.

## Find duplicate notes

**Find duplicates** lists groups of notes in `.memory/` that have identical text. Trailnote deletes nothing. Open each one to decide which to keep.

## Check the notes

**Check notes** lists mistakes Trailnote can see, with the line each one is on. Nothing is changed. Click a note's name to open it.

- A link to a file that does not exist.
- Two entries with the same number, such as `ISSUE-015`.
- `Superseded by ADR-009` when there is no ADR-009.
- A pull request called "not merged" in one note and listed as merged in another.
- A `status` that is not one of the five, or a `last_verified` that is not a date such as `2026-12-31`.
- An `INDEX.md` that does not match the notes.

Text in code and in `<!-- -->` is skipped. Trailnote does not look anything up online, so a note that is out of date in another way is not found.

## Let agents use the notes

The section in `AGENTS.md` tells the agent to:

- read `.memory/INDEX.md` before starting work;
- open only the notes that matter, not the whole folder;
- keep every note true by itself, within work you approved: progress, bugs, verified knowledge, corrections, and documentation that has to match what was built or decided;
- ask first only when the change itself is a requirement, business rule, architecture, decision or working rule you have not approved, with all questions in one message;
- ask before deleting knowledge that is not kept anywhere else;
- change only the passage that needs it, because another agent may be working on the same note.

What counts is the change, not the file. Correcting a wrong command in `ARCHITECTURE.md` needs no question. Choosing another database does, wherever it is written down.

These are instructions, not a lock on the files. Commit `.memory/` to git so you can review every change and share the notes with your team.

Codex, Cursor and many other agents read `AGENTS.md` by themselves. **Claude Code** ignores `AGENTS.md` when the project has a `CLAUDE.md`, and versions before 2.1.277 never read it. Click **Connect Claude Code**, or run `trailnote connect claude`, to add these lines to the project's `CLAUDE.md`. The rest of the file stays as it is:

```markdown
@AGENTS.md
@.memory/INDEX.md
```

The index is included because an agent that is only told to read it first often answers without looking. If you connected a project before the second line existed, click the button again to add it.

While a project is open, the app watches its `.memory/` folder. When an agent or another editor adds, changes or deletes a file, the list and `INDEX.md` update by themselves. An open note you have not edited shows the new version too. If you are in the middle of an edit, the app keeps what you typed and warns you when you save.

`INDEX.md` does not update while the app is closed. After editing files by hand, open the app, click **Update INDEX.md and AGENTS.md**, or run `trailnote sync`.

### Let agents call Trailnote directly (MCP)

Instead of reading the files, an agent can use Trailnote as a tool over MCP. It can list notes, search, read a note or one section of it, create a note and replace one passage of a note. It cannot delete or rename notes this way. If the passage is no longer there because someone else changed it, nothing is written and the agent is told to read the note again. If the text looks like it holds an API key, a token, a private key or a password (in a URL, or given to a variable such as `DB_PASSWORD`), Trailnote refuses to save it and names the line.

Install the `trailnote` command first, then see [Connect an agent over MCP](../README.md#connect-an-agent-over-mcp) for Claude Code, Claude Desktop, Cursor and Codex.

## Command line

The `trailnote` command does the same work, for scripts or for agents:

```sh
trailnote init                          # add the project in the current folder
trailnote init --for thesis             # the same, without the question
trailnote import ~/notes --category api # import a folder
trailnote search token expired          # search
trailnote tag login-flow --add security
trailnote tag login-flow --status outdated --verified 2026-12-21
trailnote check                         # report mistakes in the notes
trailnote sync                          # update INDEX.md and AGENTS.md
trailnote sync --all                    # the same in every registered project
```

The [README](../README.md#commands) lists every command.

## Questions

**How do I delete or rename a note?**
Delete or rename the file in `.memory/` with your file manager, then click **Update INDEX.md and AGENTS.md**.

**I installed a new version of Trailnote. Do my projects get its new instructions for agents?**
Not until they are synced. Run `trailnote sync --all` once. It rewrites only the index and Trailnote's own section of `AGENTS.md` in each registered project. Your copy of `RULES.md` in the template is yours and never changes.

**Git reports a merge conflict in `INDEX.md`.**
Two branches added notes. Run `trailnote sync` and commit the result: the index is written again from the notes.

**A project says "folder missing".**
Its folder was moved or deleted. The entry stays in the list but cannot be opened. Run `trailnote workspace remove NAME`, then add the project again from its new location. Removing it from the list deletes no files.

**I get "AGENTS.md has `<!-- trailnote:start -->` but no `<!-- trailnote:end -->`".**
The line that ends Trailnote's section in `AGENTS.md` was deleted. Trailnote stops so that it does not remove your own text. Open `AGENTS.md`, delete what is left of the "Project memory" section or put the `<!-- trailnote:end -->` line back, then try again.

**Where is the list of projects kept?**
In `workspaces.tsv`, in `%APPDATA%\trailnote\` (Windows), `~/Library/Application Support/trailnote/` (macOS) or `~/.config/trailnote/` (Linux).
