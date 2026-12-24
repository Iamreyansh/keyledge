// Shared by both windows.
const T = window.__TAURI__, invoke = T.core.invoke, listen = T.event.listen, emit = T.event.emit;
const $ = (q, r = document) => r.querySelector(q), $$ = (q, r = document) => [...r.querySelectorAll(q)];
const esc = s => String(s).replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`);
const ic = n => `<svg viewBox="0 0 24 24" aria-hidden="true"${n.startsWith('b-') ? ' class="b"' : ''}>${ICONS[n] || ICONS.zap}</svg>`;
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const mmss = s => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
const RM = matchMedia('(prefers-reduced-motion:reduce)');
addEventListener('contextmenu', e => { if (!e.target.closest('input')) e.preventDefault(); });
const NAME = 'Keyledge', MAC = /Mac/.test(navigator.platform), LOGIN = MAC ? 'Open at login' : 'Start with Windows', HERE = MAC ? 'this Mac' : 'this PC';
document.documentElement.classList.toggle('mac', MAC);
// Settings shared by every window.
const PREF = { shape: 'notch', skin: 'black', accent: 'album', theme: 'light', pack: 'soft', sound: .4, screen: 'main', fold: true, auto: false, ics: '', focus: 25, rest: 5, recent: !MAC, clips: true };
const SYS = matchMedia('(prefers-color-scheme:dark)');
function applyTheme() { document.documentElement.dataset.theme = PREF.theme === 'auto' ? (SYS.matches ? 'dark' : 'light') : PREF.theme; document.documentElement.dataset.skin = PREF.skin; if (document.body.classList.contains('win')) invoke('tint', { dark: document.documentElement.dataset.theme === 'dark' }); }
SYS.addEventListener('change', applyTheme);
const store = (key, value) => invoke('store_set', { key, value }).catch(e => invoke('note', { line: 'store ' + e }));
const seg = (id, o, v) => `<div class="seg" role="group" data-g="${id}">${o.map(([a, b]) => `<button data-v="${a}" aria-pressed="${String(a) === String(v)}" class="${String(a) === String(v) ? 'on' : ''}">${b}</button>`).join('')}</div>`;

const awake = new Set; let last = 0, raf = 0, run0 = 0; const gaps = [];
function frame(now) {
  if (last && now > last) gaps.push(now - last);
  const dt = Math.min((now - last) / 1000 || 0, .034); last = now;
  const fns = new Set;
  for (const s of awake) {
    for (let t = dt; t > 0; t -= 1 / 480) { const h = Math.min(t, 1 / 480); s.s += (-s.k * (s.v - s.t) - s.c * s.s) * h; s.v += s.s * h; }
    if (Math.abs(s.s) < s.e * 8 && Math.abs(s.t - s.v) < s.e) { s.v = s.t; s.s = 0; awake.delete(s); }
    fns.add(s.fn);
  }
  fns.forEach(f => f());
  if (awake.size) raf = requestAnimationFrame(frame);
  else { raf = 0; perf(); settled?.(); }
}
let settled = null;
// Smoothness of each animation, written to the test log.
function perf() {
  const g = gaps.splice(0).slice(1); if (g.length < 8) return;
  const mid = [...g].sort((a, b) => a - b)[g.length >> 1], late = g.filter(x => x > mid * 1.5).length;
  invoke('note', { line: `anim ${document.title} ${window.__t?.mode?.() || ''} frames=${g.length} hz=${(1000 / mid).toFixed(0)} late=${late} worst=${Math.max(...g).toFixed(1)}ms` });
}
const spring = (v, k, c, fn, e = .05) => ({ v, t: v, s: 0, k, c, fn, e,
  to(t, k, c) { if (k) { this.k = k; this.c = c; } if (this.t === t && !awake.has(this)) return; this.t = t; if (RM.matches) return this.set(t); awake.add(this); if (!raf) { last = 0; raf = requestAnimationFrame(frame); } },
  set(t) { this.v = this.t = t; this.s = 0; awake.delete(this); this.fn(); } });
