// What a deck is made of. Used by the deck window and the editor.
const COL = { plain: ['', ''], black: ['#141516', '#fff'], sea: ['#0d6f7c', '#fff'], foam: ['#bfe6e6', '#06282c'], sand: ['#e6d8c1', '#2a2115'], coral: ['#ff5a45', '#fff'], blue: ['#2f5fe0', '#fff'], lime: ['#d3ef6a', '#1c2405'] };
// Marks our own saves, so a window ignores its own echo and nothing else.
const ME = Math.random().toString(36).slice(2), sign = D => { D.by = ME; return D; }, echo = v => v.by === ME;
const uid = () => Math.random().toString(36).slice(2, 9);
const mk = (label, icon, col, t, v) => ({ id: uid(), label, icon, col, t, v });
const ACTIONS = [
  ['Volume', 'volume-2', 'plain', 'dial'], ['Mic', 'mic', 'plain', 'mic'], ['Play', 'play', 'plain', 'media', 'play'], ['Next song', 'skip-forward', 'plain', 'media', 'next'], ['Previous song', 'skip-back', 'plain', 'media', 'prev'],
  ['Snip', 'crop', 'blue', 'keys', 'Win+Shift+S'], ['Timer 25', 'timer', 'foam', 'timer', 25], ['Show desktop', 'monitor', 'sand', 'keys', 'Win+D'], ['Clipboard', 'clipboard', 'sand', 'keys', 'Win+V'], ['Emoji', 'sparkles', 'lime', 'keys', 'Win+.'],
  ['Lock PC', 'lock', 'black', 'lock'], ['Copy', 'copy', 'plain', 'keys', 'Ctrl+C'], ['Paste', 'clipboard', 'plain', 'keys', 'Ctrl+V'], ['Undo', 'undo-2', 'plain', 'keys', 'Ctrl+Z'], ['Redo', 'redo-2', 'plain', 'keys', 'Ctrl+Y'], ['Save', 'save', 'plain', 'keys', 'Ctrl+S'],
];
// The same ideas under the keys a Mac uses.
if (MAC) {
  const own = { Snip: 'Cmd+Shift+5', 'Show desktop': 'F11', Emoji: 'Ctrl+Cmd+Space', Redo: 'Cmd+Shift+Z' };
  for (const a of ACTIONS) { if (a[0] === 'Clipboard') a.splice(0, 5, 'Spotlight', 'search', 'sand', 'keys', 'Cmd+Space'); else if (a[0] === 'Lock PC') a[0] = 'Lock Mac'; else if (a[3] === 'keys') a[4] = own[a[0]] || a[4].replace('Ctrl', 'Cmd'); }
}
const CUSTOM = [['Press keys', 'keyboard', 'plain', 'keys', MAC ? 'Cmd+Shift+S' : 'Ctrl+Shift+S', 'Any shortcut'], ['Several steps', 'layers', 'coral', 'multi', [], 'One press, many actions'], ['Paste text', 'type', 'sea', 'text', 'Thanks, I will look at it today.', 'A saved reply'], ['Website', 'link', 'blue', 'url', 'https://', 'Opens in your browser']];
const SITES = [['YouTube', 'b-youtube', 'https://www.youtube.com'], ['GitHub', 'b-github', 'https://github.com'], ['Notion', 'b-notion', 'https://www.notion.so'], ['Figma', 'b-figma', 'https://www.figma.com'], ['Twitch', 'b-twitch', 'https://www.twitch.tv']];
// Default shortcuts of popular apps, offered once that app is on the deck.
const PACKS = [
  [/chrome|edge|brave|firefox|opera|vivaldi/i, [['New tab', 'plus', 'Ctrl+T'], ['Reopen tab', 'rotate-ccw', 'Ctrl+Shift+T'], ['Find in page', 'search', 'Ctrl+F']]],
  [/photoshop/i, [['New layer', 'layers', 'Ctrl+Shift+N'], ['Free transform', 'maximize', 'Ctrl+T'], ['Export as', 'image', 'Ctrl+Shift+Alt+W'], ['Deselect', 'x', 'Ctrl+D']]],
  [/premiere/i, [['Cut here', 'scissors', 'Ctrl+K'], ['Export', 'video', 'Ctrl+M'], ['Render', 'zap', 'Enter']]],
  [/figma/i, [['Frame', 'crop', 'F'], ['Text', 'type', 'T'], ['Component', 'grid-2x2', 'Ctrl+Alt+K'], ['Export', 'image', 'Ctrl+Shift+E']]],
  [/visual studio code|vscodium|cursor/i, [['Command palette', 'terminal', 'Ctrl+Shift+P'], ['Terminal', 'terminal', 'Ctrl+`'], ['Find in files', 'search', 'Ctrl+Shift+F'], ['Debug', 'bug', 'F5']]],
  [/excel/i, [['Sum', 'plus', 'Alt+='], ['Filter', 'layers', 'Ctrl+Shift+L'], ['Edit cell', 'pencil', 'F2']]],
  [/powerpoint/i, [['Start show', 'play', 'F5'], ['New slide', 'plus', 'Ctrl+M']]],
  [/\bword\b/i, [['Bold', 'type', 'Ctrl+B'], ['Find', 'search', 'Ctrl+F']]],
  [/discord/i, [['Mute', 'mic-off', 'Ctrl+Shift+M'], ['Deafen', 'headphones', 'Ctrl+Shift+D']]],
  [/zoom/i, [['Mute', 'mic-off', 'Alt+A'], ['Camera', 'camera', 'Alt+V']]],
  [/teams/i, [['Mute', 'mic-off', 'Ctrl+Shift+M'], ['Camera', 'camera', 'Ctrl+Shift+O']]],
  [/obs studio/i, []],
];
if (MAC) {
  const own = { Terminal: 'Ctrl+`', Sum: 'Cmd+Shift+T', Filter: 'Cmd+Shift+F', 'Edit cell': 'Ctrl+U', 'Start show': 'Cmd+Shift+Enter', 'New slide': 'Cmd+Shift+N' };
  for (const [app, l] of PACKS) for (const a of l) a[2] = String(app) === '/zoom/i' ? a[2].replace('Alt', 'Cmd+Shift') : own[a[0]] || a[2].replace('Ctrl', 'Cmd');
  PACKS[0][0] = /safari|chrome|edge|brave|firefox|opera|vivaldi/i;
}
const KNOWN = /^(safari|finder|mail|messages|notes|music|system settings|xcode|google chrome|microsoft edge|firefox|brave|spotify|discord|slack|figma|notion|visual studio code|cursor|adobe photoshop.*|adobe premiere.*|adobe illustrator.*|adobe after effects.*|davinci resolve|blender|obs studio|whatsapp|telegram.*|zoom.*|microsoft teams|word|excel|powerpoint|outlook.*|file explorer|terminal|calculator|notepad|snipping tool|photos|vlc.*|steam|canva|capcut)$/i;
const fromApp = a => mk(a.name, '', 'plain', 'app', a.path);
const fromPath = p => mk(p.split(MAC ? '/' : /[\\/]/).filter(Boolean).pop().replace(/\.(lnk|exe|url|app)$/i, ''), '', 'plain', 'file', p);
const hasPic = x => x.t === 'app' || x.t === 'file';
const pics = new Map; // path -> image, or a promise for it
const pic = p => { if (!pics.has(p)) pics.set(p, invoke('thumb', { path: p }).then(s => { pics.set(p, s); return s; }, () => { pics.set(p, ''); return ''; })); return pics.get(p); };
const seen = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) { seen.unobserve(e.target); fill(e.target); } }));
async function fill(img) { const s = await pic(img.dataset.pic); if (s) img.src = s; else img.replaceWith(Object.assign(document.createElement('span'), { className: 'c', innerHTML: ic('file-text') })); }
const load = r => $$('img[data-pic]:not([src])', r).forEach(i => typeof pics.get(i.dataset.pic) === 'string' ? fill(i) : seen.observe(i));
const paintOf = x => { const [a, b] = COL[x.col] || COL.plain; return a ? `--k:${a};--ki:${b};` : ''; };
const face = (x, vol = 0) => x.t === 'dial' ? `<span class="arc"><span class="kn"><i></i></span></span><span class="tx">${esc(x.label)} <b class="num">${Math.round(vol)}</b></span>`
  : `<span class="cap" style="${hasPic(x) ? '' : paintOf(x)}"><span class="im ${hasPic(x) ? '' : 'chip'}">${hasPic(x) ? `<img data-pic="${esc(x.v)}" alt="">` : ic(x.icon)}</span><span class="tx">${esc(x.label)}</span></span>`;
// Portrait keeps `cols` buttons across. Landscape keeps that many rows, and grows sideways.
const PITCH = { s: 83, m: 99, l: 117 };
const across = k => k.dir === 'l' ? clamp(Math.ceil(k.items.length / k.cols), 2, Math.floor(1030 / PITCH[k.size])) : k.cols;
const act = a => mk(...a.slice(0, 5));
// First deck: the apps this person opens most, then the actions everyone uses.
function firstDeck(apps) {
  const top = apps.filter(a => a.uses > 1).sort((a, b) => b.uses - a.uses), fill = apps.filter(a => KNOWN.test(a.name) && !top.includes(a)), pick = n => ACTIONS.find(a => a[0] === n);
  return { list: [{ id: uid(), name: 'Main', cols: 2, size: 'm', items: [...[...top, ...fill].slice(0, 7).map(fromApp), ...['Volume', 'Mic', 'Play', 'Snip', 'Timer 25'].map(n => act(pick(n)))] }], cur: 0 };
}
/* Drag a tile to a new place. onDrop(fromId, toId, x, y) */
function dragTiles(root, onDrop, onLift = () => { }) {
  root.addEventListener('pointerdown', e => {
    const b = e.target.closest('.tile[data-id]'); if (!b || e.button || b.closest('.dl') && !root.dataset.edit) return;
    const x = e.clientX, y = e.clientY; let c, over;
    const mv = m => {
      if (!c) { if (Math.hypot(m.clientX - x, m.clientY - y) < 9) return; const r = b.getBoundingClientRect(); c = b.cloneNode(true); c.classList.add('fly'); c.classList.remove('new', 'sel'); c.style.cssText += `;left:${r.left}px;top:${r.top}px;--s:${r.width}px`; document.body.append(c); b.classList.add('drag'); onLift(); }
      c.style.transform = `translate(${m.clientX - x}px,${m.clientY - y}px) scale(1.08) rotate(${clamp(m.movementX * .5, -6, 6)}deg)`;
      const o = document.elementFromPoint(m.clientX, m.clientY)?.closest?.('.tile[data-id]') || null; if (o !== over) { over?.classList.remove('over'); if (o && o !== b) o.classList.add('over'); over = o; }
    };
    const up = m => {
      removeEventListener('pointermove', mv); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); if (!c) return; c.remove(); b.classList.remove('drag'); over?.classList.remove('over');
      const eat = k => k.stopPropagation(); addEventListener('click', eat, true); setTimeout(() => removeEventListener('click', eat, true), 60);
      if (m.type === 'pointerup' && over && over !== b) onDrop(b.dataset.id, over.dataset.id);
    };
    addEventListener('pointermove', mv); addEventListener('pointerup', up); addEventListener('pointercancel', up);
  });
}
const moveItem = (items, a, b) => { const i = items.findIndex(x => x.id === a), j = items.findIndex(x => x.id === b); items.splice(j, 0, ...items.splice(i, 1)); };
