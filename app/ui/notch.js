{
Sound.init();
const play = (...a) => { if (st.cover !== 'full') Sound.play(...a); };
const st = { open: false, tab: 'now', hover: false, near: false, cover: 'none', alert: null, run: null, vol: 0, volShow: false, mic: null, media: null, at: 0, timer: null, shelf: [], batt: null, bright: null, events: [], recent: [], since: 0, undo: null, calErr: '', hud: 'vol' };
const N = $('#notch'), sat = $('#sat'), LAY = ['rest', 'music', 'timer', 'meet', 'vol', 'run', 'alert', 'catch', 'open'];
$('#clip').innerHTML = LAY.map(l => `<div class="layer ${{ rest: 'cmp', music: 'cmp', timer: 'cmp', meet: 'cmp', vol: 'cmp' }[l] || l}" data-l="${l}"></div>`).join('');
const L = Object.fromEntries(LAY.map(l => [l, $(`[data-l=${l}]`)]));
L.catch.innerHTML = `<div>${ic('archive')}Drop to keep it here</div>`;
const w = spring(120, 320, 28, paint), h = spring(0, 320, 28, paint), rad = spring(6, 320, 28, paint), nx = spring(0, 260, 20, paint), ny = spring(0, 320, 24, paint), sw = spring(0, 380, 22, paint, .004);
function paint() {
  const H = Math.max(h.v, 0), W = Math.max(w.v, 30), r = clamp(rad.v, 2, Math.max(2, H));
  N.style.width = W + 'px'; N.style.height = H + 'px'; const isl = PREF.shape === 'island';
  N.style.borderRadius = isl ? `${Math.min(r, H / 2)}px` : `0 0 ${r}px ${r}px`;
  N.style.setProperty('--ear', isl ? 0 : clamp((H - 4) / 26, 0, 1)); N.style.transform = `translate3d(calc(-50% + ${nx.v}px),${ny.v}px,0)`;
  const s = Math.max(0, sw.v); sat.style.transform = `translate(${nx.v + W / 2 + (isl ? 8 : 22) - (1 - s) * 40}px,${ny.v + (isl ? 0 : 4)}px) scale(${s})`;
}
/* The mouse area grows before the shape does and shrinks after it has settled. */
let area = [0, 0];
const target = () => [w.t + 28 + (sw.t ? 90 : 0), h.t + ny.t + 2];
const hit = (W, H) => { area = [W, H]; invoke('hit_area', { area: { x: 390 - W / 2, y: 0, w: W, h: H } }); };
settled = () => { const [W, H] = target(); if (W !== area[0] || H !== area[1]) hit(W, H); };
let mode = '', satArt = '';
function decide() {
  if (st.cover === 'full') return 'hidden'; if (st.open) return 'open'; if (st.near) return 'catch'; if (st.alert) return 'alert'; if (st.run) return 'run'; if (st.volShow) return 'vol';
  if (st.cover === 'max' && PREF.fold && !st.hover) return 'sleep'; if (soon()) return 'meet'; if (st.timer) return 'timer'; if (st.media?.playing) return 'music'; return 'rest';
}
let ready = false;
function sync() {
  if (!ready) return;
  const m = decide(), was = mode; mode = m;
  LAY.forEach(l => { L[l].classList.toggle('on', l === m); L[l].inert = l !== m; });
  let W, H, R; ny.to(PREF.shape === 'island' && m !== 'sleep' && m !== 'hidden' ? 10 : 0);
  if (m === 'hidden') [W, H, R] = [130, 0, 2]; else if (m === 'sleep') [W, H, R] = [130, 5, 4];
  else if (m === 'open') { [W, H, R] = [720, 238, 34]; N.style.setProperty('--ow', '720px'); N.style.setProperty('--oh', '238px'); }
  else { W = Math.max(L[m].offsetWidth, 96); H = L[m].offsetHeight; R = m === 'catch' || m === 'alert' ? 30 : 19; if (st.hover && ['rest', 'music', 'timer', 'meet'].includes(m)) { W += 18; H += 6; } }
  const c = was === 'open' && m !== 'open' ? [420, 38] : m === 'open' ? [320, 28] : m === 'catch' ? [260, 20] : [500, 32];
  w.to(W, ...c); h.to(H, ...c); rad.to(R, ...c); if (m !== 'catch') nx.to(0);
  const two = m === 'timer' && st.media?.playing; if (two && satArt !== st.media.art) { satArt = st.media.art; sat.innerHTML = satArt ? `<img src="${satArt}" alt="">` : ic('music'); }
  sw.to(two ? 1 : 0);
  const [tw, th] = target(); if (tw > area[0] || th > area[1]) hit(Math.max(tw, area[0]), Math.max(th, area[1])); if (!awake.size) settled();
  document.body.classList.toggle('quiet', m === 'hidden' || m === 'sleep');
}
const clock = () => new Date().toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
const pic = m => m?.art ? `<img src="${m.art}" alt="">` : ic('music');
function compact() {
  L.music.innerHTML = `${pic(st.media)}<span class="gap"></span>${st.mic === false ? ic('mic-off') : ''}<span class="eq"><i></i><i></i><i></i><i></i></span>`;
  L.rest.innerHTML = `<span id="clk">${clock()}</span>${st.mic === false ? ic('mic-off') : ''}`;
}
/* Accent colour from the album cover */
let accFor = '';
function accent(src) {
  const fixed = PREF.accent !== 'album'; if (src + PREF.accent === accFor) return; accFor = src + PREF.accent; if (fixed) { N.style.setProperty('--acc', PREF.accent); N.style.setProperty('--glow', PREF.accent); return; } if (!src) return N.style.setProperty('--acc', '#7fd6dc');
  const i = new Image; i.onload = () => {
    const c = Object.assign(document.createElement('canvas'), { width: 24, height: 24 }), x = c.getContext('2d', { willReadFrequently: true }); x.drawImage(i, 0, 0, 24, 24);
    const d = x.getImageData(0, 0, 24, 24).data; let best = [127, 214, 220], top = 0;
    for (let p = 0; p < d.length; p += 4) { const a = Math.max(d[p], d[p + 1], d[p + 2]), b = Math.min(d[p], d[p + 1], d[p + 2]), s = (a - b) * (a > 70 ? 1 : .3); if (s > top) { top = s; best = [d[p], d[p + 1], d[p + 2]]; } }
    if (top < 25) best = [220, 224, 228]; const k = Math.max(1, 205 / Math.max(...best)), v = best.map(q => Math.round(Math.min(255, q * k) * .8 + 51));
    N.style.setProperty('--acc', `rgb(${v})`); N.style.setProperty('--glow', `rgb(${best})`);
  }; i.src = src;
}
const queue = []; let aT;
function tell(icon, title, sub, kind = '', ms = 1900) { queue.push({ icon, title, sub, kind, ms }); if (!st.alert) nextAlert(); }
function nextAlert() {
  clearTimeout(aT); const a = st.alert = queue.shift() || null;
  if (a) { L.alert.className = `layer alert ${a.kind}`; L.alert.innerHTML = `<span class="dot">${a.icon.startsWith('data:') ? `<img src="${a.icon}" alt="">` : ic(a.icon)}</span><span><b>${esc(a.title)}</b><small>${esc(a.sub)}</small></span>`; $('#live').textContent = `${a.title}. ${a.sub}`; aT = setTimeout(nextAlert, queue.length ? 900 : a.ms); }
  sync();
}

/* Open panel */
const pos = () => !st.media ? 0 : clamp(st.media.pos + (st.media.playing ? (performance.now() - st.at) / 1000 : 0), 0, st.media.dur || 1e9);
function panel() {
  L.open.innerHTML = `<div class="ntabs" role="tablist">${[['now', 'Now', 'house'], ['shelf', 'Shelf', 'archive'], ['time', 'Time', 'timer'], ['today', 'Today', 'calendar']].map(([i, t, c]) => `<button role="tab" data-tab="${i}" aria-selected="${st.tab === i}" class="${st.tab === i ? 'on' : ''}">${ic(c)}${t}</button>`).join('')}${st.tab === 'shelf' ? clr('shelf') : ''}<span>${st.batt ? `${st.batt.pct}%${st.batt.ac && st.batt.pct < 100 ? ' charging' : ''} &nbsp; ` : ''}${clock()}</span><button class="gear" data-a="settings" aria-label="Settings">${ic('settings')}</button></div><div class="nbody"></div>`;
  const b = $('.nbody', L.open), m = st.media;
  if (st.tab === 'shelf') { b.innerHTML = st.shelf.length ? `<div class="shelf">${st.shelf.map((f, i) => `<div class="sf" data-s="${i}" style="animation-delay:${i * 35}ms">${f.img ? `<img src="${f.img}" alt="">` : `<span class="doc">${ic('file-text')}</span>`}<span>${esc(f.name)}</span></div>`).join('')}</div>` : `<div class="empty">${ic('archive')}<span>Drag any file to the notch and it waits here.</span></div>`; return; }
  if (st.tab === 'time') { const t = st.timer; b.innerHTML = t ? `<div class="big1"><div><b id="tcard">${mmss(shown())}</b><p>${label()}</p></div><button class="np" data-a="stop">Stop</button></div>` : `<div class="times"><button data-tm="pomo">${ic('coffee')}<b>Pomodoro</b><small>${PREF.focus} min work, ${PREF.rest} min break</small></button><button data-tm="up">${ic('timer')}<b>Stopwatch</b><small>Counts up</small></button><div class="pre">${[5, 10, 25, 60].map(m => `<button data-tm="${m}">${m} min</button>`).join('')}</div></div>`; return; }
  if (st.tab === 'today') { const now = Date.now(), li = st.events.filter(e => e.end > now && new Date(e.start).toDateString() === new Date().toDateString() || e.start < now && e.end > now); b.innerHTML = !PREF.ics ? '<div class="empty"><span>Add your calendar link in Settings<br>to see meetings here.</span><button class="np" data-a="settings">Open settings</button></div>' : st.calErr ? `<div class="empty">${esc(st.calErr)}</div>` : li.length ? `<ul class="rows">${li.map(e => `<li><span class="when">${e.day ? 'All day' : at(e.start)}</span><span class="t"><span>${esc(e.title)}</span></span>${e.join ? `<button class="np" data-j="${st.events.indexOf(e)}">Join</button>` : ''}</li>`).join('')}</ul>` : '<div class="empty">Nothing else today.</div>'; return; }
  const nm = nextMeet(), meet = nm ? `<div class="nc"><span><b class="cut">${esc(nm.title)}</b><small>${inMin(nm)}</small></span>${nm.join ? `<button class="np" data-j="${st.events.indexOf(nm)}">Join</button>` : ''}</div>` : '';
  const micCard = `<div class="nc"><span><b>${st.mic === null ? 'No mic' : st.mic ? 'Mic on' : 'Mic muted'}</b><small>In every app</small></span>${st.mic === null ? '' : `<button class="np" data-a="mic">${st.mic ? 'Mute' : 'Unmute'}</button>`}</div>`;
  const side = `<div class="side"><div class="nc"><span><b id="tcard">${st.timer ? mmss(shown()) : 'Focus'}</b><small>${st.timer ? label() : PREF.focus + ' minutes'}</small></span><button class="np" data-a="timer">${st.timer ? 'Stop' : 'Start'}</button></div>${nm ? `<div class="nc"><span><b class="cut">${esc(nm.title)}</b><small>${inMin(nm)}</small></span>${nm.join ? `<button class="np" data-j="${st.events.indexOf(nm)}">Join</button>` : ''}</div></div>` : `<div class="nc"><span><b>${st.mic === null ? 'No microphone' : st.mic ? 'Microphone on' : 'Microphone muted'}</b><small>In every app</small></span>${st.mic === null ? '' : `<button class="np" data-a="mic">${st.mic ? 'Mute' : 'Unmute'}</button>`}</div></div>`}`;
  b.innerHTML = m ? `<div class="now">${m.art ? `<img src="${m.art}" alt="Album cover">` : `<span class="noart">${ic('music')}</span>`}<div class="trk"><b class="cut">${esc(m.title)}</b><p class="cut">${esc(m.artist)}</p>${m.dur ? `<div class="seek"><span id="p1"></span><input type="range" id="seek" aria-label="Position" min="0" max="${m.dur}" step="any"><span>${mmss(m.dur)}</span></div>` : ''}<div class="ctl"><button class="ico" data-a="prev" aria-label="Previous">${ic('skip-back')}</button><button class="ico big" data-a="play" aria-label="Play or pause">${ic(m.playing ? 'pause' : 'play')}</button><button class="ico" data-a="next" aria-label="Next">${ic('skip-forward')}</button></div></div>${side}</div>`
    : home(`<div class="side">${nm ? meet : `<div class="nc"><span><b>${PREF.ics ? 'All clear' : 'Calendar'}</b><small>${PREF.ics ? 'No more meetings' : 'Not connected'}</small></span>${PREF.ics ? '' : '<button class="np" data-a="settings">Add</button>'}</div>`}${micCard}</div>`);
  prog();
}
// Empties a list in the notch. The files themselves are never touched, and Undo stays for 5 seconds.
const clr = k => st.undo?.k === k || st[k].length ? `<button class="clr" data-c="${k}">${st.undo?.k === k ? 'Undo' : 'Clear'}</button>` : '';
let uT; function wipe(k) {
  clearTimeout(uT); const u = st.undo?.k === k ? st.undo : null;
  if (u) { st[k] = [...st[k], ...u.list.filter(f => !st[k].some(x => x.path === f.path))].slice(0, k === 'recent' ? 3 : undefined); st.since = u.since; st.undo = null; play('pop'); }
  else { st.undo = { k, list: st[k], since: st.since }; st[k] = []; if (k === 'recent') st.since = Date.now(); play('gulp'); uT = setTimeout(() => { st.undo = null; if (st.open) panel(); }, 5000); }
  k === 'shelf' ? keep() : store('recentSince', st.since); panel();
}
// What the notch offers when nothing is playing: files just used, a quick timer, and what is next.
function home(side) {
  const t = st.timer;
  return `<div class="home"><div><h3>Recent files${clr('recent')}</h3>${st.recent.length ? `<div class="rec">${st.recent.map((f, i) => `<button class="rf" data-r="${i}" title="${esc(f.name)}">${f.img ? `<img class="${/\.(png|jpe?g|webp|gif|bmp|mp4|mov)$/i.test(f.name) ? '' : 'f'}" src="${f.img}" alt="">` : `<i>${ic('file-text')}</i>`}<span>${esc(f.name)}</span></button>`).join('')}</div>` : `<div class="empty">${PREF.recent ? 'Files you open will show here.' : 'Turned off in Settings.'}</div>`}</div><div><h3>Timer</h3>${t ? `<div class="big1"><div><b id="tcard">${mmss(shown())}</b><p>${label()}</p></div><button class="np" data-a="stop">Stop</button></div>` : `<div class="pre">${[5, 10, 25, 60].map(m => `<button data-tm="${m}">${m} min</button>`).join('')}</div>`}</div><div><h3>Next</h3>${side}</div></div>`;
}
async function recent() {
  const l = PREF.recent ? await invoke('recent', { since: st.since }).catch(() => []) : [], old = new Map(st.recent.map(f => [f.path, f]));
  if (l.length === st.recent.length && l.every((f, i) => f.path === st.recent[i].path)) return;
  const n = l.map(f => old.get(f.path) || f); for (const f of n) if (f.img === undefined) f.img = await invoke('thumb', { path: f.path }).catch(() => '');
  st.recent = n; const show = () => { if (awake.size) return setTimeout(show, 200); if (st.open && st.tab === 'now' && !st.media) panel(); }; show();
}
let seeking = false;
function prog() { const s = $('#seek'); if (s && !seeking) s.value = pos(); if (s) { s.style.setProperty('--v', s.value / st.media.dur * 100 + '%'); $('#p1').textContent = mmss(+s.value); } if (st.timer && $('#tcard')) $('#tcard').textContent = mmss(shown()); }
function setOpen(o, tab) { if (tab) st.tab = tab; if (o === st.open) { if (o && tab) panel(); return; } play(o ? 'open' : 'close'); if (o) { st.alert = null; queue.length = 0; clearTimeout(aT); panel(); recent(); emit('did', 'notch'); } st.open = o; sync(); }
let away;
N.addEventListener('pointerenter', () => { clearTimeout(away); st.hover = true; sync(); });
const leave = () => { st.hover = false; clearTimeout(away); if (st.open) away = setTimeout(() => setOpen(false), 650); sync(); };
N.addEventListener('pointerleave', leave); listen('mouse-left', leave); // macOS does not always tell the page itself
N.addEventListener('wheel', e => { if (!st.open) nudge(-Math.sign(e.deltaY) * .02); }, { passive: true });
function nudge(d) { const v = clamp(st.vol / 100 + d, 0, 1); if (v === st.vol / 100) { showVol(); play('wall'); w.s += d > 0 ? 500 : -500; w.t += .01; w.to(Math.round(w.t)); return; } st.vol = v * 100; invoke('volume', { value: v }); }
N.addEventListener('click', e => {
  if (!st.open) { if (!st.near) setOpen(true); return; }
  const d = e.target.closest('button')?.dataset; if (!d) return;
  if (d.c) return wipe(d.c);
  if (d.r) { const f = st.recent[d.r]; setOpen(false); invoke('act', { kind: 'open', value: f.path }).then(() => play('done'), x => { play('fail'); tell('x', 'Could not open it', String(x), 'bad'); }); return; }
  if (d.tab) { st.tab = d.tab; play('tick'); panel(); } else if (d.a === 'timer') { st.timer ? stopTimer() : startTimer(PREF.focus); panel(); } else if (d.a === 'stop') { stopTimer(); panel(); } else if (d.a === 'settings') { setOpen(false); invoke('settings'); } else if (d.tm) { play('done'); d.tm === 'up' ? startUp() : d.tm === 'pomo' ? startPomo('work', 1) : startTimer(+d.tm); panel(); } else if (d.j) { const e = st.events[d.j]; setOpen(false); invoke('act', { kind: 'open', value: e.join }).then(() => { play('done'); tell('video', `Joining ${e.title}`, st.mic === false ? 'You are muted' : 'Opening your meeting', 'good'); }); } else if (d.a === 'mic') invoke('mic'); else if (d.a) { play('down'); invoke('media_cmd', { cmd: d.a }); }
});
N.addEventListener('input', e => { if (e.target.id === 'seek') { seeking = true; prog(); } });
N.addEventListener('change', e => { if (e.target.id === 'seek') { seeking = false; st.media.pos = +e.target.value; st.at = performance.now(); invoke('media_cmd', { cmd: 'seek', pos: +e.target.value }); } });

/* Shelf: files are only referenced, never moved */
N.addEventListener('pointerdown', e => {
  const s = e.target.closest('.sf,.rf'); if (!s || e.button) return; const f = s.dataset.s ? st.shelf[s.dataset.s] : st.recent[s.dataset.r], x = e.clientX, y = e.clientY;
  const mv = m => { if (Math.hypot(m.clientX - x, m.clientY - y) < 6) return; stop(); play('pop'); st.out = f; const c = Object.assign(document.createElement('canvas'), { width: 72, height: 72 }), i = $('img', s); if (i) { const k = Math.min(72 / i.naturalWidth, 72 / i.naturalHeight); c.getContext('2d').drawImage(i, 0, 0, i.naturalWidth * k, i.naturalHeight * k); } invoke('drag_out', { path: f.path, icon: c.toDataURL('image/png') }); };
  const stop = () => { removeEventListener('pointermove', mv); removeEventListener('pointerup', stop); }; addEventListener('pointermove', mv); addEventListener('pointerup', stop);
});
listen('drag-out', ({ payload: p }) => { if (!st.out) return; st.out = null; st.hover = false; /* the drag swallowed the leave event */ if (p.ok) { st.shelf = st.shelf.filter(f => f.path !== p.path); keep(); play('pop'); } if (st.open) { panel(); clearTimeout(away); away = setTimeout(() => { if (!st.hover) setOpen(false); }, 700); } });
T.webview.getCurrentWebview().onDragDropEvent(({ payload: p }) => {
  if (st.out) return;
  if (p.type === 'enter' || p.type === 'over') { if (!st.near) { st.near = true; st.open = false; play('hover'); sync(); } nx.to(clamp((p.position.x / devicePixelRatio - 390) * .16, -34, 34)); }
  else if (p.type === 'leave') { st.near = false; sync(); }
  else if (p.type === 'drop') { st.near = false; take(p.paths); }
});
const keep = () => store('shelf', st.shelf.map(f => f.path));
const pics = async () => { for (const f of st.shelf) if (f.img === undefined) f.img = await invoke('thumb', { path: f.path }).catch(() => ''); if (st.open && st.tab === 'shelf') panel(); };
async function take(paths) {
  const add = paths.filter(p => !st.shelf.some(f => f.path === p)); if (!paths.length) return sync();
  play('gulp'); h.s += 700; w.s -= 500;
  st.shelf.unshift(...add.map(path => ({ path, name: path.split(MAC ? '/' : /[\\/]/).pop() })));
  tell('archive', add.length ? 'Kept in your shelf' : 'Already in your shelf', `${st.shelf.length} ${st.shelf.length === 1 ? 'file' : 'files'}`, 'good', 1700);
  if (add.length) keep(); await pics();
}

/* Timer */
const left = () => Math.max(0, Math.ceil((st.timer.end - Date.now()) / 1000));
const shown = () => st.timer.kind === 'up' ? Math.floor((Date.now() - st.timer.start) / 1000) : left();
const label = () => ({ up: 'Stopwatch', work: `Work, round ${st.timer.round}`, rest: 'Break' })[st.timer.kind] || 'Timer running';
const startUp = () => setTimer({ kind: 'up', all: 0, start: Date.now(), end: 0 });
const startPomo = (kind, round) => { const m = kind === 'work' ? PREF.focus : PREF.rest; setTimer({ kind, round, all: m * 60, end: Date.now() + m * 6e4 }); };
const startTimer = m => setTimer({ kind: 'down', all: m * 60, end: Date.now() + m * 6e4 });
function setTimer(t) { st.timer = t; store('timer', t); L.timer.innerHTML = '<span class="ring" id="tring"></span><span class="gap" style="width:44px"></span><span id="tleft"></span>'; tickTimer(); emit('timer', st.timer.end); sync(); }
function stopTimer() { st.timer = null; store('timer', null); play('close'); emit('timer', 0); sync(); }
function tickTimer() { $('#tleft').textContent = mmss(shown()); $('#tring').style.setProperty('--p', st.timer.kind === 'up' ? shown() % 60 / 60 : left() / st.timer.all); }
setInterval(() => {
  if (st.timer) {
    if (st.timer.kind === 'up' || left()) tickTimer();
    else {
      const t = st.timer, late = Date.now() - t.end > 6e4; st.timer = null; store('timer', null); emit('timer', 0);
      if (late) tell('timer', 'Timer finished while you were away', at(t.end)); else {
        play('bell');
        if (t.kind === 'work') { startPomo('rest', t.round); tell('coffee', 'Take a break', `${PREF.rest} minutes`, 'good', 4000); } else if (t.kind === 'rest') { startPomo('work', t.round + 1); tell('timer', 'Back to work', `Round ${t.round + 1}`, 'good', 4000); }
        else tell('timer', 'Time is up', `${t.all / 60} minutes done`, 'good', 4000);
      }
      if (st.open) panel();
    }
  }
  meetTick();
  if (st.open) prog(); const c = $('#clk'), t = clock(); if (c && c.textContent !== t) c.textContent = t;
}, 1000);

/* News from the system */
const at = t => new Date(t).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
const nextMeet = () => st.events.find(e => !e.day && e.end > Date.now() && e.start - Date.now() < 432e5 && Date.now() - e.start < 6e5);
const inMin = e => { const m = Math.ceil((e.start - Date.now()) / 6e4); return m <= 0 ? 'Now' : m < 60 ? `In ${m} min` : `At ${at(e.start)}`; };
const soon = () => { const e = nextMeet(); return e && e.start - Date.now() < 3e5 ? e : null; };
let told = new Set, meetTxt = '';
function meetTick() {
  const e = soon(), t = e ? e.title + inMin(e) : ''; if (t === meetTxt) return; meetTxt = t;
  if (e) { L.meet.innerHTML = `${ic('calendar')}<span class="cut" style="max-width:150px">${esc(e.title)}</span><span class="gap" style="width:8px"></span><span>${inMin(e)}</span>`; const id = e.title + e.start; if (!told.has(id)) { told.add(id); play('bell'); tell('calendar', e.title, e.join ? `${inMin(e)}. Open the notch to join` : inMin(e), '', 4000); } }
  sync();
}
async function calendar() {
  if (!PREF.ics) { st.events = []; st.calErr = ''; return meetTick(); }
  try { st.events = await Cal.read(await invoke('calendar', { url: PREF.ics })); st.calErr = ''; } catch (e) { st.calErr = String(e?.message || e); }
  emit('calendar-state', { n: st.events.length, err: st.calErr }); meetTick(); if (st.open && !awake.size) panel();
}
setInterval(calendar, 6e5);
listen('brightness', ({ payload: p }) => { const first = st.bright === null; if (st.bright === p) return; st.bright = p; if (!first) showVol('sun', p); });
listen('battery', ({ payload: p }) => {
  const o = st.batt; st.batt = p; if (!p || !o) return;
  if (p.ac !== o.ac) { play(p.ac ? 'done' : 'close'); tell(p.ac ? 'battery-charging' : 'zap', p.ac ? 'Charging' : 'On battery', `${p.pct}%`, p.ac ? 'good' : '', 2000); }
  for (const x of [20, 10]) if (!p.ac && o.pct > x && p.pct <= x) { play('fail'); tell('battery-charging', 'Battery is low', `${p.pct}% left. Plug in soon`, 'bad', 4000); }
  if (p.ac && o.pct < 100 && p.pct === 100) tell('battery-charging', 'Fully charged', 'You can unplug', 'good', 2500);
});
let vT; function showVol(icon = st.vol ? 'volume-2' : 'volume-x', val = st.vol) {
  if (!$('.volb')) L.vol.innerHTML = '<span id="vi"></span><span class="volb"><i></i></span><span id="vn" style="width:26px;text-align:right"></span>';
  $('#vi').innerHTML = ic(icon); $('.volb i').style.transform = `scaleX(${val / 100})`; $('#vn').textContent = Math.round(val);
  st.volShow = true; clearTimeout(vT); vT = setTimeout(() => { st.volShow = false; sync(); }, 1300); sync();
}
listen('audio', ({ payload: p }) => { st.vol = p.vol; const mc = p.micChanged && p.mic !== null; st.mic = p.mic; compact(); if (p.volChanged) { play('tick'); showVol(); } if (mc) { play(p.mic ? 'micOn' : 'micOff'); if (!st.open) tell(p.mic ? 'mic' : 'mic-off', p.mic ? 'Microphone on' : 'Microphone muted', 'In every app', p.mic ? 'good' : 'bad', 1500); } if (st.open && mc) panel(); sync(); });
listen('no-vol', () => { play('fail'); tell('volume-x', 'This screen sets its own volume', 'Use the buttons on the monitor', 'bad'); });
listen('no-mic', () => { play('fail'); tell('mic-off', 'No microphone found', 'Plug one in and try again', 'bad'); });
listen('media', ({ payload: p }) => {
  const o = st.media, same = o && p && o.title === p.title && o.playing === p.playing && o.art === p.art && o.dur === p.dur; st.media = p; st.at = performance.now(); N.classList.toggle('play', !!p?.playing);
  if (same) { if (st.open) prog(); return; } accent(p?.art || ''); compact(); if (st.open && st.tab === 'now') panel(); sync();
});
listen('cover', ({ payload: p }) => { st.cover = p; if (p === 'full') st.open = false; sync(); });
listen('toggle-notch', () => setOpen(!st.open));
listen('sfx', ({ payload: p }) => play(...[p].flat()));
listen('nudge', ({ payload: p }) => nudge(p));

/* Actions sent by the deck */
let runId = 0;
listen('run', async ({ payload: { i, key } }) => {
  const one = async s => { if (s.t === 'timer') { startTimer(s.v); return; } if (s.t === 'media') return invoke('media_cmd', { cmd: s.v }); if (s.t === 'mic') return invoke('mic'); if (s.t === 'wait') return new Promise(r => setTimeout(r, s.v * 1000)); return invoke('act', { kind: ['app', 'file', 'url'].includes(s.t) ? 'open' : s.t, value: String(s.v ?? '') }); };
  if (st.run) { const same = st.run === i; runId++; emit('run-state', { i: st.run, p: null }); st.run = null; if (same) { play('close'); tell('x', `${key.label} cancelled`, 'Nothing else will run', '', 1400); return; } }
  if (key.t !== 'multi') { try { if (key.t === 'timer' && st.timer) return stopTimer(); if (key.t === 'text') play('copy'); await one(key); if (['open', 'app', 'file', 'url'].includes(key.t)) { play('done'); tell(key.pic || key.icon || 'rocket', `Opening ${key.label}`, 'From your deck'); } if (key.t === 'keys') tell(key.icon, key.label, key.v.replaceAll('+', ' + '), '', 1100); } catch (e) { play('fail'); emit('run-state', { i, fail: true }); tell('x', `${key.label} did not work`, String(e), 'bad', 3200); } return; }
  if (!key.v.length) { play('fail'); return tell('layers', 'No steps yet', 'Right-click the button to add some', 'bad'); }
  const me = ++runId; st.run = i;
  for (const [n, s] of key.v.entries()) {
    if (me !== runId) return;
    L.run.innerHTML = `<span class="ring" style="--p:${(n + 1) / key.v.length}"></span><span>${esc(s.n)}</span><small>${n + 1} of ${key.v.length}</small>`; play('step', n); emit('run-state', { i, p: (n + 1) / key.v.length }); sync();
    try { await one(s); } catch (e) { st.run = null; runId++; play('fail'); emit('run-state', { i, p: null, fail: true }); tell('x', String(e), `Stopped at step ${n + 1} of ${key.v.length}`, 'bad', 3200); return; }
    await new Promise(r => setTimeout(r, 700));
  }
  if (me !== runId) return; st.run = null; emit('run-state', { i, p: null }); play('done'); tell('check', `${key.label} finished`, `${key.v.length} steps done`, 'good');
});
function prefs(p) { const old = { ...PREF }; Object.assign(PREF, p); applyTheme(); Sound.set('pack', PREF.pack); Sound.set('vol', PREF.sound); accent(st.media?.art || ''); if (old.ics !== PREF.ics) calendar(); if (old.recent !== PREF.recent) recent(); paint(); sync(); }
listen('store', ({ payload: p }) => { if (p.key === 'prefs') prefs(p.value); });
listen('preview', ({ payload: p }) => play(p));
// Appear once, when everything is ready, instead of animating while the page is still loading.
(async () => {
  const [s, c] = await Promise.all([invoke('store_all'), invoke('cover_now'), document.fonts.ready]);
  invoke('note', { line: 'notch ready' }); st.cover = c; invoke('battery').then(b => { st.batt = b; compact(); }); prefs(s.prefs); st.shelf = (s.shelf || []).map(path => ({ path, name: path.split(MAC ? '/' : /[\\/]/).pop() }));
  st.since = s.recentSince || 0; if (s.timer) setTimer(s.timer);
  compact(); panel(); await new Promise(r => setTimeout(r, 250)); requestAnimationFrame(() => requestAnimationFrame(() => { ready = true; sync(); }));
  setTimeout(() => { invoke('hello'); pics(); recent(); if (!s.welcomed) { store('welcomed', true); invoke('welcome'); } }, 900);
})();
window.__t = { st, awake, setOpen, take, area: () => area, mode: () => mode };
}
