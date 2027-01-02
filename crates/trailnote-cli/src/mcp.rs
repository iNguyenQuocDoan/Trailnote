//! Minimal MCP server over stdio: newline-delimited JSON-RPC 2.0, tools only.
//! Agents start it with `trailnote mcp`; it serves the project found from `root`.

use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use trailnote_core::{Doc, MetaChange, Status, Workspace, secrets};
use serde_json::{Value, json};

/// Protocol versions this server can speak; tools work the same in all of them.
const PROTOCOLS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// Notes shown for one search. Everything a tool returns fills the agent's context.
const SEARCH_NOTES: usize = 10;

/// Characters of a note shown for one read.
const READ_CHARS: usize = 20_000;

pub fn serve(root: PathBuf) -> Result<()> {
    let server = Server { root };
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(message) => server.handle(&message),
            Err(e) => Some(error(Value::Null, -32700, format!("parse error: {e}"))),
        };
        if let Some(reply) = reply {
            writeln!(out, "{reply}")?;
            out.flush()?;
        }
    }
    Ok(())
}

struct Server {
    root: PathBuf,
}

impl Server {
    /// Answers one message. Notifications (no `id`) get no answer.
    fn handle(&self, message: &Value) -> Option<Value> {
        let id = message.get("id")?.clone();
        let params = message.get("params").cloned().unwrap_or_else(|| json!({}));
        let result = match message.get("method").and_then(Value::as_str).unwrap_or("") {
            "initialize" => {
                let asked = params["protocolVersion"].as_str().unwrap_or("");
                let folder = Workspace::discover(&self.root).map_or_else(
                    |_| "There is no .memory/ folder here yet: tell the user once that `trailnote init` sets one up.".into(),
                    |ws| format!("The notes are in {}.", ws.memory_dir().display()),
                );
                let version = PROTOCOLS.iter().find(|v| **v == asked).unwrap_or(&PROTOCOLS[0]);
                json!({
                    "protocolVersion": version,
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "trailnote", "version": env!("CARGO_PKG_VERSION") },
                    "instructions": format!("Long-term notes for this project. {folder} Call list_notes or search_notes first, then read_note only for notes that matter to the task, with `heading` when one section is enough. Save new knowledge with create_note and keep existing notes true with edit_note. Within approved work this needs no permission; ask the user first only if the change itself is a requirement, business rule, architecture, decision or working rule they have not approved."),
                })
            }
            "ping" => json!({}),
            "tools/list" => json!({ "tools": tools() }),
            "tools/call" => self.call(&params),
            method => return Some(error(id, -32601, format!("method not found: {method}"))),
        };
        Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    /// Tool failures are reported inside the result, so the agent can read them.
    fn call(&self, params: &Value) -> Value {
        let name = params["name"].as_str().unwrap_or("");
        match self.run(name, &params["arguments"]) {
            Ok(text) => json!({ "content": [{ "type": "text", "text": text }] }),
            Err(e) => json!({ "content": [{ "type": "text", "text": format!("{e:#}") }], "isError": true }),
        }
    }

    fn run(&self, tool: &str, args: &Value) -> Result<String> {
        // Looked up on every call, so notes added meanwhile are always seen.
        let ws = Workspace::discover(&self.root)?;
        let text = |key: &str| args.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());
        let required = |key: &str| text(key).with_context(|| format!("missing argument `{key}`"));
        match tool {
            "list_notes" => {
                let docs: Vec<Doc> = ws
                    .docs()?
                    .into_iter()
                    .filter(|d| text("category").is_none_or(|c| d.category.as_deref() == Some(c)))
                    .filter(|d| text("tag").is_none_or(|t| d.tags.iter().any(|x| x == t)))
                    .collect();
                if docs.is_empty() {
                    return Ok("No notes.".into());
                }
                Ok(docs.iter().map(describe).collect::<Vec<_>>().join("\n"))
            }
            "search_notes" => {
                let results = ws.search(required("query")?)?;
                if results.is_empty() {
                    return Ok("No note contains those words.".into());
                }
                let note = if results.iter().any(|r| r.missing.is_empty() && !r.scattered) {
                    ""
                } else {
                    "No note has all of those words in one place. These are the closest and may be about something else. \
                     Search for other words too, such as the error message as the program prints it.\n"
                };
                let blocks: Vec<String> = results
                    .iter()
                    .take(SEARCH_NOTES)
                    .map(|r| {
                        let mut shown: Vec<_> = r.lines.iter().take(5).collect();
                        // Lines under one heading go together, so it is named once.
                        shown.sort_by_key(|(_, _, heading)| r.lines.iter().position(|l| l.2 == *heading));
                        let mut lines = Vec::new();
                        let mut last = &None;
                        for (n, line, heading) in shown {
                            if let Some(heading) = heading.as_ref().filter(|_| heading != last) {
                                lines.push(format!("  heading: {heading}"));
                            }
                            let indent = if heading.is_some() { "    " } else { "  " };
                            lines.push(format!("{indent}line {n}: {line}"));
                            last = heading;
                        }
                        let missing = match &r.missing[..] {
                            [] if r.scattered => " [words in different places]".to_string(),
                            [] => String::new(),
                            missing => format!(" [without: {}]", missing.join(", ")),
                        };
                        format!("{}{missing}\n{}", describe(&r.doc), lines.join("\n"))
                    })
                    .collect();
                let more = match results.len().saturating_sub(SEARCH_NOTES) {
                    0 => String::new(),
                    n => format!("\n{n} more notes match. Add a word to narrow the search."),
                };
                Ok(format!("{note}{}{more}", blocks.join("\n")))
            }
            "read_note" => {
                let offset = match &args["offset"] {
                    Value::Null => 0,
                    n => n.as_u64().context("`offset` must be a whole number")? as usize,
                };
                let note = match text("heading") {
                    Some(heading) => ws.read_section(required("id")?, heading)?,
                    None => ws.read(required("id")?)?,
                };
                part(&note, offset)
            }
            "create_note" => {
                let id = required("id")?;
                let content = args["content"].as_str().context("missing argument `content`")?;
                refuse_secret(content)?;
                let tags: Vec<String> = match &args["tags"] {
                    Value::Array(items) => items.iter().filter_map(Value::as_str).map(String::from).collect(),
                    Value::Null => Vec::new(),
                    _ => bail!("`tags` must be a list of strings"),
                };
                let change = MetaChange {
                    category: text("category").map(String::from),
                    add_tags: tags,
                    ..Default::default()
                };
                let doc = ws.create(id, &change.apply(content)?)?;
                Ok(format!("Created {}", describe(&doc)))
            }
            "edit_note" => {
                let passage = |key: &str| args[key].as_str().with_context(|| format!("missing argument `{key}`"));
                let new = passage("new_text")?;
                refuse_secret(new)?;
                let doc = ws.edit(required("id")?, passage("old_text")?, new)?;
                Ok(format!("Edited {}", describe(&doc)))
            }
            _ => bail!("unknown tool {tool:?}"),
        }
    }
}

/// The text from `offset` on, in characters: `READ_CHARS` at most, up to the end of a line, and how to go on.
fn part(text: &str, offset: usize) -> Result<String> {
    let total = text.chars().count();
    if offset > 0 && offset >= total {
        bail!("`offset` is past the end: there are {total} characters");
    }
    let rest: String = text.chars().skip(offset).take(READ_CHARS).collect();
    if offset + READ_CHARS >= total {
        return Ok(rest);
    }
    // A very long line is cut, or the part before it would be almost empty.
    let shown = rest.rfind('\n').filter(|at| at * 2 > rest.len()).map_or(&rest[..], |at| &rest[..=at]);
    let end = offset + shown.chars().count();
    Ok(format!("{shown}\n[Characters {offset} to {end} of {total}. Read on with offset {end}, or ask for one heading.]"))
}

fn refuse_secret(text: &str) -> Result<()> {
    if let Some(secret) = secrets::find_secret(text) {
        bail!(
            "not saved: line {} looks like a {}. Notes are plain files that often get committed. \
             Write a placeholder or the name of the environment variable instead.",
            secret.line,
            secret.kind
        );
    }
    Ok(())
}

fn describe(doc: &Doc) -> String {
    let mut meta = Vec::new();
    if doc.status != Status::Active {
        meta.push(format!("status: {}", doc.status));
    }
    if let Some(category) = &doc.category {
        meta.push(format!("category: {category}"));
    }
    if !doc.tags.is_empty() {
        meta.push(format!("tags: {}", doc.tags.join(", ")));
    }
    if let Some(date) = &doc.last_verified {
        meta.push(format!("verified: {date}"));
    }
    let meta = if meta.is_empty() { String::new() } else { format!(" ({})", meta.join("; ")) };
    format!("{}: {}{meta}", doc.id, doc.title)
}

fn error(id: Value, code: i64, message: String) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn tools() -> Value {
    let string = |description: &str| json!({ "type": "string", "description": description });
    let read_only = json!({ "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false });
    json!([
        {
            "name": "list_notes",
            "description": "List the project's notes: id, title, status, category and tags. Filter by category or tag. A note with status `outdated` may be wrong: check it against the project before relying on it. `deprecated` means something else has replaced it. `verified` is the day someone last compared the note with the facts.",
            "inputSchema": {
                "type": "object",
                "properties": { "category": string("Only this category"), "tag": string("Only notes with this tag") },
            },
            "annotations": read_only,
        },
        {
            "name": "search_notes",
            "description": "Find notes that contain every word of the query (case-insensitive), or the closest ones if none has them in one place. Among equal matches, notes with a status other than active come last. Returns the best matching lines and the heading they are under, which read_note takes as `heading`.",
            "inputSchema": {
                "type": "object",
                "properties": { "query": string("Words to look for") },
                "required": ["query"],
            },
            "annotations": read_only,
        },
        {
            "name": "read_note",
            "description": "Read one note, or only the section under one of its headings. Long text comes in parts, and each part ends with the offset of the next.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": string("Note id from list_notes or search_notes, e.g. backend/auth.md"),
                    "heading": string("Optional: only this heading and what is under it. Its text, or words that only one heading has, e.g. ISSUE-012"),
                    "offset": { "type": "integer", "minimum": 0, "description": "Optional: where to read on, as the part before said" },
                },
                "required": ["id"],
            },
            "annotations": read_only,
        },
        {
            "name": "create_note",
            "description": "Save a new note. Fails if the id is taken: existing notes are never overwritten.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": string("File name inside .memory/, folders with /, e.g. decisions/cache"),
                    "content": string("Markdown text; start with a # heading"),
                    "category": string("Optional category"),
                    "tags": { "type": "array", "items": { "type": "string" }, "description": "Optional tags" },
                },
                "required": ["id", "content"],
            },
            // Never overwrites, so a repeated call changes nothing.
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
        },
        {
            "name": "edit_note",
            "description": "Replace one passage of an existing note and leave the rest as it is. Fails if old_text is not in the note exactly once.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": string("Note id from list_notes or search_notes"),
                    "old_text": string("Text to replace, exactly as read_note returned it"),
                    "new_text": string("Text to put in its place. To add a line, repeat old_text and put the new line next to it"),
                },
                "required": ["id", "old_text", "new_text"],
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> (tempfile::TempDir, Server) {
        let dir = tempfile::tempdir().unwrap();
        Workspace::init(dir.path()).unwrap();
        let root = dir.path().join("src");
        (dir, Server { root })
    }

    fn call(server: &Server, tool: &str, arguments: Value) -> Value {
        let message = json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call",
            "params": { "name": tool, "arguments": arguments } });
        server.handle(&message).unwrap()["result"].clone()
    }

    fn text(result: &Value) -> &str {
        result["content"][0]["text"].as_str().unwrap()
    }

    #[test]
    fn handshake_and_tool_list() {
        let (_dir, server) = server();
        let init = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t" } } });
        let reply = server.handle(&init).unwrap();
        assert_eq!(reply["id"], 1);
        assert_eq!(reply["result"]["protocolVersion"], "2025-06-18");
        // A server started below another project's folder serves that project, so it says which.
        let folder = server.root.parent().unwrap().join(".memory").display().to_string();
        assert!(reply["result"]["instructions"].as_str().unwrap().contains(&folder));

        let unknown_version = json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize",
            "params": { "protocolVersion": "1999-01-01" } });
        assert_eq!(server.handle(&unknown_version).unwrap()["result"]["protocolVersion"], PROTOCOLS[0]);

        assert!(server.handle(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none());

        let list = server.handle(&json!({ "jsonrpc": "2.0", "id": "a", "method": "tools/list" })).unwrap();
        let names: Vec<_> = list["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].clone()).collect();
        assert_eq!(names, ["list_notes", "search_notes", "read_note", "create_note", "edit_note"]);
        let documents = [
            ("README.md", include_str!("../../../README.md")),
            ("README.vi.md", include_str!("../../../README.vi.md")),
            ("mcpb/manifest.json", include_str!("../../../mcpb/manifest.json")),
        ];
        for (file, text) in documents {
            for name in &names {
                assert!(text.contains(name.as_str().unwrap()), "{file} does not name {name}");
            }
        }
        for tool in list["result"]["tools"].as_array().unwrap() {
            let read_only = !["create_note", "edit_note"].contains(&tool["name"].as_str().unwrap());
            assert_eq!(tool["annotations"]["readOnlyHint"], read_only);
            for hint in ["destructiveHint", "idempotentHint", "openWorldHint"] {
                assert!(tool["annotations"][hint].is_boolean(), "{hint}");
            }
        }

        let missing = server.handle(&json!({ "jsonrpc": "2.0", "id": 3, "method": "nope" })).unwrap();
        assert_eq!(missing["error"]["code"], -32601);
    }

    #[test]
    fn create_list_search_read() {
        let (_dir, server) = server();
        let created = call(&server, "create_note", json!({
            "id": "decisions/cache", "content": "# Cache\nRedis, 5 minute expiry.\n",
            "category": "decisions", "tags": ["redis"] }));
        assert_eq!(text(&created), "Created decisions/cache.md: Cache (category: decisions; tags: redis)");

        let again = call(&server, "create_note", json!({ "id": "decisions/cache", "content": "other" }));
        assert_eq!(again["isError"], true);

        // Made up, and joined at run time so secret scanners do not flag it.
        let token = ["ghp_", "16C7e42F292c6912E7710c838347Ae178B4a"].concat();
        let leak = call(&server, "create_note", json!({ "id": "deploy", "content": format!("# Deploy\nGH_TOKEN={token}\n") }));
        assert_eq!(leak["isError"], true);
        assert!(text(&leak).starts_with("not saved: line 2 looks like a GitHub token."));
        assert!(!text(&leak).contains(&token));
        assert_eq!(call(&server, "read_note", json!({ "id": "deploy.md" }))["isError"], true);

        assert!(text(&call(&server, "list_notes", json!({ "tag": "redis" }))).starts_with("decisions/cache.md"));
        assert_eq!(text(&call(&server, "list_notes", json!({ "category": "other" }))), "No notes.");
        assert!(text(&call(&server, "search_notes", json!({ "query": "minute REDIS" }))).contains("line 6: Redis, 5 minute expiry."));
        assert!(text(&call(&server, "read_note", json!({ "id": "decisions/cache" }))).ends_with("# Cache\nRedis, 5 minute expiry.\n"));

        let near = call(&server, "search_notes", json!({ "query": "redis expiry policy" }));
        assert!(text(&near).starts_with("No note has all of those words in one place."));
        assert!(text(&near).contains("\ndecisions/cache.md: Cache"));
        assert!(text(&near).contains("[without: policy]"));
        assert_eq!(text(&call(&server, "search_notes", json!({ "query": "kafka" }))), "No note contains those words.");

        let bad = call(&server, "read_note", json!({ "id": "../secret" }));
        assert_eq!(bad["isError"], true);
        assert_eq!(call(&server, "search_notes", json!({}))["isError"], true);
    }

    #[test]
    fn a_status_is_shown_before_the_note_is_opened() {
        let (_dir, server) = server();
        call(&server, "create_note", json!({ "id": "old", "category": "api",
            "content": "---\nstatus: deprecated\nlast_verified: 2026-12-21\n---\n# Old login\ncookies\n" }));
        let line = "old.md: Old login (status: deprecated; category: api; verified: 2026-12-21)";
        assert_eq!(text(&call(&server, "list_notes", json!({}))), line);
        assert!(text(&call(&server, "search_notes", json!({ "query": "cookies" }))).starts_with(line));
    }

    #[test]
    fn a_search_says_when_the_words_are_only_spread_over_a_note() {
        let (_dir, server) = server();
        call(&server, "create_note", json!({ "id": "bugs", "content": "# Bugs\n## ONE\nport taken\n## TWO\napp exits\n" }));
        let found = call(&server, "search_notes", json!({ "query": "app port" }));
        assert!(text(&found).starts_with("No note has all of those words in one place."), "{}", text(&found));
        assert!(text(&found).contains("bugs.md: Bugs [words in different places]\n"));
        // Next to a section that has them all, only the other note is marked.
        call(&server, "create_note", json!({ "id": "app", "content": "# App\nport 80\n" }));
        let found = call(&server, "search_notes", json!({ "query": "app port" }));
        assert!(text(&found).starts_with("app.md: App\n"), "{}", text(&found));
        assert!(text(&found).contains("bugs.md: Bugs [words in different places]\n"));
    }

    #[test]
    fn a_search_leads_to_one_section() {
        let (_dir, server) = server();
        call(&server, "create_note", json!({ "id": "bugs", "content":
            "# Bugs\nserver list\n## BUG-1: \"Port\" is C:\\x\nThe server hangs.\nRestart the server.\n## BUG-2: Disk\nThe server is full.\n" }));
        assert_eq!(
            text(&call(&server, "search_notes", json!({ "query": "server" }))),
            "bugs.md: Bugs\n  line 2: server list\n  heading: BUG-1: \"Port\" is C:\\x\n    line 4: The server hangs.\n    \
             line 5: Restart the server.\n  heading: BUG-2: Disk\n    line 7: The server is full."
        );
        let section = call(&server, "read_note", json!({ "id": "bugs", "heading": "BUG-1: \"Port\" is C:\\x" }));
        assert_eq!(text(&section), "## BUG-1: \"Port\" is C:\\x\nThe server hangs.\nRestart the server.\n");
        assert_eq!(call(&server, "read_note", json!({ "id": "bugs", "heading": "BUG-3" }))["isError"], true);
        assert!(text(&call(&server, "read_note", json!({ "id": "bugs", "heading": " " }))).starts_with("# Bugs"));
    }

    #[test]
    fn a_search_names_each_heading_once() {
        let (_dir, server) = server();
        call(&server, "create_note", json!({ "id": "a", "content": "# A\n## One\nport\nport in use\n## Two\nuse a port\n" }));
        assert_eq!(
            text(&call(&server, "search_notes", json!({ "query": "port use" }))),
            "a.md: A\n  heading: One\n    line 4: port in use\n    line 3: port\n  heading: Two\n    line 6: use a port"
        );
    }

    #[test]
    fn a_search_shows_ten_notes_at_most() {
        let (_dir, server) = server();
        let search = || text(&call(&server, "search_notes", json!({ "query": "redis" }))).to_string();
        for n in 0..10 {
            call(&server, "create_note", json!({ "id": format!("n{n}"), "content": "redis\n" }));
        }
        assert_eq!(search().matches(".md: ").count(), 10);
        assert!(!search().contains("more"));
        for n in 10..12 {
            call(&server, "create_note", json!({ "id": format!("n{n}"), "content": "redis\n" }));
        }
        assert_eq!(search().matches(".md: ").count(), 10);
        assert!(search().ends_with("\n2 more notes match. Add a word to narrow the search."));
    }

    #[test]
    fn a_long_note_is_read_in_parts() {
        let (_dir, server) = server();
        let lines: String = (0..3000).map(|n| format!("dòng {n}\n")).collect();
        let note = format!("# Log\n## Lines\n{lines}## Dump\n{}\n## End\n", "é".repeat(READ_CHARS + 5));
        call(&server, "create_note", json!({ "id": "log", "content": note }));
        let [lines_at, dump_at, end_at] = ["## Lines", "## Dump", "## End"].map(|h| note.find(h).unwrap());
        for (heading, whole) in [("Lines", &note[lines_at..dump_at]), ("Dump", &note[dump_at..end_at]), ("", &note[..])] {
            let (mut offset, mut read, mut parts) = (0, String::new(), 0);
            loop {
                let result = call(&server, "read_note", json!({ "id": "log", "heading": heading, "offset": offset }));
                let (part, more) = text(&result).split_once("\n[Characters ").unwrap_or((text(&result), ""));
                assert!(part.chars().count() <= READ_CHARS);
                read += part;
                parts += 1;
                if more.is_empty() {
                    break;
                }
                offset = read.chars().count();
                let total = whole.chars().count();
                assert!(more.ends_with(&format!("to {offset} of {total}. Read on with offset {offset}, or ask for one heading.]")), "{more}");
            }
            assert_eq!(read, whole);
            assert_eq!(parts, whole.chars().count().div_ceil(READ_CHARS), "a part is almost empty");
        }
    }

    #[test]
    fn a_note_within_the_limit_is_read_as_it_is() {
        let (_dir, server) = server();
        let note = format!("# A\n{}", "é".repeat(READ_CHARS - 4));
        call(&server, "create_note", json!({ "id": "a", "content": note }));
        assert_eq!(text(&call(&server, "read_note", json!({ "id": "a" }))), note);
        for wrong in [json!(READ_CHARS), json!("5"), json!(-1)] {
            assert_eq!(call(&server, "read_note", json!({ "id": "a", "offset": wrong }))["isError"], true, "{wrong}");
        }
    }

    #[test]
    fn a_refused_note_leaves_nothing_behind() {
        let (_dir, server) = server();
        for wrong in [json!({ "category": "a: b" }), json!({ "tags": "not a list" })] {
            let mut note = json!({ "id": "x", "content": "# X\n" });
            note.as_object_mut().unwrap().extend(wrong.as_object().unwrap().clone());
            assert_eq!(call(&server, "create_note", note)["isError"], true);
            assert_eq!(text(&call(&server, "list_notes", json!({}))), "No notes.");
        }
    }

    #[test]
    fn edit_changes_one_passage() {
        let (_dir, server) = server();
        call(&server, "create_note", json!({ "id": "STATUS", "content": "# Status\n- login: open\n" }));
        let edit = |old: &str, new: &str| call(&server, "edit_note", json!({ "id": "STATUS", "old_text": old, "new_text": new }));
        assert_eq!(text(&edit("login: open\n", "login: done\n- logout: open\n")), "Edited STATUS.md: Status");
        assert_eq!(edit("login: open", "x")["isError"], true);

        let token = ["ghp_", "16C7e42F292c6912E7710c838347Ae178B4a"].concat();
        assert!(text(&edit("logout: open", &token)).starts_with("not saved"));
        assert_eq!(text(&call(&server, "read_note", json!({ "id": "STATUS" }))), "# Status\n- login: done\n- logout: open\n");
        assert_eq!(call(&server, "edit_note", json!({ "id": "STATUS", "old_text": "login" }))["isError"], true);
    }
}
