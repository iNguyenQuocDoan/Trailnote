use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::check::{self, Fault, Problem};
use crate::frontmatter::Status;
use crate::words::{Text, bare_word, excerpt, hits, normalized};
use crate::{agents, files, frontmatter, sections};

pub const MEMORY_DIR: &str = ".memory";
/// Generated list of notes inside `.memory/`; reserved, not a note itself.
pub const INDEX_FILE: &str = "INDEX.md";
pub const AGENTS_FILE: &str = "AGENTS.md";

const SKIP_DIRS: &[&str] = &["node_modules", "target"];

/// One note. `id` is its path inside `.memory/`, with `/` separators.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Doc {
    pub id: String,
    pub title: String,
    pub category: Option<String>,
    pub tags: Vec<String>,
    pub status: Status,
    /// The day someone last compared the note with the facts, as `YYYY-MM-DD`.
    pub last_verified: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct ImportOptions {
    pub category: Option<String>,
    pub tags: Vec<String>,
    /// Import a file whose name is taken under a free `name-N.md` instead of skipping it.
    pub keep_both: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ImportOutcome {
    Imported { source: PathBuf, id: String },
    /// Same content as a note already in memory: skipped.
    Duplicate { source: PathBuf, existing: String },
    /// A note with that name exists with other content: skipped, the old note is kept.
    Conflict { source: PathBuf, existing: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    pub doc: Doc,
    /// Words of the query that this note does not have. Only filled when no note has them all.
    pub missing: Vec<String>,
    /// It has every word, but not in one place: see [`sections::most_together`]. They may be about different things.
    pub scattered: bool,
    /// Matching lines as (line number from 1, trimmed text, heading), those with the most words first.
    /// Of a long line, only the part that matches best.
    /// The heading is the closest one above the line that [`Workspace::read_section`] can find by its text.
    pub lines: Vec<(usize, String, Option<String>)>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct MetaChange {
    pub category: Option<String>,
    pub clear_category: bool,
    pub add_tags: Vec<String>,
    pub remove_tags: Vec<String>,
    pub status: Option<Status>,
    /// Empty to take it out.
    pub last_verified: Option<String>,
}

impl MetaChange {
    /// The note's text with this change made to its frontmatter. The body is not touched.
    pub fn apply(&self, text: &str) -> Result<String> {
        let (mut meta, body) = frontmatter::parse(text);
        let before = meta.clone();
        if self.clear_category {
            meta.category = None;
        }
        if let Some(category) = &self.category {
            meta.set_category(&frontmatter::check_label(category)?)?;
        }
        for tag in &self.add_tags {
            meta.add_tag(&frontmatter::check_label(tag)?);
        }
        for tag in &self.remove_tags {
            meta.remove_tag(tag.trim());
        }
        if let Some(status) = self.status {
            meta.set_status(status)?;
        }
        if let Some(date) = &self.last_verified {
            meta.set_last_verified(date)?;
        }
        Ok(if meta == before { text.to_string() } else { meta.render(body) })
    }
}

#[derive(Debug)]
pub struct Workspace {
    root: PathBuf,
}

impl Workspace {
    /// Creates `.memory/` in `root` if needed, then writes the index and the AGENTS.md section.
    pub fn init(root: &Path) -> Result<Self> {
        let ws = Self { root: std::path::absolute(root)? };
        let mem = ws.memory_dir();
        fs::create_dir_all(&mem).with_context(|| format!("cannot create {}", mem.display()))?;
        ws.sync()?;
        Ok(ws)
    }

    pub fn open(root: &Path) -> Result<Self> {
        let ws = Self { root: std::path::absolute(root)? };
        if !ws.memory_dir().is_dir() {
            bail!("{} has no {MEMORY_DIR}/ folder; run `trailnote init` there first", ws.root.display());
        }
        Ok(ws)
    }

    /// The nearest folder at or above `start` that has a `.memory/` folder.
    pub fn discover(start: &Path) -> Result<Self> {
        let start = std::path::absolute(start)?;
        match start.ancestors().find(|dir| dir.join(MEMORY_DIR).is_dir()) {
            Some(root) => Ok(Self { root: root.to_path_buf() }),
            None => bail!(
                "no {MEMORY_DIR}/ folder in {} or above it; run `trailnote init` or pass --workspace",
                start.display()
            ),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn memory_dir(&self) -> PathBuf {
        self.root.join(MEMORY_DIR)
    }

    /// File path of a note. Accepts `notes/a`, `notes/a.md` or `.memory/notes/a.md`,
    /// and refuses anything that would leave `.memory/`.
    pub fn path_of(&self, id: &str) -> Result<PathBuf> {
        let trimmed = id.trim();
        let trimmed = [".memory/", ".memory\\"]
            .iter()
            .find_map(|p| trimmed.strip_prefix(p))
            .unwrap_or(trimmed);
        let mut rel = PathBuf::new();
        for part in trimmed.split(['/', '\\']) {
            if part.is_empty() || part == "." || part == ".." || part.contains(':') {
                bail!("invalid note name {id:?}");
            }
            rel.push(part);
        }
        if !is_markdown(&rel) {
            rel.as_mut_os_string().push(".md");
        }
        Ok(self.memory_dir().join(rel))
    }

    /// As [`Self::path_of`], but not for the index: what is written there is lost on the next sync.
    fn note_path(&self, id: &str) -> Result<PathBuf> {
        let path = self.path_of(id)?;
        let index = self.memory_dir().join(INDEX_FILE);
        // `index.md` is the same file on Windows and macOS, but another note on Linux.
        let same = if cfg!(any(windows, target_os = "macos")) {
            path.as_os_str().eq_ignore_ascii_case(&index)
        } else {
            path == index
        };
        if same {
            bail!("{INDEX_FILE} is generated from the notes; change the notes instead");
        }
        Ok(path)
    }

    pub fn read(&self, id: &str) -> Result<String> {
        let path = self.path_of(id)?;
        fs::read_to_string(&path).with_context(|| format!("cannot read note {id:?}"))
    }

    /// One heading of a note with everything under it, exactly as written.
    /// `heading` is its text, or words that only one heading has.
    pub fn read_section(&self, id: &str, heading: &str) -> Result<String> {
        sections::section(id, &self.read(id)?, heading).map(str::to_string)
    }

    pub fn docs(&self) -> Result<Vec<Doc>> {
        Ok(self.load_all()?.iter().map(|(id, text)| doc_from(id, text)).collect())
    }

    /// Copies Markdown files, or every `.md` file under a folder, into `.memory/`.
    /// Never replaces an existing note: same content is a duplicate, same name is a conflict.
    pub fn import(&self, sources: &[PathBuf], opts: &ImportOptions) -> Result<Vec<ImportOutcome>> {
        let change =
            MetaChange { category: opts.category.clone(), add_tags: opts.tags.clone(), ..Default::default() };

        // Read every source first, so a bad one stops the import before anything is written.
        let mut plan = Vec::new();
        for src in sources {
            let src = std::path::absolute(src)?;
            if src.is_dir() {
                let mut files = Vec::new();
                markdown_files(&src, &mut files)?;
                for file in files {
                    let rel = file.strip_prefix(&src)?.to_path_buf();
                    plan.push((file, rel));
                }
            } else if src.is_file() && is_markdown(&src) {
                let name = PathBuf::from(src.file_name().unwrap_or_default());
                plan.push((src, name));
            } else {
                bail!("{} is not a Markdown file or a folder", src.display());
            }
        }
        let plan = plan
            .into_iter()
            .map(|(src, rel)| {
                let text = fs::read_to_string(&src)
                    .with_context(|| format!("cannot read {} as UTF-8 text", src.display()))?;
                let text = change.apply(&text).with_context(|| format!("cannot import {}", src.display()))?;
                Ok((src, rel, text))
            })
            .collect::<Result<Vec<_>>>()?;

        let mut known: HashMap<String, String> = self
            .load_all()?
            .into_iter()
            .map(|(id, text)| (body_key(&text), id))
            .filter(|(key, _)| !key.is_empty())
            .collect();

        let guard = files::lock()?;
        let mem = self.memory_dir();
        let mut outcomes = Vec::new();
        for (source, rel, text) in plan {
            let key = body_key(&text);
            if let Some(existing) = known.get(&key).filter(|_| !key.is_empty()) {
                outcomes.push(ImportOutcome::Duplicate { source, existing: existing.clone() });
                continue;
            }
            let mut target = mem.join(&rel);
            if target.exists() {
                if !opts.keep_both {
                    outcomes.push(ImportOutcome::Conflict { source, existing: id_of(&rel) });
                    continue;
                }
                target = free_name(&target);
            }
            if let Some(dir) = target.parent() {
                fs::create_dir_all(dir)?;
            }
            // create_new: never replace a file, even one that appeared after the exists() check.
            fs::File::create_new(&target)
                .and_then(|mut f| f.write_all(text.as_bytes()))
                .with_context(|| format!("cannot write {}", target.display()))?;
            let id = id_of(target.strip_prefix(&mem)?);
            if !key.is_empty() {
                known.insert(key, id.clone());
            }
            outcomes.push(ImportOutcome::Imported { source, id });
        }
        drop(guard);

        if outcomes.iter().any(|o| matches!(o, ImportOutcome::Imported { .. })) {
            self.write_index()?;
        }
        Ok(outcomes)
    }

    /// Creates a new note. Fails if a note with that name exists.
    pub fn create(&self, id: &str, content: &str) -> Result<Doc> {
        let path = self.note_path(id)?;
        let folders = path.strip_prefix(self.memory_dir())?.parent().into_iter().flatten();
        if let Some(folder) = folders.map(|f| f.to_string_lossy()).find(|f| is_skipped(f)) {
            bail!("notes in a folder named {folder:?} are not listed or searched; use another folder");
        }
        let guard = files::lock()?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::File::create_new(&path)
            .and_then(|mut f| f.write_all(content.as_bytes()))
            .map_err(|e| match e.kind() {
                ErrorKind::AlreadyExists => anyhow::anyhow!("a note named {id:?} already exists"),
                _ => anyhow::Error::new(e).context(format!("cannot write {}", path.display())),
            })?;
        drop(guard);
        self.write_index()?;
        Ok(doc_from(&id_of(path.strip_prefix(self.memory_dir())?), content))
    }

    /// Copies every note of `other`, except `skip`, that this workspace does not have yet.
    /// Existing notes are never replaced. Returns how many were copied.
    pub fn copy_notes_from(&self, other: &Workspace, skip: &str) -> Result<usize> {
        let mut copied = 0;
        for (id, text) in other.load_all()? {
            let path = self.path_of(&id)?;
            if id == skip || path.exists() {
                continue;
            }
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            fs::File::create_new(&path)
                .and_then(|mut f| f.write_all(text.as_bytes()))
                .with_context(|| format!("cannot write {}", path.display()))?;
            copied += 1;
        }
        if copied > 0 {
            self.write_index()?;
        }
        Ok(copied)
    }

    /// Replaces a note's text, but only if the file still holds `expected`,
    /// so a change made outside the editor is never lost.
    pub fn save(&self, id: &str, expected: &str, content: &str) -> Result<Doc> {
        self.rewrite(id, |current| {
            if current != expected {
                bail!("{id} was changed outside this editor since you opened it; reload it before saving");
            }
            Ok(content.to_string())
        })
    }

    /// Replaces one passage of a note and leaves the rest as it is on disk now, so agents
    /// working on different parts of a note do not undo each other's changes.
    pub fn edit(&self, id: &str, old: &str, new: &str) -> Result<Doc> {
        if old.is_empty() {
            bail!("the text to replace is empty");
        }
        self.rewrite(id, |current| {
            let crlf = current.contains("\r\n");
            let eol = |text: &str| {
                let text = text.replace("\r\n", "\n");
                if crlf { text.replace('\n', "\r\n") } else { text }
            };
            let old = eol(old);
            match current.matches(&old).count() {
                1 => Ok(current.replacen(&old, &eol(new), 1)),
                0 => bail!("{id} does not contain the text to replace; read it again, it may have changed"),
                n => bail!("{id} contains the text to replace {n} times; include more of the text around it"),
            }
        })
    }

    /// Reads a note, lets `change` make the new text, and writes that if it differs.
    fn rewrite(&self, id: &str, change: impl FnOnce(&str) -> Result<String>) -> Result<Doc> {
        let path = self.note_path(id)?;
        let guard = files::lock()?;
        let text = fs::read_to_string(&path).with_context(|| format!("cannot read note {id:?}"))?;
        let new_text = change(&text)?;
        if new_text != text {
            files::write(&path, &new_text)?;
        }
        drop(guard);
        self.write_index()?;
        Ok(doc_from(&id_of(path.strip_prefix(self.memory_dir())?), &new_text))
    }

    /// Changes a note's category, tags, status and day of last check. The body is not touched.
    pub fn classify(&self, id: &str, change: &MetaChange) -> Result<Doc> {
        self.rewrite(id, |text| change.apply(text))
    }

    /// Notes that contain every word of `query`, case-insensitive, with the lines that match.
    /// If there are none, the notes with the most of its words, but at least half of them.
    /// Words that are only spread over a note do not rule out others: up to three others
    /// with at least half of the words in one place, and no less than two, are returned as well.
    /// Those with the most words in one place come first, then those with the most words,
    /// then with the most in a single line, then those to trust most.
    pub fn search(&self, query: &str) -> Result<Vec<SearchResult>> {
        let words: Vec<String> = query.split_whitespace().map(|w| normalized(bare_word(w))).collect();
        if words.is_empty() {
            bail!("search query is empty");
        }
        let mut results = Vec::new();
        for (id, text) in self.load_all()? {
            let note = Text::new(&format!("{id}\n{text}"));
            let missing: Vec<String> = words.iter().filter(|w| !note.has(w)).cloned().collect();
            if missing.len() * 2 > words.len() {
                continue;
            }
            let mut lines: Vec<_> =
                text.lines().enumerate().map(|(i, line)| (hits(line, &words), i + 1, line)).filter(|l| l.0 > 0).collect();
            let best = lines.iter().map(|l| l.0).max().unwrap_or(0);
            let doc = doc_from(&id, &text);
            let headings = sections::headings(&text);
            let (together, in_best) = sections::most_together(&id, &text, &headings, &words);
            lines.sort_by_key(|l| (!in_best[l.1 - 1], std::cmp::Reverse(l.0)));
            let scattered = missing.is_empty() && together < words.len();
            let lines = lines
                .into_iter()
                .map(|(_, n, line)| (n, excerpt(line.trim(), &words), sections::above(&headings, n - 1, &doc.title)))
                .collect();
            results.push((together, best, SearchResult { doc, missing, scattered, lines }));
        }
        let fewest = results.iter().map(|(.., r)| r.missing.len()).min().unwrap_or(0);
        let most = results.iter().map(|(together, ..)| *together).max().unwrap_or(0);
        // With every word in one place somewhere, near misses stay out.
        // Neither does one word count as near, or a search for two would list every note with either.
        let near = |together: usize| most < words.len() && together > 1 && together * 2 >= words.len();
        results.sort_by_key(|(together, best, r)| {
            (std::cmp::Reverse(*together), r.missing.len(), std::cmp::Reverse(*best), r.doc.status)
        });
        let mut room = 3;
        results.retain(|(together, _, r)| {
            let is_near = r.missing.len() > fewest && near(*together) && room > 0;
            room -= usize::from(is_near);
            is_near || r.missing.len() == fewest
        });
        Ok(results.into_iter().map(|(.., r)| r).collect())
    }

    /// Groups of notes whose bodies are identical (frontmatter and line endings ignored).
    pub fn duplicates(&self) -> Result<Vec<Vec<String>>> {
        let mut groups: HashMap<String, Vec<String>> = HashMap::new();
        for (id, text) in self.load_all()? {
            let key = body_key(&text);
            if !key.is_empty() {
                groups.entry(key).or_default().push(id);
            }
        }
        let mut groups: Vec<_> = groups.into_values().filter(|g| g.len() > 1).collect();
        groups.sort();
        Ok(groups)
    }

    /// Mistakes in the notes, such as a broken link. Nothing is changed.
    pub fn check(&self) -> Result<Vec<Problem>> {
        let mut problems = check::find(&self.memory_dir(), &self.load_all()?);
        if !self.index_is_current(&render_index(&self.docs()?)) {
            problems.push(Problem { id: INDEX_FILE.to_string(), line: 1, fault: Fault::StaleIndex });
        }
        Ok(problems)
    }

    fn index_is_current(&self, index: &str) -> bool {
        let path = self.memory_dir().join(INDEX_FILE);
        fs::read_to_string(path).is_ok_and(|old| old.replace("\r\n", "\n") == index)
    }

    /// Rewrites `.memory/INDEX.md` and the trailnote section of AGENTS.md: the files that
    /// changed, as paths from the project root.
    pub fn sync(&self) -> Result<Vec<String>> {
        let mut changed = Vec::new();
        if self.write_index()? {
            changed.push(format!("{MEMORY_DIR}/{INDEX_FILE}"));
        }
        let _guard = files::lock()?;
        let path = self.root.join(AGENTS_FILE);
        let old = match fs::read_to_string(&path) {
            Ok(text) => Some(text),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
        };
        let new = agents::upsert(old.as_deref())?;
        if old.as_deref() != Some(new.as_str()) {
            files::write(&path, &new)?;
            changed.push(AGENTS_FILE.to_string());
        }
        Ok(changed)
    }

    /// Rewrites `.memory/INDEX.md`: false when it already said the same.
    pub fn write_index(&self) -> Result<bool> {
        // Held from listing the notes to writing them down, or an older list could land last.
        let _guard = files::lock()?;
        let index = render_index(&self.docs()?);
        if self.index_is_current(&index) {
            return Ok(false);
        }
        files::write(&self.memory_dir().join(INDEX_FILE), &index)?;
        Ok(true)
    }

    /// Every note as (id, text), sorted by id.
    // shortcut: reads the whole folder on each call; fine for thousands of notes, add a cached index if it gets slow.
    fn load_all(&self) -> Result<Vec<(String, String)>> {
        let mem = self.memory_dir();
        let mut files = Vec::new();
        markdown_files(&mem, &mut files)?;
        let mut notes = Vec::new();
        for path in files {
            let id = id_of(path.strip_prefix(&mem)?);
            if id == INDEX_FILE {
                continue;
            }
            let bytes = fs::read(&path).with_context(|| format!("cannot read {}", path.display()))?;
            notes.push((id, String::from_utf8_lossy(&bytes).into_owned()));
        }
        notes.sort();
        Ok(notes)
    }
}

fn doc_from(id: &str, text: &str) -> Doc {
    let (meta, body) = frontmatter::parse(text);
    let title = check::visible_body(body)
        .find_map(|(_, line, visible)| line.strip_prefix("# ").filter(|_| visible.starts_with("# ")))
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            let stem = Path::new(id).file_stem().unwrap_or_default();
            stem.to_string_lossy().into_owned()
        });
    Doc {
        id: id.to_string(),
        title,
        status: meta.status(),
        last_verified: meta.last_verified(),
        category: meta.category,
        tags: meta.tags,
    }
}

/// What two notes must share to count as duplicates.
fn body_key(text: &str) -> String {
    frontmatter::parse(text).1.replace("\r\n", "\n").trim().to_string()
}

fn id_of(rel: &Path) -> String {
    let parts: Vec<_> = rel.components().map(|c| c.as_os_str().to_string_lossy()).collect();
    parts.join("/")
}

fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

/// `.md` files under `dir`, skipping hidden folders (`.git`, `.memory`) and build output.
fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if entry.file_type()?.is_dir() {
            if !is_skipped(&name) {
                markdown_files(&path, out)?;
            }
        } else if is_markdown(&path) {
            out.push(path);
        }
    }
    Ok(())
}

/// Folders whose notes are never read. Windows opens `target` for `target.`.
fn is_skipped(folder: &str) -> bool {
    folder.starts_with('.') || SKIP_DIRS.contains(&folder.trim_end_matches('.'))
}

fn free_name(path: &Path) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    (2..)
        .map(|n| path.with_file_name(format!("{stem}-{n}{ext}")))
        .find(|p| !p.exists())
        .expect("some numbered name is free")
}

fn render_index(docs: &[Doc]) -> String {
    let mut out = String::from(
        "# Memory index\n\n<!-- Generated by trailnote from the notes in this folder. Edits here are overwritten. -->\n",
    );
    if docs.is_empty() {
        out.push_str("\nNo notes yet.\n");
        return out;
    }
    // Key (is_uncategorized, name) puts categories in order and "Uncategorized" last.
    let mut groups: BTreeMap<(bool, &str), Vec<&Doc>> = BTreeMap::new();
    for doc in docs {
        let key = (doc.category.is_none(), doc.category.as_deref().unwrap_or("Uncategorized"));
        groups.entry(key).or_default().push(doc);
    }
    for ((_, name), mut list) in groups {
        list.sort_by_key(|doc| doc.status == Status::Archived);
        out.push_str(&format!("\n## {name}\n\n"));
        for doc in list {
            let title = doc.title.replace('[', "\\[").replace(']', "\\]");
            out.push_str(&format!("- [{title}](<{}>)", doc.id));
            let mut meta = Vec::new();
            if doc.status != Status::Active {
                meta.push(format!("status: {}", doc.status));
            }
            if !doc.tags.is_empty() {
                meta.push(format!("tags: {}", doc.tags.join(", ")));
            }
            if !meta.is_empty() {
                out.push_str(&format!(" ({})", meta.join("; ")));
            }
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn setup() -> (TempDir, Workspace) {
        let dir = tempfile::tempdir().unwrap();
        let ws = Workspace::init(&dir.path().join("proj")).unwrap();
        (dir, ws)
    }

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Writes a source file outside the workspace and returns its path.
    fn src(dir: &TempDir, rel: &str, text: &str) -> PathBuf {
        let path = dir.path().join("src").join(rel);
        write(&path, text);
        path
    }

    #[test]
    fn init_creates_memory_index_and_one_agents_section() {
        let (_dir, ws) = setup();
        assert!(ws.memory_dir().join(INDEX_FILE).is_file());
        Workspace::init(ws.root()).unwrap();
        let agents_md = fs::read_to_string(ws.root().join(AGENTS_FILE)).unwrap();
        assert_eq!(agents_md.matches(agents::START).count(), 1);
    }

    #[test]
    fn sync_names_only_the_files_it_changed() {
        let (_dir, ws) = setup();
        assert!(ws.sync().unwrap().is_empty(), "init wrote both already");
        ws.create("notes/a", "# A\n").unwrap();
        fs::write(ws.root().join(AGENTS_FILE), "# Mine\n").unwrap();
        // The note was indexed as it was created; the AGENTS.md section was taken out.
        assert_eq!(ws.sync().unwrap(), [AGENTS_FILE]);
        fs::remove_file(ws.memory_dir().join(INDEX_FILE)).unwrap();
        assert_eq!(ws.sync().unwrap(), [format!("{MEMORY_DIR}/{INDEX_FILE}")]);
        assert!(ws.sync().unwrap().is_empty());
    }

    #[test]
    fn open_and_discover() {
        let (dir, ws) = setup();
        let found = Workspace::discover(&ws.root().join("src").join("deep")).unwrap();
        assert_eq!(found.root(), ws.root());
        assert!(Workspace::open(dir.path()).is_err());
    }

    #[test]
    fn imports_files_and_folders_keeping_structure() {
        let (dir, ws) = setup();
        let one = src(&dir, "one.md", "# One\nbody one");
        src(&dir, "folder/a.md", "# A\nalpha");
        src(&dir, "folder/sub/b.MD", "beta");
        src(&dir, "folder/.git/c.md", "hidden");
        src(&dir, "folder/node_modules/d.md", "deps");
        src(&dir, "folder/note.txt", "not markdown");

        let out = ws.import(&[one, dir.path().join("src/folder")], &ImportOptions::default()).unwrap();
        assert_eq!(out.len(), 3);
        let ids: Vec<_> = ws.docs().unwrap().into_iter().map(|d| d.id).collect();
        assert_eq!(ids, ["a.md", "one.md", "sub/b.MD"]);

        let index = fs::read_to_string(ws.memory_dir().join(INDEX_FILE)).unwrap();
        assert!(index.contains("- [One](<one.md>)"));
        assert!(index.contains("- [b](<sub/b.MD>)"));
    }

    #[test]
    fn same_content_is_a_duplicate_even_with_other_frontmatter() {
        let (dir, ws) = setup();
        let a = src(&dir, "a.md", "same text\n");
        let b = src(&dir, "b.md", "---\ncategory: x\n---\nsame text\r\n");
        let out = ws.import(&[a, b.clone()], &ImportOptions::default()).unwrap();
        assert_eq!(out[1], ImportOutcome::Duplicate { source: b, existing: "a.md".into() });
        assert_eq!(ws.docs().unwrap().len(), 1);
    }

    #[test]
    fn same_name_with_other_content_never_overwrites() {
        let (dir, ws) = setup();
        ws.import(&[src(&dir, "x/note.md", "old")], &ImportOptions::default()).unwrap();
        let newer = src(&dir, "y/note.md", "new");

        let out = ws.import(std::slice::from_ref(&newer), &ImportOptions::default()).unwrap();
        assert!(matches!(&out[0], ImportOutcome::Conflict { existing, .. } if existing == "note.md"));
        assert_eq!(ws.read("note").unwrap(), "old");

        let keep_both = ImportOptions { keep_both: true, ..Default::default() };
        let out = ws.import(&[newer], &keep_both).unwrap();
        assert!(matches!(&out[0], ImportOutcome::Imported { id, .. } if id == "note-2.md"));
        assert_eq!(ws.read("note").unwrap(), "old");
        assert_eq!(ws.read("note-2").unwrap(), "new");
    }

    #[test]
    fn import_sets_category_and_tags_and_keeps_other_frontmatter() {
        let (dir, ws) = setup();
        let file = src(&dir, "n.md", "---\nauthor: me\ntags: [old]\n---\n# N\ntext");
        let opts = ImportOptions {
            category: Some("decisions".into()),
            tags: vec!["db".into()],
            keep_both: false,
        };
        ws.import(&[file], &opts).unwrap();
        assert_eq!(
            ws.read("n.md").unwrap(),
            "---\nauthor: me\ncategory: decisions\ntags: [old, db]\n---\n# N\ntext"
        );
        assert_eq!(ws.docs().unwrap()[0].category.as_deref(), Some("decisions"));
    }

    #[test]
    fn import_without_options_copies_bytes_unchanged() {
        let (dir, ws) = setup();
        let text = "---\nweird:   spacing\n---\r\n# T\r\nbody\r\n";
        ws.import(&[src(&dir, "t.md", text)], &ImportOptions::default()).unwrap();
        assert_eq!(ws.read("t").unwrap(), text);
    }

    #[test]
    fn a_bad_source_stops_the_import_before_writing() {
        let (dir, ws) = setup();
        let good = src(&dir, "good.md", "g");
        let bad = src(&dir, "bad.txt", "b");
        assert!(ws.import(&[good, bad], &ImportOptions::default()).is_err());
        assert!(ws.import(&[dir.path().join("missing.md")], &ImportOptions::default()).is_err());
        let list = src(&dir, "list.md", "---\ncategory:\n  - a\n---\ntext");
        let category = ImportOptions { category: Some("api".into()), ..Default::default() };
        assert!(ws.import(&[dir.path().join("src/good.md"), list], &category).is_err());
        assert!(ws.docs().unwrap().is_empty());
    }

    #[test]
    fn classify_changes_only_frontmatter() {
        let (dir, ws) = setup();
        ws.import(&[src(&dir, "n.md", "# N\nbody\n")], &ImportOptions::default()).unwrap();

        let change = MetaChange {
            category: Some("api".into()),
            add_tags: vec!["auth".into(), "auth".into()],
            ..Default::default()
        };
        let doc = ws.classify("n", &change).unwrap();
        assert_eq!(doc.tags, ["auth"]);
        assert_eq!(ws.read("n").unwrap(), "---\ncategory: api\ntags: [auth]\n---\n# N\nbody\n");
        let index = fs::read_to_string(ws.memory_dir().join(INDEX_FILE)).unwrap();
        assert!(index.contains("## api\n\n- [N](<n.md>) (tags: auth)"));

        let undo = MetaChange { clear_category: true, remove_tags: vec!["auth".into()], ..Default::default() };
        assert_eq!(ws.classify("n", &undo).unwrap().category, None);
        assert_eq!(ws.read("n").unwrap(), "# N\nbody\n");

        let bad = MetaChange { category: Some("a: b".into()), ..Default::default() };
        assert!(ws.classify("n", &bad).is_err());
        assert!(ws.classify("missing", &change).is_err());
    }

    #[test]
    fn a_status_is_kept_listed_and_put_in_the_index() {
        let (_dir, ws) = setup();
        ws.create("a", "# A\n").unwrap();
        ws.create("b", "# B\n").unwrap();
        let index = || fs::read_to_string(ws.memory_dir().join(INDEX_FILE)).unwrap();
        let change = MetaChange {
            status: Some(Status::Outdated),
            last_verified: Some("2026-12-21".into()),
            ..Default::default()
        };
        let doc = ws.classify("a", &change).unwrap();
        assert_eq!((doc.status, doc.last_verified.as_deref()), (Status::Outdated, Some("2026-12-21")));
        assert!(index().contains("- [A](<a.md>) (status: outdated)\n- [B](<b.md>)\n"), "{}", index());

        // Another category or tag leaves them as they are.
        let tag = MetaChange { category: Some("api".into()), add_tags: vec!["t".into()], ..Default::default() };
        let doc = ws.classify("a", &tag).unwrap();
        assert_eq!((doc.status, doc.last_verified.as_deref()), (Status::Outdated, Some("2026-12-21")));
        assert!(index().contains("- [A](<a.md>) (status: outdated; tags: t)\n"), "{}", index());

        let bad = MetaChange { last_verified: Some("yesterday".into()), ..Default::default() };
        assert!(ws.classify("a", &bad).is_err());
        let undo = MetaChange { status: Some(Status::Active), last_verified: Some("".into()), ..Default::default() };
        ws.classify("a", &undo).unwrap();
        assert_eq!(ws.read("a").unwrap(), "---\ncategory: api\ntags: [t]\n---\n# A\n");
    }

    #[test]
    fn archived_notes_come_last_in_their_category() {
        let (_dir, ws) = setup();
        ws.create("a", "---\ncategory: x\nstatus: archived\n---\n# A\n").unwrap();
        ws.create("b", "---\ncategory: x\nstatus: draft\n---\n# B\n").unwrap();
        ws.create("c", "---\ncategory: x\nstatus: active\n---\n# C\n").unwrap();
        ws.create("d", "---\ncategory: y\n---\n# D\n").unwrap();
        let index = fs::read_to_string(ws.memory_dir().join(INDEX_FILE)).unwrap();
        assert!(
            index.ends_with(
                "## x\n\n- [B](<b.md>) (status: draft)\n- [C](<c.md>)\n- [A](<a.md>) (status: archived)\n\n## y\n\n- [D](<d.md>)\n"
            ),
            "{index}"
        );
    }

    #[test]
    fn create_refuses_an_existing_name() {
        let (_dir, ws) = setup();
        let doc = ws.create("ideas/first", "# First idea\n").unwrap();
        assert_eq!((doc.id.as_str(), doc.title.as_str()), ("ideas/first.md", "First idea"));
        let err = ws.create("ideas/first.md", "other").unwrap_err().to_string();
        assert!(err.contains("already exists"), "{err}");
        assert_eq!(ws.read("ideas/first").unwrap(), "# First idea\n");
        assert!(ws.create("../escape", "x").is_err());
    }

    #[test]
    fn create_refuses_folders_that_are_not_listed() {
        let (_dir, ws) = setup();
        for id in ["target/deploy", "node_modules/x", ".draft/idea", "notes/target/x", "target./x"] {
            let err = ws.create(id, "# Lost\n").unwrap_err().to_string();
            assert!(err.contains("folder"), "{id}: {err}");
        }
        assert_eq!(fs::read_dir(ws.memory_dir()).unwrap().count(), 1, "only the index");
        // Only folders are skipped, not notes with such a name.
        for id in ["target", ".draft", "targets/x"] {
            ws.create(id, "# Kept\n").unwrap();
        }
        assert_eq!(ws.docs().unwrap().len(), 3);
    }

    #[test]
    fn a_title_is_not_taken_from_code_or_comments() {
        for (text, title) in [
            ("```sh\n# install deps\n```\n\n# Real\n", "Real"),
            ("<!--\n# Example\n-->\r\n# Real\r\n", "Real"),
            ("---\ntags: [a]\n---\n---\n# `cargo` <b>\n---\n", "`cargo` <b>"),
            ("\u{feff}# Real\n", "Real"),
            ("```\n# only code\n```\n", "n"),
        ] {
            assert_eq!(doc_from("n.md", text).title, title, "{text:?}");
        }
    }

    #[test]
    fn punctuation_around_a_searched_word_is_ignored() {
        let (_dir, ws) = setup();
        ws.create("a", "# A\nLỗi bộ nhớ đệm, xem .env và #403\n").unwrap();
        for query in ["đệm?", "\"bộ nhớ đệm\"", "“đệm”", "(lỗi), đệm!", ".env", "#403.", "`đệm`:"] {
            let found = ws.search(query).unwrap();
            assert!(found.len() == 1 && found[0].missing.is_empty(), "{query}");
        }
        assert!(ws.search("???").unwrap().is_empty());
        assert!(ws.search("#40").unwrap()[0].missing.is_empty());
        assert!(ws.search("env5?").unwrap().is_empty());
    }

    #[test]
    fn save_refuses_when_the_file_changed_on_disk() {
        let (_dir, ws) = setup();
        ws.create("n", "v1").unwrap();
        ws.save("n", "v1", "v2").unwrap();
        assert_eq!(ws.read("n").unwrap(), "v2");
        assert!(ws.save("n", "v1", "v3").is_err());
        assert_eq!(ws.read("n").unwrap(), "v2");
    }

    #[test]
    fn search_needs_every_word_and_reports_matching_lines() {
        let (dir, ws) = setup();
        ws.import(
            &[
                src(&dir, "a.md", "# Auth\nToken expires after 1h\nother line"),
                src(&dir, "b.md", "token only"),
            ],
            &ImportOptions::default(),
        )
        .unwrap();
        let results = ws.search("TOKEN expires").unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].doc.id, "a.md");
        assert_eq!(results[0].lines, [(2, "Token expires after 1h".to_string(), None)]);
        assert_eq!(ws.search("token").unwrap().len(), 2);
        assert!(ws.search("  ").is_err());
    }

    #[test]
    fn duplicates_lists_copies_already_in_memory() {
        let (_dir, ws) = setup();
        write(&ws.memory_dir().join("a.md"), "dup");
        write(&ws.memory_dir().join("sub/b.md"), "---\ntags: [x]\n---\ndup\n");
        write(&ws.memory_dir().join("c.md"), "unique");
        assert_eq!(ws.duplicates().unwrap(), [["a.md", "sub/b.md"]]);
    }

    #[test]
    fn note_names_cannot_leave_the_memory_folder() {
        let (_dir, ws) = setup();
        for bad in ["../secret", "a/../../b", "C:/x", "", "/abs", "a\\..\\..\\b"] {
            assert!(ws.path_of(bad).is_err(), "{bad:?}");
        }
        let expected = ws.memory_dir().join("notes").join("a.md");
        assert_eq!(ws.path_of(".memory/notes/a").unwrap(), expected);
        assert_eq!(ws.path_of("notes\\a.md").unwrap(), expected);
    }

    #[test]
    fn notes_written_at_the_same_time_are_all_in_the_index() {
        let (_dir, ws) = setup();
        std::thread::scope(|s| {
            for t in 0..8 {
                let ws = &ws;
                s.spawn(move || (0..5).for_each(|n| drop(ws.create(&format!("n{t}-{n}"), "# N\n").unwrap())));
            }
        });
        let index = fs::read_to_string(ws.memory_dir().join(INDEX_FILE)).unwrap();
        assert_eq!(index.matches("\n- [").count(), 40);
    }

    #[test]
    fn a_note_is_never_seen_half_written() {
        let (_dir, ws) = setup();
        let body = format!("# Big\n{}END\n", "line of text\n".repeat(20_000));
        ws.create("big", &body).unwrap();
        std::thread::scope(|s| {
            let writer = s.spawn(|| {
                for i in 0..40 {
                    let (tag, mut change) = (vec!["t".to_string()], MetaChange::default());
                    *(if i % 2 == 0 { &mut change.add_tags } else { &mut change.remove_tags }) = tag;
                    ws.classify("big", &change).unwrap();
                }
            });
            while !writer.is_finished() {
                assert!(ws.read("big").unwrap().ends_with("END\n"));
            }
        });
    }

    #[test]
    fn windows_line_endings_are_kept() {
        let (_dir, ws) = setup();
        // What git leaves on Windows with core.autocrlf.
        for path in [ws.root().join(AGENTS_FILE), ws.memory_dir().join(INDEX_FILE)] {
            let text = fs::read_to_string(&path).unwrap();
            fs::write(&path, text.replace('\n', "\r\n")).unwrap();
        }
        assert!(ws.sync().unwrap().is_empty());

        write(&ws.memory_dir().join("n.md"), "---\r\nauthor: me\r\n---\r\n# N\r\n");
        let change = MetaChange { category: Some("api".into()), ..Default::default() };
        ws.classify("n", &change).unwrap();
        assert_eq!(ws.read("n").unwrap(), "---\r\nauthor: me\r\ncategory: api\r\n---\r\n# N\r\n");
    }

    #[test]
    fn a_category_written_as_a_list_is_not_broken() {
        let (_dir, ws) = setup();
        write(&ws.memory_dir().join("n.md"), "---\nauthor: me\ncategory:\n  - a\n  - b\n---\n# N\n");
        let tag = MetaChange { add_tags: vec!["t".into()], ..Default::default() };
        ws.classify("n", &tag).unwrap();
        let tagged = "---\nauthor: me\ncategory:\n  - a\n  - b\ntags: [t]\n---\n# N\n";
        assert_eq!(ws.read("n").unwrap(), tagged);
        // A second `category` key would be invalid YAML.
        let category = MetaChange { category: Some("api".into()), ..Default::default() };
        assert!(ws.classify("n", &category).is_err());
        assert_eq!(ws.read("n").unwrap(), tagged);
    }

    #[test]
    fn the_index_cannot_be_written_as_a_note() {
        let (_dir, ws) = setup();
        let index = ws.read("INDEX").unwrap();
        assert!(ws.save("INDEX.md", &index, "# Mine\n").is_err());
        assert!(ws.classify("INDEX", &MetaChange { add_tags: vec!["t".into()], ..Default::default() }).is_err());
        fs::remove_file(ws.memory_dir().join(INDEX_FILE)).unwrap();
        assert!(ws.create("INDEX", "# Mine\n").is_err());
    }

    #[test]
    fn a_read_only_note_is_not_replaced() {
        let (_dir, ws) = setup();
        ws.create("n", "v1").unwrap();
        let path = ws.path_of("n").unwrap();
        let writable = fs::metadata(&path).unwrap().permissions();
        let mut read_only = writable.clone();
        read_only.set_readonly(true);
        fs::set_permissions(&path, read_only).unwrap();
        assert!(ws.save("n", "v1", "v2").is_err());
        assert_eq!(ws.read("n").unwrap(), "v1");
        fs::set_permissions(&path, writable).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_file_stays_a_link_and_keeps_its_mode() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, ws) = setup();
        let target = dir.path().join("shared.md");
        fs::write(&target, "v1").unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
        let link = ws.memory_dir().join("n.md");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        ws.save("n", "v1", "v2").unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read_to_string(&target).unwrap(), "v2");
        assert_eq!(fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o600);
    }

    #[test]
    fn search_shows_the_best_lines_first() {
        let (_dir, ws) = setup();
        ws.create("a", "cargo\ncargo\nbuild\nthe cargo build fails\n").unwrap();
        let lines: Vec<_> = ws.search("cargo build").unwrap()[0].lines.iter().map(|(n, ..)| *n).collect();
        assert_eq!(lines, [4, 1, 2, 3]);
    }

    #[test]
    fn search_puts_the_best_note_first() {
        let (_dir, ws) = setup();
        ws.create("a", "hết params\n\nram\n").unwrap();
        ws.create("b", "Máy hết RAM\n").unwrap();
        ws.create("c", "hết params\n").unwrap();
        let ids = |query| ws.search(query).unwrap().into_iter().map(|r| r.doc.id).collect::<Vec<_>>();
        assert_eq!(ids("hết RAM"), ["b.md", "a.md"]);
        assert_eq!(ids("may het ram"), ["b.md"]);
    }

    #[test]
    fn search_puts_notes_to_trust_first_among_equal_matches() {
        let (_dir, ws) = setup();
        for (id, status) in [("a", "archived"), ("b", "deprecated"), ("c", "outdated"), ("d", "draft"), ("e", "active")] {
            ws.create(id, &format!("---\nstatus: {status}\n---\ncache size\n")).unwrap();
        }
        ws.create("f", "cache size\n").unwrap();
        ws.create("g", "---\nstatus: outdated\n---\nthe cache size limit\n").unwrap();
        let ids = |query| ws.search(query).unwrap().into_iter().map(|r| r.doc.id).collect::<Vec<_>>();
        assert_eq!(ids("cache size"), ["e.md", "f.md", "d.md", "c.md", "g.md", "b.md", "a.md"]);
        // A better match still wins over a better status.
        ws.create("h", "cache\nsize\nlimit\n").unwrap();
        assert_eq!(ids("cache size limit"), ["g.md", "h.md"]);
    }

    const ISSUES: &str = "---\ncategory: bugs\n---\n# Known Issues\n\n<!-- Copy this:\n## ISSUE-001: Name\n-->\n\n\
        ## ISSUE-001: Hết bộ nhớ\n\n### Fix\nOne at a time.\n\n```\n## not a heading\n```\n\n\
        ## ISSUE-002: Use `target`\n\n### Fix\nStop the server.\n\n## ISSUE-010: Last\nno newline";

    #[test]
    fn read_section_returns_a_heading_and_all_under_it() {
        let (_dir, ws) = setup();
        ws.create("bugs", ISSUES).unwrap();
        let read = |heading: &str| ws.read_section("bugs", heading).unwrap();
        let first = "## ISSUE-001: Hết bộ nhớ\n\n### Fix\nOne at a time.\n\n```\n## not a heading\n```\n\n";
        for heading in ["ISSUE-001: Hết bộ nhớ", "## ISSUE-001: Hết bộ nhớ", "issue-001", "ISSUE-001:", "bo nho"] {
            assert_eq!(read(heading), first, "{heading}");
        }
        assert_eq!(read("ISSUE-002: Use `target`"), "## ISSUE-002: Use `target`\n\n### Fix\nStop the server.\n\n");
        assert_eq!(read("ISSUE-010"), "## ISSUE-010: Last\nno newline");
        assert_eq!(read("Known Issues"), &ISSUES[ISSUES.find("# Known").unwrap()..]);
    }

    #[test]
    fn read_section_prefers_the_exact_heading() {
        let (_dir, ws) = setup();
        ws.create("a", "# A\n## Fix the build\none\n## Fix\ntwo\n").unwrap();
        assert_eq!(ws.read_section("a", "fix").unwrap(), "## Fix\ntwo\n");
    }

    #[test]
    fn read_section_keeps_crlf_so_the_passage_can_be_edited() {
        let (_dir, ws) = setup();
        write(&ws.memory_dir().join("a.md"), "---\r\ntags: [x]\r\n---\r\n# A\r\n## One\r\nold\r\n## Two\r\nold\r\n");
        let section = ws.read_section("a", "Two").unwrap();
        assert_eq!(section, "## Two\r\nold\r\n");
        ws.edit("a", &section, "## Two\nnew\n").unwrap();
        assert!(ws.read("a").unwrap().ends_with("## One\r\nold\r\n## Two\r\nnew\r\n"));
    }

    #[test]
    fn read_section_lists_the_headings_when_it_cannot_choose() {
        let (_dir, ws) = setup();
        ws.create("bugs", ISSUES).unwrap();
        ws.create("plain", "no headings\n").unwrap();
        let error = |id: &str, heading: &str| ws.read_section(id, heading).unwrap_err().to_string();
        // "Fix" is there twice, so asking for it would fail again.
        assert_eq!(
            error("bugs", "kafka"),
            "no heading of bugs matches \"kafka\". Headings to ask for:\n\
             Known Issues\nISSUE-001: Hết bộ nhớ\nISSUE-002: Use `target`\nISSUE-010: Last"
        );
        assert_eq!(
            error("bugs", "Fix"),
            "2 headings of bugs match \"Fix\". Headings to ask for:\nISSUE-001: Hết bộ nhớ\nISSUE-002: Use `target`"
        );
        assert!(error("plain", "x").contains("plain has no headings"));
        assert!(error("gone", "x").contains("cannot read note"));
    }

    #[test]
    fn read_section_lists_the_ten_closest_headings() {
        let (_dir, ws) = setup();
        let many: String = (1..=15).map(|n| format!("## BUG-{n}: disk\n### Fix\n### Step {n}\n")).collect();
        ws.create("bugs", &format!("# Bugs\n{many}## Port in use\n")).unwrap();
        let error = |heading: &str| ws.read_section("bugs", heading).unwrap_err().to_string();
        let listed = |heading: &str| error(heading).lines().skip(1).map(String::from).collect::<Vec<_>>();

        let none = listed("port is taken");
        assert_eq!((none.len(), none[0].as_str(), none[10].as_str()), (11, "Port in use", "(22 more)"));
        // Steps are only parts of what is listed.
        assert_eq!(none[1..3], ["Bugs", "BUG-1: disk"]);
        assert_eq!(none[3], "BUG-2: disk");
        for (heading, count) in [("Fix", 15), ("disk", 15)] {
            assert!(error(heading).starts_with(&format!("{count} headings of bugs match")), "{heading}");
            let found = listed(heading);
            assert_eq!((found.len(), found[0].as_str(), found[10].as_str()), (11, "BUG-1: disk", "(5 more)"), "{heading}");
        }
    }

    #[test]
    fn read_section_says_so_when_no_heading_can_be_asked_for() {
        let (_dir, ws) = setup();
        ws.create("a", "## Fix\none\n## Fix\ntwo\n").unwrap();
        let error = |heading: &str| ws.read_section("a", heading).unwrap_err().to_string();
        assert_eq!(error("Fix"), "2 headings of a match \"Fix\"; read the whole note");
        assert_eq!(error("x"), "no heading of a matches \"x\"; read the whole note");
    }

    #[test]
    fn read_section_lists_a_shared_parent_once() {
        let (_dir, ws) = setup();
        ws.create("a", "# A\n## Bug\n### Fix\n### Fix\n## Other\n").unwrap();
        let error = ws.read_section("a", "Fix").unwrap_err().to_string();
        assert_eq!(error, "2 headings of a match \"Fix\". Headings to ask for:\nBug");
    }

    #[test]
    fn search_shows_the_part_of_a_long_line_that_matches() {
        let (_dir, ws) = setup();
        let filler = "đệm ".repeat(500);
        ws.create("log", &format!("{filler}needle {filler}\nneedle {filler}\n{filler}needle\n{}\n", "needle".repeat(50))).unwrap();
        let lines: Vec<_> = ws.search("needle").unwrap().remove(0).lines.into_iter().map(|l| l.1).collect();
        assert_eq!(lines.len(), 4);
        for line in &lines {
            assert!(line.contains("needle"), "{line}");
            assert!(line.chars().count() <= 302, "{}", line.chars().count());
        }
        let cut = |line: &str| (line.starts_with('…'), line.ends_with('…'));
        assert_eq!(lines.iter().map(|l| cut(l)).collect::<Vec<_>>(), [(true, true), (false, true), (true, false), (false, false)]);
    }

    #[test]
    fn search_shows_the_part_of_a_long_line_with_the_most_words() {
        let (_dir, ws) = setup();
        let filler = "x ".repeat(400);
        ws.create("log", &format!("port {filler}the port is in use {filler}\n")).unwrap();
        assert!(ws.search("PORT use").unwrap()[0].lines[0].1.contains("the port is in use"));
    }

    #[test]
    fn search_names_a_heading_that_can_be_read() {
        let (_dir, ws) = setup();
        ws.create("bugs", ISSUES).unwrap();
        let under = |query: &str| ws.search(query).unwrap()[0].lines[0].2.clone();
        // "Fix" is there twice, so it would not lead to one section.
        assert_eq!(under("stop server").as_deref(), Some("ISSUE-002: Use `target`"));
        assert_eq!(under("newline").as_deref(), Some("ISSUE-010: Last"));
        // The title of the note is the whole note.
        assert_eq!(under("ISSUE-010"), None);
        assert_eq!(under("bugs"), None);
        for r in ws.search("ISSUE").unwrap().iter().chain(&ws.search("fix").unwrap()) {
            for heading in r.lines.iter().filter_map(|l| l.2.as_deref()) {
                ws.read_section(&r.doc.id, heading).unwrap();
            }
        }
    }

    #[test]
    fn check_covers_the_notes_and_the_index_and_changes_nothing() {
        let (_dir, ws) = setup();
        ws.create("a", "# A\n").unwrap();
        assert!(ws.check().unwrap().is_empty());
        write(&ws.memory_dir().join("a.md"), "# Renamed\n[x](gone.md)\n");
        let found: Vec<_> = ws.check().unwrap().into_iter().map(|p| (p.id, p.line)).collect();
        assert_eq!(found, [("a.md".to_string(), 2), (INDEX_FILE.to_string(), 1)]);
        assert_eq!(ws.check().unwrap().len(), 2);
        ws.write_index().unwrap();
        assert_eq!(ws.check().unwrap().len(), 1);
    }

    #[test]
    fn search_falls_back_to_the_closest_notes() {
        let (_dir, ws) = setup();
        ws.create("near", "cargo build paging file\n").unwrap();
        ws.create("far", "cargo\n").unwrap();
        let results = ws.search("Cargo build out-of-memory paging").unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!((results[0].doc.id.as_str(), &results[0].missing[..]), ("near.md", &["out-of-memory".to_string()][..]));
        // Fewer than half of the words is no match at all.
        assert!(ws.search("cargo one two").unwrap().is_empty());
        assert!(ws.search("nowhere").unwrap().is_empty());
        // A note with every word leaves no room for near misses.
        let results = ws.search("cargo paging").unwrap();
        assert_eq!((results.len(), results[0].missing.len()), (1, 0));
    }

    #[test]
    fn search_does_not_let_scattered_words_hide_a_better_note() {
        let (_dir, ws) = setup();
        ws.create("long", "# Issues\n## ONE\nthe app is slow\n## TWO\nexits early\n## THREE\nresource list\n## FOUR\nbusy day\n").unwrap();
        ws.create("right", "# Driving\n## Errors\nThe app exits: resource in use\n").unwrap();
        let found = |query: &str| {
            let results = ws.search(query).unwrap();
            results.into_iter().map(|r| (r.doc.id, r.missing.len(), r.scattered)).collect::<Vec<_>>()
        };
        let note = |id: &str, missing, scattered| (id.to_string(), missing, scattered);
        assert_eq!(found("app exits resource busy"), [note("right.md", 1, false), note("long.md", 0, true)]);
        // Every word in one section: that is the answer, and near misses stay out.
        assert_eq!(found("app exits resource"), [note("right.md", 0, false), note("long.md", 0, true)]);
        assert_eq!(found("busy day"), [note("long.md", 0, false)]);
    }

    #[test]
    fn words_of_the_title_and_of_headings_above_count_for_a_section() {
        let (_dir, ws) = setup();
        ws.create("api/login", "# Session\n## BUG-1: Cookies\n### Fix\nrenew them\n## BUG-2: Disk\n### Fix\nclean up\n").unwrap();
        for query in ["login renew", "session cookies fix", "cookies renew"] {
            assert!(!ws.search(query).unwrap()[0].scattered, "{query}");
        }
        assert!(ws.search("cookies clean").unwrap()[0].scattered);
    }

    #[test]
    fn a_search_for_two_words_does_not_list_every_note_with_one() {
        let (_dir, ws) = setup();
        ws.create("z", "# Bugs\n## ONE\napp exits\n## TWO\nport taken\n").unwrap();
        for i in 0..12 {
            ws.create(&format!("a{i}"), "# Other\nport 80\n").unwrap();
        }
        let found = ws.search("app port").unwrap();
        assert_eq!((found.len(), found[0].doc.id.as_str(), found[0].scattered), (1, "z.md", true));
        // Among equals, the one that has every word comes first.
        ws.create("b", "# Other\nport taken\n").unwrap();
        let ids: Vec<_> = ws.search("exits port taken").unwrap().into_iter().map(|r| r.doc.id).collect();
        assert_eq!(ids, ["z.md", "b.md"]);
    }

    #[test]
    fn near_misses_do_not_crowd_out_the_note_with_every_word() {
        let (_dir, ws) = setup();
        ws.create("full", "# Bugs\n## ONE\napp exits\n## TWO\nport taken\n").unwrap();
        for i in 0..12 {
            ws.create(&format!("near{i}"), "# Other\napp exits port\n").unwrap();
        }
        let found = ws.search("app exits port taken").unwrap();
        assert_eq!(found.len(), 4);
        assert_eq!((found[3].doc.id.as_str(), found[3].scattered), ("full.md", true));
    }

    #[test]
    fn an_entry_with_its_subsections_is_one_place() {
        let (_dir, ws) = setup();
        let scattered = |text: &str, query: &str| {
            fs::write(ws.memory_dir().join("n.md"), text).unwrap();
            ws.search(query).unwrap()[0].scattered
        };
        assert!(!scattered("# Bugs\n## BUG-1\nport taken\n### On Windows\napp exits\n", "app port"));
        let fix = "### Fix\nrestart app\n## BUG-2\n### Fix\nwait\n";
        assert!(!scattered(&format!("# Bugs\n## BUG-1\nport taken\n{fix}"), "port restart"));
        assert!(!scattered(&format!("# Bugs\n## BUG-1\nport taken\n### Why\nold one\n{fix}"), "port restart"));
        assert!(scattered(&format!("# Bugs\n## BUG-1\nport taken\n{fix}"), "port wait"));
        assert!(!scattered("# Bugs\n## BUG-1\n### Problem\nport taken\n### Fix\nrestart app\n", "port restart"));
        // Two entries with the same name are still two, and so are entries one level down.
        assert!(scattered("# Log\n## Notes\nport taken\n## BUG-1\nx\n## Notes\napp exits\n", "app port"));
        assert!(scattered("# Log\n## All\n### A\n#### Fix\nport taken\n### B\n#### Fix\napp exits\n", "app port"));
    }

    #[test]
    fn lines_of_the_best_section_come_first() {
        let (_dir, ws) = setup();
        ws.create("n", "# N\n## A\napp exits\napp exits\n## B\napp\nexits\nresource\nbusy\n").unwrap();
        let found = ws.search("app exits resource busy").unwrap();
        assert_eq!(found[0].lines.iter().map(|l| l.0).collect::<Vec<_>>(), [6, 7, 8, 9, 3, 4]);
    }

    #[test]
    fn edit_replaces_one_passage() {
        let (_dir, ws) = setup();
        ws.create("n", "# N\n- one\n- two\n- two\n").unwrap();
        assert_eq!(ws.edit("n", "# N\n- one", "# New\n- 1").unwrap().title, "New");
        assert_eq!(ws.read("n").unwrap(), "# New\n- 1\n- two\n- two\n");
        let index = fs::read_to_string(ws.memory_dir().join(INDEX_FILE)).unwrap();
        assert!(index.contains("- [New](<n.md>)"));

        for (old, why) in [("- one", "does not contain"), ("- two", "2 times"), ("", "empty")] {
            let err = ws.edit("n", old, "x").unwrap_err().to_string();
            assert!(err.contains(why), "{err}");
        }
        assert!(ws.edit("missing", "a", "b").is_err());
        assert!(ws.edit("INDEX", "# Memory index", "# Mine").is_err());
        assert_eq!(ws.read("n").unwrap(), "# New\n- 1\n- two\n- two\n");

        write(&ws.memory_dir().join("w.md"), "# W\r\na\r\nb\r\n");
        ws.edit("w", "a\nb", "a\nc\nd").unwrap();
        assert_eq!(ws.read("w").unwrap(), "# W\r\na\r\nc\r\nd\r\n");
    }

    #[test]
    fn edits_made_at_the_same_time_are_all_kept() {
        let (_dir, ws) = setup();
        let line = |n: usize, state: &str| format!("- task {n}: {state}\n");
        ws.create("STATUS", &(0..24).map(|n| line(n, "open")).collect::<String>()).unwrap();
        std::thread::scope(|s| {
            for t in 0..8 {
                let (ws, line) = (&ws, &line);
                s.spawn(move || {
                    for n in t * 3..t * 3 + 3 {
                        ws.edit("STATUS", &line(n, "open"), &line(n, "done")).unwrap();
                    }
                });
            }
        });
        assert_eq!(ws.read("STATUS").unwrap(), (0..24).map(|n| line(n, "done")).collect::<String>());
    }
}
