{
const COLS = [['album', 'From album'], ['#7fd6dc', 'Sea'], ['#ff8a75', 'Coral'], ['#d3ef6a', 'Lime'], ['#ffffff', 'White']];
const row = (t, s, c) => `<div class="srow"><span><b>${t}</b>${s ? `<small>${s}</small>` : ''}</span>${c}</div>`;
const sw = (id, v, t) => `<button class="tog ${v ? 'on' : ''}" role="switch" aria-checked="${!!v}" aria-label="${t}" data-sw="${id}"><i></i></button>`;
function draw() {
  $('#m').innerHTML = `<header><img src="logo.svg" alt=""><span><h1>${NAME}</h1><small>Settings</small></span></header>
  <section><h2>Notch</h2>${row('Shape', '', seg('shape', [['notch', 'Notch'], ['island', 'Island']], PREF.shape))}${row('Colour', '', seg('skin', [['black', 'Black'], ['graphite', 'Graphite'], ['light', 'Light']], PREF.skin))}${row('Accent', '', `<div class="sw">${COLS.map(([c, n]) => `<button data-acc="${c}" aria-label="${n}" title="${n}" class="${PREF.accent === c ? 'on' : ''}" style="background:${c === 'album' ? 'conic-gradient(#ff8a75,#d3ef6a,#7fd6dc,#8f7bff,#ff8a75)' : c}"></button>`).join('')}</div>`)}${row('Fold over maximised windows', 'Shrinks to a thin line so tabs stay clickable', sw('fold', PREF.fold, 'Fold over maximised windows'))}${row('Screen', 'Where the notch lives if you have several', seg('screen', [['main', 'Main'], ['cursor', 'Follow mouse']], PREF.screen))}</section>
  <section><h2>Deck and windows</h2>${row('Appearance', '', seg('theme', [['light', 'Light'], ['dark', 'Dark'], ['auto', 'Auto']], PREF.theme))}</section>
  <section><h2>Board</h2>${row('Save everything I copy', 'Kept on ' + HERE + ' only. Skips what password managers mark as private', sw('clips', PREF.clips, 'Save everything I copy'))}</section>
  <section><h2>Sound</h2>${row('Style', '', seg('pack', [['soft', 'Soft'], ['glass', 'Glass'], ['mech', 'Mechanical']], PREF.pack))}${row('Volume', 'Always silent in fullscreen', `<input type="range" id="snd" aria-label="Sound volume" min="0" max="100" value="${PREF.sound * 100}" style="--v:${PREF.sound * 100}%">`)}</section>
  <section><h2>Pomodoro</h2>${row('Work', '', seg('focus', [[15, '15'], [25, '25'], [45, '45'], [50, '50']], PREF.focus))}${row('Break', '', seg('rest', [[5, '5'], [10, '10'], [15, '15']], PREF.rest))}</section>
  <section><h2>Calendar</h2><label class="lab" for="ics">Private calendar link (ICS)</label><div class="calr"><input class="inp" id="ics" type="password" autocomplete="off" spellcheck="false" placeholder="https://" value="${esc(PREF.ics)}"><button class="blk" id="icsb">Save</button></div><p id="icsm">Google Calendar: Settings, your calendar, "Secret address in iCal format". Outlook: Settings, Shared calendars, Publish. The link stays on ${HERE}. Anyone who has it can read your calendar.</p></section>
  <section><h2>General</h2>${row(LOGIN, '', sw('auto', PREF.auto, LOGIN))}${row('Recent files in the notch', MAC ? 'Never sent anywhere. macOS may ask to allow your folders' : 'Only shown on this PC, never sent anywhere', sw('recent', PREF.recent, 'Recent files in the notch'))}${row('Welcome tour', '', '<button class="blk" id="wel">Show again</button>')}</section>`;
}
const save = () => { store('prefs', { ...PREF }); applyTheme(); };
document.addEventListener('click', async e => {
  const b = e.target.closest('button'); if (!b) return; const d = b.dataset;
  if (d.v) { const g = b.parentNode.dataset.g; PREF[g] = ['focus', 'rest'].includes(g) ? +d.v : d.v; save(); draw(); $(`[data-g=${g}] [data-v="${d.v}"]`).focus(); emit('preview', g === 'pack' ? 'done' : 'tick'); }
  if (d.acc) { PREF.accent = d.acc; save(); draw(); emit('preview', 'tick'); }
  if (d.sw) { const on = !PREF[d.sw]; if (d.sw === 'auto') { try { await invoke('autostart', { on }); } catch { return; } } PREF[d.sw] = on; b.classList.toggle('on', on); b.setAttribute('aria-checked', on); save(); emit('preview', on ? 'micOn' : 'micOff'); }
  if (b.id === 'wel') invoke('welcome');
  if (b.id === 'icsb') { const v = $('#ics').value.trim(); $('#icsm').textContent = v ? 'Checking the link...' : 'Calendar removed.'; if (v === PREF.ics && v) { invoke('calendar', { url: v }).then(() => { $('#icsm').textContent = 'The link works.'; }, x => { $('#icsm').textContent = x; }); return; } PREF.ics = v; save(); }
});
document.addEventListener('input', e => { if (e.target.id === 'snd') { PREF.sound = e.target.value / 100; e.target.style.setProperty('--v', e.target.value + '%'); } });
document.addEventListener('change', e => { if (e.target.id === 'snd') { save(); setTimeout(() => emit('preview', 'done'), 80); } });
listen('calendar-state', ({ payload: p }) => { $('#icsm').textContent = p.err || `Connected. ${p.n} ${p.n === 1 ? 'event' : 'events'} today and tomorrow.`; });
invoke('store_all').then(s => { Object.assign(PREF, s.prefs); applyTheme(); draw(); });
}
