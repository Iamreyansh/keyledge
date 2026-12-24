{
const bd = $('#bd'), sfx = (...a) => emit('sfx', a), NOTE = ['plain', 'sand', 'foam', 'lime', 'coral'];
const MAX = 300, PICS = 60;
const st = { items: [], hist: [], tab: 'copied', q: null, open: true, shown: true, write: null, col: 'sand', out: null, toast: null };
const isLink = t => /^https?:\/\/\S+$/i.test(t.trim());
const save = () => store('board', { items: st.items, open: st.open, shown: st.shown, tab: st.tab });
let hT; const saveHist = () => { clearTimeout(hT); hT = setTimeout(() => invoke('clips_save', { items: st.hist }), 400); };
const kept = () => st.tab === 'kept', list = () => kept() ? st.items : st.hist, saveBoth = () => { save(); saveHist(); }, by = id => st.items.find(i => i.id === id) || st.hist.find(i => i.id === id);
const found = () => { const q = !kept() && st.q?.trim().toLowerCase(); return q ? st.hist.filter(x => (x.text || x.name).toLowerCase().includes(q)) : list(); };
const forget = x => { if (x.path) invoke('board_forget', { path: x.path }).catch(() => { }); };
function area() { const r = bd.getBoundingClientRect(); invoke('hit_area', { area: st.shown ? { x: r.left - 5, y: r.top - 5, w: r.width + 10, h: r.height + 10, r: 36 } : { x: 0, y: 0, w: 0, h: 0 } }); }
const cardOf = (x, fresh) => {
  const nm = x.k === 'text' ? x.text.slice(0, 40) : x.name || x.text;
  const inn = x.k === 'img' ? `<img data-pic="${esc(x.path)}" alt="${esc(nm)}">` : x.k === 'file' ? `<img data-pic="${esc(x.path)}" alt=""><p>${esc(x.name)}</p>` : x.k === 'link' ? `${ic('link')}<p>${esc(x.text.replace(/^https?:\/\/(www\.)?/, ''))}</p>` : `<p>${esc(x.text)}</p>`;
  return `<div class="cd ${x.k === 'file' ? 'doc' : x.k} ${fresh === x.id ? 'new' : ''}" role="button" tabindex="0" aria-label="Copy ${esc(nm)}" data-c="${x.id}" ${['text', 'link'].includes(x.k) ? 'draggable="true"' : ''} style="${paintOf(x)}">${inn}<div class="tl">${st.hist.includes(x) ? `<button data-p aria-label="Keep" title="Keep">${ic('pin')}</button>` : ''}${x.k === 'text' && st.hist.includes(x) ? '' : x.k === 'text' ? `<button data-e aria-label="Edit">${ic('pencil')}</button>` : x.k !== 'img' ? `<button data-o aria-label="Open">${ic('maximize')}</button>` : `<button data-o aria-label="Open">${ic('maximize')}</button>`}<button data-d aria-label="Delete">${ic('x')}</button></div></div>`;
};
const EMPTY = () => kept() ? 'Drop text, pictures, links or files here.<br>Click a card to copy it.' : st.q?.trim() ? 'Nothing found.' : PREF.clips ? 'Copy anything, in any app.<br>It shows up here.' : 'Saving is paused.';
const inner = fresh => found().map(x => cardOf(x, fresh)).join('') || `<div class="none">${EMPTY()}</div>`;
function draw(fresh) {
  const top = $('.cards')?.scrollTop || 0, typed = $('textarea')?.value;
  bd.className = st.open ? '' : 'min'; bd.style.visibility = st.shown ? '' : 'hidden';
  const btn = (a, i, t, on) => `<button class="ico ${on ? 'act' : ''}" data-a="${a}" aria-label="${t}" title="${t}">${ic(i)}</button>`;
  bd.innerHTML = `<div class="bar" data-grip>${st.open ? `<div class="names"><button data-t="copied" class="${kept() ? '' : 'on'}">Copied</button><button data-t="kept" class="${kept() ? 'on' : ''}">Kept</button></div>${kept() ? btn('write', 'pencil', 'Write a note') + btn('paste', 'clipboard', 'Paste from clipboard') : btn('find', 'search', 'Search', st.q !== null) + btn('pause', PREF.clips ? 'pause' : 'play', PREF.clips ? 'Pause saving' : 'Save what I copy', !PREF.clips) + (st.hist.length ? btn('clear', 'trash-2', 'Clear all') : '')}` : `${ic('pin')}<b>Board<small>${st.items.length + st.hist.length || ''}</small></b>`}${btn('fold', st.open ? 'x' : 'plus', st.open ? 'Fold board' : 'Unfold board')}</div>${st.open ? `${st.write ? `<div class="wr"><textarea aria-label="Note" placeholder="Write something"></textarea><div><span class="sw">${NOTE.map(c => `<button data-col="${c}" aria-label="${c}" class="${st.col === c ? 'on' : ''}" style="background:${COL[c][0] || '#fff'}"></button>`).join('')}</span><button class="np" data-a="cancel">Cancel</button><button class="np" data-a="keep">Keep</button></div></div>` : ''}${st.q !== null && !kept() ? `<input class="inp" id="bq" placeholder="Search what you copied" aria-label="Search what you copied" value="${esc(st.q)}">` : ''}<div class="cards">${inner(fresh)}</div>` : ''}${st.toast ? `<div class="toast"><span>${esc(st.toast.t)}</span>${st.toast.undo ? '<button class="np" data-a="undo">Undo</button>' : ''}</div>` : ''}`;
  const bq = $('#bq'); if (bq) { bq.focus(); bq.setSelectionRange(99, 99); }
  const ta = $('textarea'); if (ta) { ta.value = typed ?? st.write.text ?? ''; ta.focus(); }
  if ($('.cards')) $('.cards').scrollTop = fresh ? 0 : top; load(bd); requestAnimationFrame(area);
}
let tT; function toast(t, undo) { clearTimeout(tT); st.toast = { t, undo }; draw(); tT = setTimeout(() => { st.toast = null; draw(); }, undo ? 5000 : 2600); }
function add(list) { let id; for (const c of list) { const x = { id: id = uid(), col: 'plain', ...c }; if (x.k === 'text' && isLink(x.text)) { x.k = 'link'; x.text = x.text.trim(); } st.items.unshift(x); } if (!id) return; endFind(); st.tab = 'kept'; st.open = true; st.shown = true; sfx('gulp'); emit('did', 'board'); save(); draw(id); }
function endFind() { if (st.q === null) return; st.q = null; typing(false); }
// Something was copied in any app: newest first, never twice, oldest dropped.
listen('clip', ({ payload: p }) => {
  let id;
  for (const c of p) {
    if (c.k === 'text' && isLink(c.text)) { c.k = 'link'; c.text = c.text.trim(); }
    const old = st.hist.find(x => c.h ? x.h === c.h : c.path ? x.path === c.path : x.text === c.text); if (old) { st.hist.splice(st.hist.indexOf(old), 1); if (c.h) forget(c); }
    st.hist.unshift(old || { id: uid(), col: 'plain', ...c }); id = st.hist[0].id;
  }
  let n = 0; st.hist = st.hist.filter((x, i) => { const ok = i < MAX && !(x.h && ++n > PICS); if (!ok) forget(x); return ok; });
  saveHist(); if (st.out || kept() || st.q !== null) return; const top = ($('.cards')?.scrollTop || 0) < 20; draw(top ? id : undefined);
});
const fail = e => { sfx('fail'); toast(String(e?.message || e)); };
const paste = () => invoke('board_paste').then(add, fail);
async function copy(x, el) { try { await invoke('board_copy', x.path ? { path: x.path } : { text: x.text }); sfx('copy'); const o = Object.assign(document.createElement('div'), { className: 'ok', innerHTML: ic('check') + 'Copied' }); el.append(o); setTimeout(() => o.remove(), 750); } catch (e) { fail(e); } }
const typing = on => invoke('typing', { on });
async function write(x) { st.tab = 'kept'; st.write = x || { text: '' }; st.col = x?.col || 'sand'; await typing(true); draw(); }
function stop() { st.write = null; typing(false); draw(); }
function keep() { const t = $('textarea').value.trim(), w = st.write; if (!t) return stop(); if (w.id) { Object.assign(w, { text: t, col: st.col }); st.write = null; typing(false); sfx('pop'); save(); draw(w.id); } else { st.write = null; typing(false); add([{ k: 'text', text: t, col: st.col }]); } }
// Deleting waits a few seconds, so Undo can bring back the files too.
const list0 = l => l === st.items || l === st.hist ? l : st.hist;
function remove(back, gone) { if (st.gone) { clearTimeout(st.gone.t); st.gone.end(); } const end = () => gone.forEach(forget); st.gone = { back, end, t: setTimeout(() => { end(); st.gone = null; }, 5200) }; sfx('close'); saveBoth(); }
bd.addEventListener('input', e => { if (e.target.id === 'bq') { st.q = e.target.value; $('.cards').innerHTML = inner(); load(bd); requestAnimationFrame(area); } });
bd.addEventListener('click', e => {
  const b = e.target.closest('button'), c = e.target.closest('.cd'), x = c && by(c.dataset.c), d = b?.dataset;
  if (d?.a === 'write') return write(); if (d?.a === 'paste') return paste(); if (d?.a === 'cancel') return stop(); if (d?.a === 'keep') return keep();
  if (d?.t) { if (d.t === st.tab) return; endFind(); if (st.write) { st.write = null; typing(false); } st.tab = d.t; sfx('pop'); save(); return draw(); }
  if (d?.a === 'find') { if (st.q === null) { st.q = ''; typing(true).then(() => draw()); } else { endFind(); draw(); } return sfx('tick'); }
  if (d?.a === 'pause') { PREF.clips = !PREF.clips; store('prefs', { ...PREF }); sfx(PREF.clips ? 'micOn' : 'micOff'); return toast(PREF.clips ? 'Saving what you copy' : 'Paused. Nothing you copy is saved'); }
  if (d?.a === 'clear') { endFind(); const all = st.hist; st.hist = []; remove(() => { st.hist = [...st.hist, ...all]; }, all); return toast('Cleared', true); }
  if (d?.a === 'fold') { endFind(); if (st.write) { st.write = null; typing(false); } st.open = !st.open; sfx(st.open ? 'open' : 'close'); save(); return draw(); }
  if (d?.a === 'undo') { const g = st.gone; if (!g) return; st.gone = null; clearTimeout(g.t); g.back(); st.toast = null; sfx('pop'); saveBoth(); return draw(); }
  if (d?.col) { st.col = d.col; return draw(); }
  if (!x) return;
  if (d && 'p' in d) { st.hist.splice(st.hist.indexOf(x), 1); st.items.unshift(x); sfx('gulp'); saveBoth(); return toast('Moved to Kept'); }
  if (d && 'e' in d) return write(x);
  if (d && 'o' in d) return invoke('act', { kind: 'open', value: x.path || x.text }).catch(fail);
  if (d && 'd' in d) { const l = list(), i = l.indexOf(x); l.splice(i, 1); remove(() => list0(l).splice(i, 0, x), [x]); return toast('Deleted', true); }
  copy(x, c);
});
bd.addEventListener('keydown', e => { if (e.target.id === 'bq') { if (e.key === 'Escape') { endFind(); draw(); } } else if (e.target.matches('textarea')) { if (e.key === 'Escape') stop(); if (e.key === 'Enter' && e.ctrlKey) keep(); } else if (e.key === 'Enter' && e.target.matches('.cd')) e.target.click(); });
bd.addEventListener('pointerdown', e => { if (e.target.closest('[data-grip]') && !e.target.closest('button') && !e.button) invoke('drag_window'); });
/* Out: text and links go as text, pictures and files as files */
bd.addEventListener('dragstart', e => { const x = by(e.target.closest?.('.cd')?.dataset.c); if (!x) return; st.out = x; e.dataTransfer.setData('text/plain', x.text); if (x.k === 'link') e.dataTransfer.setData('text/uri-list', x.text); e.dataTransfer.effectAllowed = 'copy'; sfx('pop'); });
bd.addEventListener('dragend', () => { st.out = null; });
bd.addEventListener('pointerdown', e => {
  const c = e.target.closest('.cd.img,.cd.doc'); if (!c || e.button || e.target.closest('button')) return; const x = by(c.dataset.c), sx = e.clientX, sy = e.clientY;
  const end = () => { removeEventListener('pointermove', mv); removeEventListener('pointerup', end); };
  const mv = m => { if (Math.hypot(m.clientX - sx, m.clientY - sy) < 7) return; end(); st.out = x; sfx('pop'); const k = Object.assign(document.createElement('canvas'), { width: 72, height: 72 }), i = $('img', c); if (i?.naturalWidth) { const s = Math.min(72 / i.naturalWidth, 72 / i.naturalHeight); k.getContext('2d').drawImage(i, 0, 0, i.naturalWidth * s, i.naturalHeight * s); } invoke('drag_out', { path: x.path, icon: k.toDataURL('image/png') }).catch(fail); };
  addEventListener('pointermove', mv); addEventListener('pointerup', end);
});
listen('drag-out', () => { st.out = null; });
/* In: anything another app lets go of */
let depth = 0; const over = on => bd.classList.toggle('drop', on);
addEventListener('dragenter', e => { e.preventDefault(); depth++; if (!st.out) over(true); });
addEventListener('dragover', e => { e.preventDefault(); e.dataTransfer.dropEffect = st.out ? 'none' : 'copy'; });
addEventListener('dragleave', () => { if (--depth <= 0) { depth = 0; over(false); } });
const hex = s => [...new TextEncoder().encode(s)].map(b => b.toString(16).padStart(2, '0')).join('');
addEventListener('drop', async e => {
  e.preventDefault(); depth = 0; over(false); if (st.out) return; const t = e.dataTransfer, files = [...t.files], html = t.getData('text/html'), uri = t.getData('text/uri-list').split('\n').find(l => l && l[0] !== '#')?.trim(), text = t.getData('text/plain');
  try {
    if (files.length) { const out = []; for (const f of files) { if (f.size > 1e8) { fail(`${f.name} is over 100 MB. Use the notch shelf for big files`); continue; } out.push(await invoke('board_save', new Uint8Array(await f.arrayBuffer()), { headers: { name: hex(f.name) } })); } return add(out); }
    const src = html && new DOMParser().parseFromString(html, 'text/html').querySelector('img')?.getAttribute('src');
    if (src?.startsWith('data:image/')) { const b = Uint8Array.from(atob(src.split(',')[1]), c => c.charCodeAt(0)); return add([await invoke('board_save', b, { headers: { name: hex(`Picture.${/image\/(\w+)/.exec(src)[1].replace('jpeg', 'jpg')}`) } })]); }
    if (src?.startsWith('https://') && !(text && !isLink(text))) { try { return add([await invoke('board_fetch', { url: src })]); } catch { /* fall back to the link */ } }
    const v = (text || uri || '').trim(); if (v) add([{ k: 'text', text: v }]); else fail('That cannot be kept here');
  } catch (x) { fail(x); }
});
listen('want', () => { if (!st.shown || !st.open) { st.shown = st.open = true; save(); draw(); } });
listen('board', ({ payload: p }) => { if (p === 'paste') paste(); else { st.shown = !st.shown; sfx(st.shown ? 'summon' : 'close'); save(); draw(); } });
listen('store', ({ payload: p }) => { if (p.key === 'prefs') { const was = PREF.clips; Object.assign(PREF, p.value); applyTheme(); if (was !== PREF.clips) draw(); } });
Promise.all([invoke('store_all'), invoke('clips_load')]).then(([s, h]) => { st.hist = h; Object.assign(PREF, s.prefs); applyTheme(); if (s.board) Object.assign(st, s.board); draw(); });
window.__t = { st, add, paste, mode: () => 'board' };
}
