// Runs ui/app.js against a small stand-in for the page, so that answers from the app can be
// held back and arrive after the next click or keystroke. Run: node --test crates/trailnote-app/tests/ui.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import vm from 'node:vm';

const ui = (name) => readFileSync(new URL(`../ui/${name}`, import.meta.url), 'utf8');

class Element {
  constructor(tag) {
    Object.assign(this, { tag, id: '', className: '', dataset: {}, children: [], listeners: {}, text: '', disabled: false });
  }
  #value = '';
  get value() { return this.#value; }
  set value(v) { this.#value = this.tag === 'textarea' ? v.replace(/\r\n?/g, '\n') : v; }
  get textContent() { return this.text + this.children.map((c) => c.textContent ?? c).join(''); }
  set textContent(text) { this.children = []; this.text = text; }
  append(...children) { this.children.push(...children); }
  replaceChildren(...children) { this.text = ''; this.children = children; }
  addEventListener(type, run) { (this.listeners[type] ??= []).push(run); }
  setAttribute(name, value) {
    if (name === 'id') this.id = value;
    else if (name === 'disabled') this.disabled = true;
  }
  focus() {}
  fire(type, event = {}) {
    for (const run of this.listeners[type] ?? []) run({ target: this, preventDefault() {}, ...event });
  }
  *all() {
    for (const child of this.children) if (child instanceof Element) { yield child; yield* child.all(); }
  }
  querySelector(selector) {
    return this.all().find((el) => (selector[0] === '.' ? el.className === selector.slice(1) : el.tag === selector)) ?? null;
  }
}

const settle = () => new Promise((done) => setTimeout(done, 5));

/** Starts the window with projects of notes: { shop: { 'A.md': 'text' } }. `details` holds what the app says of a note, by id. */
async function start(projects, details = {}) {
  const page = new Element('body');
  for (const [, id] of ui('index.html').matchAll(/ id="([^"]+)"/g)) {
    const el = new Element('div');
    el.id = id;
    page.append(el);
  }
  const $ = (id) => page.all().find((el) => el.id === id) ?? null;
  const doc = (project, id) => ({ id, title: id, category: null, tags: [], status: 'active', last_verified: null, ...details[id] });
  const calls = [];
  const held = [];
  const asked = [];
  let memoryChanged;
  let closeRequested;
  let agrees = () => false;

  const answers = {
    projects: () => Object.keys(projects).map((name) => ({ name, path: `/${name}`, exists: true })),
    notes: ({ project }) => Object.keys(projects[project]).map((id) => doc(project, id)),
    read_note: ({ project, id }) => {
      if (!(id in projects[project])) throw `cannot read note "${id}"`;
      return projects[project][id];
    },
    save_note: ({ project, id, expected, content }) => {
      if (projects[project][id] !== expected) throw `${id} was changed outside this editor`;
      projects[project][id] = content;
      return doc(project, id);
    },
    classify: ({ project, id }) => {
      projects[project][id] = `---\ncategory: api\n---\n${projects[project][id]}`;
      return doc(project, id);
    },
    check: () => details.problems ?? [],
    import: ({ paths }) => paths.map((source) => ({ kind: 'imported', source, id: source })),
    search: ({ project, query }) => Object.keys(projects[project])
      .filter((id) => projects[project][id].includes(query))
      .map((id) => ({ doc: doc(project, id), missing: [], lines: [] })),
    watch: () => null,
    forget_project: ({ name }) => {
      if (details.listLocked) throw 'the list of projects is in use';
      delete projects[name];
    },
  };
  const invoke = async (cmd, args) => {
    calls.push({ cmd, args });
    // The app reads or writes the file at once. Only the answer is late.
    let give;
    try {
      const answer = answers[cmd](args);
      give = () => answer;
    } catch (err) {
      give = () => { throw err; };
    }
    const hold = held.find((h) => h.cmd === cmd && !h.used);
    if (hold) {
      hold.used = true;
      await hold.released;
    }
    return give();
  };

  const context = vm.createContext({
    window: {
      addEventListener() {},
      __TAURI__: {
        core: { invoke },
        dialog: {
          ask: async (question) => { asked.push(question); return agrees(question); },
          open: async () => ['new.md'],
        },
        window: { getCurrentWindow: () => ({ onCloseRequested: (run) => { closeRequested = run; } }) },
        event: { listen: (_, run) => { memoryChanged = run; } },
      },
    },
    document: Object.assign(new Element('document'), {
      documentElement: {},
      body: page,
      getElementById: $,
      createElement: (tag) => new Element(tag),
      querySelector: (selector) => page.querySelector(selector),
      querySelectorAll: () => [],
    }),
    navigator: { languages: ['en'] },
    localStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    setTimeout: (run, ms) => { if (ms < 1000) run(); }, // not the status bar clearing itself
    clearTimeout() {},
  });
  vm.runInContext(`${ui('i18n.js')}\n${ui('app.js')}`, context);
  await settle();

  const button = (where, text) => {
    const found = $(where).all().find((el) => el.tag === 'button' && el.textContent.includes(text));
    assert.ok(found, `no button ${text} in ${where}`);
    return found;
  };
  return {
    $, asked,
    editor: () => $('editor')?.value,
    shown: () => page.querySelector('.note-id')?.textContent,
    type: (text) => { if (!page.inert) { $('editor').value = text; $('editor').fire('input'); } },
    click: async (where, text) => { if (!page.inert) (text ? button(where, text) : $(where)).fire('click'); await settle(); },
    /** Runs a function of app.js, to see it fail. */
    run: (name) => context[name](),
    agentChanged: async () => { memoryChanged(); await settle(); },
    /** Asks the window to close. Returns whether it does. */
    close: async () => {
      let closes = true;
      await closeRequested?.({ preventDefault: () => { closes = false; } });
      return closes;
    },
    discardWhenAsked: () => { agrees = () => true; },
    /** Says yes to the questions that match, no to the others. */
    agreeTo: (pattern) => { agrees = (question) => pattern.test(question); },
    /** Holds back the next answer to `cmd`. Returns what lets it through. */
    hold: (cmd) => {
      const h = { cmd };
      h.released = new Promise((go) => { h.go = go; });
      held.push(h);
      return async () => { h.go(); await settle(); };
    },
    sent: (cmd) => calls.filter((c) => c.cmd === cmd).map((c) => c.args),
  };
}

test('text typed while a changed note is read again is kept', async () => {
  const notes = { 'A.md': 'old' };
  const app = await start({ shop: notes });
  await app.click('notes', 'A.md');
  const release = app.hold('read_note');
  notes['A.md'] = 'agent';
  await app.agentChanged();
  app.type('draft');
  await release();
  assert.equal(app.editor(), 'draft');
  // The agent's text is not overwritten either: saving is refused.
  await app.click('save');
  assert.equal(notes['A.md'], 'agent');
  assert.match(app.$('save-state').textContent, /changed elsewhere/);
  assert.equal(app.editor(), 'draft');
});

test('a changed note nobody is editing shows the new text', async () => {
  const notes = { 'A.md': 'old' };
  const app = await start({ shop: notes });
  await app.click('notes', 'A.md');
  notes['A.md'] = 'agent';
  await app.agentChanged();
  assert.equal(app.editor(), 'agent');
});

test('text typed while a deleted note is looked up is kept', async () => {
  const notes = { 'A.md': 'old', 'B.md': 'b' };
  const app = await start({ shop: notes });
  await app.click('notes', 'A.md');
  const release = app.hold('read_note');
  delete notes['A.md'];
  await app.agentChanged();
  app.type('draft');
  await release();
  assert.equal(app.editor(), 'draft');
});

test('a late look at a changed note does not replace the note opened since', async () => {
  const notes = { 'A.md': 'old', 'B.md': 'b' };
  const app = await start({ shop: notes });
  await app.click('notes', 'A.md');
  const release = app.hold('read_note');
  notes['A.md'] = 'agent';
  await app.agentChanged();
  await app.click('notes', 'B.md');
  await release();
  assert.equal(app.shown(), '.memory/B.md');
  assert.equal(app.editor(), 'b');
});

test('a save that ends after another note was opened leaves that note alone', async () => {
  const notes = { 'A.md': 'a', 'B.md': 'b' };
  const app = await start({ shop: notes });
  app.discardWhenAsked();
  await app.click('notes', 'A.md');
  app.type('a2');
  const release = app.hold('save_note');
  await app.click('save');
  await app.click('notes', 'B.md');
  await release();
  assert.equal(app.$('save').disabled, true);
  app.type('b2');
  await app.click('save');
  assert.deepEqual(notes, { 'A.md': 'a2', 'B.md': 'b2' });
});

test('text typed while saving is still unsaved afterwards', async () => {
  const notes = { 'A.md': 'a' };
  const app = await start({ shop: notes });
  await app.click('notes', 'A.md');
  app.type('a2');
  const release = app.hold('save_note');
  await app.click('save');
  app.type('a3');
  await app.click('save'); // the first save has not ended: this one would be refused as a conflict
  await release();
  assert.equal(app.sent('save_note').length, 1);
  assert.equal(app.$('save-state').textContent, 'Unsaved changes');
  await app.click('save');
  assert.equal(notes['A.md'], 'a3');
});

test('a failed save can be tried again', async () => {
  const notes = { 'A.md': 'a' };
  const app = await start({ shop: notes });
  await app.click('notes', 'A.md');
  app.type('mine');
  notes['A.md'] = 'agent';
  await app.click('save');
  notes['A.md'] = 'a';
  await app.click('save');
  assert.equal(notes['A.md'], 'mine');
});

test('text typed while the next note loads is not dropped without asking', async () => {
  const app = await start({ shop: { 'A.md': 'a', 'B.md': 'b' } });
  await app.click('notes', 'A.md');
  const release = app.hold('read_note');
  await app.click('notes', 'B.md');
  app.type('draft');
  await release();
  assert.equal(app.asked.length, 1);
  assert.equal(app.editor(), 'draft');
  assert.equal(app.shown(), '.memory/A.md');
});

test('the note clicked last is the one that opens', async () => {
  const app = await start({ shop: { 'A.md': 'a', 'B.md': 'b' } });
  const release = app.hold('read_note');
  await app.click('notes', 'A.md');
  await app.click('notes', 'B.md');
  await release();
  assert.equal(app.editor(), 'b');
});

test('a category applied late does not reload the note opened since', async () => {
  const app = await start({ shop: { 'A.md': 'a', 'B.md': 'b' } });
  await app.click('notes', 'A.md');
  app.$('meta-category').value = 'api';
  const release = app.hold('classify');
  app.$('pane').querySelector('form').fire('submit');
  await settle();
  await app.click('notes', 'B.md');
  app.type('draft');
  await release();
  assert.equal(app.editor(), 'draft');
});

test('text typed while a category is applied is kept', async () => {
  const app = await start({ shop: { 'A.md': 'a' } });
  await app.click('notes', 'A.md');
  app.$('meta-category').value = 'api';
  const release = app.hold('classify');
  app.$('pane').querySelector('form').fire('submit');
  await settle();
  app.type('draft');
  await release();
  assert.equal(app.editor(), 'draft');
});

const applyDetails = async (app) => {
  app.$('pane').querySelector('form').fire('submit');
  await settle();
  return structuredClone(app.sent('classify').at(-1)?.change); // out of the page's own realm, for deepEqual
};

test('a status and a day of checking are shown and changed', async () => {
  const app = await start({ shop: { 'A.md': 'a' } }, { 'A.md': { status: 'outdated', last_verified: '2026-12-21' } });
  await app.click('notes', 'A.md');
  assert.equal(app.$('meta-status').value, 'outdated');
  assert.equal(app.$('meta-verified').value, '2026-12-21');
  assert.equal(await applyDetails(app), undefined, 'nothing was changed');
  app.$('meta-status').value = 'active';
  app.$('meta-verified').value = '';
  const change = await applyDetails(app);
  assert.equal(change.status, 'active');
  assert.equal(change.last_verified, '');
});

test('changing a tag leaves the status and the day alone', async () => {
  const app = await start({ shop: { 'A.md': 'a' } }, { 'A.md': { status: 'draft' } });
  await app.click('notes', 'A.md');
  app.$('meta-tags').value = 'db';
  const change = await applyDetails(app);
  assert.equal(change.status, null);
  assert.equal(change.last_verified, null);
});

test('details typed into the text and saved are not undone by the next tag', async () => {
  const details = { 'A.md': { category: 'api', tags: ['a'] } };
  const app = await start({ shop: { 'A.md': 'a' } }, details);
  await app.click('notes', 'A.md');
  app.type('with new frontmatter');
  details['A.md'] = { category: 'db', tags: ['a', 'b'], status: 'outdated', last_verified: '2026-12-21' };
  await app.click('save');
  assert.equal(app.$('meta-status').value, 'outdated');
  assert.equal(app.$('meta-verified').value, '2026-12-21');
  assert.equal(app.$('meta-category').value, 'db');
  app.$('meta-tags').value += ', c';
  assert.deepEqual(await applyDetails(app), {
    category: null, clear_category: false, add_tags: ['c'], remove_tags: [], status: null, last_verified: null,
  });
});

test('details picked before saving the text are still picked afterwards', async () => {
  const app = await start({ shop: { 'A.md': 'a' } });
  await app.click('notes', 'A.md');
  app.$('meta-status').value = 'outdated';
  app.type('a2');
  await app.click('save');
  assert.equal((await applyDetails(app)).status, 'outdated');
});

test('details picked but not applied survive a change by an agent', async () => {
  const notes = { 'A.md': 'old' };
  const details = { 'A.md': { category: 'api', tags: ['a', 'b'] } };
  const app = await start({ shop: notes }, details);
  await app.click('notes', 'A.md');
  app.$('meta-status').value = 'outdated';
  app.$('meta-tags').value = 'a, mine';
  notes['A.md'] = 'agent';
  details['A.md'] = { category: 'db', tags: ['a', 'b', 'theirs'], last_verified: '2026-12-21' };
  await app.agentChanged();
  assert.equal(app.editor(), 'agent');
  assert.equal(app.$('meta-status').value, 'outdated');
  assert.equal(app.$('meta-category').value, 'db');
  assert.deepEqual(await applyDetails(app), {
    category: null, clear_category: false, add_tags: ['mine'], remove_tags: ['b'], status: 'outdated', last_verified: null,
  });
});

test('details picked while others are applied are kept', async () => {
  const details = { 'A.md': {} };
  const app = await start({ shop: { 'A.md': 'a' } }, details);
  await app.click('notes', 'A.md');
  app.$('meta-status').value = 'outdated';
  const release = app.hold('classify');
  details['A.md'] = { status: 'outdated' };
  await applyDetails(app);
  app.$('meta-status').value = 'active';
  await release();
  assert.equal(app.$('meta-status').value, 'active');
  assert.equal((await applyDetails(app)).status, 'active');
});

test('details picked for one note do not follow to the next', async () => {
  const app = await start({ shop: { 'A.md': 'a', 'B.md': 'b' } });
  await app.click('notes', 'A.md');
  app.$('meta-status').value = 'outdated';
  await app.click('notes', 'B.md');
  assert.equal(app.$('meta-status').value, 'active');
});

test('the list names the status of notes that are not active', async () => {
  const app = await start({ shop: { 'A.md': 'a', 'B.md': 'b' } }, { 'A.md': { status: 'outdated' } });
  assert.match(app.$('notes').textContent, /A\.mdOutdated/);
  assert.doesNotMatch(app.$('notes').textContent, /Active/);
});

test('a wrong status or date is reported', async () => {
  const app = await start({ shop: { 'A.md': 'a' } }, { problems: [
    { id: 'A.md', line: 2, kind: 'unknown_status', value: 'shipped' },
    { id: 'A.md', line: 3, kind: 'bad_date', value: '31/12/2026' },
  ] });
  await app.click('check');
  assert.match(app.$('pane').textContent, /Line 2: .*shipped/);
  assert.match(app.$('pane').textContent, /Line 3: .*31\/12\/2026/);
});

test('a late report does not replace the note opened since', async () => {
  const app = await start({ shop: { 'A.md': 'a' } });
  await app.click('notes', 'A.md');
  const release = app.hold('check');
  await app.click('check');
  assert.equal(app.editor(), undefined, 'the note that was left can no longer be typed in');
  await app.click('notes', 'A.md');
  app.type('draft');
  await release();
  assert.equal(app.editor(), 'draft');
});

test('a project that loads late does not replace the one opened since', async () => {
  const app = await start({ shop: { 'A.md': 'a' }, blog: { 'B.md': 'b' } });
  const release = app.hold('notes');
  await app.click('projects', 'blog');
  await app.click('projects', 'shop');
  await app.click('notes', 'A.md');
  app.type('draft');
  await release();
  assert.equal(app.editor(), 'draft');
  assert.match(app.$('notes').textContent, /A\.md/);
  assert.equal(app.sent('watch').at(-1).project, 'shop');
});

test('a late import report does not replace the note opened since', async () => {
  const app = await start({ shop: { 'A.md': 'a' } });
  await app.click('import-files');
  const release = app.hold('import');
  app.$('pane').querySelector('form').fire('submit');
  await settle();
  await app.click('notes', 'A.md');
  app.type('draft');
  await release();
  assert.equal(app.editor(), 'draft');
  assert.match(app.$('status').textContent, /1/);
});

test('a late search answer does not replace the one for the text typed since', async () => {
  const app = await start({ shop: { 'A.md': 'x', 'B.md': 'xy' } });
  const search = async (text) => {
    app.$('search').value = text;
    app.$('search').fire('input');
    await settle();
  };
  const release = app.hold('search');
  await search('x');
  await search('xy');
  await release();
  assert.doesNotMatch(app.$('notes').textContent, /A\.md/);
  assert.match(app.$('notes').textContent, /B\.md/);
});

test('closing the window asks before unsaved text is dropped', async () => {
  const app = await start({ shop: { 'A.md': 'a' } });
  await app.click('notes', 'A.md');
  app.type('draft');
  assert.equal(await app.close(), false);
  assert.equal(app.editor(), 'draft');
  app.discardWhenAsked();
  assert.equal(await app.close(), true);
  assert.equal(app.asked.length, 2);
});

test('closing the window does not ask when everything is saved', async () => {
  const app = await start({ shop: { 'A.md': 'a' } });
  assert.equal(await app.close(), true);
  await app.click('notes', 'A.md');
  app.type('a2');
  await app.click('save');
  assert.equal(await app.close(), true);
  assert.equal(app.asked.length, 0);
});

test('removing a project asks before unsaved text is dropped', async () => {
  const notes = { 'A.md': 'a' };
  const app = await start({ shop: notes, blog: { 'B.md': 'b' } });
  await app.click('notes', 'A.md');
  app.type('draft');
  app.agreeTo(/^Remove shop/);
  await app.click('forget');
  assert.equal(app.sent('forget_project').length, 0);
  assert.equal(app.editor(), 'draft');
  await app.click('save');
  assert.equal(notes['A.md'], 'draft');
});

test('removing the last project asks before unsaved text is dropped', async () => {
  const app = await start({ shop: { 'A.md': 'a' } });
  await app.click('notes', 'A.md');
  app.type('draft');
  app.agreeTo(/^Remove shop/);
  await app.click('forget');
  assert.equal(app.sent('forget_project').length, 0);
  assert.equal(app.editor(), 'draft');
});

test('a project is removed after its unsaved text is given up', async () => {
  const app = await start({ shop: { 'A.md': 'a' }, blog: { 'B.md': 'b' } });
  await app.click('notes', 'A.md');
  app.type('draft');
  app.discardWhenAsked();
  await app.click('forget');
  assert.equal(app.asked.length, 2);
  assert.equal(app.sent('forget_project')[0].name, 'shop');
  assert.doesNotMatch(app.$('projects').textContent, /shop/);
  assert.match(app.$('notes').textContent, /B\.md/);
});

test('nothing can be typed or opened while a project is removed', async () => {
  const app = await start({ shop: { 'A.md': 'a' }, blog: { 'B.md': 'b' } });
  await app.click('notes', 'A.md');
  app.agreeTo(/^Remove shop/);
  const release = app.hold('forget_project');
  await app.click('forget');
  app.type('draft');
  assert.equal(app.editor(), 'a');
  await release();
  assert.equal(app.editor(), undefined);
  await app.click('notes', 'B.md');
  app.type('b2');
  assert.equal(app.editor(), 'b2');
});

test('unsaved text is kept when its project could not be removed', async () => {
  const notes = { 'A.md': 'a' };
  const app = await start({ shop: notes }, { listLocked: true });
  await app.click('notes', 'A.md');
  app.type('draft');
  app.discardWhenAsked();
  await assert.rejects(app.run('forgetProject'), (err) => /in use/.test(err));
  assert.match(app.$('status').textContent, /in use/);
  await app.click('save');
  assert.equal(notes['A.md'], 'draft');
});
