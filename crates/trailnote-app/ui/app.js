// Show unexpected script errors in the status bar instead of failing silently.
window.addEventListener('error', (e) => showFatal(e.message));
window.addEventListener('unhandledrejection', (e) => showFatal(String(e.reason)));
function showFatal(text) {
  const status = document.getElementById('status');
  status.textContent = text;
  status.dataset.kind = 'error';
}

const { invoke } = window.__TAURI__.core;
const dialog = window.__TAURI__.dialog;

const UNCATEGORIZED = { kind: 'none' };
const TEMPLATE = '@template';
const THESIS_TEMPLATE = '@thesis';

const state = {
  projects: [],
  project: null,
  notes: [],
  filter: null, // null = all, { kind: 'category' | 'tag', value } or UNCATEGORIZED
  query: '',
  results: null, // search results while a query is active
  note: null, // { id, original, doc } for the note open in the editor
};

const $ = (id) => document.getElementById(id);

function h(tag, props = {}, ...children) {
  const el = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (key.startsWith('on')) el.addEventListener(key.slice(2), value);
    else if (key === 'class') el.className = value;
    else if (key === 'value') el.value = value;
    else if (value === true) el.setAttribute(key, '');
    else if (value !== false && value != null) el.setAttribute(key, value);
  }
  for (const child of children.flat(Infinity)) {
    if (child != null && child !== false) el.append(child);
  }
  return el;
}

let statusTimer;
function say(text, kind = 'info') {
  const status = $('status');
  status.textContent = text;
  status.dataset.kind = kind;
  clearTimeout(statusTimer);
  if (kind !== 'error') statusTimer = setTimeout(() => { status.textContent = ''; }, 5000);
}
$('status').addEventListener('click', () => { $('status').textContent = ''; });

async function call(cmd, args = {}) {
  try {
    return await invoke(cmd, args);
  } catch (err) {
    say(String(err), 'error');
    throw err;
  }
}

function asList(picked) {
  if (picked == null) return [];
  return Array.isArray(picked) ? picked : [picked];
}

function splitTags(text) {
  return [...new Set(text.split(',').map((t) => t.trim()).filter(Boolean))];
}

// ---------- unsaved changes ----------

// A textarea turns every line ending into \n, so notes saved with \r\n need both ways.
const toEditor = (text) => text.replace(/\r\n?/g, '\n');
const fromEditor = (text, original) => (original.includes('\r\n') ? text.replace(/\n/g, '\r\n') : text);

function isDirty() {
  const editor = $('editor');
  return Boolean(state.note && editor && editor.value !== toEditor(state.note.original));
}

async function confirmLeave() {
  if (!isDirty()) return true;
  return dialog.ask(T.leaveQuestion, {
    title: 'Trailnote',
    kind: 'warning',
    okLabel: T.discard,
    cancelLabel: T.stay,
  });
}

// ---------- late answers ----------

// The window stays usable while the app reads and writes files. Every move to another view takes
// a number, so an answer that comes back late can tell that something else was opened since.
let moves = 0;
function newMove() {
  const mine = ++moves;
  return () => mine === moves;
}

// Empties the pane at once: text typed into a note that is no longer open could not be saved.
function leaveNote() {
  state.note = null;
  if (state.project) renderNotes();
  $('pane').replaceChildren();
  return newMove();
}

// ---------- projects ----------

async function loadProjects(select) {
  state.projects = await call('projects');
  renderProjects();
  const remembered = localStorage.getItem('project');
  const usable = (name) => state.projects.some((p) => p.name === name && p.exists);
  const pick = [select, state.project, remembered].find(usable)
    ?? state.projects.find((p) => p.exists)?.name;
  if (pick) await openProject(pick, true);
  else showNoProject();
}

function renderProjects() {
  const list = $('projects');
  list.replaceChildren(...state.projects.map((p) => h('li', {},
    h('button', {
      'aria-current': String(p.name === state.project),
      disabled: !p.exists,
      title: p.exists ? p.path : T.folderGone(p.path),
      onclick: () => openProject(p.name),
    }, h('span', {}, p.name), !p.exists && h('span', { class: 'count' }, T.folderMissing)),
  )));
  $('open-template').setAttribute('aria-current', String(state.project === TEMPLATE));
  $('open-thesis').setAttribute('aria-current', String(state.project === THESIS_TEMPLATE));
}

async function openProject(name, force = false) {
  if (!force && name === state.project) return;
  if (!(await confirmLeave())) return;
  const isTemplate = name === TEMPLATE || name === THESIS_TEMPLATE;
  const isLast = leaveNote();
  state.project = name;
  state.filter = null;
  state.query = '';
  state.results = null;
  if (!isTemplate) localStorage.setItem('project', name);
  $('search').value = '';
  for (const id of ['search', 'new-note', 'import-files', 'import-folder', 'find-dupes', 'check']) $(id).disabled = false;
  const path = isTemplate ? await call('template_path', { template: name }) : state.projects.find((p) => p.name === name)?.path;
  if (state.project !== name) return;
  $('project-path').textContent = path ?? '';
  $('sync').hidden = isTemplate;
  $('add-notes').hidden = isTemplate;
  $('connect-claude').hidden = isTemplate;
  $('forget').hidden = isTemplate;
  $('project-info').hidden = false;
  renderProjects();
  await loadNotes();
  if (state.project !== name) return;
  if (isLast()) showHome();
  await call('watch', { project: name });
}

// Fired by the app when files in the open project's .memory/ change on disk.
async function onMemoryChanged() {
  if (!state.project) return;
  await loadNotes();
  const { note } = state;
  if (!note || isDirty() || !$('editor')) return;
  const { id } = note;
  const untouched = () => state.note === note && !isDirty();
  try {
    const text = await invoke('read_note', { project: state.project, id });
    if (!untouched() || text === note.original) return;
    showDiskVersion(text);
    say(T.changedElsewhere(id));
  } catch {
    if (!untouched()) return;
    say(T.goneElsewhere(id), 'error');
    showHome();
  }
}

function showNoProject() {
  state.project = null;
  $('filters').hidden = true;
  $('project-info').hidden = true;
  $('notes').replaceChildren();
  for (const id of ['search', 'new-note', 'import-files', 'import-folder', 'find-dupes', 'check']) $(id).disabled = true;
  $('pane').replaceChildren(h('div', { class: 'view' },
    h('h1', {}, T.noProjectTitle),
    h('p', {}, T.noProjectText),
    h('button', { class: 'primary', onclick: addProject }, T.chooseProject),
  ));
}

async function addProject() {
  const folder = await dialog.open({ directory: true, title: T.chooseProjectTitle });
  if (!folder) return;
  if (await call('is_new_project', { path: folder })) {
    await showKindForm(folder, true);
    return;
  }
  const { name, copied } = await call('add_project', { path: folder, kind: null });
  await loadProjects(name);
  say(T.projectAdded(name, copied), 'ok');
}

// Asks what a project is for, then adds it with the notes for that, or adds the
// missing ones to the open project.
async function showKindForm(path, isNew) {
  if (!(await confirmLeave())) return;
  leaveNote();
  const kind = (value, text) => h('label', { class: 'check' },
    h('input', { type: 'radio', name: 'kind', value, required: true }), text);
  $('pane').replaceChildren(h('form', {
    class: 'view',
    onsubmit: async (e) => {
      e.preventDefault();
      const chosen = new FormData(e.target).get('kind');
      const { name, copied } = await call('add_project', { path, kind: chosen });
      await loadProjects(name);
      say(isNew ? T.projectAdded(name, copied) : T.notesAdded(copied), 'ok');
    },
  },
    h('h1', {}, isNew ? T.addProjectTitle : T.addNotesTitle),
    h('p', {}, isNew ? path : T.addNotesText),
    h('fieldset', { class: 'kinds' },
      h('legend', {}, T.kindQuestion),
      kind('code', T.kindCode),
      kind('thesis', T.kindThesis),
      kind('both', T.kindBoth),
    ),
    h('div', { class: 'row' },
      h('button', { class: 'primary', type: 'submit' }, isNew ? T.addProjectButton : T.addNotesButton),
      h('button', { type: 'button', onclick: () => (state.project ? showHome() : showNoProject()) }, T.cancel),
    ),
  ));
  $('pane').querySelector('input').focus();
}

async function forgetProject() {
  const name = state.project;
  const ok = await dialog.ask(
    T.forgetQuestion(name),
    { title: 'Trailnote', kind: 'warning', okLabel: T.forget, cancelLabel: T.cancel },
  );
  if (!ok || !(await confirmLeave())) return;
  // Text typed into a note of a removed project could not be saved.
  document.body.inert = true;
  try {
    await call('forget_project', { name });
    state.project = null;
    leaveNote();
    localStorage.removeItem('project');
    await loadProjects();
  } finally {
    document.body.inert = false;
  }
}

// ---------- notes list ----------

async function loadNotes() {
  const { project } = state;
  const notes = await call('notes', { project });
  if (state.project !== project) return;
  state.notes = notes;
  await findMatches();
  renderFilters();
  renderNotes();
}

async function findMatches() {
  const { project, query } = state;
  const results = query ? await call('search', { project, query }) : null;
  if (state.project === project && state.query === query) state.results = results;
}

function matchesFilter(doc) {
  const f = state.filter;
  if (!f) return true;
  if (f.kind === 'none') return !doc.category;
  if (f.kind === 'category') return doc.category === f.value;
  return doc.tags.includes(f.value);
}

function sameFilter(a, b) {
  return (a?.kind ?? null) === (b?.kind ?? null) && a?.value === b?.value;
}

function renderFilters() {
  const categories = new Map();
  const tags = new Map();
  let uncategorized = 0;
  for (const doc of state.notes) {
    if (doc.category) categories.set(doc.category, (categories.get(doc.category) ?? 0) + 1);
    else uncategorized += 1;
    for (const tag of doc.tags) tags.set(tag, (tags.get(tag) ?? 0) + 1);
  }
  const item = (label, count, filter) => h('li', {},
    h('button', {
      'aria-current': String(sameFilter(state.filter, filter)),
      onclick: () => { state.filter = filter; renderFilters(); renderNotes(); },
    }, h('span', {}, label), h('span', { class: 'count' }, String(count))),
  );
  const byName = (a, b) => a[0].localeCompare(b[0], lang);
  $('categories').replaceChildren(
    item(T.all, state.notes.length, null),
    ...[...categories].sort(byName).map(([name, n]) => item(name, n, { kind: 'category', value: name })),
    ...(uncategorized && categories.size ? [item(T.uncategorized, uncategorized, UNCATEGORIZED)] : []),
  );
  $('tags').replaceChildren(...[...tags].sort(byName).map(([name, n]) => item(name, n, { kind: 'tag', value: name })));
  $('tags-heading').hidden = tags.size === 0;
  $('filters').hidden = false;
}

function renderNotes() {
  const source = state.results
    ? state.results.map((r) => ({ ...r.doc, lines: r.lines }))
    : state.notes;
  const shown = source.filter(matchesFilter);
  const list = $('notes');
  if (shown.length === 0) {
    const text = state.query
      ? T.noMatch(state.query)
      : state.notes.length
        ? T.noneHere
        : T.noNotes;
    list.replaceChildren(h('li', { class: 'empty' }, text));
    return;
  }
  list.replaceChildren(...shown.map((doc) => h('li', {},
    h('button', { 'aria-current': String(doc.id === state.note?.id), onclick: () => openNote(doc.id) },
      h('span', { class: 't' }, doc.title),
      h('span', { class: 'id' }, doc.id),
      doc.status !== 'active' && h('span', { class: 'state' }, T.statuses[doc.status]),
      doc.lines?.length ? h('span', { class: 'hit' }, `${doc.lines[0][0]}: ${doc.lines[0][1]}`) : null,
    ),
  )));
}

let searchTimer;
$('search').addEventListener('input', (e) => {
  clearTimeout(searchTimer);
  searchTimer = setTimeout(async () => {
    state.query = e.target.value.trim();
    await findMatches();
    renderNotes();
  }, 200);
});

// ---------- editor ----------

async function openNote(id) {
  const isLast = newMove();
  if (state.note?.id === id && $('editor')) return;
  if (!(await confirmLeave())) return;
  const draft = $('editor')?.value;
  const text = await call('read_note', { project: state.project, id });
  if (!isLast()) return;
  if ($('editor')?.value !== draft && !(await confirmLeave())) return;
  const doc = state.notes.find((d) => d.id === id) ?? { id, title: id, category: null, tags: [], status: 'active', last_verified: null };
  state.note = { id, original: text, doc };
  renderNotes();
  renderEditor();
}

function renderEditor() {
  const { doc, original } = state.note;
  const category = h('input', { type: 'text', id: 'meta-category', value: doc.category ?? '' });
  const tags = h('input', { type: 'text', id: 'meta-tags', value: doc.tags.join(', '), placeholder: T.commaSeparated });
  const status = h('select', { id: 'meta-status' },
    Object.entries(T.statuses).map(([value, label]) => h('option', { value }, label)));
  status.value = doc.status;
  const verified = h('input', { type: 'date', id: 'meta-verified', value: doc.last_verified ?? '' });
  const editor = h('textarea', { id: 'editor', spellcheck: 'false', 'aria-label': T.noteText });
  editor.value = original;
  const saveState = h('span', { class: 'save-state', id: 'save-state' });
  const saveButton = h('button', { class: 'primary', id: 'save', disabled: true, onclick: saveNote }, T.save);
  editor.addEventListener('input', () => {
    const dirty = isDirty();
    saveButton.disabled = !dirty;
    saveState.className = 'save-state';
    saveState.textContent = dirty ? T.unsaved : '';
  });

  $('pane').replaceChildren(
    h('header', { class: 'note-head' },
      h('h1', { class: 'note-title' }, doc.title),
      h('p', { class: 'note-id' }, `.memory/${doc.id}`),
    ),
    h('form', { class: 'meta', onsubmit: (e) => { e.preventDefault(); applyMeta(); } },
      h('label', {}, T.category, category),
      h('label', { class: 'grow' }, T.tags, tags),
      h('label', {}, T.status, status),
      h('label', {}, T.lastVerified, verified),
      h('button', { type: 'submit' }, T.applyMeta),
    ),
    editor,
    h('div', { class: 'editor-bar' }, saveState, saveButton),
  );
}

async function saveNote() {
  const { note } = state;
  // A second save before the first ends would take the first one for someone else's change.
  if (!isDirty() || note.saving) return;
  note.saving = true;
  const content = fromEditor($('editor').value, note.original);
  try {
    const doc = await invoke('save_note', {
      project: state.project, id: note.id, expected: note.original, content,
    });
    if (state.note === note) {
      state.note = { id: doc.id, original: content, doc };
      // Update in place: re-rendering the textarea would move the caret.
      document.querySelector('.note-title').textContent = doc.title;
      updateMeta(readMeta(), note.doc);
      $('save').disabled = !isDirty();
      $('save-state').className = 'save-state';
      $('save-state').textContent = isDirty() ? T.unsaved : '';
    }
    await loadNotes();
    say(T.saved, 'ok');
  } catch (err) {
    note.saving = false;
    say(String(err), 'error');
    if (state.note !== note) return;
    const saveState = $('save-state');
    saveState.className = 'save-state error';
    if (String(err).includes('changed outside')) {
      saveState.replaceChildren(
        T.fileChanged,
        h('button', { class: 'quiet', onclick: reloadNote }, T.openDiskVersion),
      );
    } else {
      saveState.textContent = T.saveFailed;
    }
  }
}

async function reloadNote() {
  const { note } = state;
  const { id } = note;
  const draft = $('editor').value;
  const text = await call('read_note', { project: state.project, id });
  await loadNotes();
  if (state.note !== note || $('editor').value !== draft) return;
  showDiskVersion(text);
}

function showDiskVersion(text) {
  const { id, doc } = state.note;
  const picked = readMeta();
  state.note = { id, original: text, doc: state.notes.find((d) => d.id === id) ?? doc };
  renderEditor();
  updateMeta(picked, doc);
}

// ---------- the note's details ----------

const tagText = (text) => splitTags(text).join(', ');

const metaOf = (doc) => ({
  'meta-category': doc.category ?? '',
  'meta-tags': tagText(doc.tags.join(',')),
  'meta-status': doc.status,
  'meta-verified': doc.last_verified ?? '',
});

const readMeta = () => ({
  'meta-category': $('meta-category').value.trim(),
  'meta-tags': tagText($('meta-tags').value),
  'meta-status': $('meta-status').value,
  'meta-verified': $('meta-verified').value,
});

// The note was `before` and is now `state.note.doc`: shows that, but keeps what was picked in
// the form and not applied yet. A stale field would be sent as a change the user never made.
function updateMeta(picked, before) {
  const old = metaOf(before);
  const now = metaOf(state.note.doc);
  const next = {};
  for (const id of Object.keys(now)) next[id] = picked[id] === old[id] ? now[id] : picked[id];
  if (next['meta-tags'] !== now['meta-tags']) {
    const mine = splitTags(picked['meta-tags']);
    const theirs = state.note.doc.tags.filter((t) => mine.includes(t) || !before.tags.includes(t));
    next['meta-tags'] = tagText([...theirs, ...mine.filter((t) => !before.tags.includes(t))].join(','));
  }
  const shown = readMeta();
  for (const id of Object.keys(next)) if (next[id] !== shown[id]) $(id).value = next[id];
}

async function applyMeta() {
  if (isDirty()) {
    say(T.saveFirst, 'error');
    return;
  }
  const { note } = state;
  const { doc } = note;
  const category = $('meta-category').value.trim();
  const tags = splitTags($('meta-tags').value);
  const status = $('meta-status').value;
  const verified = $('meta-verified').value;
  const change = {
    category: category && category !== doc.category ? category : null,
    clear_category: !category && Boolean(doc.category),
    add_tags: tags.filter((t) => !doc.tags.includes(t)),
    remove_tags: doc.tags.filter((t) => !tags.includes(t)),
    status: status !== doc.status ? status : null,
    last_verified: verified !== (doc.last_verified ?? '') ? verified : null,
  };
  const labels = change.category || change.clear_category || change.add_tags.length || change.remove_tags.length;
  if (!labels && change.status === null && change.last_verified === null) return;
  note.doc = await call('classify', { project: state.project, id: doc.id, change });
  if (state.note === note && !isDirty()) await reloadNote();
  say(T.metaApplied, 'ok');
}

document.addEventListener('keydown', (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
    e.preventDefault();
    if ($('editor')) saveNote();
  }
});

// ---------- other views in the right pane ----------

function showHome() {
  state.note = null;
  renderNotes();
  const empty = state.notes.length === 0;
  const thesis = state.project === THESIS_TEMPLATE;
  if (thesis || state.project === TEMPLATE) {
    $('pane').replaceChildren(h('div', { class: 'view' },
      h('h1', {}, thesis ? T.thesisTemplate : T.template),
      h('p', {}, thesis ? T.thesisTemplateText : T.templateText),
      !thesis && h('p', {}, T.rulesText),
      h('div', { class: 'row' },
        h('button', { onclick: showNewNote }, T.newNote),
        h('button', { onclick: () => pickImport(false) }, T.importFiles),
        !thesis && h('button', { onclick: () => connectClaude('connect_claude_rules') }, T.connectRules),
      ),
    ));
    return;
  }
  $('pane').replaceChildren(h('div', { class: 'view' },
    h('h1', {}, empty ? T.emptyTitle : T.homeTitle),
    h('p', {}, empty
      ? T.emptyText
      : T.homeText(state.notes.length)),
    empty && h('div', { class: 'row' },
      h('button', { class: 'primary', onclick: () => pickImport(false) }, T.importFiles),
      h('button', { onclick: () => pickImport(true) }, T.importFolder),
      h('button', { onclick: showNewNote }, T.newNote),
    ),
  ));
}

async function showNewNote() {
  if (!(await confirmLeave())) return;
  leaveNote();
  const name = h('input', { type: 'text', id: 'new-name', placeholder: T.newNoteExample, required: true });
  $('pane').replaceChildren(h('form', {
    class: 'view',
    onsubmit: async (e) => {
      e.preventDefault();
      const id = name.value.trim();
      const isLast = newMove();
      const title = id.split(/[\\/]/).pop().replace(/\.md$/i, '');
      const doc = await call('create_note', { project: state.project, id, content: `# ${title}\n\n` });
      await loadNotes();
      if (isLast()) {
        await openNote(doc.id);
        $('editor')?.focus();
      }
      say(T.noteCreated(doc.id), 'ok');
    },
  },
    h('h1', {}, T.newNote),
    h('p', {}, T.newNoteText),
    h('label', { class: 'field' }, T.fileName, name),
    h('button', { class: 'primary', type: 'submit' }, T.createNote),
  ));
  name.focus();
}

async function pickImport(folder) {
  const picked = asList(await dialog.open(folder
    ? { directory: true, title: T.pickFolderTitle }
    : { multiple: true, title: T.pickFilesTitle, filters: [{ name: 'Markdown', extensions: ['md'] }] }));
  if (picked.length === 0) return;
  if (!(await confirmLeave())) return;
  showImportForm(picked, folder);
}

function showImportForm(paths, folder) {
  leaveNote();
  const category = h('input', { type: 'text', value: state.filter?.kind === 'category' ? state.filter.value : '' });
  const tags = h('input', { type: 'text', placeholder: T.commaSeparated });
  const keepBoth = h('input', { type: 'checkbox', id: 'keep-both' });
  const shown = paths.slice(0, 8);
  $('pane').replaceChildren(h('form', {
    class: 'view',
    onsubmit: async (e) => {
      e.preventDefault();
      await runImport(paths, {
        category: category.value.trim() || null,
        tags: splitTags(tags.value),
        keep_both: keepBoth.checked,
      });
    },
  },
    h('h1', {}, folder ? T.importFolderTitle : T.importFilesTitle(paths.length)),
    h('p', {}, T.importText),
    h('ul', { class: 'sources' },
      shown.map((p) => h('li', {}, p)),
      paths.length > shown.length && h('li', {}, T.andMore(paths.length - shown.length)),
    ),
    h('label', { class: 'field' }, T.importCategory, category),
    h('label', { class: 'field' }, T.importTags, tags),
    h('label', { class: 'check' }, keepBoth, T.keepBoth),
    h('button', { class: 'primary', type: 'submit' }, T.import),
  ));
}

async function runImport(paths, options) {
  const isLast = newMove();
  const outcomes = await call('import', { project: state.project, paths, options });
  await loadNotes();
  if (isLast()) showImportReport(outcomes, options);
  else say(T.importedTitle(outcomes.filter((o) => o.kind === 'imported').length), 'ok');
}

function showImportReport(outcomes, options) {
  const of = (kind) => outcomes.filter((o) => o.kind === kind);
  const imported = of('imported');
  const duplicates = of('duplicate');
  const conflicts = of('conflict');
  const noteLink = (id) => h('button', { class: 'quiet note-link', type: 'button', onclick: () => openNote(id) }, id);

  $('pane').replaceChildren(h('div', { class: 'view report' },
    h('h1', {}, T.importedTitle(imported.length)),
    imported.length > 0 && [
      h('h2', { class: 'ok' }, T.imported(imported.length)),
      h('ul', { class: 'sources' }, imported.map((o) => h('li', {}, noteLink(o.id)))),
    ],
    duplicates.length > 0 && [
      h('h2', { class: 'warn' }, T.skippedDuplicates(duplicates.length)),
      h('ul', { class: 'sources' }, duplicates.map((o) => h('li', {},
        o.source, h('span', { class: 'detail' }, T.sameAs), noteLink(o.existing)))),
    ],
    conflicts.length > 0 && [
      h('h2', { class: 'warn' }, T.skippedConflicts(conflicts.length)),
      h('p', {}, T.conflictText),
      h('ul', { class: 'sources' }, conflicts.map((o) => h('li', {},
        o.source, h('span', { class: 'detail' }, T.nameTakenBy), noteLink(o.existing)))),
      h('button', {
        onclick: () => runImport(conflicts.map((o) => o.source), { ...options, keep_both: true }),
      }, T.importRenamed),
    ],
  ));
}

async function showDuplicates() {
  if (!(await confirmLeave())) return;
  const isLast = leaveNote();
  const groups = await call('duplicates', { project: state.project });
  if (!isLast()) return;
  $('pane').replaceChildren(h('div', { class: 'view report' },
    h('h1', {}, T.duplicatesTitle(groups.length)),
    groups.length > 0 && h('p', {}, T.duplicatesText),
    groups.map((group, i) => [
      h('h2', {}, T.group(i + 1)),
      h('ul', { class: 'sources' }, group.map((id) => h('li', {},
        h('button', { class: 'quiet note-link', onclick: () => openNote(id) }, id)))),
    ]),
  ));
}

async function showCheck() {
  if (!(await confirmLeave())) return;
  const isLast = leaveNote();
  const problems = await call('check', { project: state.project });
  if (!isLast()) return;
  const notes = [...new Set(problems.map((p) => p.id))];
  $('pane').replaceChildren(h('div', { class: 'view report' },
    h('h1', {}, T.checkTitle(problems.length)),
    problems.length > 0 && h('p', {}, T.checkText),
    notes.map((id) => [
      // The index is not in the list of notes, so it cannot be opened.
      h('h2', {}, state.notes.some((d) => d.id === id)
        ? h('button', { class: 'quiet note-link', onclick: () => openNote(id) }, id)
        : id),
      h('ul', { class: 'sources' }, problems.filter((p) => p.id === id).map((p) => h('li', {}, T.problem(p)))),
    ]),
  ));
}

async function syncProject() {
  await call('sync', { project: state.project });
  say(T.synced, 'ok');
}

async function connectClaude(command, args) {
  const { file, added } = await call(command, args);
  say(T.connected(file, added), 'ok');
}

async function changeLanguage(e) {
  if (!(await confirmLeave())) {
    e.target.value = lang;
    return;
  }
  localStorage.setItem('lang', e.target.value);
  location.reload();
}

// ---------- wiring ----------

$('lang').value = lang;
$('lang').addEventListener('change', changeLanguage);

$('add-project').addEventListener('click', addProject);
$('forget').addEventListener('click', forgetProject);
$('sync').addEventListener('click', syncProject);
$('connect-claude').addEventListener('click', () => connectClaude('connect_claude', { project: state.project }));
$('add-notes').addEventListener('click', () => showKindForm($('project-path').textContent, false));
$('new-note').addEventListener('click', showNewNote);
$('import-files').addEventListener('click', () => pickImport(false));
$('import-folder').addEventListener('click', () => pickImport(true));
$('find-dupes').addEventListener('click', showDuplicates);
$('check').addEventListener('click', showCheck);
$('open-template').addEventListener('click', () => openProject(TEMPLATE));
$('open-thesis').addEventListener('click', () => openProject(THESIS_TEMPLATE));
window.__TAURI__.event.listen('memory-changed', onMemoryChanged);
window.__TAURI__.window.getCurrentWindow().onCloseRequested(async (e) => {
  if (!(await confirmLeave())) e.preventDefault();
});

loadProjects();
