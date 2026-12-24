{
let step = 0; const did = new Set, sfx = (...a) => emit('sfx', a);
const row = (t, c) => `<div class="srow"><span><b>${t}</b></span>${c}</div>`, keys = s => (MAC && (s = s.replace('Ctrl', 'Control').replace('Alt', 'Option')), `<span style="flex:none">${s.split('+').map(k => `<kbd>${k}</kbd>`).join('')}</span>`);
const TRY = [['notch', 'Open the notch', 'Point at the top middle of your screen, then click'], ['deck', 'Press a key on the deck', 'It floats on the side of your screen'], ['board', 'Drop something on the board', 'Any text, picture, link or file. You can also write a note']];
const STEPS = [
  () => `<button class="logo" aria-label="Start"><img src="logo.svg" alt=""></button><h1>Meet ${NAME}</h1><p>A notch for what is happening, a deck of keys for what you do, and a board for what you want to keep.</p>`,
  () => `<h1>Make it yours</h1><p>Changes show on your screen right away.</p><div class="plate">${row('Notch shape', seg('shape', [['notch', 'Notch'], ['island', 'Island']], PREF.shape))}${row('Notch colour', seg('skin', [['black', 'Black'], ['graphite', 'Graphite'], ['light', 'Light']], PREF.skin))}${row('Deck and board', seg('theme', [['light', 'Light'], ['dark', 'Dark'], ['auto', 'Auto']], PREF.theme))}${row('Sounds', seg('pack', [['soft', 'Soft'], ['glass', 'Glass'], ['mech', 'Mechanical']], PREF.pack))}</div>`,
  () => `<h1>Try it now</h1><p>Each one gets a tick when you have done it.</p><div class="plate">${TRY.map(([k, t, s]) => `<div class="try ${did.has(k) ? 'ok' : ''}"><i>${ic('check')}</i><span><b>${t}</b><small>${s}</small></span></div>`).join('')}</div>`,
  () => `<h1>You're ready</h1><p>These work from any app.</p><div class="plate">${row('Show or hide the deck', keys('Ctrl+Alt+D'))}${row('Open the notch', keys('Ctrl+Alt+N'))}${row('Show or hide the board', keys('Ctrl+Alt+B'))}${row(LOGIN, `<button class="tog ${PREF.auto ? 'on' : ''}" role="switch" aria-checked="${!!PREF.auto}" aria-label="${LOGIN}" id="auto"><i></i></button>`)}</div>`];
function draw(move) {
  const m = $('main'); if (move) { const n = m.cloneNode(); m.replaceWith(n); }
  $('main').innerHTML = STEPS[step]();
  $('footer').innerHTML = `<button class="lnk" id="back" ${step ? '' : 'style="visibility:hidden"'}>Back</button><span aria-label="Step ${step + 1} of ${STEPS.length}">${STEPS.map((_, i) => `<i class="${i <= step ? 'on' : ''}"></i>`).join('')}</span><div><button class="blk" id="next">${['Start', 'Next', 'Next', 'Finish'][step]}</button></div>`;
}
function go(n) { if (n >= STEPS.length) { sfx('done'); return invoke('close_me'); } step = n; sfx(n ? 'summon' : 'close'); draw(true); if (n === 2) emit('want', 1); $('#next').focus({ focusVisible: false }); }
document.addEventListener('click', async e => {
  const b = e.target.closest('button'); if (!b) return; const g = b.parentNode.dataset.g;
  if (b.id === 'next' || b.classList.contains('logo')) return go(step + 1); if (b.id === 'back') return go(step - 1);
  if (g) { PREF[g] = b.dataset.v; store('prefs', { ...PREF }); applyTheme(); draw(); emit('preview', g === 'pack' ? 'done' : 'tick'); }
  if (b.id === 'auto') { try { await invoke('autostart', { on: !PREF.auto }); } catch { return; } PREF.auto = !PREF.auto; store('prefs', { ...PREF }); b.classList.toggle('on', PREF.auto); b.setAttribute('aria-checked', PREF.auto); emit('preview', 'micOn'); }
});
const tick = k => { if (step !== 2 || did.has(k)) return; did.add(k); sfx(did.size === 3 ? 'done' : 'pop'); draw(); };
listen('did', ({ payload: p }) => tick(p)); listen('run', () => tick('deck')); listen('nudge', () => tick('deck'));
invoke('store_all').then(s => { Object.assign(PREF, s.prefs); applyTheme(); draw(true); });
window.__t = { go, mode: () => 'welcome' };
}
