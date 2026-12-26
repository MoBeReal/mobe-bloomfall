// Everything drawn: scenery, buds, characters.
const Art = (() => {
  const TAU = Math.PI * 2;
  const KIND = {
    sky: { a: '#a9dcf0', b: '#5fa9d6', line: '#eefaff', core: '#fff3b8' },
    coral: { a: '#ff8a62', b: '#f2413a', line: '#fff1dc', core: '#ffd75e' },
    power: { a: '#d9f26a', b: '#7fc02c', line: '#fbffd9', core: '#ffffff' },
    bonus: { a: '#f3b6ff', b: '#b461e0', line: '#fff0ff', core: '#ffe27a' }
  };
  const DROPS = [ // looks for the drop, opened by flowers won
    { name: 'Dew', at: 0, col: '#e4f8ff', glow: '#7fd4ff', edge: '#0a55b8', trail: '#dff6ff' },
    { name: 'Honey', at: 5, col: '#ffe08a', glow: '#ff9a1c', edge: '#a04a00', trail: '#ffd36a' },
    { name: 'Berry', at: 12, col: '#ffc0e8', glow: '#e0309a', edge: '#7a0a5c', trail: '#ff9ad8' },
    { name: 'Mint', at: 20, col: '#d8ffe0', glow: '#2fd08a', edge: '#0a6a4a', trail: '#a8ffd0' },
    { name: 'Ember', at: 30, col: '#fff0c0', glow: '#ff5a1c', edge: '#8a1200', trail: '#ffb06a', sparks: 'coral' },
    { name: 'Midnight', at: 40, col: '#b8b0ff', glow: '#4a3ae0', edge: '#0a0838', trail: '#b0a8ff', sparks: 'sky' },
    { name: 'Prism', at: 50, prism: true, col: '#ffffff', glow: '#ffffff', edge: '#6a4ae0', trail: '#ffffff', sparks: 'bonus' },
    { name: 'Lantern', notes: 6, col: '#fdffc0', glow: '#c8e020', edge: '#4a5a00', trail: '#f0ff8a', sparks: 'power' },
    { name: 'Aurora', notes: 12, col: '#c8fff0', glow: '#18c8c0', edge: '#5a1a9a', trail: '#8affd8', sparks: 'bonus' }
  ];
  const WORLDS = [
    { name: 'The glasshouse', sky: ['#4aa6cc', '#3a8a80'], far: '#5aa888', mid: '#2f7f90', near: '#1d5a50', ground: '#5b3a2e', soil: '#432821', glow: '#8fe0c0' },
    { name: 'The lily pond', sky: ['#2391b0', '#0d4a78'], far: '#1d7ea3', mid: '#156890', near: '#0b3a60', ground: '#2c6a5c', soil: '#174a49', glow: '#a5ecf2' },
    { name: 'The dusk meadow', sky: ['#a34f7c', '#4a2358'], far: '#87406f', mid: '#6b3164', near: '#3a1a48', ground: '#54335a', soil: '#38203f', glow: '#ffc3a0' },
    { name: 'The moon orchard', sky: ['#4b52a8', '#232258'], far: '#424795', mid: '#34377d', near: '#1b1a47', ground: '#343a6b', soil: '#22244d', glow: '#e6e4ff' },
    { name: 'The mushroom hollow', sky: ['#5f9a55', '#1f4a3a'], far: '#4c8650', mid: '#2d6247', near: '#173a30', ground: '#5b4a2e', soil: '#3a2c20', glow: '#e4f7a0' },
    { name: 'The winter garden', sky: ['#33499c', '#7fa2e0'], far: '#5a78c4', mid: '#3a55a0', near: '#22356e', ground: '#cfe0fa', soil: '#7f97c8', glow: '#ffffff' },
    { name: 'The tide garden', sky: ['#17a6b8', '#123a86'], far: '#1678a4', mid: '#1b5a94', near: '#0c2c62', ground: '#e0c090', soil: '#a07a5c', glow: '#9ff5ff' },
    { name: 'The canyon garden', sky: ['#2f96bc', '#c8b8c0'], far: '#a0708c', mid: '#74446a', near: '#4a2444', ground: '#d08a58', soil: '#8a4630', glow: '#ffe2a8' },
    { name: 'The cloud terrace', sky: ['#7a8cf0', '#ffd0d8'], far: '#c0a8e8', mid: '#7a6cc0', near: '#4a4488', ground: '#7cc88a', soil: '#8a78b4', glow: '#fff4ff' },
    { name: 'The crystal cave', sky: ['#3a2278', '#165a78'], far: '#4a3090', mid: '#35206e', near: '#1a1044', ground: '#3f8a88', soil: '#35245c', glow: '#9af4ff' },
    { name: 'The blossom court', sky: ['#5ab8c8', '#f0d8e0'], far: '#8ab8b0', mid: '#5a9a94', near: '#2a5a5e', ground: '#8ab070', soil: '#6a5a58', glow: '#ffe4f0' }
  ];
  const el = (c, x, y, rx, ry, rot = 0) => { c.beginPath(); c.ellipse(x, y, rx, ry, rot, 0, TAU); };
  const lin = (c, x0, y0, x1, y1, a, b) => { const g = c.createLinearGradient(x0, y0, x1, y1); g.addColorStop(0, a); g.addColorStop(1, b); return g; };

  function leafShape(c, len, wid) {
    c.beginPath(); c.moveTo(0, 0);
    c.bezierCurveTo(len * .25, -wid, len * .75, -wid * .8, len, 0);
    c.bezierCurveTo(len * .75, wid * .8, len * .25, wid, 0, 0);
  }
  function bigLeaf(c, x, y, rot, len, wid, fill, vein) {
    c.save(); c.translate(x, y); c.rotate(rot); c.fillStyle = fill; leafShape(c, len, wid); c.fill();
    c.strokeStyle = vein; c.lineWidth = Math.max(1, wid * .05); c.beginPath(); c.moveTo(0, 0); c.lineTo(len * .92, 0);
    for (let i = 1; i < 6; i++) { const a = len * i / 7; for (const s of [-1, 1]) { c.moveTo(a, 0); c.quadraticCurveTo(a + len * .07, s * wid * .25, a + len * .13, s * wid * .5); } }
    c.stroke(); c.restore();
  }
  function flower(c, x, y, r, n, col, rot = 0) {
    c.save(); c.translate(x, y); c.rotate(rot);
    for (let i = 0; i < n; i++) { c.save(); c.rotate(i / n * TAU); c.fillStyle = lin(c, 0, 0, r, 0, col.b, col.a); el(c, r * .58, 0, r * .46, r * .34); c.fill(); c.strokeStyle = col.line; c.lineWidth = r * .06; c.globalAlpha = .55; c.stroke(); c.restore(); }
    c.fillStyle = col.core; el(c, 0, 0, r * .27, r * .27); c.fill(); c.fillStyle = 'rgba(120,60,0,.25)'; el(c, r * .05, r * .07, r * .16, r * .14); c.fill(); c.restore();
  }

  // Scenery in world units; x0..x1, y0..y1 is the visible area around the 400x700 field.
  function scene(c, world, x0, y0, x1, y1) {
    const w = WORLDS[world], G = 676, wd = x1 - x0, r = Core.rng(world * 97 + 5);
    c.fillStyle = lin(c, 0, y0, 0, G, w.sky[0], w.sky[1]); c.fillRect(x0, y0, wd, y1 - y0);
    if (world === 0) {
      c.strokeStyle = w.far; c.lineWidth = 5;
      for (let cx = 200 - Math.ceil((200 - x0) / 280) * 280; cx < x1 + 280; cx += 280) {
        c.fillStyle = 'rgba(190,245,215,.10)'; c.beginPath(); c.moveTo(cx - 130, G); c.lineTo(cx - 130, 230); c.arc(cx, 230, 130, Math.PI, TAU); c.lineTo(cx + 130, G); c.fill();
        c.stroke(); c.beginPath(); c.moveTo(cx, 100); c.lineTo(cx, G); for (const y of [230, 380, 530]) { c.moveTo(cx - 130, y); c.lineTo(cx + 130, y); } c.stroke();
      }
      c.fillStyle = 'rgba(215,255,225,.07)'; for (const x of [-90, 130, 330]) { c.beginPath(); c.moveTo(x + 120, y0); c.lineTo(x + 210, y0); c.lineTo(x + 40, G); c.lineTo(x - 110, G); c.fill(); }
    }
    if (world === 1) {
      c.fillStyle = 'rgba(220,250,255,.16)'; el(c, 300, 130, 58, 58); c.fill();
      for (const [y, col, amp] of [[330, w.far, 34], [400, w.mid, 26]]) { c.fillStyle = col; c.beginPath(); c.moveTo(x0, G); for (let x = x0; x <= x1 + 8; x += 8) c.lineTo(x, y + Math.sin(x / 90 + y) * amp + Math.sin(x / 37) * amp * .3); c.lineTo(x1, G); c.fill(); }
      c.fillStyle = lin(c, 0, 470, 0, G, '#1a7f9e', '#0e4d74'); c.fillRect(x0, 470, wd, G - 470);
      c.fillStyle = 'rgba(190,240,250,.13)'; for (let i = 0; i < wd / 16; i++) { el(c, x0 + r() * wd, 482 + r() * 180, 18 + r() * 34, 1.6); c.fill(); }
      for (let i = 0; i < wd / 80; i++) { const x = x0 + r() * wd, y = 520 + r() * 130; c.fillStyle = '#1c7a78'; el(c, x, y, 34, 9); c.fill(); c.fillStyle = '#27908a'; el(c, x - 2, y - 2, 30, 7); c.fill(); }
    }
    if (world === 2) {
      c.fillStyle = lin(c, 0, 90, 0, 290, 'rgba(255,205,160,.5)', 'rgba(255,150,140,.12)'); el(c, 90, 210, 92, 92); c.fill();
      for (const [y, col, k] of [[340, w.far, 110], [430, w.mid, 80], [540, '#542856', 60]]) { c.fillStyle = col; c.beginPath(); c.moveTo(x0, G); for (let x = x0; x <= x1 + 8; x += 8) c.lineTo(x, y + Math.sin(x / k + y) * 30); c.lineTo(x1, G); c.fill(); }
      c.strokeStyle = '#7a3b6c'; c.lineWidth = 1.6; for (let i = 0; i < wd / 5; i++) { const x = x0 + r() * wd, h = 30 + r() * 60; c.beginPath(); c.moveTo(x, G); c.quadraticCurveTo(x, G - h * .6, x + 12, G - h); c.stroke(); }
    }
    if (world === 4) { c.fillStyle = w.far; for (let x = x0 - 20; x < x1; x += 95) { c.beginPath(); c.moveTo(x, y0); c.lineTo(x + 34, y0); c.lineTo(x + 46, G); c.lineTo(x - 12, G); c.fill(); } }
    if (world === 3) {
      c.fillStyle = 'rgba(235,232,255,.10)'; el(c, 205, 270, 172, 172); c.fill(); c.fillStyle = 'rgba(235,232,255,.16)'; el(c, 205, 270, 138, 138); c.fill();
      c.fillStyle = 'rgba(60,60,140,.18)'; for (const [x, y, q] of [[160, 220, 26], [250, 300, 34], [190, 340, 15], [255, 205, 13]]) { el(c, x, y, q, q); c.fill(); }
      c.fillStyle = '#fff'; for (let i = 0; i < wd / 7; i++) { c.globalAlpha = .2 + r() * .4; el(c, x0 + r() * wd, y0 + r() * 420, .9, .9); c.fill(); } c.globalAlpha = 1;
      for (const [col, y, s] of [[w.far, 560, .7], [w.mid, 620, 1]]) for (let x = x0 - 20 + (s * 50); x < x1 + 60; x += 125 * s) { c.fillStyle = col; c.beginPath(); c.moveTo(x - 9 * s, G); c.quadraticCurveTo(x - 4, y, x - 26 * s, y - 60 * s); c.lineTo(x + 24 * s, y - 56 * s); c.quadraticCurveTo(x + 5, y, x + 10 * s, G); c.fill(); for (const [dx, dy, q] of [[-30, -72, 32], [22, -78, 36], [-4, -104, 34]]) { el(c, x + dx * s, y + dy * s, q * s, q * s * .85); c.fill(); } }
      c.fillStyle = w.mid; c.fillRect(x0, 640, wd, 40);
    }
    // foreground foliage hugging the edges
    const vein = 'rgba(255,255,255,.09)';
    for (const [ex, d] of [[x0, 1], [x1, -1]]) {
      const s = Math.min(1.5, Math.max(.62, (wd - 400) / 500 + .62));
      const base = d > 0 ? 0 : Math.PI;
      [[90, .25, 95], [150, .5, 70], [560, -.55, 105], [620, -.25, 120], [650, -.9, 90]].forEach(([y, a, l], i) => bigLeaf(c, ex - d * 14, y < 300 ? y0 + y : y, base + a * d, l * s, l * .24 * s, i % 2 ? w.near : w.mid, vein));
    }
    if (wd > 440) for (const x of [-7, 407]) {
      c.strokeStyle = w.near; c.lineWidth = 9; c.beginPath(); for (let y = y0; y <= G; y += 6) c.lineTo(x + Math.sin(y / 26) * 2.4, y); c.stroke();
      c.strokeStyle = w.glow; c.globalAlpha = .35; c.lineWidth = 2; c.beginPath(); for (let y = y0; y <= G; y += 6) c.lineTo(x - 2 + Math.sin(y / 26) * 2.4, y); c.stroke(); c.globalAlpha = 1;
      for (let y = 40; y < G; y += 58) bigLeaf(c, x, y, x < 0 ? Math.PI + .5 : -.5, 26, 8, w.far, vein);
    }
    c.fillStyle = lin(c, 0, G, 0, y1, w.ground, w.soil); c.beginPath(); c.moveTo(x0, y1 + 2); for (let x = x0; x <= x1 + 6; x += 6) c.lineTo(x, G + Math.sin(x / 31) * 2); c.lineTo(x1 + 6, y1 + 2); c.fill();
    c.fillStyle = 'rgba(255,255,255,.12)'; for (let i = 0; i < wd / 14; i++) { el(c, x0 + r() * wd, G + 9 + r() * Math.max(12, y1 - G - 9), 1 + r() * 2.4, 1 + r()); c.fill(); }
  }

  // ---------- buds ----------
  function bud(c, kind, open) { // drawn around 0,0
    const k = KIND[kind];
    if (open) {
      c.fillStyle = k.a; c.globalAlpha = .28; el(c, 0, 0, 17, 17); c.fill(); c.globalAlpha = 1;
      flower(c, 0, 0, 14.5, kind === 'coral' ? 6 : kind === 'bonus' ? 8 : 5, k, -.3); return;
    }
    c.fillStyle = 'rgba(0,15,30,.28)'; el(c, 1.5, 2.8, 8.8, 8.8); c.fill();
    c.fillStyle = k.line; el(c, 0, 0, 8.8, 8.8); c.fill();
    c.fillStyle = lin(c, -5, -8, 5, 8, k.a, k.b); el(c, 0, 0, 7.4, 7.4); c.fill();
    c.save(); el(c, 0, 0, 7.4, 7.4); c.clip();
    c.strokeStyle = k.line; c.lineWidth = 1.2; c.globalAlpha = .75; c.beginPath();
    if (kind === 'coral') { c.fillStyle = k.line; c.globalAlpha = .95; c.beginPath(); c.moveTo(-4.4, -3.6); c.lineTo(-1.9, -1.4); c.lineTo(0, -4.8); c.lineTo(1.9, -1.4); c.lineTo(4.4, -3.6); c.bezierCurveTo(5.2, 2.4, 2.6, 4.8, 0, 4.8); c.bezierCurveTo(-2.6, 4.8, -5.2, 2.4, -4.4, -3.6); c.fill(); }
    else if (kind === 'sky') { c.globalAlpha = .4; c.fillStyle = k.line; el(c, 0, 1.2, 3.4, 3.4); c.fill(); }
    c.restore();
    if (kind === 'power') { c.fillStyle = '#fff'; c.beginPath(); for (let i = 0; i < 10; i++) { const a = i / 10 * TAU - Math.PI / 2, q = i % 2 ? 2.3 : 5.4; c.lineTo(Math.cos(a) * q, Math.sin(a) * q); } c.fill(); }
    if (kind === 'bonus') { c.fillStyle = '#ffe27a'; c.save(); c.rotate(Math.PI / 4); c.fillRect(-3, -3, 6, 6); c.restore(); }
    c.fillStyle = 'rgba(255,255,255,.6)'; el(c, -2.8, -4.3, 2.4, 1.3, -.6); c.fill();
  }
  function leafBud(c, kind, open, h) { // capsule from -h..h, 10 thick
    const k = KIND[kind], L = h + 5;
    const pod = (o, f) => { c.fillStyle = f; c.beginPath(); c.moveTo(-L - o, 0); c.bezierCurveTo(-L * .7, -6.5 - o, L * .7, -6.5 - o, L + o, 0); c.bezierCurveTo(L * .7, 6.5 + o, -L * .7, 6.5 + o, -L - o, 0); c.fill(); };
    if (open) { c.globalAlpha = .28; pod(5, k.a); c.globalAlpha = 1; }
    else { c.save(); c.translate(1, 2.5); pod(1, 'rgba(0,15,30,.28)'); c.restore(); }
    pod(1.4, k.line); pod(0, lin(c, 0, -5, 0, 5, k.a, k.b));
    c.strokeStyle = k.line; c.lineWidth = 1.1; c.globalAlpha = .8; c.beginPath(); c.moveTo(-L * .8, 0); c.lineTo(L * .8, 0);
    if (kind === 'coral') for (let x = -h * .6; x <= h * .7; x += h * .6) { c.moveTo(x, 0); c.lineTo(x + 3, -3); c.moveTo(x, 0); c.lineTo(x + 3, 3); }
    c.stroke(); c.globalAlpha = 1;
    if (open) { flower(c, -h * .62, 0, 7.5, 5, k); flower(c, h * .62, 0, 7.5, 5, k, .5); }
    else if (kind === 'power' || kind === 'bonus') { c.fillStyle = kind === 'power' ? '#fff' : '#ffe27a'; el(c, 0, 0, 3.2, 3.2); c.fill(); }
  }

  // ---------- characters ----------
  const eye = (c, x, y, r, look = 0) => { c.fillStyle = '#fff'; el(c, x, y, r, r * 1.1); c.fill(); c.fillStyle = '#23192e'; el(c, x + r * .25 + look * r * .3, y + r * .1, r * .55, r * .65); c.fill(); c.fillStyle = '#fff'; el(c, x + r * .1 + look * r * .3, y - r * .2, r * .2, r * .2); c.fill(); };
  const smile = (c, x, y, r) => { c.strokeStyle = '#23192e'; c.lineWidth = r * .32; c.lineCap = 'round'; c.beginPath(); c.arc(x, y, r, .3, Math.PI - .3); c.stroke(); };

  // Snail with a pot for a shell. Pot rim sits at y=-30, ground at y=0; faces +x.
  function snail(c, t, dir = 1, happy = 0) {
    c.save(); c.scale(dir, 1); const st = Math.sin(t * 6) * 1.5;
    c.fillStyle = 'rgba(0,0,0,.22)'; el(c, 3, 1, 46, 4); c.fill();
    c.fillStyle = lin(c, 0, -26, 0, 0, '#ffd9a0', '#e79a5c');
    c.beginPath(); c.moveTo(-46 - st, 0); c.quadraticCurveTo(-28, -12, -10, -9); c.lineTo(24, -9); c.quadraticCurveTo(32, -11, 33, -25); c.quadraticCurveTo(36, -39, 48, -36); c.quadraticCurveTo(60, -32, 56, -18); c.quadraticCurveTo(52, -2, 40 + st, 0); c.closePath(); c.fill();
    c.strokeStyle = '#e79a5c'; c.lineWidth = 3; c.lineCap = 'round'; c.beginPath(); c.moveTo(43, -34); c.lineTo(40 + st, -47); c.moveTo(51, -34); c.lineTo(54 + st, -47); c.stroke();
    eye(c, 40 + st, -48, 4.4, .6); eye(c, 54 + st, -48, 4.4, .6); smile(c, 49, -23, 4 + happy * 2);
    c.fillStyle = 'rgba(242,65,58,.35)'; el(c, 43, -21, 2.6, 1.8); c.fill();
    // pot
    c.fillStyle = lin(c, -26, 0, 26, 0, '#f08a5d', '#b8492f'); c.beginPath(); c.moveTo(-27, -24); c.lineTo(27, -24); c.lineTo(19, -4); c.lineTo(-19, -4); c.fill();
    c.fillStyle = 'rgba(255,240,215,.75)'; c.beginPath(); for (let i = 0; i < 5; i++) { const x = -18 + i * 9; c.moveTo(x - 3.6, -12); c.lineTo(x, -17); c.lineTo(x + 3.6, -12); } c.fill();
    c.fillStyle = lin(c, -34, 0, 34, 0, '#ffa677', '#cf5a3a'); c.beginPath(); c.roundRect(-34, -31, 68, 9, 4); c.fill();
    c.restore();
  }
  const GARDENERS = [
    { name: 'Zuzu', kind: 'bee', power: 'Twin drop', text: 'splits your drop in two' },
    { name: 'Nim', kind: 'moth', power: 'Moon pull', text: 'draws the drop towards coral buds' },
    { name: 'Bram', kind: 'beetle', power: 'Stone seed', text: 'ploughs straight through ten buds' },
    { name: 'Odo', kind: 'frog', power: 'Lily spring', text: 'bounces the drop back up three times' },
    { name: 'Pim', kind: 'ladybird', power: 'Petal pop', text: 'blooms every bud close by' },
    { name: 'Wren', kind: 'robin', power: 'Second wind', text: 'carries the drop back to the top' },
    { name: 'Coco', kind: 'crab', power: 'Ripple', text: 'blooms a whole row at once' },
    { name: 'Fenn', kind: 'fox', power: 'Big drop', text: 'swells your drop to double size' },
    { name: 'Tilly', kind: 'lamb', power: 'Rain shower', text: 'rains on seven more buds' },
    { name: 'Kiko', kind: 'bat', power: 'Echo', text: 'wakes a second bud with each of the next six' },
    { name: 'Bao', kind: 'panda', power: 'Firecrackers', text: 'makes the next three buds you hit go off with a bang' }
  ];
  // Portraits about 44 units wide, centred on 0,0.
  function gardener(c, i, t = 0, cheer = 0) {
    if (i === 10) { c.save(); c.fillStyle = '#2c2a3c'; for (const s of [-1, 1]) { el(c, s * 11, -10, 5.5, 5.5); c.fill(); } c.fillStyle = '#fff'; el(c, 0, 2, 16, 14); c.fill(); c.fillStyle = '#2c2a3c'; for (const s of [-1, 1]) { el(c, s * 6, 1, 5, 6, s * .4); c.fill(); } el(c, 0, 6, 2.2, 1.6); c.fill(); for (const s of [-1, 1]) eye(c, s * 5.6, 0, 3.2); smile(c, 0, 8, 2.6); c.restore(); return; }
    if (i === 9) { c.save(); for (const s of [-1, 1]) { c.fillStyle = '#7458b8'; c.beginPath(); c.moveTo(s * 8, -4); c.lineTo(s * 26, -12); c.lineTo(s * 21, 6); c.lineTo(s * 10, 8); c.fill(); c.beginPath(); c.moveTo(s * 2, -8); c.lineTo(s * 11, -22); c.lineTo(s * 12, -4); c.fill(); } c.fillStyle = '#9a80d8'; el(c, 0, 3, 14, 13); c.fill(); for (const s of [-1, 1]) eye(c, s * 5, 0, 4); smile(c, 0, 8, 3); c.restore(); return; }
    if (i === 8) { c.save(); c.fillStyle = '#fff'; for (let k = 0; k < 11; k++) { el(c, Math.cos(k * .571) * 13, Math.sin(k * .571) * 12, 6.5, 6.5); c.fill(); } c.fillStyle = '#ffe0d0'; el(c, 0, 3, 11, 11); c.fill(); for (const s of [-1, 1]) { el(c, s * 15, 1, 6, 3); c.fill(); } for (const s of [-1, 1]) eye(c, s * 4.8, 0, 3.8); smile(c, 0, 7, 3); c.restore(); return; }
    if (i === 7) { c.save(); for (const s of [-1, 1]) { c.fillStyle = '#f0b070'; c.beginPath(); c.moveTo(s * 3, -8); c.lineTo(s * 19, -23); c.lineTo(s * 13, 2); c.fill(); c.fillStyle = '#ffd8c0'; c.beginPath(); c.moveTo(s * 7, -8); c.lineTo(s * 16, -18); c.lineTo(s * 12, -2); c.fill(); } c.fillStyle = '#f0b070'; el(c, 0, 3, 15, 13); c.fill(); c.fillStyle = '#fff3e0'; el(c, 0, 8, 9, 7); c.fill(); for (const s of [-1, 1]) eye(c, s * 6, 0, 3.8); c.fillStyle = '#3a2430'; el(c, 0, 5, 2.2, 1.6); c.fill(); smile(c, 0, 7, 2.4); c.restore(); return; }
    if (i === 6) { c.save(); c.fillStyle = '#ff8a5c'; el(c, 0, 5, 16, 10); c.fill(); for (const s of [-1, 1]) { el(c, s * 17, -5, 5, 5); c.fill(); eye(c, s * 6, -6, 4); c.fillStyle = '#ff8a5c'; } smile(c, 0, 4, 4); c.restore(); return; }
    if (i === 5) { c.save(); c.fillStyle = '#7a5a48'; el(c, 0, 2, 15, 15); c.fill(); c.fillStyle = '#ff7a45'; el(c, 0, 5, 11, 11); c.fill(); for (const s of [-1, 1]) eye(c, s * 5, -4, 3.8); c.fillStyle = '#ffc93c'; c.beginPath(); c.moveTo(-3, 0); c.lineTo(3, 0); c.lineTo(0, 5); c.fill(); c.restore(); return; }
    if (i === 4) { c.save(); c.fillStyle = '#e8486a'; el(c, 0, 4, 16, 14); c.fill(); c.fillStyle = '#2b1626'; el(c, 0, -7, 10, 8); c.fill(); for (const s of [-1, 1]) { el(c, s * 7, 5, 3, 3); c.fill(); eye(c, s * 4.5, -7, 3.8); c.fillStyle = '#2b1626'; } c.restore(); return; }
    c.save(); c.translate(0, Math.sin(t * 3) * 1.2 - cheer * Math.abs(Math.sin(t * 14)) * 6); c.lineCap = 'round';
    if (i === 0) {
      const f = Math.sin(t * 40) * .25; c.fillStyle = 'rgba(235,250,255,.8)';
      for (const s of [-1, 1]) { el(c, s * 15, -11, 12, 7, s * (-.5 + f)); c.fill(); }
      c.fillStyle = '#ffc93c'; el(c, 0, 2, 16, 14.5); c.fill(); c.save(); el(c, 0, 2, 16, 14.5); c.clip(); c.fillStyle = '#5a3423'; c.fillRect(-20, 7, 40, 4); c.fillRect(-20, 13.5, 40, 5); c.fillStyle = 'rgba(200,90,0,.22)'; el(c, 11, 8, 14, 16); c.fill(); c.restore();
      c.strokeStyle = '#5a3423'; c.lineWidth = 1.8; c.beginPath(); c.moveTo(-5, -11); c.quadraticCurveTo(-6, -19, -11, -19); c.moveTo(5, -11); c.quadraticCurveTo(6, -19, 11, -19); c.stroke();
      c.fillStyle = '#ff5b45'; el(c, -11, -19, 2.4, 2.4); c.fill(); el(c, 11, -19, 2.4, 2.4); c.fill();
      eye(c, -5.5, -2, 4.2); eye(c, 5.5, -2, 4.2); smile(c, 0, 2.5, 2.6);
    } else if (i === 1) {
      const f = 1 - Math.abs(Math.sin(t * 5)) * .18;
      for (const s of [-1, 1]) { c.save(); c.scale(s * f, 1); c.fillStyle = lin(c, 0, -16, 24, 10, '#f1e8ff', '#b79be8'); c.beginPath(); c.moveTo(3, -2); c.bezierCurveTo(10, -24, 28, -18, 23, -2); c.bezierCurveTo(26, 6, 18, 18, 3, 6); c.fill(); c.fillStyle = '#6d4bb0'; el(c, 16, -6, 4, 4); c.fill(); c.fillStyle = '#ffe9a8'; el(c, 16, -6, 1.9, 1.9); c.fill(); c.restore(); }
      c.fillStyle = '#fff6ea'; el(c, 0, 5, 7, 13); c.fill(); el(c, 0, -5, 9.5, 8.5); c.fill(); c.strokeStyle = '#cdb6ee'; c.lineWidth = 2.4; c.beginPath(); c.moveTo(-3, -12); c.lineTo(-10, -20); c.moveTo(3, -12); c.lineTo(10, -20); c.stroke();
      eye(c, -4, -5, 3.4); eye(c, 4, -5, 3.4); smile(c, 0, -1, 1.9);
    } else if (i === 2) {
      c.strokeStyle = '#1d3354'; c.lineWidth = 2.6; for (const s of [-1, 1]) { c.beginPath(); c.moveTo(s * 13, 8); c.lineTo(s * 20, 13); c.moveTo(s * 14, 2); c.lineTo(s * 21, 3); c.stroke(); }
      c.fillStyle = lin(c, -15, -10, 15, 16, '#4fb6d8', '#2559a3'); el(c, 0, 5, 16, 14); c.fill(); c.strokeStyle = '#1d3354'; c.lineWidth = 1.5; c.beginPath(); c.moveTo(0, -2); c.lineTo(0, 19); c.stroke();
      c.fillStyle = 'rgba(255,255,255,.4)'; el(c, -8, 3, 2.4, 5, .3); c.fill(); c.fillStyle = '#1d3354'; el(c, 0, -7, 11.5, 9); c.fill();
      c.fillStyle = '#f7b538'; c.beginPath(); c.moveTo(-3, -14); c.quadraticCurveTo(-1, -23, 5, -25); c.quadraticCurveTo(3, -18, 4, -14); c.fill(); eye(c, -4.8, -7, 3.8); eye(c, 4.8, -7, 3.8); c.strokeStyle = '#fff'; c.lineWidth = 1.2; c.beginPath(); c.arc(0, -3.5, 2.5, .3, 2.8); c.stroke();
    } else {
      c.fillStyle = lin(c, 0, -16, 0, 18, '#9bdc55', '#4e9e3a'); el(c, -13, 13, 8, 5); c.fill(); el(c, 13, 13, 8, 5); c.fill(); el(c, 0, 5, 17, 13); c.fill(); el(c, -8.5, -9, 6.8, 6.8); c.fill(); el(c, 8.5, -9, 6.8, 6.8); c.fill();
      c.fillStyle = '#e9f7bd'; el(c, 0, 10, 10, 7); c.fill(); eye(c, -8.5, -9, 4.7); eye(c, 8.5, -9, 4.7); smile(c, 0, -1, 6.5); c.fillStyle = 'rgba(255,110,90,.4)'; el(c, -12, 2, 2.7, 1.8); c.fill(); el(c, 12, 2, 2.7, 1.8); c.fill();
    }
    c.restore();
  }
  function launcher(c, a, loaded, kick) { // bellflower hanging at 0,0, points down at a=0
    c.save(); c.rotate(-a); c.translate(0, -kick * 5);
    c.fillStyle = '#4c9b4a'; for (const s of [-1, 0, 1]) { c.save(); c.translate(0, -14); c.rotate(Math.PI / 2 + s * .75); leafShape(c, 19, 5); c.fill(); c.restore(); }
    if (loaded) drop(c, 0, 21, 6.5, 0);
    c.fillStyle = lin(c, -15, 0, 15, 0, '#fff4fb', '#e79ac8'); c.beginPath(); c.moveTo(-6, -15); c.bezierCurveTo(-14, -8, -10, 8, -17, 17); c.quadraticCurveTo(-11, 14, -8.5, 19); c.quadraticCurveTo(-4, 13, 0, 18); c.quadraticCurveTo(4, 13, 8.5, 19); c.quadraticCurveTo(11, 14, 17, 17); c.bezierCurveTo(10, 8, 14, -8, 6, -15); c.closePath(); c.fill();
    c.strokeStyle = '#c96aa5'; c.lineWidth = 1.1; c.globalAlpha = .6; c.beginPath(); c.moveTo(-3, -13); c.quadraticCurveTo(-5, 2, -7, 15); c.moveTo(3, -13); c.quadraticCurveTo(5, 2, 7, 15); c.stroke(); c.restore();
  }
  function drop(c, x, y, r, mode) { // mode: 0 dew, 1 pulled, 2 stone
    c.save(); c.translate(x, y); const k = [['#ffffff', '#7fdcff'], ['#fff7d0', '#c69cff'], ['#d8cfc4', '#6d6470']][mode];
    if (mode === 1) { c.globalAlpha = .3; c.fillStyle = '#e9d4ff'; el(c, 0, 0, r * 2.2, r * 2.2); c.fill(); c.globalAlpha = 1; }
    c.fillStyle = lin(c, -r, -r, r, r, k[0], k[1]); el(c, 0, 0, r, r); c.fill(); c.strokeStyle = '#fff'; c.lineWidth = r * .16; c.stroke();
    c.fillStyle = '#fff'; el(c, -r * .35, -r * .4, r * .28, r * .2, -.6); c.fill(); c.restore();
  }
  return { KIND, WORLDS, DROPS, GARDENERS, scene, bud, leafBud, snail, gardener, launcher, drop, flower, bigLeaf, el, lin };
})();
