// Reads a calendar feed: repeats, exceptions and time zones are handled by ical.js.
const Cal = (() => {
  const LINK = /https:\/\/(?:[\w-]+\.)*(?:zoom\.us\/(?:j|my|w)\/|meet\.google\.com\/|teams\.microsoft\.com\/(?:l\/meetup-join|meet)\/|teams\.live\.com\/meet\/|webex\.com\/)[^\s<>"'\\)]*/i;
  const pause = () => new Promise(r => setTimeout(r));
  async function read(text, now = Date.now()) {
    const root = new ICAL.Component(ICAL.parse(text)), from = new Date(now).setHours(0, 0, 0, 0), to = from + 2 * 864e5, out = [];
    root.getAllSubcomponents('vtimezone').forEach(z => ICAL.TimezoneService.register(z));
    const all = root.getAllSubcomponents('vevent');
    for (const [i, c] of all.entries()) {
      if (i % 40 === 39) await pause(); // never hold up an animation
      try {
        const e = new ICAL.Event(c); if (e.isRecurrenceException()) continue;
        const add = (item, s, f) => {
          const q = item.component, a = s.toJSDate().getTime(), z = f.toJSDate().getTime();
          if (z <= from || a >= to || /cancelled/i.test(q.getFirstPropertyValue('status') || '')) return;
          const hay = ['x-google-conference', 'x-microsoft-skypeteamsmeetingurl', 'url', 'location', 'description'].map(k => q.getFirstPropertyValue(k) || '').join(' ');
          out.push({ title: item.summary || 'Busy', start: a, end: z, day: s.isDate, join: (LINK.exec(hay) || [''])[0] });
        };
        if (!e.isRecurring()) { add(e, e.startDate, e.endDate); continue; }
        const it = e.iterator(); let n; for (let k = 0; k < 20000 && (n = it.next()); k++) { if (n.toJSDate().getTime() >= to) break; const o = e.getOccurrenceDetails(n); add(o.item, o.startDate, o.endDate); }
      } catch { /* one broken event must not hide the others */ }
    }
    return out.sort((a, b) => a.start - b.start);
  }
  return { read };
})();
if (typeof module !== 'undefined') module.exports = Cal;
