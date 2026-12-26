// Bloomfall game rules, physics and levels. No drawing here, so it can run in tests.
const Core = (() => {
  const W = 400, H = 700, R = 6.5, Core_R = R, DT = 1 / 240, G = 420, SPEED = 430;
  const ORIGIN = { x: 200, y: 72 }, BUD = 8.5, LEAF = 5, RIM_Y = 646, POT_HALF = 31, MAX_AIM = 1.5;
  const POTS = [10000, 25000, 50000, 25000, 10000];
  const POINTS = { sky: 10, coral: 100, bonus: 500, power: 10 };
  const START_DROPS = 10, EXTRA_AT = [25000, 75000, 150000];

  const rng = seed => () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };

  // ---------- level building ----------
  function builder() {
    const p = [], caps = [], holes = [], streams = [], clouds = [], prisms = [];
    const b = {
      p, caps, holes, streams, clouds, prisms,
      prism: (x, y, m) => prisms.push({ x, y, h: 0, m, x0: x, y0: y, a0: 0 }), // splits the drop in three
      cloud: (x, y, m) => clouds.push({ x, y, h: 0, m, x0: x, y0: y, a0: 0 }), // catches the drop and carries it until it is tapped off
      stream: (x, y, w, h, fx, fy) => streams.push({ x, y, w, h, fx, fy }), // a current that pushes the drop
      burrow(x0, y0, x1, y1) { const n = holes.length; holes.push({ x: x0, y: y0, to: n + 1, pair: n >> 1 }, { x: x1, y: y1, to: n, pair: n >> 1 }); },
      cap: (x, y, r = 20, m) => caps.push({ x, y, r, h: 0, m, x0: x, y0: y, a0: 0 }), // with m it rolls: a tumbleweed
      dot: (x, y, m) => p.push({ x, y, h: 0, a: 0, m }),
      leaf: (x, y, a, h = 11, m) => p.push({ x, y, a, h, m }),
      arc(cx, cy, r, a0, a1, n, leaf, m, ry = r) {
        const full = Math.abs(a1 - a0) > 6.28;
        for (let i = 0; i < n; i++) {
          const a = a0 + (a1 - a0) * (full ? i / n : n > 1 ? i / (n - 1) : 0.5);
          const x = cx + Math.cos(a) * r, y = cy + Math.sin(a) * ry;
          leaf ? b.leaf(x, y, Math.atan2(Math.cos(a) * ry, -Math.sin(a) * r), leaf, m) : b.dot(x, y, m);
        }
      },
      line(x0, y0, x1, y1, n, leaf, m) {
        const a = Math.atan2(y1 - y0, x1 - x0);
        for (let i = 0; i < n; i++) {
          const f = n > 1 ? i / (n - 1) : 0, x = x0 + (x1 - x0) * f, y = y0 + (y1 - y0) * f;
          leaf ? b.leaf(x, y, a, leaf, m) : b.dot(x, y, m);
        }
      },
      both(fn) {
        const s = p.length; fn();
        for (const q of p.slice(s)) if (Math.abs(q.x - 200) > 2 || q.m) p.push({
          ...q, x: W - q.x, a: Math.PI - q.a,
          m: q.m && { ...q.m, cx: W - q.m.cx, w: -q.m.w, ax: -(q.m.ax || 0) }
        });
      }
    };
    return b;
  }
  const spin = (cx, cy, w) => ({ k: 'spin', cx, cy, w });
  const slide = (ax, w) => ({ k: 'slide', ax, w, cx: 0 });
  const swing = (cx, cy, w, amp) => ({ k: 'swing', cx, cy, w, amp }); // hangs from cx,cy and sways
  const T = Math.PI * 2, P = Math.PI;

  const LEVELS = [
    { name: 'First sprouts', world: 0, coral: 8, points: 80000, make(b) {
      for (let r = 0; r < 7; r++) { const n = r % 2 ? 7 : 8; for (let i = 0; i < n; i++) { const x = 200 + (i - (n - 1) / 2) * 46; b.dot(x, 185 + r * 58 + Math.sin(x / 50) * 9); } } } },
    { name: 'Garden gate', world: 0, coral: 7, points: 85000, make(b) {
      b.arc(200, 350, 150, P, T, 15, 12); b.arc(200, 350, 100, P, T, 9); b.arc(200, 350, 52, P, T, 5);
      b.both(() => { b.line(50, 385, 50, 545, 5); b.line(100, 395, 100, 545, 4); b.dot(60, 170); b.dot(28, 215); b.dot(110, 165); b.dot(152, 430); b.dot(152, 495); });
      b.line(70, 590, 330, 590, 7); b.dot(200, 395); b.dot(200, 462); b.dot(200, 530); } },
    { name: 'Trellis', world: 0, coral: 15, points: 110000, make(b) {
      for (let r = 0; r < 5; r++) for (let c = 0; c < 4; c++) {
        const x = 65 + c * 90, y = 205 + r * 88; b.leaf(x - 22, y, -0.9, 13); b.leaf(x + 22, y, 0.9, 13);
        if (r < 4) b.dot(x, y + 44); if (c < 3) b.dot(x + 45, y + 44 * (r % 2) - 18); } } },
    { name: 'Lily rings', world: 1, coral: 15, points: 110000, make(b) {
      b.arc(200, 255, 66, 0, T, 13); b.arc(200, 255, 30, 0, T, 5);
      b.both(() => { b.arc(98, 435, 66, 0, T, 13); b.arc(98, 435, 30, 0, T, 5); b.dot(60, 200); b.dot(38, 270); b.dot(75, 315); });
      b.line(200, 380, 200, 580, 5); b.both(() => b.line(50, 580, 150, 580, 3)); } },
    { name: 'Ripples', world: 1, coral: 17, points: 110000, make(b) {
      for (const [r, n, l] of [[56, 5, 0], [110, 9, 13], [164, 13, 0]]) b.arc(200, 400, r, P + .15, T - .15, n, l);
      for (const [r, n, l] of [[62, 5, 0], [112, 9, 0], [164, 12, 13]]) b.arc(200, 430, r, .35, P - .35, n, l);
      b.dot(200, 416); b.both(() => { b.dot(40, 200); b.dot(85, 175); b.dot(30, 260); }); } },
    { name: 'Water wheel', world: 1, coral: 17, points: 100000, make(b) {
      const m = spin(200, 370, .5);
      b.arc(200, 370, 112, 0, T, 16, 0, m); b.arc(200, 370, 62, 0, T, 8, 12, m); b.dot(200, 370);
      b.both(() => { b.arc(200, 370, 168, P * .72, P * 1.28, 8, 13); b.line(50, 175, 160, 195, 4); b.line(40, 545, 160, 595, 5); b.dot(32, 215); }); b.dot(200, 545); } },
    { name: 'Swallowtail', world: 2, coral: 12, points: 85000, make(b) {
      b.line(200, 215, 200, 545, 7);
      b.both(() => { b.arc(110, 275, 76, 0, T, 10, 0, null, 84); b.arc(110, 275, 34, 0, T, 5, 0, null, 40);
        b.arc(122, 470, 58, .3, T + .3, 8, 11, null, 72); b.arc(122, 470, 24, 0, T, 4); b.dot(170, 165); b.dot(40, 590); b.dot(36, 400); }); } },
    { name: 'Windmills', world: 2, coral: 14, points: 95000, make(b) {
      const mill = (cx, cy, w, r) => { const m = spin(cx, cy, w); for (let i = 0; i < 4; i++) for (let j = 1; j <= r; j++) { const a = i * P / 2; b.leaf(cx + Math.cos(a) * (j * 28 - 6), cy + Math.sin(a) * (j * 28 - 6), a, 9, m); } b.dot(cx, cy); };
      mill(105, 285, .9, 3); mill(295, 285, -.9, 3); mill(200, 480, .7, 3);
      b.both(() => { b.line(30, 400, 90, 470, 4); b.line(30, 480, 95, 585, 5); b.dot(60, 172); b.dot(140, 172); b.line(135, 595, 170, 605, 2); }); b.dot(200, 190); b.dot(200, 345); } },
    { name: 'Hillside steps', world: 2, coral: 21, points: 130000, make(b) {
      for (let i = 0; i < 5; i++) { const y = 200 + i * 88, L = i % 2 === 0;
        const x0 = L ? 26 : 374, x1 = L ? 270 : 130;
        b.line(x0, y, x1, y + 34, 8, 12); b.line(x0 + (L ? 22 : -22), y - 34, x1, y - 4, 6); b.dot(L ? 340 : 60, y + 18); } } },
    { name: 'Crescent', world: 3, coral: 15, points: 85000, make(b) {
      b.arc(190, 370, 150, .6, T - .8, 22, 12); b.arc(222, 366, 104, .95, T - 1.1, 13);
      b.arc(280, 340, 34, 0, T, 6); b.dot(280, 340); b.dot(330, 425); b.dot(345, 480); b.dot(285, 435); b.dot(215, 385); b.dot(205, 330);
      b.both(() => { b.dot(40, 180); b.dot(85, 195); b.dot(30, 550); b.dot(80, 575); }); b.line(140, 595, 260, 595, 4); } },
    { name: 'Orchard rows', world: 3, coral: 22, points: 130000, make(b) {
      for (let r = 0; r < 7; r++) for (let i = 0; i < 9; i++) { const lf = r % 3 === 1; if (lf && i % 2) continue;
        const x = 200 + (i - 4) * 36, y = 185 + r * 66; lf ? b.leaf(x, y, 0, 13, slide(26, r % 2 ? 1 : -1)) : b.dot(x, y, slide(24, r % 2 ? 1.1 : -.9)); } } },
    { name: 'The old oak', world: 3, coral: 20, points: 110000, make(b) {
      b.arc(200, 300, 150, P * .92, P * 2.08, 11, 12, null, 128);
      const m = spin(200, 300, -.45); b.arc(200, 300, 88, 0, T, 13, 0, m); b.arc(200, 300, 46, 0, T, 7, 9, m); b.dot(200, 300);
      b.both(() => { b.line(178, 425, 172, 545, 5, 12); b.line(160, 575, 60, 605, 4, 12); b.line(40, 380, 130, 430, 4); b.line(30, 455, 125, 500, 4); b.line(40, 540, 110, 545, 3); }); b.line(200, 430, 200, 520, 3); } },
    { name: 'Toadstool ring', world: 4, coral: 18, points: 110000, make(b) {
      b.cap(200, 365, 25); b.arc(200, 365, 72, 0, T, 14); b.arc(200, 365, 124, 0, T, 20, 12);
      for (const x of [52, 348]) { b.cap(x, 205, 18); b.cap(x, 550, 20); }
      b.both(() => { b.dot(105, 185); b.dot(150, 205); b.dot(30, 290); b.dot(28, 370); b.dot(30, 450); b.line(100, 575, 160, 595, 3); }); b.dot(200, 180); b.dot(200, 545); } },
    { name: 'Bouncy hollow', world: 4, coral: 20, points: 120000, make(b) {
      b.cap(110, 590, 23); b.cap(290, 590, 23); b.cap(200, 250, 20);
      b.arc(200, 330, 165, .25, P - .25, 17, 12); b.arc(200, 300, 125, .2, P - .2, 12); b.arc(200, 280, 80, .15, P - .15, 7, 0, spin(200, 280, .5));
      b.both(() => { b.line(28, 190, 128, 215, 4); b.line(32, 255, 32, 300, 2); b.dot(28, 520); b.dot(48, 600); }); b.line(170, 560, 230, 560, 3); b.dot(200, 180); } },
    { name: 'The deep wood', world: 4, coral: 21, points: 125000, make(b) {
      for (const [x, y, q] of [[110, 300, 19], [290, 300, 19], [200, 430, 21], [60, 500, 18], [340, 500, 18]]) b.cap(x, y, q);
      b.both(() => { b.line(65, 205, 65, 420, 7, 12); b.line(155, 215, 155, 370, 5, 12); b.line(110, 210, 110, 262, 2); b.line(110, 345, 110, 560, 6); b.dot(28, 230); b.dot(28, 330); b.dot(28, 430); b.line(30, 595, 90, 595, 3); });
      b.line(200, 200, 200, 385, 5, 0, slide(18, 1.3)); b.line(160, 500, 240, 500, 3, 12, slide(40, .9)); b.line(150, 560, 250, 560, 4, 0, slide(30, -1)); } },
    { name: 'First frost', world: 5, coral: 9, points: 70000, frost: .09, make(b) {
      for (let i = 0; i < 6; i++) { const a = i / 6 * T + P / 6, c = Math.cos(a), s = Math.sin(a), at = (r, w) => [200 + c * r - s * w, 370 + s * r + c * w];
        for (const r of [38, 122, 158]) b.dot(...at(r, 0)); b.leaf(...at(68, 0), a, 12); b.leaf(...at(96, 17), a + .7, 11); b.leaf(...at(96, -17), a - .7, 11); }
      b.dot(200, 370); b.both(() => { b.line(35, 185, 120, 175, 3); b.dot(32, 255); b.dot(30, 500); b.line(40, 575, 130, 600, 4); }); b.dot(200, 180); } },
    { name: 'Down the burrow', world: 5, coral: 9, points: 75000, frost: .14, make(b) {
      b.burrow(48, 555, 335, 195); b.burrow(352, 555, 65, 195);
      b.arc(200, 640, 190, P * 1.22, P * 1.78, 13, 12); b.arc(200, 430, 78, 0, T, 13); b.arc(200, 430, 36, 0, T, 6, 0, spin(200, 430, .8));
      b.both(() => { b.line(30, 270, 150, 300, 5, 12); b.line(45, 330, 45, 490, 5); b.line(88, 345, 88, 470, 4); b.dot(115, 195); b.dot(150, 235); }); b.line(170, 190, 230, 190, 3); b.line(150, 575, 250, 575, 4); } },
    { name: 'Midwinter', world: 5, coral: 11, points: 75000, frost: .2, make(b) {
      b.burrow(200, 365, 200, 165); const m = spin(200, 365, .4);
      b.arc(200, 365, 58, 0, T, 9, 13, m); b.arc(200, 365, 100, 0, T, 14, 0, m); b.arc(200, 365, 145, 0, T, 22, 12);
      b.both(() => { b.dot(35, 185); b.dot(80, 200); b.dot(125, 180); b.dot(28, 270); b.dot(28, 455); b.line(35, 535, 150, 590, 5, 12); b.line(45, 595, 110, 610, 3); }); b.dot(200, 560); } },
    { name: 'Bubble lift', world: 6, coral: 19, points: 120000, make(b) {
      b.stream(200, 440, 70, 330, 0, -760); b.arc(200, 215, 48, P, T, 5, 12);
      b.both(() => { b.line(148, 300, 148, 560, 6, 12); for (let r = 0; r < 5; r++) b.line(30 + r % 2 * 18, 230 + r * 72, 112, 230 + r * 72, 3); b.line(40, 590, 150, 610, 4, 12); b.dot(60, 178); b.dot(125, 190); });
      for (const y of [330, 400, 470, 540]) b.dot(200 + (y % 140 ? 14 : -14), y); } },
    { name: 'Crosscurrent', world: 6, coral: 18, points: 120000, make(b) {
      b.stream(200, 270, 380, 62, 620, 0); b.stream(200, 450, 380, 62, -620, 0);
      for (const y of [200, 340, 385, 520]) b.line(35, y, 365, y, 9, y === 385 || y === 200 ? 12 : 0);
      for (const y of [270, 450]) b.line(70, y, 330, y, 5); b.line(60, 575, 340, 575, 7, 0, slide(26, .9)); b.cap(200, 160, 14); } },
    { name: 'The great shell', world: 6, coral: 21, points: 140000, make(b) {
      for (let i = 0; i < 34; i++) { const a = -P / 2 + i * .42, q = 168 - i * 4.1; i % 3 ? b.dot(200 + Math.cos(a) * q, 380 + Math.sin(a) * q) : b.leaf(200 + Math.cos(a) * q, 380 + Math.sin(a) * q, a + P / 2 + .08, 9); }
      b.stream(38, 420, 56, 330, 0, -700); b.stream(362, 420, 56, 330, 0, -700); b.dot(200, 380);
      b.both(() => { b.dot(40, 185); b.dot(85, 200); b.dot(130, 175); b.dot(24, 330); b.dot(24, 480); b.line(75, 575, 165, 600, 4); }); b.dot(200, 590); } },
    { name: 'Tumbleweed trail', world: 7, coral: 16, points: 115000, make(b) {
      b.cap(200, 318, 21, slide(125, .8)); b.cap(200, 492, 21, slide(125, -.95));
      b.arc(200, 60, 175, .62, P - .62, 11, 12); b.arc(200, 90, 175, .55, P - .55, 10);
      b.line(40, 375, 360, 375, 9); b.line(60, 408, 340, 408, 8, 12); b.line(40, 440, 360, 440, 9);
      b.both(() => { b.line(35, 550, 165, 575, 5, 12); b.line(45, 595, 150, 610, 4); b.dot(40, 185); b.dot(30, 235); b.dot(60, 262); }); b.dot(200, 560); } },
    { name: 'Warm air', world: 7, coral: 17, points: 120000, make(b) {
      b.stream(105, 430, 62, 330, 0, -740); b.stream(295, 430, 62, 330, 0, -740);
      b.arc(200, 330, 62, 0, T, 11, 0, spin(200, 330, .55)); b.arc(200, 330, 30, 0, T, 5); b.arc(200, 330, 0, 0, 1, 1);
      b.both(() => { b.line(52, 280, 52, 580, 7, 12); b.line(105, 330, 105, 550, 4); b.line(22, 250, 22, 560, 6); b.dot(60, 185); b.dot(110, 205); b.arc(105, 262, 30, P, T, 3, 11); });
      b.line(155, 455, 245, 455, 4, 12); b.line(150, 500, 250, 500, 4); b.line(155, 545, 245, 545, 4, 12); b.line(140, 595, 260, 595, 5); b.line(165, 200, 235, 200, 3); } },
    { name: 'The great canyon', world: 7, coral: 17, points: 100000, make(b) {
      const m = spin(200, 300, -.45); b.cap(200, 300, 20); b.arc(200, 300, 52, 0, T, 9, 0, m); for (let i = 0; i < 6; i++) { const a = i / 6 * T; b.leaf(200 + Math.cos(a) * 84, 300 + Math.sin(a) * 84, a, 13, m); }
      b.cap(200, 545, 19, slide(80, 1.05));
      b.both(() => { b.line(40, 225, 72, 330, 4, 12); b.line(72, 360, 72, 430, 3, 12); b.line(80, 465, 130, 490, 3, 12); b.line(28, 250, 28, 600, 8); b.line(118, 400, 175, 440, 3); b.line(60, 505, 60, 595, 3); b.dot(60, 180); b.dot(105, 195); b.dot(150, 178); });
      b.dot(200, 178); b.line(120, 605, 280, 605, 6); } },
    { name: 'Cloud ferry', world: 8, coral: 20, points: 115000, make(b) {
      b.cloud(200, 232, slide(140, .75)); b.both(() => { b.line(30, 178, 130, 178, 3, 12); });
      for (let k = 0; k < 4; k++) { const x = 65 + k * 90; b.line(x - 20, 300 + k % 2 * 22, x + 20, 300 + k % 2 * 22, 2); b.line(x, 335 + k % 2 * 22, x, 470 + k % 2 * 22, 5, k % 2 ? 0 : 12); b.dot(x - 24, 500 + k % 2 * 22); b.dot(x + 24, 500 + k % 2 * 22); }
      b.line(40, 590, 360, 590, 9, 12); } },
    { name: 'Over the rainbow', world: 8, coral: 21, points: 125000, make(b) {
      b.arc(200, 420, 165, P + .1, T - .1, 15, 12); b.arc(200, 420, 135, P + .12, T - .12, 13); b.arc(200, 420, 72, P + .1, T - .1, 7, 12);
      b.cloud(200, 480, slide(135, -.9)); b.cloud(200, 208, slide(95, .7));
      b.both(() => { b.line(30, 535, 160, 555, 5, 12); b.dot(30, 235); b.dot(55, 205); b.dot(30, 300); b.line(50, 590, 160, 605, 4); }); b.line(150, 405, 250, 405, 4); b.dot(200, 575); } },
    { name: 'Castle in the air', world: 8, coral: 21, points: 130000, make(b) {
      b.cloud(200, 190, slide(150, .8)); b.cloud(200, 385, slide(60, -1.1));
      b.both(() => { b.line(40, 250, 40, 560, 8, 12); b.line(100, 250, 100, 560, 8, 12); b.arc(70, 238, 26, P, T, 3); b.line(70, 290, 70, 540, 5); b.line(24, 600, 150, 600, 5); b.line(140, 270, 140, 330, 2); });
      b.arc(200, 330, 50, P, T, 5, 11); b.line(150, 450, 250, 450, 4); b.line(130, 500, 270, 500, 5, 12); b.line(150, 550, 250, 550, 4); b.arc(200, 290, 0, 0, 1, 1); } },
    { name: 'Glow-worm hall', world: 9, coral: 26, points: 145000, make(b) {
      b.prism(200, 262); b.both(() => { b.line(36, 180, 128, 215, 4, 12); b.line(36, 250, 36, 420, 6); for (let k = 0; k < 3; k++) b.line(82 + k * 36, 300 + k * 34, 82 + k * 36, 420 + k * 20, 4, k % 2 ? 12 : 0); b.line(34, 470, 150, 530, 5, 12); b.line(50, 590, 170, 590, 5); });
      b.dot(200, 350); b.dot(200, 390); b.arc(200, 480, 34, 0, T, 7); } },
    { name: 'Geode', world: 9, coral: 23, points: 135000, make(b) {
      b.prism(200, 375); b.arc(200, 375, 142, -P / 2 + .28, P * 1.5 - .28, 21, 14); b.arc(200, 375, 104, -P / 2 + .5, P * 1.5 - .5, 17); b.arc(200, 375, 66, -P / 2 + .7, P * 1.5 - .7, 9, 11);
      b.both(() => { b.dot(34, 185); b.dot(76, 172); b.dot(118, 190); b.dot(30, 235); b.dot(28, 540); b.dot(56, 578); b.line(90, 600, 172, 600, 4); }); } },
    { name: 'The crystal heart', world: 9, coral: 26, points: 190000, make(b) {
      const heart = (q, n, leaf) => { for (let i = 0; i < n; i++) { const at = u => [200 + q * 16 * Math.sin(u) ** 3, 352 - q * (13 * Math.cos(u) - 5 * Math.cos(2 * u) - 2 * Math.cos(3 * u) - Math.cos(4 * u))], u = (i + .5) / n * T, [x, y] = at(u), [x1, y1] = at(u + .05); leaf ? b.leaf(x, y, Math.atan2(y1 - y, x1 - x), leaf) : b.dot(x, y); } };
      heart(10.4, 30, 12); heart(7, 20); b.prism(200, 352, slide(26, 1)); b.prism(62, 560); b.prism(338, 560);
      b.both(() => { b.dot(24, 200); b.dot(24, 440); b.dot(52, 480); b.dot(24, 500); b.line(112, 545, 112, 605, 3); b.line(150, 590, 180, 590, 2); }); b.dot(200, 180); b.dot(200, 550); } },

    // The blossom court: strings of buds hang from the trees and swing.
    { name: 'Lantern strings', world: 10, coral: 21, points: 120000, make(b) {
      const string = (x, y, n, m, q = 24) => { for (let i = 0; i < n; i++) b.dot(x, y + i * 27, m); b.arc(x, y + n * 27 + q, q + 1, -P / 2 + P / 6, P * 1.5 + P / 6 - T / 6, 6, 0, m); };
      b.both(() => { b.arc(84, 480, 56, P + .3, T - .3, 5, 12); b.line(30, 560, 150, 590, 5); b.dot(30, 170); b.dot(148, 180); b.dot(30, 430); });
      for (const [x, n] of [[84, 4], [200, 6], [316, 4]]) string(x, 176, n, swing(x, 150, .9, .3)); b.arc(200, 520, 44, 0, T, 9); b.dot(200, 520); } },
    { name: 'The moon gate', world: 10, coral: 19, points: 120000, make(b) {
      b.arc(200, 372, 156, P * .72, P * 2.28, 24, 12); b.arc(200, 372, 112, P * .8, P * 2.2, 19);
      for (const [w, a] of [[1.1, .55]]) { const m = swing(200, 285, w, a); for (let i = 0; i < 4; i++) b.dot(200, 305 + i * 27, m); b.both(() => b.leaf(184, 428, -.9, 11, m)); b.dot(200, 446, m); }
      b.both(() => { b.line(28, 180, 28, 300, 4); b.line(66, 170, 128, 190, 3, 12); b.line(28, 540, 122, 540, 4, 12); b.line(40, 580, 150, 596, 5); }); b.line(170, 540, 230, 540, 3); b.dot(200, 180); } },
    { name: 'Festival night', world: 10, coral: 22, points: 130000, make(b) {
      [[52, 3, .95, .3], [126, 5, .95, .3], [200, 7, .95, .3], [274, 5, .95, .3], [348, 3, .95, .3]].forEach(([x, n, w, a]) => { const m = swing(x, 150, w, a); for (let i = 0; i < n; i++) b.dot(x, 176 + i * 27, m); b.leaf(x, 176 + n * 27, P / 2, 12, m); });
      b.both(() => { b.arc(74, 430, 44, 0, T, 8); b.dot(74, 430); b.line(28, 530, 156, 562, 4, 12); b.line(34, 572, 148, 600, 5); }); b.arc(200, 500, 40, P, T, 4, 12); b.dot(200, 500); b.dot(200, 590); } }
  ];

  // Trials reuse a garden with different rules. n = the target, for = what is counted.
  const TRIALS = [
    { name: 'Chain reaction', on: 0, g: 0, drops: 5, goal: 'chain', n: 12, text: 'Bloom 12 buds with one drop' },
    { name: 'Snail mail', on: 1, g: 0, drops: 7, goal: 'catch', n: 2, text: 'Land in the pot twice' },
    { name: 'Dry spell', on: 0, g: 0, drops: 7, goal: 'clear', text: 'Clear the garden with 7 drops' },
    { name: 'Big splash', on: 5, g: 1, drops: 5, goal: 'shot', n: 12000, text: 'Score 12,000 with one drop' },
    { name: 'No safety net', on: 2, g: 1, drops: 10, noSnail: true, goal: 'clear', text: 'Clear it without the snail' },
    { name: 'Rock garden', on: 8, g: 2, drops: 4, goal: 'chain', n: 22, text: 'Bloom 22 buds with one drop' },
    { name: 'Mushroom pinball', on: 12, g: 4, drops: 5, goal: 'caps', n: 6, text: 'Bounce off mushrooms 6 times with one drop' },
    { name: 'Moonstruck', on: 9, g: 1, drops: 9, goal: 'clear', text: 'Clear the crescent with 9 drops' },
    { name: 'Express post', on: 13, g: 3, drops: 7, goal: 'catch', n: 3, text: 'Land in the pot 3 times' },
    { name: 'Frog march', on: 10, g: 3, drops: 8, goal: 'clear', text: 'Clear the orchard with 8 drops' },
    { name: 'Cloudburst', on: 14, g: 4, drops: 6, goal: 'shot', n: 18000, text: 'Score 18,000 with one drop' },
    { name: 'Master gardener', on: 11, g: 2, drops: 12, noSnail: true, goal: 'clear', text: 'Clear the old oak without the snail' },
    { name: 'Rabbit run', on: 16, g: 5, drops: 6, goal: 'hops', n: 2, text: 'Go through 2 burrows with one drop' },
    { name: 'Upstream', on: 19, g: 6, drops: 8, goal: 'clear', text: 'Clear the crosscurrent with 8 drops' },
    { name: 'Tumble dry', on: 21, g: 7, drops: 5, goal: 'caps', n: 5, text: 'Bounce off tumbleweeds 5 times with one drop' },
    { name: 'Change here', on: 25, g: 8, drops: 3, goal: 'rides', n: 2, text: 'Ride both clouds with one drop' },
    { name: 'Heavy weather', on: 26, g: 8, drops: 5, goal: 'shot', n: 20000, text: 'Score 20,000 with one drop' },
    { name: 'Grand tour', on: 23, g: 7, drops: 13, noSnail: true, goal: 'clear', text: 'Clear the great canyon without the snail' },
    { name: 'Light show', on: 29, g: 9, drops: 5, goal: 'splits', n: 2, text: 'Split on two crystals in one shot' },
    { name: 'Echo chamber', on: 28, g: 9, drops: 6, goal: 'chain', n: 26, text: 'Bloom 26 buds with one drop' },
    { name: 'Wall to wall', on: 5, g: 3, drops: 5, goal: 'banks', n: 8, text: 'Bounce off the walls 8 times with one drop' },
    { name: 'Hang time', on: 4, g: 1, drops: 5, goal: 'air', n: 16, text: 'Keep one drop in the air for 16 seconds' },
    { name: 'Pull strings', on: 32, g: 6, drops: 5, goal: 'strings', n: 4, text: 'Hit buds on 4 of the 5 strings with one drop' },
    { name: 'Loud and clear', on: 30, g: 10, drops: 5, goal: 'booms', n: 7, text: 'Bloom 7 buds with firecrackers in one shot' }
  ];
  const trialLevel = k => { const t = TRIALS[k]; return { ...LEVELS[t.on], name: t.name, trial: t, gardener: t.g }; };

  // Finales: one last level for each garden. Either the gardener sits in a cage of brambles that has to be knocked open,
  // or Jinx the magpie flies about with the garden key and has to be hit. n = hits needed; ax, ay, w = how Jinx flies.
  const FINALES = [
    { name: 'Stop, thief!', on: 1, g: 0, drops: 9, n: 3, x: 200, y: 300, ax: 120, ay: 60, w: .7, done: 'Got the key!' },
    { name: 'Free Nim', on: 5, g: 0, drops: 9, n: 4, x: 200, y: 370, who: 1, done: 'Nim is free!' },
    { name: 'Magpie over the meadow', on: 8, g: 2, drops: 9, n: 4, x: 200, y: 330, ax: 130, ay: 80, w: .8, done: 'Got the key!' },
    { name: 'Free Odo', on: 11, g: 2, drops: 9, n: 5, x: 200, y: 300, who: 3, done: 'Odo is free!' },
    { name: 'Hide and peck', on: 13, g: 4, drops: 9, n: 6, x: 200, y: 340, ax: 130, ay: 90, w: .8, done: 'Got the key!' },
    { name: 'Free Wren', on: 15, g: 4, drops: 9, n: 5, x: 200, y: 370, who: 5, done: 'Wren is free!' },
    { name: 'High tide, low bird', on: 19, g: 6, drops: 9, n: 6, x: 200, y: 360, ax: 140, ay: 100, w: .85, done: 'Got the key!' },
    { name: 'Free Fenn', on: 22, g: 6, drops: 9, n: 8, x: 200, y: 330, who: 7, done: 'Fenn is free!' },
    { name: 'Head in the clouds', on: 24, g: 8, drops: 9, n: 6, x: 200, y: 360, ax: 140, ay: 100, w: .9, done: 'Got the key!' },
    { name: 'Free Kiko', on: 27, g: 8, drops: 9, n: 8, x: 200, y: 400, who: 9, done: 'Kiko is free!' },
    { name: "Jinx's last trick", on: 31, g: 10, drops: 10, n: 6, x: 200, y: 350, ax: 145, ay: 110, w: 1, done: 'Garden saved!' }
  ];
  const finaleLevel = k => { const f = FINALES[k]; return { ...LEVELS[f.on], name: f.name, boss: f, trial: { name: f.name, on: f.on, g: f.g, drops: f.drops, goal: 'boss', n: f.n, text: f.ax ? `Hit Jinx the magpie ${f.n} times to win back the garden key` : `Knock the bramble cage ${f.n} times to break it open` }, gardener: f.g }; };
  const BOSS_R = 25;

  // Picture days: the whole garden is one drawing. `ink` walks along a line and sets buds (or leaves) at even steps.
  const ink = (b, pts, step = 27, leaf = 0, closed = false) => {
    const P2 = closed ? [...pts, pts[0]] : pts; let total = 0; for (let i = 1; i < P2.length; i++) total += Math.hypot(P2[i][0] - P2[i - 1][0], P2[i][1] - P2[i - 1][1]);
    const n = Math.max(1, Math.round(total / step)), gap = total / n; let want = leaf ? gap / 2 : 0, gone = 0, left = leaf || closed ? n : n + 1;
    for (let i = 1; i < P2.length && left; i++) { const [x0, y0] = P2[i - 1], [x1, y1] = P2[i], d = Math.hypot(x1 - x0, y1 - y0); while (left && want <= gone + d + .01) { const f = d ? (want - gone) / d : 0, x = x0 + (x1 - x0) * f, y = y0 + (y1 - y0) * f; leaf ? b.leaf(x, y, Math.atan2(y1 - y0, x1 - x0), leaf) : b.dot(x, y); want += gap; left--; } gone += d; }
  };
  const curve = (cx, cy, rx, ry, a0, a1, n = 40) => Array.from({ length: n + 1 }, (_, i) => { const a = a0 + (a1 - a0) * i / n; return [cx + Math.cos(a) * rx, cy + Math.sin(a) * ry]; });
  const PICTURES = [
    ['The fish', b => { ink(b, curve(170, 370, 128, 96, .35, T - .35), 36, 12); ink(b, [[290, 337], [362, 270], [342, 370], [362, 470], [290, 403]], 28); b.dot(95, 340); ink(b, curve(140, 370, 56, 70, -.95, .95), 27); ink(b, curve(200, 370, 44, 60, -.9, .9), 27); ink(b, [[120, 255], [170, 215], [235, 262]], 27); ink(b, [[130, 484], [180, 520], [225, 478]], 27); [[50, 200], [32, 240], [66, 160], [320, 180], [350, 215], [60, 560], [120, 590], [200, 575], [280, 590], [340, 560]].forEach(q => b.dot(...q)); }],
    ['The star', b => { const S = Array.from({ length: 10 }, (_, i) => { const a = i / 10 * T - P / 2, q = i % 2 ? 78 : 178; return [200 + Math.cos(a) * q, 385 + Math.sin(a) * q]; }); ink(b, S, 36, 12, true); const m = spin(200, 385, .5); b.arc(200, 385, 44, 0, T, 9, 0, m); b.dot(200, 385); b.both(() => { [[40, 200], [80, 240], [120, 200], [40, 280], [30, 470], [60, 520], [30, 570], [110, 585]].forEach(q => b.dot(...q)); }); b.line(150, 590, 250, 590, 4); }],
    ['The apple tree', b => { ink(b, curve(200, 300, 142, 112, P * .82, P * 2.18), 36, 12); b.both(() => { ink(b, [[70, 366], [120, 390], [168, 388]], 36, 12); ink(b, [[172, 408], [172, 520], [140, 566]], 27); [[110, 290], [150, 340], [150, 250], [36, 180], [36, 460], [80, 500], [36, 560], [84, 590]].forEach(q => b.dot(...q)); }); b.arc(200, 290, 26, 0, T, 6); b.dot(200, 350); b.dot(200, 225); }],
    ['The sailing boat', b => { ink(b, [[52, 478], [100, 552], [300, 552], [348, 478]], 36, 12); ink(b, [[52, 478], [348, 478]], 28); ink(b, [[200, 455], [200, 180]], 28); ink(b, [[226, 205], [322, 440], [286, 440]], 36, 12); ink(b, [[172, 232], [92, 440], [126, 440]], 36, 12); ink(b, [[236, 330], [262, 400]], 27); b.dot(150, 400); [30, 90, 150, 250, 310, 370].forEach((x, i) => b.dot(x, 602 + i % 2 * 12)); [[50, 190], [84, 170], [330, 180], [362, 210], [40, 330], [362, 340]].forEach(q => b.dot(...q)); }],
    ['The snail', b => { const S = Array.from({ length: 60 }, (_, i) => { const a = i / 59 * 4.6 * P + .5, q = 16 + i * 1.95; return [226 + Math.cos(a) * q, 345 + Math.sin(a) * q]; }); ink(b, S, 27); ink(b, [[356, 520], [250, 500], [130, 500], [72, 470], [56, 400], [80, 372]], 36, 12); ink(b, [[72, 350], [52, 290]], 27); ink(b, [[98, 356], [104, 296]], 27); b.dot(48, 264); b.dot(108, 270); ink(b, [[40, 548], [360, 548]], 40); b.both(() => { [[40, 180], [90, 200], [140, 175]].forEach(q => b.dot(...q)); }); }],
    ['The umbrella', b => { ink(b, curve(200, 372, 160, 180, P, T), 36, 12); for (const x of [80, 160, 240, 320]) ink(b, curve(x, 374, 38, 26, P + .3, T - .3), 26); ink(b, [[200, 396], [200, 540], ...curve(172, 540, 28, 34, 0, P, 14)], 26); ink(b, [[200, 218], [200, 340]], 30); b.both(() => { ink(b, curve(200, 372, 80, 170, P, P * 1.42), 30); [[40, 180], [80, 210], [36, 440], [76, 480], [36, 520], [76, 560], [36, 600]].forEach(q => b.dot(...q)); }); }],
    ['The balloon', b => { ink(b, [...curve(200, 295, 118, 118, P * .82, P * 2.18), [226, 470], [174, 470]], 36, 12, true); b.both(() => { ink(b, curve(200, 295, 56, 116, P * .78, P * 1.5), 29); [[40, 200], [32, 300], [60, 400], [36, 480], [90, 470], [60, 560], [110, 600]].forEach(q => b.dot(...q)); }); ink(b, [[168, 508], [176, 556], [224, 556], [232, 508]], 36, 11, true); ink(b, [[200, 200], [200, 440]], 34); }],
    ['The crown', b => { ink(b, [[66, 500], [48, 290], [124, 390], [200, 240], [276, 390], [352, 290], [334, 500]], 36, 12, true); [[48, 262], [200, 210], [352, 262]].forEach(q => b.dot(...q)); ink(b, [[90, 462], [310, 462]], 27); b.arc(200, 380, 30, 0, T, 7, 0, spin(200, 380, .8)); b.dot(200, 380); b.both(() => { [[104, 420], [40, 180], [100, 200], [120, 270], [36, 550], [90, 545], [140, 580]].forEach(q => b.dot(...q)); }); b.dot(200, 550); }]
  ];

  function dailyLevel(seed, at) { // `at` is the garden, when an endless run has already chosen it
    const rich = seed !== 20261224 && seed !== 20261225, world = at ?? (rich ? Math.floor(rng(seed + 3)() * 11) : seed % 4); // two early days keep their first pattern
    const q = rng(seed + 11), turn = at == null ? Date.UTC(Math.floor(seed / 1e4), Math.floor(seed / 100) % 100 - 1, seed % 100) / 864e5 : 0; // daily: every third day, each picture in turn
    const art = !rich ? null : at == null ? (turn % 3 ? null : PICTURES[turn / 3 % PICTURES.length]) : q() < .35 ? PICTURES[Math.floor(q() * PICTURES.length)] : null;
    return { name: art && at == null ? `Today: ${art[0].toLowerCase()}` : "Today's garden", picture: art && art[0], world, coral: 18, frost: rich && world === 5 ? .12 : 0, share: rich ? world === 5 ? art ? .145 : .17 : .215 : 0, points: 130000, daily: seed, make(b) {
      const r = rng(seed), pick = a => a.splice(Math.floor(r() * a.length), 1)[0];
      const motifs = [
        y => { const m = r() < .5 ? spin(200, y, .6) : null; b.arc(200, y, 58, 0, T, 11, 0, m); b.arc(200, y, 24, 0, T, 4, 0, m); b.both(() => b.line(35, y - 40, 105, y + 40, 4, 12)); },
        y => b.both(() => { b.arc(100, y, 56, 0, T, 10, r() < .5 ? 12 : 0); b.dot(100, y); b.dot(185, y - 25); b.dot(185, y + 25); }),
        y => { for (let k = -1; k < 2; k++) for (let i = 0; i < 8; i++) b.dot(200 + (i - 3.5) * 45 + (k ? 0 : 20), y + k * 42 + Math.sin(i * 1.3) * 8); },
        y => { b.arc(200, y + 45, 150, P + .1, T - .1, 14, 12, null, 90); b.arc(200, y + 45, 90, P + .2, T - .2, 7, 0, null, 50); },
        y => { for (let k = -1; k < 2; k++) b.line(60, y + k * 45, 340, y + k * 45, 8, k ? 0 : 12, slide(28, k ? 1 : -1.2)); },
        y => b.both(() => { b.line(30, y - 50, 170, y + 30, 6, 12); b.line(40, y + 10, 140, y + 62, 4); b.dot(120, y - 45); b.dot(170, y - 45); })
      ];
      if (rich) motifs.push(
        y => { const m = spin(200, y, r() < .5 ? .5 : -.5); for (let i = 0; i < 6; i++) { const a = i / 6 * T; b.leaf(200 + Math.cos(a) * 34, y + Math.sin(a) * 34, a, 12, m); b.dot(200 + Math.cos(a) * 58, y + Math.sin(a) * 58, m); } b.both(() => { b.arc(70, y, 38, 0, T, 7); b.dot(70, y); }); }, // a wheel between two daisies
        y => { for (let i = 0; i < 13; i++) { const x = 32 + i * 28; b.dot(x, y + Math.sin(i * .9) * 34 - 14); b.dot(x, y + Math.sin(i * .9) * 34 + 20); } }, // a ribbon
        y => { for (let k = 0; k < 4; k++) for (let i = 0; i <= k; i++) b.dot(200 + (i - k / 2) * 38, y - 54 + k * 34); b.both(() => { for (let k = 0; k < 3; k++) for (let i = 0; i <= k; i++) b.dot(66 + (i - k / 2) * 36, y + 48 - k * 34); }); }, // hills and hollows
        y => { b.both(() => { b.arc(110, y + 10, 62, P, T, 6, 12); b.arc(110, y + 10, 32, P, T, 4); b.line(48, y + 45, 172, y + 45, 5); }); }, // two bridges
        y => { b.both(() => { b.line(40, y - 52, 40, y + 52, 4, 12); b.line(84, y - 40, 84, y + 40, 3); b.line(126, y - 52, 126, y + 52, 4, 12); }); b.line(166, y - 34, 234, y - 34, 3); b.line(166, y + 34, 234, y + 34, 3); b.dot(200, y); }, // a colonnade
        y => { for (let i = 0; i < 22; i++) { const a = i * .55, q = 12 + i * 5.6; b.dot(200 + Math.cos(a) * q * 1.35, y + Math.sin(a) * q * .5); } }, // a flattened spiral
        y => { b.line(50, y - 46, 350, y - 46, 8, 0, slide(24, 1.1)); b.both(() => { b.line(36, y, 150, y + 44, 5, 12); b.dot(170, y); }); b.dot(200, y + 46); }
      );
      if (rich && r() < .75) { const up = r() < .5 ? 310 : 460; // now and then the garden brings its own trick along
        if (world === 4) { b.cap(34, up, 18); b.cap(366, up, 18); } if (world === 5) b.burrow(...(r() < .5 ? [60, 610, 340, 160] : [340, 610, 60, 160])); if (world === 6) b.stream(200, 400, 56, 300, 0, -700); if (world === 7) b.cap(200, up, 17, slide(110, .9)); if (world === 9) b.prism(200, up); if (world === 8) b.cloud(200, 310, slide(90, .85)); }
      if (art) return art[1](b);
      [235, 385, 535].forEach(y => pick(motifs)(y));
      b.both(() => b.dot(60 + r() * 60, 165)); } };
  }

  // One stop on an endless run: denser and frostier the further you get.
  function wildLevel(seed, n) {
    const base = dailyLevel(seed + n * 7919 + 1, (seed + n) % 11), r = rng(seed ^ (n * 131));
    return { name: `Endless garden ${n + 1}`, picture: base.picture, world: (seed + n) % 11, coral: Math.min(25, 11 + n * 2), points: 0, frost: n < 3 ? 0 : Math.min(.35, n * .05), wild: n + 1, make(b) {
      if (n > 0 && r() < .6) { const y = 300 + r() * 160; b.cap(34, y, 18); b.cap(366, y, 18); }
      if (n > 1 && (seed + n) % 11 !== 5 && r() < .5) b.burrow(...(r() < .5 ? [60, 610, 340, 160] : [340, 610, 60, 160]));
      base.make(b); if (n > 0 && !b.clouds.length && r() < .25) b.cloud(200, 310, slide(60 + r() * 45, r() < .5 ? .8 : -.95)); } };
  }

  // Gifts: after each garden of an endless run the player picks one of three, and it lasts for the rest of the run.
  const GIFTS = [
    { id: 'drops', name: 'Full can', text: '3 more drops, right now', max: 99 },
    { id: 'pot', name: 'Wide pot', text: 'The snail carries a wider pot', max: 3 },
    { id: 'green', name: 'Green thumb', text: 'One more green star bud in every garden', max: 3 },
    { id: 'glow', name: 'Firefly friend', text: 'The firefly comes every second drop', max: 1 },
    { id: 'gold', name: 'Golden hour', text: 'Buds are worth a quarter more', max: 4 },
    { id: 'purple', name: 'Purple patch', text: 'One more purple bud at a time', max: 2 },
    { id: 'sleep', name: 'Light sleepers', text: 'Two fewer coral buds to wake', max: 3 },
    { id: 'net', name: 'Springy moss', text: 'One missed drop per garden bounces back up', max: 2 },
    { id: 'guest', name: 'A new face', text: '', max: 99 } // another gardener takes over
  ];
  // The three on offer after garden n. The same run always offers the same ones, so leaving and coming back changes nothing.
  function offer(seed, n, have = {}, gardener = 0, ready = []) {
    const r = rng(seed ^ (n * 7907 + 77)), others = ready.filter(g => g !== gardener), pool = GIFTS.filter(q => (have[q.id] || 0) < q.max && (q.id !== 'guest' || others.length)).map(q => q.id), out = [];
    while (out.length < 3 && pool.length) out.push(pool.splice(Math.floor(r() * pool.length), 1)[0]);
    return { ids: out, guest: out.includes('guest') ? others[Math.floor(r() * others.length)] : null };
  }

  // ---------- geometry ----------
  function place(p, t) {
    const m = p.m;
    if (!m) return;
    if (m.k !== 'slide') {
      const sw = m.k === 'swing', a = sw ? m.amp * Math.sin(m.w * t) : m.w * t, v = sw ? m.amp * m.w * Math.cos(m.w * t) : m.w, c = Math.cos(a), s = Math.sin(a), dx = p.x0 - m.cx, dy = p.y0 - m.cy;
      p.x = m.cx + dx * c - dy * s; p.y = m.cy + dx * s + dy * c; p.a = p.a0 + a;
      p.vx = -v * (p.y - m.cy); p.vy = v * (p.x - m.cx);
    } else { p.x = p.x0 + m.ax * Math.sin(m.w * t); p.vx = m.ax * m.w * Math.cos(m.w * t); }
  }
  function nearest(p, x, y) {
    if (!p.h) return [p.x, p.y];
    const c = Math.cos(p.a), s = Math.sin(p.a), d = Math.max(-p.h, Math.min(p.h, (x - p.x) * c + (y - p.y) * s));
    return [p.x + c * d, p.y + s * d];
  }
  const thick = p => p.r || (p.h ? LEAF : BUD);
  // Bounces ball b off peg p. Returns true on contact.
  function collide(b, p, bounce = .76, pass = false) {
    const reach = (b.r || R) + thick(p), qx = b.x - p.x, qy = b.y - p.y, far = reach + p.h;
    if (qx * qx + qy * qy > far * far) return false;
    const [nx0, ny0] = nearest(p, b.x, b.y);
    let nx = b.x - nx0, ny = b.y - ny0, d = Math.hypot(nx, ny);
    if (d >= reach) return false;
    if (pass) return true;
    if (d < 1e-6) { nx = 0; ny = -1; d = 1; }
    nx /= d; ny /= d; b.x = nx0 + nx * reach; b.y = ny0 + ny * reach;
    const pvx = p.vx || 0, pvy = p.vy || 0, vn = (b.vx - pvx) * nx + (b.vy - pvy) * ny;
    if (vn < 0) { b.vx -= (1 + bounce) * vn * nx; b.vy -= (1 + bounce) * vn * ny; }
    return true;
  }
  function push(b, streams) { for (const s of streams) if (Math.abs(b.x - s.x) < s.w / 2 && Math.abs(b.y - s.y) < s.h / 2) { b.vx += s.fx * DT; b.vy += s.fy * DT; if (s.fy < 0 && b.vy < -330) b.vy = -330; if (Math.abs(b.vx) > 420) b.vx *= .995; } }
  function walls(b) {
    let hit = false; const R = b.r || Core_R;
    if (b.x < R) { b.x = R; b.vx = Math.abs(b.vx) * .85; hit = true; }
    if (b.x > W - R) { b.x = W - R; b.vx = -Math.abs(b.vx) * .85; hit = true; }
    if (b.y < R) { b.y = R; b.vy = Math.abs(b.vy) * .6; hit = true; }
    return hit;
  }
  // Angle (0 = straight down, + = right) whose arc passes through a point.
  function aimAt(x, y) {
    const dx = Math.abs(x - ORIGIN.x), dy = y - ORIGIN.y;
    if (dx < .5) return 0;
    const k = G * dx * dx / (2 * SPEED * SPEED), disc = dx * dx - 4 * k * (k - dy);
    const u = disc < 0 ? 0 : (-dx + Math.sqrt(disc)) / (2 * k);
    return Math.sign(x - ORIGIN.x) * Math.max(0, Math.min(MAX_AIM, Math.PI / 2 - Math.atan(u)));
  }

  // ---------- game ----------
  class Game {
    constructor(level, gardener = 0, seed = (Math.random() * 1e9) | 0, gifts = {}) {
      Object.assign(this, { level, gardener, seed, t: 0, score: 0, drops: START_DROPS, balls: [], phase: 'aim', events: [], chain: 0, shot: 0, mercy: true, shots: 0, finale: false, extra: 0, pad: 0, longest: 0, trial: level.trial || null, tally: { chain: 0, shot: 0, caps: 0, catch: 0, hops: 0, rides: 0, splits: 0, banks: 0, air: 0, strings: 0, booms: 0, boss: 0 } });
      if (this.trial) this.drops = this.trial.drops; this.gifts = gifts; this.net = gifts.net || 0;
      const b = builder(); level.make(b); this.boss = level.boss ? { u: 0, dir: 1, at: -9 } : null; const F = level.boss && !level.boss.ax ? level.boss : null;
      this.caps = b.caps; this.holes = b.holes; this.streams = b.streams; this.clouds = b.clouds; this.prisms = b.prisms; this.rain = []; const kept = []; this.dropped = 0;
      for (const p of b.p) {
        const clash = F && Math.hypot(F.x - p.x, F.y - p.y) < BOSS_R + 18 + (p.h || 0) * .5 || this.holes.some(q => Math.hypot(q.x - p.x, q.y - p.y) < 27 + (p.h || 0) * .5) || this.caps.some(q => Math.hypot(q.x - p.x, q.y - p.y) < q.r + BUD + (p.h || 0) * .3) || this.prisms.some(q => Math.abs(q.y - p.y) < 31 && Math.abs(q.x - p.x) < 31 + (p.h || 0) * .4 + Math.abs(q.m?.ax || 0)) || this.clouds.some(q => Math.abs(q.y - p.y) < 25 && Math.abs(q.x - p.x) < (q.m?.ax ? Math.abs(q.m.ax) : 0) + 34) || !p.m && kept.some(q => { if (q.m) return false;
          for (const e of p.h ? [-1, 0, 1] : [0]) { const x = p.x + Math.cos(p.a) * p.h * e, y = p.y + Math.sin(p.a) * p.h * e, [nx, ny] = nearest(q, x, y);
            if (Math.hypot(x - nx, y - ny) < thick(p) + thick(q) - 1.5) return true; } return false; });
        if (clash || p.x < 12 || p.x > 388) { this.dropped++; continue; }
        kept.push({ ...p, x0: p.x, y0: p.y, a0: p.a, vx: 0, vy: 0, kind: 'sky', lit: false, gone: false, id: kept.length });
      }
      this.pegs = kept;
      const r = this.r = rng(level.daily ? level.daily + 7 : seed), ids = kept.map((_, i) => i);
      for (let i = ids.length - 1; i > 0; i--) { const j = Math.floor(r() * (i + 1)); [ids[i], ids[j]] = [ids[j], ids[i]]; }
      this.coralTotal = Math.min(level.share ? Math.round(kept.length * level.share) : level.coral, kept.length - 6); if (gifts.sleep) this.coralTotal = Math.max(5, this.coralTotal - 2 * gifts.sleep);
      ids.slice(0, this.coralTotal).forEach(i => kept[i].kind = 'coral');
      ids.slice(this.coralTotal).filter(i => kept[i].y > 230).slice(0, 2 + (gifts.green || 0)).forEach(i => kept[i].kind = 'power');
      if (level.frost) kept.forEach(p => { p.frost = p.kind !== 'power' && r() < level.frost; });
      this.moveBonus();
    }
    get coralLeft() { return this.pegs.reduce((n, p) => n + (p.kind === 'coral' && !p.lit && !p.gone), 0); }
    get mult() { const f = 1 - this.coralLeft / this.coralTotal; return f >= .92 ? 10 : f >= .8 ? 5 : f >= .6 ? 3 : f >= .4 ? 2 : 1; }
    get bossAt() { const f = this.level.boss, u = this.boss.u; return f.ax ? { x: f.x + f.ax * Math.sin(u), y: f.y + f.ay * Math.sin(u * 1.6 + .6) } : { x: f.x, y: f.y }; }
    get bossUp() { return !!this.boss && this.tally.boss < this.level.boss.n; }
    get potHalf() { return POT_HALF + 6 * (this.gifts.pot || 0); }
    get snailX() { return 200 + 135 * Math.sin(this.t * .95); }
    get snailV() { return Math.cos(this.t * .95); }
    moveBonus() {
      this.pegs.forEach(p => { if (p.kind === 'bonus' && !p.gone) p.kind = 'sky'; });
      const s = this.pegs.filter(p => p.kind === 'sky' && !p.gone);
      for (let i = 0; i <= (this.gifts.purple || 0) && s.length; i++) s.splice(Math.floor(this.r() * s.length), 1)[0].kind = 'bonus';
    }
    emit(type, o = {}) { this.events.push({ type, ...o }); }
    fire(a) {
      if (this.phase !== 'aim' || this.drops < 1) return false;
      this.drops--; this.shots++; this.chain = 0; this.shot = 0; this.extra = 0; this.shotT = 0; this.trio = 0; this.glowing = false; this.pad = 0; this.capHits = 0; this.hops = 0; this.rides = 0; this.splits = 0; this.banks = 0; this.booms = 0; this.strung = new Set(); this.cracks = 0; this.rain = [];
      this.balls = [this.ball(ORIGIN.x, ORIGIN.y, Math.sin(a) * SPEED, Math.cos(a) * SPEED)];
      this.phase = 'fly'; this.emit('fire'); return true;
    }
    ball(x, y, vx, vy) { return { x, y, vx, vy, stone: 0, pull: 0, sx: x, sy: y, st: 0, free: 0 }; }
    add(n) { this.score += n; this.shot += n; if (!this.finale) while (this.extra < EXTRA_AT.length && this.shot >= EXTRA_AT[this.extra]) { this.extra++; this.drops++; this.emit('extra'); } }
    light(p, b) {
      if (p.lit || p.gone) return;
      const m = this.mult; p.lit = true; p.frost = false; this.chain++;
      this.longest = Math.max(this.longest, this.chain);
      const pts = Math.floor(POINTS[p.kind] * this.chain * m * (this.glowing ? 2 : 1) * (4 + (this.gifts.gold || 0)) / 4); this.add(pts);
      this.emit('hit', { p, pts, chain: this.chain, vx: b.vx, vy: b.vy });
      if (!this.bulk) { this.trio = p.kind === 'coral' ? (this.trio || 0) + 1 : 0; if (this.trio === 3) this.skill('Coral trio', 2000 * m, p); if (p.kind === 'coral' && b.sides === 3) { b.sides = 0; this.skill('Side to side', 3000 * m, p); } }
      if (p.kind === 'coral' && b.free > 330 && this.chain > 1) { this.add(2500 * m); this.emit('long', { x: p.x, y: p.y, pts: 2500 * m }); }
      b.free = 0;
      if (p.kind === 'power') this.power(b);
      if (b.echo > 0 && !this.bulk && p.kind !== 'power') { let q, n = 130; for (const o of this.pegs) if (!o.lit && !o.gone) { const d = Math.hypot(o.x - p.x, o.y - p.y); if (d < n) { n = d; q = o; } } if (q) { b.echo--; this.emit('echo', { from: p, to: q }); this.bulk = true; this.light(q, b); this.bulk = false; } }
      if (p.m?.k === 'swing' && !this.bulk) this.strung?.add(p.m.cx);
      if (b.bang > 0 && !this.bulk && p.kind !== 'power') { b.bang--; this.emit('bang', { x: p.x, y: p.y, left: b.bang }); this.bulk = true; for (const o of this.pegs) if (!o.lit && !o.gone && Math.hypot(o.x - p.x, o.y - p.y) < 56) { this.light(o, b); this.booms++; } this.bulk = false; }
      if (p.kind === 'coral' && !this.finale && !this.boss && this.coralLeft === 0) { this.finale = true; this.pad = 0; this.emit('finale', { p }); }
    }
    skill(name, pts, at) { this.add(pts); this.emit('skill', { name, pts, x: at.x, y: at.y }); }
    // The firefly visits before every third drop, once past the first garden. A drop that touches it scores double until it lands.
    get firefly() { return !this.trial && !this.finale && !this.glowing && (this.level.world > 0 || !!this.level.daily || !!this.level.wild) && (this.gifts.glow ? this.shots % 2 === (this.phase === 'fly' ? 0 : 1) : this.shots % 3 === (this.phase === 'fly' ? 2 : 1)) && (this.phase === 'fly' || this.phase === 'aim'); }
    get fireflyAt() { const t = this.t + this.shots * 7; return { x: 200 + 128 * Math.sin(t * .52 + 1), y: 335 + 115 * Math.sin(t * .77) }; }
    power(b) {
      this.bulk = true; this.unleash(b); this.bulk = false;
    }
    unleash(b) {
      this.emit('power', { x: b.x, y: b.y, g: this.gardener });
      if (this.gardener === 0) this.balls.push(this.ball(b.x, b.y - 2, -b.vx || 60, -Math.abs(b.vy) * .8 - 60));
      if (this.gardener === 1) b.pull = 5;
      if (this.gardener === 2) b.stone += 10;
      if (this.gardener === 3 && !this.finale) this.pad = 3;
      if (this.gardener === 4) for (const p of this.pegs) if (!p.lit && !p.gone && Math.hypot(p.x - b.x, p.y - b.y) < 78) this.light(p, b);
      if (this.gardener === 5) b.lift = true;
      if (this.gardener === 6) { const y = b.y; for (const p of this.pegs) if (!p.lit && !p.gone && Math.abs(p.y - y) < 24) this.light(p, b); this.emit('ripple', { y }); }
      if (this.gardener === 7) b.big = 4;
      if (this.gardener === 9) b.echo = 6;
      if (this.gardener === 10) b.bang = 3;
      if (this.gardener === 8 && !this.finale) for (let i = 0; i < 7; i++) this.rain.push({ x: 38 + i * 54 + (this.r() - .5) * 34, y: 96 - this.r() * 70, vx: 0, vy: 330, free: 0 });
    }
    get riding() { return this.balls.some(b => b.on); }
    letGo() { let n = 0; for (const b of this.balls) if (b.on) { b.rideT = 0; n++; } return n > 0; } // a tap drops everything the clouds are holding
    shower() { // each raindrop blooms the first sleeping bud it lands on
      this.bulk = true;
      for (const q of [...this.rain]) { q.y += q.vy * DT; const p = this.pegs.find(p => !p.lit && !p.gone && Math.hypot(...nearest(p, q.x, q.y).map((v, i) => v - (i ? q.y : q.x))) < 13);
        if (p) { this.emit('plip', { x: q.x, y: q.y }); this.light(p, q); } if (p || q.y > 640 || this.finale) this.rain.splice(this.rain.indexOf(q), 1); }
      this.bulk = false;
    }
    step() {
      this.t += DT;
      for (const p of this.pegs) if (p.m && !p.gone) place(p, this.t);
      for (const c of this.caps) if (c.m) place(c, this.t);
      if (this.bossUp && this.level.boss.ax) this.boss.u += DT * this.level.boss.w * this.boss.dir;
      for (const c of this.clouds) if (c.m) place(c, this.t); for (const c of this.prisms) if (c.m) place(c, this.t);
      if (this.phase !== 'fly') return;
      this.shotT += DT; if (this.rain.length) this.shower();
      for (const b of [...this.balls]) {
        if (b.on) { const q = this.clouds[b.on - 1]; b.x = q.x; b.y = q.y - 7; b.rideT -= DT; b.free = 0; b.st = 0; b.sx = b.x; b.sy = b.y;
          if (b.rideT <= 0 || this.finale) { b.on = 0; b.y = q.y + 8; b.vx = (q.vx || 0) * .8; b.vy = 40; this.emit('leave', { x: b.x, y: b.y, c: q }); } continue; }
        b.vy += G * DT; push(b, this.streams);
        if (b.big > 0) { b.big -= DT; b.r = R * (1 + 1.3 * Math.min(1, (4 - b.big) * 5, b.big * 3)); if (b.big <= 0) b.r = 0; } // swells, then shrinks back
        if (b.pull > 0) {
          b.pull -= DT; let best, bd = 1e9;
          for (const p of this.pegs) if (p.kind === 'coral' && !p.lit && !p.gone) { const d = Math.hypot(p.x - b.x, p.y - b.y); if (d < bd) { bd = d; best = p; } }
          if (best) { b.vx += (best.x - b.x) / bd * 1000 * DT; b.vy += (best.y - b.y) / bd * 1000 * DT; }
        }
        const v = Math.hypot(b.vx, b.vy); if (v > 850) { b.vx *= 850 / v; b.vy *= 850 / v; }
        b.x += b.vx * DT; b.y += b.vy * DT; b.free += v * DT;
        if (b.lift) { b.vy = -560; b.vx *= .985; b.free = 0; if (b.y < 118) { b.lift = false; b.vy = -40; b.vx = (b.x < 200 ? 1 : -1) * 150; } walls(b); b.st = 0; b.sx = b.x; b.sy = b.y; continue; }
        b.hop = (b.hop || 0) - DT;
        if (b.hop <= 0 && (b.hops || 0) < 4) for (const h of this.holes) if (Math.hypot(h.x - b.x, h.y - b.y) < 13) { const o = this.holes[h.to]; this.hops++; this.emit('hop', { from: h, to: o }); b.x = o.x; b.y = o.y; b.hop = .4; b.hops = (b.hops || 0) + 1; b.sx = b.x; b.sy = b.y; b.st = 0; break; }
        if (walls(b)) { if (Math.abs(b.vx) > 30) this.banks++; b.sides = (b.sides || 0) | (b.x < 200 ? 1 : 2); this.emit('wall', { x: b.x, y: b.y, v }); }
        if (this.firefly) { const q = this.fireflyAt; if (Math.hypot(q.x - b.x, q.y - b.y) < 22 + (b.r || R)) { this.glowing = true; this.emit('firefly', { x: q.x, y: q.y }); } }
        if (!this.finale && !b.lift) { const i = this.clouds.findIndex((q, i) => !((b.rode || 0) >> i & 1) && ((b.x - q.x) / 33) ** 2 + ((b.y - q.y) / 18) ** 2 < 1); if (i >= 0) { b.on = i + 1; b.rode = (b.rode || 0) | 1 << i; b.rideT = 3.2; b.vx = 0; b.vy = 0; this.rides++; this.emit('ride', { x: b.x, y: b.y, c: this.clouds[i] }); continue; } } // each cloud carries a drop once
        if (!this.finale && this.prisms.length) { const i = this.prisms.findIndex((q, i) => !((b.split || 0) >> i & 1) && Math.hypot(b.x - q.x, b.y - q.y) < 19); // each prism splits a drop once
          if (i >= 0) { b.split = (b.split || 0) | 1 << i; const k = Math.max(240, Math.hypot(b.vx, b.vy)), a = Math.atan2(b.vy, b.vx); b.vx = Math.cos(a) * k; b.vy = Math.sin(a) * k;
            for (const d of [-.62, .62]) if (this.balls.length < 6) { const o = this.ball(b.x, b.y, Math.cos(a + d) * k, Math.sin(a + d) * k); o.split = b.split; o.rode = b.rode; o.sides = 0; this.balls.push(o); } this.splits++; this.emit('split', { x: b.x, y: b.y, c: this.prisms[i] }); } }
        for (const p of this.pegs) if (!p.gone) {
          const pass = b.stone > 0 && !p.lit;
          if (p.lit && b.stone > 0) continue;
          if (collide(b, p, .76, pass)) { if (!p.lit) { if (p.frost && !pass) { p.frost = false; p.thaw = this.t + .12; this.cracks++; this.add(10); this.emit('crack', { p }); } else if (!(p.thaw > this.t)) { if (pass) b.stone--; this.light(p, b); } } else { b.free = 0; if (v > 90) this.emit('bump', { p, v }); } }
        }
        for (const c of this.caps) if (collide(b, c, .9)) { // mushrooms always throw the drop back out
          const nx = (b.x - c.x) / Math.hypot(b.x - c.x, b.y - c.y), ny = (b.y - c.y) / Math.hypot(b.x - c.x, b.y - c.y), vn = b.vx * nx + b.vy * ny;
          const push = this.shotT > 30 ? 0 : 400; if (vn < push) { b.vx += (push - vn) * nx; b.vy += (push - vn) * ny; } // a tired mushroom lets go in the end
          if (Math.abs(b.vx) < 9) b.vx += (this.capHits % 2 ? -1 : 1) * (16 + this.capHits % 5 * 6); this.capHits++; // never straight up and down for ever
          this.emit('cap', { c, x: b.x, y: b.y });
        }
        if (this.bossUp && this.shotT < 25) { const q = this.bossAt; if (collide(b, { x: q.x, y: q.y, r: BOSS_R }, .9)) {
          const d = Math.hypot(b.x - q.x, b.y - q.y), nx = (b.x - q.x) / d, ny = (b.y - q.y) / d, vn = b.vx * nx + b.vy * ny, push = 300; if (vn < push) { b.vx += (push - vn) * nx; b.vy += (push - vn) * ny; }
          if (Math.abs(b.vx) < 9) b.vx += (this.tally.boss % 2 ? -1 : 1) * 24;
          if (this.t - this.boss.at > .35) { this.boss.at = this.t; this.boss.dir = -this.boss.dir; this.tally.boss++; this.add(2000); this.emit(this.bossUp ? 'boss' : 'free', { x: q.x, y: q.y, left: this.level.boss.n - this.tally.boss }); } } }
        this.floor(b);
        if (b.dead) { this.balls.splice(this.balls.indexOf(b), 1); continue; }
        b.st += DT;
        if (b.st > .9) { // resting drops clear whatever blooms are holding them up
          if (Math.hypot(b.x - b.sx, b.y - b.sy) < 16 || this.shotT > 22)
            for (const p of this.pegs) if (p.lit && !p.gone && Math.hypot(p.x - b.x, p.y - b.y) < 34 + p.h) { p.gone = true; this.emit('clear', { p }); }
          b.st = 0; b.sx = b.x; b.sy = b.y;
        }
      }
      if (!this.balls.length && !this.rain.length) this.end();
    }
    floor(b) {
      if (this.finale) {
        for (let i = 1; i < 5; i++) collide(b, { x: i * 80, y: RIM_Y + 4, h: 0 }, .6);
        if (b.y > RIM_Y + 14) { const i = Math.max(0, Math.min(4, Math.floor(b.x / 80))); b.dead = true; this.add(POTS[i]); this.emit('pot', { i, x: i * 80 + 40, pts: POTS[i] }); }
        return;
      }
      if (this.pad > 0 && b.y > 628 && b.vy > 0) { this.pad--; b.vy = -Math.max(430, b.vy * .8); b.vx += (200 - b.x) * .3; this.emit('pad', { x: b.x }); return; }
      const x = this.snailX;
      if (this.trial?.noSnail) { if (b.y > H + 20) { b.dead = true; this.emit('lost', { x: b.x }); } return; }
      for (const s of [-1, 1]) if (collide(b, { x: x + s * (this.potHalf + 4), y: RIM_Y + 2, h: 0 }, .7)) b.rim = 1, this.emit('wall', { x: b.x, y: b.y, v: 200 });
      if (b.y > RIM_Y + 4 && b.y < RIM_Y + 24 && Math.abs(b.x - x) < this.potHalf) { b.dead = true; this.drops++; this.tally.catch++; this.emit('catch', { x }); if (b.rim) this.skill('Rim shot', 5000, { x, y: RIM_Y - 60 }); }
      else if (this.net > 0 && b.y > H - 12 && b.vy > 0) { this.net--; b.vy = -640; b.vx = b.vx * .5 + (200 - b.x) * .3; this.emit('net', { x: b.x }); }
      else if (b.y > H + 20) { b.dead = true; this.emit('lost', { x: b.x }); }
    }
    end() {
      const lit = this.pegs.filter(p => p.lit && !p.gone);
      lit.forEach(p => p.gone = true);
      this.cleared = lit;
      if (this.chain === 0 && !this.cracks && this.mercy) { this.mercy = false; this.drops++; this.emit('mercy'); }
      const T = this.tally, q = this.trial; T.chain = Math.max(T.chain, this.chain); T.shot = Math.max(T.shot, this.shot); T.caps = Math.max(T.caps, this.capHits); T.hops = Math.max(T.hops, this.hops); T.rides = Math.max(T.rides, this.rides); T.splits = Math.max(T.splits, this.splits); T.banks = Math.max(T.banks, this.banks); T.strings = Math.max(T.strings, this.strung?.size || 0); T.booms = Math.max(T.booms, this.booms || 0); T.air = Math.max(T.air, Math.floor(this.shotT));
      if (q && q.goal !== 'clear') { this.dropsLeft = this.drops; this.full = false; this.phase = T[q.goal] >= q.n ? 'won' : this.finale || this.drops < 1 ? 'lost' : 'aim'; }
      else if (this.finale) {
        this.phase = 'won'; this.dropsLeft = this.drops; this.full = this.pegs.every(p => p.gone);
        this.bonus = this.drops * 10000 + (this.full ? 50000 : 0); this.score += this.bonus;
      } else this.phase = this.drops > 0 ? 'aim' : 'lost';
      if (this.phase === 'aim') this.moveBonus();
      this.emit('end', { chain: this.chain, shot: this.shot });
    }
    // Dotted aim guide: the real physics, up to the first contact.
    trace(a, max = 260, after = 0) {
      const b = { x: ORIGIN.x, y: ORIGIN.y, vx: Math.sin(a) * SPEED, vy: Math.cos(a) * SPEED }, out = [];
      let since = 99, hop = 0; const live = [...this.pegs.filter(p => !p.gone), ...this.caps]; let len = 0;
      for (let i = 0; i < 400; i++) {
        b.vy += G * DT; push(b, this.streams); b.x += b.vx * DT; b.y += b.vy * DT; len += Math.hypot(b.vx, b.vy) * DT;
        walls(b); if (hop-- < 0) for (const h of this.holes) if (Math.hypot(h.x - b.x, h.y - b.y) < 13) { b.x = this.holes[h.to].x; b.y = this.holes[h.to].y; hop = 96; break; }
        if (i % 5 === 0) out.push([b.x, b.y]);
        if (this.prisms.some(q => Math.hypot(b.x - q.x, b.y - q.y) < 19)) { out.push([b.x, b.y]); out.hit ??= out.length - 1; break; }
        if (this.clouds.some(q => ((b.x - q.x) / 33) ** 2 + ((b.y - q.y) / 18) ** 2 < 1)) { out.push([b.x, b.y]); out.hit ??= out.length - 1; break; }
        since++; const p = live.find(p => collide(b, p, 1, true));
        if (p && since < 14) collide(b, p, .76);
        else if (p) { out.push([b.x, b.y]); if (out.hit || !after) { out.hit ??= out.length - 1; break; } out.hit = out.length - 1; collide(b, p, p.r ? .9 : .76); max = len + after; since = 0; }
        if (len > max || b.y > 640) break;
      }
      return out;
    }
    save() { return { ...(Object.keys(this.gifts).length ? { gifts: this.gifts, net: this.net } : {}), ...(this.boss ? { boss: [this.boss.u, this.boss.dir] } : {}), n: this.shots, g: this.gardener, seed: this.seed, t: this.t, score: this.score, drops: this.drops, mercy: this.mercy, longest: this.longest, tally: this.tally, k: this.pegs.map(p => p.kind[0]).join(''), x: this.pegs.map(p => p.gone ? 1 : 0).join(''), f: this.pegs.map(p => p.frost ? 1 : 0).join('') }; }
    static load(level, s) { // moving things catch up on the next step
      const g = new Game(level, s.g, s.seed, s.gifts); g.net = s.net || 0; if (g.boss && s.boss) [g.boss.u, g.boss.dir] = s.boss;
      if (s.k.length !== g.pegs.length) return null;
      const K = { s: 'sky', c: 'coral', b: 'bonus', p: 'power' };
      g.pegs.forEach((p, i) => { p.kind = K[s.k[i]]; p.gone = s.x[i] === '1'; p.lit = p.gone; p.frost = s.f?.[i] === '1'; });
      g.coralTotal = g.pegs.filter(p => p.kind === 'coral').length;
      Object.assign(g, { shots: s.n || 0, t: s.t, score: s.score, drops: s.drops, mercy: s.mercy, longest: s.longest || 0, tally: { ...g.tally, ...s.tally } });
      return g;
    }
  }
  // A challenge is a daily garden with a score to beat, as 14 letters: "c", the day (5, base 36), the score (6), a check (2).
  const seal = s => [...s].reduce((h, q) => (h * 31 + q.charCodeAt(0)) % 1296, 7).toString(36).padStart(2, '0');
  const dareCode = (day, score) => { const s = 'c' + day.toString(36).padStart(5, '0') + score.toString(36).padStart(6, '0'); return s + seal(s); };
  function readDare(s) {
    s = String(s || '').replace(/[^0-9a-z]/gi, '').toLowerCase(); if (!/^c[0-9a-z]{13}$/.test(s) || seal(s.slice(0, 12)) !== s.slice(12)) return null;
    const day = parseInt(s.slice(1, 6), 36), score = parseInt(s.slice(6, 12), 36), m = Math.floor(day / 100) % 100, d = day % 100;
    return day > 20250000 && day < 21000000 && m > 0 && m < 13 && d > 0 && d < 32 && score > 0 && score < 1e8 ? { day, score, code: s } : null;
  }
  const dareLevel = code => { const q = readDare(code); return { ...dailyLevel(q.day), dare: q }; };

  return { dareCode, readDare, dareLevel, W, H, R, DT, EXTRA_AT, ORIGIN, RIM_Y, POT_HALF, POTS, BUD, LEAF, LEVELS, TRIALS, trialLevel, FINALES, finaleLevel, BOSS_R, START_DROPS, Game, dailyLevel, wildLevel, GIFTS, offer, PICTURES, aimAt, rng };
})();
if (typeof module !== 'undefined') module.exports = Core;
