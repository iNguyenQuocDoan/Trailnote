// Drives the real app with real mouse and keyboard input, and the system's own dialogs.
import fs from 'node:fs'; import path from 'node:path'; import os from 'node:os';
import { spawn, execFileSync } from 'node:child_process';
const mac = process.platform === 'darwin';
const here = import.meta.dirname; const repo = path.join(here, '..'); const shots = path.join(here, 'shots'); fs.mkdirSync(shots, { recursive: true });
const root = fs.mkdtempSync(path.join(fs.realpathSync(os.tmpdir()), 'gui-'));
const dir = (n) => { const d = path.join(root, n); fs.mkdirSync(d, { recursive: true }); return d; };
const env = { ...process.env, TRAILNOTE_HOME: dir('home'), PROBE_DIR: dir('probe') };
const exe = (n) => path.join(repo, 'target/debug', n);
for (const n of ['shop', 'blog']) execFileSync(exe('trailnote'), ['init', '--name', n, '--for', 'code', dir(n)], { env });
const tsv = path.join(root, 'home', 'workspaces.tsv');
const listed = (n) => fs.readFileSync(tsv, 'utf8').split('\n').some((l) => l.split('\t')[0] === n);
const file = (p) => path.join(root, p, '.memory', 'STATUS.md'); const disk = (p) => fs.readFileSync(file(p), 'utf8');
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const run = (cmd, ...args) => execFileSync(cmd, args.map(String), { encoding: 'utf8', timeout: 30000 }).trim();
const app = spawn(exe('trailnote-app'), { env, stdio: 'inherit' });
let n = 0;
const ask = async (q) => {
  const mine = ++n; const f = (x) => path.join(root, 'probe', x);
  fs.writeFileSync(f('ask.tmp'), JSON.stringify({ n: mine, ...q })); fs.renameSync(f('ask.tmp'), f('ask.json'));
  for (const t = Date.now(); Date.now() - t < 20000; await wait(30)) {
    try { const a = JSON.parse(fs.readFileSync(f('answer.json'), 'utf8')); if (a.n === mine) { if (a.error) throw new Error(a.error); return a; } } catch (e) { if (!(e instanceof SyntaxError) && e.code !== 'ENOENT') throw e; }
  }
  throw new Error(`no answer from the page to ${JSON.stringify(q)}`);
};
const look = () => ask({ op: 'state' });
const until = async (ok, ms = 8000) => { let s; for (const t = Date.now(); Date.now() - t < ms; await wait(80)) { s = await look(); if (ok(s)) return true; } console.log('     last state:', JSON.stringify({ ...s, T: undefined, editor: s.editor?.slice(0, 60), original: undefined })); return false; };
const mouse = (x, y) => (mac ? run('cliclick', `c:${x},${y}`) : run('xdotool', 'mousemove', x, y, 'click', 1));
const click = async (sel, text) => { const at = await ask({ op: 'rect', sel, text }); let { x, y } = at;
  // On macOS the app reports the top of the title bar as the top of the page.
  if (mac) { const [wx, wy, , wh] = run('osascript', '-e', `tell application "System Events" to tell (first process whose unix id is ${app.pid}) to get (position of window 1) & (size of window 1)`).split(',').map(Number); x = Math.round(wx + at.left); y = Math.round(wy + wh - at.fromBottom); }
  mouse(x, y); await wait(250); };
const keys = (t) => (mac ? run('osascript', '-e', `tell application "System Events" to keystroke "${t}"`) : run('xdotool', 'type', '--delay', 40, t));
const type = async (t) => { await click('#editor'); keys(t); await wait(300); };
const press = async (b, s = 8) => { const out = mac ? run('osascript', path.join(here, 'press.applescript'), app.pid, b, s) : run('python3', path.join(here, 'press.py'), app.pid, b, s); await wait(400); return out; };
const shot = (name) => { const to = path.join(shots, `${process.platform}-${name}.png`); try { mac ? run('screencapture', '-x', to) : run('import', '-window', 'root', to); } catch (e) { console.log('no screenshot:', e.message); } };
let bad = 0; const check = (what, ok, more = '') => { if (!ok) { bad++; shot(`fail-${bad}`); } console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}${ok ? '' : ` ${more}`}`); };
const openNote = async (p) => { if ((await look()).project !== p) await click('#projects button', p); await until((s) => s.project === p && s.notes.length); await click('#notes button', 'STATUS.md'); return until((s) => s.note === 'STATUS.md' && s.editor !== null); };
try {
  check('starts and lists the notes', await until((s) => s.project && s.notes.length, 20000)); await wait(1000);
  const s0 = await look(); const { T } = s0; console.log('    ', s0.agent, s0.size.join('x')); shot('home'); check('nothing wider than the window', !s0.overflow);
  check('opens a note by mouse', await openNote('shop')); shot('note');
  await type('FIRST'); check('typed text arrives', (await look()).editor.includes('FIRST'));
  await click('#save'); check('save writes the file', await until((s) => s.status && !s.save) && disk('shop').includes('FIRST'));
  fs.writeFileSync(file('shop'), disk('shop') + '\nAGENT\n'); check('a change on disk is shown', await until((s) => s.editor?.includes('AGENT')));
  fs.writeFileSync(file('shop').replace('STATUS', 'FRESH'), '# Fresh\n'); check('a new file is listed', await until((s) => s.notes.includes('FRESH.md')));
  await type('DRAFT'); await click('#forget'); let d = await press(T.cancel); check('remove, cancel', d.startsWith('pressed'), d); check('draft kept', (await look()).editor.includes('DRAFT'));
  await click('#forget'); d = await press(T.forget); check('remove', d.startsWith('pressed'), d); shot('ask-draft'); d = await press(T.stay); check('asks about the draft', d.startsWith('pressed') && d.includes(T.leave), d);
  check('stay: still in the list', listed('shop')); check('stay: draft kept', (await look()).editor.includes('DRAFT'));
  fs.chmodSync(tsv, 0o444); await click('#forget'); await press(T.forget); await press(T.discard); check('a failed removal is reported', await until((s) => s.kind === 'error' && !s.inert)); shot('failed'); fs.chmodSync(tsv, 0o644);
  console.log('    ', (await look()).status); check('failed: draft kept', (await look()).editor.includes('DRAFT'));
  await click('#save'); check('failed: can still save', await until((s) => s.save === false) && disk('shop').includes('DRAFT'));
  const lock = spawn('python3', ['-c', `import fcntl,sys\nf=open(${JSON.stringify(path.join(os.tmpdir(), 'trailnote.lock'))},'a')\nfcntl.flock(f,fcntl.LOCK_EX)\nprint('locked',flush=True)\nsys.stdin.read()`]); await new Promise((r) => lock.stdout.once('data', r));
  await click('#forget'); await press(T.forget); check('waiting: page is locked', await until((s) => s.inert)); shot('waiting');
  await type('LOST'); await click('#projects button', 'blog'); const w = await look(); check('waiting: typing and clicks do nothing', !w.editor?.includes('LOST') && w.project === 'shop' && w.inert, JSON.stringify([w.project, w.inert]));
  lock.stdin.end(); check('then opens the other project', await until((s) => s.project === 'blog' && !s.inert && s.notes.length)); check('removed from the list only', !listed('shop') && disk('shop').includes('DRAFT'));
  await openNote('blog'); await type('LAST'); await click('#forget'); await press(T.forget); d = await press(T.stay); check('last project: asks', d.startsWith('pressed') && d.includes(T.leave), d); check('last project: kept', listed('blog') && (await look()).editor.includes('LAST'));
  const close = () => (mac ? run('osascript', '-e', `tell application "System Events" to tell (first process whose unix id is ${app.pid}) to click (first button of window 1 whose subrole is "AXCloseButton")`) : run('wmctrl', '-c', 'Trailnote'));
  close(); d = await press(T.stay); check('close the window: asks', d.startsWith('pressed') && d.includes(T.leave), d); check('stay: still open', app.exitCode === null && (await look()).editor.includes('LAST'));
  await click('#forget'); await press(T.forget); await press(T.discard); check('last project removed', await until((s) => s.project === null && s.editor === null && !s.inert) && !listed('blog')); shot('empty');
  close(); for (let i = 0; i < 50 && app.exitCode === null; i++) await wait(100); check('closes without a question', app.exitCode === 0, `exit ${app.exitCode}`);
} catch (e) { bad++; shot('error'); console.log('ERROR', e); }
if (app.exitCode === null) app.kill();
console.log('failures:', bad); process.exit(bad ? 1 : 0);
