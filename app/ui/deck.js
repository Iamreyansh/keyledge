{
const pad = $('#deck'), sfx = (...a) => emit('sfx', a);
let D = null, on = false, vol = 0, mic = null, playing = false, end = 0;
const cur = () => D.list[D.cur] || D.list[0];
const ps = spring(0, 380, 30, () => { const v = Math.max(0, ps.v); pad.style.transform = `scale(${v})`; pad.style.opacity = clamp(v * 1.6 - .2, 0, 1); pad.style.visibility = v < .02 && !on ? 'hidden' : 'visible'; }, .002);
const NONE = { x: 0, y: 0, w: 0, h: 0 }, full = () => ({ x: 22, y: 21, w: pad.offsetWidth + 12, h: pad.offsetHeight + 11, r: 40 });
settled = () => { pad.classList.remove('mv'); if (!on) invoke('hit_area', { area: NONE }); };
const save = () => { store('decks', sign(D)); };
function draw(anim, from, fresh) {
  const k = cur(), n = Math.min(across(k), Math.max(1, k.items.length + 1));
  pad.style.setProperty('--maxh', `${Math.min(712, screen.availHeight - 120)}px`);
  pad.innerHTML = `<div class="bar"><div class="names">${D.list.map((d, i) => `<button data-n="${i}" class="${i === D.cur ? 'on' : ''}">${esc(d.name)}</button>`).join('')}</div><span class="acts"><button class="ico" data-a="turn" aria-label="${k.dir === 'l' ? 'Turn to portrait' : 'Turn to landscape'}" title="${k.dir === 'l' ? 'Portrait' : 'Landscape'}">${ic('rotate-ccw')}</button><button class="ico" data-a="edit" aria-label="Add or change buttons">${ic('plus')}</button><button class="ico" data-a="close" aria-label="Close deck">${ic('x')}</button></span></div><div class="wrapg"><div class="grid ${k.size}" style="--cols:${Math.max(2, n)}">${k.items.map((x, i) => {
    const c = i % n, r = Math.floor(i / n), f = from ? `--fx:${(from[0] - c) * 50}px;--fy:${(from[1] - r) * 50}px;` : '';
    return `<button class="tile ${x.t === 'dial' ? 'dl' : ''} ${anim || fresh?.includes(x.id) ? 'new' : ''}" data-id="${x.id}" title="${esc(x.label)}" ${x.t === 'dial' ? 'role="slider" aria-label="Volume" aria-valuemin="0" aria-valuemax="100"' : ''} style="--i:${anim ? (from ? Math.hypot(from[0] - c, from[1] - r) * 1.6 : i) : 0};${f}">${face(x, vol)}</button>`; }).join('')}${k.items.length ? '' : `<button class="tile add" data-a="edit" aria-label="Add a button">${ic('plus')}</button>`}</div></div>`;
  load(pad); live(); if (on) invoke('hit_area', { area: full() });
}
function live() {
  if (!D) return;
  for (const x of cur().items) {
    const e = $(`[data-id="${x.id}"]`, pad); if (!e || e.classList.contains('busy')) continue;
    const set = (icon, t) => { if (e.dataset.s === icon + t) return; e.dataset.s = icon + t; $('.im', e).innerHTML = ic(icon); $('.tx', e).textContent = t; };
    if (x.t === 'dial') { e.style.setProperty('--v', vol); $('.num', e).textContent = Math.round(vol); e.setAttribute('aria-valuenow', Math.round(vol)); }
    if (x.t === 'mic') { e.classList.toggle('lit', mic === false); set(mic === false ? 'mic-off' : 'mic', mic === null ? 'No mic' : mic ? 'Mic on' : 'Muted'); }
    if (x.t === 'media' && x.v === 'play') set(playing ? 'pause' : 'play', playing ? 'Pause' : 'Play');
    if (x.t === 'timer') set('timer', end ? mmss(Math.max(0, Math.ceil((end - Date.now()) / 1000))) : x.label);
  }
}
function show(v, at) {
  if (!D) return; on = v; if (v) { pad.style.transformOrigin = at ? `${at[0] - 28}px ${at[1] - 26}px` : '50% 50%'; const s = PITCH[cur().size]; draw(true, at ? [clamp((at[0] - 40) / s - .5, 0, across(cur()) - 1), clamp((at[1] - 84) / s - .5, 0, 6)] : null); rise(); sfx('summon'); } else { ps.to(0, 520, 42); sfx('close'); }
  store('deckOn', v);
}
// Drawn once unseen at full size first, so the first moving frame has nothing left to paint.
function rise() { pad.classList.add('mv'); if (ps.v < .02) { pad.style.visibility = 'visible'; pad.style.opacity = .01; pad.style.transform = 'none'; } requestAnimationFrame(() => requestAnimationFrame(() => { if (on) ps.to(1, 380, 26); })); }
// Out, change shape, back in: the window and its contents never disagree on screen.
let turning = 0;
function reshape(change) {
  if (!on) { change(); return draw(); }
  const w = pad.offsetWidth, h = pad.offsetHeight, me = ++turning; ps.to(0, 700, 50); sfx('pop');
  setTimeout(async () => { if (me !== turning) return; change(); pad.style.transformOrigin = '50% 50%'; draw(true); await invoke('refit', { w: pad.offsetWidth, h: pad.offsetHeight, ow: w, oh: h }).catch(() => { }); if (on) rise(); }, 190);
}
listen('summon', async ({ payload: p }) => { if (on) return show(false); await invoke('place_deck', { x: p.x, y: p.y }); show(true, [p.cx, p.cy]); });
listen('want', () => { if (!on) show(true); });
listen('audio', ({ payload: p }) => { vol = p.vol; mic = p.mic; live(); });
listen('media', ({ payload: p }) => { playing = !!p?.playing; live(); });
listen('timer', ({ payload: p }) => { end = p; live(); });
setInterval(() => { if (on && end) live(); }, 1000);
listen('run-state', ({ payload: { i, p, fail } }) => { const e = $(`[data-id="${i}"]`), x = cur().items.find(k => k.id === i); if (!e || !x) return; e.classList.toggle('busy', !!p); if (p) { e.style.setProperty('--p', p); $('.tx', e).textContent = 'Cancel'; } else $('.tx', e).textContent = x.label; delete e.dataset.s; live(); if (fail) { e.classList.add('fail'); setTimeout(() => e.classList.remove('fail'), 450); } });
pad.addEventListener('animationend', e => e.target.classList?.remove('new'));
pad.addEventListener('click', e => {
  const b = e.target.closest('button'); if (!b) return; const d = b.dataset;
  if (d.a === 'close') return show(false); if (d.a === 'turn') return reshape(() => { cur().dir = cur().dir === 'l' ? 'p' : 'l'; save(); }); if (d.a === 'edit') { sfx('open'); return invoke('editor', { sel: '' }); }
  if (d.n) { if (+d.n !== D.cur) { D.cur = +d.n; sfx('pop'); save(); draw(true); } return; }
  const x = cur().items.find(k => k.id === d.id); if (!x || x.t === 'dial') return; emit('run', { i: x.id, key: { ...x, pic: hasPic(x) && typeof pics.get(x.v) === 'string' ? pics.get(x.v) : '' } });
});
pad.addEventListener('contextmenu', e => { const t = e.target.closest('[data-id]'); if (t) invoke('editor', { sel: t.dataset.id }); });
pad.addEventListener('pointerdown', e => {
  if (e.button) return; const t = e.target.closest('.tile');
  if (t?.classList.contains('dl')) { let y = e.clientY; t.setPointerCapture(e.pointerId); t.onpointermove = m => { const d = y - m.clientY; if (Math.abs(d) >= 3) { y = m.clientY; emit('nudge', d * .006); } }; t.onpointerup = t.onpointercancel = () => { t.onpointermove = null; }; return; }
  if (t) { sfx('down'); addEventListener('pointerup', () => sfx('up'), { once: true }); return; } if (!e.target.closest('button') && e.target.closest('.bar')) invoke('drag_window');
});
pad.addEventListener('wheel', e => { if (e.target.closest('.dl')) { e.preventDefault(); emit('nudge', -Math.sign(e.deltaY) * .02); } }, { passive: false });
dragTiles(pad, (a, b) => { moveItem(cur().items, a, b); sfx('down'); save(); draw(false, null, [a]); }, () => sfx('pop'));
/* Drop an app, shortcut, file or folder from Explorer to add it */
T.webview.getCurrentWebview().onDragDropEvent(({ payload: p }) => {
  pad.classList.toggle('drop', p.type === 'enter' || p.type === 'over'); if (p.type !== 'drop' || !p.paths.length) return;
  const add = p.paths.map(fromPath); cur().items.push(...add); sfx('gulp'); save(); draw(false, null, add.map(x => x.id)); $('.wrapg').scrollTop = 1e5;
});
listen('store', ({ payload: p }) => {
  if (p.key === 'prefs') { Object.assign(PREF, p.value); applyTheme(); }
  if (p.key === 'decks' && !echo(p.value)) { const had = new Set(D ? cur().items.map(x => x.id) : []), was = D?.cur, o = D && cur(), z = p.value.list[p.value.cur]; if (on && o && z && o.id === z.id && (o.dir !== z.dir || o.cols !== z.cols || o.size !== z.size)) { reshape(() => { D = p.value; }); return; } D = p.value; draw(D.cur !== was, null, cur().items.filter(x => !had.has(x.id)).map(x => x.id)); if (!on) show(true); }
});
(async () => {
  const s = await invoke('store_all'); Object.assign(PREF, s.prefs); applyTheme(); D = s.decks;
  if (!D?.list?.length) { D = firstDeck(await invoke('apps').catch(() => [])); save(); }
  for (const x of cur().items) if (hasPic(x)) pic(x.v); await new Promise(r => setTimeout(r, 700)); invoke('note', { line: 'deck ready' }); if (s.deckOn !== false) show(true); invoke('hello');
})();
window.__t = { awake, show, get D() { return D; }, mode: () => 'deck' };
}
