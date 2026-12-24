// Every sound is synthesised here, so there are no audio files and no licences.
const Sound = (() => {
  let ac, out, noise, idle;
  const S = { vol: .45, pack: 'soft', on: true };
  const PACK = {
    soft:  { wave: 'sine',     bright: 1,    ring: 1,   click: .5, fm: 0 },
    glass: { wave: 'sine',     bright: 1.9,  ring: 2.4, click: .25, fm: 2.76 },
    mech:  { wave: 'triangle', bright: .8,   ring: .55, click: 1.6, fm: 0 },
  };
  function init() {
    if (ac) { if (ac.state === 'suspended') ac.resume(); return; }
    ac = new (window.AudioContext || window.webkitAudioContext)();
    out = ac.createGain(); out.gain.value = S.vol;
    const c = ac.createDynamicsCompressor(); out.connect(c); c.connect(ac.destination);
    noise = ac.createBuffer(1, ac.sampleRate * .5, ac.sampleRate);
    const d = noise.getChannelData(0);
    for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
  }
  const env = (t, a, peak, d) => {
    const g = ac.createGain();
    g.gain.setValueAtTime(.0001, t);
    g.gain.exponentialRampToValueAtTime(peak, t + a);
    g.gain.exponentialRampToValueAtTime(.0001, t + a + d);
    g.connect(out); return g;
  };
  // Pitched note, gliding from f to f2. The glass pack adds an inharmonic partial.
  function note(f, { f2 = f, at = 0, a = .004, d = .12, g = .2, type } = {}) {
    const p = PACK[S.pack], t = ac.currentTime + at;
    for (const [m, k] of p.fm ? [[1, 1], [p.fm, .28]] : [[1, 1]]) {
      const o = ac.createOscillator();
      o.type = type || p.wave;
      o.frequency.setValueAtTime(f * m, t);
      o.frequency.exponentialRampToValueAtTime(f2 * m, t + a + d * .7);
      o.connect(env(t, a, g * k, d * p.ring / m ** .5));
      o.start(t); o.stop(t + a + d * p.ring + .05);
    }
  }
  // Filtered noise: clicks when short, breath when long.
  function air(f, { f2 = f, q = 1, at = 0, a = .002, d = .03, g = .2 } = {}) {
    const p = PACK[S.pack], t = ac.currentTime + at;
    const s = ac.createBufferSource(), b = ac.createBiquadFilter();
    s.buffer = noise; b.type = 'bandpass'; b.Q.value = q;
    b.frequency.setValueAtTime(f * p.bright, t);
    b.frequency.exponentialRampToValueAtTime(f2 * p.bright, t + a + d);
    s.connect(b); b.connect(env(t, a, g, d));
    s.start(t, Math.random() * .1); s.stop(t + a + d + .05);
  }
  const vary = () => .94 + Math.random() * .12;
  const SCALE = [523, 587, 659, 784, 880, 1047, 1175, 1319];
  const fx = {
    down() { const v = vary(), c = PACK[S.pack].click; air(2100 * v, { d: .022, g: .5 * c, q: 1.4 }); note(190 * v, { f2: 120, d: .05, g: .22 }); },
    up() { air(3300 * vary(), { d: .014, g: .22 * PACK[S.pack].click, q: 2 }); },
    open() { air(500, { f2: 2200, a: .05, d: .16, g: .1 }); note(330, { f2: 523, a: .02, d: .16, g: .1 }); },
    close() { air(1700, { f2: 420, a: .02, d: .13, g: .08 }); note(440, { f2: 294, a: .01, d: .12, g: .08 }); },
    hover() { note(700, { d: .03, g: .025 }); },
    summon() { [392, 523, 659].forEach((f, i) => note(f, { at: i * .032, d: .12, g: .08 })); air(700, { f2: 2600, a: .04, d: .12, g: .06 }); },
    gulp() { note(420, { f2: 95, d: .16, g: .38 }); note(150, { f2: 330, at: .11, d: .12, g: .2 }); air(700, { f2: 220, d: .1, g: .1 }); },
    pop() { note(260, { f2: 720, d: .07, g: .25 }); air(1800, { d: .015, g: .12 }); },
    step(i) { note(SCALE[i % 8], { d: .16, g: .15 }); },
    done() { note(784, { d: .22, g: .16 }); note(1175, { at: .09, d: .4, g: .16 }); },
    fail() { for (const at of [0, .12]) { note(150, { f2: 110, at, d: .09, g: .34, type: 'triangle' }); air(420, { at, d: .04, g: .16 }); } },
    micOff() { note(600, { d: .07, g: .17 }); note(380, { at: .075, d: .12, g: .17 }); },
    micOn() { note(380, { d: .07, g: .17 }); note(600, { at: .075, d: .12, g: .17 }); },
    tick() { air(2700, { d: .008, g: .16, q: 3 }); },
    wall() { note(120, { f2: 90, d: .06, g: .24 }); },
    bell() { [659, 880, 1319].forEach((f, i) => note(f, { at: i * .13, d: .7, g: .13 })); },
    copy() { air(2500, { d: .012, g: .15 }); note(988, { at: .02, d: .08, g: .09 }); },
  };
  return {
    s: S, init,
    set(k, v) { S[k] = v; if (k === 'vol' && out) out.gain.setTargetAtTime(v, ac.currentTime, .02); },
    play(n, ...a) { if (!S.on || !S.vol || !ac) return; if (ac.state === 'suspended') ac.resume(); clearTimeout(idle); idle = setTimeout(() => ac.suspend(), 4000); try { fx[n](...a); } catch (e) { console.warn('sound', n, e); } },
  };
})();
addEventListener('pointerdown', Sound.init, true);
addEventListener('keydown', Sound.init, true);
