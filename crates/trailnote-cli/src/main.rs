use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use trailnote_core::claude;
use trailnote_core::registry::{self, Kind, Registry};
use trailnote_core::{Doc, ImportOptions, ImportOutcome, MEMORY_DIR, MetaChange, Status, Workspace};
use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

mod mcp;

/// Markdown memory for AI agents, kept in each project's .memory/ folder.
#[derive(Parser)]
#[command(name = "trailnote", version)]
struct Cli {
    /// Workspace name from `trailnote workspace list`, or @template and @thesis for
    /// the notes new projects start with (default: the project around the current folder)
    #[arg(short, long, global = true)]
    workspace: Option<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Set up .memory/ and the AGENTS.md section in a project, and register it
    Init {
        /// Project folder (default: current folder)
        path: Option<PathBuf>,
        /// Workspace name (default: folder name)
        #[arg(long)]
        name: Option<String>,
        /// What the project is for: code, thesis (or any long report) or both. Adds the notes
        /// for it that the project does not have yet (default: ask when .memory/ is new)
        #[arg(long = "for", value_name = "KIND")]
        kind: Option<Kind>,
    },
    /// List or forget registered workspaces
    Workspace {
        #[command(subcommand)]
        cmd: WorkspaceCmd,
    },
    /// Copy .md files or whole folders into .memory/ without overwriting anything
    Import {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        #[arg(long)]
        category: Option<String>,
        /// Tag to add (repeatable)
        #[arg(long = "tag")]
        tags: Vec<String>,
        /// Import a file whose name is taken as name-2.md instead of skipping it
        #[arg(long)]
        keep_both: bool,
    },
    /// List notes
    List {
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        tag: Option<String>,
    },
    /// Print a note
    Show { note: String },
    /// Open a note in $VISUAL or $EDITOR (notepad on Windows, vi elsewhere)
    Edit { note: String },
    /// Find notes containing every word, or the closest ones if none has them in one place
    Search {
        #[arg(required = true)]
        words: Vec<String>,
        #[arg(long)]
        category: Option<String>,
    },
    /// Set a note's category, tags, status and the day it was last checked
    Tag {
        note: String,
        #[arg(long)]
        category: Option<String>,
        #[arg(long, conflicts_with = "category")]
        clear_category: bool,
        /// Tag to add (repeatable)
        #[arg(long)]
        add: Vec<String>,
        /// Tag to remove (repeatable)
        #[arg(long)]
        remove: Vec<String>,
        /// draft, active, outdated, deprecated or archived
        #[arg(long)]
        status: Option<Status>,
        /// Day someone last compared the note with the facts, such as 2026-12-31 (`--verified=` removes it)
        #[arg(long, value_name = "DATE")]
        verified: Option<String>,
    },
    /// Show notes in .memory/ that have the same content
    Dupes,
    /// Report broken links, repeated or unknown entry numbers, pull requests still called
    /// unmerged, a wrong status or date and an outdated index. Changes nothing; fails if there is a problem
    Check,
    /// Rebuild .memory/INDEX.md and the AGENTS.md section
    Sync {
        /// Every registered project, for example after updating trailnote
        #[arg(long)]
        all: bool,
    },
    /// Make an agent read trailnote's instructions without setting it up by hand
    Connect {
        #[command(subcommand)]
        cmd: ConnectCmd,
    },
    /// Serve the project's memory to AI agents over MCP (stdio)
    Mcp {
        /// Project folder (default: the folder the agent starts the server in)
        #[arg(long)]
        root: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum ConnectCmd {
    /// Add `@AGENTS.md` and `@.memory/INDEX.md` to the project's CLAUDE.md
    Claude {
        /// Instead, add the template's RULES.md to your own CLAUDE.md, for every project
        #[arg(long)]
        global: bool,
    },
}

#[derive(Subcommand)]
enum WorkspaceCmd {
    List,
    /// Forget a workspace; its files are not touched
    Remove { name: String },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Init { path, name, kind } => init(path, name, kind),
        Cmd::Workspace { cmd } => workspace(cmd),
        Cmd::Mcp { root } => mcp::serve(root.map_or_else(std::env::current_dir, Ok)?),
        Cmd::Connect { cmd: ConnectCmd::Claude { global } } => connect_claude(global, cli.workspace.as_deref()),
        // clap's conflicts_with misses a global option given before the subcommand.
        Cmd::Sync { all: true } if cli.workspace.is_some() => bail!("use either --workspace or --all"),
        Cmd::Sync { all: true } => sync_all(),
        cmd => run(cmd, open(cli.workspace.as_deref())?),
    }
}

fn home() -> Result<PathBuf> {
    registry::default_home().context("cannot find a config folder; set TRAILNOTE_HOME")
}

fn registry() -> Result<Registry> {
    Registry::load(&home()?)
}

fn open(name: Option<&str>) -> Result<Workspace> {
    match name {
        Some(name) => registry::open_workspace(&home()?, name)
            .context("see `trailnote workspace list` for the registered names"),
        None => Workspace::discover(&std::env::current_dir()?),
    }
}

fn init(path: Option<PathBuf>, name: Option<String>, kind: Option<Kind>) -> Result<()> {
    let root = match path {
        Some(p) => p,
        None => std::env::current_dir()?,
    };
    let new = !root.join(MEMORY_DIR).exists();
    // A script or an agent cannot answer, so it gets the default and a hint.
    let kind = match kind {
        None if new && std::io::stdin().is_terminal() && std::io::stdout().is_terminal() => {
            Some(ask_kind(&mut std::io::stdin().lock())?)
        }
        kind => kind,
    };
    let (name, ws, copied) = registry::init_project(&home()?, &root, name, kind)?;
    println!("workspace {name:?} ready at {}", ws.memory_dir().display());
    if copied > 0 {
        println!("added {copied} starter notes (edit them for new projects with `trailnote -w @template ...` or `-w @thesis`)");
    }
    if new && kind.is_none() {
        println!("these are the notes for code; to add those for a thesis or report, run `trailnote init --for thesis`");
    }
    if !claude::is_connected(&ws) {
        println!("Claude Code: run `trailnote connect claude` there, or it may never look at the notes");
    }
    Ok(())
}

fn ask_kind(input: &mut impl BufRead) -> Result<Kind> {
    loop {
        print!("What is this project for?\n  1  code\n  2  thesis or report\n  3  both\nType 1, 2 or 3: ");
        std::io::stdout().flush()?;
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            bail!("no answer; pass --for code, --for thesis or --for both");
        }
        match line.trim() {
            "1" => return Ok(Kind::Code),
            "2" => return Ok(Kind::Thesis),
            "3" => return Ok(Kind::Both),
            _ => {}
        }
    }
}

fn sync_all() -> Result<()> {
    let home = home()?;
    let mut failed = 0;
    for project in registry()?.entries() {
        if !project.path.join(MEMORY_DIR).is_dir() {
            println!("{}: missing, skipped", project.name);
            continue;
        }
        match Workspace::open(&project.path).and_then(|ws| registry::sync(&home, &ws)) {
            Ok(changed) if changed.is_empty() => println!("{}: up to date", project.name),
            Ok(changed) => println!("{}: updated {}", project.name, changed.join(" and ")),
            // One broken project must not keep the others from being updated.
            Err(e) => {
                failed += 1;
                eprintln!("{}: {e:#}", project.name);
            }
        }
    }
    if failed > 0 {
        bail!("{failed} projects were not updated");
    }
    Ok(())
}

fn connect_claude(global: bool, workspace: Option<&str>) -> Result<()> {
    let done = if global {
        let user_home = std::env::home_dir().context("cannot find your home folder")?;
        claude::connect_rules(&home()?, &user_home, &claude::config_dir(&user_home))?
    } else {
        claude::connect_project(&home()?, &open(workspace)?)?
    };
    let what = if done.added { "connected" } else { "already connected" };
    println!("{what}: {}", done.file.display());
    Ok(())
}

fn workspace(cmd: WorkspaceCmd) -> Result<()> {
    match cmd {
        WorkspaceCmd::List => {
            let reg = registry()?;
            if reg.entries().is_empty() {
                println!("no workspaces yet; run `trailnote init` in a project");
            }
            for e in reg.entries() {
                let missing = if e.path.join(MEMORY_DIR).is_dir() { "" } else { "  (missing)" };
                println!("{}\t{}{missing}", e.name, e.path.display());
            }
        }
        WorkspaceCmd::Remove { name } => {
            let e = registry::forget_project(&home()?, &name)?;
            println!("forgot {:?}; files in {} were not touched", e.name, e.path.display());
        }
    }
    Ok(())
}

fn run(cmd: Cmd, ws: Workspace) -> Result<()> {
    match cmd {
        Cmd::Import { paths, category, tags, keep_both } => {
            let outcomes = ws.import(&paths, &ImportOptions { category, tags, keep_both })?;
            let (mut imported, mut duplicate, mut conflict) = (0, 0, 0);
            for outcome in &outcomes {
                match outcome {
                    ImportOutcome::Imported { source, id } => {
                        imported += 1;
                        println!("imported   {id}  from {}", source.display());
                    }
                    ImportOutcome::Duplicate { source, existing } => {
                        duplicate += 1;
                        println!("duplicate  {}  same content as {existing}, skipped", source.display());
                    }
                    ImportOutcome::Conflict { source, existing } => {
                        conflict += 1;
                        println!(
                            "conflict   {}  {existing} already exists with other content, skipped",
                            source.display()
                        );
                    }
                }
            }
            println!("{imported} imported, {duplicate} duplicate, {conflict} conflict");
            if conflict > 0 {
                println!("run again with --keep-both to import conflicting files under a new name");
            }
        }
        Cmd::List { category, tag } => {
            let docs = ws.docs()?;
            let shown: Vec<_> = docs
                .iter()
                .filter(|d| category.is_none() || d.category == category)
                .filter(|d| tag.as_ref().is_none_or(|t| d.tags.contains(t)))
                .collect();
            if shown.is_empty() {
                println!("no notes");
            }
            shown.into_iter().for_each(print_doc);
        }
        Cmd::Show { note } => print!("{}", ws.read(&note)?),
        Cmd::Edit { note } => {
            let path = ws.path_of(&note)?;
            if !path.is_file() {
                bail!("no note {note:?}; see `trailnote list`");
            }
            open_editor(&path)?;
            ws.write_index()?;
        }
        Cmd::Search { words, category } => {
            let results = ws.search(&words.join(" "))?;
            let results: Vec<_> = results
                .into_iter()
                .filter(|r| category.is_none() || r.doc.category == category)
                .collect();
            if results.is_empty() {
                println!("nothing found");
            }
            if !results.is_empty() && !results.iter().any(|r| r.missing.is_empty() && !r.scattered) {
                println!("no note has every word in one place; the closest:");
            }
            for r in results {
                print_doc(&r.doc);
                if !r.missing.is_empty() {
                    println!("    without: {}", r.missing.join(", "));
                }
                if r.scattered {
                    println!("    words in different places");
                }
                for (line, text, _) in r.lines.iter().take(5) {
                    println!("    {line}: {text}");
                }
                if r.lines.len() > 5 {
                    println!("    ... {} more lines", r.lines.len() - 5);
                }
            }
        }
        Cmd::Tag { note, category, clear_category, add, remove, status, verified } => {
            let labels = category.is_some() || clear_category || !add.is_empty() || !remove.is_empty();
            if !labels && status.is_none() && verified.is_none() {
                bail!("nothing to change; pass --category, --clear-category, --add, --remove, --status or --verified");
            }
            let change =
                MetaChange { category, clear_category, add_tags: add, remove_tags: remove, status, last_verified: verified };
            print_doc(&ws.classify(&note, &change)?);
        }
        Cmd::Dupes => {
            let groups = ws.duplicates()?;
            if groups.is_empty() {
                println!("no duplicates");
            }
            for group in groups {
                println!("same content: {}", group.join(", "));
            }
        }
        Cmd::Check => {
            let problems = ws.check()?;
            for p in &problems {
                println!("{}:{}  {}", p.id, p.line, p.fault);
            }
            match problems.len() {
                0 => println!("no problems"),
                1 => bail!("1 problem"),
                n => bail!("{n} problems"),
            }
        }
        Cmd::Sync { .. } => {
            let changed = registry::sync(&home()?, &ws)?;
            if changed.is_empty() {
                println!("{} is up to date", ws.root().display());
            } else {
                println!("updated {} in {}", changed.join(" and "), ws.root().display());
            }
        }
        Cmd::Init { .. } | Cmd::Workspace { .. } | Cmd::Connect { .. } | Cmd::Mcp { .. } => unreachable!("handled in main"),
    }
    Ok(())
}

fn print_doc(doc: &Doc) {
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
    let meta = if meta.is_empty() { String::new() } else { format!("  ({})", meta.join("; ")) };
    println!("{}  {}{meta}", doc.id, doc.title);
}

fn open_editor(path: &Path) -> Result<()> {
    let editor = ["VISUAL", "EDITOR"]
        .iter()
        .filter_map(|var| std::env::var(var).ok())
        .find(|v| !v.trim().is_empty())
        .unwrap_or_else(|| if cfg!(windows) { "notepad".into() } else { "vi".into() });
    let mut parts = editor.split_whitespace();
    let program = parts.next().context("editor command is empty")?;
    let status = Command::new(program)
        .args(parts)
        .arg(path)
        .status()
        .with_context(|| format!("cannot start editor {program:?}"))?;
    if !status.success() {
        bail!("editor exited with {status}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_is_asked_again_until_it_is_answered() {
        assert_eq!(ask_kind(&mut "\nyes\n 2 \r\n1\n".as_bytes()).unwrap(), Kind::Thesis);
        assert!(ask_kind(&mut "maybe\n".as_bytes()).is_err());
    }

    #[test]
    fn init_takes_a_known_kind_only() {
        assert!(Cli::try_parse_from(["trailnote", "init", "--for", "both"]).is_ok());
        assert!(Cli::try_parse_from(["trailnote", "init", "--for", "novel"]).is_err());
    }
}
