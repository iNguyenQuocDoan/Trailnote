# Trailnote

[![CI](https://github.com/iNguyenQuocDoan/Trailnote/actions/workflows/ci.yml/badge.svg)](https://github.com/iNguyenQuocDoan/Trailnote/actions/workflows/ci.yml) [![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

English | [Tiếng Việt](README.vi.md)

Local, Markdown-based long-term memory for AI coding agents such as Claude Code, Codex and Cursor. Written in Rust, with a desktop app, a CLI and an MCP server. No account, nothing leaves your machine.

Trailnote was called Engram until December 2026. It is not related to the hosted service of that name.

Each project keeps its memory as plain Markdown files in a `.memory/` folder, next to the code. Trailnote has no database and no cloud service. The files are the only source of truth, so you can read them, edit them, review them in pull requests and commit them like any other file.

![Trailnote desktop app with a note open](docs/images/note.png)

## What it does

- **One memory per project.** `trailnote init` creates `.memory/` and an `INDEX.md` that lists every note by category.
- **Tells your agent how to use it.** Trailnote adds a short section to `AGENTS.md` that tells the agent to read the index first, then open only the notes it needs.
- **Imports your existing notes** from single `.md` files or whole folders, and never overwrites a note. Identical content is reported as a duplicate. A different note under the same name is reported as a conflict, and you can keep both.
- **Notes can say how far to trust them.** `status` marks a note as `draft`, `outdated`, `deprecated` or `archived`, and `last_verified` holds the day someone last compared it with the facts. The index and the MCP server show the status, so an agent knows before it opens the note. Trailnote never changes a status by itself.
- **Categories and tags** live in the note's own YAML frontmatter, so other Markdown tools can read them too.
- **Search** finds the notes that contain every word you type, case-insensitive, best match first. Vietnamese words can be typed without marks. If no note has every word in one place, the command line and the MCP server show the closest notes, name the missing words and say when the words are only spread over a note.
- **MCP server** (`trailnote mcp`) lets agents list, search, read, create and edit notes directly, with `list_notes`, `search_notes`, `read_note`, `create_note` and `edit_note`. An agent can read one section of a long note instead of all of it. Answers are kept short: a search shows ten notes at most and only the matching part of a very long line, and a note over 20,000 characters is read in parts. An edit replaces one passage and leaves the rest as it is; nothing is written if that passage has changed since the agent read it. There is no tool to delete or rename a note. A note that looks like it holds a credential (an API key, a GitHub, AWS or npm token, a private key, a password inside a URL or given to a variable such as `DB_PASSWORD`) is refused, so it does not end up in a committed file.
- **Templates for code and for theses.** A new project is asked what it is for, and gets the notes for that. Code starts with ARCHITECTURE, CONVENTIONS, DECISIONS, EDGE_CASES, KNOWN_ISSUES, REQUIREMENTS, STATUS and TESTING skeletons. A thesis or report starts with THESIS, SOURCES, WRITING, FEEDBACK and STATUS. You can edit both templates.
- **One copy of your own rules.** The template's `RULES.md` holds how you like to work. It is never copied into a project; `trailnote connect claude --global` makes every Claude Code session read it.
- **Asks about changes, not about files.** Within the work you approved, agents keep every note up to date by themselves. They ask only before a change you have not approved to a requirement, business rule, architecture, decision or working rule, or before deleting knowledge kept nowhere else. This is an instruction to the agent, not a lock on the files.
- **Safe with several agents at once.** Trailnote replaces a file in one step and makes its own processes take turns, so two agents that edit different parts of a note both keep their changes.
- **Checks the notes.** `trailnote check` reports broken links, entry numbers such as `ADR-001` used twice, `Superseded by` with a missing entry, pull requests still called "not merged" that another note lists as merged, a wrong `status` or `last_verified`, and an outdated index. It changes nothing.
- **Watches the files.** The app refreshes the list and the index when an agent or another editor changes `.memory/`.

## Why not just CLAUDE.md?

You can keep using CLAUDE.md. Trailnote covers what it does not:

- **CLAUDE.md is loaded whole into every session.** It works for a page of standing rules. Months of decisions, bug causes and status updates do not fit there. Trailnote keeps one file per note and an index, so the agent opens only the notes the task needs. On this repository's own notes, Sonnet 5 answered 38 of 40 questions with about 3,900 tokens in context. With every note loaded it answered 40 of 40 with about 17,400. See the [benchmark](docs/benchmark.md).
- **Claude Code's auto memory stays on your machine, outside the repository.** Teammates and CI never see it. `.memory/` is committed with the code, so the whole team reads the same notes and reviews changes to them in pull requests.
- **CLAUDE.md is for Claude Code only.** `.memory/` is plain Markdown with a section in `AGENTS.md`, so Codex, Cursor and other agents read the same notes.

[basic-memory](https://github.com/basicmachines-co/basic-memory) also keeps memory as Markdown on your disk. It builds one knowledge base, in `~/basic-memory` by default, with semantic search and a knowledge graph, and shares it with a team through its paid cloud. Trailnote keeps a separate memory inside each repository and shares it through git. Its search matches words, not meaning. It is a single Rust executable, with no Python to install.

## Install

On Windows, download `trailnote-0.1.4-windows-x64.zip` from the [latest release](https://github.com/iNguyenQuocDoan/Trailnote/releases/latest). It holds `trailnote.exe` (the command and the MCP server) and `trailnote-app.exe` (the desktop app). Put `trailnote.exe` in a folder on your `PATH`.

To build from source you need Rust 1.89 or newer.

```sh
git clone https://github.com/iNguyenQuocDoan/Trailnote.git
cd Trailnote
cargo install --path crates/trailnote-cli      # the `trailnote` command, includes the MCP server
cargo build --release -p trailnote-app         # the desktop app: target/release/trailnote-app(.exe)
```

To build the desktop app you need WebView2 on Windows (it ships with Windows 10 and 11), the Xcode Command Line Tools on macOS, or `libwebkit2gtk-4.1-dev`, `libgtk-3-dev` and `librsvg2-dev` on Debian or Ubuntu. Trailnote is used on Windows 11. On macOS and Ubuntu the desktop app has been tried on GitHub's machines: opening, editing and saving notes, changes made by an agent, removing a project and closing the window.

## Quick start

```sh
cd my-project
trailnote init                                   # asks: code, thesis or both; then sets up .memory/
trailnote connect claude                         # only for Claude Code: load the index in every session
trailnote import ~/notes/backend --category api  # bring in existing notes
trailnote search token expiry
```

After `init` the project contains:

```
my-project/
  AGENTS.md        a "Project memory" section between <!-- trailnote:start --> and <!-- trailnote:end -->
  .memory/
    INDEX.md       every note, grouped by category (rewritten by Trailnote)
    backend/auth.md
```

Trailnote changes nothing in `AGENTS.md` outside its own markers.

## Connect an agent over MCP

All of these run the `trailnote` command, so install it first and make sure it is on your `PATH`.

### Claude Code plugin

The plugin connects the MCP server in every project and adds a skill that tells Claude when to read the notes and what is worth saving:

```
/plugin marketplace add iNguyenQuocDoan/Trailnote
/plugin install trailnote@inguyenquocdoan
```

Then run `trailnote connect claude` once in each project, so every session starts with the index of notes (see below).

### Claude Desktop

On Windows, download `trailnote-0.1.4-windows-x64.mcpb` from the [latest release](https://github.com/iNguyenQuocDoan/Trailnote/releases/latest) and open it with Claude Desktop. It asks for the project folder whose notes Claude should use. The extension carries its own `trailnote.exe`, so nothing else needs installing.

### MCP only

Claude Code, from the project folder:

```sh
claude mcp add trailnote -- trailnote mcp
```

To share the setup with your team, add a `.mcp.json` file at the project root. Cursor reads the same format from `.cursor/mcp.json`:

```json
{
  "mcpServers": {
    "trailnote": { "command": "trailnote", "args": ["mcp"] }
  }
}
```

For Codex, add this to `~/.codex/config.toml`:

```toml
[mcp_servers.trailnote]
command = "trailnote"
args = ["mcp"]
```

The server finds the project from the folder the agent starts it in. If the agent starts it somewhere else, pass `trailnote mcp --root /path/to/project`.

Claude Code does not read `AGENTS.md` when the project has a `CLAUDE.md`, and versions before 2.1.277 never do. Run `trailnote connect claude` in the project to add the lines `@AGENTS.md` and `@.memory/INDEX.md` to its `CLAUDE.md`. The rest of the file stays as it is. The index is imported as well because an agent told only to read it first often answers without looking. The plugin and the MCP server do not do this for you.

## Commands

| Command | What it does |
|---------|--------------|
| `trailnote init [PATH] [--name N] [--for code\|thesis\|both]` | Set up `.memory/`, the index and the `AGENTS.md` section, register the project, and copy in the starter notes for a new project. Without `--for` it asks what the project is for; in a script it takes `code`. On a project that already has notes, `--for` adds only the missing ones |
| `trailnote import PATH... [--category C] [--tag T]... [--keep-both]` | Import `.md` files or folders without overwriting anything |
| `trailnote list [--category C] [--tag T]` | List notes |
| `trailnote show NOTE` / `trailnote edit NOTE` | Print a note, or open it in `$VISUAL` or `$EDITOR` |
| `trailnote search WORD... [--category C]` | Find notes that contain every word, or the closest ones if none has them in one place |
| `trailnote tag NOTE [--category C \| --clear-category] [--add T]... [--remove T]... [--status S] [--verified DATE]` | Change a note's category, tags, status and the day it was last checked. `--status active` and `--verified=` take them out |
| `trailnote dupes` | List notes with identical content |
| `trailnote check` | Report mistakes in the notes, as `note.md:line`. Changes nothing. The exit code is not 0 if there is a problem, so it can run in CI |
| `trailnote sync [--all]` | Rebuild `INDEX.md` and the `AGENTS.md` section after editing files by hand, or after a git merge conflict in `INDEX.md`. With `--all`, in every registered project, for example after updating Trailnote |
| `trailnote connect claude [--global]` | Add `@AGENTS.md` and `@.memory/INDEX.md` to the project's `CLAUDE.md`. With `--global`, add the template's `RULES.md` to your own `CLAUDE.md` instead |
| `trailnote mcp [--root PATH]` | Run the MCP server over stdio |
| `trailnote workspace list` / `remove N` | List registered projects, or forget one (its files stay where they are) |

Use `-w NAME` to work on a registered project from anywhere, or `-w @template` and `-w @thesis` to edit the templates for code and for theses.

## How it is built

```
crates/
  trailnote-core/   library: workspace, import, search, frontmatter, registry, AGENTS.md section, Claude Code connection
  trailnote-cli/    the `trailnote` binary, including the MCP server (src/mcp.rs, plain JSON-RPC, no SDK)
  trailnote-app/    Tauri 2 desktop app; the UI is plain HTML, CSS and JS with no build step
plugins/trailnote/  Claude Code plugin: the MCP server and the project-memory skill
mcpb/            Claude Desktop extension manifest; server.json lists it in the MCP Registry
```

All the logic lives in `trailnote-core`. The CLI, the MCP server and the app are thin layers over it. Every call reads the folder again, so nothing goes stale when files change outside Trailnote.

```sh
cargo test
```

## Limits

- Every command reads the whole `.memory/` folder. This stays fast up to a few thousand notes.
- Search matches words, not meaning. A word of up to three letters is only found at the start of a word: `ram` does not find `params`.
- `trailnote check` cannot tell whether a note is still true. For pull requests it only compares the notes with each other, and it knows the wording "not merged" and "merged on 2026-12-29", or a list under a heading `Merged`, in English and Vietnamese.
- Trailnote cannot see a change that another program makes in the instant between reading a file and replacing it.
- The app is in English and Vietnamese. The CLI, the MCP server and error messages are in English only.

## Documentation

- [User guide](docs/guide.md) ([in Vietnamese](docs/huong-dan.md))
- [Benchmark](docs/benchmark.md): tokens and right answers, compared with loading every note
- [README in Vietnamese](README.vi.md)

## License

MIT or Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
