(async () => {
  const win = window.__TAURI__.window.getCurrentWindow();
  let seen = 0;
  let answer = null;
  for (;;) {
    const text = await invoke('probe', { answer });
    answer = null;
    let ask = null;
    try { ask = JSON.parse(text); } catch {}
    if (!ask || ask.n === seen) { await new Promise((r) => setTimeout(r, 50)); continue; }
    seen = ask.n;
    let out;
    try {
      if (ask.op === 'rect') {
        const el = [...document.querySelectorAll(ask.sel)].find((e) => !ask.text || e.textContent.includes(ask.text));
        if (!el) throw new Error(`nothing matches ${ask.sel} ${ask.text ?? ''}`);
        el.scrollIntoView({ block: 'nearest' });
        const r = el.getBoundingClientRect();
        const at = (await win.innerPosition()).toLogical(await win.scaleFactor());
        out = { left: r.x + r.width / 2, fromBottom: innerHeight - r.y - Math.min(r.height / 2, 200), x: Math.round(at.x + r.x + r.width / 2), y: Math.round(at.y + r.y + Math.min(r.height / 2, 200)) };
      } else {
        out = {
          project: state.project, inert: document.body.inert, editor: $('editor')?.value ?? null, original: state.note?.original ?? null,
          note: state.note?.id ?? null, status: $('status').textContent, kind: $('status').dataset.kind ?? '',
          projects: state.projects.map((p) => p.name), notes: state.notes.map((d) => d.id), pane: $('pane').textContent.slice(0, 200),
          save: $('save') ? !$('save').disabled : null, agent: navigator.userAgent, size: [innerWidth, innerHeight],
          overflow: document.documentElement.scrollWidth > innerWidth,
          T: { forget: T.forget, cancel: T.cancel, stay: T.stay, discard: T.discard, leave: T.leaveQuestion },
        };
      }
    } catch (err) { out = { error: String(err) }; }
    answer = JSON.stringify({ n: ask.n, ...out });
  }
})();
