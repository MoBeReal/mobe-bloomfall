// Synthesised music and effects: no audio files.
const Sound = (() => {
  let ac, sfx, mus, lp, hiss, timer, next = 0, beat = 0, world = 0, build = 0, night = 0, hushed = false, off = false;
  const on = { sfx: true, music: true };
  const hz = m => 440 * 2 ** ((m - 69) / 12);
  const _ = null, SONG = [ // one tune per garden, eight half-beats a bar, over the chords below
    [7, _, 4, 7, _, 9, 7, _, 9, _, 4, 9, _, 12, 9, _, 9, _, 5, 9, _, 12, 14, 12, 11, _, 7, 11, _, 14, _, _],
    [11, _, _, 7, _, _, 4, _, 9, _, _, 12, _, _, 16, _, 14, _, _, 12, _, _, 9, _, 7, _, _, 12, _, 14, _, _],
    [7, _, 3, _, 7, 8, 7, _, 12, _, 8, _, 12, 15, 12, _, 10, _, 7, _, 10, 12, 10, 7, 14, _, 10, _, 14, 17, 14, _],
    [10, _, _, _, 7, _, 3, _, 9, _, _, _, 12, _, 9, _, 7, _, _, _, 14, _, 10, _, 14, _, 10, _, 7, _, _, _],
    [4, _, 7, 9, _, 7, 4, _, 5, _, 9, 12, _, 9, 5, _, 9, _, 12, 14, _, 12, 9, _, 7, _, 4, 7, _, 12, _, _],
    [12, _, 7, _, 4, _, 7, _, 9, _, 12, _, 16, _, 12, _, 12, _, 9, _, 5, _, 9, _, 14, _, 11, _, 7, _, 11, 12],
    [0, _, 4, _, 9, _, 7, _, 12, _, _, 9, _, 5, 9, _, 9, _, 12, _, 16, _, 14, 12, 14, _, _, 11, _, 7, _, _],
    [12, _, 10, 7, _, 3, _, 7, 14, _, 10, _, 5, _, 10, _, 12, _, 8, _, 3, 8, 12, _, 14, _, 10, 7, _, 2, 7, _],
    [16, _, 14, 12, _, 9, _, 12, 14, _, _, 11, _, 7, _, _, 12, _, 9, 12, _, 16, _, 12, 17, _, 16, _, 14, _, _, _],
    [12, _, _, 7, _, _, 3, _, 15, _, _, 12, _, _, 8, _, 17, _, _, 12, _, 8, _, _, 14, _, _, 10, _, 7, _, _],
    [9, _, 7, 4, _, 7, _, 9, 12, _, _, 9, _, _, 7, _, 14, _, 12, 9, _, 12, _, 14, 16, _, 14, _, 12, _, 9, _]
  ];
  const TUNES = [ // root, scale, chords (scale steps), tempo
    { root: 62, scale: [0, 2, 4, 7, 9], ch: [[0, 4, 7], [9, 12, 16], [5, 9, 12], [7, 11, 14]], bpm: 96 },
    { root: 57, scale: [0, 2, 4, 7, 9], ch: [[0, 4, 11], [5, 9, 16], [2, 5, 12], [7, 12, 14]], bpm: 84 },
    { root: 60, scale: [0, 3, 5, 7, 10], ch: [[0, 3, 7], [8, 12, 15], [3, 7, 10], [10, 14, 17]], bpm: 104 },
    { root: 59, scale: [0, 2, 3, 7, 9], ch: [[0, 3, 10], [5, 9, 12], [3, 7, 14], [7, 10, 14]], bpm: 76 },
    { root: 55, scale: [0, 2, 4, 7, 9], ch: [[0, 4, 9], [2, 5, 12], [5, 9, 14], [0, 7, 16]], bpm: 112 },
    { root: 60, scale: [0, 2, 4, 7, 9], ch: [[0, 4, 7], [9, 12, 16], [5, 9, 12], [7, 11, 14]], bpm: 88 },
    { root: 57, scale: [0, 2, 4, 7, 9], ch: [[0, 4, 9], [5, 9, 12], [2, 9, 12], [7, 11, 14]], bpm: 92 },
    { root: 57, scale: [0, 3, 5, 7, 10], ch: [[0, 3, 7], [10, 14, 17], [8, 12, 15], [7, 10, 14]], bpm: 100 },
    { root: 60, scale: [0, 2, 4, 7, 9], ch: [[0, 4, 12], [7, 11, 14], [9, 12, 16], [5, 9, 12]], bpm: 90 },
    { root: 57, scale: [0, 3, 5, 7, 10], ch: [[0, 7, 12], [8, 12, 15], [5, 8, 12], [7, 10, 14]], bpm: 82 },
    { root: 62, scale: [0, 2, 4, 7, 9], ch: [[0, 7, 9], [5, 9, 12], [2, 9, 14], [7, 9, 14]], bpm: 94 }
  ];
  function init() {
    if (ac) { if (ac.state !== 'running') ac.resume(); return; }
    const AC = window.AudioContext || window.webkitAudioContext; if (!AC) return;
    try {
      ac = new AC(); wire();
      ac.resume(); apply(); next = ac.currentTime + .1; timer = setInterval(tick, 90);
    } catch { ac = null; }
  }
  function wire() {
    const comp = ac.createDynamicsCompressor(); comp.threshold.value = -16; comp.ratio.value = 5; comp.connect(ac.destination);
    sfx = ac.createGain(); mus = ac.createGain(); sfx.connect(comp);
    lp = ac.createBiquadFilter(); lp.frequency.value = 5200; mus.connect(lp); lp.connect(comp);
    // a small garden-sized echo, shared by music and effects
    const n = Math.floor(ac.sampleRate * 1.5), ir = ac.createBuffer(2, n, ac.sampleRate); for (let c = 0; c < 2; c++) { const d = ir.getChannelData(c); for (let i = 0; i < n; i++) d[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / n, 3.2); }
    const rv = ac.createConvolver(), wet = ac.createGain(); rv.buffer = ir; wet.gain.value = .2; lp.connect(rv); sfx.connect(rv); rv.connect(wet); wet.connect(comp);
    hiss = ac.createBuffer(1, ac.sampleRate / 4, ac.sampleRate); const h = hiss.getChannelData(0); for (let i = 0; i < h.length; i++) h[i] = Math.random() * 2 - 1;
  }
  function shh(t, len, vol, freq) { const s = ac.createBufferSource(), f = ac.createBiquadFilter(), g = ac.createGain(); s.buffer = hiss; f.type = 'highpass'; f.frequency.value = freq; g.gain.setValueAtTime(vol, t); g.gain.exponentialRampToValueAtTime(.0001, t + len); s.connect(f); f.connect(g); g.connect(mus); s.start(t); s.stop(t + len); }
  function apply() { if (!ac) return; sfx.gain.setTargetAtTime(on.sfx ? .55 : 0, ac.currentTime, .02); mus.gain.setTargetAtTime(on.music ? .5 : 0, ac.currentTime, .1); }
  function tone(f, t, len, vol, type = 'sine', out = sfx, bend = 0, att = .005) {
    if (!ac) return; const o = ac.createOscillator(), g = ac.createGain(); o.type = type; o.frequency.setValueAtTime(f, t); if (bend) o.frequency.exponentialRampToValueAtTime(bend, t + len);
    g.gain.setValueAtTime(0.0001, t); g.gain.linearRampToValueAtTime(vol, t + att); g.gain.exponentialRampToValueAtTime(.0001, t + len); o.connect(g); g.connect(out); o.start(t); o.stop(t + len + .02);
  }
  function tick() {
    if (!ac || (ac.state !== 'running' && !off)) return;
    const u = TUNES[world], s = 30 / u.bpm * (night ? 1.13 : 1); if (next < ac.currentTime - .5) next = ac.currentTime + .05;
    while (next < ac.currentTime + .25) {
      const bar = Math.floor(beat / 8) % 4, k = beat % 8, ch = u.ch[bar];
      if (k === 0) { ch.forEach(n => tone(hz(u.root + n), next, s * 8.5, .09, 'triangle', mus, 0, .5)); tone(hz(u.root - 24 + ch[0]), next, s * 5, .32, 'sine', mus, 0, .02); }
      if (k === 5) tone(hz(u.root - 24 + ch[0]), next, s * 2, .2, 'sine', mus, 0, .02);
      const verse = Math.floor(beat / 32) % 4, m = SONG[world][beat % 32], swing = k % 2 ? s * .08 : 0, t = next + swing;
      if (verse !== 1 && m !== _) { const f = hz(u.root + 12 + m); tone(f, t, .7, .17, 'triangle', mus); tone(f * 2, t, .35, .045, 'sine', mus); if (verse === 3 && k === 0) tone(hz(u.root + 24 + m), t + s, .6, .05, 'sine', mus); }
      if (verse === 1 || build > 1) tone(hz(u.root + 12 + ch[[0, 1, 2, 1, 2, 0, 2, 1][k]]), t, .34, build > 1 ? .075 : .11, 'sine', mus);
      if (night && (beat % 16 === 3 || beat % 32 === 26)) for (let i = 0; i < 4; i++) tone(beat % 32 === 26 ? 3900 : 4350, t + i * .055, .045, .02, 'sine', mus, 0, .012); // crickets on evening levels
      if (build > 0) shh(t, k % 2 ? .035 : .06, k % 2 ? .035 : .06, 6500); // shaker
      if (build > 1 && (k === 0 || k === 4)) tone(120, next, .16, .34, 'sine', mus, 46);
      if (build > 2 && (k === 2 || k === 6)) { shh(next, .13, .11, 1500); tone(hz(u.root + 24 + ch[(k / 2 + bar) % 3]), t, .3, .05, 'triangle', mus); }
      next += s; beat++;
    }
  }
  const now = () => ac ? ac.currentTime : 0;
  const note = i => { const u = TUNES[world], n = Math.min(i, 21); return hz(u.root + u.scale[n % 5] + 12 * Math.floor(n / 5)); };
  return {
    on, init, apply, world: (w, dark = 0) => { world = w; night = dark; beat = 0; build = 0; },
    level: n => { build = n; }, // 0 to 3, more players join as the multiplier climbs
    hush(h) { if (!ac || h === hushed) return; hushed = h; lp.frequency.setTargetAtTime(h ? 380 : 5200, ac.currentTime, h ? .06 : .35); if (h) { tone(62, ac.currentTime, .5, .5, 'sine', sfx, 48); tone(62, ac.currentTime + .28, .4, .35, 'sine', sfx, 48); } },
    duck(secs) { if (!ac || !on.music) return; const t = ac.currentTime; mus.gain.cancelScheduledValues(t); mus.gain.setTargetAtTime(.05, t, .08); mus.gain.setTargetAtTime(.5, t + secs, .8); },
    async render(w, b, secs, dark = 0) { off = true; const o = new OfflineAudioContext(2, 44100 * secs, 44100), keep = [ac, sfx, mus, lp, hiss, world, build, beat, next, night]; ac = o; night = dark; world = w; build = b; beat = 0; wire(); sfx.gain.value = .55; mus.gain.value = .5; for (next = .05; next < secs - .3;) { const c = next; Object.defineProperty(o, 'currentTime', { get: () => c, configurable: true }); tick(); } const p = o.startRendering(); [ac, sfx, mus, lp, hiss, world, build, beat, next, night] = keep; off = false; return p; },
    sleep: h => { if (ac) h ? ac.suspend() : ac.resume(); },
    fire: () => tone(260, now(), .16, .4, 'sine', sfx, 720),
    hit(chain, kind) { const f = note(chain - 1), t = now(); tone(f, t, .38, .34, 'triangle'); tone(f * 2, t, .2, .12); if (kind === 'coral') tone(f * 1.5, t + .03, .4, .2, 'triangle'); },
    tap: v => tone(170, now(), .06, Math.min(.25, v / 2200), 'sine', sfx, 110),
    chime(up = true) { [0, 2, 4, 7].forEach((n, i) => tone(note(up ? n + 3 : 9 - n), now() + i * .07, .45, .25, 'triangle')); },
    pop: i => tone(note(4 + i % 8) * 2, now(), .09, .1),
    power(g) { // a short phrase for each gardener, in the key of the garden
      if (!ac) return; const p = [[4, 7, 4, 9], [12, 10, 9, 7, 5], [0, 0, 2], [2, 5, 7, 10], [7, 9, 12, 14, 12], [5, 7, 9, 10, 12, 14], [9, 7, 9, 5, 9], [0, 4, 5], [15, 13, 14, 11, 12, 9, 10], [12, 9, 12, 9, 14], [7, 7, 9, 12, 14]][g], gap = [.07, .11, .13, .06, .045, .05, .09, .12, .08, .11, .06][g];
      p.forEach((n, i) => tone(note(n), now() + i * gap, g === 1 || g === 6 ? .9 : .45, .24, g === 1 || g === 6 ? 'sine' : 'triangle'));
      if (g === 2) tone(90, now(), .4, .5, 'triangle', sfx, 42); if (g === 7) tone(110, now(), .6, .4, 'sine', sfx, 260); if (g === 3) tone(150, now(), .4, .35, 'sine', sfx, 520);
    },
    skill: () => [7, 9, 11].forEach((n, i) => tone(note(n), now() + i * .055, .3, .16, 'triangle')),
    firefly: () => [10, 12, 11, 14, 13, 16].forEach((n, i) => { tone(note(n), now() + i * .05, .35, .13, 'sine'); tone(note(n) * 2, now() + i * .05, .15, .04); }),
    breath() { if (!ac) return; tone(196, now(), 1.5, .16, 'sine', sfx, 98, .25); tone(392, now() + .05, 1.2, .07, 'sine', sfx, 196, .3); [9, 7, 5].forEach((n, i) => tone(note(n), now() + i * .16, .9, .1, 'sine')); }, // the last drop leaves the bell
    rise: i => { tone(note(6 + Math.min(i, 14)), now(), .55, .1 + Math.min(i, 10) * .012, 'sine'); tone(note(6 + Math.min(i, 14)) * 2.01, now(), .3, .035); }, // like a wet finger on glasses, higher as the drop comes near
    sigh: () => { tone(note(6), now(), .3, .2, 'triangle'); tone(note(4), now() + .16, .5, .2, 'triangle'); },
    split: () => [9, 11, 13].forEach((n, i) => { tone(note(n), now() + i * .03, .7, .16, 'sine'); tone(note(n) * 3, now() + i * .03, .25, .04); }),
    echo: i => tone(note(8 + i % 6), now() + .09, .4, .1, 'sine'),
    ride: () => { tone(note(5), now(), .5, .16, 'sine', sfx, note(9), .05); tone(note(9), now() + .1, .6, .1, 'sine'); },
    leave: () => tone(note(9), now(), .3, .2, 'sine', sfx, note(5)),
    plip: i => tone(note(8 + i % 7), now(), .16, .16, 'sine', sfx, note(8 + i % 7) * 1.4),
    whoosh: i => tone(320 + i * 14, now(), .5, .07, 'sine', sfx, 1100 + i * 30, .1),
    bang(i) { tone(note(5 + i), now(), .5, .2, 'triangle'); tone(note(7 + i), now() + .05, .45, .12, 'triangle'); tone(120, now(), .16, .22, 'sine', sfx, 55); },
    lost: () => tone(300, now(), .4, .25, 'sine', sfx, 90),
    boing: () => tone(140, now(), .28, .4, 'triangle', sfx, 480),
    crack: () => { if (!ac) return; [2100, 3150, 2700].forEach((f, i) => tone(f, now() + i * .025, .09, .13, 'triangle')); },
    hop: () => { tone(500, now(), .18, .3, 'sine', sfx, 150); tone(180, now() + .12, .22, .3, 'sine', sfx, 640); },
    finale() { const m = [0, 4, 7, 12, 7, 12, 16, 12, 16, 19, 16, 19, 24, 19, 24, 28], r = 62; m.forEach((n, i) => { const t = now() + .12 + i * .13; tone(hz(r + n), t, .7, .26, 'triangle'); tone(hz(r + n + 12), t, .4, .08); }); for (const n of [0, 4, 7, 12, 16]) tone(hz(r + n), now() + 2.3, 2.6, .2, 'triangle', sfx, 0, .05); }
  };
})();
