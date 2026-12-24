{
const sfx = (...a) => emit('sfx', a);
let D, apps = null, tab = 'sug', q = '', sel = '', undo = [], redo = [], soft = '', lib = [];
const cur = () => D.list[D.cur] || D.list[0], item = () => cur().items.find(x => x.id === sel);
let sT; const save = () => { clearTimeout(sT); sT = setTimeout(() => { store('decks', sign(D)); }, 120); };
function edit(fn, tag = '') { if (!tag || tag !== soft) undo.push(JSON.stringify(D)); soft = tag; redo = []; fn(); save(); }
/* Library */
const has = x => cur().items.some(i => i.t === x.t && i.v === x.v && (hasPic(x) || i.label === x.label));
function groups() {
  const m = s => s.toLowerCase().includes(q), A = apps || [], app = a => ({ x: fromApp(a), sub: '' }), acts = ACTIONS.map(a => ({ x: act(a), sub: a[3] === 'keys' ? a[4].replaceAll('+', ' + ') : '' }));
  if (q) return [['Apps', A.filter(a => m(a.name)).sort((a, b) => b.uses - a.uses).slice(0, 60).map(app)], ['Actions', [...acts, ...CUSTOM.map(c => ({ x: act(c), sub: c[5] }))].filter(o => m(o.x.label))], ['Websites', SITES.filter(s => m(s[0])).map(s => ({ x: mk(s[0], s[1], 'black', 'url', s[2]), sub: '' }))]];
  if (tab === 'apps') return [[apps ? `${A.length} apps on ${HERE}` : 'Looking for your apps', A.map(app)]];
  if (tab === 'act') return [['Make your own', CUSTOM.map(c => ({ x: act(c), sub: c[5] }))], ['Ready to use', acts], ['Websites', SITES.map(s => ({ x: mk(s[0], s[1], 'black', 'url', s[2]), sub: '' }))]];
  const on = a => cur().items.some(i => i.v === a.path), used = A.filter(a => a.uses > 1 && !on(a)).sort((a, b) => b.uses - a.uses).slice(0, 8), pop = A.filter(a => KNOWN.test(a.name) && !on(a) && !used.includes(a)).slice(0, 6), out = [];
  for (const i of cur().items.filter(i => i.t === 'app').slice(0, 12)) { const p = PACKS.find(p => p[0].test(i.label)); if (p?.[1].length && !out.some(g => g[2] === p)) out.push([`For ${i.label}`, p[1].map(s => ({ x: mk(s[0], s[1], 'plain', 'keys', s[2]), sub: s[2].replaceAll('+', ' + ') })).filter(o => !has(o.x)), p]); }
  return [['You open these most', used.map(app)], ['Handy actions', acts.filter(o => !has(o.x)).slice(0, 6)], ...out.slice(0, 3), ['Popular apps you have', pop.map(app)]];
}
function drawLib(all) {
  const p = $('#lib'); if (all) p.innerHTML = `<input class="inp" id="q" placeholder="Search apps and actions" aria-label="Search apps and actions" autocomplete="off"><div style="margin-top:10px">${seg('tab', [['sug', 'Suggested'], ['apps', 'Your apps'], ['act', 'Actions']], tab)}</div><div class="lst"></div>`;
  lib = []; $('.lst', p).innerHTML = groups().filter(g => g[1].length).map(g => `<h3>${esc(g[0])}</h3>${g[1].map(o => { const n = lib.push(o.x) - 1, h = has(o.x); return `<button class="it ${h ? 'has' : ''}" data-l="${n}" aria-label="Add ${esc(o.x.label)}">${hasPic(o.x) ? `<img data-pic="${esc(o.x.v)}" alt="">` : `<span class="c" style="${paintOf(o.x)}">${ic(o.x.icon)}</span>`}<span>${esc(o.x.label)}${o.sub ? `<small>${esc(o.sub)}</small>` : ''}</span>${ic(h ? 'check' : 'plus')}</button>`; }).join('')}`).join('') || `<h3>${q ? 'Nothing found' : 'Looking for your apps'}</h3>`; load(p);
}
/* Preview */
function drawStage(fresh) {
  const k = cur();
  $('header').innerHTML = `<div class="names" style="margin-right:auto">${D.list.map((d, i) => `<button data-d="${i}" class="${i === D.cur ? 'on' : ''}">${esc(d.name)}</button>`).join('')}</div><button class="ico" id="nd" aria-label="New deck" title="New deck">${ic('plus')}</button><button class="ico" id="un" aria-label="Undo" title="Undo" ${undo.length ? '' : 'disabled'}>${ic('undo-2')}</button><button class="ico" id="re" aria-label="Redo" title="Redo" ${redo.length ? '' : 'disabled'}>${ic('redo-2')}</button>`;
  const wide = across(k), room = $('.stage').clientWidth - 60;
  $('.stage').innerHTML = `<div class="grid ${k.size}" data-edit="1" style="--cols:${wide};zoom:${Math.min(1, room / (wide * PITCH[k.size] + 25)).toFixed(3)}">${k.items.map((x, i) => `<button class="tile ${x.t === 'dial' ? 'dl' : ''} ${x.id === sel ? 'sel' : ''} ${x.id === fresh ? 'new' : ''}" data-id="${x.id}" style="--v:60">${face(x, 60)}</button>`).join('') || `<p class="hint" style="grid-column:1/-1">Click anything on the left to add it.</p>`}</div><p class="hint">Drag to rearrange. You can also drop apps, files and folders straight onto the deck.</p>`; load($('.stage'));
}
const KINDS = { url: 'Website', keys: 'Press keys', text: 'Paste text', timer: 'Start timer', wait: 'Wait' };
function drawInsp() {
  const x = item(), p = $('#insp');
  if (!x) { p.innerHTML = `<label class="lab" for="dn">Deck name</label><input class="inp" id="dn" maxlength="18" value="${esc(cur().name)}"><b class="lab">Direction</b>${seg('dir', [['p', 'Portrait'], ['l', 'Landscape']], cur().dir || 'p')}<b class="lab">${cur().dir === 'l' ? 'Rows' : 'Columns'}</b>${seg('cols', [1, 2, 3, 4, 5, 6].map(n => [n, n]), cur().cols)}<b class="lab">Key size</b>${seg('size', [['s', 'Small'], ['m', 'Medium'], ['l', 'Large']], cur().size)}<p class="hint" style="text-align:left;margin-top:16px">Click a key to change its name, colour or what it does.</p>${D.list.length > 1 ? `<button class="lnk" id="dd" style="color:light-dark(#c22f1c,#ff8a7a);margin-top:auto">${ic('trash-2')}Delete this deck</button>` : ''}`; return; }
  const V = { keys: 'Keys to press', text: 'Text to paste', url: 'Web address', timer: 'Minutes' }[x.t];
  p.innerHTML = `<button class="lnk" id="bk">${ic('undo-2')}Deck settings</button><div class="prev grid l" style="display:grid"><div class="tile ${x.t === 'dial' ? 'dl' : ''}" id="pv" style="--v:60">${face(x, 60)}</div></div><label class="lab" for="il">Name</label><input class="inp" id="il" maxlength="24" value="${esc(x.label)}">${V ? `<label class="lab" for="iv">${V}</label><input class="inp" id="iv" value="${esc(x.v)}">${x.t === 'keys' ? '<button class="lnk" id="rec">Record the keys instead</button>' : ''}` : ''}${x.t === 'multi' ? `<b class="lab">Steps</b><div>${x.v.map((s, i) => `<div class="stp">${s.t === 'app' ? `<div class="it" style="min-height:38px;padding:0"><img data-pic="${esc(s.v)}" alt=""><span>${esc(s.n)}</span></div>` : `<input class="inp" data-si="${i}" aria-label="${KINDS[s.t]}" title="${KINDS[s.t]}" value="${esc(s.v)}">`}<button class="ico" data-sx="${i}" aria-label="Remove step">${ic('x')}</button></div>`).join('')}</div><select class="inp" id="sadd" aria-label="Add a step"><option value="">Add a step</option>${Object.entries(KINDS).map(([k, t]) => `<option value="${k}">${t}</option>`).join('')}<optgroup label="Open an app">${(apps || []).map((a, i) => `<option value="app:${i}">${esc(a.name)}</option>`).join('')}</optgroup></select>` : ''}
  ${hasPic(x) || x.t === 'dial' ? '' : `<b class="lab">Colour</b><div class="sw">${Object.entries(COL).map(([c, [a]]) => `<button data-col="${c}" aria-label="${c}" class="${x.col === c ? 'on' : ''}" style="background:${a || '#eceef0'}"></button>`).join('')}</div><b class="lab">Icon</b><div class="ics" style="grid-template-columns:repeat(6,1fr)">${Object.keys(ICONS).map(n => `<button data-ic="${n}" aria-label="${n.replace('b-', '')}" class="${x.icon === n ? 'on' : ''}">${ic(n)}</button>`).join('')}</div>`}<button class="lnk" id="del" style="color:light-dark(#c22f1c,#ff8a7a);margin-top:14px">${ic('trash-2')}Remove from deck</button>`; load(p);
}
const all = f => { drawStage(f); drawInsp(); drawLib(); };
const STEP = { url: 'https://', keys: MAC ? 'Cmd+S' : 'Ctrl+S', text: 'Hello', timer: 25, wait: 2 };
const named = s => ({ ...s, n: s.t === 'app' ? s.n : ({ url: `Open ${String(s.v).replace(/^https?:\/\/(www\.)?/, '').split('/')[0] || 'website'}`, keys: `Press ${s.v}`, text: 'Paste text', timer: `Start ${s.v} minute timer`, wait: `Wait ${s.v} seconds` })[s.t] });
document.addEventListener('click', e => {
  const b = e.target.closest('button'); if (!b) { if (e.target.closest('.stage') && sel) { sel = ''; all(); } return; } const d = b.dataset, x = item();
  if (d.v && b.parentNode.dataset.g) { const g = b.parentNode.dataset.g; sfx('tick'); if (g === 'tab') { tab = d.v; q = ''; $('#q').value = ''; $$('[data-g=tab] button').forEach(z => z.classList.toggle('on', z === b)); $('#lib').scrollTop = 0; return drawLib(); } edit(() => { cur()[g] = g === 'cols' ? +d.v : d.v; }); drawStage(); return drawInsp(); }
  if (d.l) { const n = { ...structuredClone(lib[d.l]), id: uid() }; if (cur().items.length >= 60) return sfx('fail'); edit(() => cur().items.push(n)); const own = CUSTOM.some(c => c[0] === n.label); sel = own ? n.id : ''; sfx('pop'); return all(n.id); }
  if (d.id) { sel = sel === d.id ? '' : d.id; sfx('down'); drawStage(); return drawInsp(); }
  if (d.d) { edit(() => { D.cur = +d.d; }); sel = ''; sfx('pop'); return all(); }
  if (b.id === 'bk') { sel = ''; sfx('close'); return all(); }
  if (b.id === 'nd') { edit(() => { D.list.push({ id: uid(), name: `Deck ${D.list.length + 1}`, cols: 2, size: 'm', items: [] }); D.cur = D.list.length - 1; }); sel = ''; sfx('summon'); all(); $('#dn').select(); return; }
  if (b.id === 'dd') { edit(() => { D.list.splice(D.cur, 1); D.cur = Math.max(0, D.cur - 1); }); sfx('gulp'); return all(); }
  if (b.id === 'un' || b.id === 're') { const [a, z] = b.id === 'un' ? [undo, redo] : [redo, undo]; z.push(JSON.stringify(D)); D = JSON.parse(a.pop()); soft = ''; save(); sfx('pop'); return all(); }
  if (b.id === 'del') { edit(() => cur().items.splice(cur().items.indexOf(x), 1)); sel = ''; sfx('gulp'); return all(); }
  if (b.id === 'rec') { b.textContent = 'Press your keys now'; b.dataset.on = 1; return b.focus(); }
  if (d.col) { edit(() => { x.col = d.col; }); sfx('tick'); drawStage(); return drawInsp(); }
  if (d.ic) { const t = $('.ics').scrollTop; edit(() => { x.icon = d.ic; }); sfx('tick'); drawStage(); drawInsp(); $('.ics').scrollTop = t; return; }
  if (d.sx) { edit(() => x.v.splice(d.sx, 1)); sfx('close'); return drawInsp(); }
});
document.addEventListener('input', e => {
  const t = e.target, x = item(); if (t.id === 'q') { q = t.value.trim().toLowerCase(); return drawLib(); } if (t.tagName === 'SELECT') return;
  edit(() => { if (t.id === 'dn') cur().name = t.value || 'Deck'; if (t.id === 'il') x.label = t.value; if (t.id === 'iv') x.v = x.t === 'timer' ? clamp(+t.value || 1, 1, 600) : t.value; if (t.dataset.si) { const s = x.v[t.dataset.si]; s.v = ['timer', 'wait'].includes(s.t) ? clamp(+t.value || 1, 1, 600) : t.value; Object.assign(s, named(s)); } }, sel + t.id + (t.dataset.si || '')); drawStage(); if (x) { $('#pv').innerHTML = face(x, 60); load($('#pv')); }
});
document.addEventListener('change', e => {
  const t = e.target, x = item(); if (t.id === 'iv' && x?.t === 'url' && t.value && !/^https?:\/\//i.test(t.value)) { edit(() => { x.v = 'https://' + t.value.replace(/^[a-z]+:\/*/i, ''); }); drawInsp(); }
  if (t.id === 'sadd' && t.value) { const v = t.value; edit(() => x.v.push(v.startsWith('app:') ? { t: 'app', v: apps[+v.slice(4)].path, n: apps[+v.slice(4)].name } : named({ t: v, v: STEP[v] }))); sfx('pop'); drawInsp(); }
});
document.addEventListener('keydown', e => {
  const r = $('#rec'); if (r?.dataset.on) { e.preventDefault(); if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return; const n = { ' ': 'Space', ArrowLeft: 'Left', ArrowRight: 'Right', ArrowUp: 'Up', ArrowDown: 'Down', Escape: 'Esc' }[e.key] || (/^(Key|Digit)/.test(e.code) ? e.code.replace(/Key|Digit/, '') : { Backquote: '`', Minus: '-', Equal: '=', BracketLeft: '[', BracketRight: ']', Semicolon: ';', Quote: "'", Comma: ',', Period: '.', Slash: '/', Backslash: '\\' }[e.code] || e.key); edit(() => { item().v = [e.ctrlKey && 'Ctrl', e.metaKey && (MAC ? 'Cmd' : 'Win'), e.shiftKey && 'Shift', e.altKey && 'Alt', n].filter(Boolean).join('+'); }); sfx('done'); return drawInsp(); }
  if (e.target.matches('input,select')) return; const cmd = MAC ? e.metaKey : e.ctrlKey, k = e.key.toLowerCase(); if (cmd && k === 'z') $(e.shiftKey ? '#re' : '#un').click(); if (cmd && k === 'y') $('#re').click(); if ((k === 'delete' || MAC && k === 'backspace') && sel) $('#del').click();
});
addEventListener('resize', () => { if (D) drawStage(); });
dragTiles($('.stage'), (a, b) => { edit(() => moveItem(cur().items, a, b)); sfx('down'); drawStage(a); }, () => sfx('pop')); $('.stage').dataset.edit = 1;
listen('select', ({ payload: p }) => { if (p) { sel = p; all(); } });
listen('store', ({ payload: p }) => { if (p.key === 'prefs') { Object.assign(PREF, p.value); applyTheme(); } if (p.key === 'decks' && !echo(p.value)) { D = p.value; all(); } });
(async () => { const s = await invoke('store_all'); Object.assign(PREF, s.prefs); applyTheme(); D = s.decks; sel = location.hash.slice(1); if (!item()) sel = ''; drawLib(true); all(); apps = await invoke('apps').catch(() => []); drawLib(); if (item()?.t === 'multi') drawInsp(); $('#q').focus(); })();
window.__t = { get D() { return D; }, get apps() { return apps; }, mode: () => 'editor' };
}
